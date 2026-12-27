//! Opt-in measurement of real game runs (AP 4K-01): `S4_PERF_CSV=<path>` makes the front end write
//! one CSV row per drawn frame, per pack load and per output-state change. Without the variable
//! nothing is timed, written or read additionally; the productive render path is unchanged.
//!
//! One CSV file, one header, three row kinds in the `kind` column:
//! - `info` — the output state SDL reports (renderer, output/window size, logical presentation,
//!   display mode with Hz, VSync readback) at start, on display/mode changes and after a
//!   successful controlled renderer switch (`reason=renderer switch`, before the next frame row);
//!   `detail` carries the key=value pairs, `rss_kb` the resident set size.
//! - `frame` — one drawn frame: guest frame sequence (`seq`), guest/texture/window sizes, the
//!   front-end phases in ms (compose, texture update, render, present, total), the CPU deltas
//!   since the previous frame row (`cpu_proc_ms` whole process, `cpu_guest_ms` all threads except
//!   the window/main thread, i.e. the guest threads plus the audio mixer) and the resident set
//!   size. `compose_ms` is empty on redraws that reuse the cached composed frame.
//! - `pack` — one pack file read on first use (`.s3hd` graphics packs, own ground tiles): `seq` is
//!   the graphics-file number (0 for the own ground), `total_ms` the load time, `detail` names
//!   file, season, bytes and item count.
//!
//! Limits (also in `docs/messgrundlage-4k.md`): the phase times are CPU-side call times around the
//! SDL calls, not GPU completion; `cpu_guest_ms` is the process CPU minus the window thread, so
//! the audio mixer thread is included and a per-guest-thread split is not available; RSS and CPU
//! come from /proc and are empty off Linux. Rows are flushed per row so a timeout-killed run keeps
//! its data. Diagnostic output stays English (AGENTS.md).

use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::OnceLock;

/// The CSV header; writer and tests share it. 17 columns.
pub const HEADER: &str = "kind,seq,guest_w,guest_h,tex_w,tex_h,win_w,win_h,compose_ms,update_ms,render_ms,present_ms,total_ms,cpu_proc_ms,cpu_guest_ms,rss_kb,detail";

/// The 15 columns between `kind` and `detail` (seq .. rss_kb).
const MID: usize = 15;

static CSV_PATH: OnceLock<Option<PathBuf>> = OnceLock::new();
static WRITER: Mutex<Option<BufWriter<File>>> = Mutex::new(None);
/// CPU ticks at the previous frame row (whole process, window/main thread), for the deltas.
static LAST: Mutex<(Option<u64>, Option<u64>)> = Mutex::new((None, None));

/// Whether `S4_PERF_CSV` is set (read once).
pub fn enabled() -> bool {
    CSV_PATH.get_or_init(|| std::env::var_os("S4_PERF_CSV").map(PathBuf::from)).is_some()
}

/// Opens the CSV and writes the header. Call once at program start; without the variable a no-op.
pub fn init() {
    if !enabled() {
        return;
    }
    let path = CSV_PATH.get().unwrap().as_ref().unwrap();
    match File::create(path) {
        Ok(f) => {
            let mut w = BufWriter::new(f);
            let _ = writeln!(w, "{HEADER}");
            *WRITER.lock().unwrap() = Some(w);
        }
        Err(e) => eprintln!("perf: cannot write {}: {e}", path.display()),
    }
}

/// One drawn frame, as the front end measured it.
pub struct Frame {
    /// The guest frame's sequence number (`present::newer_with_texts`); redraws repeat it.
    pub seq: u64,
    /// The guest's own picture size.
    pub guest: (u32, u32),
    /// The composed texture size (after HD/filter).
    pub tex: (u32, u32),
    /// The window size in pixels.
    pub win: (i32, i32),
    /// Composition time; None when the cached composed frame was reused (redraw).
    pub compose_ms: Option<f64>,
    pub update_ms: f64,
    pub render_ms: f64,
    pub present_ms: f64,
    /// The whole draw, from before composition to after present.
    pub total_ms: f64,
    /// The scene number the frame shows.
    pub scene: u64,
}

