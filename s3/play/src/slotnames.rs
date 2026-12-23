//! Names for the save slots, typed in the game's own save menu: the typing itself and the file that keeps the names.
//! Nothing here knows the game or SDL (see `slotmenu.rs` for that), so it can be tested on its own.

use std::collections::HashSet;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

pub const SLOTS: usize = 8;
const ENTER: u8 = 0x0d;
const ESCAPE: u8 = 0x1b;
const BACKSPACE: u8 = 0x08;

/// The characters code page 1252 has at 0x80..=0x9f (0: none).
const CP1252_80: [u16; 32] = [
    0x20ac, 0, 0x201a, 0x0192, 0x201e, 0x2026, 0x2020, 0x2021, 0x02c6, 0x2030, 0x0160, 0x2039, 0x0152, 0, 0x017d, 0, 0, 0x2018, 0x2019, 0x201c, 0x201d,
    0x2022, 0x2013, 0x2014, 0x02dc, 0x2122, 0x0161, 0x203a, 0x0153, 0, 0x017e, 0x0178,
];

/// The code page 1252 byte of a printable character.
pub fn encode_char(ch: char) -> Option<u8> {
    match ch as u32 {
        0xad => None, // the soft hyphen shows nothing
        u @ (0x20..=0x7e | 0xa0..=0xff) => Some(u as u8),
        0 => None,
        u => CP1252_80.iter().position(|&m| m as u32 == u).map(|i| 0x80 + i as u8),
    }
}

/// The second line of a slot ("23.12.26 18:18  Römer") in the first form that fits: the year is the first to go.
pub fn short_time_line(line: &str, fits: impl Fn(&str) -> bool) -> Option<String> {
    let b = line.as_bytes();
    let digits = |r: std::ops::Range<usize>| b.get(r).is_some_and(|d| d.iter().all(u8::is_ascii_digit));
    if !(digits(0..2) && digits(3..5) && digits(6..8) && b[2] == b'.' && b[5] == b'.' && b.get(8) == Some(&b' ')) {
        return None;
    }
    let day = format!("{}{}", &line[..6], &line[8..]);
    [line.to_string(), line.replace("  ", " "), day.clone(), day.replace("  ", " "), day.replace("  ", " ").replacen(". ", " ", 1)].into_iter().find(|l| fits(l))
}

pub fn encode(s: &str) -> Option<Vec<u8>> {
    s.chars().map(encode_char).collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Idle,
    Edit,
    /// "Overwrite?"
    Confirm,
    /// Enter was accepted; the game's thread saves at its next frame.
    Save { confirmed: bool },
    /// The game is writing the file.
    Saving,
}

/// One key event as the window sees it.
#[derive(Clone, Copy)]
pub struct Key {
    pub scancode: u32,
    /// Virtual-key code, 0 if the game knows no such key.
    pub vk: u8,
    pub down: bool,
    pub repeat: bool,
    /// Ctrl or Alt is held: the key is no Enter, Escape or Backspace.
    pub modified: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LastPress {
    Passed,
    /// Kept from the game; its text belongs to the name.
    Typed,
    /// Kept from the game, and its text too (a key held since before the typing began).
    Dropped,
}

pub struct Editor {
    phase: Phase,
    slot: usize,
    text: String,
    pub occupied: [bool; SLOTS],
    /// Keys whose press the game did not get: it must not get their repeats and release either.
    swallowed: HashSet<u32>,
    enter_held: HashSet<u32>,
    last: LastPress,
    /// The menu's text is out of date.
    pub dirty: bool,
}

impl Default for Editor {
    fn default() -> Editor {
        Editor { phase: Phase::Idle, slot: 0, text: String::new(), occupied: [false; SLOTS], swallowed: HashSet::new(), enter_held: HashSet::new(), last: LastPress::Passed, dirty: false }
    }
}

impl Editor {
    pub fn phase(&self) -> Phase {
        self.phase
    }

    pub fn active(&self) -> bool {
        self.phase != Phase::Idle
    }

