//! What a front end needs to show the guest's texts enlarged without the guest knowing: for every text that is
//! drawn, the same letters rendered several times as large (one byte of coverage per pixel), and the pixels before and after it.
//!
//! The guest's picture does not change. A text belongs to the surface it is drawn on; blits carry it along
//! ([`copied`], also when the guest copies its picture to the screen itself: [`written`]) or remove it ([`filled`]), and a published picture has the texts of its surface
//! ([`crate::present::newer_with_texts`]). Whether a text is still there, or something was drawn over a part of it, shows
//! in the picture: its pixels are the ones after the text, or they are not.
//!
//! A guest that draws its texts into a 1-bit bitmap first and copies the set bits itself (The Settlers III while playing)
//! is followed with [`clear_mask`] and [`stamp`]. Off, and without any effect, until [`enable`].

use s4_x86::Cpu;
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::{Arc, Mutex, MutexGuard};

/// Left, top, right, bottom.
pub type Rect = [i32; 4];

/// What was drawn. Graphics are remembered only so that a front end can keep the texts off them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum What {
    Letters,
    /// The graphic of a building in a panel.
    Preview,
    /// Any other graphic in a panel.
    Button,
}

/// One text on a 16-bit surface, or a graphic (no letters then: `scale` is 0 and `cover` empty; where `under` and `after`
/// differ, a pixel is set).
pub struct Text {
    pub what: What,
    pub w: usize,
    pub h: usize,
    /// The surface's pixels before and after the text, `w * h`.
    pub under: Vec<u16>,
    pub after: Vec<u16>,
    /// What was on the surface before a graphic, empty if that is not known, and for letters.
    pub behind: Vec<u16>,
    /// How many times as large as the game's picture the letters are.
    pub scale: usize,
    /// The letters, `scale * w` by `scale * h`.
    pub cover: Vec<u8>,
    pub color: u16,
    /// A black shadow one pixel to the right and down (`scale` in the large picture).
    pub shadow: bool,
}

/// A text at a place on a surface, as far as it is inside `clip`.
#[derive(Clone)]
pub struct Placed {
    pub text: Arc<Text>,
    pub x: i32,
    pub y: i32,
    pub clip: Rect,
}

/// The large letters of a 1-bit bitmap.
struct Mask {
    w: usize,
    h: usize,
    cover: Vec<u8>,
}

#[derive(Default)]
struct State {
    /// By the address of a surface's pixels, in drawing order.
    texts: HashMap<u32, Vec<Placed>>,
    /// By the address of a bitmap's bits.
    masks: HashMap<u32, Mask>,
}

/// How many times as large as the game's picture the letters are recorded (0: not at all).
static SCALE: AtomicUsize = AtomicUsize::new(0);
static STATE: Mutex<Option<State>> = Mutex::new(None);
/// More texts than this on one surface are not remembered (the oldest are forgotten).
const MANY: usize = 600;

/// Starts the recording of letters `scale` times as large (call before the guest runs).
pub fn enable(scale: usize) {
    SCALE.store(scale, Relaxed);
}

pub fn on() -> bool {
    scale() > 0
}

fn scale() -> usize {
    SCALE.load(Relaxed)
}

fn state() -> MutexGuard<'static, Option<State>> {
    let mut g = STATE.lock().unwrap_or_else(|e| e.into_inner());
    g.get_or_insert_with(State::default);
    g
}

pub fn meet(a: Rect, b: Rect) -> Rect {
    [a[0].max(b[0]), a[1].max(b[1]), a[2].min(b[2]), a[3].min(b[3])]
}

fn empty(r: Rect) -> bool {
    r[0] >= r[2] || r[1] >= r[3]
}

fn inside(a: Rect, b: Rect) -> bool {
    a[0] >= b[0] && a[1] >= b[1] && a[2] <= b[2] && a[3] <= b[3]
}

fn shifted(r: Rect, x: i32, y: i32) -> Rect {
    [r[0] + x, r[1] + y, r[2] + x, r[3] + y]
}

