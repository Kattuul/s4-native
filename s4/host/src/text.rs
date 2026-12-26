//! GDI text (`DrawTextA`, `TextOutA`, `GetTextExtentPoint32A`) rendered with a
//! system TrueType font. The original asks Windows for "Arial" and gets its
//! hinted glyphs; no host reproduces those bytes, so text is the one place the
//! native build deliberately differs from the original's pixels.

use crate::gdi::{self, Object};
use crate::sharptext;
use ab_glyph::{point, Font, FontVec, PxScale, ScaleFont};
use s4_x86::Cpu;
use std::sync::OnceLock;

static FONT: OnceLock<Option<FontVec>> = OnceLock::new();

const CANDIDATES: [&str; 10] = [
    "/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf",
    "/usr/share/fonts/liberation-sans/LiberationSans-Bold.ttf",
    "/usr/share/fonts/truetype/liberation2/LiberationSans-Bold.ttf",
    "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
    "/usr/share/fonts/dejavu/DejaVuSans-Bold.ttf",
    "/usr/share/fonts/TTF/DejaVuSans-Bold.ttf",
    // macOS
    "/System/Library/Fonts/Supplemental/Arial Bold.ttf",
    "/Library/Fonts/Arial Bold.ttf",
    "/System/Library/Fonts/Supplemental/Arial Unicode.ttf",
    "/System/Library/Fonts/Helvetica.ttc",
];

/// The regular weight of the same families: the original asks for a bold "MS Sans Serif" (a thin bitmap font),
/// and a bold TrueType face is much heavier than that.
const REGULAR: [&str; 7] = [
    "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
    "/usr/share/fonts/liberation-sans/LiberationSans-Regular.ttf",
    "/usr/share/fonts/truetype/liberation2/LiberationSans-Regular.ttf",
    "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    "/usr/share/fonts/TTF/DejaVuSans.ttf",
    "/System/Library/Fonts/Supplemental/Arial.ttf",
    "/System/Library/Fonts/Helvetica.ttc",
];

static REGULAR_FACE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Draw text in the regular weight whatever the program asks for (call before the first text is drawn).
pub fn use_regular_face() {
    REGULAR_FACE.store(true, std::sync::atomic::Ordering::Relaxed);
}

static CP1252: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Read the bytes 0x80..=0x9f of the program's text as code page 1252 has them (off by default: they show nothing).
pub fn use_code_page_1252() {
    CP1252.store(true, std::sync::atomic::Ordering::Relaxed);
}

/// The characters of the program's text.
pub fn decode(bytes: &[u8]) -> String {
    const HIGH: &str = "€\u{81}‚ƒ„…†‡ˆ‰Š‹Œ\u{8d}Ž\u{8f}\u{90}‘’“”•–—˜™š›œ\u{9d}žŸ";
    let full = CP1252.load(std::sync::atomic::Ordering::Relaxed);
    bytes.iter().map(|&b| if full && (0x80..=0x9f).contains(&b) { HIGH.chars().nth(b as usize - 0x80).unwrap_or(b as char) } else { b as char }).collect()
}

fn font() -> Option<&'static FontVec> {
    FONT.get_or_init(|| {
        let regular = REGULAR_FACE.load(std::sync::atomic::Ordering::Relaxed);
        let list: &[&str] = if regular { &REGULAR } else { &CANDIDATES };
        // Fedora keeps the liberation fonts in their own directory (like `face` below).
        let fedora = format!("/usr/share/fonts/liberation-sans-fonts/LiberationSans-{}.ttf", if regular { "Regular" } else { "Bold" });
        let paths = std::env::var("S4_FONT").into_iter().chain(std::iter::once(fedora)).chain(list.iter().map(|s| s.to_string()));
        paths.into_iter().find_map(|p| FontVec::try_from_vec(std::fs::read(p).ok()?).ok())
    })
    .as_ref()
}

fn scale_of(font: &FontVec, height: i32) -> PxScale {
    // Positive: cell height (ascent + descent); negative: the em size.
    if height >= 0 {
        PxScale::from(height.max(1) as f32)
    } else {
        let k = font.height_unscaled() / font.units_per_em().unwrap_or(1000.0);
        PxScale::from(-height as f32 * k)
    }
}