    pub fn slot(&self) -> usize {
        self.slot
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    fn enter_phase(&mut self, p: Phase) {
        self.phase = p;
        self.dirty = true;
    }

    /// A click on a slot: starts typing there. A click on the slot being typed in keeps the text.
    pub fn open(&mut self, slot: usize, name: &str) {
        if matches!(self.phase, Phase::Save { .. } | Phase::Saving) || slot >= SLOTS {
            return;
        }
        if !self.active() || self.slot != slot {
            self.slot = slot;
            self.text = name.to_string();
        }
        self.last = LastPress::Typed; // a click is no key: text may come without one (input methods)
        self.enter_phase(Phase::Edit);
    }

    /// Ends the typing without saving. Only a save the game has already begun goes on.
    pub fn cancel(&mut self) {
        if self.active() && self.phase != Phase::Saving {
            self.enter_phase(Phase::Idle);
        }
    }

    /// A key event; true: the game must not see it.
    pub fn key(&mut self, k: Key) -> bool {
        if !k.down {
            self.enter_held.remove(&k.scancode);
            return self.swallowed.remove(&k.scancode);
        }
        let first_enter = k.vk == ENTER && !k.repeat && self.enter_held.is_empty();
        if k.vk == ENTER {
            self.enter_held.insert(k.scancode);
        }
        if !self.active() {
            if k.repeat && self.swallowed.contains(&k.scancode) {
                self.last = LastPress::Dropped;
                return true;
            }
            self.swallowed.remove(&k.scancode);
            self.last = LastPress::Passed;
            return false;
        }
        if k.repeat && !self.swallowed.contains(&k.scancode) {
            // Held since before the typing began: the game has the press and must get the release.
            self.last = LastPress::Dropped;
            return true;
        }
        self.swallowed.insert(k.scancode);
        self.last = LastPress::Typed;
        if k.modified {
            return true;
        }
        match (self.phase, k.vk) {
            (Phase::Edit, BACKSPACE) => {
                self.dirty |= self.text.pop().is_some();
            }
            (Phase::Edit, ENTER) if first_enter => {
                let next = if self.occupied[self.slot] { Phase::Confirm } else { Phase::Save { confirmed: false } };
                self.enter_phase(next);
            }
            (Phase::Confirm, ENTER) if first_enter => self.enter_phase(Phase::Save { confirmed: true }),
            (Phase::Edit | Phase::Confirm, ESCAPE) if !k.repeat => self.enter_phase(Phase::Idle),
            _ => {}
        }
        true
    }

    /// Typed text; true: the game must not see it. `fits` tells whether the menu's line has room for a name.
    pub fn typed(&mut self, s: &str, fits: impl Fn(&str) -> bool) -> bool {
        if !self.active() {
            return self.last != LastPress::Passed;
        }
        if self.phase == Phase::Edit && self.last != LastPress::Dropped {
            for ch in s.chars().filter(|&ch| encode_char(ch).is_some()) {
                self.text.push(ch);
                if !fits(&self.text) {
                    self.text.pop();
                    break;
                }
                self.dirty = true;
            }
        }
        true
    }

    /// For the game's thread: the slot and name to save now. A file that has turned up meanwhile is asked about first.
    pub fn begin_save(&mut self, exists: impl Fn(usize) -> bool) -> Option<(usize, String)> {
        let Phase::Save { confirmed } = self.phase else { return None };
        if !confirmed && exists(self.slot) {
            self.occupied[self.slot] = true;
            self.enter_phase(Phase::Confirm);
            return None;
        }
        self.phase = Phase::Saving;
        Some((self.slot, self.text.trim().to_string()))
    }

    pub fn end_save(&mut self, saved: bool) {
        if self.phase == Phase::Saving {
            self.occupied[self.slot] |= saved;
            self.enter_phase(Phase::Idle);
        }
    }
}

/// The slot (from 0) of a saved game's file name, "slot 1.sav" to "slot 8.sav".
pub fn slot_of_file(name: &str) -> Option<usize> {
    let name = name.rsplit(['\\', '/']).next()?.to_ascii_lowercase();
    let n: usize = name.strip_prefix("slot")?.strip_suffix(".sav")?.trim().parse().ok()?;
    (1..=SLOTS).contains(&n).then(|| n - 1)
}

/// What a name belongs to: exactly this saved game. The time is quick to compare; the checksum decides when only the time differs (a copied folder).
#[derive(Clone, Debug, PartialEq, Eq)]
struct Entry {
    size: u64,
    time: u128,
    sum: String,
    name: String,
}

const FILE: &str = "slotnames.txt";
const HEADER: &str = "# Names of the save slots: slot, size, time and SHA-256 of the saved game, name (separated by tabs)";

fn save_file(dir: &Path, slot: usize) -> PathBuf {
    // The game writes "slot 1.sav"; the folder may come from a system that ignores case.
    let wanted = format!("slot{:2}.sav", slot + 1);
    let exact = dir.join(&wanted);
    if exact.exists() {
        return exact;
    }
    let other = std::fs::read_dir(dir).ok().and_then(|d| d.flatten().find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(&wanted)));
    other.map_or(exact, |e| e.path())
}

pub fn save_exists(dir: &Path, slot: usize) -> bool {
    save_file(dir, slot).exists()
}

fn stamp(path: &Path) -> Option<(u64, u128)> {
    let m = std::fs::metadata(path).ok()?;
    Some((m.len(), m.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_nanos()))
}

fn read_entries(dir: &Path) -> [Option<Entry>; SLOTS] {
    let mut out: [Option<Entry>; SLOTS] = Default::default();
    let Ok(bytes) = std::fs::read(dir.join(FILE)) else { return out };
    for line in String::from_utf8_lossy(&bytes).lines() {
        let f: Vec<&str> = line.split('\t').collect();
        let [slot, size, time, sum, name] = f[..] else { continue };
        let (Ok(slot), Ok(size), Ok(time)) = (slot.parse::<usize>(), size.parse(), time.parse()) else { continue };
        if (1..=SLOTS).contains(&slot) && !name.is_empty() && name.chars().count() <= 64 && encode(name).is_some() {
            out[slot - 1] = Some(Entry { size, time, sum: sum.to_string(), name: name.to_string() });
        }
    }
    out
}

/// The names that belong to the saved games as they are now.
pub fn load(dir: &Path) -> [Option<String>; SLOTS] {
    let mut slot = 0;
    read_entries(dir).map(|e| {
        let path = save_file(dir, slot);
        slot += 1;
        let e = e?;
        let (size, time) = stamp(&path)?;
        let same = size == e.size && (time == e.time || std::fs::read(&path).is_ok_and(|b| sha256_hex(&b) == e.sum));
        same.then_some(e.name)
    })
}

/// Notes the name of a game just saved (an empty one: none). The file is replaced as a whole or not at all.
pub fn store(dir: &Path, slot: usize, name: &str) -> std::io::Result<()> {
    let mut entries = read_entries(dir);
    if name.is_empty() && entries[slot].is_none() {
        return Ok(());
    }
    entries[slot] = None;
    if !name.is_empty() {
        let path = save_file(dir, slot);
        let sum = sha256_hex(&std::fs::read(&path)?);
        let (size, time) = stamp(&path).ok_or_else(|| std::io::Error::other("no file time"))?;
        entries[slot] = Some(Entry { size, time, sum, name: name.to_string() });
    }
    let mut text = format!("{HEADER}\n");
    for (i, e) in entries.iter().enumerate() {
        if let Some(e) = e {
            text += &format!("{}\t{}\t{}\t{}\t{}\n", i + 1, e.size, e.time, e.sum, e.name);
        }
    }
    let temp = dir.join(format!("{FILE}.new"));
    let r = std::fs::File::create(&temp).and_then(|mut f| {
        f.write_all(text.as_bytes())?;
        f.sync_all()
    });
    let r = r.and_then(|()| std::fs::rename(&temp, dir.join(FILE)));
    if r.is_err() {
        let _ = std::fs::remove_file(&temp);
    }
    r
}

/// SHA-256 (FIPS 180-4).
pub fn sha256_hex(data: &[u8]) -> String {
    // The constants are the fractional parts of the square and cube roots of the first primes.
    fn root_bits(p: u128, cube: bool) -> u32 {
        // floor(root(p) * 2^32) by bisection
        let (mut lo, mut hi) = (0u128, 1u128 << 37);
        while hi - lo > 1 {
            let mid = (lo + hi) / 2;
            // cube: mid^3 <= p * 2^96 (below 2^111); square: mid^2 <= p * 2^64
            let below = if cube { mid * mid * mid <= p << 96 } else { mid * mid <= p << 64 };
            if below { lo = mid } else { hi = mid }
        }
        lo as u32
    }
    static K: std::sync::OnceLock<([u32; 8], [u32; 64])> = std::sync::OnceLock::new();
    let (init, k) = K.get_or_init(|| {
        let primes: Vec<u128> = (2u128..312).filter(|n| (2..*n).all(|d| n % d != 0)).collect();
        (std::array::from_fn(|i| root_bits(primes[i], false)), std::array::from_fn(|i| root_bits(primes[i], true)))
    });
    let mut h = *init;
    let mut block = |b: &[u8]| {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([b[4 * i], b[4 * i + 1], b[4 * i + 2], b[4 * i + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let mut v = h;
        for i in 0..64 {
            let s1 = v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25);
            let t1 = v[7].wrapping_add(s1).wrapping_add((v[4] & v[5]) ^ (!v[4] & v[6])).wrapping_add(k[i]).wrapping_add(w[i]);
            let s0 = v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22);
            let t2 = s0.wrapping_add((v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]));
            v = [t1.wrapping_add(t2), v[0], v[1], v[2], v[3].wrapping_add(t1), v[4], v[5], v[6]];
        }
        for i in 0..8 {
            h[i] = h[i].wrapping_add(v[i]);
        }
    };
    let mut chunks = data.chunks_exact(64);
    for b in &mut chunks {
        block(b);
    }
    let mut tail = chunks.remainder().to_vec();
    tail.push(0x80);
    while tail.len() % 64 != 56 {
        tail.push(0);
    }
    tail.extend_from_slice(&(data.len() as u64 * 8).to_be_bytes());
    tail.chunks_exact(64).for_each(&mut block);
    h.iter().map(|x| format!("{x:08x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const R: (u32, u8) = (21, 0x52);
    const RET: (u32, u8) = (40, ENTER);
    const PAD: (u32, u8) = (88, ENTER);
    const ESC: (u32, u8) = (41, ESCAPE);
    const BACK: (u32, u8) = (42, BACKSPACE);

    fn ev(e: &mut Editor, k: (u32, u8), down: bool, repeat: bool) -> bool {
        e.key(Key { scancode: k.0, vk: k.1, down, repeat, modified: false })
    }
    fn tap(e: &mut Editor, k: (u32, u8)) {
        assert!(ev(e, k, true, false));
        assert!(ev(e, k, false, false));
    }
    fn short(s: &str) -> bool {
        s.chars().count() <= 18
    }
    fn editing(occupied: bool) -> Editor {
        let mut e = Editor { occupied: [occupied; SLOTS], ..Default::default() };
        e.open(2, "");
        e
    }
    fn folder(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("slotnames-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn types_and_deletes_code_page_1252() {
        let mut e = editing(false);
        assert!(e.typed("rpyÄß€\u{1}\u{7f}Ж漢", short));
        assert_eq!(e.text(), "rpyÄß€");
        tap(&mut e, BACK);
        assert!(ev(&mut e, BACK, true, false) && ev(&mut e, BACK, true, true)); // the repeat deletes too
        assert_eq!(e.text(), "rpy");
        e.typed("0123456789012345678901234567890", short);
        assert_eq!(e.text().chars().count(), 18);
        assert_eq!(encode("Ä€–ÿ"), Some(vec![0xc4, 0x80, 0x96, 0xff]));
        assert_eq!(encode("\t"), None);
    }

    #[test]
    fn empty_slot_saves_with_one_enter() {
        let mut e = editing(false);
        e.typed(" Mein Dorf ", short);
        tap(&mut e, RET);
        assert_eq!(e.phase(), Phase::Save { confirmed: false });
        assert_eq!(e.begin_save(|_| false), Some((2, "Mein Dorf".into())));
        assert!(e.active() && ev(&mut e, R, true, false));
        e.cancel(); // a save under way goes on
        assert_eq!(e.phase(), Phase::Saving);
        e.end_save(true);
        assert!(!e.active() && e.occupied[2]);
        assert_eq!(e.begin_save(|_| false), None);
    }

    #[test]
    fn overwriting_asks_and_ignores_the_repeat() {
        let mut e = editing(true);
        assert!(ev(&mut e, RET, true, false));
        for _ in 0..50 {
            assert!(ev(&mut e, RET, true, true));
        }
        assert_eq!(e.phase(), Phase::Confirm);
        assert!(ev(&mut e, PAD, true, false)); // the other Enter while the first is still held
        assert_eq!(e.phase(), Phase::Confirm);
        ev(&mut e, PAD, false, false);
        ev(&mut e, RET, false, false);
        assert_eq!(e.begin_save(|_| true), None);
        tap(&mut e, RET);
        assert_eq!(e.phase(), Phase::Save { confirmed: true });
        assert!(e.begin_save(|_| true).is_some());
    }

    #[test]
    fn a_file_that_turned_up_is_asked_about() {
        let mut e = editing(false);
        tap(&mut e, RET);
        assert_eq!(e.begin_save(|_| true), None);
        assert_eq!(e.phase(), Phase::Confirm);
    }

    #[test]
    fn escape_and_leaving_never_save() {
        for confirm in [false, true] {
            for leave in [false, true] {
                let mut e = editing(true);
                if confirm {
                    tap(&mut e, RET);
                }
                if leave { e.cancel() } else { tap(&mut e, ESC) }
                assert!(!e.active());
                assert_eq!(e.begin_save(|_| true), None);
            }
        }
        // Enter was accepted, but the game never came to save.
        let mut e = editing(false);
        tap(&mut e, RET);
        e.cancel();
        assert_eq!(e.begin_save(|_| false), None);
    }

    #[test]
    fn another_slot_takes_the_typing_over() {
        let mut e = editing(true);
        e.typed("Alt", short);
        e.open(2, "");
        assert_eq!(e.text(), "Alt");
        tap(&mut e, RET);
        e.open(5, "Name 6");
        assert_eq!((e.phase(), e.slot(), e.text()), (Phase::Edit, 5, "Name 6"));
    }

    #[test]
    fn keys_reach_the_game_whole_or_not_at_all() {
        let mut e = Editor::default();
        assert!(!ev(&mut e, R, true, false)); // pressed before: the game has it
        e.open(0, "");
        assert!(ev(&mut e, R, true, true)); // its repeat is kept back, and types nothing
        assert!(e.typed("r", short));
        assert_eq!(e.text(), "");
        assert!(!ev(&mut e, R, false, false)); // its release gets through
        assert!(ev(&mut e, ESC, true, false));
        assert!(!e.active());
        assert!(ev(&mut e, ESC, true, true)); // still held: nothing of it reaches the game
        assert!(e.typed("x", short));
        assert!(ev(&mut e, ESC, false, false));
        assert!(!ev(&mut e, ESC, true, false)); // the next press is the game's again
        assert!(!e.typed("x", short));
        assert!(!ev(&mut e, ESC, false, false));
    }

    #[test]
    fn modified_keys_do_nothing() {
        let mut e = editing(false);
        assert!(e.key(Key { scancode: RET.0, vk: RET.1, down: true, repeat: false, modified: true }));
        assert_eq!(e.phase(), Phase::Edit);
    }

    #[test]
    fn file_names() {
        assert_eq!(slot_of_file("slot 1.sav"), Some(0));
        assert_eq!(slot_of_file("C:\\S3\\Save\\Slot 8.SAV"), Some(7));
        for s in ["slot 0.sav", "slot 9.sav", "slot x.sav", "andere.sav", "slot 1.sav.bak", ""] {
            assert_eq!(slot_of_file(s), None, "{s}");
        }
    }

    #[test]
    fn names_follow_their_saved_game() {
        let d = folder("follow");
        let sav = d.join("slot 1.sav");
        std::fs::write(&sav, b"one").unwrap();
        std::fs::write(d.join("SLOT 3.SAV"), b"three").unwrap();
        store(&d, 0, "Größe – 1").unwrap();
        store(&d, 2, "Drei").unwrap();
        let n = load(&d);
        assert_eq!((n[0].as_deref(), n[1].as_deref(), n[2].as_deref()), (Some("Größe – 1"), None, Some("Drei")));
        // Only the time differs (a copy): still the same game.
        std::fs::File::options().write(true).open(&sav).unwrap().set_modified(UNIX_EPOCH + std::time::Duration::from_secs(1_000_000)).unwrap();
        assert_eq!(load(&d)[0].as_deref(), Some("Größe – 1"));
        // Overwritten without a name, same size: the name is gone, the other one stays.
        std::fs::write(&sav, b"two").unwrap();
        assert_eq!(load(&d)[0], None);
        assert_eq!(load(&d)[2].as_deref(), Some("Drei"));
        store(&d, 2, "").unwrap();
        assert_eq!(load(&d)[2], None);
        assert_eq!(std::fs::read(&sav).unwrap(), b"two");
        assert!(!d.join("slotnames.txt.new").exists());
        std::fs::remove_file(&sav).unwrap();
        assert_eq!(load(&d), <[Option<String>; SLOTS]>::default());
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn a_broken_file_hinders_nothing() {
        let d = folder("broken");
        std::fs::write(d.join("slot 2.sav"), b"game").unwrap();
        assert_eq!(load(&d)[1], None);
        store(&d, 1, "Gut").unwrap();
        let mut b = std::fs::read(d.join(FILE)).unwrap();
        b.splice(0..0, *b"\xff\xfe\0\t\t\n99\t1\t1\tx\ty\n1\tx\t\t\t\n");
        b.extend_from_slice(b"3\t1\t1\tabc"); // cut off
        std::fs::write(d.join(FILE), b).unwrap();
        assert_eq!(load(&d)[1].as_deref(), Some("Gut"));
        assert!(store(&d, 4, "ohne Spielstand").is_err());
        assert_eq!(load(&d)[1].as_deref(), Some("Gut"));
        assert!(store(&d.join("fehlt"), 1, "x").is_err());
        assert_eq!(load(&d.join("fehlt"))[1], None);
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn sha256_known_values() {
        assert_eq!(sha256_hex(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
        assert_eq!(sha256_hex(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert_eq!(sha256_hex(&vec![b'a'; 1_000_000]), "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0");
    }

    #[test]
    fn second_line_is_shortened_only_as_far_as_needed() {
        let l = "23.12.26 18:18  Römer";
        let max = |n: usize| move |s: &str| s.chars().count() <= n;
        assert_eq!(short_time_line(l, max(30)).unwrap(), l);
        assert_eq!(short_time_line(l, max(20)).unwrap(), "23.12.26 18:18 Römer");
        assert_eq!(short_time_line(l, max(19)).unwrap(), "23.12. 18:18  Römer");
        assert_eq!(short_time_line(l, max(17)).unwrap(), "23.12 18:18 Römer");
        assert_eq!(short_time_line(l, max(5)), None);
        for other in ["", "  Römer", "é3.12.26 18:18", "12/23/26 18:18  Römer", "23.12.26"] {
            assert_eq!(short_time_line(other, max(99)), None);
        }
    }
}
