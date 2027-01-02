//! Plays the lifted Settlers III: `s3play [game dir] [--scale pixelart|linear|nearest|integer] [--filter none|scale2x|hq2x] [--renderer auto|opengl|vulkan|gpu|software|list] [--windowed]`.
//!
//! The game runs on its own thread (the lifted code, with the Windows functions it imports implemented
//! by `s4-host`); this thread owns the SDL3 window: it shows the guest's screen, turns SDL's mouse,
//! keyboard and window events into the window messages the game's message loop reads, shows the cursor
//! the game selects, and opens the audio device the game's mixer plays into.

mod audio;
mod keys;
mod lang;
mod boden;
mod hd;
mod karte;
mod room;
mod hdpack;
mod season;
mod autotype;
mod daynight;
mod filter;
mod gamestate;
mod mousescroll;
mod perf;
mod renderer;
mod slotmenu;
mod slotnames;
mod wide;

use filter::Filter;
use lang::{say, tr};
use renderer::{Choice, Scale, sdl_error};
use s4_host::{present, user32};
use sdl3_sys::everything::*;
use std::ffi::{c_int, c_void, CStr, CString};
use std::ptr::{null, null_mut};

const WM_KEYDOWN: u32 = 0x100;
const WM_KEYUP: u32 = 0x101;
const WM_CHAR: u32 = 0x102;
const WM_MOUSEMOVE: u32 = 0x200;
const WM_LBUTTONDOWN: u32 = 0x201;
const WM_LBUTTONUP: u32 = 0x202;
const WM_RBUTTONDOWN: u32 = 0x204;
const WM_RBUTTONUP: u32 = 0x205;
const WM_MBUTTONDOWN: u32 = 0x207;
const WM_MBUTTONUP: u32 = 0x208;
const WM_MOUSEWHEEL: u32 = 0x20a;
const WM_CLOSE: u32 = 0x10;

struct App {
    window: *mut SDL_Window,
    renderer: *mut SDL_Renderer,
    texture: *mut SDL_Texture,
    /// Pure mirror of which presentation-side resources are held. `Holdings` guards the state
    /// transitions and makes violations loud (the create sites use `expect`); the SDL pointers
    /// remain mirrored here in `App`, and the cursor is protected separately by its null check
    /// (see renderer.rs).
    holdings: renderer::Holdings,
    /// The renderer choice the user asked for; a forced choice never falls back (AP 3.2).
    renderer_requested: Choice,
    /// Everything tried so far (the initial attempt plus each fallback); bounds the finite chain.
    renderer_tried: Vec<Choice>,
    /// The upload format selected for the active renderer from its native format list
    /// (renderer::select_frame_format, AP 3.5); recomputed on every renderer (re)creation.
    frame_format: SDL_PixelFormat,
    /// Consecutive failed draws; at the limit the failure policy acts (AP 3.4).
    failures: renderer::FailureGuard,
    /// VSync wanted (default on, `S4_VSYNC=0` off); re-applied to every new renderer.
    vsync_wanted: bool,
    /// `S4_RENDERER_INJECT_PRESENT_FAIL` test hook: injected present failures, never observed ones.
    injection: renderer::PresentInjection,
    /// The guest screen size, also used for mouse and cursor coordinates.
    /// The presented texture can be larger when a filter is active.
    shown: (u32, u32),
    /// How the game's picture is scaled to the window (`--scale`, `S4_SCALE`).
    scale: Scale,
    /// Optional pixel-art pre-upscale (`--filter`, `S4_FILTER`).
    filter: Filter,
    /// `--day-night` (experimental): colours the map in the presented frame along the game's clock (presentation only).
    day_night: bool,
    /// The colour of the time of day `filtered` was composed with (`--day-night`).
    tinted_with: daynight::Tint,
    /// `--refresh`: the rate the game draws at; `None` follows the display the window is on.
    refresh: Option<f32>,
    /// `--output` (AP 4K-03): the explicit presentation output size in pixels; `None` fits the
    /// window to the guest picture as before. The logical picture and guest coordinates stay
    /// unchanged; SDL scales the logical presentation to the output with the `--scale` mode.
    output: Option<(i32, i32)>,
    /// The unmodified guest frame (also used by the frame-dump test hooks).
    frame: Option<std::sync::Arc<present::Frame>>,
    /// Cached filtered texture frame; invalidated whenever a new guest frame arrives.
    filtered: Option<present::Frame>,
    /// `--hd`: puts the picture together `--hd-factor` times as large (2 by default, then no filter).
    hd: Option<hd::Composer>,
    /// `--hd`: the texts on `frame`.
    texts: present::Texts,
    /// The scene the current frame shows.
    scene: u64,
    /// The last composed frame, for its buffer.
    spare: Option<present::Frame>,
    seen: u64,
    seen_at_report: u64,
    /// S4_AUTODRAG="x0,y0,x1,y1@secs[:l|r|R]": press at (x0,y0), move to (x1,y1) over 2 s in steps, release. 'R': a right
    /// drag with the pointer grabbed, (x1-x0, y1-y0) of DirectInput movement every step.
    drags: Vec<(i32, i32, i32, i32, f32, char)>,
    /// S4_FPS=1: (draws, seconds spent drawing, game frames, last report) per second.
    stats: (u32, f64, u32, std::time::Instant),
    /// S4_FRAME_DUMP=<path.ppm> S4_FRAME_AT=<secs>: write the game's frame (for comparisons).
    dumped: bool,
    /// S4_FRAME_SEQ="t1,t2,..." S4_FRAME_DUMP=<path>: also write the frame at each of these seconds to <path>.<n>.ppm.
    seq_done: Vec<bool>,
    cursor_serial: u64,
    cursor: *mut SDL_Cursor,
    mouse: (i32, i32),
    /// The game warps the cursor (`SetCursorPos`) while the right button is held (the camera drag: it
    /// puts the cursor at the screen centre every step and reads how far it was moved). The real pointer
    /// is not moved meanwhile; real motion is applied relative to (real position at the warp, warp
    /// target). On release the real pointer is put where the game's cursor is.
    anchor: Option<((f32, f32), (i32, i32))>,
    last_real: (f32, f32),
    /// The right button is held and the pointer is grabbed (relative mode): the camera drag goes on beyond the window edge.
    relative: bool,
    rel_resid: (f32, f32),
    buttons: u32,
    /// `--mouse-scroll`: the middle button's drag and the wheel.
    scroll: Option<(mousescroll::Drag, mousescroll::Wheel)>,
    /// The arrow keys (left, up, right, down) that are really held.
    arrows: [bool; 4],
    shift: bool,
    ctrl: bool,
    alt: bool,
    fullscreen: bool,
    /// Widescreen: F3 (the game's 1024x768) does not reach the game (see `wide`).
    wide: Option<(u32, u32)>,
    /// A printable key was pressed and no text event has followed yet (see `tick_text`).
    pending_char: Option<char>,
    /// The `lParam` of the last key press: Windows gives the WM_CHAR made from it the same one (repeat bit included).
    char_lparam: u32,
    /// Some text event has arrived: the system provides text input, so no fallback is needed.
    text_events: bool,
    redraw: bool,
    started: std::time::Instant,
    /// S4_AUTOCLICK="x,y@seconds[;x,y@seconds...]": synthetic clicks in game coordinates (for tests).
    clicks: Vec<(i32, i32, f32, bool)>,
    /// The scripted pointer arrives 0.3 s before its click (the game's buttons react to a prior hover).
    click_moved: Vec<bool>,
    /// Per click: 'l' left, 'r' right, 'm' move only (S4_AUTOCLICK "x,y@secs:r").
    click_kind: Vec<char>,
    /// S4_AUTOKEY="vk@seconds[;...]": key presses (virtual-key codes, decimal or 0x..), 1.5 s long.
    keys: Vec<(u8, f32, u8)>,
}

/// The character a key types: `key` is the SDL keycode (lower case / unshifted), `upper` is shift or
/// caps lock for letters, `shift` for the other keys.
fn printable(key: u32, upper: bool, shift: bool) -> Option<char> {
    let c = char::from_u32(key).filter(|c| (' '..='~').contains(c))?;
    if c.is_ascii_lowercase() {
        return Some(if upper { c.to_ascii_uppercase() } else { c });
    }
    if !shift {
        return Some(c);
    }
    const FROM: &str = "1234567890-=[]\\;',./`";
    const TO: &str = "!@#$%^&*()_+{}|:\"<>?~";
    Some(FROM.find(c).and_then(|i| TO.chars().nth(i)).unwrap_or(c))
}

impl App {
    fn new(window_size: (i32, i32), scale: Scale, filter: Filter, renderer_choice: Choice, fullscreen: bool, wide: Option<(u32, u32)>, display: SDL_DisplayID, output: Option<(i32, i32)>) -> App {
        let title = CString::new(std::env::var("S4_TITLE").unwrap_or_else(|_| "The Settlers III (native)".into())).unwrap();
        // Vollbild wird erst nach der Positionierung auf dem Ziel-Monitor aktiviert.
        let flags = SDL_WINDOW_RESIZABLE | SDL_WINDOW_HIGH_PIXEL_DENSITY;
        // VSync standardmaessig an (Present an die Monitor-Hz koppeln), S4_VSYNC=0 schaltet ab.
        let vsync_wanted = std::env::var("S4_VSYNC").map(|v| v != "0").unwrap_or(true);
        let (window, holdings, tried, renderer, hz) = unsafe {
            let window = SDL_CreateWindow(title.as_ptr(), window_size.0, window_size.1, flags);
            assert!(!window.is_null(), "cannot create a window: {}", sdl_error());
            let mut holdings = renderer::Holdings::new();
            holdings.create(renderer::Resource::Window).expect("holdings invariant: window creation");
            if display != 0 {
                let mut b = SDL_Rect { x: 0, y: 0, w: 0, h: 0 };
                if SDL_GetDisplayBounds(display, &mut b) {
                    SDL_SetWindowPosition(window, b.x, b.y);
                }
            }
            // Bildwiederholrate (Hz) des Ziel-Monitors automatisch erkennen.
            let mut hz: f32 = 0.0;
            if display != 0 {
                let m = SDL_GetCurrentDisplayMode(display);
                if !m.is_null() {
                    hz = (*m).refresh_rate;
                }
            }
            if fullscreen {
                if display != 0 {
                    // AP 4K-03: with an explicit `--output` size, pick the display mode closest to
                    // it (SDL_GetClosestFullscreenDisplayMode scans size first, then format, then
                    // refresh rate; the mode is copied by SDL_SetWindowFullscreenMode). Without
                    // `--output`, the monitor's current mode is taken, as before. When no mode is
                    // close enough SDL reports false and the current mode stays.
                    let mut closest = std::mem::MaybeUninit::<SDL_DisplayMode>::uninit();
                    let m = match output {
                        Some((ow, oh)) => {
                            if SDL_GetClosestFullscreenDisplayMode(display, ow, oh, 0.0, true, closest.as_mut_ptr()) {
                                closest.as_ptr()
                            } else {
                                SDL_GetCurrentDisplayMode(display)
                            }
                        }
                        None => SDL_GetCurrentDisplayMode(display),
                    };
                    if !m.is_null() {
                        // Nativen Modus des Monitors uebernehmen (Aufloesung UND Hz),
                        // bei --output den naechstgelegenen zur Wunschgroesse.
                        SDL_SetWindowFullscreenMode(window, m);
                    }
                }
                SDL_SetWindowFullscreen(window, true);
            }
            // Renderer-Erzeugung mit kontrollierter Fallback-Kette (AP 3.4): der erste
            // auto-Versuch bleibt NULL, damit der erfolgreiche Default-Pfad unverändert bleibt.
            // Ein erzwungener Renderer, den SDL nicht erzeugen kann, endet weiterhin mit
            // zweisprachiger Meldung und Exit-Code 1, statt still auszuweichen (AP 3.2); bei auto
            // folgt nach einem echten Erzeugungsfehler die endliche Kette mit Warnung.
            let mut tried: Vec<Choice> = vec![renderer_choice];
            let mut attempt = renderer_choice;
            let renderer = loop {
                match renderer::create(window, attempt) {
                    Ok(r) => break r,
                    Err(e) => {
                        eprintln!("{e}");
                        match renderer::next_fallback(renderer_choice, &tried) {
                            Some(next) => {
                                say!(
                                    "Erzeugungsfehler: versuche kontrollierten Fallback auf Renderer {next:?}",
                                    "creation error: trying controlled fallback to renderer {next:?}"
                                );
                                renderer::mark_tried(&mut tried, next);
                                attempt = next;
                            }
                            None => {
                                if renderer_choice == Choice::Auto {
                                    say!(
                                        "kein Renderer der Fallback-Kette ließ sich erzeugen; das Programm endet mit Code 1",
                                        "no renderer of the fallback chain could be created; the program ends with code 1"
                                    );
                                }
                                if holdings.destroy(renderer::Resource::Window).is_ok() {
                                    SDL_DestroyWindow(window);
                                }
                                std::process::exit(1);
                            }
                        }
                    }
                }
            };
            holdings.create(renderer::Resource::Renderer).expect("holdings invariant: renderer creation");
            // Der tatsächlich aktive Renderer zählt als versucht, damit ein späterer Laufzeit-
            // Fallback ihn nicht noch einmal beim Namen versucht.
            let active = renderer::name(renderer);
            if let Some(c) = renderer::choice_of_name(&active) {
                renderer::mark_tried(&mut tried, c);
            }
            let started = SDL_StartTextInput(window);
            if std::env::var_os("S4_INPUT_TRACE").is_some() {
                eprintln!("text input started: {started}, active: {}", SDL_TextInputActive(window));
            }
            (window, holdings, tried, renderer, hz)
        };
        let mut app = App {
            window,
            renderer,
            texture: null_mut(),
            holdings,
            renderer_requested: renderer_choice,
            renderer_tried: tried,
            frame_format: renderer::FRAME_FORMAT,
            failures: renderer::FailureGuard::new(renderer::DRAW_FAILURE_LIMIT),
            vsync_wanted,
            injection: renderer::PresentInjection::from_env(),
            shown: (800, 600),
            scale,
            filter,
            day_night: false,
            tinted_with: daynight::DAY,
            refresh: None,
            output,
            frame: None,
            filtered: None,
            hd: None,
            texts: Default::default(),
            scene: 0,
            spare: None,
            seen: 0,
            seen_at_report: 0,
            drags: std::env::var("S4_AUTODRAG").unwrap_or_default().split(';').filter_map(|d| { let (c, rest) = d.split_once('@')?; let v: Vec<i32> = c.split(',').filter_map(|n| n.trim().parse().ok()).collect(); let (t, k) = rest.split_once(':').unwrap_or((rest, "r")); (v.len() == 4).then(|| (v[0], v[1], v[2], v[3], t.trim().parse().unwrap_or(0.0), k.chars().next().unwrap_or('r'))) }).collect(),
            stats: (0, 0.0, 0, std::time::Instant::now()),
            dumped: false,
            seq_done: Vec::new(),
            cursor_serial: u64::MAX,
            cursor: null_mut(),
            mouse: (0, 0),
            anchor: None,
            last_real: (0.0, 0.0),
            relative: false,
            rel_resid: (0.0, 0.0),
            buttons: 0,
            scroll: None,
            arrows: [false; 4],
            shift: false,
            ctrl: false,
            alt: false,
            fullscreen,
            wide,
            pending_char: None,
            char_lparam: 1,
            text_events: false,
            redraw: true,
            started: std::time::Instant::now(),
            clicks: parse_clicks().0,
            click_moved: Vec::new(),
            click_kind: parse_clicks().1,
            keys: std::env::var("S4_AUTOKEY").ok().map(|v| v.split(';').filter_map(|c| { let (k, t) = c.split_once('@')?; let k = k.trim(); let k = match k.strip_prefix("0x") { Some(h) => u8::from_str_radix(h, 16).ok()?, None => k.parse().ok()? }; Some((k, t.trim().parse().ok()?, 0u8)) }).collect()).unwrap_or_default(),
        };
        // Presentation state and reporting for the created renderer (active name, VSync with
        // checked setter and traced read-back, logical presentation, format note, trace).
        app.setup_renderer();
        if hz > 0.0 {
            say!("Bildrate des Monitors: {:.2} Hz, VSync {}", "display refresh rate: {:.2} Hz, vsync {}", hz, on_off(vsync_wanted));
        }
        app
    }

