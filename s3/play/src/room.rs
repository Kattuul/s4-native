//! Where the texts of the panel on the left go when they would lie on the preview of a building: the game writes the name, and
//! the question whether to tear it down, in fixed places, whatever the size of the graphic. Only the large picture changes.
//!
//! A text moves as little as possible, away from the preview; the question goes between the name and the preview if there is no
//! room below. Where that is not enough, the preview is drawn smaller, around its middle or its foot (or another point if
//! need be), whichever leaves it larger, and only as much as needed. As the same building is shown while it is planned and with
//! the question, it gets the size that suits both, so that it does not jump.
//! What finds no room even so stays where the game put it, and what touches nothing is not moved.

use s4_host::sharptext::{Placed, Rect, What};

/// The inside of the panel, in the game's pixels.
const PANEL: Rect = [8, 263, 168, 543];
/// What stays free around the preview, and between a moved text and anything else, in the game's pixels.
const GAP: i32 = 3;
/// What is to be free between the name and the question.
const WIDE: i32 = 10;
/// The distance of lines is at least this part of the game's.
const LEAST: (i32, i32) = (9, 10);
/// A preview's size in parts of `FULL`; it does not get smaller than `SMALLEST`.
pub const FULL: i32 = 64;
const SMALLEST: i32 = 36;

type Point = (f32, f32);

/// Where the name of a building begins, in the game's pixels.
const NAME: std::ops::Range<i32> = 316..321;
/// What the panel shows with the name of a building: the letters of each text, and the graphics.
struct View {
    texts: &'static [&'static [Rect]],
    fixed: &'static [Rect],
}
const VIEWS: [View; 2] = [
    // "100 % planiert" and "Materialbedarf".
    View {
        texts: &[&[[36, 298, 140, 316]], &[[31, 478, 146, 493]]],
        fixed: &[[12, 263, 36, 287], [40, 263, 64, 287], [76, 263, 100, 287], [140, 263, 164, 287], [56, 499, 80, 523], [96, 499, 120, 523]],
    },
    // The question, yes and no.
    View { texts: &[&[[16, 450, 159, 465], [19, 470, 157, 485], [45, 490, 131, 505]], &[[37, 522, 149, 537]]], fixed: &[] },
];

/// The preview's pixels as sums, so that a rectangle is looked up at once.
struct Preview {
    at: Rect,
    sums: Vec<u32>,
    middle: i32,
    /// The middle and the foot of its pixels. One of them stays where it is in every size.
    fixed: [Point; 2],
}

impl Preview {
    fn new(p: &Placed) -> Option<Preview> {
        let (w, h) = (p.text.w, p.text.h);
        let mut sums = vec![0u32; (w + 1) * (h + 1)];
        let (mut top, mut bottom, mut left, mut right) = (h, 0, w, 0);
        for y in 0..h {
            let mut row = 0;
            for x in 0..w {
                let i = y * w + x;
                if p.text.under[i] != p.text.after[i] {
                    row += 1;
                    (left, right) = (left.min(x), right.max(x + 1));
                }
                sums[(y + 1) * (w + 1) + x + 1] = sums[y * (w + 1) + x + 1] + row;
            }
            if row > 0 {
                (top, bottom) = (top.min(y), y + 1);
            }
        }
        let (x, y) = (p.x as f32 + (left + right) as f32 / 2., p.y as f32);
        (bottom > 0).then(|| Preview { at: [p.x, p.y, p.x + w as i32, p.y + h as i32], sums, middle: p.y + (top + bottom) as i32 / 2, fixed: [(x, y + (top + bottom) as f32 / 2.), (x, y + bottom as f32)] })
    }

    /// Whether it has pixels in the rectangle `r` when drawn in `size` around `about`.
    fn touches(&self, r: Rect, (size, about): (i32, Point)) -> bool {
        let from = |v: i32, c: f32| c + (v as f32 - c) * FULL as f32 / size as f32;
        let (x, y) = about;
        let r = if size == FULL { r } else { [from(r[0], x).floor() as i32, from(r[1], y).floor() as i32, from(r[2], x).ceil() as i32, from(r[3], y).ceil() as i32] };
        let [l, t, right, b] = self.at;
        let r = [r[0].clamp(l, right) - l, r[1].clamp(t, b) - t, r[2].clamp(l, right) - l, r[3].clamp(t, b) - t];
        let sum = |x: i32, y: i32| self.sums[(y * (right - l + 1) + x) as usize];
        r[0] < r[2] && r[1] < r[3] && sum(r[2], r[3]) + sum(r[0], r[1]) > sum(r[0], r[3]) + sum(r[2], r[1])
    }
}