fn dc_font(dc: u32) -> (i32, i32) {
    let h = gdi::dc_state(dc).font;
    gdi::GDI.with(|g| match g.borrow().objects.get(&h) {
        Some(Object::Font { height, weight, .. }) => (*height, *weight),
        _ => (-12, 400),
    })
}

fn advance(font: &FontVec, scale: PxScale, s: &str) -> f32 {
    let f = font.as_scaled(scale);
    s.chars().map(|c| f.h_advance(f.glyph_id(c))).sum()
}

/// (width, height) of `s` in the DC's font.
pub fn extent(dc: u32, s: &str) -> (i32, i32) {
    if let Some((strike, bold)) = bitmap_for(dc) {
        return bitmap_extent(strike, bold, s);
    }
    let Some(font) = font() else { return (8 * s.len() as i32, 16) };
    let (h, _) = dc_font(dc);
    let scale = scale_of(font, h);
    let sc = font.as_scaled(scale);
    (advance(font, scale, s).ceil() as i32, sc.height().ceil() as i32)
}

/// Draws `s` with its top-left at (x, y) in the DC's bitmap.
fn draw_run(c: &Cpu, dc: u32, x: f32, y: i32, s: &str, clip: Option<[i32; 4]>) {
    draw_sized(c, dc, x, y, s, clip, (1.0, 1.0))
}

/// `draw_run` with the letters `size` times as wide and high on the same base line (a bitmap font stays as it is).
fn draw_sized(c: &Cpu, dc: u32, x: f32, y: i32, s: &str, clip: Option<[i32; 4]>, size: (f32, f32)) {
    let (w, h) = extent(dc, s);
    // Letters may stick out a little.
    let around = [x.floor() as i32 - h, y - h, x.ceil() as i32 + w + h, y + 2 * h];
    let large = sharptext::begin(c, dc, clip.map_or(around, |r| sharptext::meet(r, around)));
    paint(c, dc, x, y, s, clip, size);
    if let Some(run) = large {
        run.end(c, gdi::dc_state(dc).text_color, |k, put| large_letters(dc, x, y, s, size, k as i32, put));
    }
}

/// The coverage of the letters `paint` draws, `k` times as large: the same outlines, or for a bitmap font those of a similar
/// face, each letter fitted into the place of its bitmap.
fn large_letters(dc: u32, x: f32, y: i32, s: &str, size: (f32, f32), k: i32, put: &mut dyn FnMut(i32, i32, u8)) {
    if let Some((strike, bold)) = bitmap_for(dc) {
        let mut pen = x.round() as i32;
        for ch in s.chars() {
            let Some(&(w, _)) = glyph_of(strike, ch) else { continue };
            let g = fitted(strike, bold, ch, k);
            for (i, &v) in g.cover.iter().enumerate().filter(|(_, v)| **v > 0) {
                put(k * pen + g.x + (i % g.w) as i32, k * y + g.y + (i / g.w) as i32, v);
            }
            pen += w as i32 + bold as i32;
        }
        return;
    }
    let Some(font) = font() else { return };
    let small = scale_of(font, dc_font(dc).0);
    let k = k as f32;
    let scale = PxScale { x: k * small.x * size.0, y: k * small.y * size.1 };
    let sc = font.as_scaled(scale);
    let baseline = k * (y as f32 + font.as_scaled(small).ascent());
    let mut pen = k * x;
    for ch in s.chars() {
        let g = font.glyph_id(ch).with_scale_and_position(scale, point(pen, baseline));
        pen += sc.h_advance(g.id);
        if let Some(o) = font.outline_glyph(g) {
            let b = o.px_bounds();
            o.draw(|gx, gy, v| put(b.min.x as i32 + gx as i32, b.min.y as i32 + gy as i32, (v.clamp(0.0, 1.0) * 255.0).round() as u8));
        }
    }
}