/// Writes one `frame` row with the CPU deltas since the previous frame row and the current RSS.
pub fn frame(f: &Frame) {
    if !enabled() {
        return;
    }
    let (proc_ms, guest_ms) = cpu_deltas();
    write_row(&make_row("frame", &frame_mid(f, proc_ms, guest_ms, rss_kb()), &format!("scene={}", f.scene)));
}

/// Writes one `info` row; `detail` carries the key=value pairs (already sanitized here).
pub fn info(detail: &str) {
    if !enabled() {
        return;
    }
    let mut mid: [String; MID] = Default::default();
    mid[14] = rss_kb().map(|v| v.to_string()).unwrap_or_default();
    write_row(&make_row("info", &mid, detail));
}

/// Writes one `pack` row for a pack file read on first use. `kind` is "pack" (`.s3hd`) or
/// "ground" (own ground tiles); `seq` is the graphics-file number (0 for the own ground),
/// `file` the file name only, `items` the graphics/tile count.
pub fn load(kind: &str, seq: u64, file: &str, season: Option<&str>, bytes: usize, items: usize, load_ms: f64) {
    if !enabled() {
        return;
    }
    write_row(&make_row(kind, &load_mid(seq, load_ms, rss_kb()), &format!("file={file} season={} bytes={bytes} items={items}", season.unwrap_or("none"))));
}

/// The 15 middle columns of a `pack`/`ground` row (pure, for tests): seq, load time in
/// `total_ms`, RSS; everything else empty.
fn load_mid(seq: u64, load_ms: f64, rss: Option<u64>) -> [String; MID] {
    let mut mid: [String; MID] = Default::default();
    mid[0] = seq.to_string();
    mid[11] = format!("{load_ms:.3}"); // total_ms carries the load time for pack rows
    mid[14] = rss.map(|v| v.to_string()).unwrap_or_default();
    mid
}

/// The 15 middle columns of a `frame` row (pure, for tests).
fn frame_mid(f: &Frame, proc_ms: Option<f64>, guest_ms: Option<f64>, rss: Option<u64>) -> [String; MID] {
    let mut mid: [String; MID] = Default::default();
    mid[0] = f.seq.to_string();
    mid[1] = f.guest.0.to_string();
    mid[2] = f.guest.1.to_string();
    mid[3] = f.tex.0.to_string();
    mid[4] = f.tex.1.to_string();
    mid[5] = f.win.0.to_string();
    mid[6] = f.win.1.to_string();
    mid[7] = f.compose_ms.map(|v| format!("{v:.3}")).unwrap_or_default();
    mid[8] = format!("{:.3}", f.update_ms);
    mid[9] = format!("{:.3}", f.render_ms);
    mid[10] = format!("{:.3}", f.present_ms);
    mid[11] = format!("{:.3}", f.total_ms);
    mid[12] = proc_ms.map(|v| format!("{v:.3}")).unwrap_or_default();
    mid[13] = guest_ms.map(|v| format!("{v:.3}")).unwrap_or_default();
    mid[14] = rss.map(|v| v.to_string()).unwrap_or_default();
    mid
}

/// Builds one CSV row: `kind`, the 15 middle columns, then the sanitized `detail` (17 columns).
fn make_row(kind: &str, mid: &[String; MID], detail: &str) -> String {
    let mut s = String::from(kind);
    for m in mid {
        s.push(',');
        s.push_str(m);
    }
    s.push(',');
    s.push_str(&sanitize(detail));
    s
}

/// Detail text must not break the CSV columns.
fn sanitize(s: &str) -> String {
    s.replace([',', '\n', '\r'], " ")
}

fn write_row(row: &str) {
    if let Some(w) = WRITER.lock().unwrap().as_mut() {
        let _ = writeln!(w, "{row}");
        let _ = w.flush();
    }
}