/// One line of a text: the first of the game's rows that belongs to it, and the rectangle of its letters (with the shadow) in
/// large pixels on the picture.
#[derive(Clone)]
struct Line {
    first: usize,
    ink: Rect,
}

fn lines(p: &Placed) -> Vec<Line> {
    let (t, k) = (&p.text, p.text.scale);
    let wide = k * t.w;
    let mut all: Vec<Line> = Vec::new();
    let mut open = false;
    for y in 0..t.h {
        let (mut l, mut r) = (usize::MAX, 0);
        for row in t.cover[y * k * wide..(y + 1) * k * wide].chunks_exact(wide) {
            if let Some(a) = row.iter().position(|v| *v > 0) {
                l = l.min(a);
                r = r.max(row.iter().rposition(|v| *v > 0).unwrap_or(a) + 1);
            }
        }
        if r == 0 {
            open = false;
            continue;
        }
        let (kk, x, top) = (k as i32, k as i32 * p.x, k as i32 * (p.y + y as i32));
        let more = if t.shadow { kk } else { 0 };
        let ink = [x + l as i32, top, x + r as i32 + more, top + kk + more];
        match all.last_mut().filter(|_| open) {
            Some(o) => o.ink = [o.ink[0].min(ink[0]), o.ink[1], o.ink[2].max(ink[2]), ink[3]],
            None => all.push(Line { first: y, ink }),
        }
        open = true;
    }
    // Dots and accents above a line belong to it.
    let mut i = 0;
    while i + 1 < all.len() {
        if all[i].ink[3] - all[i].ink[1] < 6 * k as i32 {
            let a = all.remove(i);
            all[i] = Line { first: a.first, ink: [a.ink[0].min(all[i].ink[0]), a.ink[1], a.ink[2].max(all[i].ink[2]), all[i].ink[3]] };
        } else {
            i += 1;
        }
    }
    all
}

/// How far a text's lines move down, in large pixels: from which of the game's rows on, and how far.
pub type Moved = Vec<(usize, i32)>;

/// A text of the panel while a place is being looked for.
#[derive(Clone)]
struct Block {
    text: usize,
    lines: Vec<Line>,
    down: Vec<i32>,
}

impl Block {
    fn rects(&self) -> impl Iterator<Item = Rect> + '_ {
        self.lines.iter().zip(&self.down).map(|(l, d)| [l.ink[0], l.ink[1] + d, l.ink[2], l.ink[3] + d])
    }

    fn ends(&self) -> (i32, i32) {
        self.rects().fold((i32::MAX, i32::MIN), |(t, b), r| (t.min(r[1]), b.max(r[3])))
    }

    fn by(&mut self, d: i32) {
        self.down.iter_mut().for_each(|v| *v += d);
    }

    /// Back to the game's place; `tight` brings the lines closer together.
    fn reset(&mut self, k: i32, tight: bool) {
        let first = self.lines[0].first as i32;
        self.down = self.lines.iter().map(|l| if tight { (l.first as i32 - first) * k * (LEAST.0 - LEAST.1) / LEAST.1 } else { 0 }).collect();
    }
}

struct Room<'a> {
    k: i32,
    previews: &'a [Preview],
    size: (i32, Point),
    /// What the game draws besides, in its pixels.
    fixed: &'a [Rect],
}

