//! `--hd`: the objects on the map (buildings, figures, shadows, player colours) in twice or three times the resolution.
//!
//! The game draws its picture as always; nothing it reads or writes changes. At the hooks around its drawing loops this
//! module copies what the picture is made of: the ground, the list of objects in drawing order, and the picture once the
//! objects are on it. The window then puts together a picture of `--hd-factor` times the size (2 by default, 3 optional,
//! AP 4K-02): the ground, the objects from that list, and on top every pixel of the game's finished picture that differs
//! from the copied one (selection, texts, messages, panel), enlarged. A picture without such a list (menus, movies) is
//! enlarged as a whole.
//!
//! Graphics of the factor's size come from pack files made beforehand (`hdpack.rs`); an object without one — including
//! one whose pack declares another factor — is drawn from the game's own graphic, enlarged by the game's rules: then
//! the result is the game's picture, enlarged, bit for bit (`S3_HD_CHECK=1` compares every picture).
//!
//! Texts come with the frame ([`s4_host::sharptext`]): each is taken off the game's picture first, as far as it is still
//! there, and drawn on the finished one with the letters of the factor's size. The running game draws its texts into a 1-bit
//! bitmap and copies the set bits itself; two more hooks follow that.
//!
//! `--day-night` uses the same copied picture, with or without `--hd`, to colour the map and nothing else ([`Scene::colour`]).

use crate::boden::Boden;
use crate::daynight::{self, Tint};
use crate::hdpack::{Large, Packs};
use crate::karte::{self, Karte};
use crate::lang::{self, say, tr};
use crate::season::{self, Season};
use s4_host::present::{self, Frame};
use crate::room::{self, Moved};
use s4_host::sharptext::{self, Placed};
use s4_x86::Cpu;
use s4_x86::mem::Mem;
use std::collections::hash_map::Entry as MapEntry;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering::Relaxed};
use std::sync::{Arc, Mutex, OnceLock};

/// Before the loop that draws the shadows; `ebx` is the drawing object, `edi` the picture object.
pub const BEFORE: u32 = 0x4b_34d1;
/// After the loop that draws the figures and buildings.
pub const AFTER: u32 = 0x4b_366a;

/// The function that clears a rectangle of the texts' 1-bit bitmap, and the one that paints it onto the picture:
/// `ecx` is the drawing object; x, y, width and height are on the stack.
pub const TEXT_CLEAR: u32 = 0x4d_65e0;
pub const TEXT_PAINT: u32 = 0x4d_6740;
/// The functions that draw a graphic onto a panel, from anywhere in the function that draws the panel on the left: `ecx` points to the
/// graphic; the surface, the place (two 16-bit numbers) and the rectangle to stay inside are on the stack (the last two as
/// pointers for the first one, followed by the brightness and the part of the height).
pub const PREVIEW_PAINT: u32 = 0x5f_adb0;
pub const BUTTON_PAINT: u32 = 0x5f_64c0;
const PANEL_CODE: std::ops::Range<u32> = 0x4b_4d00..0x4c_7ab0;
/// Wider graphics are the panel itself.
const PANEL_WIDTH: usize = 170;
/// The colour of those texts: 230 of 255 in all channels.
const TEXT_COLOUR: u16 = ((0xe6 * 31 >> 8) << 11 | (0xe6 * 63 >> 8) << 5 | 0xe6 * 31 >> 8) as u16;

const SHADOW: u8 = 0;
const PICTURE: u8 = 1;
const COLOUR: u8 = 2;
/// Where the pictures of the sea's waves lie in file 01.
const WAVES: std::ops::RangeInclusive<u32> = 0x198c5c..=0x19f9ae;

/// Rows of the 8x16 pattern the top of a half-finished building is drawn with.
const PATTERN: u32 = 0x7a_2b58;
/// The height of the screen surface, and the numbers the game darkens with (one per 4 bytes).
const HEIGHT: u32 = 0x73_0f10;
const SHADING: u32 = 0x7e_8dd0;

/// One graphic of the game, decoded.
struct Sprite {
    file: u8,
    offset: u32,
    kind: u8,
    h: i32,
    x: i32,
    y: i32,
    /// Where each row's runs start (`h + 1` entries).
    rows: Vec<u32>,
    /// Column, length, start in `data`.
    runs: Vec<(u16, u16, u32)>,
    /// Pixels of a picture, palette indices of a player colour, nothing for a shadow.
    data: Vec<u16>,
}

#[derive(Clone, Copy)]
struct Entry {
    sprite: u32,
    kind: u8,
    x: i32,
    y: i32,
    light: u32,
    part: u32,
    palette: u32,
}

/// What one picture of the map is made of.
#[derive(Default)]
pub struct Scene {
    /// The corners of the ground's triangles; empty without tiles for an own ground.
    corners: Karte,
    id: u64,
    /// Only `drawn` was taken, for the night alone: there is nothing to compose large graphics from.
    bare: bool,
    stride: usize,
    height: usize,
    /// Left, top, right, bottom of the map.
    rect: [i32; 4],
    masks: [u32; 5],
    few: [u32; 3],
    chequered: bool,
    phase: i32,
    ground: Vec<u16>,
    drawn: Vec<u16>,
    entries: Vec<Entry>,
    palettes: Vec<[u16; 256]>,
    pattern: [[u8; 16]; 8],
}

/// The file of a graphic that lies in none.
const NO_FILE: u8 = u8::MAX;

#[derive(Default)]
struct Store {
    /// The start addresses of the graphics files the sprites were found with.
    starts: Vec<u32>,
    by_address: HashMap<(u32, u8), u32>,
    by_place: HashMap<(u8, u32, u8), u32>,
    sprites: Vec<Arc<Sprite>>,
    building: Option<Scene>,
    done: Vec<Arc<Scene>>,
    next: u64,
}

static STORE: OnceLock<Mutex<Store>> = OnceLock::new();
/// The player's switch (while the program runs).
static SHARP: AtomicBool = AtomicBool::new(true);
/// `--hd`: the scenes are taken with everything the large graphics need.
static LARGE: AtomicBool = AtomicBool::new(false);
/// `--day-night`: the night needs the map's picture of every scene, with the large graphics switched off too.
static NIGHT: AtomicBool = AtomicBool::new(false);
/// There are tiles for an own ground: only then the scenes need its corners.
static CORNERS: AtomicBool = AtomicBool::new(false);

/// Starts the taking of scenes; false if this is not the S3.EXE whose addresses are known.
pub fn enable(exe: &[u8]) -> bool {
    if crate::slotnames::sha256_hex(exe) != crate::slotmenu::EXE_SHA256 {
        say!("hd: andere Fassung der S3.EXE, das Bild wird nur vergrößert", "hd: unknown EXE, the picture is only enlarged");
        return false;
    }
    LARGE.store(true, Relaxed);
    STORE.set(Mutex::new(Store::default())).is_ok()
}

/// Starts the taking of the map's pictures for `--day-night` ([`Scene::colour`]), with or without `--hd` (call [`enable`] first).
/// The caller has checked the S3.EXE (`gamestate::enable_day_night`).
pub fn enable_night() {
    NIGHT.store(true, Relaxed);
    STORE.get_or_init(Default::default);
}

/// The map's picture in the scene `id`, if it is still kept: only a few are, so take it before slow work on the frame.
pub fn map_picture(id: u64) -> Option<Arc<Scene>> {
    let store = STORE.get()?.lock().unwrap_or_else(|e| e.into_inner());
    store.done.iter().find(|s| s.id == id).cloned()
}

/// A 16-bit colour of the game as a pixel of a [`Frame`].
fn expand(v: u16) -> u32 {
    let (r, g, b) = (v as u32 >> 11, (v as u32 >> 5) & 63, v as u32 & 31);
    (r << 3 | r >> 2) | (g << 2 | g >> 4) << 8 | (b << 3 | b >> 2) << 16 | 0xff00_0000
}

impl Scene {
    /// Whether the scene fits a frame of this size, and the frame still shows it. A menu without a new map picture
    /// leaves too little of it.
    fn on(&self, src: &[u32], (w, h): (usize, usize)) -> bool {
        if self.stride < w || self.height < h || self.rect[2] as usize > w || self.rect[3] as usize > h {
            return false;
        }
        let [l, t, r, b] = self.rect.map(|v| v as usize);
        let (mut same, mut all) = (0, 0);
        for y in (t..b).step_by(7) {
            for x in (l + y % 5..r).step_by(5) {
                all += 1;
                same += (expand(self.drawn[y * self.stride + x]) == src[y * w + x]) as usize;
            }
        }
        same * 2 >= all
    }

    /// Colours what `f` shows of the map. What the game drew on it afterwards (panel, minimap, windows, texts, pointer)
    /// keeps its colours: there the frame differs from the map's picture. `out` shows `f` one or more times as large.
    pub fn colour(&self, out: &mut Frame, f: &Frame, tint: Tint) {
        let (src, w) = (pixels(&f.pixels), f.w as usize);
        if tint == daynight::DAY || !self.on(src, (w, f.h as usize)) {
            return;
        }
        let k = (out.w / f.w) as usize;
        let [l, t, r, b] = self.rect.map(|v| v as usize);
        let mut runs: Vec<(usize, usize)> = vec![];
        for y in t..b {
            // Neighbouring pixels of the map are coloured together, which is much faster than one by one.
            runs.clear();
            for x in l..r {
                if src[y * w + x] == expand(self.drawn[y * self.stride + x]) {
                    match runs.last_mut() {
                        Some(run) if run.1 == x => run.1 = x + 1,
                        _ => runs.push((x, x + 1)),
                    }
                }
            }
            for line in out.pixels[4 * k * k * w * y..][..4 * k * k * w].chunks_exact_mut(4 * k * w) {
                for &(from, to) in &runs {
                    daynight::colour(&mut line[4 * k * from..4 * k * to], tint);
                }
            }
        }
    }
}

fn low(v: u32) -> i32 {
    v as u16 as i16 as i32
}

/// Reads the graphic at `z`, `offset` bytes into the game's file.
fn decode(m: Mem, z: u32, file: u8, offset: u32, kind: u8) -> Option<Sprite> {
    // The game takes the size as signed and draws nothing of a negative one. A figure's
    // player colour can point into the head of file 03, to 0x48, where the width reads as 0x9630.
    let (w, h) = (m.r16(z + 4) as i16 as i32, m.r16(z + 6) as i16 as i32);
    let (x, y) = (m.r16(z + 8) as i16 as i32, m.r16(z + 10) as i16 as i32);
    if w > 2048 || h > 2048 {
        return None;
    }
    // There are graphics of no size: nothing to draw.
    let h = if w <= 0 { 0 } else { h.max(0) };
    let size = [0, 2, 1][kind as usize];
    let mut at = z + 13 + m.r8(z + 12) as u32;
    at += (offset + (at - z)) & 1;
    let mut s = Sprite { file, offset, kind, h, x, y, rows: vec![0], runs: Vec::new(), data: Vec::new() };
    for _ in 0..h {
        let mut column = 0u32;
        loop {
            let (n, gap) = (m.r8(at) as u32, m.r8(at + 1) as u32);
            at += 2;
            column += gap & 127;
            if column + n > 2048 {
                return None;
            }
            if n > 0 {
                s.runs.push((column as u16, n as u16, s.data.len() as u32));
                match size {
                    2 => s.data.extend((0..n).map(|k| m.r16(at + 2 * k) as u16)),
                    1 => s.data.extend((0..n).map(|k| m.r8(at + k) as u16)),
                    _ => {}
                }
            }
            at += n * size;
            column += n;
            if gap & 128 != 0 {
                break;
            }
        }
        s.rows.push(s.runs.len() as u32);
    }
    Some(s)
}

impl Store {
    /// The graphic at `z`. A figure without a picture can have a player colour whose address is a leftover value,
    /// before all the files: the game finds nothing to draw there, so that it is an empty graphic.
    fn sprite(&mut self, m: Mem, z: u32, kind: u8) -> u32 {
        match self.by_address.entry((z, kind)) {
            MapEntry::Occupied(e) => *e.get(),
            MapEntry::Vacant(e) => {
                let file = self.starts.iter().enumerate().filter(|&(_, &a)| a != 0 && a <= z).max_by_key(|&(_, &a)| a);
                let place = file.map_or((NO_FILE, 0, kind), |(file, start)| (file as u8, z - start, kind));
                let i = match self.by_place.get(&place) {
                    Some(&i) => i,
                    None => {
                        // One graphic that is left out is hardly seen; a picture without its scene flickers.
                        let empty = || Sprite { file: place.0, offset: place.1, kind, h: 0, x: 0, y: 0, rows: vec![0], runs: Vec::new(), data: Vec::new() };
                        let sprite = if file.is_none() {
                            empty()
                        } else {
                            decode(m, z, place.0, place.1, kind).unwrap_or_else(|| {
                                eprintln!("hd: cannot read graphic {:02} {:#x} kind {kind}", place.0, place.1);
                                empty()
                            })
                        };
                        self.sprites.push(Arc::new(sprite));
                        self.by_place.insert(place, self.sprites.len() as u32 - 1);
                        self.sprites.len() as u32 - 1
                    }
                };
                *e.insert(i)
            }
        }
    }