/// An enlarged letter, placed from the upper left corner of its cell.
struct Fitted {
    x: i32,
    y: i32,
    w: usize,
    cover: Vec<u8>,
}

fn face(bold: bool) -> Option<&'static FontVec> {
    static FACES: [OnceLock<Option<FontVec>>; 2] = [const { OnceLock::new() }; 2];
    FACES[bold as usize]
        .get_or_init(|| {
            let list: &[&str] = if bold { &CANDIDATES } else { &REGULAR };
            let fedora = format!("/usr/share/fonts/liberation-sans-fonts/LiberationSans-{}.ttf", if bold { "Bold" } else { "Regular" });
            std::iter::once(fedora).chain(list.iter().map(|s| s.to_string())).find_map(|p| FontVec::try_from_vec(std::fs::read(p).ok()?).ok())
        })
        .as_ref()
}

/// Whether the pixel of a bitmap letter is set (bold: drawn twice, one pixel apart).
fn dot(s: &Strike, (w, off): (u32, usize), bold: bool, x: i32, y: i32) -> bool {
    let one = |x: i32| x >= 0 && x < w as i32 && s.data.get(off + (x as usize / 8) * s.height as usize + y as usize).is_some_and(|b| b >> (7 - x % 8) & 1 != 0);
    one(x) || bold && one(x - 1)
}

fn fitted(s: &'static Strike, bold: bool, ch: char, k: i32) -> std::sync::Arc<Fitted> {
    type Cache = std::sync::Mutex<std::collections::HashMap<(usize, bool, char, i32), std::sync::Arc<Fitted>>>;
    static CACHE: OnceLock<Cache> = OnceLock::new();
    let mut cache = CACHE.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner());
    cache.entry((s as *const Strike as usize, bold, ch, k)).or_insert_with(|| std::sync::Arc::new(fit(s, bold, ch, k, face(bold)))).clone()
}

fn fit(s: &Strike, bold: bool, ch: char, k: i32, face: Option<&FontVec>) -> Fitted {
    let nothing = Fitted { x: 0, y: 0, w: 1, cover: Vec::new() };
    let Some(&g) = glyph_of(s, ch) else { return nothing };
    let dots: Vec<(i32, i32)> = (0..s.height).flat_map(|y| (0..=g.0 as i32).map(move |x| (x, y))).filter(|&(x, y)| dot(s, g, bold, x, y)).collect();
    let Some(l) = dots.iter().map(|d| d.0).min() else { return nothing };
    let r = dots.iter().map(|d| d.0).max().unwrap() + 1;
    let (t, b) = (dots[0].1, dots[dots.len() - 1].1 + 1);
    let (w, h) = ((k * (r - l)) as usize, (k * (b - t)) as usize);
    let mut cover = vec![0; w * h];
    let outline = face.and_then(|f| Some((f, f.glyph_id(ch))).filter(|(_, id)| id.0 != 0)).and_then(|(f, id)| Some((f, id, f.outline(id)?)));
    match outline {
        Some((f, id, o)) if o.bounds.width() != 0.0 && o.bounds.height() != 0.0 => {
            let (left, right) = (o.bounds.min.x.min(o.bounds.max.x), o.bounds.min.x.max(o.bounds.max.x));
            let (low, high) = (o.bounds.min.y.min(o.bounds.max.y), o.bounds.min.y.max(o.bounds.max.y));
            let (sx, sy) = (w as f32 / (right - left), h as f32 / (high - low));
            let unit = f.height_unscaled();
            let place = point(-left * sx, high * sy);
            if let Some(o) = f.outline_glyph(id.with_scale_and_position(PxScale { x: sx * unit, y: sy * unit }, place)) {
                let min = o.px_bounds().min;
                o.draw(|x, y, v| {
                    let (x, y) = (min.x as i32 + x as i32, min.y as i32 + y as i32);
                    if x >= 0 && y >= 0 && x < w as i32 && y < h as i32 {
                        cover[y as usize * w + x as usize] = (v.clamp(0.0, 1.0) * 255.0).round() as u8;
                    }
                });
            }
        }
        _ => {
            for (x, y) in dots {
                for q in 0..k * k {
                    cover[(k * (y - t) + q / k) as usize * w + (k * (x - l) + q % k) as usize] = 255;
                }
            }
        }
    }
    Fitted { x: k * l, y: k * t, w, cover }
}