impl Room<'_> {
    /// The game's pixels around a large rectangle.
    fn small(&self, r: Rect) -> Rect {
        let k = self.k;
        [r[0].div_euclid(k), r[1].div_euclid(k), -(-r[2]).div_euclid(k), -(-r[3]).div_euclid(k)]
    }

    fn touches(&self, b: &Block) -> bool {
        b.rects().any(|r| {
            let r = self.small(r);
            self.previews.iter().any(|p| p.touches([r[0] - GAP, r[1] - GAP, r[2] + GAP, r[3] + GAP], self.size))
        })
    }

    fn fits(&self, blocks: &[Block], moving: &[usize]) -> bool {
        moving.iter().all(|&i| !self.touches(&blocks[i])) && self.free(blocks, moving)
    }

    /// Whether the texts `moving` are inside the panel, and away from the other texts and graphics.
    fn free(&self, blocks: &[Block], moving: &[usize]) -> bool {
        moving.iter().all(|&i| {
            blocks[i].rects().all(|r| {
                let r = self.small(r);
                let near = [r[0] - GAP, r[1] - GAP, r[2] + GAP, r[3] + GAP];
                r[1] >= PANEL[1]
                    && r[3] <= PANEL[3]
                    && !self.fixed.iter().any(|f| meets(near, *f))
                    && !blocks.iter().enumerate().any(|(j, o)| !moving.contains(&j) && o.rects().any(|o| meets(near, self.small(o))))
            })
        })
    }

    /// Moves the texts `moving` together, step by step in the direction `step`, until they fit; not past anything else.
    fn push(&self, blocks: &mut [Block], moving: &[usize], step: i32) -> bool {
        let mut n = 0;
        while !self.fits(blocks, moving) {
            if n > 0 && !self.free(blocks, moving) {
                moving.iter().for_each(|&i| blocks[i].by(-step * n));
                return false;
            }
            moving.iter().for_each(|&i| blocks[i].by(step));
            n += 1;
        }
        true
    }

    /// Finds room for the question `q` between the texts above (which may move up) and the preview.
    fn between(&self, blocks: &mut [Block], above: &[usize], q: usize) -> bool {
        let Some(&last) = above.iter().max_by_key(|&&i| blocks[i].ends().1) else { return false };
        for gap in (GAP + 1..=WIDE).rev() {
            let mut up = 0;
            loop {
                let to = blocks[last].ends().1 + self.k * gap;
                let from = blocks[q].ends().0;
                blocks[q].by(to - from);
                if !self.fits(blocks, above) {
                    break;
                }
                if self.fits(blocks, &[q]) {
                    return true;
                }
                above.iter().for_each(|&i| blocks[i].by(-1));
                up += 1;
            }
            above.iter().for_each(|&i| blocks[i].by(up));
        }
        false
    }
}

fn meets(a: Rect, b: Rect) -> bool {
    a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3]
}

/// Moves those of `blocks` that lie on a preview. Whether none does any more.
fn settle(room: &Room, blocks: &mut [Block]) -> bool {
    let (k, middle) = (room.k, room.previews[0].middle);
    let above: Vec<usize> = (0..blocks.len()).filter(|&i| { let e = blocks[i].ends(); e.0 + e.1 < 2 * k * middle }).collect();
    let touching: Vec<usize> = (0..blocks.len()).filter(|&i| room.touches(&blocks[i])).collect();
    // What stands above the preview stays together if the lowest text cannot move by itself.
    let names: Vec<usize> = touching.iter().copied().filter(|i| above.contains(i)).collect();
    let mut all = names.iter().all(|&i| room.push(blocks, &[i], -1));
    if !all {
        above.iter().for_each(|&i| blocks[i].reset(k, false));
        all = room.push(blocks, &above, -1);
    }
    for &i in touching.iter().filter(|i| !above.contains(i)) {
        let free = !room.fixed.iter().any(|f| f[1] >= middle);
        let done = [false, true].into_iter().any(|tight| {
            blocks[i].reset(k, tight);
            room.push(blocks, &[i], 1)
        }) || free && blocks[i].lines.len() > 1 && [false, true].into_iter().any(|tight| {
            blocks[i].reset(k, tight);
            room.between(blocks, &above, i)
        });
        if !done {
            blocks[i].reset(k, false);
        }
        all &= done;
    }
    all
}

/// The largest size around `about`, `most` or less, in which the preview leaves room for the texts, and where they go then.
fn largest(room: &Room, blocks: &[Block], about: Point, most: i32) -> Option<(i32, Vec<Block>)> {
    (SMALLEST..=most).rev().find_map(|size| {
        let mut blocks = blocks.to_vec();
        settle(&Room { size: (size, about), ..*room }, &mut blocks).then_some((size, blocks))
    })
}

