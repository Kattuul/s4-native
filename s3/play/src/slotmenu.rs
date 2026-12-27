//! `--slot-names`: naming the save slots in the game's own save menu (single player), and the names in its load list.
//!
//! The lifted game calls `on_hook` at four instructions (`--hook` in `tools/lift_s3.sh`), on its own thread. The window's thread
//! passes key and text events through `key` and `typed`. `slotnames.rs` holds what is typed and the file with the names.
//! Without the option nothing is registered and the game behaves as it always did.

use crate::lang::{pick, say};
use crate::slotnames::{self, Editor, Key, Phase, SLOTS};
use crate::wide;
use s4_host::shims::guest_call;
use s4_x86::Cpu;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

/// The addresses below are those of this S3.EXE only.
pub const EXE_SHA256: &str = "00a925cfdcfc3349b5d0f3b8a4c312f01b813e363b4464f6f3d6de17804d950b";

/// The save menu's loop over its eight slots is done (`esi`: the menu object).
const MENU_FILLED: u32 = 0x52_e413;
/// The save menu looks at a click (`esi`: the menu object, `[esp+0x10]`, `ebp`: position in the menu's units).
const MENU_CLICK: u32 = 0x52_e679;
/// Once per pass of the game's main loop (`ebp`: the menu object).
pub const FRAME: u32 = 0x53_dcc6;
/// The load list has filled in a row (`ebp`: the row, `ebx`: the list's data, `[esp+0x14]`: the table).
const LIST_ROW: u32 = 0x47_be0a;

/// String assignment from a C string: `ecx` is the string object.
const STRING_ASSIGN: u32 = 0x41_3d70;
/// String release: `ecx` is the string object, argument 1.
const STRING_FREE: u32 = 0x40_2170;
/// Sets a table cell: `ecx` is the table, arguments row, column, string object.
const TABLE_SET: u32 = 0x42_45c0;
/// Saves the game: `ecx` is the menu object, arguments 0 and the slot from 1; `al` is 1 if it worked.
const SAVE_GAME: u32 = 0x50_ac40;

/// In the menu object: two strings of 16 bytes per slot, and the pointer to the panel's state.
const LINES: u32 = 0x250;
const PANEL: u32 = 0x3a0;
/// In the panel's state.
const PAGE: u32 = 0x2_d284;
const SUBPAGE: u32 = 0x2_d298;
const REDRAW: u32 = 0x2_d27c;
const PAGE_SAVE: u32 = 7;
const SUB_SLOTS: u32 = 2;
const SUB_SAVED: u32 = 3;
const SUB_FAILED: u32 = 4;

/// The menu's list of slots is laid out in rows of 3, 4 or 5 pixels (640x480, 800x600 and widescreen, 1024x768). A slot
/// has two lines of text; the lifted code reads the rows from one slot to the next and the row the list ends at from
/// guest memory (`--imm-from` in `tools/lift_s3.sh`), behind the widescreen values.
pub const LAYOUT: u32 = wide::SLOTS + 4 * wide::COUNT as u32;
/// Rows from one slot to the next: the original's, and one more to tell the slots apart. More does not fit: the last slot
/// then ends at the row where the lowest entries of the game's other menus end.
const STEP: u32 = 7;
const NAMES_STEP: u32 = 8;
/// The row the game counts from for the first slot.
const START: u32 = 0x22;
/// The top row of the first slot's text as clicks are counted, and the rows of a slot's two lines.
const TEXT_TOP: i32 = 29;
const TEXT_ROWS: i32 = 7;

/// The values from [`LAYOUT`] on; without `--slot-names` the original's constants.
pub fn layout(slot_names: bool) -> [u32; 2] {
    let step = if slot_names { NAMES_STEP } else { STEP };
    [step, START + step * SLOTS as u32]
}

/// The slot whose text is at a position in the menu's units; none between two slots.
fn slot_at(x: i32, y: i32) -> Option<usize> {
    let row = y - TEXT_TOP;
    let (slot, rest) = (row.div_euclid(NAMES_STEP as i32), row.rem_euclid(NAMES_STEP as i32));
    ((3..=0x25).contains(&x) && (0..SLOTS as i32).contains(&slot) && rest < TEXT_ROWS).then_some(slot as usize)
}

/// The first line of a slot without a saved game.
const EMPTY_LINE: &[u8] = b"-------------";
/// The game's main loop has stopped for longer than this: the typing ends (the menu may be gone).
const STALLED: Duration = Duration::from_millis(1500);
const CARET: char = '|';

