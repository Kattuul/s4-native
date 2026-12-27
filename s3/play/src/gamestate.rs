//! What the game is doing, as `--mouse-scroll` needs to know it: read by the game's own thread once per turn of its map loop, at an
//! instruction the lifter has put a hook on (`tools/lift_s3.sh`).

use crate::lang::say;
use crate::mousescroll::Game;
use crate::{slotmenu, slotnames};
use s4_x86::Cpu;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

/// Without a turn of the loop for this long no map is on the screen.
const GONE: Duration = Duration::from_millis(500);

/// The object of the map loop (ebp at the hook): the game's data, whether it is paused, whether the chat line is open (one byte).
const DATA: u32 = 0x3a0;
const PAUSED: u32 = 0x220;
const CHAT: u32 = 0x408;
/// In the game's data: the camera and the clock.
const CAMERA: u32 = 0x2_d25c;
const CLOCK: u32 = 0x2_d2d8;
/// The map position of the last order or of what the pointer was over (for the trace; it does not tell the two apart).
const ORDER: u32 = 0x2_d2e4;
/// The kind of settlers selected (-1: none) and how many there are of each kind (16 bits each; for the trace).
const KIND: u32 = 0x7d_fd68;
const COUNTS: u32 = 0x7a_d620;
/// The clock at the last press of the right button, and the registry's `ScrollMode`.
const PRESSED_AT: u32 = 0x7d_fd70;
const SCROLL_MODE: u32 = 0x7d_fd80;

static ON: AtomicBool = AtomicBool::new(false);
static SEEN: Mutex<Option<(Instant, Game)>> = Mutex::new(None);

/// Turns it on, if `exe` is the S3.EXE the addresses belong to. Returns whether it is on.
pub fn enable(exe: &[u8]) -> bool {
    if slotnames::sha256_hex(exe) != slotmenu::EXE_SHA256 {
        say!("--mouse-scroll: andere Fassung der S3.EXE; die Maus arbeitet wie immer", "--mouse-scroll: another version of S3.EXE; the mouse works as ever");
        return false;
    }
    ON.store(true, Ordering::Release);
    say!("Scrollen mit der Maus: an", "mouse scroll: on");
    true
}

/// Turns the clock trace on, if `exe` is the S3.EXE the addresses belong to. Returns whether it is on.
pub fn enable_clock_trace(exe: &[u8]) -> bool {
    if slotnames::sha256_hex(exe) != slotmenu::EXE_SHA256 {
        eprintln!("S3_CLOCK_TRACE: another version of S3.EXE; no clock trace");
        return false;
    }
    ON.store(true, Ordering::Release);
    eprintln!("clock trace: on");
    true
}

/// Turns the clock reading for `--day-night` on, if `exe` is the S3.EXE the addresses belong to. Returns whether it is on.
pub fn enable_day_night(exe: &[u8]) -> bool {
    if slotnames::sha256_hex(exe) != slotmenu::EXE_SHA256 {
        say!("--day-night: andere Fassung der S3.EXE; Tag und Nacht entfallen", "--day-night: another version of S3.EXE; no day-night tint");
        return false;
    }
    ON.store(true, Ordering::Release);
    say!("Tag und Nacht: an (experimentell)", "day-night: on (experimental)");
    true
}

/// Turns the clock reading on for the season graphics (`hd.rs`), if `exe` is the S3.EXE the addresses belong to.
/// Returns whether it is on. Like the clock trace, this only reads; nothing of the game's state changes.
pub fn enable_seasons(exe: &[u8]) -> bool {
    if slotnames::sha256_hex(exe) != slotmenu::EXE_SHA256 {
        say!("Jahreszeiten: andere Fassung der S3.EXE; keine Grafiken nach Jahreszeit", "season graphics: another version of S3.EXE; no season graphics");
        return false;
    }
    ON.store(true, Ordering::Release);
    say!("Jahreszeiten: an, sie folgen der Spieluhr", "season graphics: on, the season follows the clock");
    true
}