    /// The lists in drawing order: all shadows, then the figures and buildings, each after its player colour.
    fn read(&mut self, c: &Cpu, s: &mut Scene) {
        let (m, o) = (c.mem, c.ebx);
        let table = m.r32(o + 0x5f6b8) + 0x264;
        if (0..70).any(|i| self.starts.get(i as usize) != Some(&m.r32(table + 4 * i))) {
            self.starts = (0..70).map(|i| m.r32(table + 4 * i)).collect();
            self.by_address.clear();
        }
        let mut palettes: Vec<u32> = Vec::new();
        for row in 0..250u32 {
            let mut i = row;
            for _ in 0..m.r32(o + 0x13e74 + 4 * row).min(4000) {
                let e = o + 0x20c + 20 * i;
                let (part, z) = (m.r32(e + 12), m.r32(e + 16));
                if z != 0 && part != 0 {
                    let sprite = self.sprite(m, z, SHADOW);
                    s.entries.push(Entry { sprite, kind: SHADOW, x: low(m.r32(e + 4)), y: low(m.r32(e + 8)), light: 255, part, palette: 0 });
                }
                i = m.r32(e);
            }
        }
        for row in 0..250u32 {
            let mut i = row;
            for _ in 0..m.r32(o + 0x4b148 + 4 * row).min(8000) {
                let e = o + 0x14260 + 28 * i;
                let (part, picture) = (m.r32(e + 16), m.r32(e + 24));
                let j = m.r32(e + 20);
                if j != 0 {
                    let t = o + 0x4b534 + 20 * j;
                    let (p, z) = (m.r32(t + 12), m.r32(t + 16));
                    if z != 0 {
                        let sprite = self.sprite(m, z, COLOUR);
                        // An empty one without a picture is left out, so that the next figure is not taken for its own.
                        if self.sprites[sprite as usize].h > 0 || (picture != 0 && part != 0) {
                            let palette = palettes.iter().position(|&q| q == p).unwrap_or_else(|| {
                                palettes.push(p);
                                s.palettes.push(std::array::from_fn(|k| m.r16(p + 2 * k as u32) as u16));
                                palettes.len() - 1
                            });
                            s.entries.push(Entry { sprite, kind: COLOUR, x: low(m.r32(t + 4)), y: low(m.r32(t + 8)), light: 255, part: 0x10000, palette: palette as u32 });
                        }
                    }
                }
                if picture != 0 && part != 0 {
                    let sprite = self.sprite(m, picture, PICTURE);
                    s.entries.push(Entry { sprite, kind: PICTURE, x: low(m.r32(e + 4)), y: low(m.r32(e + 8)), light: m.r32(e + 12), part, palette: 0 });
                }
                i = m.r32(e);
            }
        }
    }

    /// A scene nobody uses any more, for its buffers.
    fn blank(&mut self) -> Scene {
        while self.done.len() > 3 {
            if let Ok(mut s) = Arc::try_unwrap(self.done.remove(0)) {
                s.entries.clear();
                s.palettes.clear();
                return s;
            }
        }
        Scene::default()
    }
}

fn copy(c: &Cpu, to: &mut Vec<u16>, bytes: usize) {
    to.clear();
    to.extend(c.mem.view(c.mem.r32(c.ebx + 0xa4), bytes).chunks_exact(2).map(|p| u16::from_le_bytes([p[0], p[1]])));
}

/// Says why a picture is only enlarged, the first few times.
fn refused(why: &str) {
    static SAID: AtomicU32 = AtomicU32::new(0);
    if SAID.fetch_add(1, Relaxed) < 5 {
        eprintln!("hd: picture not taken: {why}");
    }
}

/// The lifted code is at the start of [`TEXT_CLEAR`] or [`TEXT_PAINT`].
fn on_text(c: &Cpu, addr: u32) {
    let m = c.mem;
    let bitmap = m.r32(c.ecx + 0x5_f6e0);
    let [x, y, w, h] = [4, 8, 12, 16].map(|k| m.r32(c.esp + k) as i32);
    if bitmap == 0 || x < 0 || y < 0 || w <= 0 || h <= 0 || x + w > 4096 || y + h > 4096 {
        return;
    }
    let (mask, mask_pitch, rect) = (m.r32(bitmap + 0x88), m.r32(bitmap + 0x8c), [x, y, x + w, y + h]);
    if mask == 0 || (x + w - 1) as u32 / 8 >= mask_pitch {
        return;
    }
    if addr == TEXT_CLEAR {
        return sharptext::clear_mask(mask, rect);
    }
    let (target, pitch, height) = (m.r32(c.ecx + 0xec), m.r32(c.ecx + 0x90), m.r32(HEIGHT) as i32);
    if y + h <= height {
        sharptext::stamp(c, &sharptext::Stamp { mask, mask_pitch, rect, target, pitch, height, color: TEXT_COLOUR });
    }
}

/// A graphic on the panel on the left: the preview of a building, or one of the buttons and small pictures.
fn on_graphic(c: &Cpu, addr: u32) {
    let m = c.mem;
    let arg = |i: u32| m.r32(c.esp + 4 + 4 * i);
    let preview = addr == PREVIEW_PAINT;
    // The header of a button's graphic lacks the first four bytes.
    let z = m.r32(c.ecx).wrapping_sub(if preview { 0 } else { 4 });
    let Some(s) = decode(m, z, 0, z & 1, PICTURE) else { return };
    let (w, h) = (m.r16(z + 4) as usize, s.h as usize);
    if w == 0 || h == 0 || !preview && w >= PANEL_WIDTH {
        return;
    }
    let clip = if preview { std::array::from_fn(|i| m.r32(arg(2) + 4 * i as u32) as i32) } else { std::array::from_fn(|i| arg(2 + i as u32) as i32) };
    let part = if preview { arg(4) } else { 0x1_0000 };
    let hidden = if part == 0 || part >= 0x1_0000 { 0 } else { h.saturating_sub((h + 8) * part as usize >> 16) };
    let mut pixels = vec![None; w * h];
    for y in hidden..h {
        for &(x, n, at) in &s.runs[s.rows[y] as usize..s.rows[y + 1] as usize] {
            for i in (0..n as usize).filter(|i| x as usize + i < w) {
                pixels[y * w + x as usize + i] = Some(s.data[at as usize + i]);
            }
        }
    }
    let what = if preview { sharptext::What::Preview } else { sharptext::What::Button };
    let place = if preview { m.r32(arg(1)) } else { arg(1) };
    let (x, y) = (low(place) + s.x, low(place >> 16) + s.y);
    // The panel itself is drawn the same way as a building on it, which does not reach its edges.
    if w >= PANEL_WIDTH && x.max(clip[0]) <= 0 {
        return;
    }
    sharptext::graphic(c, what, m.r32(arg(0) + 0x6c), (x, y), w, &pixels, clip);
}

/// The lifted code is at one of the hooks above.
pub fn on_hook(c: &mut Cpu, addr: u32) {
    if addr == PREVIEW_PAINT || addr == BUTTON_PAINT {
        if sharptext::on() && PANEL_CODE.contains(&c.mem.r32(c.esp)) {
            on_graphic(c, addr);
        }
        return;
    }
    if addr == TEXT_CLEAR || addr == TEXT_PAINT {
        if sharptext::on() {
            on_text(c, addr);
        }
        return;
    }
    let Some(m) = STORE.get() else { return };
    let mut store = m.lock().unwrap_or_else(|e| e.into_inner());
    let m = c.mem;
    if addr == BEFORE {
        store.building = None;
        let bare = !(LARGE.load(Relaxed) && SHARP.load(Relaxed));
        if bare && !NIGHT.load(Relaxed) {
            return;
        }
        let (pitch, data, height) = (m.r32(c.ebx + 0x90) as usize, m.r32(c.ebx + 0xa4), m.r32(HEIGHT) as usize);
        if data == 0 || pitch > 8192 || height > 4096 {
            refused(&format!("data {data:#x}, pitch {pitch}, height {height}"));
            return;
        }
        let mut s = store.blank();
        s.bare = bare;
        s.stride = pitch / 2;
        s.height = height;
        s.rect = std::array::from_fn(|i| m.r32(c.ebp.wrapping_sub(0x94) + 4 * i as u32) as i32);
        s.masks = std::array::from_fn(|i| m.r32(SHADING + 4 * (2 + i as u32)) & 0xffff);
        s.few = std::array::from_fn(|i| m.r32(SHADING + 4 * (7 + i as u32)));
        s.chequered = m.r32(SHADING + 4 * 14) == 1;
        s.phase = (m.r32(c.edi + 4).wrapping_add(m.r32(c.edi + 8)) & 1) as i32;
        s.pattern = std::array::from_fn(|r| std::array::from_fn(|k| m.r8(PATTERN + 16 * r as u32 + k as u32) as u8));
        let [l, t, r, b] = s.rect;
        if l < 0 || t < 0 || r > s.stride as i32 || b > height as i32 || l >= r || t >= b {
            refused(&format!("rect {:?} of {}x{height}", s.rect, s.stride));
            return;
        }
        if !bare {
            store.read(c, &mut s);
            copy(c, &mut s.ground, pitch * height);
        }
        if !bare && CORNERS.load(Relaxed) {
            s.corners.lies(m.view(c.edi, karte::BYTES));
        }
        store.building = Some(s);
    } else if addr == AFTER {
        store.next += 1;
        let id = store.next;
        if let Some(mut s) = store.building.take() {
            let bytes = s.stride * s.height * 2;
            copy(c, &mut s.drawn, bytes);
            s.id = id;
            store.done.push(Arc::new(s));
        }
        present::SCENE.store(id, Relaxed);
    }
}

/// How the ground is enlarged: every pixel `factor` times in each direction, smoothed (Catmull-Rom), or drawn anew from its corners (`boden.rs`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ground {
    Hard,
    Soft,
    /// Needs the tiles in S3_HD_BODEN.
    Eigen,
}

impl Ground {
    pub fn parse(s: &str) -> Result<Ground, String> {
        match s.trim().to_ascii_lowercase().as_str() {
            "hard" => Ok(Ground::Hard),
            "soft" => Ok(Ground::Soft),
            "eigen" => Ok(Ground::Eigen),
            o => Err(tr!("unbekannter Boden {o:?}: möglich sind soft, hard oder eigen", "unknown ground {o:?}: use soft, hard or eigen")),
        }
    }
}

fn own_ground(path: PathBuf, factor: usize) -> Option<Boden> {
    // S4_PERF_CSV (AP 4K-01): time the ground-tile load; without the variable no clock is read.
    let t = crate::perf::enabled().then(std::time::Instant::now);
    let bytes = std::fs::read(&path);
    let r = bytes
        .as_ref()
        .map_err(|e| e.to_string())
        .and_then(|b| Boden::neu(b, factor))
        .map_err(|e| eprintln!("hd: {}: {e}", path.display()))
        .ok();
    if let Some(t) = t {
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let len = bytes.as_ref().map(|b| b.len()).unwrap_or(0);
        crate::perf::load("ground", 0, &name, None, len, 0, t.elapsed().as_secs_f64() * 1e3);
    }
    r
}

/// The season graphics over the HD packs: off by default. The season follows the game's clock (`season.rs`); nothing
/// of the game's state changes and the savegame is not touched. In the G0 loading measurements the clock was not
/// restored and started at 0, so the derived season was spring until it advanced (limits: EVIDENZREGISTER.md,
/// S3-CLOCK and S3-SEASONS); no new persistent time base is introduced here.
#[derive(Clone, Copy)]
pub struct Seasons {
    /// Season graphics on (`S3_HD_SEASONS=1` or `--hd-seasons`).
    pub on: bool,
    /// A fixed season instead of the clock's (`S3_HD_SEASON=spring|summer|autumn|winter`); implies `on`.
    pub fixed: Option<Season>,
    /// Clock units per year (`S3_HD_SEASON_YEAR`).
    pub year: i32,
}

impl Default for Seasons {
    fn default() -> Seasons {
        Seasons { on: false, fixed: None, year: season::YEAR }
    }
}

