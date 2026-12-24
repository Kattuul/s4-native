//! `--hd`: the objects on the map (buildings, figures, shadows, player colours) in twice the resolution.
//!
//! The game draws its picture as always; nothing it reads or writes changes. At the hooks around its drawing loops this
//! module copies what the picture is made of: the ground, the list of objects in drawing order, and the picture once the
//! objects are on it. The window then puts together a picture of twice the size: the ground, the objects from that list,
//! and on top every pixel of the game's finished picture that differs from the copied one (selection, texts, messages,
//! panel), doubled. A picture without such a list (menus, movies) is doubled as a whole.
//!
//! Graphics of twice the size come from pack files made beforehand (`hdpack.rs`); an object without one is drawn from
//! the game's own graphic, doubled, by the game's rules: then the result is the game's picture, doubled, bit for bit
//! (`S3_HD_CHECK=1` compares every picture).

use crate::hdpack::{Large, Packs};
use s4_host::present::{self, Frame};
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

const SHADOW: u8 = 0;
const PICTURE: u8 = 1;
const COLOUR: u8 = 2;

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
struct Scene {
    id: u64,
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

/// Starts the taking of scenes; false if this is not the S3.EXE whose addresses are known.
pub fn enable(exe: &[u8]) -> bool {
    if crate::slotnames::sha256_hex(exe) != crate::slotmenu::EXE_SHA256 {
        eprintln!("hd: unknown EXE, the picture is only doubled");
        return false;
    }
    STORE.set(Mutex::new(Store::default())).is_ok()
}

fn low(v: u32) -> i32 {
    v as u16 as i16 as i32
}

/// Reads the graphic at `z`, `offset` bytes into the game's file.
fn decode(m: Mem, z: u32, file: u8, offset: u32, kind: u8) -> Option<Sprite> {
    let (w, h) = (m.r16(z + 4) as i32, m.r16(z + 6) as i32);
    let (x, y) = (m.r16(z + 8) as i16 as i32, m.r16(z + 10) as i16 as i32);
    if w > 2048 || h > 2048 {
        return None;
    }
    // There are graphics of no size: nothing to draw.
    let h = if w == 0 { 0 } else { h };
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
    fn sprite(&mut self, c: &Cpu, z: u32, kind: u8) -> Option<u32> {
        match self.by_address.entry((z, kind)) {
            MapEntry::Occupied(e) => Some(*e.get()),
            MapEntry::Vacant(e) => {
                let (file, start) = self.starts.iter().enumerate().filter(|&(_, &a)| a != 0 && a <= z).max_by_key(|&(_, &a)| a)?;
                let place = (file as u8, z - start, kind);
                let i = match self.by_place.get(&place) {
                    Some(&i) => i,
                    None => {
                        let Some(sprite) = decode(c.mem, z, place.0, place.1, kind) else {
                            eprintln!("hd: cannot read graphic {:02} {:#x} kind {kind}", place.0, place.1);
                            return None;
                        };
                        self.sprites.push(Arc::new(sprite));
                        self.by_place.insert(place, self.sprites.len() as u32 - 1);
                        self.sprites.len() as u32 - 1
                    }
                };
                e.insert(i);
                Some(i)
            }
        }
    }

    /// The lists in drawing order: all shadows, then the figures and buildings, each after its player colour.
    fn read(&mut self, c: &Cpu, s: &mut Scene) -> Option<()> {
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
                    let sprite = self.sprite(c, z, SHADOW)?;
                    s.entries.push(Entry { sprite, kind: SHADOW, x: low(m.r32(e + 4)), y: low(m.r32(e + 8)), light: 255, part, palette: 0 });
                }
                i = m.r32(e);
            }
        }
        for row in 0..250u32 {
            let mut i = row;
            for _ in 0..m.r32(o + 0x4b148 + 4 * row).min(8000) {
                let e = o + 0x14260 + 28 * i;
                let j = m.r32(e + 20);
                if j != 0 {
                    let t = o + 0x4b534 + 20 * j;
                    let (p, z) = (m.r32(t + 12), m.r32(t + 16));
                    if z != 0 {
                        let sprite = self.sprite(c, z, COLOUR)?;
                        let palette = palettes.iter().position(|&q| q == p).unwrap_or_else(|| {
                            palettes.push(p);
                            s.palettes.push(std::array::from_fn(|k| m.r16(p + 2 * k as u32) as u16));
                            palettes.len() - 1
                        });
                        s.entries.push(Entry { sprite, kind: COLOUR, x: low(m.r32(t + 4)), y: low(m.r32(t + 8)), light: 255, part: 0x10000, palette: palette as u32 });
                    }
                }
                let (part, z) = (m.r32(e + 16), m.r32(e + 24));
                if z != 0 && part != 0 {
                    let sprite = self.sprite(c, z, PICTURE)?;
                    s.entries.push(Entry { sprite, kind: PICTURE, x: low(m.r32(e + 4)), y: low(m.r32(e + 8)), light: m.r32(e + 12), part, palette: 0 });
                }
                i = m.r32(e);
            }
        }
        Some(())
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