struct Menu {
    editor: Editor,
    names: [Option<String>; SLOTS],
    /// The game's own two lines per slot.
    lines: [[Vec<u8>; 2]; SLOTS],
    /// The slot whose lines show the typing at the moment.
    shown: Option<usize>,
    beat: Option<Instant>,
    list_names: Option<[Option<String>; SLOTS]>,
}

static ON: AtomicBool = AtomicBool::new(false);
static MENU: Mutex<Option<Menu>> = Mutex::new(None);

fn menu() -> MutexGuard<'static, Option<Menu>> {
    MENU.lock().unwrap_or_else(|e| e.into_inner())
}

fn trace(s: impl FnOnce() -> String) {
    static T: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *T.get_or_init(|| std::env::var_os("S3_SLOT_TRACE").is_some()) {
        eprintln!("slot names: {}", s());
    }
}

/// Turns the feature on, if `exe` is the S3.EXE the addresses belong to. Returns whether it is on.
pub fn enable(exe: &[u8]) -> bool {
    if slotnames::sha256_hex(exe) != EXE_SHA256 {
        say!("--slot-names: andere Fassung der S3.EXE; das Speichermenü bleibt, wie es ist", "--slot-names: another version of S3.EXE; the save menu stays as it is");
        return false;
    }
    *menu() = Some(Menu { editor: Editor::default(), names: Default::default(), lines: Default::default(), shown: None, beat: None, list_names: None });
    s4_host::text::use_code_page_1252();
    ON.store(true, Ordering::Release);
    say!("Slotnamen: an", "slot names: on");
    true
}

// ---- the window's thread ----


/// True: the key is for the name; the game must not see it.
pub fn key(k: Key) -> bool {
    if !ON.load(Ordering::Acquire) {
        return false;
    }
    let mut g = menu();
    let Some(m) = g.as_mut() else { return false };
    let before = m.editor.phase();
    let kept = m.editor.key(k);
    let after = m.editor.phase();
    trace(|| format!("key {:#x} down={} repeat={} kept={kept} {before:?} -> {after:?}", k.vk, k.down, k.repeat));
    kept
}

/// True: the text is for the name (or belongs to a key the game did not get).
pub fn typed(s: &str) -> bool {
    ON.load(Ordering::Acquire) && menu().as_mut().is_some_and(|m| m.editor.typed(s, fits))
}

/// A name is being typed.
pub fn typing() -> bool {
    ON.load(Ordering::Acquire) && menu().as_ref().is_some_and(|m| m.editor.active())
}

pub fn focus_lost() {
    cancel("focus lost");
}

/// Called at every turn of the window's loop: the keys must not stay locked if the menu is gone.
pub fn watch() {
    if ON.load(Ordering::Acquire) && menu().as_ref().is_some_and(|m| m.editor.active() && m.editor.phase() != Phase::Saving && m.beat.is_none_or(|b| b.elapsed() > STALLED)) {
        cancel("the game's loop has stopped");
    }
}

fn cancel(why: &str) {
    if let Some(m) = menu().as_mut().filter(|m| m.editor.active()) {
        m.editor.cancel();
        trace(|| format!("typing ended: {why}"));
    }
}

/// Whether a name and the caret fit a line of the menu at each of the game's screen sizes (Arial, 12, 16 and 20 pixels high).
fn fits(name: &str) -> bool {
    line_fits(&format!("{name}{CARET}"))
}

fn line_fits(line: &str) -> bool {
    use s4_host::{gdi, text};
    thread_local! {
        static DCS: Vec<(u32, i32)> = [(12, 108), (16, 144), (20, 180)].map(|(height, width)| {
            let font = gdi::new_handle(gdi::Object::Font { height, weight: 0, italic: false, face: "Arial".into() });
            let dc = gdi::new_handle(gdi::Object::Dc { bitmap: None });
            gdi::update_state(dc, |s| s.font = font);
            (dc, width)
        }).to_vec();
    }
    DCS.with(|d| d.iter().all(|&(dc, width)| text::extent(dc, line).0 <= width))
}

// ---- the game's thread ----

fn save_dir() -> PathBuf {
    s4_host::fs::host_path("C:\\S3\\Save")
}

/// Reads a string object of the game.
fn get_string(c: &Cpu, object: u32) -> Vec<u8> {
    let (p, len) = (c.mem.r32(object + 4), c.mem.r32(object + 8));
    if p == 0 { Vec::new() } else { c.mem.read_bytes(p, len.min(256) as usize) }
}