impl Seasons {
    /// The configuration from the environment; off unless `S3_HD_SEASONS=1` or `S3_HD_SEASON` is set.
    pub fn from_env() -> Seasons {
        let mut s = Seasons::default();
        s.on = std::env::var("S3_HD_SEASONS").is_ok_and(|v| v == "1");
        if let Ok(v) = std::env::var("S3_HD_SEASON") {
            match Season::parse(&v) {
                Some(f) => {
                    s.fixed = Some(f);
                    s.on = true;
                }
                None => say!("hd: S3_HD_SEASON={v:?}: möglich sind spring, summer, autumn oder winter; keine Grafiken nach Jahreszeit", "hd: S3_HD_SEASON={v:?}: use spring, summer, autumn or winter; no season graphics"),
            }
        }
        if let Ok(v) = std::env::var("S3_HD_SEASON_YEAR") {
            match v.trim().parse::<i32>() {
                Ok(y) if y > 0 => s.year = y,
                _ => say!("hd: S3_HD_SEASON_YEAR={v:?}: nötig ist eine positive Zahl von Uhr-Einheiten; es bleibt bei {}", "hd: S3_HD_SEASON_YEAR={v:?}: a positive number of clock units; keeping {}", season::YEAR),
            }
        }
        s
    }

    /// The season to use now, from the last state of the game; None: off, or no map on the screen (the current
    /// season then stays).
    pub fn now(&self, game: crate::mousescroll::Game) -> Option<Season> {
        if !self.on {
            return None;
        }
        match self.fixed {
            Some(s) => Some(s),
            None if game.live => Some(season::of(game.clock, self.year)),
            None => None,
        }
    }

    /// Whether the game's clock has to be read for this (not with a fixed season).
    pub fn needs_clock(&self) -> bool {
        self.on && self.fixed.is_none()
    }
}

/// The window's side: puts the pictures together.
pub struct Composer {
    /// How many times as large as the game's picture the composed one is (`--hd-factor`, 2 by default, AP 4K-02).
    factor: usize,
    /// The colour of the time of day (`--day-night`).
    pub tint: Tint,
    /// The own ground, if there are tiles for it.
    own: Option<Boden>,
    started: std::time::Instant,
    /// S3_HD_WELLEN=1: the game's waves on the own ground too.
    waves: bool,
    ground: Ground,
    packs: Packs,
    /// The season graphics; off by default.
    seasons: Seasons,
    sprites: Vec<Arc<Sprite>>,
    /// The large graphic of each sprite.
    large: Vec<Option<Arc<Large>>>,
    /// The sprites whose large graphic moves by itself, with its pictures.
    moving: Vec<(usize, Vec<Arc<Large>>)>,
    expand: Vec<u32>,
    threads: usize,
    /// S3_HD_CHECK=1: no large graphics, and every picture is compared with the game's, enlarged by the factor.
    check: bool,
    /// S3_HD_TRACE=1: times, and the graphics that no pack has.
    trace: bool,
    stats: Stats,
    missing: HashSet<u32>,
    /// The game's picture without the texts that are drawn large.
    plain: Option<Frame>,
    panel: Panel,
    /// With tracing: the texts already measured.
    measured: HashSet<(usize, i32, i32)>,
}

/// Since the last report.
#[derive(Default)]
struct Stats {
    ms: Vec<f32>,
    scenes: usize,
    wrong: usize,
}

struct Job<'a> {
    s: &'a Scene,
    f: &'a [u32],
    width: usize,
    /// How many times as large as the game's picture the output is.
    factor: usize,
    expand: &'a [u32],
    sprites: &'a [Arc<Sprite>],
    large: &'a [Option<Arc<Large>>],
    own: Option<&'a Boden>,
    soft: bool,
    check: bool,
    /// How each of the scene's entries is drawn.
    plan: &'a [Plan],
}

#[derive(Clone, Copy, PartialEq)]
enum Plan {
    Skip,
    Small,
    Large,
    /// With the palette of the colour entry before it.
    Dressed(u32),
}

fn pixels(b: &[u8]) -> &[u32] {
    let (a, v, z) = unsafe { b.align_to::<u32>() };
    assert!(a.is_empty() && z.is_empty(), "frame pixels are not aligned");
    v
}

fn pixels_mut(b: &mut [u8]) -> &mut [u32] {
    let (a, v, z) = unsafe { b.align_to_mut::<u32>() };
    assert!(a.is_empty() && z.is_empty(), "frame pixels are not aligned");
    v
}

/// Takes the texts off the picture, the last one first. Returns for each which of its pixels were to be seen (nothing if
/// the text is gone).
fn take_off(picture: &mut [u32], (w, h): (u32, u32), texts: &[Placed], expand: &[u32]) -> Vec<Vec<bool>> {
    let bounds = [0, 0, w as i32, h as i32];
    let mut all: Vec<Vec<bool>> = texts
        .iter()
        .rev()
        .map(|p| {
            if p.text.what != sharptext::What::Letters {
                return Vec::new();
            }
            let at = |x: i32, y: i32| y as usize * w as usize + x as usize;
            if !p.there(bounds, |x, y, v| picture[at(x, y)] == expand[v as usize]) {
                return Vec::new();
            }
            let mut seen = vec![false; p.text.after.len()];
            p.each(bounds, |i, x, y| {
                let d = &mut picture[at(x, y)];
                if *d == expand[p.text.after[i] as usize] {
                    seen[i] = true;
                    *d = expand[p.text.under[i] as usize];
                }
            });
            seen
        })
        .collect();
    all.reverse();
    all
}

/// Which texts and graphics are to be seen as they were drawn; `picture` is the game's, with the texts.
fn whole(picture: &[u32], (w, h): (u32, u32), texts: &[Placed], seen: &[Vec<bool>], expand: &[u32]) -> Vec<bool> {
    let one = |(p, s): (&Placed, &Vec<bool>)| {
        if p.text.what != sharptext::What::Letters {
            return p.there([0, 0, w as i32, h as i32], |x, y, v| picture[y as usize * w as usize + x as usize] == expand[v as usize]);
        }
        !s.is_empty() && (0..s.len()).all(|i| s[i] || p.text.after[i] == p.text.under[i])
    };
    texts.iter().zip(seen).map(one).collect()
}

/// Where the texts went last time, and the preview in its smaller size; it stays that way while the panel does not change.
#[derive(Default)]
struct Panel {
    texts: Vec<Placed>,
    whole: Vec<bool>,
    found: room::Found,
    small: Option<room::Small>,
}

impl Panel {
    fn update(&mut self, texts: &[Placed], whole: Vec<bool>, expand: &[u32], factor: usize) {
        let same = |(a, b): (&Placed, &Placed)| Arc::ptr_eq(&a.text, &b.text) && (a.x, a.y, a.clip) == (b.x, b.y, b.clip);
        if self.whole == whole && self.texts.iter().zip(texts).all(same) {
            return;
        }
        let found = room::find(texts, |i| whole[i]);
        let small = found.small.map(|(i, size, about)| room::shrink(&texts[i], (size, about), factor as i32, expand));
        *self = Panel { texts: texts.to_vec(), whole, found, small };
    }

    fn preview(&self) -> Option<(&Placed, &room::Small)> {
        Some((&self.texts[self.found.small?.0], self.small.as_ref()?))
    }

    /// Takes the preview that is drawn smaller off the picture, which has no texts any more.
    fn take_off(&self, picture: &mut [u32], (w, h): (u32, u32), expand: &[u32]) {
        let Some((p, _)) = self.preview() else { return };
        p.each([0, 0, w as i32, h as i32], |i, x, y| {
            let d = &mut picture[y as usize * w as usize + x as usize];
            if p.text.under[i] != p.text.after[i] && *d == expand[p.text.after[i] as usize] {
                *d = expand[p.text.behind[i] as usize];
            }
        });
    }

    /// Draws it, except where something else is to be seen in the `picture` without it.
    fn put_on(&self, out: &mut [u32], picture: &[u32], (w, h): (u32, u32), expand: &[u32], factor: usize) {
        let Some((p, s)) = self.preview() else { return };
        let (l, t, wide) = (s.at[0], s.at[1], s.at[2] - s.at[0]);
        let (f, gw) = (factor as i32, w as usize);
        p.each([0, 0, w as i32, h as i32], |i, x, y| {
            if picture[y as usize * gw + x as usize] != expand[p.text.behind[i] as usize] {
                return;
            }
            for dy in 0..f {
                for dx in 0..f {
                    let (cx, cy) = (f * x + dx, f * y + dy);
                    if cx < l || cy < t || cx >= s.at[2] || cy >= s.at[3] {
                        continue;
                    }
                    let v = s.pixels[((cy - t) * wide + cx - l) as usize];
                    let d = &mut out[cy as usize * factor * gw + cx as usize];
                    *d = mix(*d, v & 0xff_ffff, (v >> 24) + (v >> 31));
                }
            }
        });
    }
}

/// Draws the large letters where the texts were to be seen, or where they have been moved to.
fn put_on(out: &mut [u32], (w, h): (u32, u32), texts: &[Placed], seen: &[Vec<bool>], moved: &[Moved], expand: &[u32]) {
    for ((p, seen), moved) in texts.iter().zip(seen).zip(moved).filter(|((_, s), _)| !s.is_empty()) {
        let (t, colour) = (&p.text, expand[p.text.color as usize]);
        let k = t.scale;
        let (stride, wide) = (k * w as usize, k * t.w);
        p.each([0, 0, w as i32, h as i32], |i, x, y| {
            if !seen[i] {
                return;
            }
            let down = moved.iter().rev().find(|m| m.0 <= i / t.w).or(moved.first()).map_or(0, |m| m.1);
            for q in 0..k * k {
                let (cx, cy) = (k * (i % t.w) + q % k, k * (i / t.w) + q / k);
                let row = k as i32 * y + (q / k) as i32 + down;
                let Some(d) = out.get_mut(row as usize * stride + k * x as usize + q % k) else { continue };
                let part = |v: u8| v as u32 + (v >> 7) as u32;
                if t.shadow && cx >= k && cy >= k {
                    *d = mix(*d, 0, part(t.cover[(cy - k) * wide + cx - k]));
                }
                *d = mix(*d, colour, part(t.cover[cy * wide + cx]));
            }
        });
    }
}

impl Composer {
    /// `ground`: none for the smoothed one if there are large graphics; without them the picture is the game's, enlarged.
    /// `factor` is how many times as large as the game's picture the composed one is (`--hd-factor`).
    pub fn new(ground: Option<Ground>, dir: PathBuf, seasons: Seasons, factor: usize) -> Composer {
        let on = |n| std::env::var(n).is_ok_and(|v| v == "1");
        let check = on("S3_HD_CHECK");
        // S3_HD_CHECK compares every picture with the game's, enlarged: no packs and no season packs.
        let seasons = if check { Seasons::default() } else { seasons };
        let packs = if check {
            Packs::default()
        } else if seasons.on {
            Packs::open_seasons(dir, seasons.fixed, factor)
        } else {
            Packs::open(dir, factor)
        };
        let own = if check { None } else { std::env::var_os("S3_HD_BODEN").and_then(|p| own_ground(p.into(), factor)) };
        CORNERS.store(own.is_some(), Relaxed);
        let ground = match ground {
            _ if check => Ground::Hard,
            Some(Ground::Eigen) if own.is_none() => {
                say!("hd: kein eigener Boden ohne seine Kacheln (S3_HD_BODEN)", "hd: no own ground without its tiles (S3_HD_BODEN)");
                if packs.is_empty() { Ground::Hard } else { Ground::Soft }
            }
            Some(g) => g,
            None if packs.is_empty() => Ground::Hard,
            None => Ground::Soft,
        };
        Composer { check, own, seasons, waves: on("S3_HD_WELLEN"), trace: on("S3_HD_TRACE"), ..Composer::with(ground, packs, factor) }
    }

    fn with(ground: Ground, packs: Packs, factor: usize) -> Composer {
        let expand = (0..=u16::MAX).map(expand).collect();
        let threads = std::thread::available_parallelism().map_or(4, |n| (n.get() / 2).clamp(1, 8));
        Composer {
            factor,
            own: None,
            started: std::time::Instant::now(),
            waves: false,
            tint: daynight::DAY,
            ground,
            packs,
            seasons: Seasons::default(),
            sprites: Vec::new(),
            large: Vec::new(),
            moving: Vec::new(),
            expand,
            threads,
            check: false,
            trace: false,
            stats: Stats::default(),
            missing: HashSet::new(),
            plain: None,
            panel: Panel::default(),
            measured: HashSet::new(),
        }
    }

    fn sharp(&self) -> bool {
        SHARP.load(Relaxed)
    }

    /// How many times as large as the game's picture the composed one is (`--hd-factor`).
    pub fn factor(&self) -> usize {
        self.factor
    }