/// How each of the texts moves (nothing for most), and a preview that is to be drawn smaller: which one, its size, and the point that stays.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Found {
    pub moved: Vec<Moved>,
    pub small: Option<(usize, i32, Point)>,
}

/// `whole` says whether a text or graphic is to be seen as it was drawn.
pub fn find(texts: &[Placed], whole: impl Fn(usize) -> bool + Copy) -> Found {
    let mut found = Found { moved: vec![Moved::new(); texts.len()], small: None };
    // A wide preview is cut off at the panel's edges.
    let in_panel = &|p: &Placed| if p.text.what == What::Preview { p.clip[0] >= PANEL[0] - 8 && p.clip[2] <= PANEL[2] + 8 && p.y < PANEL[3] && p.clip[3] > PANEL[1] } else { p.x >= PANEL[0] - 8 && p.x + p.text.w as i32 <= PANEL[2] + 8 && p.y < PANEL[3] && p.y + p.text.h as i32 > PANEL[1] };
    let here = |what: What| texts.iter().enumerate().filter(move |(i, p)| p.text.what == what && in_panel(p) && whole(*i));
    let (which, previews): (Vec<usize>, Vec<Preview>) = here(What::Preview).filter_map(|(i, p)| Some((i, Preview::new(p)?))).unzip();
    let fixed: Vec<Rect> = here(What::Button).map(|(_, p)| [p.x, p.y, p.x + p.text.w as i32, p.y + p.text.h as i32]).collect();
    let mut blocks: Vec<Block> = here(What::Letters)
        .map(|(text, p)| { let lines = lines(p); Block { text, down: vec![0; lines.len()], lines } })
        .filter(|b| !b.lines.is_empty())
        .collect();
    let Some(k) = blocks.first().map(|b| texts[b.text].text.scale as i32).filter(|_| !previews.is_empty()) else { return found };
    let room = Room { k, previews: &previews, size: (FULL, (0., 0.)), fixed: &fixed };
    // Without what is behind it, a preview cannot be drawn smaller.
    if previews.len() == 1 && !texts[which[0]].text.behind.is_empty() {
        let name = blocks.iter().find(|b| b.lines.len() <= 2 && NAME.contains(&(b.lines[0].ink[1] / k)));
        let views: Vec<(View, Vec<Block>)> = name.into_iter().flat_map(|name| VIEWS.map(|v| {
            let line = |r: &Rect| Line { first: r[1] as usize, ink: r.map(|v| v * k) };
            let texts = v.texts.iter().map(|t| Block { text: 0, lines: t.iter().map(line).collect(), down: vec![0; t.len()] });
            let blocks = std::iter::once(name.clone()).chain(texts).collect();
            (v, blocks)
        })).collect();
        let mut best: Option<(i32, Point, Vec<Block>)> = None;
        // The middle or the foot stays; another one, from the top to the foot, is only taken if neither suits all views,
        // and one that does not suit one of the views only if none does.
        let ends = previews[0].fixed.to_vec();
        let [(x, middle), (_, foot)] = previews[0].fixed;
        let others = (-8..8).map(|i| (x, middle + (foot - middle) * i as f32 / 8.)).collect();
        for (all, points) in [(true, ends.clone()), (true, others), (false, ends)] {
            if best.is_some() {
                break;
            }
            for about in points {
                let sizes: Vec<_> = views.iter().map(|(v, b)| Some(largest(&Room { fixed: v.fixed, ..room }, b, about, FULL)?.0)).collect();
                if all && sizes.contains(&None) {
                    continue;
                }
                let common = sizes.into_iter().flatten().min().unwrap_or(FULL);
                if let Some((size, b)) = largest(&room, &blocks, about, common).filter(|(size, _)| best.as_ref().is_none_or(|b| *size > b.0)) {
                    best = Some((size, about, b));
                }
            }
        }
        if let Some((size, about, b)) = best {
            blocks = b;
            found.small = (size < FULL).then_some((which[0], size, about));
        } else {
            settle(&room, &mut blocks);
        }
    } else {
        settle(&room, &mut blocks);
    }
    for b in blocks.iter().filter(|b| b.down.iter().any(|d| *d != 0)) {
        found.moved[b.text] = b.lines.iter().zip(&b.down).map(|(l, d)| (l.first, *d)).collect();
    }
    found
}