fn paint(c: &Cpu, dc: u32, x: f32, y: i32, s: &str, clip: Option<[i32; 4]>, size: (f32, f32)) {
    if let Some((strike, bold)) = bitmap_for(dc) {
        return bitmap_run(c, dc, strike, bold, x.round() as i32, y, s, clip);
    }
    let (Some(font), Some(bmp)) = (font(), gdi::dc_bitmap(dc)) else { return };
    let st = gdi::dc_state(dc);
    let (h, _) = dc_font(dc);
    let full = scale_of(font, h);
    let scale = PxScale { x: full.x * size.0, y: full.y * size.1 };
    let sc = font.as_scaled(scale);
    let baseline = y as f32 + font.as_scaled(full).ascent();
    let mut pen = x;
    let (tr, tg, tb) = (st.text_color & 0xff, st.text_color >> 8 & 0xff, st.text_color >> 16 & 0xff);
    for ch in s.chars() {
        let g = font.glyph_id(ch).with_scale_and_position(scale, point(pen, baseline));
        pen += sc.h_advance(g.id);
        if let Some(o) = font.outline_glyph(g) {
            let b = o.px_bounds();
            o.draw(|gx, gy, cov| {
                if cov <= 0.0 {
                    return;
                }
                let (px, py) = (b.min.x as i32 + gx as i32, b.min.y as i32 + gy as i32);
                if let Some([l, t, r, b]) = clip {
                    if px < l || px >= r || py < t || py >= b {
                        return;
                    }
                }
                let under = gdi::pixel(c, &bmp, px, py);
                if under == 0xffff_ffff {
                    return;
                }
                let mix = |t: u32, u: u32| (t as f32 * cov + u as f32 * (1.0 - cov)).round() as u32;
                let col = mix(tr, under & 0xff) | mix(tg, under >> 8 & 0xff) << 8 | mix(tb, under >> 16 & 0xff) << 16;
                gdi::put_pixel(c, &bmp, px, py, col);
            });
        }
    }
}

/// `TextOutA(dc, x, y, text, count)`.
pub fn text_out(c: &Cpu, dc: u32, x: i32, y: i32, s: &str) {
    let st = gdi::dc_state(dc);
    let (w, _) = extent(dc, s);
    let x0 = match st.align & 6 {
        6 => x - w / 2,
        2 => x - w,
        _ => x,
    };
    draw_run(c, dc, x0 as f32, y, s, None);
}

const DT_CENTER: u32 = 1;
const DT_RIGHT: u32 = 2;
const DT_VCENTER: u32 = 4;
const DT_BOTTOM: u32 = 8;
const DT_WORDBREAK: u32 = 0x10;
const DT_SINGLELINE: u32 = 0x20;
const DT_CALCRECT: u32 = 0x400;

/// How far below the top of its rectangle a text starts. Windows heeds `DT_VCENTER` and `DT_BOTTOM` only together with
/// `DT_SINGLELINE`; without it the text starts at the top (The Settlers III asks for `DT_VCENTER | DT_WORDBREAK`).
fn down(height: i32, total: i32, flags: u32) -> i32 {
    match flags {
        f if f & DT_SINGLELINE == 0 => 0,
        f if f & DT_VCENTER != 0 => (height - total) / 2,
        f if f & DT_BOTTOM != 0 => height - total,
        _ => 0,
    }
}

/// How much narrower a text of one paragraph has to be to stay on one line, if that is little and there is no room for a
/// second line: the stand-in font can be wider than the one the program was made for, and what wraps would be cut off
/// (in The Settlers III "< 25 % Planierer", 133 pixels for a field of 128 by 20).
fn narrowed(text: i32, line: i32, field: (i32, i32), flags: u32) -> Option<f32> {
    let one = flags & DT_WORDBREAK != 0 && flags & (DT_SINGLELINE | DT_CALCRECT) == 0 && field.1 < 2 * line;
    (one && text > field.0 && text * 8 <= field.0 * 9).then(|| field.0 as f32 / text as f32)
}