fn read(c: &Cpu, bits: u32, pitch: u32, r: Rect) -> Vec<u16> {
    let mut v = Vec::with_capacity(((r[2] - r[0]) * (r[3] - r[1])) as usize);
    for y in r[1]..r[3] {
        let row = c.mem.view(bits + y as u32 * pitch + 2 * r[0] as u32, 2 * (r[2] - r[0]) as usize);
        v.extend(row.chunks_exact(2).map(|p| u16::from_le_bytes([p[0], p[1]])));
    }
    v
}

impl Placed {
    /// Calls `f` with the index into the text and the place on the surface for each pixel inside `clip` and `bounds`.
    pub fn each(&self, bounds: Rect, mut f: impl FnMut(usize, i32, i32)) {
        let own = [self.x, self.y, self.x + self.text.w as i32, self.y + self.text.h as i32];
        let r = meet(meet(own, self.clip), bounds);
        for y in r[1]..r[3] {
            for x in r[0]..r[2] {
                f((y - self.y) as usize * self.text.w + (x - self.x) as usize, x, y);
            }
        }
    }

    /// How far the large letters reach beyond the small ones, in large pixels: left, top, right, bottom (negative: they
    /// stay inside). `None` for a text without letters.
    pub fn beyond(&self) -> Option<Rect> {
        let t = &self.text;
        if t.what != What::Letters {
            return None;
        }
        let small = |i: usize| t.under[i] != t.after[i] && (!t.shadow || t.after[i] == t.color);
        let a = bounds(t.w, t.h, t.scale as i32, small)?;
        let b = bounds(t.scale * t.w, t.scale * t.h, 1, |i| t.cover[i] >= 64)?;
        Some([a[0] - b[0], a[1] - b[1], b[2] - a[2], b[3] - a[3]])
    }

    /// Whether enough of the pixels the text changed are still as it left them; `now` gives the picture's pixels.
    pub fn there(&self, bounds: Rect, now: impl Fn(i32, i32, u16) -> bool) -> bool {
        let (mut own, mut left) = (0, 0);
        self.each(bounds, |i, x, y| {
            // Black is too common for a shadow to tell anything.
            if self.text.under[i] != self.text.after[i] && (!self.text.shadow || self.text.after[i] == self.text.color) {
                own += 1;
                left += now(x, y, self.text.after[i]) as usize;
            }
        });
        left > 0 && left * 8 >= own
    }
}

/// The rectangle around the marked cells of a grid, `scale` times as large.
fn bounds(w: usize, h: usize, scale: i32, marked: impl Fn(usize) -> bool) -> Option<Rect> {
    let mut r: Option<Rect> = None;
    for i in (0..w * h).filter(|&i| marked(i)) {
        let (x, y) = ((i % w) as i32 * scale, (i / w) as i32 * scale);
        let o = r.unwrap_or([x, y, x, y]);
        r = Some([o[0].min(x), o[1].min(y), o[2].max(x + scale), o[3].max(y + scale)]);
    }
    r
}

impl State {
    /// `before` are the pixels in `rect` of the surface at `bits`, before the text.
    fn add(&mut self, bits: u32, rect: Rect, text: Text) {
        if text.under == text.after {
            // The same text once more on top of itself.
            return;
        }
        let list = self.texts.entry(bits).or_default();
        let around = [rect[0] - 2, rect[1] - 2, rect[2] + 2, rect[3] + 2];
        let at = |x: i32, y: i32| text.under[(y - rect[1]) as usize * text.w + (x - rect[0]) as usize];
        // What the guest has painted over since, without a blit.
        list.retain(|p| !inside(p.clip, around) || p.there(rect, |x, y, v| at(x, y) == v));
        if list.len() >= MANY {
            list.remove(0);
        }
        list.push(Placed { text: Arc::new(text), x: rect[0], y: rect[1], clip: rect });
    }