/// Says why a picture is only doubled, the first few times.
fn refused(why: &str) {
    static SAID: AtomicU32 = AtomicU32::new(0);
    if SAID.fetch_add(1, Relaxed) < 5 {
        eprintln!("hd: picture not taken: {why}");
    }
}

/// The lifted code is at [`BEFORE`] or [`AFTER`].
pub fn on_hook(c: &mut Cpu, addr: u32) {
    let Some(m) = STORE.get() else { return };
    let mut store = m.lock().unwrap_or_else(|e| e.into_inner());
    let m = c.mem;
    if addr == BEFORE {
        store.building = None;
        if !SHARP.load(Relaxed) {
            return;
        }
        let (pitch, data, height) = (m.r32(c.ebx + 0x90) as usize, m.r32(c.ebx + 0xa4), m.r32(HEIGHT) as usize);
        if data == 0 || pitch > 8192 || height > 4096 {
            refused(&format!("data {data:#x}, pitch {pitch}, height {height}"));
            return;
        }
        let mut s = store.blank();
        s.stride = pitch / 2;
        s.height = height;
        s.rect = std::array::from_fn(|i| m.r32(c.ebp.wrapping_sub(0x94) + 4 * i as u32) as i32);
        s.masks = std::array::from_fn(|i| m.r32(SHADING + 4 * (2 + i as u32)) & 0xffff);
        s.few = std::array::from_fn(|i| m.r32(SHADING + 4 * (7 + i as u32)));
        s.chequered = m.r32(SHADING + 4 * 14) == 1;
        s.phase = (m.r32(c.edi + 4).wrapping_add(m.r32(c.edi + 8)) & 1) as i32;
        s.pattern = std::array::from_fn(|r| std::array::from_fn(|k| m.r8(PATTERN + 16 * r as u32 + k as u32) as u8));
        let [l, t, r, b] = s.rect;
        if l < 0 || t < 0 || r > s.stride as i32 || b > height as i32 || l >= r || t >= b || store.read(c, &mut s).is_none() {
            refused(&format!("rect {:?} of {}x{height}, {} entries read", s.rect, s.stride, s.entries.len()));
            return;
        }
        copy(c, &mut s.ground, pitch * height);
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

/// How the ground is enlarged: every pixel four times, or smoothed (Catmull-Rom).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ground {
    Hard,
    Soft,
}

impl Ground {
    pub fn parse(s: &str) -> Result<Ground, String> {
        match s.trim().to_ascii_lowercase().as_str() {
            "hard" => Ok(Ground::Hard),
            "soft" => Ok(Ground::Soft),
            o => Err(format!("unknown ground {o:?}: use soft or hard")),
        }
    }
}

/// The window's side: puts the pictures together.
pub struct Composer {
    ground: Ground,
    packs: Packs,
    sprites: Vec<Arc<Sprite>>,
    /// The large graphic of each sprite.
    large: Vec<Option<Arc<Large>>>,
    expand: Vec<u32>,
    threads: usize,
    /// S3_HD_CHECK=1: no large graphics, and every picture is compared with the game's, doubled.
    check: bool,
    /// S3_HD_TRACE=1: times, and the graphics that no pack has.
    trace: bool,
    stats: Stats,
    missing: HashSet<u32>,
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
    expand: &'a [u32],
    sprites: &'a [Arc<Sprite>],
    large: &'a [Option<Arc<Large>>],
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

impl Composer {
    /// `ground`: none for the smoothed one if there are large graphics; without them the picture is the game's, doubled.
    pub fn new(ground: Option<Ground>, dir: PathBuf) -> Composer {
        let on = |n| std::env::var(n).is_ok_and(|v| v == "1");
        let check = on("S3_HD_CHECK");
        let packs = if check { Packs::default() } else { Packs::open(dir) };
        let ground = match ground {
            _ if check => Ground::Hard,
            Some(g) => g,
            None if packs.is_empty() => Ground::Hard,
            None => Ground::Soft,
        };
        Composer { check, trace: on("S3_HD_TRACE"), ..Composer::with(ground, packs) }
    }

    fn with(ground: Ground, packs: Packs) -> Composer {
        let expand = (0..65536u32)
            .map(|v| {
                let (r, g, b) = (v >> 11, (v >> 5) & 63, v & 31);
                (r << 3 | r >> 2) | (g << 2 | g >> 4) << 8 | (b << 3 | b >> 2) << 16 | 0xff00_0000
            })
            .collect();
        let threads = std::thread::available_parallelism().map_or(4, |n| (n.get() / 2).clamp(1, 8));
        Composer {
            ground,
            packs,
            sprites: Vec::new(),
            large: Vec::new(),
            expand,
            threads,
            check: false,
            trace: false,
            stats: Stats::default(),
            missing: HashSet::new(),
        }
    }

    fn sharp(&self) -> bool {
        SHARP.load(Relaxed)
    }

    /// Between the large graphics and the game's picture, doubled.
    pub fn toggle(&mut self) {
        SHARP.store(!self.sharp(), Relaxed);
        eprintln!("hd: {}", if self.sharp() { "on" } else { "off" });
    }

    pub fn toggle_ground(&mut self) {
        self.ground = if self.ground == Ground::Hard { Ground::Soft } else { Ground::Hard };
        eprintln!("hd: ground {:?}", self.ground);
    }

    fn scene(&mut self, id: u64) -> Option<Arc<Scene>> {
        let store = STORE.get()?.lock().unwrap_or_else(|e| e.into_inner());
        let s = store.done.iter().find(|s| s.id == id).cloned();
        for i in self.sprites.len()..store.sprites.len() {
            self.sprites.push(store.sprites[i].clone());
        }
        s
    }

    /// The game's frame `f`, which shows the scene `id` (0: none), in twice the size; `out` is a frame to reuse.
    pub fn apply(&mut self, f: &Frame, id: u64, out: Option<Frame>) -> Frame {
        let t = std::time::Instant::now();
        let scene = if self.sharp() && id != 0 { self.scene(id) } else { None };
        let out = self.compose(f, scene.as_deref(), out);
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

    fn compose(&mut self, f: &Frame, scene: Option<&Scene>, out: Option<Frame>) -> Frame {
        let (w, h) = (f.w as usize, f.h as usize);
        let bytes = w * h * 16;
        let mut out = match out {
            Some(o) if o.pixels.len() == bytes => o,
            _ => Frame { w: 0, h: 0, pixels: vec![0; bytes] },
        };
        (out.w, out.h) = (2 * f.w, 2 * f.h);
        let scene = scene.filter(|s| s.stride >= w && s.height >= h && s.rect[2] as usize <= w && s.rect[3] as usize <= h);
        let src = pixels(&f.pixels);
        // The scene's picture may be gone already (a menu without a new map picture): then too little of it is left.
        let scene = scene.filter(|s| {
            let [l, t, r, b] = s.rect.map(|v| v as usize);
            let (mut same, mut all) = (0, 0);
            for y in (t..b).step_by(7) {
                for x in (l + y % 5..r).step_by(5) {
                    all += 1;
                    same += (self.expand[s.drawn[y * s.stride + x] as usize] == src[y * w + x]) as usize;
                }
            }
            same * 2 >= all
        });
        for i in self.large.len()..self.sprites.len() {
            let s = &self.sprites[i];
            self.large.push(self.packs.find(s.file, s.kind, s.offset));
        }
        let mut plan = Vec::new();
        if let Some(s) = scene {
            self.stats.scenes += 1;
            plan = self.plan(s);
        }
        let wrong = AtomicUsize::new(0);
        {
            let (a, dst, z) = unsafe { out.pixels.align_to_mut::<u32>() };
            assert!(a.is_empty() && z.is_empty());
            const BAND: usize = 24;
            let bands = Mutex::new(dst.chunks_mut(4 * w * BAND).enumerate());
            let job = scene.map(|s| Job { s, f: src, width: w, expand: &self.expand, sprites: &self.sprites, large: &self.large, soft: self.ground == Ground::Soft, check: self.check, plan: &plan });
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
                        None => double(band, &src[y0 * w..], w),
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
    fn plan(&mut self, s: &Scene) -> Vec<Plan> {
        let mut plan = vec![Plan::Small; s.entries.len()];
        for (i, e) in s.entries.iter().enumerate() {
            if e.kind == COLOUR {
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

/// Each pixel of `src`'s rows twice, in two rows.
fn double(band: &mut [u32], src: &[u32], w: usize) {
    for (two, line) in band.chunks_mut(4 * w).zip(src.chunks_exact(w)) {
        let (a, b) = two.split_at_mut(2 * w);
        for (d, &p) in a.chunks_exact_mut(2).zip(line) {
            d[0] = p;
            d[1] = p;
        }
        b.copy_from_slice(a);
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

/// Catmull-Rom weights a quarter of a pixel after the second of four.
const W: [f32; 4] = [-0.0703125, 0.8671875, 0.2265625, -0.0234375];

impl Job<'_> {
    /// Draws the output rows of the game's rows from `y0` on; returns how many pixels differ (when checking).
    fn band(&self, band: &mut [u32], y0: usize, rows: &mut Rows) -> usize {
        let (s, w) = (self.s, self.width);
        double(band, &self.f[y0 * w..], w);
        let n = band.len() / (4 * w);
        let [l, t, r, b] = s.rect;
        let (top, bottom) = (t.max(y0 as i32), b.min((y0 + n) as i32));
        if top >= bottom {
            return 0;
        }
        let (lu, ru) = (l as usize, r as usize);
        if self.soft {
            self.soft_ground(band, y0, top, bottom, rows);
        } else {
            for y in top as usize..bottom as usize {
                let two = &mut band[(y - y0) * 4 * w..][..4 * w];
                let (a, b) = two.split_at_mut(2 * w);
                for (d, &p) in a[2 * lu..2 * ru].chunks_exact_mut(2).zip(&s.ground[y * s.stride + lu..]) {
                    let p = self.expand[p as usize];
                    d[0] = p;
                    d[1] = p;
                }
                b[2 * lu..2 * ru].copy_from_slice(&a[2 * lu..2 * ru]);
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
                    let at = (y - y0) * 4 * w + 2 * x;
                    wrong += [at, at + 1, at + 2 * w, at + 2 * w + 1].iter().filter(|&&i| band[i] != p).count();
                }
            }
        }
        // What the game drew afterwards.
        for y in top as usize..bottom as usize {
            let two = &mut band[(y - y0) * 4 * w..][..4 * w];
            let (a, b) = two.split_at_mut(2 * w);
            let (new, old) = (&self.f[y * w + lu..y * w + ru], &s.drawn[y * s.stride + lu..y * s.stride + ru]);
            for (((&p, &q), a), b) in new.iter().zip(old).zip(a[2 * lu..].chunks_exact_mut(2)).zip(b[2 * lu..].chunks_exact_mut(2)) {
                if p != self.expand[q as usize] {
                    a.fill(p);
                    b.fill(p);
                }
            }
        }
        wrong
    }

    fn soft_ground(&self, band: &mut [u32], y0: usize, top: i32, bottom: i32, rows: &mut Rows) {
        let (s, w) = (self.s, self.width);
        let [l, t, r, b] = s.rect;
        let n = (r - l) as usize;
        let clamp = |y: i32| y.clamp(t, b - 1) as usize;
        rows.wide.resize_with(5, || (usize::MAX, Vec::new()));
        rows.wide.iter_mut().for_each(|e| e.0 = usize::MAX);
        rows.wide.iter_mut().for_each(|e| e.1.resize(6 * n, 0.0));
        rows.line.resize(n + 4, 0.0);
        for y in top..bottom {
            for half in 0..2usize {
                let at = [y - 2, y - 1, y, y + 1, y + 2].map(clamp);
                let (four, weights) = if half == 0 { ([at[0], at[1], at[2], at[3]], [W[3], W[2], W[1], W[0]]) } else { ([at[1], at[2], at[3], at[4]], W) };
                self.soft_row(&mut band[(y as usize - y0) * 4 * w + half * 2 * w + 2 * l as usize..][..2 * n], four, weights, rows, l as usize, n);
            }
        }
    }

    fn soft_row(&self, out: &mut [u32], four: [usize; 4], weights: [f32; 4], rows: &mut Rows, l: usize, n: usize) {
        let s = self.s;
        for y in four {
            let Rows { line, wide } = rows;
            let slot = &mut wide[y % 5];
            if slot.0 == y {
                continue;
            }
            slot.0 = y;
            let src = &s.ground[y * s.stride + l..][..n];
            for (c, out) in slot.1.chunks_exact_mut(2 * n).enumerate() {
                for (d, &p) in line[2..].iter_mut().zip(src) {
                    *d = (self.expand[p as usize] >> (8 * c) & 255) as f32;
                }
                (line[0], line[1]) = (line[2], line[2]);
                (line[n + 2], line[n + 3]) = (line[n + 1], line[n + 1]);
                for (o, v) in out.chunks_exact_mut(2).zip(line.windows(5)) {
                    o[0] = v[0] * W[3] + v[1] * W[2] + v[2] * W[1] + v[3] * W[0];
                    o[1] = v[1] * W[0] + v[2] * W[1] + v[3] * W[2] + v[4] * W[3];
                }
            }
        }
        let [a, b, c, d] = four.map(|y| &rows.wide[y % 5].1[..]);
        for (k, o) in out.iter_mut().enumerate() {
            let ch = |i: usize| (a[i] * weights[0] + b[i] * weights[1] + c[i] * weights[2] + d[i] * weights[3] + 0.5).clamp(0.0, 255.0) as i32 as u32;
            *o = ch(k) | ch(k + 2 * n) << 8 | ch(k + 4 * n) << 16 | 0xff00_0000;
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

    /// An entry from the game's own graphic, by the game's rules, every pixel four times.
    fn small(&self, band: &mut [u32], y0: usize, top: i32, bottom: i32, e: &Entry) {
        let (s, p, w) = (self.s, &self.sprites[e.sprite as usize], self.width);
        let [l, _, r, _] = s.rect;
        let (x, y) = (low((e.x + p.x) as u32), low((e.y + p.y) as u32));
        let (skip, patterned, first) = self.part(e, p.h);
        for row in skip.max(top - y)..p.h.min(bottom - y) {
            let yy = y + row;
            let two = &mut band[(yy as usize - y0) * 4 * w..][..4 * w];
            let (up, down) = two.split_at_mut(2 * w);
            let pattern = (e.kind == PICTURE && row - skip < patterned).then(|| &s.pattern[(first + row - skip) as usize]);
            for &(column, n, data) in &p.runs[p.rows[row as usize] as usize..p.rows[row as usize + 1] as usize] {
                let (column, start) = (column as i32, x + column as i32);
                for k in (l - start).max(0)..(n as i32).min(r - start) {
                    let at = 2 * (start + k) as usize;
                    let v = match e.kind {
                        SHADOW if s.chequered => {
                            if (start + s.phase + k + yy) & 1 == 0 {
                                continue;
                            }
                            0
                        }
                        SHADOW => {
                            for d in up[at..at + 2].iter_mut().chain(&mut down[at..at + 2]) {
                                *d = self.expand[(pack565(*d) >> 1 & s.masks[0]) as usize];
                            }
                            continue;
                        }
                        COLOUR => s.palettes[e.palette as usize][p.data[data as usize + k as usize] as usize & 255] as u32,
                        _ => {
                            let v = p.data[data as usize + k as usize] as u32;
                            match pattern {
                                Some(m) if m[((column + k) & 15) as usize] == 0 => continue,
                                Some(_) => shade(v, &s.few, 3, (e.light >> 5) + 1),
                                None => shade(v, &s.masks, 5, (e.light >> 3) + 1),
                            }
                        }
                    };
                    let v = self.expand[v as usize];
                    (up[at], up[at + 1], down[at], down[at + 1]) = (v, v, v, v);
                }
            }
        }
    }

    /// An entry from the large graphic.
    fn big(&self, band: &mut [u32], y0: usize, top: i32, bottom: i32, e: &Entry, palette: Option<&[u16; 256]>) {
        let Some(g) = &self.large[e.sprite as usize] else { return };
        let (s, p, w) = (self.s, &self.sprites[e.sprite as usize], self.width);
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
        for q in (2 * (top - y)).max(0)..(2 * (bottom - y)).min(gh) {
            let row = (q >> 1) - inset_y;
            if !whole && row < skip {
                continue;
            }
            let pattern = (!whole && e.kind == PICTURE && row - skip < patterned).then(|| &s.pattern[(first + row - skip) as usize]);
            let (from, to) = g.span(q as usize);
            let (from, to) = ((from as i32).max(2 * (l - x)), (to as i32).min(2 * (r - x)).min(gw));
            if from >= to {
                continue;
            }
            let line = (2 * y + q) as usize - 2 * y0;
            let out = &mut band[line * 2 * w + (2 * x + from) as usize..][..(to - from) as usize];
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
            for (k, (d, &v)) in out.iter_mut().zip(colour).enumerate() {
                let alpha = v >> 24;
                if alpha == 0 {
                    continue;
                }
                if let Some(m) = pattern {
                    if m[(((from + k as i32) >> 1) - inset_x) as usize & 15] == 0 {
                        continue;
                    }
                }
                let mut v = v;
                if light < 32 {
                    v = mix(0, v, light * 8 * (light > 1) as u32);
                }
                if let Some((ramp, c)) = clothes {
                    let [bright, share] = c[k];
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
    use crate::hdpack::tests::{Graphic, pack};

    const W: usize = 40;
    /// More than two bands.
    const H: usize = 60;
    const RECT: [i32; 4] = [4, 3, 36, 57];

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
        Composer { sprites, threads: 3, ..Composer::with(ground, packs) }
    }

    /// The game's picture `drawn`, with something else around the map.
    fn frame(c: &Composer, s: &Scene) -> Frame {
        let inside = |i: usize| (RECT[0]..RECT[2]).contains(&((i % W) as i32)) && (RECT[1]..RECT[3]).contains(&((i / W) as i32));
        let pixels = s.drawn.iter().enumerate().flat_map(|(i, &p)| if inside(i) { c.expand[p as usize] } else { 0xff12_3456 }.to_ne_bytes());
        Frame { w: W as u32, h: H as u32, pixels: pixels.collect() }
    }

    fn doubled(f: &Frame) -> Vec<u32> {
        let p = pixels(&f.pixels);
        (0..4 * W * H).map(|i| p[i / (2 * W) / 2 * W + i % (2 * W) / 2]).collect()
    }

    fn at(f: &Frame, x: usize, y: usize) -> u32 {
        pixels(&f.pixels)[y * 2 * W + x]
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
        let packs = Packs::from_bytes(10, &pack(&[g(5, 1, row.repeat(4)), g(6, 0, vec![255; 24])]));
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
            let mut c = composer(Ground::Hard, Packs::from_bytes(10, &file), vec![full(COLOUR, clothes, (1, 1), (0, 0), 21), full(PICTURE, 5, (1, 1), (0, 0), 0xffff)]);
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
        let mut c = composer(Ground::Soft, Packs::from_bytes(10, &pack(&[g])), vec![full(PICTURE, 5, (4, 4), (0, 0), 0)]);
        let mut f = frame(&c, &s);
        f.pixels[4 * (11 * W + 12)..][..4].copy_from_slice(&[1, 2, 3, 255]);
        let out = c.compose(&f, Some(&s), None);
        let new: Vec<_> = (0..4 * W * H).filter(|&i| pixels(&out.pixels)[i] == 0xff03_0201).map(|i| (i % (2 * W), i / (2 * W))).collect();
        assert_eq!(new, [(24, 22), (25, 22), (24, 23), (25, 23)]);
        assert_eq!(at(&out, 26, 22), 0xffff_ffff);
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
}