/// A column of centred texts whose frame reaches into it.
pub struct Column {
    /// The left and right side of the rectangles the program passes.
    pub sides: (i32, i32),
    /// What stays free on each side.
    pub margin: i32,
    /// How much smaller a text gets at most.
    pub least: f32,
}

static COLUMN: OnceLock<Column> = OnceLock::new();

/// Draw the enlarged texts of a column (see [`sharptext`]) a little smaller where they would come close to its sides. The lines
/// break as before and stay in their places.
pub fn keep_margin(column: Column) {
    let _ = COLUMN.set(column);
}

impl Column {
    /// The size of a text whose longest line is `text` pixels wide.
    fn size(&self, rect: &[i32; 4], flags: u32, text: i32) -> f32 {
        let room = self.sides.1 - self.sides.0 - 2 * self.margin;
        if (rect[0], rect[2]) != self.sides || flags & DT_CENTER == 0 || text <= room {
            return 1.0;
        }
        (room as f32 / text as f32).max(self.least)
    }
}

/// `DrawTextA`: returns the height of the text drawn.
pub fn draw_text(c: &Cpu, dc: u32, s: &str, rect: &mut [i32; 4], flags: u32) -> i32 {
    let (_, lh) = extent(dc, "Ag");
    let width = rect[2] - rect[0];
    if bitmap_for(dc).is_none() && !s.contains('\n') {
        if let Some(narrow) = narrowed(extent(dc, s).0, lh, (width, rect[3] - rect[1]), flags) {
            draw_sized(c, dc, rect[0] as f32, rect[1], s, if flags & 0x100 != 0 { None } else { Some(*rect) }, (narrow, 1.0));
            return lh;
        }
    }
    // Lines: explicit breaks, then word wrap if asked.
    let mut lines: Vec<String> = Vec::new();
    for para in s.split('\n') {
        let para = para.trim_end_matches('\r');
        if flags & DT_WORDBREAK != 0 && flags & DT_SINGLELINE == 0 {
            let mut cur = String::new();
            for word in para.split(' ') {
                let trial = if cur.is_empty() { word.to_string() } else { format!("{cur} {word}") };
                if !cur.is_empty() && extent(dc, &trial).0 > width {
                    lines.push(std::mem::take(&mut cur));
                    cur = word.to_string();
                } else {
                    cur = trial;
                }
            }
            lines.push(cur);
        } else {
            lines.push(para.to_string());
            if flags & DT_SINGLELINE != 0 {
                break;
            }
        }
    }
    let total = lh * lines.len() as i32;
    if flags & DT_CALCRECT != 0 {
        let w = lines.iter().map(|l| extent(dc, l).0).max().unwrap_or(0);
        rect[2] = rect[0] + w;
        rect[3] = rect[1] + total;
        return total;
    }
    let height = rect[3] - rect[1];
    let top = rect[1] + down(height, total, flags);
    let size = COLUMN.get().filter(|_| sharptext::on() && bitmap_for(dc).is_none()).map_or(1.0, |c| {
        let longest = lines.iter().map(|l| extent(dc, l).0).max().unwrap_or(0);
        c.size(rect, flags, longest)
    });
    for (i, line) in lines.iter().enumerate() {
        let w = extent(dc, line).0;
        if size < 1.0 {
            let x = rect[0] as f32 + (width as f32 - size * w as f32) / 2.0;
            draw_sized(c, dc, x, top + lh * i as i32, line, if flags & 0x100 != 0 { None } else { Some(*rect) }, (size, size));
            continue;
        }
        let x = if flags & DT_CENTER != 0 { rect[0] + (width - w) / 2 } else if flags & DT_RIGHT != 0 { rect[2] - w } else { rect[0] };
        draw_run(c, dc, x as f32, top + lh * i as i32, line, if flags & 0x100 != 0 { None } else { Some(*rect) });
    }
    total
}