    /// A graphic on the surface at `bits`; `now` gives the surface's pixels. Graphics that are gone are forgotten.
    fn add_graphic(&mut self, bits: u32, (mut text, x, y, clip): (Text, i32, i32, Rect), bounds: Rect, now: impl Fn(i32, i32) -> u16) {
        let list = self.texts.entry(bits).or_default();
        let same = |p: &Placed| (p.x, p.y, p.text.w, p.text.h) == (x, y, text.w, text.h);
        // On top of itself: what is behind it is known from the first time, or not at all.
        let old = list.iter().find(|p| p.text.what == text.what && same(p) && p.there(bounds, |x, y, v| now(x, y) == v));
        let old = old.map(|p| if p.text.after == text.after { p.text.behind.clone() } else { Vec::new() });
        list.retain(|p| p.text.what == What::Letters || !same(p) && p.there(bounds, |x, y, v| now(x, y) == v));
        if let Some(old) = old {
            text.behind = old;
        }
        if list.len() < MANY / 2 {
            list.push(Placed { text: Arc::new(text), x, y, clip });
        }
    }

    fn copy(&mut self, dst: u32, to: (i32, i32), src: u32, from: Rect) {
        let (dx, dy) = (to.0 - from[0], to.1 - from[1]);
        let mut new: Vec<Placed> = self.texts.get(&src).into_iter().flatten().filter_map(|p| {
            let clip = meet(p.clip, from);
            (!empty(clip)).then(|| Placed { text: p.text.clone(), x: p.x + dx, y: p.y + dy, clip: shifted(clip, dx, dy) })
        }).collect();
        self.fill(dst, shifted(from, dx, dy));
        if !new.is_empty() {
            let list = self.texts.entry(dst).or_default();
            list.append(&mut new);
            let extra = list.len().saturating_sub(MANY);
            list.drain(..extra);
        }
    }

    /// The guest may have copied the picture `src` to the screen `dst` itself; `now` gives the screen's pixels. What is not to
    /// be seen there is gone.
    fn take_over(&mut self, dst: u32, src: u32, bounds: Rect, now: impl Fn(i32, i32) -> u16) {
        let there = |p: &Placed| p.there(bounds, |x, y, v| now(x, y) == v);
        let mut new = Vec::new();
        if let Some(list) = self.texts.get_mut(&src).filter(|_| src != dst) {
            list.retain(there);
            new.clone_from(list);
        }
        let list = self.texts.entry(dst).or_default();
        // A graphic drawn again in the same place takes the place of the old one.
        let again = |n: &Placed, p: &Placed| n.text.what != What::Letters && (n.text.what, n.text.w, n.text.h) == (p.text.what, p.text.w, p.text.h);
        list.retain(|p| !new.iter().any(|n| (n.x, n.y) == (p.x, p.y) && (Arc::ptr_eq(&n.text, &p.text) || again(n, p))) && there(p));
        list.append(&mut new);
        let extra = list.len().saturating_sub(MANY);
        list.drain(..extra);
    }

    fn fill(&mut self, bits: u32, r: Rect) {
        if let Some(list) = self.texts.get_mut(&bits) {
            list.retain(|p| !inside(p.clip, r));
        }
    }
}

/// The rectangle `from` of the surface `src` was copied to `to` on `dst`.
pub fn copied(dst: u32, to: (i32, i32), src: u32, from: Rect) {
    if on() {
        state().as_mut().unwrap().copy(dst, to, src, from);
    }
}

/// The guest has written on the screen surface `dst`, perhaps copied the picture `src` of the same size to it.
pub fn written(c: &Cpu, dst: u32, src: u32, (w, h, pitch): (u32, u32, u32)) {
    if on() {
        state().as_mut().unwrap().take_over(dst, src, [0, 0, w as i32, h as i32], |x, y| c.mem.r16(dst + y as u32 * pitch + 2 * x as u32) as u16);
    }
}

/// The rectangle got one colour.
pub fn filled(bits: u32, r: Rect) {
    if on() {
        state().as_mut().unwrap().fill(bits, r);
    }
}

/// The texts on a surface, in drawing order.
pub fn on_surface(bits: u32) -> Vec<Placed> {
    if !on() {
        return Vec::new();
    }
    state().as_ref().unwrap().texts.get(&bits).cloned().unwrap_or_default()
}

/// A text about to be drawn into a device context's bitmap.
pub(crate) struct Run {
    bmp: crate::gdi::Bitmap,
    rect: Rect,
    under: Vec<u16>,
}