/// A preview in a smaller size: colours with their coverage in the top byte, for a rectangle of the large picture.
pub struct Small {
    pub at: Rect,
    pub pixels: Vec<u32>,
}

/// `p` in `size` around the point `about`, for a picture `k` times as large as the game's; `expand` gives the colours.
pub fn shrink(p: &Placed, (size, (cx, cy)): (i32, Point), k: i32, expand: &[u32]) -> Small {
    let (t, s) = (&p.text, size as f32 / FULL as f32 * k as f32);
    let (w, h) = (t.w as i32, t.h as i32);
    let to = |v: i32, c: f32| (v as f32 - c) * s + c * k as f32;
    let at = [to(p.x, cx).floor() as i32, to(p.y, cy).floor() as i32, to(p.x + w, cx).ceil() as i32, to(p.y + h, cy).ceil() as i32];
    // The graphic's pixels a large one covers, with the part of each.
    let parts = |v: i32, c: f32, o: i32, n: i32| -> Vec<(usize, f32)> {
        let from = |v: i32| (v as f32 - c * k as f32) / s + c - o as f32;
        let (a, b) = (from(v), from(v + 1));
        (a.floor() as i32..b.ceil() as i32).filter(|i| (0..n).contains(i)).map(|i| (i as usize, (b.min(i as f32 + 1.) - a.max(i as f32)) / (b - a))).collect()
    };
    let columns: Vec<_> = (at[0]..at[2]).map(|x| parts(x, cx, p.x, w)).collect();
    let mut pixels = Vec::with_capacity(((at[2] - at[0]) * (at[3] - at[1])) as usize);
    for y in at[1]..at[3] {
        let rows = parts(y, cy, p.y, h);
        for column in &columns {
            let mut sum = [0f32; 4];
            for (j, b) in &rows {
                for (i, a) in column.iter().map(|(i, a)| (j * t.w + i, a)).filter(|v| t.under[v.0] != t.after[v.0]) {
                    let c = expand[t.after[i] as usize];
                    (0..3).for_each(|n| sum[n] += a * b * (c >> (8 * n) & 255) as f32);
                    sum[3] += a * b;
                }
            }
            let one = |n: usize| ((sum[n] / sum[3]).round() as u32).min(255) << (8 * n);
            pixels.push(if sum[3] < 1. / 512. { 0 } else { one(0) | one(1) | one(2) | ((sum[3] * 255.).round() as u32).min(255) << 24 });
        }
    }
    Small { at, pixels }
}

#[cfg(test)]
mod tests {
    use super::*;
    use s4_host::sharptext::Text;
    use std::sync::Arc;

    fn put(what: What, x: i32, y: i32, w: usize, h: usize, set: impl Fn(usize, usize) -> bool) -> Placed {
        let after: Vec<u16> = (0..w * h).map(|i| set(i % w, i / w) as u16).collect();
        let cover = if what == What::Letters { (0..4 * w * h).map(|i| if set(i % (2 * w) / 2, i / (2 * w) / 2) { 255 } else { 0 }).collect() } else { Vec::new() };
        let text = Text { what, w, h, under: vec![0; w * h], after, behind: Vec::new(), scale: 2, cover, color: 1, shadow: false };
        Placed { text: Arc::new(text), x, y, clip: [x, y, x + w as i32, y + h as i32] }
    }

    /// Lines of 14 rows, 20 apart.
    fn text(y: i32, n: usize) -> Placed {
        put(What::Letters, 8, y, 160, 20 * n, |x, y| (20..140).contains(&x) && (3..17).contains(&(y % 20)))
    }

    fn preview(top: i32, bottom: i32) -> Placed {
        put(What::Preview, 40, top, 90, (bottom - top) as usize, |_, _| true)
    }

    fn yes_no() -> Placed {
        put(What::Letters, 8, 519, 160, 20, |x, y| !(50..110).contains(&x) && (3..17).contains(&y))
    }