// ---- bitmap "MS Sans Serif" ----
//
// The original draws with the raster font MS Sans Serif (crisp, not smoothed). Wine's free replacement
// (`sserife.fon`, LGPL) has the same sizes and looks; it is read from a Wine installation if there is one
// (nothing is copied into this program). Bold is made the way GDI does for raster fonts: the glyph drawn twice,
// one pixel apart.

struct Strike {
    height: i32,
    ascent: i32,
    first: u32,
    /// (width, offset of the glyph's bitmap in `data`) per character from `first`.
    glyphs: Vec<(u32, usize)>,
    data: std::sync::Arc<Vec<u8>>,
}

static STRIKES: OnceLock<Vec<Strike>> = OnceLock::new();

fn wine_font_dirs() -> Vec<String> {
    let mut v: Vec<String> = ["/usr/share/wine/fonts", "/usr/lib/wine/fonts", "/usr/lib/x86_64-linux-gnu/wine/fonts", "/opt/homebrew/share/wine/fonts", "/usr/local/share/wine/fonts"].iter().map(|s| s.to_string()).collect();
    if let Ok(d) = std::env::var("S4_BITMAP_FONT_DIR") {
        v.insert(0, d);
    }
    // Wine bundles the Heroic launcher downloads (macOS, Linux).
    if let Ok(home) = std::env::var("HOME") {
        for base in [format!("{home}/Library/Application Support/heroic/tools/wine"), format!("{home}/.config/heroic/tools/wine")] {
            if let Ok(rd) = std::fs::read_dir(&base) {
                for e in rd.flatten() {
                    let p = e.path();
                    v.push(format!("{}/Contents/Resources/wine/share/wine/fonts", p.display()));
                    v.push(format!("{}/share/wine/fonts", p.display()));
                    v.push(format!("{}/lib/wine/fonts", p.display()));
                }
            }
        }
    }
    v
}

fn le16(b: &[u8], o: usize) -> usize {
    u16::from_le_bytes([b[o], b[o + 1]]) as usize
}
fn le32(b: &[u8], o: usize) -> usize {
    u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]) as usize
}

/// The FNT resources of a 16-bit .fon file (an NE executable).
fn parse_fon(data: Vec<u8>) -> Option<Vec<Strike>> {
    let data = std::sync::Arc::new(data);
    let d = &data[..];
    if d.len() < 0x40 || &d[..2] != b"MZ" {
        return None;
    }
    let ne = le32(d, 0x3c);
    if d.get(ne..ne + 2)? != b"NE" {
        return None;
    }
    let rt = ne + le16(d, ne + 0x24);
    let shift = le16(d, rt);
    let mut p = rt + 2;
    let mut out = Vec::new();
    loop {
        let t = le16(d, p);
        if t == 0 {
            break;
        }
        let n = le16(d, p + 2);
        p += 8;
        for _ in 0..n {
            let (off, _len) = (le16(d, p) << shift, le16(d, p + 2) << shift);
            p += 12;
            if t != 0x8008 {
                continue;
            }
            let ver = le16(d, off);
            let hdr = if ver >= 0x300 { 148 } else { 118 };
            let entry = if ver >= 0x300 { 6 } else { 4 };
            let (ascent, height) = (le16(d, off + 74) as i32, le16(d, off + 88) as i32);
            let (first, last) = (d[off + 95] as u32, d[off + 96] as u32);
            let count = (last - first + 1) as usize;
            let mut glyphs = Vec::new();
            for i in 0..count {
                let e = off + hdr + i * entry;
                let w = le16(d, e) as u32;
                let o = if ver >= 0x300 { le32(d, e + 2) } else { le16(d, e + 2) };
                glyphs.push((w, off + o));
            }
            out.push(Strike { height, ascent, first, glyphs, data: data.clone() });
        }
    }
    out.sort_by_key(|s| s.height);
    (!out.is_empty()).then_some(out)
}