/// Call before drawing with the rectangle the letters may touch.
pub(crate) fn begin(c: &Cpu, dc: u32, rect: Rect) -> Option<Run> {
    if !on() {
        return None;
    }
    let bmp = crate::gdi::dc_bitmap(dc)?;
    let rect = meet(rect, [0, 0, bmp.w, bmp.h]);
    if empty(rect) || bmp.pitch <= 0 || !(bmp.bpp == 1 || bmp.bpp == 16 && bmp.rgb565) {
        return None;
    }
    let under = if bmp.bpp == 16 { read(c, bmp.bits, bmp.pitch as u32, rect) } else { Vec::new() };
    Some(Run { bmp, rect, under })
}

impl Run {
    /// Call after drawing; `letters` gives the coverage of pixels of the bitmap in the given size.
    pub(crate) fn end(self, c: &Cpu, colorref: u32, letters: impl FnOnce(usize, &mut dyn FnMut(i32, i32, u8))) {
        let k = scale();
        let [l, t, r, b] = self.rect;
        let big = self.rect.map(|v| k as i32 * v);
        let within = |x: i32, y: i32| x >= big[0] && y >= big[1] && x < big[2] && y < big[3];
        if self.bmp.bpp == 1 {
            let (w, h) = (k * self.bmp.w as usize, k * self.bmp.h as usize);
            let mut g = state();
            let mask = g.as_mut().unwrap().masks.entry(self.bmp.bits).or_insert_with(|| Mask { w, h, cover: Vec::new() });
            if (mask.w, mask.h, mask.cover.len()) != (w, h, w * h) {
                *mask = Mask { w, h, cover: vec![0; w * h] };
            }
            letters(k, &mut |x, y, v| {
                if within(x, y) {
                    let d = &mut mask.cover[y as usize * w + x as usize];
                    *d = (*d).max(v);
                }
            });
            return;
        }
        let (w, h) = ((r - l) as usize, (b - t) as usize);
        let mut cover = vec![0u8; k * k * w * h];
        letters(k, &mut |x, y, v| {
            if within(x, y) {
                let d = &mut cover[(y - big[1]) as usize * k * w + (x - big[0]) as usize];
                *d = (*d).max(v);
            }
        });
        let after = read(c, self.bmp.bits, self.bmp.pitch as u32, self.rect);
        let color = ((colorref & 0xff) >> 3 << 11 | (colorref >> 8 & 0xff) >> 2 << 5 | (colorref >> 16 & 0xff) >> 3) as u16;
        let text = Text { what: What::Letters, w, h, under: self.under, after, behind: Vec::new(), scale: k, cover, color, shadow: false };
        state().as_mut().unwrap().add(self.bmp.bits, self.rect, text);
    }
}

/// The guest cleared a rectangle of the 1-bit bitmap at `bits`.
pub fn clear_mask(bits: u32, r: Rect) {
    if !on() {
        return;
    }
    if let Some(m) = state().as_mut().unwrap().masks.get_mut(&bits) {
        let k = scale();
        let r = meet(r, [0, 0, (m.w / k) as i32, (m.h / k) as i32]).map(|v| k * v as usize);
        for y in r[1]..r[3] {
            if r[0] < r[2] {
                m.cover[y * m.w + r[0]..y * m.w + r[2]].fill(0);
            }
        }
    }
}

/// The guest is about to paint the set bits of `rect` of a 1-bit bitmap onto a surface, at the same coordinates, each with a
/// black pixel to its lower right (not below `last`); set bits win over black ones.
pub struct Stamp {
    pub mask: u32,
    pub mask_pitch: u32,
    pub rect: Rect,
    /// The first pixel of the picture on the surface.
    pub target: u32,
    pub pitch: u32,
    pub height: i32,
    pub color: u16,
}