    /// Between the large graphics and the game's picture, enlarged by the factor.
    pub fn toggle(&mut self) {
        SHARP.store(!self.sharp(), Relaxed);
        eprintln!("hd: {}", crate::on_off(self.sharp()));
    }

    pub fn toggle_ground(&mut self) {
        self.ground = match self.ground {
            Ground::Hard => Ground::Soft,
            Ground::Soft if self.own.is_some() => Ground::Eigen,
            _ => Ground::Hard,
        };
        let ground = match self.ground {
            Ground::Hard => lang::pick("hart", "hard"),
            Ground::Soft => lang::pick("weich", "soft"),
            Ground::Eigen => lang::pick("neu gezeichnet", "drawn anew"),
        };
        say!("hd: Boden {ground}", "hd: ground {ground}");
    }

    fn scene(&mut self, id: u64) -> Option<Arc<Scene>> {
        let store = STORE.get()?.lock().unwrap_or_else(|e| e.into_inner());
        let s = store.done.iter().find(|s| s.id == id).cloned();
        for i in self.sprites.len()..store.sprites.len() {
            self.sprites.push(store.sprites[i].clone());
        }
        s
    }

    /// Switches to the season the clock says, if season graphics are on; the large graphics already found are
    /// resolved again under the new season. With the graphics off, or no map on the screen, nothing happens.
    fn follow_season(&mut self) {
        if !self.seasons.on {
            return;
        }
        let Some(want) = self.seasons.now(crate::gamestate::current()) else { return };
        if self.packs.season() == Some(want) {
            return;
        }
        self.packs.set_season(want);
        self.large.clear();
        self.moving.clear();
    }

    /// The game's frame `f`, which shows the scene `id` (0: none) and `texts`, in the factor's size; `out` is a frame to reuse.
    pub fn apply(&mut self, f: &Frame, id: u64, texts: &[Placed], out: Option<Frame>) -> Frame {
        self.follow_season();
        let t = std::time::Instant::now();
        let scene = if self.sharp() && id != 0 { self.scene(id) } else { None };
        let scene = scene.filter(|s| !s.bare);
        let out = if texts.is_empty() || !self.sharp() {
            let mut out = self.compose(f, scene.as_deref(), out);
            if let Some(map) = self.night(id) {
                map.colour(&mut out, f, self.tint);
            }
            out
        } else {
            self.with_texts(f, id, scene.as_deref(), texts, out)
        };
        self.stats.ms.push(t.elapsed().as_secs_f32() * 1e3);
        if self.stats.ms.len() == 500 {
            let Stats { mut ms, scenes, wrong } = std::mem::take(&mut self.stats);
            if self.trace || self.check {
                ms.sort_by(f32::total_cmp);
                let (large, small) = (self.large.iter().flatten().count(), self.missing.len());
                eprintln!(
                    "hd: 500 pictures, {scenes} with a scene, {wrong} wrong; ms median {:.2}, 99% {:.2}, max {:.2}; {} graphics, {large} large, {small} missing",
                    ms[250],
                    ms[495],
                    ms[499],
                    self.sprites.len()
                );
            }
        }
        out
    }

    /// The map's picture in the scene `id`, if there is something to colour.
    fn night(&self, id: u64) -> Option<Arc<Scene>> {
        if self.tint == daynight::DAY { None } else { map_picture(id) }
    }

    fn with_texts(&mut self, f: &Frame, id: u64, scene: Option<&Scene>, texts: &[Placed], out: Option<Frame>) -> Frame {
        if self.trace {
            for p in texts.iter().filter(|p| self.measured.insert((Arc::as_ptr(&p.text) as usize, p.x, p.y))) {
                if let Some(d) = p.beyond() {
                    eprintln!("hd: text {}x{} at {},{} beyond {d:?}", p.text.w, p.text.h, p.x, p.y);
                }
            }
        }
        let mut plain = self.plain.take().filter(|p| p.pixels.len() == f.pixels.len()).unwrap_or_else(|| Frame { w: 0, h: 0, pixels: vec![0; f.pixels.len()] });
        (plain.w, plain.h) = (f.w, f.h);
        plain.pixels.copy_from_slice(&f.pixels);
        let seen = take_off(pixels_mut(&mut plain.pixels), (f.w, f.h), texts, &self.expand);
        let size = (f.w, f.h);
        self.panel.update(texts, whole(pixels(&f.pixels), size, texts, &seen, &self.expand), &self.expand, self.factor);
        self.panel.take_off(pixels_mut(&mut plain.pixels), size, &self.expand);
        let mut out = self.compose(&plain, scene, out);
        // Before the letters: they stay bright, and the map under them does not.
        if let Some(map) = self.night(id) {
            map.colour(&mut out, &plain, self.tint);
        }
        self.panel.put_on(pixels_mut(&mut out.pixels), pixels(&plain.pixels), size, &self.expand, self.factor);
        put_on(pixels_mut(&mut out.pixels), size, texts, &seen, &self.panel.found.moved, &self.expand);
        self.plain = Some(plain);
        out
    }

    fn compose(&mut self, f: &Frame, scene: Option<&Scene>, out: Option<Frame>) -> Frame {
        let (w, h) = (f.w as usize, f.h as usize);
        let k = self.factor;
        let bytes = w * h * 4 * k * k;
        let mut out = match out {
            Some(o) if o.pixels.len() == bytes => o,
            _ => Frame { w: 0, h: 0, pixels: vec![0; bytes] },
        };
        (out.w, out.h) = (k as u32 * f.w, k as u32 * f.h);
        let src = pixels(&f.pixels);
        let scene = scene.filter(|s| s.on(src, (w, h)));
        for i in self.large.len()..self.sprites.len() {
            let s = &self.sprites[i];
            self.large.push(self.packs.find(s.file, s.kind, s.offset));
            let pictures = self.packs.moving(s.file, s.kind, s.offset);
            if !pictures.is_empty() {
                self.moving.push((i, pictures));
            }
        }
        let ms = self.started.elapsed().as_millis();
        for (i, pictures) in &self.moving {
            self.large[*i] = Some(crate::hdpack::moment(pictures, ms).clone());
        }
        let (mut plan, mut own) = (Vec::new(), false);
        if let Some(s) = scene {
            self.stats.scenes += 1;
            own = self.ground == Ground::Eigen && self.own.is_some() && !s.corners.e.is_empty();
            plan = self.plan(s, own);
            if let (true, Some(g)) = (own, &mut self.own) {
                let size = |a: usize| k * (s.rect[a + 2] - s.rect[a]) as usize;
                g.stelle(&s.corners, size(0), size(1), self.threads);
                g.wasser(self.started.elapsed().as_secs_f64());
            }
        }
        let wrong = AtomicUsize::new(0);
        {
            let (a, dst, z) = unsafe { out.pixels.align_to_mut::<u32>() };
            assert!(a.is_empty() && z.is_empty());
            const BAND: usize = 24;
            let bands = Mutex::new(dst.chunks_mut(k * k * w * BAND).enumerate());
            let job = scene.map(|s| Job { s, f: src, width: w, factor: k, expand: &self.expand, sprites: &self.sprites, large: &self.large, own: self.own.as_ref().filter(|_| own), soft: self.ground != Ground::Hard, check: self.check, plan: &plan });
            let work = || {
                let mut rows = Rows::default();
                loop {
                    let Some((i, band)) = bands.lock().unwrap().next() else { break };
                    let y0 = i * BAND;
                    match &job {
                        Some(j) => {
                            let n = j.band(band, y0, &mut rows);
                            wrong.fetch_add(n, Relaxed);
                        }
                        None => enlarge(band, &src[y0 * w..], w, k),
                    }
                }
            };
            std::thread::scope(|sc| {
                for _ in 1..self.threads {
                    sc.spawn(work);
                }
                work();
            });
        }
        let wrong = wrong.into_inner();
        if wrong > 0 {
            self.stats.wrong += 1;
            eprintln!("hd: {wrong} pixels differ from the game's");
        }
        out
    }

    /// Which graphic each entry is drawn with. A figure's large graphic contains its clothes, so that the colour entry
    /// before it is left out; without a matching large graphic both are drawn from the small ones.
    /// `own`: on the own ground, which has moving water, the game's waves are left out.
    fn plan(&mut self, s: &Scene, own: bool) -> Vec<Plan> {
        let mut plan = vec![Plan::Small; s.entries.len()];
        for (i, e) in s.entries.iter().enumerate() {
            if e.kind == COLOUR {
                continue;
            }
            let p = &self.sprites[e.sprite as usize];
            if own && !self.waves && p.file == 1 && p.kind == PICTURE && WAVES.contains(&p.offset) {
                plan[i] = Plan::Skip;
                continue;
            }
            let before = i.checked_sub(1).map(|k| s.entries[k]).filter(|b| b.kind == COLOUR);
            let clothes = before.map(|b| self.sprites[b.sprite as usize].offset);
            match &self.large[e.sprite as usize] {
                Some(l) if l.clothes == clothes => match before {
                    Some(b) => {
                        plan[i - 1] = Plan::Skip;
                        plan[i] = Plan::Dressed(b.palette);
                    }
                    None => plan[i] = Plan::Large,
                },
                // The colour entry before it belongs to something else, a border flag for example, and is drawn by itself.
                Some(l) if l.clothes.is_none() => plan[i] = Plan::Large,
                // The game draws no clothes here, as their graphic is empty; the large figure has them all the same.
                Some(_) if let Some(b) = before.filter(|b| self.sprites[b.sprite as usize].h == 0) => plan[i] = Plan::Dressed(b.palette),
                _ => {
                    if self.trace && !self.packs.is_empty() && self.missing.insert(e.sprite) {
                        let p = &self.sprites[e.sprite as usize];
                        eprintln!("hd: missing {:02} {:#x} kind {} clothes {:x?}", p.file, p.offset, p.kind, clothes);
                    }
                }
            }
        }
        plan
    }
}

/// Each pixel of `src`'s rows `k` times, in `k` rows.
fn enlarge(band: &mut [u32], src: &[u32], w: usize, k: usize) {
    for (rows, line) in band.chunks_mut(k * k * w).zip(src.chunks_exact(w)) {
        for r in 0..k {
            let row = &mut rows[r * k * w..][..k * w];
            for (d, &p) in row.chunks_exact_mut(k).zip(line) {
                d.fill(p);
            }
        }
    }
}

/// The game's darkening: the sum of the shifted parts of the colour.
fn shade(v: u32, masks: &[u32], bits: u32, n: u32) -> u32 {
    if n == 1 << bits {
        return v;
    }
    if n == 1 {
        return 0;
    }
    let mut sum = 0;
    for k in 0..bits {
        if n & (1 << (bits - 1 - k)) != 0 {
            sum += (v >> (k + 1)) & masks[k as usize];
        }
    }
    sum & 0xffff
}

fn pack565(p: u32) -> u32 {
    (p >> 3 & 31) << 11 | (p >> 10 & 63) << 5 | (p >> 19 & 31)
}

fn mix(d: u32, s: u32, a: u32) -> u32 {
    // Two channels at a time; a: 0..=256.
    let rb = ((d & 0xff00ff) * (256 - a) + (s & 0xff00ff) * a + 0x800080) >> 8 & 0xff00ff;
    let g = ((d & 0xff00) * (256 - a) + (s & 0xff00) * a + 0x8000) >> 8 & 0xff00;
    rb | g | 0xff00_0000
}

/// Horizontally enlarged rows of the ground, three channels one after the other.
#[derive(Default)]
struct Rows {
    line: Vec<f32>,
    wide: Vec<(usize, Vec<f32>)>,
}

/// Catmull-Rom weights at `t` between the second and third of four points. At `t` = 0.25 and 0.75 these are exactly
/// the weights the 2× path has always used (`-0.0703125, 0.8671875, 0.2265625, -0.0234375` and their reverse), so the
/// 2× result stays bit for bit the same; a test checks that.
fn cr(t: f32) -> [f32; 4] {
    let (t2, t3) = (t * t, t * t * t);
    [0.5 * (-t + 2.0 * t2 - t3), 0.5 * (2.0 - 5.0 * t2 + 3.0 * t3), 0.5 * (t + 4.0 * t2 - 3.0 * t3), 0.5 * (-t2 + t3)]
}

