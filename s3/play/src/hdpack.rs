//! The graphics of twice or three times the size for `--hd`: one pack file per graphics file of the game, `<file>.s3hd` with two digits.
//! `tools/hd/make_packs.py` makes the packs from the player's own copy (factor 2 or 3); `tools/hd/blender_pack.py`
//! writes a pack from own renderings (for example modelled in Blender) at factor 2 or 3, see `docs/blender-export.md`.
//!
//! With season graphics on (off by default, see `hd.rs`), the packs of the current season are tried first; they lie in
//! the subfolder `<season>/` (spring, summer, autumn, winter) of the same directory, in the same pack format, so
//! packs made before seasons existed keep working unchanged. A graphic the season's pack does not have comes from the
//! pack without a season, and without that from the game's own graphic, enlarged by the game's rules.
//!
//! **Pack format and factor (AP 4K-02).** `S3HD0001` carries no factor and means 2×, as before. `S3HD0002` stores the
//! factor as a u32 in the four header bytes after the count (previously unused); the 40-byte entries are unchanged.
//! A pack's graphics are used only when its declared factor equals the composer's factor (`--hd-factor`): a 2× pack is
//! never silently read as a native 3× one. A pack with another factor is skipped with a one-time bilingual notice, and
//! the fallback chain per graphic is: season pack with matching factor, pack without season with matching factor,
//! then the game's own graphic enlarged by the composer's factor. Old binaries refuse `S3HD0002` as "not a pack" and
//! fall back, so no old binary misreads a new pack either.
//!
//! `S3HD0001`/`S3HD0002`, a count, 4 bytes unused for `S3HD0001` and the factor as u32 for `S3HD0002`, then 40 bytes
//! per graphic: the
//! graphic's offset in the game's file, the offset of the clothes it contains (0: none), kind (0 shadow, 1 picture),
//! sequence and picture number (16 bits each), 2 bytes nothing, left and top edge (16 bits, in the game's pixels from
//! the object's position), width and height (16 bits, in output pixels of the pack's factor), where its pixels start
//! (64 bits, a multiple of 4), 8 bytes nothing. Pixels: RGBA for a picture, followed by brightness and share of the
//! clothes (a byte each) if there are any; the coverage (a byte) for a shadow.
//!
//! **Moving graphics.** A graphic may have up to 63 further pictures, for example of a flag: entries with the same
//! offset and the kinds 0x41, 0x42, … (pictures) or 0x81, 0x82, … (shadows), without gaps. The graphic itself is the
//! first picture; each is shown for 64 ms, then it starts over. Programs that do not know these kinds show the first.
//!
//! `S3HD0001`, a count, 4 bytes nothing, then 40 bytes per graphic: the graphic's offset in the game's file, the offset
//! of the clothes it contains (0: none), kind (0 shadow, 1 picture), sequence and picture number (16 bits each), 2 bytes
//! nothing, left and top edge (16 bits, in the game's pixels from the object's position), width and height (16 bits, in
//! output pixels), where its pixels start (64 bits, a multiple of 4), 8 bytes nothing. Pixels: RGBA for a picture,
//! followed by brightness and share of the clothes (a byte each) if there are any; the coverage (a byte) for a shadow.

use crate::lang::{pick, say};
use crate::season::Season;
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

/// How long each picture of a moving graphic is shown, in ms.
const STEP: u128 = 64;
/// The further pictures of a moving graphic have its offset and these kinds plus their number (1 to 63).
/// A program that does not know them shows the graphic itself, which is picture 0.
const MOVING_PICTURE: u8 = 0x40;
const MOVING_SHADOW: u8 = 0x80;

fn is_shadow(kind: u8) -> bool {
    kind == 0 || kind >= MOVING_SHADOW
}

/// The one of `pictures` to show `ms` after the start.
pub fn moment(pictures: &[Arc<Large>], ms: u128) -> &Arc<Large> {
    &pictures[(ms / STEP) as usize % pictures.len()]
}

/// By kind and offset.
type Pack = HashMap<(u8, u32), Arc<Large>>;