/// The lifted code is at one of the hooked instructions.
pub fn on_hook(c: &mut Cpu, addr: u32) {
    if [crate::hd::BEFORE, crate::hd::AFTER, crate::hd::TEXT_CLEAR, crate::hd::TEXT_PAINT, crate::hd::PREVIEW_PAINT, crate::hd::BUTTON_PAINT].contains(&addr) {
        return crate::hd::on_hook(c, addr);
    }
    if addr == slotmenu::FRAME && ON.load(Ordering::Acquire) {
        look(c);
    }
    slotmenu::on_hook(c, addr);
}

fn look(c: &Cpu) {
    let object = c.ebp;
    let data = c.mem.r32(object + DATA);
    if data == 0 {
        return;
    }
    let mut seen = SEEN.lock().unwrap_or_else(|e| e.into_inner());
    let frames = seen.map_or(0, |s| s.1.frames).wrapping_add(1);
    let game = Game {
        live: true,
        paused: c.mem.r32(object + PAUSED) != 0,
        chat: c.mem.r8(object + CHAT) != 0,
        scroll_mode: c.mem.r32(SCROLL_MODE),
        frames,
        clock: c.mem.r32(data + CLOCK) as i32,
        pressed_at: c.mem.r32(PRESSED_AT) as i32,
    };
    *seen = Some((Instant::now(), game));
    drop(seen);
    if clock_tracing() {
        static LAST: Mutex<Option<(Instant, i32)>> = Mutex::new(None);
        let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
        let now = Instant::now();
        let (dclock, dt_ms) = last.map_or((0, 0), |(t, c)| (game.clock.wrapping_sub(c), now.duration_since(t).as_millis()));
        *last = Some((now, game.clock));
        drop(last);
        eprintln!("clock trace: frames={} clock={} dclock={} dt_ms={} paused={} pressed_at={}", game.frames, game.clock, dclock, dt_ms, game.paused as i32, game.pressed_at);
    }
    if tracing() {
        static LAST: Mutex<[u32; 6]> = Mutex::new([0; 6]);
        let r = |a| c.mem.r32(data + a);
        let kind = c.mem.r32(KIND);
        let selected = if kind < 0x100 { c.mem.r16(COUNTS + kind * 2) as u32 } else { 0 };
        let now = [r(CAMERA), r(CAMERA + 4), r(ORDER), r(ORDER + 4), game.pressed_at as u32, selected];
        let mut last = LAST.lock().unwrap();
        if *last != now {
            *last = now;
            trace(|| format!("camera ({}, {}) selected {} order ({}, {}) pressed at {} clock {}", now[0] as i32, now[1] as i32, now[5], now[2] as i32, now[3] as i32, now[4] as i32, game.clock));
        }
    }
}

/// The state at the last turn of the map loop.
pub fn current() -> Game {
    match *SEEN.lock().unwrap_or_else(|e| e.into_inner()) {
        Some((at, game)) => Game { live: at.elapsed() < GONE, ..game },
        None => Game::default(),
    }
}

/// Test-only: puts a state where `current()` reads it, seen `ago` in the past (longer than GONE: no map on the
/// screen, whatever `game.live` says — `current()` recomputes that from the time).
#[cfg(test)]
pub fn set_test_game(game: Game, ago: Duration) {
    *SEEN.lock().unwrap_or_else(|e| e.into_inner()) = Some((Instant::now() - ago, game));
}

/// S3_MOUSE_TRACE=1
fn tracing() -> bool {
    static T: OnceLock<bool> = OnceLock::new();
    *T.get_or_init(|| std::env::var_os("S3_MOUSE_TRACE").is_some())
}

/// S3_CLOCK_TRACE=1
pub fn clock_tracing() -> bool {
    static T: OnceLock<bool> = OnceLock::new();
    *T.get_or_init(|| std::env::var_os("S3_CLOCK_TRACE").is_some())
}

pub fn trace(s: impl FnOnce() -> String) {
    if tracing() {
        eprintln!("mouse scroll: {}", s());
    }
}