/// The CPU deltas since the previous sample: (whole process, guest side) in ms. The guest side
/// is the process minus the window thread (the primary thread runs the SDL loop in `main`), so
/// it covers all guest threads plus the audio mixer; see the module docs for the limits.
fn cpu_deltas() -> (Option<f64>, Option<f64>) {
    let proc_now = process_cpu_ticks();
    let main_now = main_thread_ticks();
    let mut last = LAST.lock().unwrap();
    let dp = delta_ms(last.0, proc_now);
    let dm = delta_ms(last.1, main_now);
    last.0 = proc_now;
    last.1 = main_now;
    // Guest side = process minus window thread, never negative.
    let dg = match (dp, dm) {
        (Some(p), Some(m)) => Some((p - m).max(0.0)),
        (Some(p), None) => Some(p),
        _ => None,
    };
    (dp, dg)
}

/// The ms between two tick counts; None when either sample is missing (pure, for tests).
fn delta_ms(prev: Option<u64>, now: Option<u64>) -> Option<f64> {
    match (prev, now) {
        (Some(a), Some(b)) => Some(ticks_to_ms(b.saturating_sub(a))),
        _ => None,
    }
}

#[cfg(target_os = "linux")]
fn read_proc(path: &str) -> Option<String> {
    std::fs::read_to_string(path).ok()
}

/// utime+stime of the whole process, in clock ticks (fields 14/15 of /proc/self/stat).
#[cfg(target_os = "linux")]
fn process_cpu_ticks() -> Option<u64> {
    parse_stat_ticks(&read_proc("/proc/self/stat")?)
}

/// utime+stime of the window thread (the primary thread, tid == pid on Linux), in clock ticks.
#[cfg(target_os = "linux")]
fn main_thread_ticks() -> Option<u64> {
    let pid = unsafe { libc::getpid() };
    parse_stat_ticks(&read_proc(&format!("/proc/self/task/{pid}/stat"))?)
}

#[cfg(not(target_os = "linux"))]
fn process_cpu_ticks() -> Option<u64> {
    None
}

#[cfg(not(target_os = "linux"))]
fn main_thread_ticks() -> Option<u64> {
    None
}

/// Parses fields 14/15 (utime, stime) of a /proc/<pid>/stat line. The comm field (field 2) may
/// contain spaces and parentheses, so the fields are counted from the last ')'.
fn parse_stat_ticks(line: &str) -> Option<u64> {
    let rest = line.rsplit_once(')')?.1;
    let f: Vec<&str> = rest.split_whitespace().collect();
    // rest starts at field 3 (state); utime is field 14 -> index 11, stime field 15 -> index 12.
    Some(f.get(11)?.parse::<u64>().ok()? + f.get(12)?.parse::<u64>().ok()?)
}

/// The resident set size in kB from the VmRSS line of a /proc/<pid>/status text.
fn parse_vm_rss(text: &str) -> Option<u64> {
    text.lines()
        .find_map(|l| l.strip_prefix("VmRSS:"))
        .and_then(|v| v.split_whitespace().next())
        .and_then(|n| n.parse().ok())
}

#[cfg(target_os = "linux")]
fn rss_kb() -> Option<u64> {
    parse_vm_rss(&read_proc("/proc/self/status")?)
}

#[cfg(not(target_os = "linux"))]
fn rss_kb() -> Option<u64> {
    None
}

#[cfg(target_os = "linux")]
fn ticks_to_ms(ticks: u64) -> f64 {
    static HZ: OnceLock<u64> = OnceLock::new();
    let hz = *HZ.get_or_init(|| unsafe { libc::sysconf(libc::_SC_CLK_TCK) }.max(1) as u64);
    ticks as f64 * 1000.0 / hz as f64
}