pub fn stamp(c: &Cpu, s: &Stamp) {
    if !on() {
        return;
    }
    let Some((bits, _, h, pitch)) = crate::ddraw::surface_at(s.target) else { return };
    if pitch != s.pitch || pitch == 0 {
        return;
    }
    let off = s.target - bits;
    let (ox, oy) = ((off % pitch / 2) as i32, (off / pitch) as i32);
    let [l, t, r, b] = s.rect;
    let area = meet([l, t, r + 1, b + 1], [0, 0, pitch as i32 / 2 - ox, s.height.min(h as i32 - oy)]);
    if empty(area) {
        return;
    }
    let (w, h) = ((area[2] - area[0]) as usize, (area[3] - area[1]) as usize);
    let set = |x: i32, y: i32| x >= l && y >= t && x < r && y < b && c.mem.r8(s.mask + y as u32 * s.mask_pitch + x as u32 / 8) as u32 >> (7 - x % 8) & 1 != 0;
    let mut lit = vec![false; w * h];
    for (i, v) in lit.iter_mut().enumerate() {
        *v = set(area[0] + (i % w) as i32, area[1] + (i / w) as i32);
    }
    let place = shifted(area, ox, oy);
    let under = read(c, bits, pitch, place);
    let after = painted(&lit, &under, w, s.color);
    // The bitmap can still hold a neighbouring text that is already on the picture: its letters are not drawn twice.
    let new: Vec<bool> = lit.iter().zip(&under).map(|(l, u)| *l && *u != s.color).collect();
    let k = scale();
    let mut g = state();
    let g = g.as_mut().unwrap();
    let cover = match g.masks.get(&s.mask) {
        Some(m) => checked(&new, w, k, |x, y| {
            let (x, y) = (k * area[0] as usize + x, k * area[1] as usize + y);
            if x < m.w && y < m.h { m.cover[y * m.w + x] } else { 0 }
        }),
        None => checked(&new, w, k, |_, _| 0),
    };
    g.add(bits, place, Text { what: What::Letters, w, h, under, after, behind: Vec::new(), scale: k, cover, color: s.color, shadow: true });
}

/// The guest is about to draw a graphic of `w` columns onto the surface whose picture begins at `target`: `pixels` has a colour where
/// it is set.
pub fn graphic(c: &Cpu, what: What, target: u32, (x, y): (i32, i32), w: usize, pixels: &[Option<u16>], clip: Rect) {
    if !on() || w == 0 {
        return;
    }
    let Some((bits, wide, h, pitch)) = crate::ddraw::surface_at(target) else { return };
    let off = target - bits;
    let (ox, oy) = ((off % pitch / 2) as i32, (off / pitch) as i32);
    let after: Vec<u16> = pixels.iter().map(|p| p.unwrap_or(0)).collect();
    let under = pixels.iter().map(|p| p.map_or(0, |v| !v)).collect();
    let bounds = [0, 0, wide as i32, h as i32];
    let own = [x, y, x + w as i32, y + (pixels.len() / w) as i32];
    let clip = meet(shifted(meet(own, clip), ox, oy), bounds);
    if empty(clip) {
        return;
    }
    let (x, y) = (x + ox, y + oy);
    let now = |x: i32, y: i32| c.mem.r16(bits + y as u32 * pitch + 2 * x as u32) as u16;
    let behind = if what == What::Preview {
        (0..pixels.len()).map(|i| (x + (i % w) as i32, y + (i / w) as i32)).map(|(x, y)| if inside([x, y, x + 1, y + 1], bounds) { now(x, y) } else { 0 }).collect()
    } else {
        Vec::new()
    };
    let text = Text { what, w, h: pixels.len() / w, under, after, behind, scale: 0, cover: Vec::new(), color: 0, shadow: false };
    state().as_mut().unwrap().add_graphic(bits, (text, x, y, clip), bounds, now);
}

fn painted(lit: &[bool], under: &[u16], w: usize, color: u16) -> Vec<u16> {
    (0..lit.len()).map(|i| if lit[i] { color } else if i % w > 0 && i >= w && lit[i - w - 1] { 0 } else { under[i] }).collect()
}