fn strikes() -> Option<&'static Vec<Strike>> {
    let list = STRIKES.get_or_init(|| {
        if std::env::var_os("S4_NO_BITMAP_FONT").is_some() {
            return Vec::new();
        }
        for dir in wine_font_dirs() {
            if let Some(v) = std::fs::read(format!("{dir}/sserife.fon")).ok().and_then(parse_fon) {
                return v;
            }
        }
        Vec::new()
    });
    (!list.is_empty() && REGULAR_FACE.load(std::sync::atomic::Ordering::Relaxed)).then_some(list)
}

/// The strike (and whether to embolden) for the DC's font, if it is "MS Sans Serif" and a bitmap font exists:
/// the tallest strike that fits the requested height (the smallest if none does), like GDI's font mapper.
fn bitmap_for(dc: u32) -> Option<(&'static Strike, bool)> {
    let strikes = strikes()?;
    let h = gdi::dc_state(dc).font;
    let (height, weight, face) = gdi::GDI.with(|g| match g.borrow().objects.get(&h) {
        Some(Object::Font { height, weight, face, .. }) => Some((*height, *weight, face.clone())),
        _ => None,
    })?;
    if !face.eq_ignore_ascii_case("MS Sans Serif") {
        return None;
    }
    let want = if height >= 0 { height } else { -height + 3 };
    let strike = strikes.iter().rev().find(|s| s.height <= want).unwrap_or(&strikes[0]);
    Some((strike, weight >= 600))
}

fn glyph_of<'a>(s: &'a Strike, ch: char) -> Option<&'a (u32, usize)> {
    let code = if (ch as u32) < 256 { ch as u32 } else { '?' as u32 };
    s.glyphs.get(code.checked_sub(s.first)? as usize)
}

fn bitmap_extent(s: &Strike, bold: bool, text: &str) -> (i32, i32) {
    let w: u32 = text.chars().map(|c| glyph_of(s, c).map_or(0, |g| g.0) + bold as u32).sum();
    (w as i32, s.height)
}