    fn downs(m: &[Moved]) -> Vec<Vec<i32>> {
        m.iter().map(|m| m.iter().map(|v| v.1).collect()).collect()
    }

    #[test]
    fn what_touches_nothing_stays() {
        let m = find(&[preview(350, 446), text(315, 1), text(447, 3), yes_no()], |_| true).moved;
        assert_eq!(downs(&m), [vec![0; 0], vec![], vec![], vec![]]);
        assert!(find(&[text(315, 1), text(330, 1)], |_| true).moved.iter().all(Vec::is_empty));
    }

    #[test]
    fn a_question_moves_down_a_little() {
        // Its letters begin at 450 and are to begin at 454.
        let m = find(&[preview(350, 451), text(315, 1), text(447, 3), yes_no()], |_| true).moved;
        assert_eq!(downs(&m), [vec![], vec![], vec![8; 3], vec![]]);
        assert_eq!(m[2].iter().map(|v| v.0).collect::<Vec<_>>(), [3, 23, 43]);
        // With the lines a little closer together it still fits: the last one ends at 504 + 17 - 4 = 517.
        let m = find(&[preview(350, 464), text(315, 1), text(447, 3), yes_no()], |_| true).moved;
        assert_eq!(downs(&m)[2], [34, 30, 26]);
    }

    #[test]
    fn a_question_goes_above_a_low_preview_and_the_name_makes_room() {
        let m = find(&[preview(364, 480), text(315, 1), text(447, 3), yes_no()], |_| true).moved;
        let d = downs(&m);
        let (name, q) = (d[1][0], d[2][0]);
        // The question ends 3 above the preview, 10 below the name.
        assert!(2 * 501 + q <= 2 * (364 - 3) && 2 * 450 + q == 2 * (332 + 10) + name, "{d:?}");
        assert!(name < 0 && 2 * 318 + name >= 2 * PANEL[1] && d[3].is_empty());
    }

    #[test]
    fn without_room_nothing_is_forced() {
        let m = find(&[preview(302, 491), text(295, 1), text(447, 3), yes_no()], |_| true).moved;
        assert_eq!(downs(&m), [vec![], vec![-26], vec![], vec![]]);
        // A caption belongs to the graphics below it, and does not go above the preview.
        let icon = put(What::Button, 60, 496, 24, 24, |_, _| true);
        let m = find(&[preview(364, 480), text(315, 1), text(475, 1), icon], |_| true).moved;
        assert!(m.iter().all(Vec::is_empty), "{:?}", downs(&m));
        // Buttons above: neither the line nor the name moves.
        let buttons = put(What::Button, 40, 263, 90, 22, |_, _| true);
        let m = find(&[preview(302, 470), text(295, 1), text(315, 1), buttons], |_| true).moved;
        assert!(m.iter().all(Vec::is_empty));
        // What is covered in part is left alone.
        let m = find(&[preview(350, 451), text(447, 3)], |i| i == 0).moved;
        assert!(m.iter().all(Vec::is_empty));
    }

    /// With what is behind it.
    fn known(p: Placed) -> Placed {
        let t = Arc::into_inner(p.text).unwrap();
        Placed { text: Arc::new(Text { behind: vec![3; t.w * t.h], ..t }), ..p }
    }

    #[test]
    fn a_preview_without_room_gets_smaller_and_no_more_than_needed() {
        // The name is not where a building's is, so that only this view counts.
        let view = |p: Placed| [known(p), text(310, 1), text(447, 3), yes_no()];
        let v = view(preview(302, 491));
        let f = find(&v, |_| true);
        let (which, size, about) = f.small.unwrap();
        assert!(which == 0 && (SMALLEST..FULL).contains(&size), "{f:?}");
        // One step larger, something would touch.
        let p = [Preview::new(&v[0]).unwrap()];
        let blocks: Vec<Block> = (1..4).map(|i| { let l = lines(&v[i]); Block { text: i, down: vec![0; l.len()], lines: l } }).collect();
        for (s, about, fits) in [(size, about, true), (size + 1, p[0].fixed[0], false), (size + 1, p[0].fixed[1], false)] {
            assert_eq!(settle(&Room { k: 2, previews: &p, size: (s, about), fixed: &[] }, &mut blocks.clone()), fits);
        }
        // Where moving is enough, and where nothing touches, the size stays.
        assert_eq!(find(&view(preview(364, 451)), |_| true).small, None);
        assert_eq!(find(&view(preview(350, 440)), |_| true), Found { moved: vec![Moved::new(); 4], small: None });
    }