/// Sets a string object of the game; the game copies the text into memory of its own.
fn set_string(c: &mut Cpu, object: u32, text: &[u8]) {
    let esp = c.esp;
    c.esp -= (text.len() as u32 + 4) & !3;
    let p = c.esp;
    for (i, &b) in text.iter().chain(&[0]).enumerate() {
        c.mem.w8(p + i as u32, b);
    }
    c.ecx = object;
    guest_call(c, STRING_ASSIGN, &[p]);
    c.esp = esp;
}

/// The lifted code is at one of the hooked instructions (see `gamestate::on_hook`).
pub fn on_hook(c: &mut Cpu, addr: u32) {
    if !ON.load(Ordering::Acquire) {
        return;
    }
    match addr {
        MENU_FILLED => filled(c),
        MENU_CLICK => click(c),
        FRAME => frame(c),
        LIST_ROW => list_row(c),
        _ => {}
    }
}

fn filled(c: &mut Cpu) {
    let object = c.esi;
    let names = slotnames::load(&save_dir());
    let lines: [[Vec<u8>; 2]; SLOTS] = std::array::from_fn(|i| std::array::from_fn(|l| get_string(c, line_of(object, i, l))));
    let mut lines = lines;
    for (i, l) in lines.iter_mut().enumerate() {
        let line: String = l[1].iter().map(|&b| b as char).collect();
        if let Some(t) = slotnames::short_time_line(&line, line_fits).filter(|t| *t != line).and_then(|t| slotnames::encode(&t)) {
            set_string(c, line_of(object, i, 1), &t);
            l[1] = t;
        }
    }
    if let Some(m) = menu().as_mut() {
        m.editor.cancel();
        m.editor.dirty = false;
        m.editor.occupied = std::array::from_fn(|i| slotnames::save_exists(&save_dir(), i) || lines[i][0] != EMPTY_LINE);
        m.shown = None;
        m.names = names.clone();
        m.lines = lines;
        trace(|| format!("menu filled, occupied {:?}, {} names", m.editor.occupied, names.iter().flatten().count()));
    }
    for (i, n) in names.iter().enumerate() {
        if let Some(t) = n.as_deref().and_then(slotnames::encode) {
            set_string(c, line_of(object, i, 0), &t);
        }
    }
}

fn line_of(object: u32, slot: usize, line: usize) -> u32 {
    object + LINES + 0x20 * slot as u32 + 0x10 * line as u32
}

/// The game would save at once, and where the slots were without the wider spacing: it gets a click beside the slots
/// instead, and the typing begins if there is a slot.
fn click(c: &mut Cpu) {
    let (x, y) = (c.mem.r32(c.esp + 0x10) as i32, c.ebp as i32);
    if c.mem.r32(c.esi + 0x78) != 0 || !(3..=0x25).contains(&x) {
        return;
    }
    c.mem.w32(c.esp + 0x10, 0);
    let Some(slot) = slot_at(x, y) else { return };
    if let Some(m) = menu().as_mut() {
        let name = m.names[slot].clone().unwrap_or_default();
        m.editor.open(slot, &name);
        m.beat = Some(Instant::now());
        trace(|| format!("typing in slot {}", slot + 1));
    }
}

fn frame(c: &mut Cpu) {
    let object = c.ebp;
    let panel = c.mem.r32(object + PANEL);
    let here = panel != 0 && c.mem.r32(panel + PAGE) == PAGE_SAVE && c.mem.r32(panel + SUBPAGE) == SUB_SLOTS;
    let save = {
        let mut g = menu();
        let Some(m) = g.as_mut() else { return };
        m.beat = Some(Instant::now());
        if !here && m.editor.active() {
            m.editor.cancel();
            trace(|| "typing ended: the menu was left".into());
        }
        m.editor.begin_save(|slot| slotnames::save_exists(&save_dir(), slot))
    };
    if let Some((slot, name)) = save {
        save_game(c, object, panel, slot, &name);
    }
    show(c, object);
}

fn save_game(c: &mut Cpu, object: u32, panel: u32, slot: usize, name: &str) {
    c.ecx = object;
    let saved = guest_call(c, SAVE_GAME, &[0, slot as u32 + 1]) & 0xff == 1;
    c.mem.w32(panel + SUBPAGE, if saved { SUB_SAVED } else { SUB_FAILED });
    c.mem.w32(panel + REDRAW, 1);
    if saved {
        // As the game's own click does afterwards.
        c.mem.w32(0x7d_eb50, 0);
        c.mem.w32(0x7d_fd50, c.mem.r32(0x7d_fd48));
        if let Err(e) = slotnames::store(&save_dir(), slot, name) {
            say!("Slotnamen: Das Spiel ist gespeichert, sein Name nicht: {e}", "slot names: the game is saved, its name is not: {e}");
        }
    }
    trace(|| format!("slot {} saved={saved}", slot + 1));
    let names = slotnames::load(&save_dir());
    if let Some(m) = menu().as_mut() {
        m.names = names;
        m.editor.end_save(saved);
    }
}