fn bitmap_run(c: &Cpu, dc: u32, s: &Strike, bold: bool, x: i32, y: i32, text: &str, clip: Option<[i32; 4]>) {
    let Some(bmp) = gdi::dc_bitmap(dc) else { return };
    let st = gdi::dc_state(dc);
    let col = st.text_color & 0xff | (st.text_color >> 8 & 0xff) << 8 | (st.text_color >> 16 & 0xff) << 16;
    let mut pen = x;
    for ch in text.chars() {
        let Some(&(w, off)) = glyph_of(s, ch) else { continue };
        let bytes = (w as usize).div_ceil(8);
        for gx in 0..w as usize {
            for gy in 0..s.height as usize {
                if s.data.get(off + (gx / 8) * s.height as usize + gy).is_none_or(|b| b >> (7 - gx % 8) & 1 == 0) {
                    continue;
                }
                for extra in 0..=bold as i32 {
                    let (px, py) = (pen + gx as i32 + extra, y + gy as i32);
                    if let Some([l, t, r, b]) = clip {
                        if px < l || px >= r || py < t || py >= b {
                            continue;
                        }
                    }
                    if gdi::pixel(c, &bmp, px, py) != 0xffff_ffff {
                        gdi::put_pixel(c, &bmp, px, py, col);
                    }
                }
            }
        }
        let _ = bytes;
        pen += w as i32 + bold as i32;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One row of dots per byte.
    fn strike(rows: &[u8], w: u32) -> Strike {
        Strike { height: rows.len() as i32, ascent: 6, first: 'I' as u32, glyphs: vec![(w, 0)], data: std::sync::Arc::new(rows.to_vec()) }
    }

    #[test]
    fn a_letter_without_an_outline_is_doubled_in_its_place() {
        let g = fit(&strike(&[0, 0b0100_0000, 0b0010_0000, 0], 4), false, 'I', 2, None);
        assert_eq!((g.x, g.y, g.w), (2, 2, 4));
        assert_eq!(g.cover, [[255, 255, 0, 0], [255, 255, 0, 0], [0, 0, 255, 255], [0, 0, 255, 255]].concat());
        // Bold is one pixel wider, on the right.
        let g = fit(&strike(&[0, 0b0100_0000, 0b0010_0000, 0], 4), true, 'I', 2, None);
        assert_eq!((g.x, g.y, g.w, g.cover.len()), (2, 2, 6, 24));
        // Three times as large.
        let g = fit(&strike(&[0, 0b0100_0000, 0b0010_0000, 0], 4), false, 'I', 3, None);
        let (a, b) = ([255, 255, 255, 0, 0, 0], [0, 0, 0, 255, 255, 255]);
        assert_eq!((g.x, g.y, g.w, g.cover), (3, 3, 6, [a, a, a, b, b, b].concat()));
        assert_eq!(fit(&strike(&[0; 4], 4), false, 'I', 2, None).cover.len(), 0);
    }

    #[test]
    fn an_outline_fills_the_place_of_the_bitmap() {
        let Some(font) = face(false) else { return };
        // An "I" is a bar: one pixel wide and six high, enlarged, it covers everything.
        for k in [2, 3] {
            let g = fit(&strike(&[0, 0b0100_0000, 0b0100_0000, 0b0100_0000, 0b0100_0000, 0b0100_0000, 0b0100_0000, 0], 4), false, 'I', k, Some(font));
            assert_eq!((g.x, g.y, g.w as i32, g.cover.len() as i32), (k, k, k, 6 * k * k));
            assert!(g.cover.iter().all(|&v| v > 250), "{:?}", g.cover);
        }
    }

    #[test]
    fn a_text_close_to_the_sides_of_its_column_gets_smaller() {
        let c = Column { sides: (8, 168), margin: 8, least: 0.9 };
        let size = |rect: [i32; 4], flags, text| c.size(&rect, flags, text);
        let (field, flags) = ([8, 447, 168, 507], DT_CENTER | DT_VCENTER | DT_WORDBREAK);
        assert_eq!(size(field, flags, 144), 1.0);
        for text in 145..=160 {
            let s = size(field, flags, text);
            assert!(s < 1.0 && s >= 0.9 && s * text as f32 <= 144.01, "{text}: {s}");
        }
        assert_eq!(size(field, flags, 190), 0.9);
        // Texts elsewhere and those that are not centred stay as they are.
        assert_eq!(size([0, 221, 180, 241], flags, 170), 1.0);
        assert_eq!(size(field, DT_WORDBREAK, 157), 1.0);
    }

    #[test]
    fn only_a_single_line_is_placed_vertically() {
        // The construction panel of The Settlers III at 800x600: three rows of 20 pixels for one line of text.
        assert_eq!(down(60, 20, DT_CENTER | DT_VCENTER | DT_WORDBREAK), 0);
        assert_eq!(down(60, 20, DT_BOTTOM | DT_WORDBREAK), 0);
        assert_eq!(down(60, 20, DT_CENTER | DT_VCENTER | DT_SINGLELINE), 20);
        assert_eq!(down(60, 20, DT_BOTTOM | DT_SINGLELINE), 40);
        assert_eq!(down(60, 20, DT_SINGLELINE), 0);
    }

    #[test]
    fn a_text_a_little_too_wide_for_its_only_line_gets_narrower() {
        // "< 25 % Planierer" and "< 100 % Planierer" in the list of occupations at 800x600.
        assert_eq!(narrowed(133, 20, (128, 20), DT_WORDBREAK), Some(128.0 / 133.0));
        assert_eq!(narrowed(143, 20, (128, 20), DT_WORDBREAK), Some(128.0 / 143.0));
        assert_eq!(narrowed(128, 20, (128, 20), DT_WORDBREAK), None, "fits");
        assert_eq!(narrowed(189, 20, (160, 20), DT_WORDBREAK), None, "much too wide");
        assert_eq!(narrowed(133, 20, (128, 40), DT_WORDBREAK), None, "room for two lines");
        for other in [0, DT_SINGLELINE, DT_WORDBREAK | DT_SINGLELINE, DT_WORDBREAK | DT_CALCRECT] {
            assert_eq!(narrowed(133, 20, (128, 20), other), None);
        }
    }
}
