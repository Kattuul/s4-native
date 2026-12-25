//! Kachelfelder des Spiels: Eckengitter (a = Bildzeile, b = Spalte), je Ecke Höhe, Helligkeit, Bodenart.
#[derive(Clone, Copy, Default)]
pub struct Ecke {
    pub h: f32,
    pub l: f32,
    pub t: u8,
}
#[derive(Clone, Default)]
pub struct Karte {
    pub kam: (i32, i32),
    pub fein: (i32, i32),
    pub e: Vec<Ecke>,
    pub nb: usize,
}
pub const NB: usize = 150;
pub const NA: usize = 130;
/// Anfang des Eckenfelds im Bildobjekt, Bytes je Spalte und je Ecke
const ANFANG: usize = 0x500;
const SPALTE: usize = 0x1860;
const ECKE: usize = 0x30;
/// So viel vom Bildobjekt liest `lies`
pub const BYTES: usize = ANFANG + NB * SPALTE;
impl Karte {
    /// `b` = Bildobjekt des Spiels ab seinem Anfang
    pub fn lies(&mut self, b: &[u8]) {
        let w = |o: usize| i32::from_le_bytes(b[o..o + 4].try_into().unwrap());
        self.kam = (w(0x24), w(0x28));
        self.fein = (w(0x1c), w(0x20));
        self.nb = (b.len() - ANFANG) / SPALTE;
        self.e.clear();
        self.e.extend(b[ANFANG..].chunks_exact(ECKE).take(NA * self.nb).map(|p| Ecke {
            h: p[0] as f32,
            l: (p[5] & 0x3f) as f32 * p[1] as f32 / 64.0,
            t: p[2],
        }));
    }
    pub fn e(&self, a: usize, b: usize) -> &Ecke {
        &self.e[a + b * NA]
    }
    /// Bildlage einer Ecke in Originalpixeln des Spielfelds (ohne die Seitenleiste)
    pub fn xy(&self, a: usize, b: usize) -> (f32, f32) {
        ((16 * (b as i32 - 3) - 8 * (a as i32 - 2) - self.fein.0) as f32, (9 * (a as i32 - 2) - self.fein.1) as f32 - self.e(a, b).h)
    }
}
