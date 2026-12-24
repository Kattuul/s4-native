//! The graphics of twice the size for `--hd`: one pack file per graphics file of the game, `<file>.s3hd` with two digits.
//! `tools/hd/make_packs.py` makes them from the player's own copy.
//!
//! `S3HD0001`, a count, 4 bytes nothing, then 40 bytes per graphic: the graphic's offset in the game's file, the offset
//! of the clothes it contains (0: none), kind (0 shadow, 1 picture), sequence and picture number (16 bits each), 2 bytes
//! nothing, left and top edge (16 bits, in the game's pixels from the object's position), width and height (16 bits, in
//! output pixels), where its pixels start (64 bits, a multiple of 4), 8 bytes nothing. Pixels: RGBA for a picture,
//! followed by brightness and share of the clothes (a byte each) if there are any; the coverage (a byte) for a shadow.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

/// A file in memory; it stays there until the program ends.
fn map(path: &Path) -> std::io::Result<&'static [u8]> {
    use std::os::fd::AsRawFd;
    let f = std::fs::File::open(path)?;
    let len = f.metadata()?.len() as usize;
    if len == 0 {
        return Ok(&[]);
    }
    let p = unsafe { libc::mmap(std::ptr::null_mut(), len, libc::PROT_READ, libc::MAP_PRIVATE, f.as_raw_fd(), 0) };
    if p == libc::MAP_FAILED {
        return Err(std::io::Error::last_os_error());
    }
    Ok(unsafe { std::slice::from_raw_parts(p as *const u8, len) })
}

pub struct Large {
    pub w: usize,
    pub h: usize,
    pub x: i32,
    pub y: i32,
    /// The offset of the player-coloured graphic it contains.
    pub clothes: Option<u32>,
    shadow: bool,
    pixels: &'static [u8],
    spans: OnceLock<Vec<(u16, u16)>>,
}

impl Large {
    pub fn colour(&self) -> &[u32] {
        unsafe { self.pixels[..4 * self.w * self.h].align_to::<u32>().1 }
    }

    pub fn clothes(&self) -> Option<&[[u8; 2]]> {
        self.clothes.map(|_| self.pixels[4 * self.w * self.h..].as_chunks::<2>().0)
    }

    pub fn shadow(&self) -> &[u8] {
        self.pixels
    }

    /// First and last+1 column of the row that is not empty.
    pub fn span(&self, row: usize) -> (u16, u16) {
        self.spans.get_or_init(|| {
            let w = self.w;
            let set = |i: usize| if self.shadow { self.pixels[i] != 0 } else { self.pixels[4 * i + 3] != 0 };
            (0..self.h)
                .map(|r| match (r * w..(r + 1) * w).position(set) {
                    Some(a) => (a as u16, (r * w..(r + 1) * w).rposition(set).unwrap() as u16 + 1),
                    None => (0, 0),
                })
                .collect()
        })[row]
    }
}

/// By kind and offset.
type Pack = HashMap<(u8, u32), Arc<Large>>;

/// Reads a pack; `b` starts at a multiple of 4. A graphic whose pixels are not in the file is left out.
fn parse(b: &'static [u8], name: &str) -> Option<Pack> {
    let u16 = |i: usize| u16::from_le_bytes([b[i], b[i + 1]]);
    let u32 = |i: usize| u32::from_le_bytes(b[i..i + 4].try_into().unwrap());
    if b.len() < 16 || &b[..8] != b"S3HD0001" || b.len() < 16 + 40 * u32(8) as usize || b.as_ptr() as usize % 4 != 0 {
        eprintln!("hd: {name} is not a pack of large graphics; the game's own are doubled instead");
        return None;
    }
    let n = u32(8) as usize;
    let mut out = HashMap::with_capacity(n);
    for i in 0..n {
        let e = 16 + 40 * i;
        let (offset, clothes, kind) = (u32(e), u32(e + 4), u16(e + 8) as u8);
        let (x, y) = (u16(e + 16) as i16 as i32, u16(e + 18) as i16 as i32);
        let (w, h) = (u16(e + 20) as usize, u16(e + 22) as usize);
        let at = u32(e + 24) as usize | (u32(e + 28) as usize) << 32;
        let size = w * h * if kind == 0 { 1 } else if clothes != 0 { 6 } else { 4 };
        let Some(pixels) = at.checked_add(size).and_then(|end| b.get(at..end)).filter(|_| at % 4 == 0) else {
            eprintln!("hd: {name} is damaged at graphic {i}");
            continue;
        };
        let clothes = (clothes != 0).then_some(clothes);
        out.insert((kind, offset), Arc::new(Large { w, h, x, y, clothes, shadow: kind == 0, pixels, spans: OnceLock::new() }));
    }
    Some(out)
}

/// The packs in a folder, each read when its first graphic is needed.
#[derive(Default)]
pub struct Packs {
    /// None: there are no packs.
    dir: Option<PathBuf>,
    files: HashMap<u8, Pack>,
}

impl Packs {
    pub fn open(dir: PathBuf) -> Packs {
        let any = std::fs::read_dir(&dir).is_ok_and(|d| d.flatten().any(|f| f.path().extension().is_some_and(|e| e == "s3hd")));
        if any {
            eprintln!("hd: large graphics from {}", dir.display());
            return Packs { dir: Some(dir), files: HashMap::new() };
        }
        eprintln!("hd: no large graphics in {}; the game's own are doubled instead.", dir.display());
        eprintln!("hd: make them from your copy of the game: tools/hd/make_packs.py <game folder> (see s3/README.md)");
        Packs::default()
    }