/// Reads a pack; `b` starts at a multiple of 4. A graphic whose pixels are not in the file is left out.
/// Returns the pack and its declared factor (`S3HD0001`: 2, as before; `S3HD0002`: the header's factor field).
/// `or` says what applies instead when the file is no pack.
fn parse(b: &'static [u8], name: &str, or: &str) -> Option<(Pack, usize)> {
    let u16 = |i: usize| u16::from_le_bytes([b[i], b[i + 1]]);
    let u32 = |i: usize| u32::from_le_bytes(b[i..i + 4].try_into().unwrap());
    if b.len() < 16 || b.as_ptr() as usize % 4 != 0 {
        say!("hd: {name} ist kein Paket mit großen Grafiken; {or}", "hd: {name} is not a pack of large graphics; {or}");
        return None;
    }
    let factor = match &b[..8] {
        b"S3HD0001" => 2,
        b"S3HD0002" => {
            let f = u32(12) as usize;
            if f == 0 {
                say!("hd: {name} nennt den Vergrößerungsfaktor 0; {or}", "hd: {name} names the enlargement factor 0; {or}");
                return None;
            }
            f
        }
        _ => {
            say!("hd: {name} ist kein Paket mit großen Grafiken; {or}", "hd: {name} is not a pack of large graphics; {or}");
            return None;
        }
    };
    if b.len() < 16 + 40 * u32(8) as usize {
        say!("hd: {name} ist kein Paket mit großen Grafiken; {or}", "hd: {name} is not a pack of large graphics; {or}");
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
        let size = w * h * if is_shadow(kind) { 1 } else if clothes != 0 { 6 } else { 4 };
        let Some(pixels) = at.checked_add(size).and_then(|end| b.get(at..end)).filter(|_| at % 4 == 0) else {
            say!("hd: {name} ist bei Grafik {i} beschädigt", "hd: {name} is damaged at graphic {i}");
            continue;
        };
        let clothes = (clothes != 0).then_some(clothes);
        out.insert((kind, offset), Arc::new(Large { w, h, x, y, clothes, shadow: is_shadow(kind), pixels, spans: OnceLock::new() }));
    }
    Some((out, factor))
}

/// The packs in a folder, each read when its first graphic is needed.
#[derive(Default)]
pub struct Packs {
    /// None: there are no packs.
    dir: Option<PathBuf>,
    /// The composer's enlargement factor (`--hd-factor`); a pack's graphics are used only when its declared factor equals this.
    factor: usize,
    /// The season whose packs are tried first; None: season graphics are off (the default).
    season: Option<Season>,
    /// By file and season (None: the pack directly in the folder).
    files: HashMap<(u8, Option<Season>), Pack>,
}

/// Whether `dir` holds any pack file.
fn any_packs(dir: &Path) -> bool {
    std::fs::read_dir(dir).is_ok_and(|d| d.flatten().any(|f| f.path().extension().is_some_and(|e| e == "s3hd")))
}

/// The factor rule (AP 4K-02): a pack's graphics apply only when its declared factor equals the composer's `factor`;
/// otherwise the pack counts as empty, with a one-time bilingual notice, and the fallback chain holds.
/// A 2× pack is never silently read as a native 3× one.
fn factor_ok(factor: usize, name: &str, parsed: Option<(Pack, usize)>) -> Pack {
    match parsed {
        Some((p, pf)) if pf == factor => p,
        Some((_, pf)) => {
            say!(
                "hd: {name} ist in {pf}-facher Auflösung, dieses Bild wird in {factor}-facher zusammengesetzt; die Grafiken des Pakets gelten nicht, es gilt der Rückgriff",
                "hd: {name} is in {pf}x resolution, this picture is composed in {factor}x; the pack's graphics do not apply, the fallback holds"
            );
            Pack::new()
        }
        None => Pack::new(),
    }
}

impl Packs {
    /// The packs directly in `dir` for the composer's `factor`; season graphics are off.
    pub fn open(dir: PathBuf, factor: usize) -> Packs {
        Packs::open_with(dir, false, None, factor)
    }

    /// The packs in `dir` for the composer's `factor`, with the packs of `season` from its `<season>/` subfolder tried
    /// first; None: off.
    pub fn open_seasons(dir: PathBuf, season: Option<Season>, factor: usize) -> Packs {
        Packs::open_with(dir, true, season, factor)
    }