/// The letters, `k` times as large, of the bits `lit`: nothing far from a set bit (it has been cleared without our knowing), and a set bit
/// without large letters around it (not drawn as a text) as a square.
fn checked(lit: &[bool], w: usize, k: usize, large: impl Fn(usize, usize) -> u8) -> Vec<u8> {
    let h = lit.len() / w;
    let mut cover: Vec<u8> = (0..k * k * w * h).map(|i| large(i % (k * w), i / (k * w))).collect();
    let cell = |x: usize, y: usize| (0..k * k).map(move |q| (k * y + q / k) * k * w + k * x + q % k);
    let near = |x: usize, y: usize, f: &dyn Fn(usize, usize) -> bool| (y.saturating_sub(1)..(y + 2).min(h)).any(|b| (x.saturating_sub(1)..(x + 2).min(w)).any(|a| f(a, b)));
    let some: Vec<bool> = (0..w * h).map(|i| cell(i % w, i / w).any(|q| cover[q] > 0)).collect();
    for y in 0..h {
        for x in 0..w {
            let v = if lit[y * w + x] && !near(x, y, &|a, b| some[b * w + a]) {
                255
            } else if some[y * w + x] && !near(x, y, &|a, b| lit[b * w + a]) {
                0
            } else {
                continue;
            };
            for q in cell(x, y) {
                cover[q] = v;
            }
        }
    }
    cover
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(w: usize, h: usize, under: u16, after: u16) -> Text {
        Text { what: What::Letters, w, h, under: vec![under; w * h], after: vec![after; w * h], behind: Vec::new(), scale: 2, cover: vec![255; 4 * w * h], color: after, shadow: false }
    }

    fn places(s: &State, bits: u32) -> Vec<(i32, i32, Rect)> {
        s.texts.get(&bits).into_iter().flatten().map(|p| (p.x, p.y, p.clip)).collect()
    }

    #[test]
    fn a_copy_takes_texts_along_and_removes_what_it_covers() {
        let mut s = State::default();
        s.add(1, [10, 10, 20, 14], text(10, 4, 0, 7));
        s.add(1, [40, 10, 50, 14], text(10, 4, 0, 7));
        s.add(2, [0, 0, 4, 4], text(4, 4, 0, 7));
        s.add(2, [90, 0, 94, 4], text(4, 4, 0, 7));
        // The second text only in part.
        s.copy(2, (0, 0), 1, [5, 5, 45, 30]);
        assert_eq!(places(&s, 2), [(90, 0, [90, 0, 94, 4]), (5, 5, [5, 5, 15, 9]), (35, 5, [35, 5, 40, 9])]);
        assert_eq!(places(&s, 1).len(), 2);
        s.fill(2, [0, 0, 60, 60]);
        assert_eq!(places(&s, 2), [(90, 0, [90, 0, 94, 4])]);
        // A copy within one surface.
        s.copy(1, (0, 0), 1, [40, 0, 60, 20]);
        assert_eq!(places(&s, 1), [(40, 10, [40, 10, 50, 14]), (0, 10, [0, 10, 10, 14])]);
    }

    #[test]
    fn a_new_text_replaces_one_that_was_painted_over() {
        let mut s = State::default();
        s.add(1, [0, 0, 10, 4], text(10, 4, 0, 7));
        // The same once more changes nothing.
        s.add(1, [0, 0, 10, 4], text(10, 4, 7, 7));
        assert_eq!(places(&s, 1).len(), 1);
        // On top of it (the letters of a shadow, for example): both stay.
        s.add(1, [0, 0, 10, 4], text(10, 4, 7, 9));
        assert_eq!(places(&s, 1).len(), 2);
        s.add(1, [0, 0, 10, 4], text(10, 4, 3, 5));
        assert_eq!(places(&s, 1).len(), 1);
    }

    #[test]
    fn a_picture_the_guest_copied_itself_takes_its_texts_along() {
        let mut s = State::default();
        s.add(1, [10, 10, 20, 14], text(10, 4, 0, 7));
        s.add(1, [40, 10, 50, 14], text(10, 4, 0, 8));
        s.add(2, [10, 30, 20, 34], text(10, 4, 0, 9));
        s.add(2, [60, 30, 70, 34], text(10, 4, 0, 9));
        // On the screen are the first text of the picture and the first of its own.
        let now = |x: i32, y: i32| if (10..20).contains(&x) { if y < 20 { 7 } else { 9 } } else { 0 };
        for _ in 0..2 {
            s.take_over(2, 1, [0, 0, 100, 100], now);
            assert_eq!(places(&s, 2), [(10, 30, [10, 30, 20, 34]), (10, 10, [10, 10, 20, 14])]);
            assert_eq!(places(&s, 1), [(10, 10, [10, 10, 20, 14])]);
        }
    }

    #[test]
    fn a_graphic_is_known_until_something_else_is_there() {
        let mut s = State::default();
        let graphic = |x: i32, v: u16| (Text { what: What::Preview, scale: 0, cover: Vec::new(), behind: vec![v + 100; 16], ..text(4, 4, !v, v) }, x, 0, [x, 0, x + 4, 4]);
        let all = [0, 0, 40, 40];
        s.add_graphic(1, graphic(0, 7), all, |_, _| 0);
        s.add(1, [0, 0, 4, 4], text(4, 4, 7, 9));
        // The same again, then another one while the first is still to be seen, and one after it was painted over.
        s.add_graphic(1, graphic(0, 7), all, |_, _| 7);
        assert_eq!(s.texts[&1].iter().map(|p| p.text.what).collect::<Vec<_>>(), [What::Letters, What::Preview]);
        s.add_graphic(1, graphic(8, 5), all, |_, _| 7);
        assert_eq!(places(&s, 1).len(), 3);
        s.add_graphic(1, graphic(16, 6), all, |x, _| if x < 8 { 0 } else { 5 });
        assert_eq!(places(&s, 1).iter().map(|p| p.0).collect::<Vec<_>>(), [0, 8, 16]);
        assert!(s.texts[&1][1].beyond().is_none());
        // On top of itself, it keeps what was behind it the first time; on top of another one, that is not known.
        let (again, x, y, clip) = graphic(16, 6);
        s.add_graphic(1, (Text { behind: vec![6; 16], ..again }, x, y, clip), all, |x, _| if x < 8 { 0 } else if x < 16 { 5 } else { 6 });
        assert_eq!(s.texts[&1].last().unwrap().text.behind, [106; 16]);
        s.add_graphic(1, graphic(16, 9), all, |_, _| 6);
        assert!(s.texts[&1].last().unwrap().text.behind.is_empty());
    }

    #[test]
    fn a_graphic_drawn_again_is_on_the_screen_once() {
        let mut s = State::default();
        let all = [0, 0, 40, 40];
        for _ in 0..3 {
            let t = Text { what: What::Button, scale: 0, cover: Vec::new(), ..text(4, 4, !7, 7) };
            s.add_graphic(1, (t, 0, 0, [0, 0, 4, 4]), all, |_, _| 7);
            s.take_over(2, 1, all, |_, _| 7);
            assert_eq!(places(&s, 2).len(), 1);
        }
    }

    #[test]
    fn how_far_letters_reach_is_measured_in_large_pixels() {
        for k in [2, 3] {
            let mut t = text(3, 3, 0, 0);
            t.after[4] = 7;
            (t.scale, t.cover) = (k, vec![0; 9 * k * k]);
            // The middle pixel's square and one large pixel to its left.
            for q in 0..k * k {
                t.cover[(k + q / k) * 3 * k + k + q % k] = 255;
            }
            t.cover[k * 3 * k + k - 1] = 255;
            let p = Placed { text: Arc::new(t), x: 0, y: 0, clip: [0, 0, 3, 3] };
            assert_eq!(p.beyond(), Some([1, 0, 0, 0]));
        }
    }

    #[test]
    fn the_guest_paints_letters_over_their_shadows() {
        let lit = [true, false, false, false, true, false, false, false, false];
        assert_eq!(painted(&lit, &[1, 2, 3, 4, 5, 6, 7, 8, 9], 3, 70), [70, 2, 3, 4, 70, 6, 7, 8, 0]);
    }

    #[test]
    fn large_letters_follow_the_set_bits() {
        let mut lit = vec![false; 12 * 3];
        lit[1 * 12 + 1] = true;
        lit[1 * 12 + 10] = true;
        // Letters at columns 1 and 5: the second is no longer there, and the bit at column 10 never had one.
        for k in [2, 3] {
            let c = checked(&lit, 12, k, |x, y| if y / k == 1 && (x / k == 1 || x / k == 5) { 99 } else { 0 });
            assert_eq!(c.len(), k * k * 36);
            for q in 0..k * k {
                let at = |x: usize, y: usize| c[(k * y + q / k) * 12 * k + k * x + q % k];
                assert_eq!((at(1, 1), at(5, 1), at(10, 1), at(9, 1), at(1, 0)), (99, 0, 255, 0, 0));
            }
        }
    }
}