#[cfg(not(target_os = "linux"))]
fn ticks_to_ms(ticks: u64) -> f64 {
    ticks as f64 * 10.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stat_ticks_counts_from_the_last_parenthesis() {
        // comm (field 2) may contain spaces; utime=42, stime=7 are fields 14/15.
        let line = "1234 (guest main) S 1 1234 1234 0 -1 4194560 100 0 0 0 42 7 0 0 20 0 1 0 100 1000000 100";
        assert_eq!(parse_stat_ticks(line), Some(49));
        assert_eq!(parse_stat_ticks("1234 (weird ) name) S 1 2 3 4 5 6 7 8 9 10 11 12 13 14"), Some(23));
        assert_eq!(parse_stat_ticks("no parenthesis"), None);
        assert_eq!(parse_stat_ticks("1 (x) S 1"), None);
    }

    #[test]
    fn vm_rss_from_status() {
        let text = "Name:\ts3play\nVmPeak:\t 1000 kB\nVmRSS:\t 12345 kB\nVmData:\t 500 kB\n";
        assert_eq!(parse_vm_rss(text), Some(12345));
        assert_eq!(parse_vm_rss("Name:\tx\n"), None);
        assert_eq!(parse_vm_rss("VmRSS:\n"), None);
    }

    #[test]
    fn rows_have_the_header_column_count() {
        assert_eq!(HEADER.split(',').count(), 17);
        let mid: [String; MID] = Default::default();
        let row = make_row("info", &mid, "a,b\nc");
        assert_eq!(row.split(',').count(), 17, "{row}");
        assert!(row.ends_with(",a b c"), "{row}"); // detail sanitized
    }

    #[test]
    fn frame_row_carries_the_phases() {
        let f = Frame {
            seq: 7,
            guest: (800, 600),
            tex: (1600, 1200),
            win: (1280, 720),
            compose_ms: Some(1.5),
            update_ms: 2.0,
            render_ms: 0.5,
            present_ms: 13.0,
            total_ms: 17.0,
            scene: 3,
        };
        let mid = frame_mid(&f, Some(4.0), Some(1.0), Some(999));
        let row = make_row("frame", &mid, "scene=3");
        let cols: Vec<&str> = row.split(',').collect();
        assert_eq!(cols.len(), 17);
        assert_eq!(cols[0], "frame");
        assert_eq!(cols[1], "7");
        assert_eq!((cols[2], cols[3]), ("800", "600"));
        assert_eq!((cols[4], cols[5]), ("1600", "1200"));
        assert_eq!((cols[6], cols[7]), ("1280", "720"));
        assert_eq!(cols[8], "1.500");
        assert_eq!((cols[9], cols[10], cols[11], cols[12]), ("2.000", "0.500", "13.000", "17.000"));
        assert_eq!((cols[13], cols[14], cols[15]), ("4.000", "1.000", "999"));
        assert_eq!(cols[16], "scene=3");
        // A redraw reuses the cached composed frame: compose_ms stays empty.
        let redraw = Frame { seq: 7, guest: (800, 600), tex: (1600, 1200), win: (1280, 720), compose_ms: None, update_ms: 0.0, render_ms: 0.0, present_ms: 0.0, total_ms: 0.0, scene: 3 };
        assert_eq!(frame_mid(&redraw, None, None, None)[7], "");
    }

    #[test]
    fn deltas_need_both_samples() {
        assert_eq!(delta_ms(None, Some(10)), None);
        assert_eq!(delta_ms(Some(10), None), None);
        let ms = delta_ms(Some(100), Some(150)).unwrap();
        assert!(ms > 0.0);
        // A counter reset never yields a negative delta.
        assert_eq!(delta_ms(Some(150), Some(100)).unwrap(), 0.0);
    }

    #[test]
    fn pack_row_puts_load_time_in_total_ms_and_seq_in_seq() {
        let mid = load_mid(13, 8.504, Some(445408));
        let row = make_row("pack", &mid, "file=13.s3hd season=none bytes=120916780 items=824");
        let cols: Vec<&str> = row.split(',').collect();
        assert_eq!(cols.len(), 17, "{row}");
        assert_eq!(cols[0], "pack");
        assert_eq!(cols[1], "13"); // seq
        assert_eq!(cols[12], "8.504"); // total_ms carries the load time
        assert_eq!(cols[13], ""); // cpu_proc_ms stays empty
        assert_eq!(cols[14], ""); // cpu_guest_ms stays empty
        assert_eq!(cols[15], "445408"); // rss_kb
        assert_eq!(cols[16], "file=13.s3hd season=none bytes=120916780 items=824");
    }

    #[test]
    fn disabled_without_the_variable() {
        if std::env::var_os("S4_PERF_CSV").is_none() {
            assert!(!enabled());
        }
    }
}