impl Job<'_> {
    /// Draws the output rows of the game's rows from `y0` on; returns how many pixels differ (when checking).
    fn band(&self, band: &mut [u32], y0: usize, rows: &mut Rows) -> usize {
        let (s, w) = (self.s, self.width);
        let k = self.factor;
        enlarge(band, &self.f[y0 * w..], w, k);
        let n = band.len() / (k * k * w);
        let [l, t, r, b] = s.rect;
        let (top, bottom) = (t.max(y0 as i32), b.min((y0 + n) as i32));
        if top >= bottom {
            return 0;
        }
        let (lu, ru) = (l as usize, r as usize);
        if let Some(g) = self.own {
            for y in k * top as usize..k * bottom as usize {
                g.zeile(y - k * t as usize, &mut band[(y - k * y0) * k * w..][k * lu..k * ru]);
            }
        } else if self.soft {
            self.soft_ground(band, y0, top, bottom, rows);
        } else {
            for y in top as usize..bottom as usize {
                let base = k * (y - y0) * k * w;
                for r in 0..k {
                    let row = &mut band[base + r * k * w..][..k * w];
                    for (d, &p) in row[k * lu..k * ru].chunks_exact_mut(k).zip(&s.ground[y * s.stride + lu..]) {
                        d.fill(self.expand[p as usize]);
                    }
                }
            }
        }
        for (e, &plan) in s.entries.iter().zip(self.plan) {
            match plan {
                Plan::Skip => {}
                Plan::Small => self.small(band, y0, top, bottom, e),
                Plan::Large => self.big(band, y0, top, bottom, e, None),
                Plan::Dressed(p) => self.big(band, y0, top, bottom, e, Some(&s.palettes[p as usize])),
            }
        }
        let mut wrong = 0;
        if self.check {
            for y in top as usize..bottom as usize {
                for x in lu..ru {
                    let p = self.expand[s.drawn[y * s.stride + x] as usize];
                    let at = k * (y - y0) * k * w + k * x;
                    for r in 0..k {
                        for c in 0..k {
                            wrong += (band[at + r * k * w + c] != p) as usize;
                        }
                    }
                }
            }
        }
        // What the game drew afterwards.
        for y in top as usize..bottom as usize {
            let base = k * (y - y0) * k * w;
            let (new, old) = (&self.f[y * w + lu..y * w + ru], &s.drawn[y * s.stride + lu..y * s.stride + ru]);
            for (i, (&p, &q)) in new.iter().zip(old).enumerate() {
                if p != self.expand[q as usize] {
                    for r in 0..k {
                        band[base + r * k * w + k * (lu + i)..][..k].fill(p);
                    }
                }
            }
        }
        wrong
    }

    fn soft_ground(&self, band: &mut [u32], y0: usize, top: i32, bottom: i32, rows: &mut Rows) {
        let (s, w) = (self.s, self.width);
        let k = self.factor;
        let [l, t, r, b] = s.rect;
        let n = (r - l) as usize;
        let clamp = |y: i32| y.clamp(t, b - 1) as usize;
        rows.wide.resize_with(5, || (usize::MAX, Vec::new()));
        rows.wide.iter_mut().for_each(|e| e.0 = usize::MAX);
        rows.wide.iter_mut().for_each(|e| e.1.resize(3 * k * n, 0.0));
        rows.line.resize(n + 4, 0.0);
        for y in top..bottom {
            for sub in 0..k {
                // Output row k*y + sub samples the game's rows at (k*y + sub + 0.5)/k - 0.5 (pixel centres).
                let o = k * y as usize + sub;
                let p = (o as f32 + 0.5) / k as f32 - 0.5;
                let i = p.floor() as i32;
                let four = [i - 1, i, i + 1, i + 2].map(clamp);
                self.soft_row(&mut band[(o - k * y0) * k * w + k * l as usize..][..k * n], four, cr(p - i as f32), rows, l as usize, n);
            }
        }
    }

    fn soft_row(&self, out: &mut [u32], four: [usize; 4], weights: [f32; 4], rows: &mut Rows, l: usize, n: usize) {
        let s = self.s;
        let k = self.factor;
        for y in four {
            let Rows { line, wide } = rows;
            let slot = &mut wide[y % 5];
            if slot.0 == y {
                continue;
            }
            slot.0 = y;
            let src = &s.ground[y * s.stride + l..][..n];
            for (c, out) in slot.1.chunks_exact_mut(k * n).enumerate() {
                for (d, &p) in line[2..].iter_mut().zip(src) {
                    *d = (self.expand[p as usize] >> (8 * c) & 255) as f32;
                }
                (line[0], line[1]) = (line[2], line[2]);
                (line[n + 2], line[n + 3]) = (line[n + 1], line[n + 1]);
                for o in 0..k * n {
                    // Output column o samples the game's columns at (o + 0.5)/k - 0.5 (pixel centres).
                    let p = (o as f32 + 0.5) / k as f32 - 0.5;
                    let i = p.floor() as i32;
                    let cw = cr(p - i as f32);
                    let b = (i + 1) as usize;
                    out[o] = line[b] * cw[0] + line[b + 1] * cw[1] + line[b + 2] * cw[2] + line[b + 3] * cw[3];
                }
            }
        }
        let [a, b, c, d] = four.map(|y| &rows.wide[y % 5].1[..]);
        for (j, o) in out.iter_mut().enumerate() {
            let ch = |i: usize| (a[i] * weights[0] + b[i] * weights[1] + c[i] * weights[2] + d[i] * weights[3] + 0.5).clamp(0.0, 255.0) as i32 as u32;
            *o = ch(j) | ch(j + k * n) << 8 | ch(j + 2 * k * n) << 16 | 0xff00_0000;
        }
    }

    /// How many rows at the top are missing, and which rows are drawn with the pattern (count, first pattern row).
    fn part(&self, e: &Entry, h: i32) -> (i32, i32, i32) {
        if e.kind == COLOUR {
            return (0, 0, 0);
        }
        if e.kind == SHADOW {
            let n = if e.part == 0x10000 { h } else { ((h as u32).wrapping_mul(e.part) >> 16) as i32 };
            return (h - n, 0, 0);
        }
        let up = if e.part == 0x10000 { h + 8 } else { ((h as u32 + 8).wrapping_mul(e.part) >> 16) as i32 };
        let n = h.min(up);
        if up == n { (h - n, up.min(8), 0) } else { (h - n, (n - up + 8).min(n), up - n) }
    }

    /// An entry from the game's own graphic, by the game's rules, every pixel `k` times in each direction.
    fn small(&self, band: &mut [u32], y0: usize, top: i32, bottom: i32, e: &Entry) {
        let (s, p, w) = (self.s, &self.sprites[e.sprite as usize], self.width);
        let k = self.factor;
        let [l, _, r, _] = s.rect;
        let (x, y) = (low((e.x + p.x) as u32), low((e.y + p.y) as u32));
        let (skip, patterned, first) = self.part(e, p.h);
        for row in skip.max(top - y)..p.h.min(bottom - y) {
            let yy = y + row;
            let base = k * (yy as usize - y0) * k * w;
            let pattern = (e.kind == PICTURE && row - skip < patterned).then(|| &s.pattern[(first + row - skip) as usize]);
            for &(column, n, data) in &p.runs[p.rows[row as usize] as usize..p.rows[row as usize + 1] as usize] {
                let (column, start) = (column as i32, x + column as i32);
                for i in (l - start).max(0)..(n as i32).min(r - start) {
                    let at = k * (start + i) as usize;
                    let v = match e.kind {
                        SHADOW if s.chequered => {
                            if (start + s.phase + i + yy) & 1 == 0 {
                                continue;
                            }
                            0
                        }
                        SHADOW => {
                            for r in 0..k {
                                for d in &mut band[base + r * k * w + at..][..k] {
                                    *d = self.expand[(pack565(*d) >> 1 & s.masks[0]) as usize];
                                }
                            }
                            continue;
                        }
                        COLOUR => s.palettes[e.palette as usize][p.data[data as usize + i as usize] as usize & 255] as u32,
                        _ => {
                            let v = p.data[data as usize + i as usize] as u32;
                            match pattern {
                                Some(m) if m[((column + i) & 15) as usize] == 0 => continue,
                                Some(_) => shade(v, &s.few, 3, (e.light >> 5) + 1),
                                None => shade(v, &s.masks, 5, (e.light >> 3) + 1),
                            }
                        }
                    };
                    let v = self.expand[v as usize];
                    for r in 0..k {
                        band[base + r * k * w + at..][..k].fill(v);
                    }
                }
            }
        }
    }

    /// An entry from the large graphic; the pack's declared factor equals the composer's (`hdpack.rs`), so `g`'s
    /// output pixels are `k` times the game's.
    fn big(&self, band: &mut [u32], y0: usize, top: i32, bottom: i32, e: &Entry, palette: Option<&[u16; 256]>) {
        let Some(g) = &self.large[e.sprite as usize] else { return };
        let (s, p, w) = (self.s, &self.sprites[e.sprite as usize], self.width);
        let k = self.factor;
        let ki = k as i32;
        let [l, _, r, _] = s.rect;
        // `g.x`, `g.y`: where the large graphic starts, in the game's pixels from the entry's position.
        let (x, y) = (low((e.x + p.x) as u32) - p.x + g.x, low((e.y + p.y) as u32) - p.y + g.y);
        let (gw, gh) = (g.w as i32, g.h as i32);
        let (skip, patterned, first) = self.part(e, p.h);
        // Rows and columns of the small graphic, seen from the large one.
        let (inset_x, inset_y) = (p.x - g.x, p.y - g.y);
        let whole = skip == 0 && e.part == 0x10000;
        let light = (e.light >> 3) + 1;
        let ramp: Option<[u32; 256]> = palette.map(|c| {
            // The clothes' brightness 0..=255 stands for the palette entries 0..=21.
            std::array::from_fn(|v| {
                let at = v * 21;
                mix(self.expand[c[at / 255] as usize], self.expand[c[at / 255 + 1] as usize], ((at % 255) * 256 / 255) as u32)
            })
        });
        for q in (ki * (top - y)).max(0)..(ki * (bottom - y)).min(gh) {
            let row = q.div_euclid(ki) - inset_y;
            if !whole && row < skip {
                continue;
            }
            let pattern = (!whole && e.kind == PICTURE && row - skip < patterned).then(|| &s.pattern[(first + row - skip) as usize]);
            let (from, to) = g.span(q as usize);
            let (from, to) = ((from as i32).max(ki * (l - x)), (to as i32).min(ki * (r - x)).min(gw));
            if from >= to {
                continue;
            }
            let line = (ki * y + q) as usize - k * y0;
            let out = &mut band[line * k * w + (ki * x + from) as usize..][..(to - from) as usize];
            let base = q as usize * gw as usize;
            let (a, z) = (base + from as usize, base + to as usize);
            if e.kind == SHADOW {
                for (d, &v) in out.iter_mut().zip(&g.shadow()[a..z]) {
                    if v != 0 {
                        *d = mix(*d, 0, (v as u32 + 1) >> 1);
                    }
                }
                continue;
            }
            let colour = &g.colour()[a..z];
            let clothes = ramp.as_ref().and_then(|ramp| g.clothes().map(|c| (ramp, &c[a..z])));
            for (col, (d, &v)) in out.iter_mut().zip(colour).enumerate() {
                let alpha = v >> 24;
                if alpha == 0 {
                    continue;
                }
                if let Some(m) = pattern {
                    if m[((from + col as i32).div_euclid(ki) - inset_x) as usize & 15] == 0 {
                        continue;
                    }
                }
                let mut v = v;
                if light < 32 {
                    v = mix(0, v, light * 8 * (light > 1) as u32);
                }
                if let Some((ramp, c)) = clothes {
                    let [bright, share] = c[col];
                    if share != 0 {
                        v = mix(v, ramp[bright as usize], share as u32 + (share >> 7) as u32);
                    }
                }
                *d = if alpha == 255 { v | 0xff00_0000 } else { mix(*d, v, alpha + (alpha >> 7)) };
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hdpack::tests::{Graphic, pack, pack_factor};

    const W: usize = 40;
    /// More than two bands.
    const H: usize = 60;
    const RECT: [i32; 4] = [4, 3, 36, 57];

    /// The head of a graphic as the game's files have it, one row of one pixel, with this size.
    fn head(w: i16, h: i16) -> Vec<u8> {
        let mut b = vec![0; 4];
        for v in [w, h, 0, 0] {
            b.extend(v.to_le_bytes());
        }
        b.extend([1, 0, 1, 128, 7, 0, 0, 0]);
        b
    }

    fn decoded(b: &[u8]) -> Option<Sprite> {
        // At a low address, as the game has them.
        let m = Mem::IDENTITY;
        let low = unsafe { libc::mmap(std::ptr::null_mut(), 4096, libc::PROT_READ | libc::PROT_WRITE, libc::MAP_PRIVATE | libc::MAP_ANONYMOUS | libc::MAP_32BIT, -1, 0) };
        assert!(low != libc::MAP_FAILED);
        unsafe { std::ptr::copy_nonoverlapping(b.as_ptr(), low as *mut u8, b.len()) };
        let s = decode(m, low as usize as u32, 3, 0x48, COLOUR);
        unsafe { libc::munmap(low, 4096) };
        s
    }

    /// The game draws nothing of a graphic with a negative size, and neither is it an error.
    #[test]
    fn a_negative_size_is_an_empty_graphic() {
        assert_eq!(decoded(&head(1, 1)).unwrap().data, [7]);
        for (w, h) in [(0x9630u16 as i16, 5), (5, -3), (0, 9)] {
            let s = decoded(&head(w, h)).unwrap();
            assert_eq!((s.h, s.rows.len(), s.data.len()), (0, 1, 0), "{w} {h}");
        }
        assert!(decoded(&head(2049, 1)).is_none());
    }

    /// Addresses seen in a real game; the memory there is not read.
    #[test]
    fn an_address_before_all_files_is_an_empty_graphic() {
        let mut s = Store { starts: vec![0, 0x6090_0000], ..Store::default() };
        let i = s.sprite(Mem::IDENTITY, 0x440e_721f, COLOUR);
        assert_eq!((s.sprites[i as usize].h, s.sprites[i as usize].file), (0, NO_FILE));
        assert_eq!(s.sprite(Mem::IDENTITY, 0x2341_915a, COLOUR), i);
    }

    /// An empty player colour before a figure: the large figure is drawn, with its clothes if it has some.
    #[test]
    fn a_figure_with_empty_clothes_stays_large() {
        let g = |offset, clothes| Graphic { offset, clothes, kind: 1, at: (0, 0), size: (2, 2), pixels: vec![255; if clothes == 0 { 16 } else { 24 }] };
        let sprites = vec![full(COLOUR, 0x48, (0, 0), (0, 0), 0), full(PICTURE, 5, (4, 4), (0, 0), 1), full(PICTURE, 6, (4, 4), (0, 0), 1)];
        let packs = Packs::from_bytes(10, 2, &pack(&[g(5, 0), g(6, 9)]));
        let mut c = composer(Ground::Hard, packs, sprites);
        let s = scene(vec![entry(0, COLOUR, 9, 9), entry(1, PICTURE, 9, 9), entry(0, COLOUR, 9, 9), entry(2, PICTURE, 9, 9)]);
        let _ = c.compose(&frame(&c, &s), Some(&s), None);
        let plan = c.plan(&s, false);
        assert!(matches!(plan[1], Plan::Large));
        assert!(matches!(plan[3], Plan::Dressed(0)));
    }

    /// The season graphics follow the clock: spring at 0 (as after loading), winter three quarters of a year later;
    /// a season without a pack falls back to the pack without a season, and with the graphics off nothing changes.
    #[test]
    fn the_season_graphics_follow_the_clock() {
        let g = |colour: [u8; 4]| Graphic { offset: 5, clothes: 0, kind: 1, at: (0, 0), size: (1, 1), pixels: colour.to_vec() };
        let packs = || Packs::from_bytes(10, 2, &pack(&[g([9, 9, 9, 255])])).with_pack(10, Some(Season::Winter), &pack(&[g([1, 2, 3, 255])]));
        let sprites = || vec![full(PICTURE, 5, (1, 1), (0, 0), 0xffff)];
        let s = scene(vec![entry(0, PICTURE, 9, 9)]);
        let game = |clock: i32| crate::mousescroll::Game { clock, ..Default::default() };
        let mut c = Composer { sprites: sprites(), threads: 3, seasons: Seasons { on: true, fixed: None, year: season::YEAR }, ..Composer::with(Ground::Hard, packs(), 2) };
        let f = frame(&c, &s);
        // At clock 0 (as after loading) it is spring: no spring pack, so the pack without a season applies.
        crate::gamestate::set_test_game(game(0), std::time::Duration::ZERO);
        let _ = c.apply(&f, 1, &[], None);
        assert_eq!(c.packs.season(), Some(Season::Spring));
        assert_eq!(c.large[0].as_ref().unwrap().colour(), &[0xff09_0909]);
        // Three quarters of a year later it is winter, and the winter pack applies.
        crate::gamestate::set_test_game(game(3 * season::YEAR / 4), std::time::Duration::ZERO);
        let _ = c.apply(&f, 1, &[], None);
        assert_eq!(c.packs.season(), Some(Season::Winter));
        assert_eq!(c.large[0].as_ref().unwrap().colour(), &[0xff03_0201]);
        // No map on the screen (the state is older than gamestate::GONE): the season stays, whatever the clock says.
        crate::gamestate::set_test_game(game(0), std::time::Duration::from_secs(1));
        let _ = c.apply(&f, 1, &[], None);
        assert_eq!(c.packs.season(), Some(Season::Winter));
        assert_eq!(c.large[0].as_ref().unwrap().colour(), &[0xff03_0201]);
        // With the graphics off (the default) the clock changes nothing.
        let mut d = Composer { sprites: sprites(), threads: 3, ..Composer::with(Ground::Hard, packs(), 2) };
        let f2 = frame(&d, &s);
        crate::gamestate::set_test_game(game(3 * season::YEAR / 4), std::time::Duration::ZERO);
        let _ = d.apply(&f2, 1, &[], None);
        assert_eq!(d.packs.season(), None);
        assert_eq!(d.large[0].as_ref().unwrap().colour(), &[0xff09_0909]);
    }

    /// A map with a ground of many colours; the game's picture of it has another colour outside the map.
    fn scene(entries: Vec<Entry>) -> Scene {
        let ground: Vec<u16> = (0..W * H).map(|i| (i * 2654435 >> 5) as u16).collect();
        Scene {
            id: 1,
            stride: W,
            height: H,
            rect: RECT,
            masks: [0x7bef, 0x39e7, 0x18e3, 0x0861, 0],
            few: [0x7bef, 0x39e7, 0x18e3],
            drawn: ground.clone(),
            ground,
            entries,
            palettes: vec![std::array::from_fn(|i| if i < 22 { (i as u16) << 11 } else { 0x07e0 })],
            pattern: std::array::from_fn(|r| [(r % 2) as u8; 16]),
            ..Scene::default()
        }
    }

    /// A graphic without gaps.
    fn full(kind: u8, offset: u32, (w, h): (i32, i32), (x, y): (i32, i32), colour: u16) -> Arc<Sprite> {
        let rows = (0..=h as u32).collect();
        let runs = (0..h).map(|r| (0, w as u16, (r * w) as u32)).collect();
        Arc::new(Sprite { file: 10, offset, kind, h, x, y, rows, runs, data: vec![colour; (w * h) as usize] })
    }

    fn entry(sprite: u32, kind: u8, x: i32, y: i32) -> Entry {
        Entry { sprite, kind, x, y, light: 255, part: 0x10000, palette: 0 }
    }

    fn composer(ground: Ground, packs: Packs, sprites: Vec<Arc<Sprite>>) -> Composer {
        composer_k(ground, packs, sprites, 2)
    }

    fn composer_k(ground: Ground, packs: Packs, sprites: Vec<Arc<Sprite>>, factor: usize) -> Composer {
        Composer { sprites, threads: 3, ..Composer::with(ground, packs, factor) }
    }

    /// The game's picture `drawn`, with something else around the map.
    fn frame(c: &Composer, s: &Scene) -> Frame {
        let inside = |i: usize| (RECT[0]..RECT[2]).contains(&((i % W) as i32)) && (RECT[1]..RECT[3]).contains(&((i / W) as i32));
        let pixels = s.drawn.iter().enumerate().flat_map(|(i, &p)| if inside(i) { c.expand[p as usize] } else { 0xff12_3456 }.to_ne_bytes());
        Frame { w: W as u32, h: H as u32, pixels: pixels.collect() }
    }

    fn doubled(f: &Frame) -> Vec<u32> {
        enlarged(f, 2)
    }

    /// The game's picture enlarged `k` times, as the composer without a scene makes it.
    fn enlarged(f: &Frame, k: usize) -> Vec<u32> {
        let p = pixels(&f.pixels);
        (0..k * k * W * H).map(|i| p[i / (k * W) / k * W + i % (k * W) / k]).collect()
    }

    fn at(f: &Frame, x: usize, y: usize) -> u32 {
        at_k(f, x, y, 2)
    }

    fn at_k(f: &Frame, x: usize, y: usize, k: usize) -> u32 {
        pixels(&f.pixels)[y * k * W + x]
    }

    /// Draws `colour(old)` over a rectangle of the game's picture, as far as it is on the map.
    fn draw(s: &mut Scene, (x, y): (i32, i32), (w, h): (i32, i32), colour: impl Fn(u16) -> u16) {
        for yy in y.max(RECT[1])..(y + h).min(RECT[3]) {
            for xx in x.max(RECT[0])..(x + w).min(RECT[2]) {
                let p = &mut s.drawn[yy as usize * W + xx as usize];
                *p = colour(*p);
            }
        }
    }

    /// The night colours what is left of the map's picture; the panel and what was drawn on the map later stay.
    #[test]
    fn the_night_colours_the_map_alone() {
        let c = composer(Ground::Hard, Packs::default(), vec![]);
        let s = scene(vec![]);
        let mut f = frame(&c, &s);
        let (x, y) = (10usize, 20usize);
        pixels_mut(&mut f.pixels)[y * W + x] = 0xffff_ffff;
        for k in 1..=3usize {
            let big: Vec<u32> = (0..k * k * W * H).map(|i| pixels(&f.pixels)[i / (k * W) / k * W + i % (k * W) / k]).collect();
            let mut out = Frame { w: (k * W) as u32, h: (k * H) as u32, pixels: big.iter().flat_map(|p| p.to_ne_bytes()).collect() };
            s.colour(&mut out, &f, daynight::NIGHT);
            for (i, (&new, &old)) in pixels(&out.pixels).iter().zip(&big).enumerate() {
                let (px, py) = (i % (k * W) / k, i / (k * W) / k);
                let map = (RECT[0]..RECT[2]).contains(&(px as i32)) && (RECT[1]..RECT[3]).contains(&(py as i32)) && (px, py) != (x, y);
                let mut want = old.to_ne_bytes();
                if map {
                    daynight::colour(&mut want, daynight::NIGHT);
                }
                assert_eq!(new.to_ne_bytes(), want, "{k} times, {px},{py}");
            }
        }
    }

    /// A menu that covers most of the map is not the map; neither is a frame the scene does not fit.
    #[test]
    fn the_night_leaves_a_menu_alone() {
        let c = composer(Ground::Hard, Packs::default(), vec![]);
        let s = scene(vec![]);
        let mut menu = frame(&c, &s);
        pixels_mut(&mut menu.pixels)[..W * 45].fill(0xff40_5060);
        let small = Frame { w: 20, h: 60, pixels: vec![90; 20 * 60 * 4] };
        for f in [menu, small] {
            let mut out = f.clone();
            s.colour(&mut out, &f, daynight::NIGHT);
            assert!(out.pixels == f.pixels);
        }
    }

    #[test]
    fn without_a_scene_the_picture_is_doubled() {
        let mut c = composer(Ground::Soft, Packs::default(), vec![]);
        let f = frame(&c, &scene(vec![]));
        let out = c.compose(&f, None, None);
        assert_eq!((out.w, out.h), (2 * W as u32, 2 * H as u32));
        assert!(pixels(&out.pixels) == doubled(&f));
    }

    /// Shadow, player colour and picture, cut off at every edge of the map and across the bands.
    #[test]
    fn small_graphics_are_drawn_by_the_games_rules() {
        let sprites = vec![full(SHADOW, 1, (30, 50), (-9, -2), 0), full(COLOUR, 2, (9, 40), (0, 0), 21), full(PICTURE, 3, (12, 30), (3, 5), 0xffff)];
        let mut s = scene(vec![entry(0, SHADOW, 8, 0), entry(1, COLOUR, 1, 20), entry(2, PICTURE, 25, 35), Entry { light: 127, ..entry(2, PICTURE, 0, 0) }]);
        draw(&mut s, (-1, -2), (30, 50), |p| p >> 1 & 0x7bef);
        draw(&mut s, (1, 20), (9, 40), |_| 21 << 11);
        draw(&mut s, (28, 40), (12, 30), |_| 0xffff);
        // Light 127: 16 of 32 parts.
        draw(&mut s, (3, 5), (12, 30), |_| 0x7bef);
        let mut c = composer(Ground::Hard, Packs::default(), sprites);
        c.check = true;
        let f = frame(&c, &s);
        let out = c.compose(&f, Some(&s), None);
        assert_eq!((c.stats.scenes, c.stats.wrong), (1, 0));
        assert!(pixels(&out.pixels) == doubled(&f));
    }

    #[test]
    fn a_building_site_grows_from_the_bottom() {
        let mut s = scene(vec![Entry { part: 0x8000, ..entry(0, PICTURE, 10, 10) }]);
        // (24 + 8) / 2 = 16 rows from the bottom, the upper 8 of them with the pattern: here every second one.
        draw(&mut s, (10, 26), (8, 8), |_| 0xffff);
        for row in [19, 21, 23, 25] {
            draw(&mut s, (10, row), (8, 1), |_| 0xffff);
        }
        let mut c = composer(Ground::Hard, Packs::default(), vec![full(PICTURE, 1, (8, 24), (0, 0), 0xffff)]);
        let f = frame(&c, &s);
        assert!(pixels(&c.compose(&f, Some(&s), None).pixels) == doubled(&f));
    }

    #[test]
    fn a_large_graphic_replaces_the_small_one() {
        // 6x4 output pixels: the left half covers, the right half half does.
        let row = [[9, 8, 7, 255], [9, 8, 7, 255], [9, 8, 7, 255], [255, 255, 255, 128], [255, 255, 255, 128], [255, 255, 255, 128]].concat();
        let g = |offset, kind, pixels| Graphic { offset, clothes: 0, kind, at: (1, 1), size: (6, 4), pixels };
        let packs = Packs::from_bytes(10, 2, &pack(&[g(5, 1, row.repeat(4)), g(6, 0, vec![255; 24])]));
        // The game's own graphics are bigger, so that a wrong choice shows; the second one sticks out on the left.
        let mut s = scene(vec![entry(1, SHADOW, 20, 20), entry(0, PICTURE, 10, 22), entry(0, PICTURE, 2, 40)]);
        s.ground.fill(0);
        s.drawn.fill(0);
        draw(&mut s, (10, 22), (9, 9), |_| 0xffff);
        s.ground[21 * W + 21] = 0xffff;
        let mut c = composer(Ground::Hard, packs, vec![full(PICTURE, 5, (9, 9), (0, 0), 0xffff), full(SHADOW, 6, (9, 9), (0, 0), 0)]);
        let f = frame(&c, &s);
        let out = c.compose(&f, Some(&s), None);
        for y in 0..4 {
            for x in 0..6 {
                assert_eq!(at(&out, 22 + x, 46 + y), if x < 3 { 0xff07_0809 } else { 0xff80_8080 }, "{x} {y}");
                // From column 3 on, and the map starts at column 4.
                let left = [0xff12_3456, 0xff12_3456, 0xff07_0809, 0xff80_8080, 0xff80_8080, 0xff80_8080][x];
                assert_eq!(at(&out, 6 + x, 82 + y), left, "{x} {y}");
            }
        }
        assert_eq!((at(&out, 28, 46), at(&out, 22, 45), at(&out, 22, 50)), (0xff00_0000, 0xff00_0000, 0xff00_0000));
        // Half of the light is left in a shadow.
        assert_eq!(at(&out, 42, 42), 0xff80_8080);
    }

    #[test]
    fn a_large_figure_wears_the_players_colour() {
        let mut dressed = [9, 8, 7, 255].repeat(4);
        dressed.extend([255, 255, 255, 255, 0, 0, 0, 0]);
        let g = Graphic { offset: 5, clothes: 7, kind: 1, at: (0, 0), size: (2, 2), pixels: dressed };
        let file = pack(&[g]);
        for (clothes, colours) in [(7, [0xff00_00ad, 0xff07_0809]), (8, [0xffff_ffff, 0xffff_ffff])] {
            let mut s = scene(vec![entry(0, COLOUR, 10, 10), entry(1, PICTURE, 10, 10)]);
            s.ground.fill(0);
            s.drawn.fill(0);
            let mut c = composer(Ground::Hard, Packs::from_bytes(10, 2, &file), vec![full(COLOUR, clothes, (1, 1), (0, 0), 21), full(PICTURE, 5, (1, 1), (0, 0), 0xffff)]);
            let f = frame(&c, &s);
            let out = c.compose(&f, Some(&s), None);
            // The clothes of another figure: both from the game's own graphics.
            assert_eq!([at(&out, 20, 20), at(&out, 20, 21)], colours);
        }
    }

    #[test]
    fn what_the_game_draws_afterwards_stays_on_top() {
        let g = Graphic { offset: 5, clothes: 0, kind: 1, at: (0, 0), size: (8, 8), pixels: vec![255; 256] };
        let s = scene(vec![entry(0, PICTURE, 10, 10)]);
        let mut c = composer(Ground::Soft, Packs::from_bytes(10, 2, &pack(&[g])), vec![full(PICTURE, 5, (4, 4), (0, 0), 0)]);
        let mut f = frame(&c, &s);
        f.pixels[4 * (11 * W + 12)..][..4].copy_from_slice(&[1, 2, 3, 255]);
        let out = c.compose(&f, Some(&s), None);
        let new: Vec<_> = (0..4 * W * H).filter(|&i| pixels(&out.pixels)[i] == 0xff03_0201).map(|i| (i % (2 * W), i / (2 * W))).collect();
        assert_eq!(new, [(24, 22), (25, 22), (24, 23), (25, 23)]);
        assert_eq!(at(&out, 26, 22), 0xffff_ffff);
    }

    fn placed(x: i32, y: i32, text: sharptext::Text) -> Placed {
        let clip = [x, y, x + text.w as i32, y + text.h as i32];
        Placed { text: Arc::new(text), x, y, clip }
    }

    /// Draws a text of 2x2 pixels, of which the upper left is set, onto the frame; the large letter is one of its four.
    fn write(c: &Composer, f: &mut Frame, x: i32, y: i32, color: u16) -> Placed {
        let at = |i: usize| (y as usize + i / 2) * W + x as usize + i % 2;
        let under: Vec<u16> = (0..4).map(|i| pack565(pixels(&f.pixels)[at(i)]) as u16).collect();
        let after = vec![color, under[1], under[2], 0];
        for i in 0..4 {
            pixels_mut(&mut f.pixels)[at(i)] = c.expand[after[i] as usize];
        }
        let mut cover = vec![0; 16];
        cover[0] = 255;
        cover[1] = 128;
        placed(x, y, sharptext::Text { what: sharptext::What::Letters, w: 2, h: 2, under, after, behind: Vec::new(), scale: 2, cover, color, shadow: true })
    }

    fn even(c: &Composer, colour: u16) -> Frame {
        Frame { w: W as u32, h: H as u32, pixels: c.expand[colour as usize].to_ne_bytes().repeat(W * H) }
    }

    #[test]
    fn a_large_text_leaves_nothing_of_the_small_one() {
        let mut c = composer(Ground::Hard, Packs::default(), vec![]);
        let (white, back) = (0xffff_ffff, c.expand[0x4208]);
        let mut f = even(&c, 0x4208);
        let t = write(&c, &mut f, 10, 10, 0xffff);
        let out = c.with_texts(&f, 0, None, &[t], None);
        let changed: Vec<_> = (0..4 * W * H).filter(|&i| pixels(&out.pixels)[i] != back).map(|i| (i % (2 * W), i / (2 * W))).collect();
        assert_eq!(changed, [(20, 20), (21, 20), (22, 22), (23, 22)]);
        assert_eq!([at(&out, 20, 20), at(&out, 21, 20), at(&out, 22, 22), at(&out, 23, 22)], [white, mix(back, white, 129), 0xff00_0000, mix(back, 0, 129)]);
    }

    #[test]
    fn letters_can_be_three_times_as_large() {
        let expand: Vec<u32> = (0..0x1_0000).map(|v| 0xff00_0000 | v).collect();
        let mut cover = vec![0; 36];
        cover[0] = 255;
        cover[2 * 6 + 2] = 255;
        let t = placed(1, 1, sharptext::Text { what: sharptext::What::Letters, w: 2, h: 2, under: vec![5; 4], after: vec![9, 5, 5, 0], behind: Vec::new(), scale: 3, cover, color: 9, shadow: true });
        let mut out = vec![expand[5]; 9 * 16];
        put_on(&mut out, (4, 4), &[t], &[vec![true; 4]], &[Moved::new()], &expand);
        let changed: Vec<_> = (0..out.len()).filter(|&i| out[i] != expand[5]).map(|i| (i % 12, i / 12, out[i] & 0xffff)).collect();
        assert_eq!(changed, [(3, 3, 9), (5, 5, 9), (6, 6, 0), (8, 8, 0)]);
    }

    #[test]
    fn what_covers_a_text_stays_and_a_text_that_is_gone_is_not_drawn() {
        let mut c = composer(Ground::Hard, Packs::default(), vec![]);
        let mut f = even(&c, 0x4208);
        let t = write(&c, &mut f, 10, 10, 0xffff);
        // The shadow's pixel is painted over: the letter is still large, the shadow is not there.
        let red = 0xff00_00ff;
        pixels_mut(&mut f.pixels)[11 * W + 11] = red;
        let out = c.with_texts(&f, 0, None, std::slice::from_ref(&t), None);
        assert_eq!((at(&out, 20, 20), at(&out, 21, 21), at(&out, 22, 22), at(&out, 23, 23)), (0xffff_ffff, c.expand[0x4208], red, red));
        // The letter too: only the shadow's black would be left, which may be anything.
        pixels_mut(&mut f.pixels)[10 * W + 10] = red;
        pixels_mut(&mut f.pixels)[11 * W + 11] = 0xff00_0000;
        let out = c.with_texts(&f, 0, None, &[t], None);
        assert!(pixels(&out.pixels) == doubled(&f));
    }

    #[test]
    fn a_text_on_a_text_uncovers_the_first() {
        let mut c = composer(Ground::Hard, Packs::default(), vec![]);
        let mut f = even(&c, 0x4208);
        let a = write(&c, &mut f, 10, 10, 0xf800);
        let b = write(&c, &mut f, 10, 10, 0xffff);
        let out = c.with_texts(&f, 0, None, &[a, b], None);
        assert_eq!((at(&out, 20, 20), at(&out, 20, 21), at(&out, 22, 22)), (0xffff_ffff, c.expand[0x4208], 0xff00_0000));
    }

    /// On the map the large graphics show around the letters.
    #[test]
    fn a_text_on_the_map_stands_on_the_large_graphics() {
        let g = Graphic { offset: 5, clothes: 0, kind: 1, at: (0, 0), size: (16, 16), pixels: [9, 8, 7, 255].repeat(256) };
        let mut s = scene(vec![entry(0, PICTURE, 10, 10)]);
        draw(&mut s, (10, 10), (8, 8), |_| 0x1234);
        let mut c = composer(Ground::Hard, Packs::from_bytes(10, 2, &pack(&[g])), vec![full(PICTURE, 5, (8, 8), (0, 0), 0x1234)]);
        let mut f = frame(&c, &s);
        let t = write(&c, &mut f, 12, 12, 0xffff);
        let out = c.with_texts(&f, 0, Some(&s), &[t], None);
        assert_eq!((at(&out, 24, 24), at(&out, 24, 25), at(&out, 27, 27), at(&out, 26, 26)), (0xffff_ffff, 0xff07_0809, 0xff07_0809, 0xff00_0000));
    }

    /// A menu took the map's place without a new scene.
    #[test]
    fn a_scene_that_is_gone_is_not_used() {
        let s = scene(vec![]);
        let mut c = composer(Ground::Soft, Packs::default(), vec![]);
        let f = Frame { w: W as u32, h: H as u32, pixels: [1, 2, 3, 255].repeat(W * H) };
        assert!(pixels(&c.compose(&f, Some(&s), None).pixels) == doubled(&f));
        assert_eq!(c.stats.scenes, 0);
    }

    #[test]
    fn the_soft_ground_keeps_even_areas_and_smooths_edges() {
        let mut c = composer(Ground::Soft, Packs::default(), vec![]);
        for edge in [false, true] {
            let mut s = scene(vec![]);
            for i in 0..W * H {
                s.ground[i] = if edge && i % W >= 20 { 0xffff } else { 0x4208 };
            }
            s.drawn.clone_from(&s.ground);
            let f = frame(&c, &s);
            let out = c.compose(&f, Some(&s), None);
            if !edge {
                assert!(pixels(&out.pixels) == doubled(&f));
                continue;
            }
            // The same in every row, bands included; two new shades between the areas, nothing changed further away.
            let row: Vec<u32> = (0..2 * W).map(|x| at(&out, x, 6)).collect();
            assert!((6..114).all(|y| (0..2 * W).all(|x| at(&out, x, y) == row[x])));
            let red = |x: usize| row[x] & 255;
            assert!(red(39) > red(36) && red(39) < red(40) && red(40) < red(43));
            assert_eq!((row[36], row[43]), (c.expand[0x4208], 0xffff_ffff));
        }
    }

    /// The own ground needs its tiles and the corners; without either the ground is smoothed and the game's waves stay.
    #[test]
    fn the_own_ground_replaces_ground_and_waves() {
        use crate::boden::tests::{kacheln, karte};
        let wave = Arc::new(Sprite { file: 1, ..Arc::into_inner(full(PICTURE, *WAVES.start(), (8, 8), (0, 0), 0xf800)).unwrap() });
        let mut s = scene(vec![entry(0, PICTURE, 10, 10)]);
        draw(&mut s, (10, 10), (8, 8), |_| 0xf800);
        let mut soft = composer(Ground::Soft, Packs::default(), vec![wave.clone()]);
        let f = frame(&soft, &s);
        let soft = soft.compose(&f, Some(&s), None);
        assert_eq!(at(&soft, 24, 24), 0xff00_00ff);

        let mut c = composer(Ground::Eigen, Packs::default(), vec![wave]);
        assert!(c.compose(&f, Some(&s), None).pixels == soft.pixels);
        c.own = Some(Boden::neu(&kacheln(2), 2).unwrap());
        assert!(c.compose(&f, Some(&s), None).pixels == soft.pixels);

        s.corners = karte((40, 60), (0, 0), |_, _| 0x10);
        let out = c.compose(&f, Some(&s), None);
        assert_ne!(at(&out, 24, 24), 0xff00_00ff);
        // Around the map nothing changes.
        assert_eq!((at(&out, 7, 20), at(&out, 72, 20)), (at(&soft, 7, 20), at(&soft, 72, 20)));
        c.waves = true;
        assert_eq!(at(&c.compose(&f, Some(&s), None), 24, 24), 0xff00_00ff);
    }

    #[test]
    fn the_own_ground_can_only_be_chosen_with_tiles() {
        assert!(Ground::parse(" Eigen") == Ok(Ground::Eigen) && Ground::parse("x").is_err());
        let mut c = composer(Ground::Hard, Packs::default(), vec![]);
        let next = |c: &mut Composer| {
            c.toggle_ground();
            c.ground
        };
        assert_eq!([next(&mut c), next(&mut c)], [Ground::Soft, Ground::Hard]);
        c.own = Some(Boden::neu(&crate::boden::tests::kacheln(2), 2).unwrap());
        assert_eq!([next(&mut c), next(&mut c), next(&mut c)], [Ground::Soft, Ground::Eigen, Ground::Hard]);
    }

    /// The generalized Catmull-Rom weights are bit for bit the old 2× ones at the old phases, so the 2× path is
    /// unchanged; the test pins the constants the 2× code always used.
    #[test]
    fn the_smoothing_weights_match_the_old_ones() {
        let old: [f32; 4] = [-0.0703125, 0.8671875, 0.2265625, -0.0234375];
        assert_eq!(cr(0.25).map(f32::to_bits), old.map(f32::to_bits));
        assert_eq!(cr(0.75).map(f32::to_bits), [old[3], old[2], old[1], old[0]].map(f32::to_bits));
    }

    #[test]
    fn without_a_scene_the_picture_is_enlarged_three_times() {
        let mut c = composer_k(Ground::Soft, Packs::default(), vec![], 3);
        let f = frame(&c, &scene(vec![]));
        let out = c.compose(&f, None, None);
        assert_eq!((out.w, out.h), (3 * W as u32, 3 * H as u32));
        assert!(pixels(&out.pixels) == enlarged(&f, 3));
    }

    /// Shadow, player colour and picture at 3×, cut off at every edge of the map and across the bands: every game
    /// pixel becomes a 3×3 block of what the game's rules give, so the check against the game's picture stays exact.
    #[test]
    fn small_graphics_at_three_times_are_drawn_by_the_games_rules() {
        let sprites = vec![full(SHADOW, 1, (30, 50), (-9, -2), 0), full(COLOUR, 2, (9, 40), (0, 0), 21), full(PICTURE, 3, (12, 30), (3, 5), 0xffff)];
        let mut s = scene(vec![entry(0, SHADOW, 8, 0), entry(1, COLOUR, 1, 20), entry(2, PICTURE, 25, 35), Entry { light: 127, ..entry(2, PICTURE, 0, 0) }]);
        draw(&mut s, (-1, -2), (30, 50), |p| p >> 1 & 0x7bef);
        draw(&mut s, (1, 20), (9, 40), |_| 21 << 11);
        draw(&mut s, (28, 40), (12, 30), |_| 0xffff);
        draw(&mut s, (3, 5), (12, 30), |_| 0x7bef);
        let mut c = composer_k(Ground::Hard, Packs::default(), sprites, 3);
        c.check = true;
        let f = frame(&c, &s);
        let out = c.compose(&f, Some(&s), None);
        assert_eq!((c.stats.scenes, c.stats.wrong), (1, 0));
        assert!(pixels(&out.pixels) == enlarged(&f, 3));
    }

    #[test]
    fn a_building_site_grows_from_the_bottom_at_three_times() {
        let mut s = scene(vec![Entry { part: 0x8000, ..entry(0, PICTURE, 10, 10) }]);
        draw(&mut s, (10, 26), (8, 8), |_| 0xffff);
        for row in [19, 21, 23, 25] {
            draw(&mut s, (10, row), (8, 1), |_| 0xffff);
        }
        let mut c = composer_k(Ground::Hard, Packs::default(), vec![full(PICTURE, 1, (8, 24), (0, 0), 0xffff)], 3);
        c.check = true;
        let f = frame(&c, &s);
        let out = c.compose(&f, Some(&s), None);
        assert_eq!(c.stats.wrong, 0);
        assert!(pixels(&out.pixels) == enlarged(&f, 3));
    }

    /// A 3× pack graphic replaces the game's own graphic at a 3× composer, and only there: at a 2× composer the same
    /// pack is not read as native, and the game's own graphic is enlarged instead (the documented fallback).
    #[test]
    fn a_large_graphic_applies_only_at_its_own_factor() {
        let g = |factor: usize| Graphic { offset: 5, clothes: 0, kind: 1, at: (0, 0), size: (2 * factor as u16, 2 * factor as u16), pixels: [9, 8, 7, 255].repeat(4 * factor * factor) };
        let three = pack_factor(3, &[g(3)]);
        let sprites = || vec![full(PICTURE, 5, (2, 2), (0, 0), 0x1234)];
        let mut s = scene(vec![entry(0, PICTURE, 10, 10)]);
        draw(&mut s, (10, 10), (2, 2), |_| 0x1234);
        // 3× composer with the 3× pack: the large graphic covers its 6×6 output block.
        let mut c = composer_k(Ground::Hard, Packs::from_bytes(10, 3, &three), sprites(), 3);
        let f = frame(&c, &s);
        let out = c.compose(&f, Some(&s), None);
        assert!(matches!(c.plan(&s, false)[0], Plan::Large));
        for y in 30..36 {
            for x in 30..36 {
                assert_eq!(at_k(&out, x, y, 3), 0xff07_0809, "{x} {y}");
            }
        }
        assert_ne!(at_k(&out, 36, 30, 3), 0xff07_0809);
        // 2× composer with the same 3× pack: fallback to the game's own graphic, enlarged 2×.
        let mut d = composer_k(Ground::Hard, Packs::from_bytes(10, 2, &three), sprites(), 2);
        let f2 = frame(&d, &s);
        let out2 = d.compose(&f2, Some(&s), None);
        assert!(matches!(d.plan(&s, false)[0], Plan::Small));
        for y in 20..24 {
            for x in 20..24 {
                assert_eq!(at_k(&out2, x, y, 2), d.expand[0x1234], "{x} {y}");
            }
        }
        // And a 2× pack at a 3× composer falls back as well, never read as native 3×.
        let two = pack(&[g(2)]);
        let mut e = composer_k(Ground::Hard, Packs::from_bytes(10, 3, &two), sprites(), 3);
        let f3 = frame(&e, &s);
        let out3 = e.compose(&f3, Some(&s), None);
        assert!(matches!(e.plan(&s, false)[0], Plan::Small));
        assert_eq!(at_k(&out3, 30, 30, 3), e.expand[0x1234]);
    }

    #[test]
    fn the_soft_ground_at_three_times_keeps_even_areas_and_smooths_edges() {
        for edge in [false, true] {
            let mut s = scene(vec![]);
            for i in 0..W * H {
                s.ground[i] = if edge && i % W >= 20 { 0xffff } else { 0x4208 };
            }
            s.drawn.clone_from(&s.ground);
            let mut c = composer_k(Ground::Soft, Packs::default(), vec![], 3);
            let f = frame(&c, &s);
            let out = c.compose(&f, Some(&s), None);
            assert_eq!((out.w, out.h), (3 * W as u32, 3 * H as u32));
            if !edge {
                assert!(pixels(&out.pixels) == enlarged(&f, 3));
                continue;
            }
            // The same in every row, bands included; new shades only between the areas.
            let row: Vec<u32> = (0..3 * W).map(|x| at_k(&out, x, 18, 3)).collect();
            assert!((18..171).all(|y| (0..3 * W).all(|x| at_k(&out, x, y, 3) == row[x])));
            let red = |x: usize| row[x] & 255;
            assert_eq!((row[54], row[65]), (c.expand[0x4208], 0xffff_ffff));
            assert!(red(59) > red(54) && red(59) < red(65), "{row:?}");
        }
    }

    #[test]
    fn the_own_ground_at_three_times_replaces_the_smoothed_one() {
        use crate::boden::tests::{kacheln, karte};
        let mut s = scene(vec![]);
        s.corners = karte((40, 60), (0, 0), |_, _| 0x10);
        let mut soft = composer_k(Ground::Soft, Packs::default(), vec![], 3);
        let f = frame(&soft, &s);
        let soft_out = soft.compose(&f, Some(&s), None);
        let mut c = composer_k(Ground::Eigen, Packs::default(), vec![], 3);
        c.own = Some(Boden::neu(&kacheln(3), 3).unwrap());
        let out = c.compose(&f, Some(&s), None);
        assert_eq!((out.w, out.h), (3 * W as u32, 3 * H as u32));
        // On the map the own ground replaces the smoothed one; around the map nothing changes.
        assert_ne!(at_k(&out, 24, 24, 3), at_k(&soft_out, 24, 24, 3));
        assert_eq!((at_k(&out, 7, 20, 3), at_k(&out, 110, 20, 3)), (at_k(&soft_out, 7, 20, 3), at_k(&soft_out, 110, 20, 3)));
    }

    /// Texts at 3×: the small letters are taken off and the large ones drawn, as at 2×.
    #[test]
    fn a_large_text_at_three_times_leaves_nothing_of_the_small_one() {
        let mut c = composer_k(Ground::Hard, Packs::default(), vec![], 3);
        let (white, back) = (0xffff_ffff, c.expand[0x4208]);
        let mut f = even(&c, 0x4208);
        let mut cover = vec![0; 9 * 4];
        cover[0] = 255;
        cover[1] = 128;
        let t = placed(10, 10, sharptext::Text { what: sharptext::What::Letters, w: 2, h: 2, under: vec![0x4208; 4], after: vec![0xffff, 0x4208, 0x4208, 0], behind: Vec::new(), scale: 3, cover, color: 0xffff, shadow: true });
        for i in 0..4 {
            let at = (10 + i / 2) * W + 10 + i % 2;
            pixels_mut(&mut f.pixels)[at] = c.expand[[0xffff, 0x4208, 0x4208, 0][i] as usize];
        }
        let out = c.with_texts(&f, 0, None, &[t], None);
        assert_eq!((out.w, out.h), (3 * W as u32, 3 * H as u32));
        assert_eq!(at_k(&out, 30, 30, 3), white);
        assert_eq!(at_k(&out, 31, 30, 3), mix(back, white, 129));
        assert_eq!(at_k(&out, 30, 31, 3), back);
    }

    #[test]
    fn a_moving_graphic_shows_the_picture_of_the_moment() {
        let g = |kind, v| Graphic { offset: 5, clothes: 0, kind, at: (0, 0), size: (2, 2), pixels: [v, v, v, 255].repeat(4) };
        let packs = Packs::from_bytes(10, 2, &pack(&[g(1, 10), g(0x41, 20), g(0x42, 30)]));
        let mut c = composer(Ground::Hard, packs, vec![full(PICTURE, 5, (4, 4), (0, 0), 1)]);
        let s = scene(vec![entry(0, PICTURE, 10, 22)]);
        let f = frame(&c, &s);
        // In the middle of each picture, so that a slow computer does not matter; the last one is the first again.
        for (ms, colour) in [(20, 0xff0a_0a0a), (84, 0xff14_1414), (148, 0xff1e_1e1e), (212, 0xff0a_0a0a)] {
            c.started = std::time::Instant::now() - std::time::Duration::from_millis(ms);
            assert_eq!(at(&c.compose(&f, Some(&s), None), 20, 44), colour, "{ms}");
        }
    }
}