    /// Applies the presentation state to the current renderer and reports it: the active name,
    /// VSync as configured (the setter's result is checked and the read-back state is logged under
    /// S4_RENDERER_TRACE), the logical presentation, the frame-format note and the trace dump.
    /// Called at start-up and after every controlled renderer switch, so a new backend gets the
    /// same state and the same reporting (AP 3.4).
    fn setup_renderer(&mut self) {
        unsafe {
            // Der tatsächlich aktive Renderer, damit Default und Launcher-Kette nicht nur vermutet werden.
            let active = renderer::name(self.renderer);
            say!("Renderer: {active}", "renderer: {active}");
            // VSync: der Setter wird nur bei Wunsch aufgerufen (S4_VSYNC=0 lässt SDLs Vorgabe),
            // sein Ergebnis wird geprüft und der tatsächlich gelesene Zustand protokolliert.
            let mut set_ok = None;
            if self.vsync_wanted {
                set_ok = Some(SDL_SetRenderVSync(self.renderer, 1));
            }
            let mut readback = 0;
            SDL_GetRenderVSync(self.renderer, &mut readback);
            if std::env::var_os("S4_RENDERER_TRACE").is_some() {
                eprintln!("renderer trace: vsync wanted={} setter_ok={:?} readback={readback}", self.vsync_wanted, set_ok);
            }
            if set_ok == Some(false) {
                say!("VSync ließ sich nicht einschalten (SDL meldet: {})", "vsync could not be enabled (SDL reports: {})", sdl_error());
            }
            let filter_factor = self.filter.factor() as c_int;
            SDL_SetRenderLogicalPresentation(self.renderer, 800 * filter_factor, 600 * filter_factor, self.scale.presentation());
            // The texture format contract (AP 3.5): the guest's byte-wise RGBA frames go into a
            // streaming texture whose format is selected per renderer from its native format list
            // (renderer::select_frame_format): the preferred format when listed natively — no
            // per-upload conversion — otherwise the contractual fallback. When the selected format
            // is not native, SDL does not fail: it silently substitutes a "closest" native format
            // and converts every upload (SDL_render.c, GetClosestSupportedFormat; colours stay
            // correct because the conversion is mask-based — checked with an external read-back
            // probe). Make that deviation visible instead of letting it pass silently. Per
            // renderer, so repeated after a controlled switch.
            let info = renderer::info(self.renderer);
            let (format, native) = renderer::select_frame_format(&info.texture_formats);
            self.frame_format = format;
            if !native {
                say!(
                    "Hinweis: der Renderer {active:?} führt das gewählte Bildformat {} nicht nativ (nativ: {}); SDL ersetzt es still durch ein Ersatzformat und konvertiert bei jedem Upload",
                    "note: the renderer {active:?} does not list the selected picture format {} natively (native: {}); SDL silently substitutes another format and converts on every upload",
                    renderer::format_name(format),
                    info.texture_formats.iter().map(|f| renderer::format_name(*f)).collect::<Vec<_>>().join(", ")
                );
            }
            // S4_RENDERER_TRACE=1: the detailed renderer state (debug output, English only).
            if std::env::var_os("S4_RENDERER_TRACE").is_some() {
                renderer::trace(&info);
            }
        }
    }

    /// Destroys the screen texture when held — textures belong to their renderer and go first.
    fn destroy_texture(&mut self) {
        if self.holdings.destroy(renderer::Resource::Texture).is_ok() {
            if std::env::var_os("S4_RENDERER_TRACE").is_some() {
                eprintln!("renderer trace: destroy texture");
            }
            unsafe { SDL_DestroyTexture(self.texture) };
            self.texture = null_mut();
        }
    }

    /// Destroys the renderer when held — after its texture (dependency order), never twice.
    fn destroy_renderer(&mut self) {
        self.destroy_texture();
        if self.holdings.destroy(renderer::Resource::Renderer).is_ok() {
            if std::env::var_os("S4_RENDERER_TRACE").is_some() {
                eprintln!("renderer trace: destroy renderer");
            }
            unsafe { SDL_DestroyRenderer(self.renderer) };
            self.renderer = null_mut();
        }
    }

    /// The explicit cleanup boundary (AP 3.4): texture → cursor → renderer → window, each only
    /// when held — a repeated call (error exit, Drop) is a no-op for texture/renderer/window
    /// (holdings) and for the cursor (null check), and the pointers are nulled after
    /// destruction. Runs on the window thread; trace-logged under S4_RENDERER_TRACE.
    fn shutdown(&mut self) {
        self.destroy_texture();
        if !self.cursor.is_null() {
            if std::env::var_os("S4_RENDERER_TRACE").is_some() {
                eprintln!("renderer trace: destroy cursor");
            }
            unsafe { SDL_DestroyCursor(self.cursor) };
            self.cursor = null_mut();
        }
        self.destroy_renderer();
        if self.holdings.destroy(renderer::Resource::Window).is_ok() {
            if std::env::var_os("S4_RENDERER_TRACE").is_some() {
                eprintln!("renderer trace: destroy window");
            }
            unsafe { SDL_DestroyWindow(self.window) };
            self.window = null_mut();
        }
    }

    /// The controlled runtime fallback (AP 3.4, `auto` only): after repeated draw failures, tears
    /// down texture and renderer in dependency order and creates the next backend of the finite
    /// chain on the same window — with a bilingual warning and the new active renderer logged.
    /// The loop is bounded by the chain (each entry tried at most once): no endless recursion.
    /// Returns false when the chain is exhausted or no further backend could be created.
    fn fallback_renderer(&mut self) -> bool {
        loop {
            let Some(next) = renderer::next_fallback(self.renderer_requested, &self.renderer_tried) else {
                return false;
            };
            renderer::mark_tried(&mut self.renderer_tried, next);
            say!(
                "wiederholte Zeichenfehler: kontrollierter Wechsel zu Renderer {next:?} (Fallback-Kette, kein stiller Wechsel)",
                "repeated draw errors: controlled switch to renderer {next:?} (fallback chain, not a silent switch)"
            );
            // Cleanup/recreation boundary: texture before renderer; the window stays.
            self.destroy_texture();
            self.destroy_renderer();
            match unsafe { renderer::create(self.window, next) } {
                Ok(r) => {
                    self.renderer = r;
                    self.holdings.create(renderer::Resource::Renderer).expect("holdings invariant: renderer creation");
                    let active = unsafe { renderer::name(r) };
                    if let Some(c) = renderer::choice_of_name(&active) {
                        renderer::mark_tried(&mut self.renderer_tried, c);
                    }
                    self.failures.success();
                    self.setup_renderer();
                    // AP 4K-01: the perf metadata row for the switch, after the new renderer is
                    // fully set up (setup_renderer) and before the next frame is drawn, so the
                    // CSV names the renderer and VSync state that the following frames ran on.
                    self.perf_info("renderer switch");
                    // tick_video cleared redraw before the failed draw: without this the new
                    // backend would present nothing until the next guest frame or window event
                    // (an idle guest would leave the window stale). Review follow-up AP 3.4.
                    self.redraw = true;
                    if std::env::var_os("S4_RENDERER_TRACE").is_some() {
                        eprintln!("renderer trace: redraw requested after renderer switch");
                    }
                    return true;
                }
                Err(e) => {
                    eprintln!("{e}");
                    // Next chain entry; the loop terminates because the chain is finite.
                }
            }
        }
    }

    /// One failed draw (AP 3.4): `what` names the first SDL call that reported failure, `error`
    /// its message captured at the failure point (injected failures carry a fixed marking text).
    /// Counts consecutive failures; the first of a streak is reported bilingually, every failure
    /// is traced under S4_RENDERER_TRACE. At the limit the policy acts: a forced renderer ends
    /// with a clear bilingual error and exit code 1 (no silent fallback, AP 3.2); `auto` switches
    /// through the finite fallback chain and ends with exit code 1 when it is exhausted. Runtime
    /// errors never escalate as assert/panic.
    fn draw_failed(&mut self, what: &str, error: &str) {
        let (first, limit) = self.failures.failure();
        if std::env::var_os("S4_RENDERER_TRACE").is_some() {
            eprintln!("renderer trace: draw failed at {what}: {error} (consecutive {})", self.failures.consecutive());
        }
        if first {
            say!("Zeichenfehler bei {what}: {error}", "draw error at {what}: {error}");
        }
        if !limit {
            return;
        }
        match self.renderer_requested {
            Choice::Auto => {
                if !self.fallback_renderer() {
                    say!(
                        "wiederholte Zeichenfehler und kein Renderer der Fallback-Kette ließ sich erzeugen; das Programm endet mit Code 1",
                        "repeated draw errors and no renderer of the fallback chain could be created; the program ends with code 1"
                    );
                    self.shutdown();
                    std::process::exit(1);
                }
            }
            forced => {
                say!(
                    "wiederholte Zeichenfehler ({} in Folge) beim erzwungenen Renderer {forced:?}: {error}; das Programm endet mit Code 1, ohne still auf ein anderes Backend auszuweichen",
                    "repeated draw errors ({} in a row) on the forced renderer {forced:?}: {error}; the program ends with code 1 rather than silently falling back to another backend",
                    self.failures.consecutive()
                );
                self.shutdown();
                std::process::exit(1);
            }
        }
    }

    /// S4_RENDERER_TRACE=1: log the output state SDL reports now, after a window/display event
    /// (debug output, English only). SDL owns surface and swapchain; this only reads.
    fn trace_output(&self, reason: &str) {
        if std::env::var_os("S4_RENDERER_TRACE").is_none() {
            return;
        }
        unsafe { renderer::trace_output(self.window, self.renderer, reason) };
    }