    #[cfg(test)]
    pub fn from_bytes(file: u8, b: &[u8]) -> Packs {
        Packs { dir: Some(PathBuf::from("/nonexistent")), files: HashMap::from([(file, parse(tests::keep(b), "test").unwrap())]) }
    }

    pub fn is_empty(&self) -> bool {
        self.dir.is_none()
    }

    /// The large graphic for the one of `kind` at `offset` in the game's graphics file `file`.
    pub fn find(&mut self, file: u8, kind: u8, offset: u32) -> Option<Arc<Large>> {
        let dir = self.dir.as_ref()?;
        let pack = self.files.entry(file).or_insert_with(|| {
            let path = dir.join(format!("{file:02}.s3hd"));
            match map(&path) {
                Ok(b) => parse(b, &path.display().to_string()).unwrap_or_default(),
                Err(e) => {
                    eprintln!("hd: {}: {e}; the game's own graphics are doubled instead", path.display());
                    Pack::new()
                }
            }
        });
        pack.get(&(kind, offset)).cloned()
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// Bytes that stay in memory and start at a multiple of 4, like a mapped file.
    pub fn keep(b: &[u8]) -> &'static [u8] {
        let words: Vec<u32> = b.chunks(4).map(|c| u32::from_ne_bytes(std::array::from_fn(|i| c.get(i).copied().unwrap_or(0)))).collect();
        let words: &'static [u32] = words.leak();
        let bytes = unsafe { words.align_to::<u8>().1 };
        &bytes[..b.len()]
    }

    pub struct Graphic {
        pub offset: u32,
        pub clothes: u32,
        pub kind: u16,
        pub at: (i16, i16),
        pub size: (u16, u16),
        pub pixels: Vec<u8>,
    }

    /// A pack as `tools/hd/make_packs.py` writes it.
    pub fn pack(graphics: &[Graphic]) -> Vec<u8> {
        let mut b = b"S3HD0001".to_vec();
        b.extend((graphics.len() as u32).to_le_bytes());
        b.extend([0; 4]);
        let mut at = 16 + 40 * graphics.len();
        for g in graphics {
            b.extend(g.offset.to_le_bytes());
            b.extend(g.clothes.to_le_bytes());
            for v in [g.kind, 0, 0, 0, g.at.0 as u16, g.at.1 as u16, g.size.0, g.size.1] {
                b.extend(v.to_le_bytes());
            }
            b.extend((at as u64).to_le_bytes());
            b.extend([0; 8]);
            at += g.pixels.len().next_multiple_of(4);
        }
        for g in graphics {
            b.extend(&g.pixels);
            b.resize(b.len().next_multiple_of(4), 0);
        }
        b
    }

    fn two() -> Vec<u8> {
        let shadow = Graphic { offset: 100, clothes: 0, kind: 0, at: (-3, 4), size: (3, 2), pixels: vec![0, 9, 0, 0, 0, 0] };
        let mut pixels = vec![1, 2, 3, 255, 0, 0, 0, 0];
        pixels.extend([200, 255, 0, 0]);
        let figure = Graphic { offset: 200, clothes: 300, kind: 1, at: (5, -6), size: (2, 1), pixels };
        pack(&[shadow, figure])
    }

    #[test]
    fn reads_a_pack() {
        let p = parse(keep(&two()), "test").unwrap();
        let s = &p[&(0, 100)];
        assert_eq!((s.x, s.y, s.w, s.h, s.clothes), (-3, 4, 3, 2, None));
        assert_eq!((s.shadow(), s.span(0), s.span(1)), (&[0, 9, 0, 0, 0, 0][..], (1, 2), (0, 0)));
        let f = &p[&(1, 200)];
        assert_eq!((f.x, f.y, f.w, f.h, f.clothes), (5, -6, 2, 1, Some(300)));
        assert_eq!((f.colour(), f.clothes().unwrap()), (&[0xff03_0201, 0][..], &[[200, 255], [0, 0]][..]));
        assert_eq!(f.span(0), (0, 1));
    }

    #[test]
    fn refuses_what_is_no_pack() {
        let mut other = two();
        other[7] = b'2';
        let mut count = two();
        count[8..12].copy_from_slice(&u32::MAX.to_le_bytes());
        for b in [&[][..], b"S3HD0001", &other, &count, &two()[..90]] {
            assert!(parse(keep(b), "test").is_none());
        }
    }

    #[test]
    fn leaves_out_a_damaged_graphic() {
        let b = two();
        let p = parse(keep(&b[..b.len() - 4]), "test").unwrap();
        assert!(p.contains_key(&(0, 100)) && !p.contains_key(&(1, 200)));
        for at in [u64::MAX, 97] {
            let mut b = two();
            b[40..48].copy_from_slice(&at.to_le_bytes());
            assert!(!parse(keep(&b), "test").unwrap().contains_key(&(0, 100)));
        }
    }

    #[test]
    fn no_folder_means_no_packs() {
        let mut p = Packs::open(PathBuf::from("/nonexistent/hd"));
        assert!(p.is_empty() && p.find(10, 1, 100).is_none());
    }
}