    fn open_with(dir: PathBuf, seasons: bool, season: Option<Season>, factor: usize) -> Packs {
        let any = any_packs(&dir) || seasons && Season::ALL.iter().any(|s| any_packs(&dir.join(s.name())));
        if any {
            say!("hd: große Grafiken aus {}", "hd: large graphics from {}", dir.display());
            return Packs { dir: Some(dir), factor, season, files: HashMap::new() };
        }
        say!("hd: keine großen Grafiken in {}; stattdessen werden die des Spiels vergrößert.", "hd: no large graphics in {}; the game's own are enlarged instead.", dir.display());
        say!("hd: So entstehen sie aus deiner Kopie des Spiels: tools/hd/make_packs.py <Spielordner> (siehe s3/README.md)", "hd: make them from your copy of the game: tools/hd/make_packs.py <game folder> (see s3/README.en.md)");
        if seasons {
            say!("hd: Pakete je Jahreszeit liegen in den Unterordnern spring, summer, autumn, winter (tools/hd/make_packs.py --season)", "hd: season packs lie in its subfolders spring, summer, autumn, winter (tools/hd/make_packs.py --season)");
        }
        Packs::default()
    }

    #[cfg(test)]
    pub fn from_bytes(file: u8, factor: usize, b: &[u8]) -> Packs {
        Packs::from_bytes_at(file, None, factor, b)
    }

    #[cfg(test)]
    pub fn from_bytes_at(file: u8, season: Option<Season>, factor: usize, b: &[u8]) -> Packs {
        let mut p = Packs { dir: Some(PathBuf::from("/nonexistent")), factor, season, files: HashMap::new() };
        p.with_pack(file, season, b)
    }

    /// Adds a pack read from `b` under `file` and `season` (test-only; the folder stays nonexistent).
    /// The factor rule applies as in a real load.
    #[cfg(test)]
    pub fn with_pack(mut self, file: u8, season: Option<Season>, b: &[u8]) -> Packs {
        let parsed = parse(tests::keep(b), "test", "the game's own graphic is enlarged instead");
        let pack = factor_ok(self.factor, "test", parsed);
        self.files.insert((file, season), pack);
        self
    }

    pub fn is_empty(&self) -> bool {
        self.dir.is_none()
    }

    /// The season whose packs are tried first; None: season graphics are off.
    pub fn season(&self) -> Option<Season> {
        self.season
    }

    /// Switches the season whose packs are tried first. Packs already read stay in memory (a mapped file stays
    /// mapped until the program ends), so switching back and forth does not read them again.
    pub fn set_season(&mut self, season: Season) {
        if self.season == Some(season) {
            return;
        }
        self.season = Some(season);
        if let Some(dir) = &self.dir {
            let sub = dir.join(season.name());
            if any_packs(&sub) {
                say!("hd: Jahreszeit {}: große Grafiken aus {}", "hd: season {}: large graphics from {}", season.name(), sub.display());
            } else {
                say!("hd: Jahreszeit {}: keine Pakete in {}; es gelten die ohne Jahreszeit", "hd: season {}: no packs in {}; the packs without a season apply", season.name(), sub.display());
            }
        }
    }

    /// The large graphic for the one of `kind` at `offset` in the game's graphics file `file`: with a season set,
    /// from its pack first, then from the pack without a season, then None (the game's own graphic, enlarged).
    /// A pack whose declared factor differs from the composer's counts as empty (see [`factor_ok`]).
    pub fn find(&mut self, file: u8, kind: u8, offset: u32) -> Option<Arc<Large>> {
        self.dir.as_ref()?;
        if let Some(season) = self.season {
            if let Some(g) = self.graphic(file, kind, offset, Some(season)) {
                return Some(g);
            }
        }
        self.graphic(file, kind, offset, None)
    }

    /// All pictures of a graphic that moves by itself, like a flag; empty for the others. They all come from the
    /// pack that [`Packs::find`] takes the graphic from, so a season never mixes with the pack without one.
    pub fn moving(&mut self, file: u8, kind: u8, offset: u32) -> Vec<Arc<Large>> {
        let more = match kind {
            0 => MOVING_SHADOW,
            1 => MOVING_PICTURE,
            _ => return Vec::new(),
        };
        let mut from = self.season;
        let mut first = self.graphic(file, kind, offset, from);
        if first.is_none() && from.is_some() {
            from = None;
            first = self.graphic(file, kind, offset, from);
        }
        let Some(first) = first else { return Vec::new() };
        let mut all = vec![first];
        all.extend((1..64).map_while(|i| self.graphic(file, more + i, offset, from)));
        if all.len() > 1 { all } else { Vec::new() }
    }