    /// `S4_PERF_CSV` (AP 4K-01): one `info` row with the output state SDL reports now — output
    /// resolution, window pixels, logical presentation, display mode with Hz, VSync readback.
    /// Reads only; without the variable a no-op.
    fn perf_info(&self, reason: &str) {
        if !perf::enabled() {
            return;
        }
        unsafe {
            let info = renderer::info(self.renderer);
            let (mut ww, mut wh) = (0, 0);
            SDL_GetWindowSizeInPixels(self.window, &mut ww, &mut wh);
            let mode = SDL_GetCurrentDisplayMode(SDL_GetDisplayForWindow(self.window));
            let display = if mode.is_null() {
                "unknown".to_string()
            } else {
                format!("{}x{}@{:.2}Hz", (*mode).w, (*mode).h, (*mode).refresh_rate)
            };
            let logical = info
                .logical
                .map(|(w, h, m)| format!("{w}x{h}{}", renderer::logical_presentation_name(m)))
                .unwrap_or_else(|| "none".into());
            // AP 4K-03: the requested `--output` size next to what SDL actually reports, so a
            // capped request (4K on a smaller monitor) is visible in the measurement data.
            let wanted = self.output.map(|(w, h)| format!("{w}x{h}")).unwrap_or_else(|| "auto".into());
            perf::info(&format!(
                "reason={reason} renderer={} output={}x{} current={}x{} window={ww}x{wh} logical={logical} display={display} vsync={} wanted_output={wanted}",
                info.name, info.output.0, info.output.1, info.current_output.0, info.current_output.1, info.vsync
            ));
        }
    }

    /// Window pixels per guest pixel.
    fn scale(&self) -> f32 {
        let (mut w, mut h) = (0, 0);
        unsafe { SDL_GetWindowSizeInPixels(self.window, &mut w, &mut h) };
        (w as f32 / self.shown.0 as f32).min(h as f32 / self.shown.1 as f32).max(0.01)
    }

    /// Output pixels per guest pixel.
    fn factor(&self) -> u32 {
        if let Some(hd) = &self.hd { hd.factor() as u32 } else { self.filter.factor() }
    }

    /// Converts guest coordinates to the renderer's (possibly filtered) logical coordinates.
    fn render_point(&self, x: f32, y: f32) -> (f32, f32) {
        let factor = self.factor() as f32;
        (x * factor, y * factor)
    }

    /// Whether a key is kept from the game.
    fn swallows(&self, vk: u8) -> bool {
        self.wide.is_some() && vk == wide::VK_F3
    }

    fn flags(&self) -> u32 {
        self.buttons | if self.shift { 4 } else { 0 } | if self.ctrl { 8 } else { 0 }
    }

    fn post_mouse(&self, msg: u32) {
        let lparam = ((self.mouse.1 as u32 & 0xffff) << 16) | (self.mouse.0 as u32 & 0xffff);
        user32::post_message(user32::main_window(), msg, self.flags(), lparam);
    }

    /// Lets go of every held button and modifier (a release that happens while another window has
    /// focus never arrives).
    fn release_all(&mut self) {
        let now = self.started.elapsed();
        let acts = self.scroll.as_mut().map(|s| s.0.focus_lost(now)).unwrap_or_default();
        self.carry_out(acts);
        // The right button of a middle drag goes up a moment later (`tick_scroll`): the game would take it for a click.
        let dragged = self.scroll.as_ref().is_some_and(|s| s.0.holds_right());
        self.arrows = [false; 4];
        for (bit, vkey, up) in [(1, 0x01u8, WM_LBUTTONUP), (2, 0x02, WM_RBUTTONUP), (0x10, 0x04, WM_MBUTTONUP)] {
            if self.buttons & bit != 0 && !(bit == 2 && dragged) {
                self.buttons &= !bit;
                user32::set_key(vkey, false);
                self.post_mouse(up);
            }
        }
        self.anchor = None;
        self.set_relative(false);
        self.shift = false;
        self.ctrl = false;
        self.alt = false;
        for k in [0x10u8, 0x11, 0x12] {
            user32::set_key(k, false);
        }
    }

    /// Grabs the pointer for a right-button drag (the camera), or lets it go and puts it where the game's cursor is.
    fn set_relative(&mut self, on: bool) {
        if self.relative == on {
            return;
        }
        self.relative = on;
        self.rel_resid = (0.0, 0.0);
        unsafe {
            SDL_SetWindowRelativeMouseMode(self.window, on);
            if !on {
                let (mut wx, mut wy) = (0.0, 0.0);
                let (rx, ry) = self.render_point(self.mouse.0 as f32, self.mouse.1 as f32);
                SDL_RenderCoordinatesToWindow(self.renderer, rx, ry, &mut wx, &mut wy);
                SDL_WarpMouseInWindow(self.window, wx, wy);
                self.last_real = (self.mouse.0 as f32, self.mouse.1 as f32);
            }
        }
    }

    /// Where the real pointer is, in game coordinates (the game's cursor stays behind while a middle drag ends).
    fn pointer(&self) -> (i32, i32) {
        self.scroll.as_ref().and_then(|s| s.0.pointer()).unwrap_or(self.mouse)
    }

    /// Puts the real pointer where the game's cursor is (after a drag during which the game moved it).
    fn end_anchor(&mut self) {
        if self.anchor.take().is_none() {
            return;
        }
        let (mut wx, mut wy) = (0.0, 0.0);
        unsafe {
            let (rx, ry) = self.render_point(self.mouse.0 as f32, self.mouse.1 as f32);
            SDL_RenderCoordinatesToWindow(self.renderer, rx, ry, &mut wx, &mut wy);
            SDL_WarpMouseInWindow(self.window, wx, wy);
        }
        self.last_real = (self.mouse.0 as f32, self.mouse.1 as f32);
        if std::env::var_os("S4_INPUT_TRACE").is_some() {
            eprintln!("pointer put back at game ({}, {}) = window ({wx:.0}, {wy:.0})", self.mouse.0, self.mouse.1);
        }
    }

    /// A mouse button goes down or up for the game.
    fn button(&mut self, bit: u32, down: bool) {
        let (vkey, dn, up) = match bit {
            1 => (0x01, WM_LBUTTONDOWN, WM_LBUTTONUP),
            2 => (0x02, WM_RBUTTONDOWN, WM_RBUTTONUP),
            _ => (0x04, WM_MBUTTONDOWN, WM_MBUTTONUP),
        };
        if down {
            self.buttons |= bit;
        } else {
            self.buttons &= !bit;
        }
        user32::set_key(vkey, down);
        self.post_mouse(if down { dn } else { up });
        if bit == 2 {
            self.set_relative(down);
        }
        if !down && self.buttons == 0 {
            self.end_anchor();
        }
    }

    fn carry_out(&mut self, acts: Vec<mousescroll::Act>) {
        use mousescroll::Act;
        for act in acts {
            gamestate::trace(|| format!("{act:?} {:?}", gamestate::current()));
            match act {
                Act::Press => self.button(2, true),
                Act::Grab => self.set_relative(true),
                Act::Ungrab => self.set_relative(false),
                Act::Release => self.button(2, false),
                Act::Button(bit, down) => self.button(bit, down),
                Act::Place(x, y) => {
                    // The DirectInput mouse is made from the cursor: what it jumps by is taken off again, or the map would move.
                    let (ox, oy) = user32::cursor();
                    user32::add_mouse_delta(ox - x, oy - y);
                    self.mouse = (x, y);
                    user32::set_cursor(x, y);
                    self.post_mouse(WM_MOUSEMOVE);
                }
            }
        }
    }

    /// `--mouse-scroll`: ends a middle drag when the game does not take it for a click any more.
    fn tick_scroll(&mut self) {
        let now = self.started.elapsed();
        if let Some(s) = self.scroll.as_mut() {
            let acts = s.0.tick(now, &gamestate::current());
            self.carry_out(acts);
        }
    }

    /// `--mouse-scroll`: a turn of the wheel as arrow keys. False: not on a map, the game gets the wheel.
    fn wheel(&mut self, x: f32, y: f32) -> bool {
        let Some((_, wheel)) = self.scroll.as_mut() else { return false };
        let game = gamestate::current();
        if !game.live {
            return false;
        }
        if game.chat || slotmenu::typing() {
            wheel.forget();
            return true;
        }
        for vk in wheel.turn(x, y, self.shift) {
            // A key that is really held only repeats; its release comes from the keyboard.
            let held = self.arrows[(vk - mousescroll::VK_LEFT) as usize];
            gamestate::trace(|| format!("wheel: key {vk:#x} held={held}"));
            user32::post_message(user32::main_window(), WM_KEYDOWN, vk as u32, s4_host::dinput::key_lparam(vk, true, held));
            if !held {
                user32::post_message(user32::main_window(), WM_KEYUP, vk as u32, s4_host::dinput::key_lparam(vk, false, false));
            }
        }
        true
    }

    /// Lets the game draw at the refresh rate of the display the window is on (`--refresh` sets a fixed one).
    fn follow_refresh(&self) {
        let hz = self.refresh.unwrap_or_else(|| unsafe {
            let m = SDL_GetCurrentDisplayMode(SDL_GetDisplayForWindow(self.window));
            if m.is_null() { 0.0 } else { (*m).refresh_rate }
        });
        let rate = if hz > 0.0 { format!("{hz:.2} Hz") } else { tr!("60 Hz (die des Monitors ist unbekannt)", "60 Hz (the display's is unknown)") };
        say!("Bildrate des Spiels: {rate}", "game refresh rate: {rate}");
        s4_host::ddraw::set_refresh_rate(hz);
    }