    #[test]
    fn a_building_has_the_same_size_in_all_views() {
        let p = || known(preview(302, 491));
        let button = |x, y| put(What::Button, x, y, 24, 24, |_, _| true);
        let name = || text(315, 1);
        let site = [p(), name(), text(295, 1), text(475, 1), button(12, 263), button(140, 263), button(56, 499), button(96, 499)];
        let sizes = [&site[..], &[p(), name(), text(447, 3), yes_no()], &[p(), name()]].map(|v| find(v, |_| true).small.unwrap());
        assert!(sizes[0] == sizes[1] && sizes[1] == sizes[2], "{sizes:?}");
        // The same with a name of two lines.
        let name = || text(315, 2);
        let p = || known(preview(330, 491));
        let site = [p(), name(), text(295, 1), text(475, 1), button(12, 263), button(140, 263), button(56, 499), button(96, 499)];
        let sizes = [&site[..], &[p(), name(), text(447, 3), yes_no()]].map(|v| find(v, |_| true).small.unwrap());
        assert_eq!(sizes[0], sizes[1]);
    }

    #[test]
    fn a_preview_wider_than_the_panel_gets_smaller() {
        let p = known(put(What::Preview, -2, 302, 180, 189, |_, _| true));
        let p = Placed { clip: [8, 302, 165, 491], ..p };
        assert!(find(&[p, text(315, 1), text(447, 3), yes_no()], |_| true).small.is_some());
    }

    #[test]
    fn a_preview_keeps_another_point_if_neither_its_middle_nor_its_foot_will_do() {
        let p = || known(put(What::Preview, -10, 268, 212, 231, |_, _| true));
        let p = || Placed { clip: [8, 268, 168, 499], ..p() };
        let button = |x, y| put(What::Button, x, y, 24, 24, |_, _| true);
        let site = [p(), text(315, 1), text(295, 1), text(475, 1), button(12, 263), button(140, 263), button(56, 499), button(96, 499)];
        let small = [&site[..], &[p(), text(315, 1), text(447, 3), yes_no()]].map(|v| find(v, |_| true).small.unwrap());
        assert_eq!(small[0], small[1]);
        assert!(small[0].2.1 > 383.5 && small[0].2.1 < 499., "{small:?}");
        // One that stands very low goes up instead.
        let p = || known(put(What::Preview, 21, 375, 139, 134, |_, _| true));
        let site = [p(), text(315, 1), text(295, 1), text(475, 1), button(12, 263), button(140, 263), button(56, 499), button(96, 499)];
        let small = [&site[..], &[p(), text(315, 1), text(447, 3), yes_no()]].map(|v| find(v, |_| true).small.unwrap());
        assert_eq!(small[0], small[1]);
        assert!(small[0].2.1 < 442., "{small:?}");
    }

    #[test]
    fn a_small_preview_keeps_its_middle_and_colours() {
        let expand: Vec<u32> = (0..65536).map(|v| if v == 1 { 0x0080_4020 } else { 0 }).collect();
        let s = shrink(&preview(300, 400), (32, (85., 350.)), 2, &expand);
        // 90 x 100 pixels at 40, 300 in half the size are as many large ones around 170, 700.
        assert_eq!(s.at, [125, 650, 215, 750]);
        assert!(s.pixels.iter().all(|p| *p == 0xff80_4020));
        let s = shrink(&preview(300, 400), (47, (85., 350.)), 2, &expand);
        assert!(s.pixels.iter().all(|p| *p >> 24 == 0 || p & 0xff_ffff == 0x80_4020));
        let all: u32 = s.pixels.iter().map(|p| p >> 24).sum();
        let want = 90. * 100. * 4. * (47f32 / 64.).powi(2);
        assert!((all as f32 / 255. - want).abs() < want / 100.);
    }
}