/// Brings the lines of the menu up to date.
fn show(c: &mut Cpu, object: u32) {
    let mut set: Vec<(usize, [Vec<u8>; 2])> = Vec::new();
    {
        let mut g = menu();
        let Some(m) = g.as_mut() else { return };
        if !std::mem::take(&mut m.editor.dirty) {
            return;
        }
        let slot = m.editor.slot();
        let text = match m.editor.phase() {
            Phase::Edit => Some([format!("{}{CARET}", m.editor.text()), pick("Enter: OK  Esc: Abbr.", "Enter: OK  Esc: Back").into()]),
            Phase::Confirm => Some([pick("Überschreiben?", "Overwrite?").into(), pick("Enter: Ja  Esc: Nein", "Enter: Yes  Esc: No").into()]),
            _ => None,
        };
        let now = text.is_some().then_some(slot);
        if let Some(old) = m.shown.filter(|_| m.shown != now) {
            let first = m.names[old].as_deref().and_then(slotnames::encode).unwrap_or_else(|| m.lines[old][0].clone());
            set.push((old, [first, m.lines[old][1].clone()]));
        }
        if let Some(t) = text {
            set.push((slot, t.map(|s| slotnames::encode(&s).unwrap_or_default())));
        }
        m.shown = now;
    }
    for (slot, lines) in set {
        for (l, t) in lines.iter().enumerate() {
            set_string(c, line_of(object, slot, l), t);
        }
    }
    let panel = c.mem.r32(object + PANEL);
    if panel != 0 {
        c.mem.w32(panel + REDRAW, 1);
    }
}

/// The load list: the slot's name instead of the map's. The list is sorted and drawn later; the row keeps its file.
fn list_row(c: &mut Cpu) {
    let (row, data) = (c.ebp, c.ebx);
    let table = c.mem.r32(c.esp + 0x14);
    let file = get_string(c, c.mem.r32(data + 0xd0) + row * 0x10);
    let slot = slotnames::slot_of_file(&String::from_utf8_lossy(&file));
    let name = {
        let mut g = menu();
        let Some(m) = g.as_mut() else { return };
        if row == 0 || m.list_names.is_none() {
            m.list_names = Some(slotnames::load(&save_dir()));
        }
        slot.and_then(|s| m.list_names.as_ref()?[s].clone())
    };
    let Some(text) = name.as_deref().and_then(slotnames::encode) else { return };
    trace(|| format!("load list row {row}: named"));
    c.esp -= 0x10;
    let object = c.esp;
    c.mem.fill(object, 0, 0x10);
    set_string(c, object, &text);
    c.ecx = table;
    guest_call(c, TABLE_SET, &[row, 1, object]);
    c.ecx = object;
    guest_call(c, STRING_FREE, &[1]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn without_the_option_the_list_has_the_original_layout() {
        assert_eq!(layout(false), [7, 0x5a]);
    }

    #[test]
    fn the_wider_list_has_eight_slots_and_ends_with_the_menu() {
        let [step, end] = layout(true);
        assert_eq!((START..end).step_by(step as usize).count(), SLOTS);
        // The game draws the last slot's second line 2 rows higher and 4 rows tall; its lowest entries end at row 92.
        assert!(end - step - 2 + 4 <= 92);
    }

    #[test]
    fn a_slot_is_hit_where_its_text_is() {
        for slot in 0..SLOTS {
            // The game's rows: the name 3 rows above the second line, both drawn 2 rows higher and 4 rows tall.
            let second = (START + NAMES_STEP * slot as u32) as i32 - 2;
            for y in second - 3..second + 4 {
                assert_eq!(slot_at(20, y), Some(slot), "row {y}");
            }
            assert_eq!(slot_at(20, second + 4), None, "below slot {}", slot + 1);
        }
        assert_eq!(slot_at(20, TEXT_TOP - 1), None);
        assert_eq!((slot_at(2, 30), slot_at(3, 30), slot_at(0x25, 30), slot_at(0x26, 30)), (None, Some(0), Some(0), None));
    }
}