    fn handle(&mut self, ev: &mut SDL_Event) {
        unsafe {
            let ty = SDL_EventType(ev.r#type);
            if std::env::var_os("S4_INPUT_TRACE").is_some() && ty != SDL_EVENT_MOUSE_MOTION {
                eprintln!("event {:#x}", ev.r#type);
            }
            match ty {
                SDL_EVENT_QUIT | SDL_EVENT_WINDOW_CLOSE_REQUESTED => {
                    user32::post_message(user32::main_window(), WM_CLOSE, 0, 0);
                }
                SDL_EVENT_WINDOW_FOCUS_LOST => {
                    slotmenu::focus_lost();
                    self.release_all()
                }
                SDL_EVENT_WINDOW_DISPLAY_CHANGED | SDL_EVENT_DISPLAY_CURRENT_MODE_CHANGED => {
                    self.follow_refresh();
                    let reason = if ty == SDL_EVENT_WINDOW_DISPLAY_CHANGED { "display changed" } else { "display mode changed" };
                    self.trace_output(reason);
                    self.perf_info(reason);
                }
                SDL_EVENT_WINDOW_EXPOSED | SDL_EVENT_WINDOW_RESIZED | SDL_EVENT_WINDOW_PIXEL_SIZE_CHANGED | SDL_EVENT_WINDOW_SHOWN => {
                    self.redraw = true;
                    self.trace_output(match ty {
                        SDL_EVENT_WINDOW_RESIZED => "window resized",
                        SDL_EVENT_WINDOW_PIXEL_SIZE_CHANGED => "window pixel size changed",
                        SDL_EVENT_WINDOW_EXPOSED => "window exposed",
                        _ => "window shown",
                    });
                }
                SDL_EVENT_MOUSE_MOTION => {
                    let (w, h) = (self.shown.0 as f32, self.shown.1 as f32);
                    // Window coordinates -> renderer coordinates, letterbox included. A filter
                    // doubles the renderer's logical size; convert back to guest pixels so input,
                    // relative camera motion and the game's cursor keep their original scale.
                    SDL_ConvertEventToRenderCoordinates(self.renderer, ev);
                    let filter_factor = self.factor() as f32;
                    ev.motion.x /= filter_factor;
                    ev.motion.y /= filter_factor;
                    ev.motion.xrel /= filter_factor;
                    ev.motion.yrel /= filter_factor;
                    if self.relative {
                        // The cursor stays; the movement goes to the DirectInput mouse (game pixels, fractions kept).
                        self.rel_resid.0 += ev.motion.xrel;
                        self.rel_resid.1 += ev.motion.yrel;
                        let (ix, iy) = (self.rel_resid.0 as i32, self.rel_resid.1 as i32);
                        self.rel_resid = (self.rel_resid.0 - ix as f32, self.rel_resid.1 - iy as f32);
                        user32::add_mouse_delta(ix, iy);
                        // A real mouse still sends WM_MOUSEMOVE; the game reads the DirectInput buffer when one arrives.
                        if ix != 0 || iy != 0 {
                            self.post_mouse(WM_MOUSEMOVE);
                        }
                        return;
                    }
                    let (px, py) = (ev.motion.x, ev.motion.y);
                    if self.scroll.is_some() {
                        let at = (px.clamp(0.0, w - 1.0) as i32, py.clamp(0.0, h - 1.0) as i32);
                        let now = self.started.elapsed();
                        let (kept, acts) = self.scroll.as_mut().unwrap().0.motion(at, now, &gamestate::current());
                        self.carry_out(acts);
                        if kept {
                            return;
                        }
                    }
                    if let Some(t) = user32::take_warp() {
                        if self.buttons != 0 {
                            self.anchor = Some((self.last_real, t));
                        }
                    }
                    self.last_real = (px, py);
                    let (vx, vy) = match self.anchor {
                        Some(((rx, ry), (tx, ty))) => (tx as f32 + (px - rx), ty as f32 + (py - ry)),
                        None => (px, py),
                    };
                    self.mouse = (vx.clamp(0.0, w - 1.0) as i32, vy.clamp(0.0, h - 1.0) as i32);
                    if std::env::var_os("S4_INPUT_TRACE").is_some() {
                        eprintln!("motion: game cursor ({}, {}) anchored={}", self.mouse.0, self.mouse.1, self.anchor.is_some());
                    }
                    user32::set_cursor(self.mouse.0, self.mouse.1);
                    self.post_mouse(WM_MOUSEMOVE);
                }
                SDL_EVENT_MOUSE_BUTTON_DOWN | SDL_EVENT_MOUSE_BUTTON_UP => {
                    let down = ev.button.down;
                    let bit = match ev.button.button as u32 {
                        1 => mousescroll::LEFT,
                        3 => mousescroll::RIGHT,
                        2 => mousescroll::MIDDLE,
                        _ => return,
                    };
                    if self.scroll.is_some() {
                        let (now, held) = (self.started.elapsed(), self.buttons);
                        let at = self.pointer();
                        let drag = &mut self.scroll.as_mut().unwrap().0;
                        if drag.button(bit, down, at, held, &gamestate::current()) {
                            if bit == mousescroll::MIDDLE && !down {
                                let acts = drag.let_go(now);
                                self.carry_out(acts);
                            }
                            return;
                        }
                    }
                    self.button(bit, down);
                }
                SDL_EVENT_MOUSE_WHEEL if self.wheel(ev.wheel.x, ev.wheel.y) => {}
                SDL_EVENT_MOUSE_WHEEL => {
                    let lines = ev.wheel.y;
                    let wparam = ((((lines * 120.0) as i16) as u16 as u32) << 16) | self.flags();
                    let lparam = ((self.mouse.1 as u32 & 0xffff) << 16) | (self.mouse.0 as u32 & 0xffff);
                    user32::post_message(user32::main_window(), WM_MOUSEWHEEL, wparam, lparam);
                }
                SDL_EVENT_KEY_DOWN | SDL_EVENT_KEY_UP => {
                    let down = ev.key.down;
                    let scancode = ev.key.scancode.0 as u32;
                    if std::env::var_os("S4_INPUT_TRACE").is_some() {
                        eprintln!("key: down={down} scancode={scancode} keycode={:#x} mod={:#x} repeat={}", ev.key.key.0, ev.key.r#mod.0, ev.key.repeat);
                    }
                    // --hd: Scroll Lock or the menu key switches between the game's graphics and the large ones, with Shift
                    // between the two kinds of ground. The game knows neither key: they have no virtual-key code here.
                    if let (true, Some(hd)) = (matches!(ev.key.scancode, SDL_SCANCODE_SCROLLLOCK | SDL_SCANCODE_APPLICATION), &mut self.hd) {
                        if down && !ev.key.repeat {
                            if self.shift { hd.toggle_ground() } else { hd.toggle() }
                            self.spare = self.filtered.take().or(self.spare.take());
                            self.redraw = true;
                        }
                        return;
                    }
                    let vk = keys::vk(scancode);
                    // While a save slot is being named the keys are the name's (never without --slot-names).
                    let modified = self.ctrl || self.alt || matches!(vk, Some(0x10..=0x12));
                    if slotmenu::key(slotnames::Key { scancode, vk: vk.unwrap_or(0), down, repeat: ev.key.repeat, modified }) {
                        match vk {
                            Some(0x10) => self.shift = down,
                            Some(0x11) => self.ctrl = down,
                            Some(0x12) => self.alt = down,
                            Some(0x0d) if down && !ev.key.repeat && self.alt => {
                                self.fullscreen = !self.fullscreen;
                                SDL_SetWindowFullscreen(self.window, self.fullscreen);
                            }
                            _ => {}
                        }
                        if down && !self.ctrl && !self.alt {
                            self.pending_char = printable(ev.key.key.0, self.shift || (ev.key.r#mod.0 & SDL_KMOD_CAPS.0) != 0, self.shift);
                        }
                        return;
                    }
                    if let Some(k) = vk.filter(|&k| !self.swallows(k)) {
                        user32::set_key(k, down);
                        match k {
                            0x25..=0x28 => self.arrows[(k - 0x25) as usize] = down,
                            0x10 => self.shift = down,
                            0x11 => self.ctrl = down,
                            0x12 => self.alt = down,
                            _ => {}
                        }
                        // Alt+Enter: full screen on and off (the original has no such key).
                        if down && !ev.key.repeat && k == 0x0d && self.alt {
                            self.fullscreen = !self.fullscreen;
                            SDL_SetWindowFullscreen(self.window, self.fullscreen);
                        }
                        let lparam = s4_host::dinput::key_lparam(k, down, ev.key.repeat);
                        self.char_lparam = if down { lparam } else { 1 };
                        user32::post_message(user32::main_window(), if down { WM_KEYDOWN } else { WM_KEYUP }, k as u32, lparam);
                        // Windows' TranslateMessage makes a WM_CHAR of Escape, Enter, Backspace and Tab too; the game reads them there.
                        if down && !self.ctrl && !self.alt && matches!(k, 0x1b | 0x0d | 0x08 | 0x09) {
                            user32::post_message(user32::main_window(), WM_CHAR, k as u32, lparam);
                        }
                        if down && !self.ctrl && !self.alt {
                            self.pending_char = printable(ev.key.key.0, self.shift || (ev.key.r#mod.0 & SDL_KMOD_CAPS.0) != 0, self.shift);
                        }
                    }
                }
                SDL_EVENT_TEXT_INPUT => {
                    self.text_events = true;
                    self.pending_char = None;
                    let text = ev.text.text;
                    if !text.is_null() && !slotmenu::typed(&CStr::from_ptr(text).to_string_lossy()) {
                        for ch in CStr::from_ptr(text).to_string_lossy().chars() {
                            if (ch as u32) < 256 {
                                user32::post_message(user32::main_window(), WM_CHAR, ch as u32, self.char_lparam);
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }

    /// Shows the cursor the game selected (scaled with the picture), or hides it.
    fn update_cursor(&mut self) {
        let (serial, shown, image) = s4_host::cursor::current();
        if serial == self.cursor_serial {
            return;
        }
        self.cursor_serial = serial;
        unsafe {
            if !shown {
                SDL_HideCursor();
                return;
            }
            SDL_ShowCursor();
            let Some(c) = image else {
                SDL_SetCursor(null_mut());
                return;
            };
            // SDL sizes a cursor in window points: with a high-density display (macOS Retina) the picture scale in pixels is that much too big.
            let k = (self.scale() / SDL_GetWindowPixelDensity(self.window).max(1.0)).max(1.0);
            let (nw, nh) = (((c.w as f32 * k).round() as u32).clamp(1, 255), ((c.h as f32 * k).round() as u32).clamp(1, 255));
            let mut rgba = vec![0u8; (nw * nh * 4) as usize];
            for y in 0..nh {
                for x in 0..nw {
                    let (sx, sy) = (x * c.w / nw, y * c.h / nh);
                    let (s, d) = (((sy * c.w + sx) * 4) as usize, ((y * nw + x) * 4) as usize);
                    rgba[d..d + 4].copy_from_slice(&c.rgba[s..s + 4]);
                }
            }
            let surface = SDL_CreateSurfaceFrom(nw as c_int, nh as c_int, SDL_PIXELFORMAT_RGBA32, rgba.as_mut_ptr() as *mut c_void, (nw * 4) as c_int);
            if surface.is_null() {
                return;
            }
            let (hx, hy) = (((c.hot.0 as f32 * k) as c_int).min(nw as c_int - 1), ((c.hot.1 as f32 * k) as c_int).min(nh as c_int - 1));
            let cursor = SDL_CreateColorCursor(surface, hx, hy);
            SDL_DestroySurface(surface); // the cursor keeps its own copy
            if !cursor.is_null() {
                SDL_SetCursor(cursor);
                if !self.cursor.is_null() {
                    SDL_DestroyCursor(self.cursor);
                }
                self.cursor = cursor;
            }
        }
    }

    /// Some systems (an X session without an input method) never send text events: then the typed
    /// character is worked out from the key itself (US punctuation).
    fn tick_text(&mut self) {
        if let Some(c) = self.pending_char.take() {
            if !self.text_events && !slotmenu::typed(c.encode_utf8(&mut [0; 4])) {
                if std::env::var_os("S4_INPUT_TRACE").is_some() {
                    eprintln!("text fallback: {c:?}");
                }
                user32::post_message(user32::main_window(), WM_CHAR, c as u32, self.char_lparam);
            }
        }
    }

    /// Scripted input: S4_AUTOCLICK, S4_AUTOKEY, S4_AUTODRAG, S4_FRAME_DUMP, S4_FPS.
    fn tick_scripts(&mut self) {
        let now = self.started.elapsed().as_secs_f32();
        if std::env::var_os("S4_WIN_TRACE").is_some() && (now as u32) != (now - 0.01) as u32 {
            eprintln!("t={now:.1} main window {:#x}", user32::main_window());
        }
        self.click_moved.resize(self.clicks.len(), false);
        for i in 0..self.clicks.len() {
            let (x, y, t, done) = self.clicks[i];
            if !self.click_moved[i] && !done && now >= t - 0.3 {
                self.click_moved[i] = true;
                self.mouse = (x, y);
                user32::set_cursor(x, y);
                self.post_mouse(WM_MOUSEMOVE);
            }
            let kind = self.click_kind.get(i).copied().unwrap_or('l');
            let (bit, vkey, dn, up) = if kind == 'r' { (2, 2, WM_RBUTTONDOWN, WM_RBUTTONUP) } else { (1, 1, WM_LBUTTONDOWN, WM_LBUTTONUP) };
            if !done && now >= t {
                self.clicks[i].3 = true;
                eprintln!("autoclick {kind} at ({x}, {y}): main window {:#x}", user32::main_window());
                self.mouse = (x, y);
                user32::set_cursor(x, y);
                self.post_mouse(WM_MOUSEMOVE);
                if kind != 'm' {
                    self.buttons = bit;
                    user32::set_key(vkey, true);
                    self.post_mouse(dn);
                }
            } else if done && now >= t + 0.25 && self.buttons == bit && kind != 'm' {
                self.buttons = 0;
                user32::set_key(vkey, false);
                self.post_mouse(up);
            }
        }
        for i in 0..self.keys.len() {
            let (k, t, state) = self.keys[i];
            if self.swallows(k) {
                continue;
            }
            let main = user32::main_window();
            if state == 0 && now >= t {
                self.keys[i].2 = 1;
                user32::set_key(k, true);
                if std::env::var_os("S4_HOST_TRACE").is_some() {
                    eprintln!("=== scripted key {k:#x} down");
                }
                user32::post_message(main, WM_KEYDOWN, k as u32, s4_host::dinput::key_lparam(k, true, false));
                if matches!(k, 0x30..=0x39 | 0x20 | 0x1b | 0x0d | 0x08 | 0x09) {
                    user32::post_message(main, WM_CHAR, k as u32, 1);
                } else if matches!(k, 0x41..=0x5a) {
                    user32::post_message(main, WM_CHAR, k as u32 + 32, 1);
                }
            } else if state == 1 && now >= t + 1.5 {
                self.keys[i].2 = 2;
                user32::set_key(k, false);
                user32::post_message(main, WM_KEYUP, k as u32, s4_host::dinput::key_lparam(k, false, false));
            }
        }
        if let (Ok(path), Ok(seq), Some(f)) = (std::env::var("S4_FRAME_DUMP"), std::env::var("S4_FRAME_SEQ"), &self.frame) {
            let times: Vec<f32> = seq.split(',').filter_map(|t| t.trim().parse().ok()).collect();
            self.seq_done.resize(times.len(), false);
            for (i, &t) in times.iter().enumerate() {
                if !self.seq_done[i] && now >= t {
                    self.seq_done[i] = true;
                    let mut out = format!("P6\n{} {}\n255\n", f.w, f.h).into_bytes();
                    for p in f.pixels.chunks_exact(4) {
                        out.extend_from_slice(&[p[0], p[1], p[2]]);
                    }
                    let _ = std::fs::write(format!("{path}.{i}.ppm"), out);
                    // With --hd also the picture put together from it: with texts in the factor's size, and with plainly enlarged ones.
                    if let (Some(hd), true) = (&mut self.hd, std::env::var_os("S3_HD_DUMP").is_some()) {
                        for (name, texts) in [("large", &self.texts[..]), ("doubled", &[])] {
                            let big = hd.apply(f, self.scene, texts, None);
                            let mut out = format!("P6\n{} {}\n255\n", big.w, big.h).into_bytes();
                            out.extend(big.pixels.chunks_exact(4).flat_map(|p| [p[0], p[1], p[2]]));
                            let _ = std::fs::write(format!("{path}.{i}.{name}.ppm"), out);
                        }
                    }
                }
            }
        }
        // S4_PEEK="hexaddr@secs;...": print the guest dword at each address (debugging: what is a flag at a point in time).
        if let Ok(spec) = std::env::var("S4_PEEK") {
            static DONE: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());
            for item in spec.split(';') {
                let Some((a, t)) = item.split_once('@') else { continue };
                let (Ok(addr), Ok(t)) = (u32::from_str_radix(a.trim_start_matches("0x"), 16), t.parse::<f32>()) else { continue };
                let mut done = DONE.lock().unwrap();
                if now >= t && !done.iter().any(|d| d == item) {
                    done.push(item.to_string());
                    if let Some(p) = s4_host::PROCESS.get() {
                        eprintln!("peek {addr:#x} at {t}s: {:#x}", p.mem.r32(addr));
                    }
                }
            }
        }
        // S4_DUMP="hexaddr:hexlen@secs:file;...": write guest memory to a file (debugging: diff the game's state around an action).
        if let Ok(spec) = std::env::var("S4_DUMP") {
            static DONE: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());
            for item in spec.split(';') {
                let Some((range, rest)) = item.split_once('@') else { continue };
                let Some((t, file)) = rest.split_once(':') else { continue };
                let Some((a, l)) = range.split_once(':') else { continue };
                let (Ok(addr), Ok(len), Ok(t)) = (u32::from_str_radix(a, 16), usize::from_str_radix(l, 16), t.parse::<f32>()) else { continue };
                let mut done = DONE.lock().unwrap();
                if now >= t && !done.iter().any(|d| d == item) {
                    done.push(item.to_string());
                    if let Some(p) = s4_host::PROCESS.get() {
                        let _ = std::fs::write(file, p.mem.read_bytes(addr, len));
                    }
                }
            }
        }
        if let (false, Ok(path), Some(f)) = (self.dumped, std::env::var("S4_FRAME_DUMP"), &self.frame) {
            if now >= std::env::var("S4_FRAME_AT").ok().and_then(|v| v.parse().ok()).unwrap_or(0.0) {
                self.dumped = true;
                let mut out = format!("P6\n{} {}\n255\n", f.w, f.h).into_bytes();
                for p in f.pixels.chunks_exact(4) {
                    out.extend_from_slice(&[p[0], p[1], p[2]]);
                }
                let _ = std::fs::write(path, out);
            }
        }
        if std::env::var_os("S4_FPS").is_some() && self.stats.3.elapsed().as_secs_f32() >= 1.0 {
            let (n, t, g, _) = self.stats;
            let (mut w, mut h) = (0, 0);
            unsafe { SDL_GetWindowSizeInPixels(self.window, &mut w, &mut h) };
            // The game's own rate: frames it published (the window draws only the newest of those).
            let published = self.seen - self.seen_at_report;
            self.seen_at_report = self.seen;
            eprintln!("fps: {n} draws ({:.1} ms each) of {g} game frames, {published} published, window {w}x{h}", if n > 0 { t * 1000.0 / n as f64 } else { 0.0 });
            self.stats = (0, 0.0, 0, std::time::Instant::now());
        }
        for i in 0..self.drags.len() {
            let (x0, y0, x1, y1, t, k) = self.drags[i];
            let (bit, vkey, dn, up) = if k == 'r' || k == 'R' { (2, 2, WM_RBUTTONDOWN, WM_RBUTTONUP) } else { (1, 1, WM_LBUTTONDOWN, WM_LBUTTONUP) };
            let dt = now - t;
            if dt < 0.0 || dt > 2.6 {
                continue;
            }
            let f = (dt / 2.0).clamp(0.0, 1.0);
            let pos = (x0 + ((x1 - x0) as f32 * f) as i32, y0 + ((y1 - y0) as f32 * f) as i32);
            if self.buttons & bit == 0 && dt < 0.2 {
                if k == 'R' {
                    // the button goes down as the pointer moves (one read sees both)
                    user32::set_key(vkey, true);
                }
                self.mouse = (x0, y0);
                user32::set_cursor(x0, y0);
                self.post_mouse(WM_MOUSEMOVE);
                self.buttons |= bit;
                user32::set_key(vkey, true);
                self.post_mouse(dn);
            } else if self.buttons & bit != 0 && dt <= 2.0 && k == 'R' {
                // the grabbed pointer of a real right-drag: movement only as DirectInput deltas
                user32::add_mouse_delta(x1 - x0, y1 - y0);
                self.post_mouse(WM_MOUSEMOVE);
            } else if self.buttons & bit != 0 && dt <= 2.0 && pos != self.mouse {
                self.mouse = pos;
                user32::set_cursor(pos.0, pos.1);
                self.post_mouse(WM_MOUSEMOVE);
            } else if self.buttons & bit != 0 && dt > 2.2 {
                if k == 'R' {
                    // still moving as the button goes up (a read then sees the movement and the release together)
                    user32::add_mouse_delta(x1 - x0, y1 - y0);
                }
                self.buttons &= !bit;
                user32::set_key(vkey, false);
                self.post_mouse(up);
            }
        }
    }

    fn frame_waiting(&self) -> bool {
        present::newer_than(self.seen).is_some()
    }

    /// Takes the game's newest frame, if any, and draws when something changed.
    fn tick_video(&mut self) {
        if let Some((seq, f, scene, texts)) = present::newer_with_texts(self.seen) {
            self.scene = scene;
            self.texts = texts;
            self.seen = seq;
            self.stats.2 += 1;
            if self.frame.is_none() {
                say!("erstes Bild nach {:.1} s", "first frame after {:.1} s", self.started.elapsed().as_secs_f32());
            }
            self.frame = Some(self.wide.and_then(|size| wide::below_panel(&f, size)).map_or(f, std::sync::Arc::new));
            if self.hd.is_some() {
                self.spare = self.filtered.take();
            }
            self.filtered = None;
            self.redraw = true;
        }
        // Until the game's first picture (it takes a few seconds to start) show that the program is
        // alive: a Wayland window is only mapped once it has drawn something.
        if self.frame.is_none() {
            self.redraw = true;
        }
        if self.redraw {
            self.redraw = false;
            let t = std::time::Instant::now();
            // S4_NODRAW=1: do not show the picture (to tell the game's speed from the display's).
            if std::env::var_os("S4_NODRAW").is_none() {
                self.draw();
            }
            self.stats.0 += 1;
            self.stats.1 += t.elapsed().as_secs_f64();
        }
    }

    /// Draws the current frame; a successful draw resets the failure streak, a failed one is
    /// counted and handled by the policy in [`App::draw_failed`] (AP 3.4).
    fn draw(&mut self) {
        match self.draw_frame() {
            Ok(()) => self.failures.success(),
            Err((what, error)) => self.draw_failed(what, &error),
        }
    }

    /// One draw of the current frame. `Err` names the first SDL call that reported failure, with
    /// SDL's error text captured at that point. The screen texture is (re)created here when
    /// missing or when the guest picture size changed; a creation failure is a counted error, not
    /// an assert. The relevant SDL return values (update, clear, render, present) are evaluated.
    fn draw_frame(&mut self) -> Result<(), (&'static str, String)> {
        unsafe {
            let Some(source) = self.frame.as_ref().cloned() else {
                // Until the game's first picture (it takes a few seconds to start) show that the
                // program is alive: a Wayland window is only mapped once it has drawn something.
                SDL_SetRenderDrawColor(self.renderer, 0x10, 0x14, 0x18, 255);
                if !SDL_RenderClear(self.renderer) {
                    return Err(("clear", sdl_error()));
                }
                let t = self.started.elapsed().as_secs_f64();
                let factor = self.factor() as f32;
                let (bw, x) = (200.0 * factor, (((t * 0.6).sin() * 0.5 + 0.5) * 600.0 * factor as f64) as f32);
                SDL_SetRenderDrawColor(self.renderer, 0xc8, 0xa8, 0x50, 255);
                if !SDL_RenderFillRect(self.renderer, &SDL_FRect { x, y: 296.0 * factor, w: bw, h: 8.0 * factor }) {
                    return Err(("fill rect", sdl_error()));
                }
                if self.injection.inject() {
                    return Err(("present (injected test failure)", "injected test failure, not an observed error".into()));
                }
                if !SDL_RenderPresent(self.renderer) {
                    return Err(("present", sdl_error()));
                }
                return Ok(());
            };
            // S4_PERF_CSV (AP 4K-01): total draw time from here; without the variable no clock is read.
            let perf_on = perf::enabled();
            let draw_t0 = perf_on.then(std::time::Instant::now);
            // Filter only when a new guest frame arrived; exposes and redraws reuse the cache.
            // --day-night also composes anew when the clock has moved the time of day to another colour.
            let tint = if self.day_night { daynight::now(&gamestate::current()) } else { daynight::DAY };
            let compose_t0 = perf_on.then(std::time::Instant::now);
            let mut composed = false;
            if self.filtered.is_none() || tint != self.tinted_with {
                composed = true;
                self.tinted_with = tint;
                self.filtered = match &mut self.hd {
                    Some(hd) => {
                        hd.tint = tint;
                        Some(hd.apply(source.as_ref(), self.scene, &self.texts, self.spare.take()))
                    }
                    None => {
                        let map = if tint != daynight::DAY { hd::map_picture(self.scene) } else { None };
                        let mut filtered = self.filter.apply(source.as_ref());
                        if let Some(map) = map {
                            map.colour(filtered.get_or_insert_with(|| (*source).clone()), &source, tint);
                        }
                        filtered
                    }
                };
            }
            // The composition time is empty on redraws that reused the cached composed frame.
            let compose_ms = if composed { compose_t0.map(|t| t.elapsed().as_secs_f64() * 1e3) } else { None };
            // Copy out what the draw needs from the composed frame, so the borrow ends before the
            // texture is recreated through &mut self methods; the pixels stay put meanwhile.
            let (fw, fh, pixels) = {
                let frame = self.filtered.as_ref().unwrap_or(source.as_ref());
                (frame.w, frame.h, frame.pixels.as_ptr())
            };
            if self.texture.is_null() || self.shown != (source.w, source.h) {
                self.destroy_texture();
                // Frame pixels are byte-wise RGBA; the selected format stores them in memory order
                // R, G, B on this host (see renderer.rs for the contract, the per-renderer selection
                // and its tests). The blend mode is set explicitly to NONE: an alpha-carrying format
                // (the preferred ABGR8888) would otherwise default to BLEND (SDL_render.c), while
                // the previous fixed XBGR8888 defaulted to NONE — with the guest's contractual
                // alpha 255 both are identical, and NONE keeps today's rendering bit-exact
                // regardless of the format choice (AP 3.5).
                let texture = SDL_CreateTexture(self.renderer, self.frame_format, SDL_TEXTUREACCESS_STREAMING, fw as c_int, fh as c_int);
                if texture.is_null() {
                    return Err(("texture creation", sdl_error()));
                }
                if !SDL_SetTextureBlendMode(texture, SDL_BLENDMODE_NONE) {
                    let e = sdl_error();
                    SDL_DestroyTexture(texture);
                    return Err(("texture blend mode", e));
                }
                self.texture = texture;
                self.holdings.create(renderer::Resource::Texture).expect("holdings invariant: texture creation");
                if std::env::var_os("S4_RENDERER_TRACE").is_some() {
                    eprintln!(
                        "renderer trace: create texture {fw}x{fh} format {} blend none",
                        renderer::format_name(self.frame_format)
                    );
                }
                self.scale.apply(self.texture);
                // Input and cursor coordinates stay in guest pixels; only SDL's render
                // coordinates and the texture use the filtered dimensions.
                self.shown = (source.w, source.h);
                SDL_SetRenderLogicalPresentation(self.renderer, fw as c_int, fh as c_int, self.scale.presentation());
            }
            let t0 = std::time::Instant::now();
            if !SDL_UpdateTexture(self.texture, null(), pixels as *const c_void, (fw * 4) as c_int) {
                return Err(("texture update", sdl_error()));
            }
            let t1 = std::time::Instant::now();
            SDL_SetRenderDrawColor(self.renderer, 0, 0, 0, 255);
            if !SDL_RenderClear(self.renderer) {
                return Err(("clear", sdl_error()));
            }
            if !SDL_RenderTexture(self.renderer, self.texture, null(), null()) {
                return Err(("render texture", sdl_error()));
            }
            let t2 = std::time::Instant::now();
            if self.injection.inject() {
                return Err(("present (injected test failure)", "injected test failure, not an observed error".into()));
            }
            if !SDL_RenderPresent(self.renderer) {
                return Err(("present", sdl_error()));
            }
            if std::env::var_os("S4_DRAW_TRACE").is_some() {
                eprintln!("draw: guest {}x{} -> texture {}x{}, update {:.1} ms, render {:.1} ms, present {:.1} ms", source.w, source.h, fw, fh, (t1 - t0).as_secs_f64() * 1e3, (t2 - t1).as_secs_f64() * 1e3, t2.elapsed().as_secs_f64() * 1e3);
            }
            // S4_PERF_CSV (AP 4K-01): one row per drawn frame, after a successful present.
            if let Some(start) = draw_t0 {
                let (mut ww, mut wh) = (0, 0);
                SDL_GetWindowSizeInPixels(self.window, &mut ww, &mut wh);
                perf::frame(&perf::Frame {
                    seq: self.seen,
                    guest: (source.w, source.h),
                    tex: (fw, fh),
                    win: (ww, wh),
                    compose_ms,
                    update_ms: (t1 - t0).as_secs_f64() * 1e3,
                    render_ms: (t2 - t1).as_secs_f64() * 1e3,
                    present_ms: t2.elapsed().as_secs_f64() * 1e3,
                    total_ms: start.elapsed().as_secs_f64() * 1e3,
                    scene: self.scene,
                });
            }
            Ok(())
        }
    }
}

impl Drop for App {
    /// The cleanup boundary also runs when the app is dropped (normal exit after the guest ended,
    /// or an unwind): texture → cursor → renderer → window. The texture/renderer/window
    /// transitions go through `holdings` (a repeated destroy is a no-op there, a violated
    /// order is loud), the cursor through its null check. Runs on the window thread; the guest
    /// thread is parked in `exit_process` then.
    fn drop(&mut self) {
        self.shutdown();
    }
}

/// `--refresh`: `None` for `auto` (the display's rate), else a fixed rate in Hz.
fn parse_refresh(s: &str) -> Result<Option<f32>, String> {
    match s.trim().to_ascii_lowercase().as_str() {
        "" | "auto" => Ok(None),
        o => match o.parse::<f32>() {
            Ok(hz) if (20.0..=1000.0).contains(&hz) => Ok(Some(hz)),
            _ => Err(tr!("unbekannte Bildrate {o:?}: möglich sind auto oder eine Zahl von 20 bis 1000 (Hz)", "unknown refresh rate {o:?}: use auto or a number of Hz from 20 to 1000")),
        },
    }
}

/// `--output`: `None` for `auto` (the window fits the guest picture to the desktop, as before),
/// else the explicit presentation output size in pixels (AP 4K-03). The guest's logical picture
/// and its coordinates stay unchanged; SDL scales the logical presentation to this output size
/// with the `--scale` mode (letterbox/integer, never stretching or cropping).
fn parse_output(s: &str) -> Result<Option<(i32, i32)>, String> {
    match s.trim().to_ascii_lowercase().as_str() {
        "" | "auto" => Ok(None),
        o => {
            let Some((w, h)) = o.split_once('x') else {
                return Err(tr!(
                    "unbekannte Ausgabegröße {o:?}: möglich sind auto oder <Breite>x<Höhe>, etwa 3840x2160",
                    "unknown output size {o:?}: use auto or <width>x<height>, e.g. 3840x2160"
                ));
            };
            match (w.trim().parse::<i32>(), h.trim().parse::<i32>()) {
                (Ok(w), Ok(h)) if (320..=7680).contains(&w) && (240..=4320).contains(&h) => Ok(Some((w, h))),
                _ => Err(tr!(
                    "unbekannte Ausgabegröße {o:?}: möglich sind auto oder <Breite>x<Höhe> von 320x240 bis 7680x4320",
                    "unknown output size {o:?}: use auto or <width>x<height> from 320x240 to 7680x4320"
                )),
            }
        }
    }
}

/// The steps of `--preset`: name, game resolution, output size. 1080p, WQHD and 4K show the same
/// section of the map (1280x720) and differ only in the size of the finished picture.
const PRESETS: [(&str, &str, &str); 4] = [
    ("original", "auto", "auto"),
    ("1080p", "1280x720", "1920x1080"),
    ("wqhd", "1280x720", "2560x1440"),
    ("4k", "1280x720", "3840x2160"),
];

/// Fills in what `--resolution` and `--output` leave open (pure, unit-tested); both win over the preset.
fn apply_preset(preset: Option<&str>, resolution: Option<String>, output: Option<String>) -> Result<(Option<String>, Option<String>), String> {
    let name = preset.unwrap_or("").trim().to_ascii_lowercase();
    if name.is_empty() {
        return Ok((resolution, output));
    }
    let Some(&(_, r, o)) = PRESETS.iter().find(|p| p.0 == name) else {
        return Err(tr!("unbekannte Stufe {name:?}: möglich sind original, 1080p, wqhd oder 4k", "unknown preset {name:?}: use original, 1080p, wqhd or 4k"));
    };
    Ok((resolution.or_else(|| Some(r.into())), output.or_else(|| Some(o.into()))))
}

/// The window size in pixels (pure, unit-tested). Default (`auto`): the guest picture fitted to
/// the usable desktop, never larger than itself — exactly the behaviour before `--output` existed.
/// With `--output <W>x<H>` (AP 4K-03): that size, capped to the usable desktop bounds, so a 4K
/// request on a smaller monitor yields the largest fitting window instead of one reaching past
/// the screen edge; the `info` row of `S4_PERF_CSV` reports what actually came out. In fullscreen
/// the window size is overridden by the display mode (see `App::new`).
fn window_size(guest: (i32, i32), output: Option<(i32, i32)>, usable: (i32, i32)) -> (i32, i32) {
    match output {
        None => {
            let k = (usable.0 as f64 * 0.9 / guest.0 as f64)
                .min(usable.1 as f64 * 0.9 / guest.1 as f64)
                .min(1.0);
            ((guest.0 as f64 * k).round() as i32, (guest.1 as f64 * k).round() as i32)
        }
        Some((ow, oh)) => (ow.min(usable.0).max(320), oh.min(usable.1).max(240)),
    }
}

/// `S4_AUTOCLICK="x,y@seconds[:l|r|m];..."`: (positions and times, kinds).
fn parse_clicks() -> (Vec<(i32, i32, f32, bool)>, Vec<char>) {
    let mut clicks = Vec::new();
    let mut kinds = Vec::new();
    for c in std::env::var("S4_AUTOCLICK").unwrap_or_default().split(';') {
        let Some((xy, rest)) = c.split_once('@') else { continue };
        let Some((x, y)) = xy.split_once(',') else { continue };
        let (t, kind) = rest.split_once(':').unwrap_or((rest, "l"));
        if let (Ok(x), Ok(y), Ok(t)) = (x.trim().parse(), y.trim().parse(), t.trim().parse()) {
            clicks.push((x, y, t, false));
            kinds.push(kind.chars().next().unwrap_or('l'));
        }
    }
    (clicks, kinds)
}

/// One connected display, as reported by SDL (for `--display`).
struct Display {
    id: SDL_DisplayID,
    name: String,
    bounds: SDL_Rect,
    usable: SDL_Rect,
    primary: bool,
}

/// Lists all connected displays.
fn displays() -> Vec<Display> {
    unsafe {
        let primary = SDL_GetPrimaryDisplay();
        let mut count: c_int = 0;
        let ids = SDL_GetDisplays(&mut count);
        let mut out = Vec::new();
        if !ids.is_null() {
            for i in 0..count as isize {
                let id = *ids.offset(i);
                let name_ptr = SDL_GetDisplayName(id);
                let name = if name_ptr.is_null() {
                    String::new()
                } else {
                    CStr::from_ptr(name_ptr).to_string_lossy().into_owned()
                };
                let mut bounds = SDL_Rect { x: 0, y: 0, w: 0, h: 0 };
                SDL_GetDisplayBounds(id, &mut bounds);
                let mut usable = SDL_Rect { x: 0, y: 0, w: 0, h: 0 };
                SDL_GetDisplayUsableBounds(id, &mut usable);
                out.push(Display { id, name, bounds, usable, primary: id == primary });
            }
            SDL_free(ids as *mut c_void);
        }
        out
    }
}

fn on_off(on: bool) -> &'static str {
    if on { lang::pick("an", "on") } else { lang::pick("aus", "off") }
}

/// The registry, the player's settings and the large graphics are kept here.
fn data_dir() -> std::path::PathBuf {
    std::env::var("XDG_DATA_HOME").map(std::path::PathBuf::from).unwrap_or_else(|_| std::path::PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| "/tmp".into())).join(".local/share")).join("s3-native")
}

fn main() {
    // Opt-in measurement of real runs (AP 4K-01): without S4_PERF_CSV this is a no-op.
    perf::init();
    // First, so that whatever comes before it on the command line is reported in this language too.
    if let Err(wrong) = lang::init(std::env::args().skip(1).skip_while(|a| a != "--lang").nth(1)) {
        say!("unbekannte Sprache {wrong:?}: möglich sind auto, de oder en", "unknown language {wrong:?}: use auto, de or en");
        std::process::exit(2);
    }
    let mut game = None;
    let mut resolution = std::env::var("S3_RESOLUTION").ok();
    let mut scale = std::env::var("S4_SCALE").ok();
    let mut filter = std::env::var("S4_FILTER").ok();
    // Im Gegensatz zu den anderen Optionen bleiben Befehlszeile und Variable hier getrennt,
    // weil ihre Präzedenz Teil des Vertrags ist (renderer::choose).
    let mut renderer_cli = None;
    let mut windowed = std::env::var_os("S3_WINDOWED").is_some();
    let mut display_sel = std::env::var("S3_DISPLAY").ok();
    let mut slot_names = std::env::var("S3_SLOT_NAMES").is_ok_and(|v| v == "1");
    let mut mouse_scroll = std::env::var("S3_MOUSE_SCROLL").is_ok_and(|v| v == "1");
    let mut day_night = std::env::var("S3_DAY_NIGHT").is_ok_and(|v| v == "1");
    let mut refresh = std::env::var("S3_REFRESH").ok();
    let mut output = std::env::var("S4_OUTPUT").ok();
    let mut preset = std::env::var("S3_PRESET").ok();
    let mut hd = std::env::var("S3_HD").is_ok_and(|v| v == "1");
    let mut hd_factor = std::env::var("S3_HD_FACTOR").ok();
    let mut hd_ground = std::env::var("S3_HD_GROUND").ok();
    let mut hd_text = std::env::var("S3_HD_TEXT").ok();
    let mut hd_seasons = hd::Seasons::from_env();
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--scale" => scale = args.next(),
            "--filter" => filter = args.next(),
            "--renderer" => renderer_cli = args.next(),
            "--lang" => _ = args.next(), // see above
            "--resolution" => resolution = args.next(),
            "--display" => display_sel = args.next(),
            "--refresh" => refresh = args.next(),
            "--output" => output = args.next(),
            "--preset" => preset = args.next(),
            "--hd" => hd = true,
            "--hd-factor" => hd_factor = args.next(),
            "--hd-ground" => hd_ground = args.next(),
            "--hd-text" => hd_text = args.next(),
            "--hd-seasons" => hd_seasons.on = true,
            "--windowed" => windowed = true,
            "--slot-names" => slot_names = true,
            "--mouse-scroll" => mouse_scroll = true,
            "--day-night" => day_night = true,
            "-h" | "--help" => {
                print!("{}", lang::pick(lang::HELP_DE, lang::HELP_EN));
                std::process::exit(0);
            }
            _ if a.starts_with("--") => {
                say!("unbekannte Option {a} (siehe --help)", "unknown option {a} (see --help)");
                std::process::exit(2);
            }
            _ => game = Some(a),
        }
    }
    // `--renderer list` is an information query like `--help`: it prints the available SDL render
    // drivers and exits before anything else (options, window, game folder) is set up. The driver
    // list is static in SDL, so this works headless and without SDL_Init.
    let renderer_env = std::env::var("S4_RENDERER").ok();
    let renderer_request = renderer::request(renderer_cli.as_deref(), renderer_env.as_deref());
    if matches!(renderer_request, Ok(renderer::Request::List)) {
        for (i, d) in renderer::drivers().iter().enumerate() {
            println!("renderer {i}: {d}");
        }
        std::process::exit(0);
    }
    if hd_seasons.on && !hd {
        say!("hd: Jahreszeiten brauchen --hd; --hd-seasons bleibt ohne Wirkung", "hd: season graphics need --hd; --hd-seasons is ignored");
    }
    // AP 4K-02: the native enlargement factor of --hd (2 as before, 3 optional). A 2× pack is never read as a native
    // 3× one; missing 3× graphics fall back as documented in hdpack.rs.
    let hd_factor = match hd_factor.as_deref().map(|v| v.trim()) {
        None | Some("") => 2,
        Some(v) => match v.parse::<usize>() {
            Ok(f @ (2 | 3)) => f,
            _ => {
                say!("unbekannter Wert {v:?} für --hd-factor: möglich sind 2 oder 3", "unknown --hd-factor {v:?}: use 2 or 3");
                std::process::exit(2);
            }
        },
    };
    if hd_factor != 2 && !hd {
        say!("hd: --hd-factor braucht --hd; bleibt ohne Wirkung", "hd: --hd-factor needs --hd; it is ignored");
    }
    let scale = Scale::parse(scale.as_deref().unwrap_or("")).unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(2)
    });
    let filter = Filter::parse(filter.as_deref().unwrap_or("")).unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(2)
    });
    let renderer_choice = match renderer_request {
        Ok(renderer::Request::Choose(c)) => c,
        Ok(renderer::Request::List) => unreachable!("list exits above"),
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(2)
        }
    };
    let refresh = parse_refresh(refresh.as_deref().unwrap_or("")).unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(2)
    });
    let (resolution, output) = apply_preset(preset.as_deref(), resolution, output).unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(2)
    });
    // AP 4K-03: the explicit presentation output size (`--output`, `S4_OUTPUT`); `auto` keeps the
    // previous behaviour. The guest's logical picture and coordinates stay unchanged.
    let output = parse_output(output.as_deref().unwrap_or("")).unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(2)
    });
    let sharp_text = match hd_text.as_deref().map(|t| t.trim().to_ascii_lowercase()).as_deref() {
        // S3_HD_CHECK compares with the game's picture, enlarged by the factor.
        None | Some("sharp") => !std::env::var("S3_HD_CHECK").is_ok_and(|v| v == "1"),
        Some("doubled") => false,
        Some(o) => {
            say!("unbekannter Wert {o:?} für --hd-text: möglich sind sharp oder doubled", "unknown --hd-text {o:?}: use sharp or doubled");
            std::process::exit(2);
        }
    };
    let hd_ground = hd_ground.map(|g| {
        hd::Ground::parse(&g).unwrap_or_else(|e| {
            eprintln!("{e}");
            std::process::exit(2)
        })
    });
    if hd && scale == Scale::Integer {
        say!("--hd geht nicht zusammen mit --scale integer; möglich sind pixelart, linear oder nearest", "--hd cannot be combined with --scale integer; use pixelart, linear or nearest");
        std::process::exit(2);
    }
    if hd && filter != Filter::None {
        say!("--hd geht nicht zusammen mit --filter scale2x/hq2x", "--hd cannot be combined with --filter scale2x/hq2x");
        std::process::exit(2);
    }
    if scale == Scale::Integer && filter != Filter::None {
        say!("--filter scale2x/hq2x geht nicht zusammen mit --scale integer; möglich sind pixelart, linear oder nearest", "--filter scale2x/hq2x cannot be combined with --scale integer; use pixelart, linear or nearest");
        std::process::exit(2);
    }
    let game = game.unwrap_or_else(|| "extracted/s3".into());
    let game = std::fs::canonicalize(&game).unwrap_or_else(|e| {
        say!("Spielordner {game}: {e}", "game folder {game}: {e}");
        std::process::exit(2)
    });

    // AP 3.4: opt-in Vulkan validation layer. Runs here, before SDL_Init and before the guest
    // thread is spawned: no other thread exists yet, so the environment write inside is safe
    // (Rust 2024; the safety argument is documented in renderer::validation_env_setup).
    let validation = renderer::validation_env_setup(renderer_choice);
    unsafe {
        SDL_SetHint(SDL_HINT_AUDIO_DEVICE_SAMPLE_FRAMES, c"512".as_ptr());
        SDL_SetHint(SDL_HINT_APP_NAME, c"The Settlers III (native)".as_ptr());
        assert!(SDL_Init(SDL_INIT_VIDEO | SDL_INIT_AUDIO | SDL_INIT_EVENTS), "SDL_Init failed: {}", sdl_error());
    }
    // Report the validation state now that the loader can be asked (read-only).
    renderer::validation_report(&validation);
    audio::register();
    // Monitor auswaehlen (`--display`): list | primary | largest | <index> | <name-teil>
    let all = displays();
    if all.is_empty() {
        say!("kein Monitor gefunden", "no displays found");
        std::process::exit(1);
    }
    if display_sel.as_deref() == Some("list") {
        for (i, d) in all.iter().enumerate() {
            println!("display {i}: {:24} {}x{} at {}+{} {}", d.name, d.bounds.w, d.bounds.h, d.bounds.x, d.bounds.y, if d.primary { "(primary)" } else { "" });
        }
        std::process::exit(0);
    }
    let target: &Display = match display_sel.as_deref() {
        None | Some("") | Some("primary") => all.iter().find(|d| d.primary).unwrap_or(&all[0]),
        Some("largest") => all.iter().max_by_key(|d| d.bounds.w as i64 * d.bounds.h as i64).unwrap(),
        Some(s) => match s.parse::<usize>() {
            Ok(idx) => all.get(idx).unwrap_or_else(|| {
                say!("kein Monitor mit der Nummer {idx} (siehe --display list)", "no display with index {idx} (see --display list)");
                std::process::exit(2)
            }),
            Err(_) => {
                let needle = s.to_lowercase();
                all.iter().find(|d| d.name.to_lowercase().contains(&needle)).unwrap_or_else(|| {
                    say!("kein Monitor passt zu {s:?} (siehe --display list)", "no display matching {s:?} (see --display list)");
                    std::process::exit(2)
                })
            }
        },
    };
    let target_id = target.id;
    say!("Monitor: {} {}x{} bei {}+{} {}", "display: {} {}x{} at {}+{} {}", target.name, target.bounds.w, target.bounds.h, target.bounds.x, target.bounds.y, if target.primary { lang::pick("(Hauptmonitor)", "(primary)") } else { "" });
    let usable = {
        let (w, h) = if target.usable.w > 0 && target.usable.h > 0 {
            (target.usable.w, target.usable.h)
        } else {
            (target.bounds.w, target.bounds.h)
        };
        (w.max(640), h.max(480))
    };
    // The game's own screen modes (its `Resolution` setting: 0, 1, 2); the window fits the desktop.
    let modes = [(640, 480), (800, 600), (1024, 768)];
    let wide = wide::size(resolution.as_deref().unwrap_or(""));
    let mode: Option<usize> = match resolution.as_deref().unwrap_or("auto") {
        _ if wide.is_some() => Some(wide::MODE),
        "keep" => None,
        "auto" => Some(modes.iter().rposition(|&(w, h)| w <= usable.0 && h * 100 <= usable.1 * 95).unwrap_or(0)),
        r => match modes.iter().position(|&(w, h)| format!("{w}x{h}") == r) {
            Some(m) => Some(m),
            None => {
                say!("unbekannte Auflösung {r}: möglich sind 640x480, 800x600, 1024x768, 1072x600 (wide), 1280x720, auto oder keep", "unknown resolution {r}: use 640x480, 800x600, 1024x768, 1072x600 (wide), 1280x720, auto or keep");
                std::process::exit(2)
            }
        },
    };
    let (ww, wh) = wide.map_or_else(|| mode.map_or((800, 600), |m| modes[m]), |(w, h)| (w as i32, h as i32));
    // AP 4K-03: the window size comes from `window_size` — the guest picture fitted to the desktop
    // (default, as before), or the explicit `--output` size capped to the usable desktop.
    let (win_w, win_h) = window_size((ww, wh), output, usable);
    if let Some((ow, oh)) = output {
        if (win_w, win_h) != (ow, oh) {
            say!(
                "Ausgabegröße {ow}×{oh} passt nicht auf den Monitor; das Fenster wird {win_w}×{win_h} (sichtbar in der info-Zeile von S4_PERF_CSV)",
                "output size {ow}×{oh} does not fit the display; the window becomes {win_w}×{win_h} (visible in the info row of S4_PERF_CSV)"
            );
        } else {
            say!(
                "Ausgabegröße {ow}×{oh}: das logische Bild bleibt unverändert, SDL skaliert es mit --scale (Letterbox, kein Stretching/Cropping)",
                "output size {ow}×{oh}: the logical picture stays unchanged, SDL scales it with --scale (letterbox, no stretching/cropping)"
            );
        }
    }
    if filter != Filter::None {
        say!("Filter: {} (Textur {}-fach; Koordinaten des Spiels unverändert)", "filter: {} (texture scale {}x; guest coordinates unchanged)", filter.name(), filter.factor());
    }
    let mut app = App::new((win_w, win_h), scale, filter, renderer_choice, !windowed, wide, target_id, output);
    app.refresh = refresh;
    app.follow_refresh();
    app.perf_info("start");
    if hd {
        app.hd = Some(hd::Composer::new(hd_ground, std::env::var_os("S3_HD_DIR").map_or_else(|| data_dir().join("hd"), Into::into), hd_seasons, hd_factor));
    }
    if mouse_scroll {
        app.scroll = Some((mousescroll::Drag::new(), mousescroll::Wheel::default()));
    }
    if day_night {
        app.day_night = true;
    }
    s4_host::kernel32::exit_in_front_end();
    std::thread::Builder::new()
        .name("guest-main".into())
        .stack_size(256 << 20)
        .spawn(move || {
            let mut w = s4_host::World::new(&[("S3.EXE", lifted_s3main::dispatch), ("ir50_32.dll", lifted_ir50::dispatch)]);
            let data = data_dir();
            s4_host::user32::activation_messages(true);
            // The game asks for a bold "MS Sans Serif" (a thin bitmap font): the regular weight of a TrueType face is closer.
            s4_host::text::use_regular_face();
            s4_host::fs::set_root("C:\\S3");
            s4_host::fs::init(&game, &data);
            s4_host::registry::enable(data.join("registry.txt"), &game, "C:\\S3");
            if let Some(m) = mode {
                s4_host::registry::set_dword("HKLM\\SOFTWARE\\Bluebyte\\Siedler3\\1.0\\General", "Resolution", m as u32);
            }
            let path = game.join("S3.EXE");
            let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            // Experiment: the timer's reset must not discard an outstanding render acknowledgement.
            if std::env::var("S3_KEEP_RENDER_ACK").as_deref() == Ok("1") {
                if slotnames::sha256_hex(&bytes) == slotmenu::EXE_SHA256 {
                    s4_host::kernel32::preserve_pending_event_at(0x52313d, 0x42cfad);
                    eprintln!("render acknowledgement experiment: on");
                } else {
                    eprintln!("render acknowledgement experiment: unsupported S3.EXE; off");
                }
            }
            w.load("S3.EXE", &bytes);
            // The Indeo 5 codec of the game's movies.
            match std::fs::read(game.join("ir50_32.dll")) {
                Ok(b) => {
                    w.load("ir50_32.dll", &b);
                }
                Err(e) => say!("ir50_32.dll: {e} (Filme werden übersprungen)", "ir50_32.dll: {e} (movies are skipped)"),
            }
            // The sizes the lifted code reads instead of its constants; needed without widescreen too.
            for (i, v) in wide::slots(wide).into_iter().enumerate() {
                w.mem().w32(wide::SLOTS + 4 * i as u32, v);
            }
            w.mem().w32(wide::HEIGHT_SLOT, wide::height(wide));
            w.link();
            w.build_dispatch_ranges();
            if std::env::var_os("S4_MISSING").is_some() {
                for m in w.missing() {
                    eprintln!("missing import: {m}");
                }
            }
            // The rows of the save menu's list of slots: needed without the option too.
            let named = slot_names && slotmenu::enable(&bytes);
            for (i, v) in slotmenu::layout(named).into_iter().enumerate() {
                w.mem().w32(slotmenu::LAYOUT + 4 * i as u32, v);
            }
            let watched = mouse_scroll && gamestate::enable(&bytes);
            // S3_CLOCK_TRACE alone turns the clock trace on as well; without the env var this changes nothing.
            let clock_traced = gamestate::clock_tracing() && gamestate::enable_clock_trace(&bytes);
            let day_night_on = day_night && gamestate::enable_day_night(&bytes);
            let large = hd && hd::enable(&bytes);
            if day_night_on {
                hd::enable_night();
            }
            // The season graphics need the clock, which look() reads only while gamestate is on (a fixed season needs none).
            if large && hd_seasons.needs_clock() && !gamestate::enable_seasons(&bytes) {
                say!("hd: Die Uhr für die Jahreszeiten ließ sich nicht einschalten", "hd: season graphics clock could not be enabled");
            }
            #[cfg(target_env = "gnu")]
            if large {
                // Whole pictures come and go all the time; from the heap, small blocks between them would keep their memory for good.
                unsafe { libc::mallopt(libc::M_MMAP_THRESHOLD, 1 << 20) };
            }
            if large && sharp_text {
                s4_host::sharptext::enable(hd_factor);
                // The panel on the left: its frame and the ivy on it reach into the rectangles of the texts.
                s4_host::text::keep_margin(s4_host::text::Column { sides: (8, 168), margin: 8, least: 0.9 });
            }
            if named || watched || clock_traced || large || day_night_on {
                s4_x86::set_hook(gamestate::on_hook);
            }
            w.attach_all();
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| w.run_program()));
            match r {
                Ok(code) => say!("das Spiel endete mit Code {code}", "the game exited with {code}"),
                Err(p) => {
                    if let Some(j) = p.downcast_ref::<s4_x86::GuestJump>() {
                        say!("ein Sprung nach {:#x} fand kein Ziel", "a jump to {:#x} found no owner", j.target);
                    } else if let Some(s) = p.downcast_ref::<String>() {
                        say!("das Spiel ist stehen geblieben: {s}", "the game stopped: {s}");
                    } else if let Some(s) = p.downcast_ref::<&str>() {
                        say!("das Spiel ist stehen geblieben: {s}", "the game stopped: {s}");
                    }
                }
            }
            s4_host::kernel32::exit_process(0);
        })
        .expect("guest thread");
    let mut typing = autotype::Script::from_env();
    let mut ev = std::mem::MaybeUninit::<SDL_Event>::zeroed();
    let code = loop {
        unsafe {
            let wait = if app.frame_waiting() { 0 } else { 4 };
            if SDL_WaitEventTimeout(ev.as_mut_ptr(), wait) {
                app.handle(&mut *ev.as_mut_ptr());
                while SDL_PollEvent(ev.as_mut_ptr()) {
                    app.handle(&mut *ev.as_mut_ptr());
                }
            }
        }
        app.tick_text();
        app.tick_scripts();
        typing.tick(app.started.elapsed().as_secs_f32(), app.window, app.renderer);
        app.tick_scroll();
        slotmenu::watch();
        app.update_cursor();
        app.tick_video();
        if let Some(code) = s4_host::kernel32::exit_code() {
            break code;
        }
    };
    // The guest has ended (its thread is parked in exit_process): run the explicit cleanup
    // boundary on the window thread — texture → cursor → renderer → window — before the process
    // ends, instead of leaving teardown to process exit (AP 3.4).
    drop(app);
    std::process::exit(code);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refresh_option() {
        assert_eq!(parse_refresh(""), Ok(None));
        assert_eq!(parse_refresh("Auto"), Ok(None));
        assert_eq!(parse_refresh("60"), Ok(Some(60.0)));
        assert_eq!(parse_refresh("74.99"), Ok(Some(74.99)));
        for bad in ["0", "19", "1001", "NaN", "fast"] {
            assert!(parse_refresh(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn preset_fills_in_only_what_is_open() {
        let s = |v: &str| Some(v.to_string());
        assert_eq!(apply_preset(None, None, None), Ok((None, None)));
        assert_eq!(apply_preset(Some(""), s("keep"), None), Ok((s("keep"), None)));
        assert_eq!(apply_preset(Some("original"), None, None), Ok((s("auto"), s("auto"))));
        assert_eq!(apply_preset(Some("1080p"), None, None), Ok((s("1280x720"), s("1920x1080"))));
        assert_eq!(apply_preset(Some(" WQHD "), None, None), Ok((s("1280x720"), s("2560x1440"))));
        assert_eq!(apply_preset(Some("4K"), None, None), Ok((s("1280x720"), s("3840x2160"))));
        assert_eq!(apply_preset(Some("4k"), s("1024x768"), None), Ok((s("1024x768"), s("3840x2160"))));
        assert_eq!(apply_preset(Some("4k"), None, s("auto")), Ok((s("1280x720"), s("auto"))));
        assert!(apply_preset(Some("8k"), None, None).is_err());
        // Every preset must name values the two options accept.
        for (name, r, o) in PRESETS {
            assert!(r == "auto" || wide::size(r).is_some(), "{name}");
            assert!(parse_output(o).is_ok(), "{name}");
        }
    }

    #[test]
    fn output_option() {
        assert_eq!(parse_output(""), Ok(None));
        assert_eq!(parse_output("Auto"), Ok(None));
        assert_eq!(parse_output("3840x2160"), Ok(Some((3840, 2160))));
        assert_eq!(parse_output("2560x1440"), Ok(Some((2560, 1440))));
        assert_eq!(parse_output("1280x720"), Ok(Some((1280, 720))));
        assert_eq!(parse_output(" 1920x1080 "), Ok(Some((1920, 1080))));
        for bad in ["4k", "3840", "3840x", "x2160", "0x0", "100x100", "7681x4321", "abcxdef", "3840*2160"] {
            assert!(parse_output(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn window_size_default_fits_the_desktop_like_before() {
        // Without --output the behaviour is exactly what the inline k-factor computed before:
        // the guest picture fitted to 90% of the usable desktop, never larger than itself.
        assert_eq!(window_size((1280, 720), None, (1920, 1080)), (1280, 720));
        assert_eq!(window_size((1280, 720), None, (2560, 1440)), (1280, 720));
        assert_eq!(window_size((800, 600), None, (1920, 1080)), (800, 600));
        // A guest picture larger than the desktop is scaled down to 90% of it.
        assert_eq!(window_size((1920, 1080), None, (1280, 720)), (1152, 648));
        // 1024x768 on a 1920x1080 desktop: k = min(1920*0.9/1024, 1080*0.9/768, 1) = min(1.69, 1.27, 1) = 1.
        assert_eq!(window_size((1024, 768), None, (1920, 1080)), (1024, 768));
    }

    #[test]
    fn window_size_explicit_output_is_capped_to_the_desktop() {
        // A 4K request with a usable area of exactly 3840x2160 yields that size. Note: the real
        // usable area can be smaller than the monitor's pixel size (panel/taskbar), so a windowed
        // 4K request is then capped below 3840x2160; full screen reaches 4K through the display
        // mode chosen by SDL_GetClosestFullscreenDisplayMode, not through this window size.
        assert_eq!(window_size((1280, 720), Some((3840, 2160)), (3840, 2160)), (3840, 2160));
        // On a smaller desktop the request is capped to the usable bounds (documented, and the
        // info row of S4_PERF_CSV reports the truth) — no window reaching past the screen edge.
        assert_eq!(window_size((1280, 720), Some((3840, 2160)), (2560, 1440)), (2560, 1440));
        assert_eq!(window_size((1280, 720), Some((3840, 2160)), (1920, 1080)), (1920, 1080));
        // A request smaller than the desktop is honoured as-is.
        assert_eq!(window_size((1280, 720), Some((2560, 1440)), (3840, 2160)), (2560, 1440));
        assert_eq!(window_size((800, 600), Some((1600, 900)), (1920, 1080)), (1600, 900));
        // Each dimension is capped independently; a 4:3 request on a 16:9 desktop keeps its width
        // and loses height (SDL letterboxes the logical picture, so nothing is distorted).
        assert_eq!(window_size((800, 600), Some((1600, 1200)), (1920, 1080)), (1600, 1080));
        // The minimum window size is kept even on a tiny desktop.
        assert_eq!(window_size((800, 600), Some((3840, 2160)), (300, 200)), (320, 240));
    }

    /// Regression test (AP 4K-01) for the perf metadata row after a controlled renderer switch:
    /// after a successful switch `App::fallback_renderer` must write exactly one `info` row with
    /// `reason=renderer switch` naming the renderer SDL reports after the switch, ordered before
    /// the next frame row; when no backend of the chain can be created, no switch row may appear.
    ///
    /// The scenario runs in a subprocess of this test binary (marker variable below): `S4_PERF_CSV`
    /// is read once per process (perf::enabled), the SDL video driver once at SDL_Init, and
    /// `App::new`/`draw_failed` end the process on unrecoverable errors — none of that may disturb
    /// the parallel test harness or depend on test order. The child uses the SDL dummy video driver
    /// (headless) with `SDL_RENDER_DRIVER=software` and drives the real
    /// draw → draw_failed → fallback_renderer path through the existing present-injection hook and
    /// `present::publish`/`tick_video`, with a synthetic guest frame.
    ///
    /// Proven: the row is emitted by the real switch code path (not a source-text check), carries
    /// the post-switch renderer name read back from SDL, stands before the following frame row,
    /// and is absent when every remaining chain entry fails to create (policy exit code 1).
    /// Not proven: a backend change on real GPUs/displays — under the dummy driver only the
    /// software backend is creatable, so the switch recreates the software renderer on the same
    /// window (the tried-list is pinned so the chain deterministically ends there); no statement
    /// about real hardware, visuals or timing.
    #[test]
    fn renderer_switch_perf_info_row() {
        const CHILD: &str = "S4_TEST_PERF_SWITCH_CHILD";
        if let Some(scenario) = std::env::var_os(CHILD) {
            perf_switch_scenario(scenario.to_str().unwrap_or(""));
            return;
        }
        // The scenario CSVs live next to the test executable (the cargo target directory), not in
        // the system temp: they are short-lived build artifacts, and this does not depend on a
        // writable system temp (a quota-filled tmpfs would break the test). Unique per process,
        // removed after the run.
        let dir = std::env::current_exe().unwrap().parent().unwrap().join(format!("s3play-perf-switch-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for scenario in ["success", "failure"] {
            let csv = dir.join(format!("{scenario}.csv"));
            let out = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "tests::renderer_switch_perf_info_row", "--nocapture", "--test-threads=1"])
                .env(CHILD, scenario)
                .env("SDL_VIDEODRIVER", "dummy")
                .env("SDL_RENDER_DRIVER", "software")
                .env("S4_PERF_CSV", &csv)
                // Hermetic child: nothing else from the caller's environment may steer its draw path.
                .env_remove("SDL_FRAMEBUFFER_ACCELERATION")
                .env_remove("S4_RENDERER_INJECT_PRESENT_FAIL")
                .env_remove("S4_NODRAW")
                .env_remove("S4_RENDERER_TRACE")
                .env_remove("S4_DRAW_TRACE")
                .env_remove("S4_INPUT_TRACE")
                .env_remove("S4_VSYNC")
                .env_remove("S4_TITLE")
                .env_remove("S4_AUTODRAG")
                .env_remove("S4_AUTOKEY")
                .env_remove("S4_AUTOCLICK")
                .env_remove("S4_FPS")
                .output()
                .expect("spawn child");
            let stdout = String::from_utf8_lossy(&out.stdout);
            let stderr = String::from_utf8_lossy(&out.stderr);
            let text = std::fs::read_to_string(&csv).unwrap_or_default();
            let rows: Vec<&str> = text.lines().collect();
            let switch_rows: Vec<usize> = rows.iter().enumerate().filter(|(_, r)| r.contains("reason=renderer switch")).map(|(i, _)| i).collect();
            let frame_rows: Vec<usize> = rows.iter().enumerate().filter(|(_, r)| r.starts_with("frame,")).map(|(i, _)| i).collect();
            match scenario {
                "success" => {
                    assert!(out.status.success(), "child failed: {}\nstdout:\n{stdout}\nstderr:\n{stderr}", out.status);
                    // The child reports the renderer SDL actually created for the switch. The
                    // harness prints "test <name> ... " without a newline, so the marker can share
                    // its line — search for the substring, not a line prefix.
                    let name = stdout
                        .split("PERF_SWITCH_RESULT switched_to=")
                        .nth(1)
                        .and_then(|rest| rest.lines().next())
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .unwrap_or_else(|| panic!("child reported no switched-to renderer; status={}\nstdout:\n{stdout}\nstderr:\n{stderr}", out.status));
                    assert!(!name.is_empty(), "empty renderer name");
                    assert_eq!(switch_rows.len(), 1, "exactly one switch row expected:\n{text}");
                    let row = rows[switch_rows[0]];
                    assert!(row.contains(&format!("reason=renderer switch renderer={name} ")), "switch row must name the new renderer {name:?}: {row}");
                    // Ordering: start row, a frame row from before the switch, the switch row,
                    // then a frame row drawn on the new renderer — the switch row precedes it.
                    let start = rows.iter().position(|r| r.contains("reason=start")).expect("no start row");
                    assert!(frame_rows.len() >= 2, "frame rows before and after the switch expected:\n{text}");
                    assert!(
                        start < frame_rows[0] && frame_rows[0] < switch_rows[0] && switch_rows[0] < *frame_rows.last().unwrap(),
                        "row order wrong:\n{text}"
                    );
                }
                "failure" => {
                    assert_eq!(out.status.code(), Some(1), "the exhausted chain must end with exit code 1\nstdout:\n{stdout}\nstderr:\n{stderr}");
                    assert!(rows.iter().any(|r| r.contains("reason=start")), "perf was on, the start row must exist:\n{text}");
                    assert!(!frame_rows.is_empty(), "the frame drawn before the failures must be recorded:\n{text}");
                    assert!(switch_rows.is_empty(), "no switch row on failed creation:\n{text}");
                }
                _ => unreachable!(),
            }
        }
        std::fs::remove_dir_all(&dir).ok();
    }

    /// The child side of [`renderer_switch_perf_info_row`], run in a fresh process with
    /// `SDL_VIDEODRIVER=dummy`, `SDL_RENDER_DRIVER=software` and `S4_PERF_CSV` set by the parent.
    /// `scenario` is "success" or "failure"; anything else is a usage error.
    fn perf_switch_scenario(scenario: &str) {
        assert!(matches!(scenario, "success" | "failure"), "unknown scenario {scenario:?}");
        unsafe {
            assert!(SDL_Init(SDL_INIT_VIDEO | SDL_INIT_EVENTS), "SDL_Init failed: {}", sdl_error());
        }
        perf::init();
        let mut app = App::new((800, 600), Scale::PixelArt, Filter::None, Choice::Auto, false, None, SDL_DisplayID(0), None);
        app.perf_info("start");
        // Set the tried-list and the injection BEFORE the first draw, so the present numbering is
        // exact (PresentInjection counts the presents since its creation): draw 1 presents #1 and
        // succeeds, draws 2..=6 present #2..#6 and fail injected.
        match scenario {
            "success" => {
                // Pin the tried-list so the chain deterministically ends at the software backend,
                // the one renderer the dummy driver always creates (opengl/vulkan need a GL
                // context / Vulkan surface it does not provide; gpu is skipped as uncertain
                // headless). Which backend was active before does not matter: the row must name
                // the renderer active after the switch, read back from SDL below.
                app.renderer_tried = vec![Choice::Auto, Choice::Gpu];
                app.injection = renderer::PresentInjection::parse("2-6");
            }
            "failure" => {
                // Every remaining chain entry fails to create under the dummy driver: opengl and
                // vulkan cannot be created on a dummy window, gpu and software are marked as
                // tried — the chain is exhausted after the two real creation failures and the
                // policy ends the process with code 1 before any switch row could be written.
                app.renderer_tried = vec![Choice::Auto, Choice::Gpu, Choice::Software];
                app.injection = renderer::PresentInjection::parse("2-100");
            }
            _ => unreachable!(),
        }
        // A synthetic opaque guest frame through the real publication path; the dummy driver
        // presents it without any real hardware.
        let frame = || present::Frame { w: 800, h: 600, pixels: vec![255; 800 * 600 * 4] };
        present::publish(frame());
        app.tick_video(); // draw 1: present #1 succeeds -> frame row (seq 1)
        assert_eq!(app.failures.consecutive(), 0, "the first draw must succeed");
        if scenario == "success" {
            // The existing injection hook: presents 2..=6 fail; the 5th consecutive failure
            // (DRAW_FAILURE_LIMIT) triggers the controlled switch inside draw_failed at draw 6.
            for _ in 2..=renderer::DRAW_FAILURE_LIMIT + 1 {
                present::publish(frame());
                app.tick_video();
            }
            let after = unsafe { renderer::name(app.renderer) };
            println!("PERF_SWITCH_RESULT switched_to={after}");
            // The next draw presents on the new renderer -> frame row after the switch row.
            present::publish(frame());
            app.tick_video();
            assert_eq!(app.failures.consecutive(), 0, "the draw after the switch must succeed");
        } else {
            for _ in 2..=renderer::DRAW_FAILURE_LIMIT + 1 {
                present::publish(frame());
                app.tick_video();
            }
            panic!("the exhausted chain must exit with code 1 inside draw_failed");
        }
    }
}