    /// The graphic from one pack file, read on first use. A season pack that is not there is no error: that is the
    /// fallback, and `set_season` has already said so.
    fn graphic(&mut self, file: u8, kind: u8, offset: u32, season: Option<Season>) -> Option<Arc<Large>> {
        let dir = self.dir.as_ref()?;
        let factor = self.factor;
        let pack = self.files.entry((file, season)).or_insert_with(|| {
            let path = match season {
                Some(s) => dir.join(s.name()).join(format!("{file:02}.s3hd")),
                None => dir.join(format!("{file:02}.s3hd")),
            };
            let or = match season {
                Some(_) => pick("es gilt das Paket ohne Jahreszeit", "the pack without a season applies instead"),
                None => pick("stattdessen wird die Grafik des Spiels vergrößert", "the game's own graphic is enlarged instead"),
            };
            // S4_PERF_CSV (AP 4K-01): time the pack load; without the variable no clock is read.
            let t = crate::perf::enabled().then(std::time::Instant::now);
            let (parsed, bytes) = match map(&path) {
                Ok(b) => (parse(b, &path.display().to_string(), or), b.len()),
                Err(e) if season.is_some() && e.kind() == std::io::ErrorKind::NotFound => (None, 0),
                Err(e) => {
                    eprintln!("hd: {}: {e}; {or}", path.display());
                    (None, 0)
                }
            };
            let pack = factor_ok(factor, &path.display().to_string(), parsed);
            if let Some(t) = t {
                crate::perf::load("pack", file as u64, &format!("{file:02}.s3hd"), season.map(Season::name), bytes, pack.len(), t.elapsed().as_secs_f64() * 1e3);
            }
            pack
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

    /// A pack as `tools/hd/make_packs.py` writes it (`S3HD0001`, factor 2 implied).
    pub fn pack(graphics: &[Graphic]) -> Vec<u8> {
        pack_factor(2, graphics)
    }

    /// A pack with an explicit factor: `S3HD0001` for 2 (as before), `S3HD0002` with the factor in the header else.
    pub fn pack_factor(factor: usize, graphics: &[Graphic]) -> Vec<u8> {
        let mut b = if factor == 2 { b"S3HD0001".to_vec() } else { b"S3HD0002".to_vec() };
        b.extend((graphics.len() as u32).to_le_bytes());
        b.extend(if factor == 2 { 0u32 } else { factor as u32 }.to_le_bytes());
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
        let (p, factor) = parse(keep(&two()), "test", "the game's own graphic is enlarged instead").unwrap();
        assert_eq!(factor, 2);
        let s = &p[&(0, 100)];
        assert_eq!((s.x, s.y, s.w, s.h, s.clothes), (-3, 4, 3, 2, None));
        assert_eq!((s.shadow(), s.span(0), s.span(1)), (&[0, 9, 0, 0, 0, 0][..], (1, 2), (0, 0)));
        let f = &p[&(1, 200)];
        assert_eq!((f.x, f.y, f.w, f.h, f.clothes), (5, -6, 2, 1, Some(300)));
        assert_eq!((f.colour(), f.clothes().unwrap()), (&[0xff03_0201, 0][..], &[[200, 255], [0, 0]][..]));
        assert_eq!(f.span(0), (0, 1));
    }

    /// `S3HD0002` carries its factor in the header; factor 0 is refused.
    #[test]
    fn reads_the_factor_of_a_new_pack() {
        let g = Graphic { offset: 200, clothes: 0, kind: 1, at: (0, 0), size: (1, 1), pixels: vec![1, 2, 3, 255] };
        let (p, factor) = parse(keep(&pack_factor(3, &[g])), "test", "fallback").unwrap();
        assert_eq!(factor, 3);
        assert_eq!(p[&(1, 200)].colour(), &[0xff03_0201]);
        let mut zero = pack_factor(3, &[Graphic { offset: 200, clothes: 0, kind: 1, at: (0, 0), size: (1, 1), pixels: vec![1, 2, 3, 255] }]);
        zero[12..16].copy_from_slice(&0u32.to_le_bytes());
        assert!(parse(keep(&zero), "test", "fallback").is_none());
    }

    #[test]
    fn refuses_what_is_no_pack() {
        let mut other = two();
        other[7] = b'2';
        let mut count = two();
        count[8..12].copy_from_slice(&u32::MAX.to_le_bytes());
        for b in [&[][..], b"S3HD0001", &other, &count, &two()[..90]] {
            assert!(parse(keep(b), "test", "the game's own graphic is enlarged instead").is_none());
        }
    }

    #[test]
    fn leaves_out_a_damaged_graphic() {
        let b = two();
        let (p, _) = parse(keep(&b[..b.len() - 4]), "test", "the game's own graphic is enlarged instead").unwrap();
        assert!(p.contains_key(&(0, 100)) && !p.contains_key(&(1, 200)));
        for at in [u64::MAX, 97] {
            let mut b = two();
            b[40..48].copy_from_slice(&at.to_le_bytes());
            assert!(!parse(keep(&b), "test", "the game's own graphic is enlarged instead").unwrap().0.contains_key(&(0, 100)));
        }
    }

    #[test]
    fn no_folder_means_no_packs() {
        for factor in [2, 3] {
            let mut p = Packs::open(PathBuf::from("/nonexistent/hd"), factor);
            assert!(p.is_empty() && p.find(10, 1, 100).is_none(), "factor {factor}");
        }
    }

    /// An existing folder without packs takes the same fallback path (the "no large graphics" notice)
    /// at every factor; the game's own graphic is enlarged by that factor, never read from a pack.
    #[test]
    fn an_empty_folder_falls_back_at_every_factor() {
        let dir = std::env::temp_dir().join(format!("s3hd-empty-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        std::fs::create_dir_all(&dir).unwrap();
        for factor in [2, 3] {
            let mut p = Packs::open(dir.clone(), factor);
            assert!(p.is_empty(), "factor {factor}");
            assert!(p.find(10, 1, 200).is_none(), "factor {factor}");
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// A pack with one picture of one pixel of this colour, at offset 200 (the tests use it with file 10).
    fn figure(colour: [u8; 4]) -> Vec<u8> {
        pack(&[Graphic { offset: 200, clothes: 0, kind: 1, at: (0, 0), size: (1, 1), pixels: colour.to_vec() }])
    }

    #[test]
    fn the_season_pack_comes_first() {
        let mut p = Packs::from_bytes_at(10, Some(Season::Winter), 2, &figure([1, 2, 3, 255])).with_pack(10, None, &figure([9, 9, 9, 255]));
        assert_eq!(p.find(10, 1, 200).unwrap().colour(), &[0xff03_0201]);
    }

    #[test]
    fn a_missing_season_pack_falls_back_to_the_pack_without_a_season() {
        // Only the pack without a season exists; the season's folder is not there at all.
        let mut p = Packs::from_bytes(10, 2, &figure([9, 9, 9, 255]));
        p.set_season(Season::Winter);
        assert_eq!(p.find(10, 1, 200).unwrap().colour(), &[0xff09_0909]);
    }

    #[test]
    fn a_graphic_the_season_pack_lacks_comes_from_the_pack_without_a_season() {
        let shadow = pack(&[Graphic { offset: 100, clothes: 0, kind: 0, at: (0, 0), size: (1, 1), pixels: vec![7] }]);
        let mut p = Packs::from_bytes_at(10, Some(Season::Summer), 2, &shadow).with_pack(10, None, &figure([9, 9, 9, 255]));
        assert_eq!(p.find(10, 0, 100).unwrap().shadow(), &[7]);
        assert_eq!(p.find(10, 1, 200).unwrap().colour(), &[0xff09_0909]);
    }

    #[test]
    fn without_a_season_only_the_pack_without_a_season_applies() {
        let mut p = Packs::from_bytes(10, 2, &figure([9, 9, 9, 255])).with_pack(10, Some(Season::Winter), &figure([1, 2, 3, 255]));
        // Season graphics are off: the winter pack is not consulted.
        assert_eq!(p.season(), None);
        assert_eq!(p.find(10, 1, 200).unwrap().colour(), &[0xff09_0909]);
        // Switching them on changes the answer.
        p.set_season(Season::Winter);
        assert_eq!(p.find(10, 1, 200).unwrap().colour(), &[0xff03_0201]);
    }

    /// A pack whose factor differs from the composer's is never read as native: its graphics do not apply,
    /// and the fallback (None here) holds — in both directions.
    #[test]
    fn a_pack_of_another_factor_is_not_used() {
        let three = pack_factor(3, &[Graphic { offset: 200, clothes: 0, kind: 1, at: (0, 0), size: (1, 1), pixels: vec![1, 2, 3, 255] }]);
        // 3× pack at a 2× composer: fallback, not a silently shrunk 3× graphic.
        let mut p = Packs::from_bytes(10, 2, &three);
        assert!(p.find(10, 1, 200).is_none());
        // 2× pack (S3HD0001) at a 3× composer: fallback, not a silently interpreted 2× graphic.
        let mut q = Packs::from_bytes(10, 3, &figure([9, 9, 9, 255]));
        assert!(q.find(10, 1, 200).is_none());
        // Matching factors apply, old and new format alike.
        let mut r = Packs::from_bytes(10, 3, &three);
        assert_eq!(r.find(10, 1, 200).unwrap().colour(), &[0xff03_0201]);
        let mut s = Packs::from_bytes(10, 2, &figure([9, 9, 9, 255]));
        assert_eq!(s.find(10, 1, 200).unwrap().colour(), &[0xff09_0909]);
    }

    /// A season pack of another factor does not block a matching pack without a season.
    #[test]
    fn a_mismatched_season_pack_falls_through_to_a_matching_plain_one() {
        let three = pack_factor(3, &[Graphic { offset: 200, clothes: 0, kind: 1, at: (0, 0), size: (1, 1), pixels: vec![1, 2, 3, 255] }]);
        let mut p = Packs::from_bytes_at(10, Some(Season::Winter), 3, &figure([9, 9, 9, 255])).with_pack(10, None, &three);
        assert_eq!(p.find(10, 1, 200).unwrap().colour(), &[0xff03_0201]);
    }

    /// A partial pack (AP 4K-04): the graphics it contains are used, and each graphic it does not contain falls
    /// back on its own — to the next pack of matching factor or to the game's own graphic, enlarged. A partial 3×
    /// pack therefore never pulls the pack's intact graphics back to the original, and no graphic of another
    /// factor is silently read as native.
    #[test]
    fn a_partial_pack_falls_back_per_graphic() {
        let three = pack_factor(3, &[Graphic { offset: 200, clothes: 0, kind: 1, at: (0, 0), size: (1, 1), pixels: vec![1, 2, 3, 255] }]);
        let mut p = Packs::from_bytes(10, 3, &three);
        // The contained graphic comes from the pack …
        assert_eq!(p.find(10, 1, 200).unwrap().colour(), &[0xff03_0201]);
        // … and each graphic the pack does not contain falls back (None: the game's own graphic, enlarged).
        assert!(p.find(10, 1, 201).is_none());
        assert!(p.find(10, 0, 200).is_none());
        // The same partial pack at a 2× composer counts as empty altogether (factor rule), fallback holds.
        let mut q = Packs::from_bytes(10, 2, &three);
        assert!(q.find(10, 1, 200).is_none());
    }

    #[test]
    fn season_packs_in_a_subfolder_are_found() {
        let dir = std::env::temp_dir().join(format!("s3hd-test-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        std::fs::create_dir_all(dir.join("winter")).unwrap();
        std::fs::write(dir.join("winter").join("10.s3hd"), figure([1, 2, 3, 255])).unwrap();
        // Without season graphics the folder looks empty; with them the winter pack is found.
        assert!(Packs::open(dir.clone(), 2).is_empty());
        let mut p = Packs::open_seasons(dir.clone(), Some(Season::Winter), 2);
        assert!(!p.is_empty());
        assert_eq!(p.find(10, 1, 200).unwrap().colour(), &[0xff03_0201]);
        // A season without a pack, and no pack without a season either: the game's own graphic (None here).
        p.set_season(Season::Summer);
        assert!(p.find(10, 1, 200).is_none());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_moving_graphic_has_all_its_pictures() {
        let g = |offset, kind, n: usize, v| Graphic { offset, clothes: 0, kind, at: (0, 0), size: (2, 2), pixels: vec![v; n] };
        let mut p = Packs::from_bytes(10, 2, &pack(&[g(5, 1, 16, 10), g(5, 0x41, 16, 11), g(5, 0x42, 16, 12), g(7, 0, 4, 1), g(7, 0x81, 4, 2), g(9, 1, 16, 3), g(9, 0x42, 16, 4)]));
        let all = p.moving(10, 1, 5);
        assert_eq!(all.len(), 3);
        let seen: Vec<u32> = [0, 63, 64, 128, 191, 192].iter().map(|&ms| moment(&all, ms).colour()[0] & 255).collect();
        assert_eq!(seen, [10, 10, 11, 12, 12, 10]);
        let shadows = p.moving(10, 0, 7);
        assert_eq!((shadows.len(), shadows[1].shadow(), shadows[1].span(0)), (2, &[2u8; 4][..], (0, 2)));
        // A gap ends the movement, and most graphics stand still.
        assert!(p.moving(10, 1, 9).is_empty() && p.moving(10, 1, 7).is_empty() && p.moving(10, 2, 5).is_empty());
    }
}
