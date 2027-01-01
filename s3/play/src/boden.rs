//! Eigener Boden: dieselben Dreiecke und Höhen wie im Original, aber weiche Übergänge, geglättetes Licht, keine sichtbare Kachelung.
//!
//! Die Kacheln kommen aus einer Datei auf dem Rechner des Spielers (S3_HD_BODEN) und gehören nicht zum Programm: u32
//! Kantenlänge (128 mal Vergrößerung), u32 Anzahl (11), dann je Kachel Kante mal Kante Punkte zu vier Byte (Rot, Grün, Blau,
//! Relief). Reihenfolge: Gras, Sand, Erde, Fels, Schnee, Schlamm, Wüste, Sumpf, Lava, Weg, Wasser.
use crate::karte::*;
use crate::lang::tr;
const M: usize = 11; // gras sand erde fels schnee schlamm wueste sumpf lava weg wasser
const WUE: usize = 6;
const SU: usize = 7;
const LA: usize = 8;
const WEG: usize = 9;
const WA: usize = 10;
struct Kacheln {
    k: i32,
    s: f32,
    px: Vec<[f32; 4]>,
    mittel: [[f32; 3]; M],
    rausch: Vec<[f32; 4]>,
    /* stoff() je Bodenart, an Stelle M die Tiefe, an M+1 das Gewicht (Bach zählt nicht mit) */ st: Vec<[f32; 16]>,
}
const NR: usize = 256;
#[inline(always)]
fn glatt(t: f32, a: f32, b: f32) -> f32 {
    let t = ((t - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
impl Kacheln {
    /// `s` = Vergrößerung, für die die Kacheln gemacht sein müssen
    pub fn aus(b: &[u8], s: usize) -> Result<Kacheln, String> {
        let k = 128 * s;
        let n = k * k;
        let zahl = |o: usize| b.get(o..o + 4).map(|v| u32::from_le_bytes(v.try_into().unwrap()) as usize);
        if (zahl(0), zahl(4)) != (Some(k), Some(M)) || b.len() != 8 + M * n * 4 {
            return Err(tr!("keine {M} Kacheln mit {k} x {k} Punkten", "not {M} tiles of {k} x {k}"));
        }
        let k = k as i32;
        let px: Vec<[f32; 4]> = b[8..].chunks_exact(4).map(|p| [p[0] as f32, p[1] as f32, p[2] as f32, p[3] as f32 / 255.0]).collect();
        let mut mittel = [[0.0; 3]; M];
        for m in 0..M {
            for p in &px[m * n..(m + 1) * n] {
                for c in 0..3 {
                    mittel[m][c] += p[c] / n as f32
                }
            }
        }
        // vier unabhängige glatte Zufallsfelder, periodisch, Gitterweite 8 Punkte plus halbe Weite
        let z = |x: usize, y: usize, s: u32| {
            let mut h = (x as u32).wrapping_mul(0x9E3779B1) ^ (y as u32).wrapping_mul(0x85EBCA77) ^ s.wrapping_mul(0xC2B2AE3D);
            h ^= h >> 15;
            h = h.wrapping_mul(0x2C1B3C6D);
            h ^= h >> 12;
            h = h.wrapping_mul(0x297A2D39);
            h ^= h >> 15;
            h as f32 / u32::MAX as f32 * 2.0 - 1.0
        };
        let feld = |x: usize, y: usize, g: usize, s: u32| {
            let n = NR / g;
            let (i, j) = (x / g, y / g);
            let f = |t: usize| {
                let t = (t % g) as f32 / g as f32;
                t * t * (3.0 - 2.0 * t)
            };
            let (u, v) = (f(x), f(y));
            let q = |a: usize, b: usize| z((i + a) % n, (j + b) % n, s);
            (q(0, 0) * (1.0 - u) + q(1, 0) * u) * (1.0 - v) + (q(0, 1) * (1.0 - u) + q(1, 1) * u) * v
        };
        let mut rausch = vec![[0.0; 4]; NR * NR];
        for y in 0..NR {
            for x in 0..NR {
                for c in 0..4 {
                    let s = c as u32 * 7 + 1;
                    rausch[x + y * NR][c] = 0.62 * feld(x, y, 16, s) + 0.36 * feld(x, y, 8, s + 1) + 0.2 * feld(x, y, 4, s + 2)
                }
            }
        }
        let st = (0..=255u8)
            .map(|t| {
                let (w, z) = stoff(t);
                let voll = !bach(t) as u8 as f32;
                std::array::from_fn(|m| {
                    voll * if m < M {
                        w[m]
                    } else if m == M {
                        z
                    } else {
                        (m == M + 1) as u8 as f32
                    }
                })
            })
            .collect();
        Ok(Kacheln { k, s: s as f32, px, mittel, rausch, st })
    }
    #[inline(always)]
    fn r(&self, x: f32, y: f32) -> [f32; 4] {
        let (i, j) = (x.floor(), y.floor());
        let (u, v) = (x - i, y - j);
        let (i, j) = (i as i32 as usize, j as i32 as usize);
        const Q: usize = NR - 1;
        let p = |a: usize, b: usize| &self.rausch[(i.wrapping_add(a) & Q) + (j.wrapping_add(b) & Q) * NR];
        let (a, b, c, d) = (p(0, 0), p(1, 0), p(0, 1), p(1, 1));
        misch(a, b, c, d, u, v)
    }
    #[inline(always)]
    fn t(&self, m: usize, x: f32, y: f32) -> [f32; 4] {
        let (x, y) = (x * self.s, y * self.s);
        let (i, j) = (x.floor(), y.floor());
        let (u, v) = (x - i, y - j);
        let k = self.k;
        let (i, j) = ((i as i32).rem_euclid(k), (j as i32).rem_euclid(k));
        let (i1, j1) = (if i + 1 == k { 0 } else { i + 1 }, if j + 1 == k { 0 } else { j + 1 });
        let o = m * (k * k) as usize;
        let p = |a: i32, b: i32| &self.px[o + (a + b * k) as usize];
        let (a, b, c, d) = (p(i, j), p(i1, j), p(i, j1), p(i1, j1));
        misch(a, b, c, d, u, v)
    }
}
/// Zwischen vier Punkten, alle vier Werte auf einmal; dieselben Rechenschritte wie einzeln, also dasselbe Ergebnis
#[cfg(target_arch = "x86_64")]
#[inline(always)]
fn misch(a: &[f32; 4], b: &[f32; 4], c: &[f32; 4], d: &[f32; 4], u: f32, v: f32) -> [f32; 4] {
    use std::arch::x86_64::*;
    // SSE2 gehört zu jedem x86-64-Prozessor
    unsafe {
        let l = |p: &[f32; 4]| _mm_loadu_ps(p.as_ptr());
        let (u0, u1, v0, v1) = (_mm_set1_ps(1.0 - u), _mm_set1_ps(u), _mm_set1_ps(1.0 - v), _mm_set1_ps(v));
        let g = |p, q| _mm_add_ps(_mm_mul_ps(l(p), u0), _mm_mul_ps(l(q), u1));
        let mut o = [0.0f32; 4];
        _mm_storeu_ps(o.as_mut_ptr(), _mm_add_ps(_mm_mul_ps(g(a, b), v0), _mm_mul_ps(g(c, d), v1)));
        o
    }
}
#[cfg(not(target_arch = "x86_64"))]
#[inline(always)]
fn misch(a: &[f32; 4], b: &[f32; 4], c: &[f32; 4], d: &[f32; 4], u: f32, v: f32) -> [f32; 4] {
    std::array::from_fn(|n| (a[n] * (1.0 - u) + b[n] * u) * (1.0 - v) + (c[n] * (1.0 - u) + d[n] * u) * v)
}
/// wie f32::hypot, aber ohne Aufruf der C-Bibliothek
#[inline(always)]
fn lang(x: f32, y: f32) -> f32 {
    let (x, y) = (x as f64, y as f64);
    (x * x + y * y).sqrt() as f32
}
/// Stoffanteile je Bodenart, dazu Wassertiefe (0 flach .. 1 tief)
fn stoff(t: u8) -> ([f32; M], f32) {
    let g = |l: &[(usize, f32)]| {
        let mut w = [0.0; M];
        for &(i, v) in l {
            w[i] = v
        }
        w
    };
    match t {
        0..=7 => (g(&[(WA, 1.0)]), t as f32 / 7.0),
        0x60..=0x63 => (g(&[(WA, 1.0)]), 0.12),
        0x18 => (g(&[(0, 0.55), (2, 0.45)]), 0.0),
        0x14 => (g(&[(0, 0.7), (WUE, 0.3)]), 0.0),
        0x11 => (g(&[(0, 0.5), (3, 0.5)]), 0.0),
        0x1c => (g(&[(WEG, 1.0)]), 0.0),
        0x16 | 0x19..=0x1b => (g(&[(2, 1.0)]), 0.0),
        0x20 | 0x70 => (g(&[(3, 1.0)]), 0.0),
        0x21 => (g(&[(3, 0.85), (0, 0.15)]), 0.0),
        0x23 | 0x81 => (g(&[(4, 0.75), (3, 0.25)]), 0.0),
        0x80 => (g(&[(4, 1.0)]), 0.0),
        0x30 => (g(&[(1, 1.0)]), 0.0),
        0x40 => (g(&[(WUE, 1.0)]), 0.0),
        0x41 => (g(&[(WUE, 0.6), (0, 0.4)]), 0.0),
        0x50 | 0x51 => (g(&[(SU, 1.0)]), 0.0),
        0x15 => (g(&[(SU, 0.6), (0, 0.4)]), 0.0),
        0xa0 => (g(&[(LA, 1.0)]), 0.0),
        0x90 | 0x91 => (g(&[(5, 1.0)]), 0.0),
        0x17 => (g(&[(5, 0.5), (0, 0.5)]), 0.0),
        _ => (g(&[(0, 1.0)]), 0.0),
    }
}
/// Bodenart und Licht mit Rand ringsum (Randwerte wiederholt), Zeile für Zeile; Bit 8 = Bach, Pfad oder einzelne Sandecke
struct Feld {
    w: usize,
    nb: i32,
    t: Vec<u16>,
    l: Vec<f32>,
}
const FR: i32 = 8;
const NACHBARN: [(i32, i32); 6] = [(0, 1), (1, 0), (1, 1), (0, -1), (-1, 0), (-1, -1)];
impl Feld {
    pub fn aus(k: &Karte) -> Feld {
        let nb = k.nb as i32;
        let w = (nb + 2 * FR) as usize;
        let mut f = Feld { w, nb, t: Vec::with_capacity(w * (NA + 2 * FR as usize)), l: vec![] };
        f.l.reserve(f.t.capacity());
        let ecke = |i: i32, j: i32| k.e(i.clamp(0, NA as i32 - 1) as usize, j.clamp(0, nb - 1) as usize);
        for i in -FR..NA as i32 + FR {
            for j in -FR..nb + FR {
                let e = ecke(i, j);
                let t = e.t;
                let sonder = bach(t) || t == 0x1c || t == 0x30 && NACHBARN.iter().all(|&(ni, nj)| ecke(i + ni, j + nj).t != 0x30);
                f.t.push(t as u16 | (sonder as u16) << 8);
                f.l.push(e.l)
            }
        }
        f
    }
}
/// Ecken im Umkreis von 23 Spielpunkten um einen Bodenpunkt, mit Gewicht nach echtem Abstand (das Gitter ist schief, ein 3x3-Fenster wäre es auch).
/// Immer 6 Zeilen zu 3 Ecken ohne Verzweigung: mehr passen nicht hinein, was zu weit weg liegt, hat Gewicht 0
struct Um {
    i0: i32,
    j0: [i32; 8],
    g: [[f32; 8]; 3],
    dx: [[f32; 8]; 3],
    dy: [f32; 8],
    ort: [u32; 8],
}
#[inline(always)]
fn umkreis(f: &Feld, a: f32, b: f32) -> Um {
    const R: f32 = 23.0;
    let (x, y) = (16.0 * b - 8.0 * a, 9.0 * a);
    let r2 = R * R;
    let i0 = ((y - R) / 9.0).ceil() as i32;
    let mut u = Um { i0, j0: [0; 8], g: [[0.0; 8]; 3], dx: [[0.0; 8]; 3], dy: [0.0; 8], ort: [0; 8] };
    let mut m = [0.0f32; 8];
    let mut c = [0.0f32; 8];
    for n in 0..8 {
        let i = (i0 + n as i32) as f32;
        u.dy[n] = 9.0 * i - y;
        m[n] = x + 8.0 * i;
        c[n] = ((m[n] - R) / 16.0).ceil()
    }
    // Werte liegen immer im Kartenfenster, weit unter 2^31
    for n in 0..8 {
        u.j0[n] = unsafe { c[n].to_int_unchecked::<i32>() };
        u.ort[n] =
            ((i0 + n as i32).clamp(-FR, NA as i32 + FR - 1) + FR) as u32 * f.w as u32 + (u.j0[n].clamp(-FR, f.nb + FR - 3) + FR) as u32
    }
    for z in 0..3 {
        for n in 0..8 {
            let dx = 16.0 * (c[n] + z as f32) - m[n];
            let g = (1.0 - (dx * dx + u.dy[n] * u.dy[n]) / r2).max(0.0);
            u.dx[z][n] = dx;
            u.g[z][n] = g * g * g
        }
    }
    u
}
#[inline(always)]
fn bach(t: u8) -> bool {
    (0x60..=0x63).contains(&t)
}
/// Lage einer Bachecke gegenüber ihrem Gitterpunkt: zur Hälfte zwischen ihre Nachbarn gerückt, das nimmt dem Lauf das Zickzack des Gitters
#[inline(never)]
fn bachlage(k: &Karte, i: i32, j: i32) -> (f32, f32) {
    let t = |i: i32, j: i32| k.e(i.clamp(0, NA as i32 - 1) as usize, j.clamp(0, k.nb as i32 - 1) as usize).t;
    let (mut x, mut y, mut n) = (0, 0, 0);
    for (ni, nj) in NACHBARN {
        let t = t(i + ni, j + nj);
        if bach(t) {
            x += 16 * nj - 8 * ni;
            y += 9 * ni;
            n += 1
        } else if t < 8 {
            return (0.0, 0.0);
        }
    }
    if n < 2 {
        return (0.0, 0.0);
    }
    (0.5 * x as f32 / n as f32, 0.5 * y as f32 / n as f32)
}
#[inline(always)]
fn licht(f: &Feld, a: f32, b: f32) -> f32 {
    let u = umkreis(f, a, b);
    let (mut l, mut su) = (0.0, 0.0);
    for n in 0..6 {
        let z = &f.l[u.ort[n] as usize..][..3];
        for m in 0..3 {
            l += u.g[m][n] * z[m];
            su += u.g[m][n]
        }
    }
    l / su
}
/// Wasser an einem Punkt: wie stark es sich bewegt, im Bach dazu Weg bis zur Mündung und Abstand zur Mitte
/// Auf offenem Meer nimmt `glanz` die hellen Linien zurück und `vers` verschiebt die Lage im Wellenfeld langsam (Spielpunkte), damit sich nichts sichtbar wiederholt
#[derive(Default, Clone, Copy)]
struct Nass {
    stark: f32,
    fluss: Option<(f32, f32)>,
    glanz: f32,
    vers: (f32, f32),
}
/// Farbe eines Bodenpunkts; `a`, `b` = Lage im Eckengitter mit Bruchteil
/// `l` = geglättetes Licht, `rein` = weit und breit nur dieser Stoff
#[inline(always)]
fn punkt(k: &Karte, fe: &Feld, q: &Kacheln, a: f32, b: f32, l: f32, rein: Option<&([f32; M], f32)>, pot: &[f32]) -> ([f32; 3], Nass) {
    let (wa, wb) = (a + k.kam.1 as f32, b + k.kam.0 as f32);
    let (tx, ty) = (16.0 * wb - 8.0 * wa, 9.0 * wa);
    let hole = |i: i32, j: i32| k.e(i.clamp(0, NA as i32 - 1) as usize, j.clamp(0, k.nb as i32 - 1) as usize);
    if l < 0.5 {
        return ([0.0; 3], Nass::default());
    }
    let mut fluss = None;
    let mut ruhe = 1.0f32;
    let mut saum = 1.0f32;
    let mut korn = [0.0f32; 4];
    let mut nahe = 99.0f32;
    let mut mu = 0.0f32;
    // Rand der Stoffe verwackeln, dann Anteile
    let r1 = q.r(tx * 0.35, ty * 0.5);
    let r2 = q.r(tx * 0.045 + 31.0, ty * 0.06 + 7.0);
    let mut w = [0.0f32; M];
    let mut tief;
    let mut mulde = 1.0f32;
    if let Some(r) = rein {
        (w, tief) = *r
    } else {
        let r3 = q.r(tx * 1.3 + 90.0, ty * 1.6);
        let r4 = q.r(tx * 3.1 + 17.0, ty * 3.9 + 5.0);
        korn = r4;
        let (dx, dy) = (r1[0] * 6.5 + r3[0] * 1.6, r1[1] * 4.5 + r3[1] * 1.2);
        let da = dy / 9.0;
        let db = (dx + 8.0 * da) / 16.0;
        let (a, b) = (a + da, b + db);
        let mut ww = [0.0f32; 16];
        let (jx, jy) = (dx, dy);
        let (mut rinne, mut weg, mut loch) = (99.0f32, 99.0f32, None);
        let um = umkreis(fe, a, b);
        let mut arten = [[0u16; 3]; 6];
        let mut alle = 0;
        for n in 0..6 {
            let z: [u16; 3] = fe.t[um.ort[n] as usize..][..3].try_into().unwrap();
            arten[n] = z;
            for c in 0..3 {
                let g = um.g[c][n];
                alle |= z[c];
                let s = &q.st[(z[c] & 255) as usize];
                for m in 0..16 {
                    ww[m] += g * s[m]
                }
            }
        }
        let su = ww[M + 1];
        if alle & 256 != 0 {
            for n in 0..6 {
                for c in 0..3 {
                    if arten[n][c] & 256 == 0 || um.g[c][n] <= 0.0 {
                        continue;
                    }
                    let (i, j, dx, dy, t) = (um.i0 + n as i32, um.j0[n] + c as i32, um.dx[c][n], um.dy[n], arten[n][c] as u8);
                    if bach(t) {
                        let (ax, ay) = bachlage(k, i, j);
                        let (dx, dy) = (dx + ax, dy + ay);
                        // Bachbett: Abstand zur Verbindungslinie benachbarter Bachecken; der Untergrund kommt von den übrigen Ecken
                        for (ni, nj) in [(0, 1), (1, 0), (1, 1), (0, -1), (-1, 0), (-1, -1)] {
                            let n = hole(i + ni, j + nj).t;
                            if bach(n) || n < 8 {
                                let (bx, by) = if bach(n) { bachlage(k, i + ni, j + nj) } else { (0.0, 0.0) };
                                let (vx, vy) = ((16 * nj - 8 * ni) as f32 + bx - ax, (9 * ni) as f32 + by - ay);
                                let u = (-(dx * vx + dy * vy) / (vx * vx + vy * vy).max(1.0)).clamp(0.0, 1.0);
                                let (ox, oy) = (dx + u * vx, dy + u * vy);
                                let r = lang(ox, oy);
                                if r < rinne {
                                    rinne = r;
                                    // Lage im Bach: Weg bis zur Mündung und Abstand zur Mitte, von oben nach unten gesehen links oder rechts
                                    let p = |i: i32, j: i32| {
                                        if i < 0 || j < 0 || i >= NA as i32 || j >= k.nb as i32 {
                                            f32::NAN
                                        } else {
                                            pot[i as usize + j as usize * NA]
                                        }
                                    };
                                    let (p0, p1) = (p(i, j), p(i + ni, j + nj));
                                    let len = lang(vx, vy).max(1.0);
                                    let p1 = if n < 8 { p0 - len } else { p1 };
                                    let ab = if p1 < p0 { 1.0 } else { -1.0 };
                                    fluss = (p0.is_finite() && p1.is_finite()).then(|| (p0 + u * (p1 - p0), (ox * vy - oy * vx) / len * ab))
                                }
                            }
                        }
                        continue;
                    }
                    // einzelne Sandecke = Mulde (abgebaute Stelle)
                    if t == 0x30
                        && [(0, 1), (1, 0), (1, 1), (0, -1), (-1, 0), (-1, -1)].iter().all(|&(ni, nj)| hole(i + ni, j + nj).t != 0x30)
                    {
                        let (ox, oy) = (-dx - 0.75 * jx, -dy - 0.75 * jy);
                        let r = lang(ox / 10.0, oy / 6.6);
                        if r < 1.3 {
                            loch = Some((r, 0.45 * ox / 10.0 + 0.89 * oy / 6.6))
                        }
                    }
                    if t == 0x1c {
                        weg = weg.min(lang(dx, dy) + 1.0);
                        for (ni, nj) in [(0, 1), (1, 0), (1, 1), (0, -1), (-1, 0), (-1, -1)] {
                            if hole(i + ni, j + nj).t == 0x1c {
                                let (vx, vy) = ((16 * nj - 8 * ni) as f32, (9 * ni) as f32);
                                let u = (-(dx * vx + dy * vy) / (vx * vx + vy * vy)).clamp(0.0, 1.0);
                                weg = weg.min(lang(dx + u * vx, dy + u * vy))
                            }
                        }
                    }
                }
            }
        }
        w.copy_from_slice(&ww[..M]);
        tief = ww[M];
        if su > 0.0 {
            for m in 0..M {
                w[m] /= su
            }
            tief /= su
        } else {
            w[0] = 1.0
        }
        if weg < 14.0 {
            let rd = weg - 4.4 - 1.1 * r1[3] - 1.3 * r3[0] - 1.5 * r4[0];
            let frei = 1.0 - w[WA];
            let alt = w[WEG];
            let n = (0.5 - rd * 0.55).clamp(0.0, 1.0).max(glatt(alt + 0.10 * r3[0] + 0.08 * r4[0], 0.52, 0.66)) * frei;
            w[WEG] = 0.0;
            let rest: f32 = w[..WA].iter().sum();
            // was die Ecken als Weg zählen und die Linie nicht deckt, wird wieder der Boden daneben
            if rest > 1e-3 {
                let f = (frei - n) / rest;
                for m in 0..WEG {
                    w[m] *= f
                }
            } else {
                w[0] = frei - n
            }
            // ganze Flächen (Bauplätze) bleiben Erde, nur schmale Pfade bekommen den Trittstoff
            let fl = glatt(alt, 0.62, 0.85);
            w[WEG] = n * (1.0 - fl);
            w[2] += n * fl;
            saum = 1.0 - 0.30 * (1.0 - glatt((rd - 0.5).abs(), 0.2, 1.3)) * glatt(r3[1] + 0.6 * r4[1], -0.35, 0.25) * frei;
        }
        if let Some((r, oy)) = loch {
            mu = 1.0;
            let n = (1.0 - glatt(r + 0.30 * r3[2] + 0.16 * r1[3] + 0.42 * r4[1] + 0.22 * r4[2], 0.50, 1.02)) * (1.0 - w[WA]);
            for m in 0..WA {
                w[m] *= 1.0 - n
            }
            w[WA] *= 1.0 - n;
            w[1] += 0.3 * n;
            w[2] += 0.7 * n;
            mulde = 1.0 - n * (0.12 + 0.30 * glatt(-oy - 0.15 * r1[2] - 0.20 * r3[1], -0.15, 0.60))
                + 0.10 * (n * (1.0 - n) * 4.0) * glatt(oy, 0.3, 0.8);
        }
        // Abstand zum Wasser braucht nur der Sand; Wurzel erst am Schluss, das ändert den Wert nicht
        if w[1] > 0.0 {
            let mut d = 1e9f64;
            for n in 0..6 {
                for c in 0..3 {
                    if arten[n][c] < 8 && um.g[c][n] > 0.0 {
                        let (x, y) = (um.dx[c][n] as f64, um.dy[n] as f64);
                        d = d.min(x * x + y * y)
                    }
                }
            }
            if d < 1e9 {
                nahe = d.sqrt() as f32
            }
        }
        if rinne < 14.0 {
            let n = (0.5 - (rinne - 2.9 - r1[2]) * 0.080).clamp(0.0, 1.0);
            let naht = glatt((n - w[WA]).abs(), 0.0, 0.25);
            ruhe = naht;
            if n <= w[WA] {
                fluss = None
            }
            if n > w[WA] {
                let f = (1.0 - n) / (1.0 - w[WA]).max(1e-3);
                if w[WA] > 0.999 {
                    w[0] = 1.0 - n
                }
                for m in 0..WA {
                    w[m] *= f
                }
                tief = tief.max(0.2 * n);
                w[WA] = n
            }
        } else {
            fluss = None
        }
    }
    // Versatzlage gegen Wiederholung
    let ms = glatt(r2[0] + 0.35 * r1[2], -0.18, 0.18);
    let nass = w[WA];
    let zack = nass + if nass > 0.02 && nass < 0.98 { 0.085 * korn[2] + 0.05 * korn[3] } else { 0.0 };
    let mut c = [0.0f32; 3];
    let alpha = glatt(zack, 0.41, 0.48);
    if nass > 0.2 && alpha < 1.0 {
        let u = (0.50f32 + 0.5 * r1[3]).clamp(0.0, 0.8) * glatt(zack + 0.10 * r1[2], 0.29, 0.40) * (w[0] + w[WEG]);
        let v = w[0] + w[WEG];
        if v > 0.0 {
            w[0] -= u * w[0] / v;
            w[WEG] += u - u * w[WEG] / v;
            saum *= 1.0 - 0.38 * u
        }
    }
    let land = 1.0 - nass;
    if alpha < 1.0 && land > 0.0 {
        let mut p = [([0.0f32; 4], 0.0f32); M];
        let mut top = 0.0f32;
        for m in 0..WA {
            if w[m] > 0.004 {
                let mut e = if ms < 1.0 { q.t(m, tx, ty) } else { [0.0; 4] };
                if ms > 0.0 {
                    let f = q.t(m, tx + 53.0, ty + 71.0);
                    for n in 0..4 {
                        e[n] = e[n] * (1.0 - ms) + f[n] * ms
                    }
                }
                // Wüste: Fläche golden, Randform wie beim Sand (dessen Relief), damit Krümel und Grasinseln gleich fallen
                let re = if m == WUE && w[m] < 0.996 * land {
                    let mut z = if ms < 1.0 { q.t(1, tx, ty)[3] } else { 0.0 };
                    if ms > 0.0 {
                        z = z * (1.0 - ms) + q.t(1, tx + 53.0, ty + 71.0)[3] * ms
                    }
                    z
                } else {
                    e[3]
                };
                let mut h = w[m] / land + 0.55 * (re - 0.5) * (1.0 - w[m] / land).min(1.0);
                if m == 3 {
                    // Geröll am Felsrand, nicht im Schnee
                    let a = w[m] / land;
                    h += 0.55
                        * glatt(korn[2] + 0.35 * r1[1], 0.22, 0.50)
                        * glatt(a, 0.04, 0.22)
                        * (1.0 - a)
                        * (1.0 - glatt(w[4] / land, 0.0, 0.12));
                    h += (0.55 * korn[0] + 0.45 * r1[2] + 0.35 * korn[3]) * glatt(w[m] / land, 0.03, 0.25) * (1.0 - w[m] / land)
                }
                // Sandkante ausgefranst; am Wasser feine Rillen den Hang hinab statt glatter Wölbung
                if m == 1 {
                    h += (0.50 * korn[0] + 0.45 * r1[2]) * glatt(w[m] / land, 0.03, 0.25) * (1.0 - w[m] / land);
                    let u = 1.0 - glatt(nahe, 13.0, 23.0);
                    if u > 0.0 {
                        let ri = q.r(tx * 2.4 + 0.5 * ty, ty * 0.55 + 11.0);
                        let v = 1.0 + u * (0.10 * ri[0] + 0.05 * korn[1]);
                        for n in 0..3 {
                            e[n] *= v
                        }
                    }
                }
                if m == WUE {
                    h += (0.50 * korn[0] + 0.45 * r1[2]) * glatt(w[m] / land, 0.03, 0.25) * (1.0 - w[m] / land)
                }
                if m == SU || m == LA || m == 5 {
                    h += (0.50 * korn[0] + 0.40 * r1[2] + 0.25 * korn[3]) * glatt(w[m] / land, 0.03, 0.25) * (1.0 - w[m] / land)
                }
                p[m] = (e, h);
                top = top.max(h);
            }
        }
        let breit = if w[3] > 0.02 || w[WEG] > 0.02 || w[1] > 0.02 || w[WUE] + w[SU] + w[LA] + w[5] > 0.02 { 0.07 } else { 0.15 };
        let mut su = 0.0;
        for m in 0..WA {
            if w[m] > 0.004 {
                let g = (p[m].1 - top + breit).max(0.0);
                su += g;
                for n in 0..3 {
                    c[n] += g * p[m].0[n]
                }
            }
        }
        // großflächige Tönung: Helligkeit und ein Hauch trocken/satt, auf Gras am stärksten
        let gr = w[0] / land;
        let he = 1.0 + (0.05 + 0.05 * gr) * r2[1] + 0.03 * r1[3];
        let to = 0.09 * gr * r2[2];
        // dünner, gebrochener brauner Rand, wo Sand an Gras stößt
        let kante = if w[1] > 0.02 && w[0] > 0.02 {
            (0.34 - 0.24 * mu) * (1.0 - glatt((p[1].1 - p[0].1 - 0.10).abs(), 0.05, 0.32)) * glatt(r1[1] + 0.5 * korn[2], -0.45, 0.25)
        } else {
            0.0
        };
        saum *= 1.0 - kante;
        // derselbe Rand an der Wüste, erdig statt nur dunkler Gold
        let ka = |m: usize| {
            if w[m] > 0.02 && w[0] > 0.02 {
                (1.0 - glatt((p[m].1 - p[0].1 - 0.10).abs(), 0.05, 0.32)) * glatt(r1[1] + 0.5 * korn[2], -0.45, 0.25)
            } else {
                0.0
            }
        };
        let kw = ka(WUE);
        if kw > 0.0 {
            for n in 0..3 {
                c[n] *= 1.0 - kw * [0.40, 0.42, 0.34][n]
            }
        }
        // Sumpf, Lava und Schlamm mit erdigem, ungleich breitem Saum
        {
            for (m, t) in [(SU, [44.0f32, 40.0, 20.0]), (LA, [52.0, 34.0, 20.0]), (5, [66.0, 50.0, 24.0])] {
                if w[m] > 0.02 && w[0] > 0.02 {
                    let d = p[m].1 - p[0].1 + 0.35 * korn[1];
                    let k = (1.0 - glatt((d - 0.12).abs(), 0.10, 0.62 + 0.45 * r1[2]))
                        * glatt(r1[1] + 0.7 * korn[2] + 0.4 * r2[3], -0.55, 0.20)
                        * 0.80;
                    for n in 0..3 {
                        c[n] += (t[n] * (1.0 + 0.35 * korn[3]) * su - c[n]) * k
                    }
                }
            }
        }
        let feucht = (1.0 - 0.20 * glatt(zack, 0.30, 0.42)) * saum;
        let f = [he * (1.0 + to), he, he * (1.0 - 0.5 * to)];
        for n in 0..3 {
            c[n] *= f[n] * feucht * mulde / su
        }
    }
    if alpha > 0.0 {
        // flache Fläche mit feinen waagerechten Strichen, kein weicher Verlauf zum Rand
        let e = q.t(WA, tx, ty);
        let g = e[1] / q.mittel[WA][1];
        let st = q.r(tx * 1.1 + 3.0, ty * 4.2 + 60.0);
        const FL: [f32; 3] = [56.0, 116.0, 142.0];
        const MI: [f32; 3] = [43.0, 97.0, 131.0];
        const TI: [f32; 3] = [27.0, 68.0, 106.0];
        let t = (tief / nass.max(0.05)).clamp(0.0, 1.0);
        // im Flachen scheint der Grund in unregelmäßigen Flecken durch
        let grund = 0.11 * (1.0 - t) * (r2[3] + 0.6 * r1[2]);
        let t = (t - grund).clamp(0.0, 1.0);
        let g = 1.0 + (g - 1.0) * 0.25 + 0.085 * st[0] + 0.05 * st[1] + 0.35 * grund;
        for n in 0..3 {
            let x = if t < 0.4 { FL[n] + (MI[n] - FL[n]) * t / 0.4 } else { MI[n] + (TI[n] - MI[n]) * (t - 0.4) / 0.6 };
            let x = x * g;
            c[n] = c[n] * (1.0 - alpha) + x * alpha
        }
        // einzelne helle Tupfen an der Kante statt eines Schaumstreifens
        let schaum = glatt(zack, 0.44, 0.48) * (1.0 - glatt(zack, 0.50, 0.55)) * glatt(korn[1] + 0.5 * r1[3], 0.12, 0.42) * 0.5;
        for n in 0..3 {
            c[n] += ([170.0, 205.0, 215.0][n] - c[n]) * schaum
        }
    }
    // Meer: Stärke und Glanz in unregelmäßigen Feldern; der Versatz gilt bis ans Ufer, sonst lägen Ringe um die Küste
    let meer = if fluss.is_none() && nass > 0.3 { glatt(tief / nass, 0.30, 0.60) } else { 0.0 };
    let see = if fluss.is_none() && nass > 0.3 {
        let u = q.r(tx * 0.021 + 77.0, ty * 0.027 + 41.0);
        let v = q.r(tx * 0.085 + 13.0, ty * 0.17 + 29.0);
        let f = glatt(v[0] + 0.7 * u[2], -0.15, 0.75);
        (1.0 - meer * (0.50 - 0.25 * f), 1.0 - meer * (0.95 - 0.60 * f), (u[0] * 110.0, u[1] * 80.0))
    } else {
        (1.0, 1.0, (0.0, 0.0))
    };
    let f = |r: f32| if l <= 64.0 { l / 64.0 } else { 1.0 + (l - 64.0) / 64.0 * r };
    (
        [c[0] * f(0.8), c[1] * f(0.66), c[2] * f(0.6)],
        Nass { stark: glatt(zack, 0.46, 0.60) * ruhe * (l / 64.0).min(1.0) * see.0, fluss, glanz: see.1, vers: see.2 },
    )
}
/// Zeichnet vom Stück `g` des Bodens den Teil `c` in `s`-facher Größe, nur jeden `st`-ten Punkt je Richtung (dann ist `g` die Größe des groben Gitters); `x` = Lage im Spielfeld (Ausgabepunkte, auch negativ), `aus` = Punkte zeilenweise
fn stueck(
    k: &Karte,
    fe: &Feld,
    q: &Kacheln,
    s: usize,
    x: (i32, i32),
    g: (usize, usize),
    c: Recht,
    aus: &mut [u32],
    pot: &[f32],
    u: (i32, i32),
    nass: &mut Vec<u32>,
    st: i32,
) {
    // derselbe Quelltext zweimal übersetzt; ohne FMA, damit beide Wege auf den Punkt gleich bleiben
    #[cfg(target_arch = "x86_64")]
    if is_x86_feature_detected!("avx2") {
        return unsafe { stueck_avx2(k, fe, q, s, x, g, c, aus, pot, u, nass, st) };
    }
    stueck_(k, fe, q, s, x, g, c, aus, pot, u, nass, st)
}
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn stueck_avx2(
    k: &Karte,
    fe: &Feld,
    q: &Kacheln,
    s: usize,
    x: (i32, i32),
    g: (usize, usize),
    c: Recht,
    aus: &mut [u32],
    pot: &[f32],
    u: (i32, i32),
    nass: &mut Vec<u32>,
    st: i32,
) {
    // zwei Übersetzungen, damit der Schritt 1 nichts kostet
    if st == 1 { stueck_(k, fe, q, s, x, g, c, aus, pot, u, nass, 1) } else { stueck_(k, fe, q, s, x, g, c, aus, pot, u, nass, st) }
}
#[inline(always)]
fn stueck_(
    k: &Karte,
    fe: &Feld,
    q: &Kacheln,
    s: usize,
    (ox, oy): (i32, i32),
    (w, h): (usize, usize),
    c: Recht,
    aus: &mut [u32],
    pot: &[f32],
    (wx, wy): (i32, i32),
    nass: &mut Vec<u32>,
    weite: i32,
) {
    let sf = s as f32;
    let (x0, y0, x1, y1) = (ox + c[0], oy + c[1], ox + c[2], oy + c[3]);
    let si = s as i32;
    for y in (c[1] / weite) as usize..((c[3] - 1) / weite + 1) as usize {
        let (von, bis) = ((c[0] / weite) as usize, ((c[2] - 1) / weite + 1) as usize);
        aus[y * w..][von..bis].fill(0xff00_0000);
        if !nass.is_empty() {
            nass[y * w..][von..bis].fill(0)
        }
    }
    // erster Punkt ab `v`, der auf dem Gitter liegt
    let ab = |v: i32, o: i32| v + (o - v).rem_euclid(weite);
    let a0 = ((y0.div_euclid(si) + k.fein.1).div_euclid(9) + 1).clamp(1, NA as i32 - 1);
    let a1 = ((y1 / si + 256 + k.fein.1).div_euclid(9) + 3).clamp(1, NA as i32 - 1);
    for ar in a0..a1 {
        let vb = |x: i32| (x.div_euclid(si) + k.fein.0 + 8 * (ar - 2)).div_euclid(16) + 3;
        for b in (vb(x0) - 1).max(1)..(vb(x1) + 3).min(k.nb as i32 - 1) {
            let (ar, b) = (ar as usize, b as usize);
            let mut rein = None;
            for form in 0..2 {
                let v = if form == 0 { [(ar, b), (ar + 1, b), (ar + 1, b + 1)] } else { [(ar, b), (ar, b + 1), (ar + 1, b + 1)] };
                let p = v.map(|(a, b)| {
                    let (x, y) = k.xy(a, b);
                    (x * sf, y * sf)
                });
                let (l, r) = (p.iter().map(|q| q.0).fold(1e9, f32::min), p.iter().map(|q| q.0).fold(-1e9, f32::max));
                let (o, u) = (p.iter().map(|q| q.1).fold(1e9, f32::min), p.iter().map(|q| q.1).fold(-1e9, f32::max));
                if r < x0 as f32 || u < y0 as f32 || l >= x1 as f32 || o >= y1 as f32 {
                    continue;
                }
                let d = (p[1].0 - p[0].0) * (p[2].1 - p[0].1) - (p[2].0 - p[0].0) * (p[1].1 - p[0].1);
                if d == 0.0 {
                    continue;
                }
                // Licht an Ecken und Kantenmitten, dazwischen quadratisch: stetig über die Dreiecke hinweg
                let f = v.map(|(a, b)| (a as f32, b as f32));
                let n = [licht(fe, f[0].0, f[0].1), licht(fe, f[1].0, f[1].1), licht(fe, f[2].0, f[2].1)];
                let m = [(0, 1), (1, 2), (2, 0)].map(|(i, j)| licht(fe, (f[i].0 + f[j].0) / 2.0, (f[i].1 + f[j].1) / 2.0));
                if n.iter().chain(&m).all(|&l| l < 0.5) {
                    continue;
                }
                let rein = *rein.get_or_insert_with(|| {
                    let t = k.e(ar, b).t;
                    let mut gleich = !bach(t) && t != 0x1c;
                    for i in ar.saturating_sub(4)..(ar + 6).min(NA) {
                        for j in b.saturating_sub(5)..(b + 7).min(k.nb) {
                            gleich &= k.e(i, j).t == t
                        }
                    }
                    gleich.then(|| stoff(t))
                });
                for y in (ab((o as i32).max(y0), oy)..=(u as i32).min(y1 - 1)).step_by(weite as usize) {
                    let zeile = &mut aus[((y - oy) / weite) as usize * w..][..w];
                    for x in (ab((l as i32).max(x0), ox)..=(r as i32).min(x1 - 1)).step_by(weite as usize) {
                        let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                        let g1 = ((px - p[0].0) * (p[2].1 - p[0].1) - (p[2].0 - p[0].0) * (py - p[0].1)) / d;
                        let g2 = ((p[1].0 - p[0].0) * (py - p[0].1) - (px - p[0].0) * (p[1].1 - p[0].1)) / d;
                        if g1 < 0.0 || g2 < 0.0 || g1 + g2 > 1.0 {
                            continue;
                        }
                        let g0 = 1.0 - g1 - g2;
                        let li = n[0] * g0 * (2.0 * g0 - 1.0)
                            + n[1] * g1 * (2.0 * g1 - 1.0)
                            + n[2] * g2 * (2.0 * g2 - 1.0)
                            + 4.0 * (m[0] * g0 * g1 + m[1] * g1 * g2 + m[2] * g2 * g0);
                        let a = ar as f32 + g1 * (v[1].0 - ar) as f32 + g2;
                        let bb = b as f32 + g1 * (v[1].1 - b) as f32 + g2;
                        let (c, n) = punkt(k, fe, q, a, bb, li, rein.as_ref(), pot);
                        let c = c.map(|c| c.clamp(0.0, 255.0) as u32);
                        let st = (n.stark * 255.0) as u32;
                        if st > 3 {
                            if nass.is_empty() {
                                nass.resize(w * h, 0)
                            }
                            let ort = match n.fluss {
                                Some((weg, quer)) => {
                                    let f = |v: f32| (v * sf).floor() as i32 as usize & (WN - 1);
                                    WN * WN + f(quer) * WN + f(weg)
                                }
                                None => {
                                    let (u, v) = ((n.vers.0 * sf) as i32, (n.vers.1 * sf) as i32);
                                    ((y + wy + v) as usize & (WN - 1)) * WN + ((x + wx + u) as usize & (WN - 1))
                                }
                            } | ((n.glanz * 31.0) as usize) << 19;
                            nass[((x - ox) / weite) as usize + ((y - oy) / weite) as usize * w] = st << 24 | ort as u32
                        }
                        zeile[((x - ox) / weite) as usize] = c[0] | c[1] << 8 | c[2] << 16 | 0xff00_0000;
                    }
                }
            }
        }
    }
}
/// Füllt den Teil `c` eines Stücks aus dem groben Gitter: Farbe dazwischen linear, Wasser vom nächsten Gitterpunkt
fn strecke(gitter: &[u32], gn: &[u32], c: Recht, aus: &mut [u32], nass: &mut Vec<u32>) {
    if !gn.is_empty() && nass.is_empty() {
        nass.resize(TW * TH, 0)
    }
    let g = GROB as u32;
    for y in c[1] as usize..c[3] as usize {
        let (j, v) = (y / GROB, (y % GROB) as u32);
        // erst senkrecht, je zwei Farbkanäle zugleich; Summe der Gewichte GROB²
        let spalte = |i: usize| {
            let (a, b) = (gitter[i + j * GW], gitter[i + (j + 1) * GW]);
            ((a & 0xff00ff) * (g - v) + (b & 0xff00ff) * v, (a >> 8 & 0xff) * (g - v) + (b >> 8 & 0xff) * v)
        };
        for x in c[0] as usize..c[2] as usize {
            let (i, u) = (x / GROB, (x % GROB) as u32);
            let (p, q) = (spalte(i), spalte(i + 1));
            let t = 2 * GROB.ilog2();
            let rb = (p.0 * (g - u) + q.0 * u) >> t & 0xff00ff;
            let gr = (p.1 * (g - u) + q.1 * u) >> t & 0xff;
            aus[x + y * TW] = rb | gr << 8 | 0xff00_0000;
        }
        if nass.is_empty() {
            continue;
        }
        for x in c[0] as usize..c[2] as usize {
            let m = gn.get(x / GROB + j * GW).copied().unwrap_or(0);
            // stehendes Wasser läuft nach Weltlage weiter; im Bach gilt der Weg des Gitterpunkts
            nass[x + y * TW] = if m == 0 || m & (WN * WN) as u32 != 0 {
                m
            } else {
                let n = WN as u32 - 1;
                let (sx, sy) = ((m & n) + (x % GROB) as u32, (m / WN as u32 & n) + v);
                m & !((WN * WN) as u32 - 1) | (sy & n) * WN as u32 | sx & n
            }
        }
    }
}
/// Abstand der Punkte beim Vorzeichnen; teilt `TW` und `TH`
const GROB: usize = 4;
const GW: usize = TW / GROB + 1;
const GH: usize = TH / GROB + 1;
/// So viele Punkte je Bild entstehen bei bewegter Karte sofort scharf. Fehlt mehr, wird alles Fehlende erst grob gezeichnet und nachgezogen.
const SCHARF: i32 = 60_000;
/// So viele Punkte je Bild zieht das Spiel höchstens nach; mehr kostet in großen Siedlungen die Bildrate
const NACH: i32 = 40_000;
const TW: usize = 64;
const TH: usize = 48;
/// So viele Stücke ringsum bleiben gespeichert, für den Weg zurück; so viele Stücke je Bild holen wartende Lichtschritte nach
const RAND: i32 = 2;
/// So weit (Spielpunkte) wirkt eine Ecke auf den Boden ringsum
const WX: i32 = 40;
const WY: i32 = 36;
const VORRAT: usize = 12;
/// Links, oben, rechts, unten in Punkten eines Stücks; rechts und unten ausschließlich
type Recht = [i32; 4];
const LEER: Recht = [0; 4];
fn flaeche(r: Recht) -> i32 {
    (r[2] - r[0]).max(0) * (r[3] - r[1]).max(0)
}
/// Was von `g` ohne `r` als größtes Rechteck bleibt
fn ohne(g: Recht, r: Recht) -> Recht {
    if r[0] >= g[2] || r[1] >= g[3] || r[2] <= g[0] || r[3] <= g[1] {
        return g;
    }
    let teile = [[g[0], g[1], r[0], g[3]], [r[2], g[1], g[2], g[3]], [g[0], g[1], g[2], r[1]], [g[0], r[3], g[2], g[3]]];
    teile.into_iter().filter(|&t| flaeche(t) > 0 && t[0] < t[2]).max_by_key(|&t| flaeche(t)).unwrap_or(LEER)
}
fn schnitt(a: Recht, b: Recht) -> Recht {
    let r = [a[0].max(b[0]), a[1].max(b[1]), a[2].min(b[2]), a[3].min(b[3])];
    if r[0] < r[2] && r[1] < r[3] { r } else { LEER }
}
/// Was `n` über das darin liegende `g` hinaus hat
fn streifen(n: Recht, g: Recht) -> Vec<Recht> {
    if flaeche(g) == 0 {
        return vec![n];
    }
    let t = [[n[0], n[1], n[2], g[1]], [n[0], g[3], n[2], n[3]], [n[0], g[1], g[0], g[3]], [g[2], g[1], n[2], g[3]]];
    t.into_iter().filter(|&t| t[0] < t[2] && t[1] < t[3]).collect()
}
/// Kleinstes Rechteck um beide
fn huelle(a: Recht, b: Recht) -> Recht {
    if flaeche(a) == 0 {
        return b;
    }
    [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]
}
/// Der gezeichnete Boden, in Weltlage umlaufend gespeichert: beim Scrollen und bei Änderungen entstehen nur die betroffenen Stücke neu.
pub struct Boden {
    q: Kacheln,
    s: usize,
    nx: usize,
    ny: usize,
    wer: Vec<Option<(i32, i32)>>,
    /// Teil jedes Stücks, der gezeichnet ist und gilt
    gut: Vec<Recht>,
    /// Teil von `gut`, der nicht nur grob vorgezeichnet ist
    fein: Vec<Recht>,
    /// Im Sichtbaren ist noch etwas grob
    offen: bool,
    bild: Vec<Vec<u32>>,
    alt: Option<Karte>,
    ur: (i32, i32),
    alter: Vec<u32>,
    takt: u32,
    pot: Vec<f32>,
    wege: std::collections::HashMap<(i32, i32), f32>,
    nass: Vec<Vec<u32>>,
    wellen: Wellen,
}
impl Boden {
    pub fn neu(kacheln: &[u8], s: usize) -> Result<Boden, String> {
        Ok(Boden {
            q: Kacheln::aus(kacheln, s)?,
            s,
            nx: 0,
            ny: 0,
            wer: vec![],
            gut: vec![],
            fein: vec![],
            offen: false,
            bild: vec![],
            alt: None,
            ur: (0, 0),
            alter: vec![],
            takt: 0,
            pot: vec![],
            wege: Default::default(),
            nass: vec![],
            wellen: Wellen::neu(),
        })
    }
    /// `w`, `h` = Spielfeld in Ausgabepunkten
    pub fn stelle(&mut self, k: &Karte, w: usize, h: usize, threads: usize) {
        let (nx, ny) = (w / TW + 2 + 2 * RAND as usize, h / TH + 2 + 2 * RAND as usize);
        let s = self.s as i32;
        if (nx, ny) != (self.nx, self.ny) {
            (self.nx, self.ny) = (nx, ny);
            self.wer = vec![None; nx * ny];
            self.gut = vec![LEER; nx * ny];
            self.fein = vec![LEER; nx * ny];
            self.alter = vec![0; nx * ny];
            self.nass = vec![vec![]; nx * ny];
            self.bild = (0..nx * ny).map(|_| vec![0; TW * TH]).collect();
            self.alt = None
        }
        // Welt: x = 16*Spalte - 8*Zeile, y = 9*Zeile - Höhe
        self.ur = (s * (16 * (k.kam.0 + 3) - 8 * (k.kam.1 + 2) + k.fein.0), s * (9 * (k.kam.1 + 2) + k.fein.1));
        self.takt += 1;
        let mut alles = self.alt.is_none();
        let mut regt = false;
        let bewegt = self.alt.as_ref().is_some_and(|v| (v.kam, v.fein) != (k.kam, k.fein));
        if let Some(v) = &self.alt {
            let (da, db) = (k.kam.1 - v.kam.1, k.kam.0 - v.kam.0);
            let mut anders = vec![];
            regt = (da, db) != (0, 0);
            for b in 0..k.nb {
                for a in 0..NA {
                    let (i, j) = (a as i32 + da, b as i32 + db);
                    let gleich = i >= 0 && j >= 0 && i < NA as i32 && j < v.nb as i32 && {
                        let (x, y) = (k.e(a, b), v.e(i as usize, j as usize));
                        x.h == y.h && x.t == y.t && x.l == y.l
                    };
                    if !gleich {
                        // ein kleiner Lichtschritt (Nebelrand blendet auf) darf ein paar Bilder warten
                        let klein = i >= 0 && j >= 0 && i < NA as i32 && j < v.nb as i32 && {
                            let (x, y) = (k.e(a, b), v.e(i as usize, j as usize));
                            x.h == y.h && x.t == y.t && (x.l - y.l).abs() < 4.0
                        };
                        anders.push((a as i32, b as i32, klein))
                    }
                }
            }
            regt |= !anders.is_empty();
            if anders.len() > 12000 {
                alles = true
            } else {
                // Änderungen weiter draußen werden übergangen. Was dort noch gespeichert ist, gilt deshalb nicht mehr
                let (rx, ry) = (RAND * TW as i32, RAND * TH as i32);
                let feld = [self.ur.0 - rx - TW as i32, self.ur.1 - ry - TH as i32, self.ur.0 + w as i32 + rx + TW as i32, self.ur.1 + h as i32 + ry + TH as i32];
                for o in &mut self.wer {
                    *o = o.filter(|&(x, y)| {
                        let (x, y) = (x * TW as i32, y * TH as i32);
                        x >= feld[0] && y >= feld[1] && x + TW as i32 <= feld[2] && y + TH as i32 <= feld[3]
                    })
                }
                for (a, b, klein) in anders {
                    let (x, y) = (16 * (b + k.kam.0) - 8 * (a + k.kam.1), 9 * (a + k.kam.1));
                    let (x0, x1) = (s * (x - WX), s * (x + WX));
                    if x1 <= feld[0] || x0 >= feld[2] || s * (y + WY) <= feld[1] || s * (y - WY - 255) >= feld[3] {
                        continue;
                    }
                    let (mut lo, mut hi) = (255.0f32, 0.0f32);
                    for j in b - 5..=b + 5 {
                        for i in a - 5..=a + 5 {
                            for (k, i, j) in [(k, i, j), (v, i + da, j + db)] {
                                if i >= 0 && j >= 0 && i < NA as i32 && j < k.nb as i32 {
                                    let h = k.e(i as usize, j as usize).h;
                                    lo = lo.min(h);
                                    hi = hi.max(h)
                                }
                            }
                        }
                    }
                    let (y0, y1) = (s * (y - WY - hi as i32), s * (y + WY - lo as i32));
                    for ty in y0.div_euclid(TH as i32)..=y1.div_euclid(TH as i32) {
                        for tx in x0.div_euclid(TW as i32)..=x1.div_euclid(TW as i32) {
                            let o = ort(tx, ty, nx, ny);
                            if self.wer[o] == Some((tx, ty)) {
                                let (lx, ly) = (tx * TW as i32, ty * TH as i32);
                                let rest = ohne(self.gut[o], [x0 - lx, y0 - ly, x1 - lx, y1 - ly]);
                                if rest == self.gut[o] {
                                    continue;
                                }
                                if !klein {
                                    self.gut[o] = rest;
                                    self.fein[o] = schnitt(self.fein[o], rest)
                                } else if self.alter[o] == 0 {
                                    self.alter[o] = self.takt
                                }
                            }
                        }
                    }
                }
            }
        }
        if alles {
            self.wer.fill(None);
            self.wege.clear()
        }
        if alles || regt {
            self.pot = wege(k, &mut self.wege)
        }
        let (ux, uy) = self.ur;
        // erst das Sichtbare, und davon nur, was noch fehlt: beim Scrollen ein schmaler Streifen am Rand
        let (l, r, o, u) = (
            ux.div_euclid(TW as i32),
            (ux + w as i32 - 1).div_euclid(TW as i32),
            uy.div_euclid(TH as i32),
            (uy + h as i32 - 1).div_euclid(TH as i32),
        );
        // (Stück, Lage, bisher gültig, künftig gültig)
        let mut fehlt: Vec<(usize, Recht, Recht)> = vec![];
        let mut sicht = vec![];
        let mut punkte = 0;
        let mut wartet: Vec<(u32, usize)> = vec![];
        for ty in o..=u {
            for tx in l..=r {
                let i = ort(tx, ty, nx, ny);
                let (lx, ly) = (tx * TW as i32, ty * TH as i32);
                let soll = [(ux - lx).max(0), (uy - ly).max(0), (ux + w as i32 - lx).min(TW as i32), (uy + h as i32 - ly).min(TH as i32)];
                if self.wer[i] != Some((tx, ty)) {
                    self.wer[i] = Some((tx, ty));
                    self.gut[i] = LEER;
                    self.fein[i] = LEER;
                    self.alter[i] = 0
                }
                sicht.push(i);
                let g = self.gut[i];
                let n = huelle(g, soll);
                if n != g {
                    if flaeche(g) == 0 {
                        self.alter[i] = 0
                    }
                    punkte += flaeche(n) - flaeche(g);
                    fehlt.push((i, g, n));
                }
                if self.alter[i] != 0 {
                    wartet.push((self.alter[i], i))
                }
            }
        }
        // Zu viel für ein Bild: erst grob. Nur bei bewegter Karte, sonst würde Scharfes unter dem Zeiger kurz weich
        let grob = bewegt && punkte > SCHARF;
        let mut teile: Vec<Vec<(Recht, bool)>> = vec![vec![]; nx * ny];
        for &(i, g, n) in &fehlt {
            teile[i].extend(streifen(n, g).into_iter().map(|t| (t, grob)));
            self.gut[i] = n;
            if !grob && self.fein[i] == g {
                self.fein[i] = n
            }
        }
        let mut platz = NACH - if grob { punkte / GROB as i32 } else { punkte };
        // dann Grobes scharf nachziehen, die Bildmitte zuerst
        self.offen = false;
        let mitte = (ux + w as i32 / 2, uy + h as i32 / 2);
        let mut weich: Vec<(i32, usize)> = vec![];
        for &i in &sicht {
            if self.fein[i] != self.gut[i] {
                let (tx, ty) = self.wer[i].unwrap();
                let (x, y) = (tx * TW as i32 + TW as i32 / 2 - mitte.0, ty * TH as i32 + TH as i32 / 2 - mitte.1);
                weich.push((x * x + y * y, i))
            }
        }
        weich.sort_unstable();
        for (_, i) in weich {
            if platz <= 0 || (grob && !teile[i].is_empty()) {
                self.offen = true;
                continue;
            }
            platz -= flaeche(self.gut[i]) - flaeche(self.fein[i]);
            teile[i] = streifen(self.gut[i], self.fein[i]).into_iter().map(|t| (t, false)).collect();
            self.fein[i] = self.gut[i]
        }
        // dann je Bild wenige ganze Stücke, die auf einen kleinen Lichtschritt warten. Voraus entsteht nichts: am Rand kennt
        // das Spiel die Ecken erst, wenn sie ins Bild kommen, und ein Streifen kostet kaum etwas
        wartet.sort_unstable();
        let platz = if self.offen { 0 } else { VORRAT.saturating_sub(punkte as usize / (TW * TH)) };
        for &(_, i) in wartet.iter().take(platz) {
            self.alter[i] = 0;
            teile[i] = vec![(self.gut[i], false)];
            self.fein[i] = self.gut[i]
        }
        let mut arbeit = vec![];
        for (i, ((t, b), n)) in teile.into_iter().zip(&mut self.bild).zip(&mut self.nass).enumerate() {
            if let (false, Some((tx, ty))) = (t.is_empty(), self.wer[i]) {
                arbeit.push(((tx * TW as i32 - ux, ty * TH as i32 - uy), t, b, n))
            }
        }
        let q = &self.q;
        let pot = &self.pot[..];
        let fe = &if arbeit.is_empty() { Feld { w: 0, nb: 0, t: vec![], l: vec![] } } else { Feld::aus(k) }; // Kartensprung und Laden: alle Kerne; beim Scrollen reichen die üblichen Fäden
        let threads = if threads > 1 && arbeit.len() > 200 {
            std::thread::available_parallelism().map_or(threads, |n| n.get().clamp(threads, 16.max(threads)))
        } else {
            threads
        };
        let n = threads.min(arbeit.len());
        let liste = std::sync::Mutex::new(arbeit);
        let tun = || loop {
            let Some((x, t, b, n)) = liste.lock().unwrap().pop() else { break };
            if t.iter().any(|t| t.1) {
                let (mut g, mut gn) = ([0; GW * GH], vec![]);
                let c = [0, 0, TW as i32 + 1, TH as i32 + 1];
                stueck(k, fe, q, s as usize, x, (GW, GH), c, &mut g, pot, (ux, uy), &mut gn, GROB as i32);
                for (c, _) in t {
                    strecke(&g, &gn, c, b, n)
                }
                continue;
            }
            for (c, _) in t {
                stueck(k, fe, q, s as usize, x, (TW, TH), c, b, pot, (ux, uy), n, 1)
            }
        };
        if n <= 1 {
            tun()
        } else {
            std::thread::scope(|sc| {
                for _ in 1..n {
                    sc.spawn(tun);
                }
                tun()
            })
        }
        self.alt = Some(k.clone());
    }
    /// Stellt das Wasser auf den Zeitpunkt `t` (Sekunden)
    pub fn wasser(&mut self, t: f64) {
        let (mut see, mut bach) = (false, false);
        for n in &self.nass {
            if let Some(m) = n.iter().find(|&&m| m != 0) {
                if m & (WN * WN) as u32 != 0 {
                    bach = true;
                    see |= n.iter().any(|m| m >> 24 != 0 && m & (WN * WN) as u32 == 0)
                } else {
                    see = true;
                    bach |= !bach && n.iter().any(|m| m & (WN * WN) as u32 != 0)
                }
            }
        }
        self.wellen.stelle(t, see, bach)
    }
    /// Eine Zeile des Spielfelds (Ausgabepunkte) nach `aus`
    pub fn zeile(&self, y: usize, aus: &mut [u32]) {
        let wy = self.ur.1 + y as i32;
        let (ty, iy) = (wy.div_euclid(TH as i32), wy.rem_euclid(TH as i32) as usize);
        let mut x = 0;
        while x < aus.len() {
            let wx = self.ur.0 + x as i32;
            let (tx, ix) = (wx.div_euclid(TW as i32), wx.rem_euclid(TW as i32) as usize);
            let n = (TW - ix).min(aus.len() - x);
            let o = ort(tx, ty, self.nx, self.ny);
            let von = iy * TW + ix;
            let ziel = &mut aus[x..x + n];
            ziel.copy_from_slice(&self.bild[o][von..][..n]);
            if !self.nass[o].is_empty() {
                for (p, &m) in ziel.iter_mut().zip(&self.nass[o][von..][..n]) {
                    if m != 0 {
                        *p = self.wellen.auf(*p, m)
                    }
                }
            }
            x += n
        }
    }
}
fn ort(tx: i32, ty: i32, nx: usize, ny: usize) -> usize {
    tx.rem_euclid(nx as i32) as usize + ty.rem_euclid(ny as i32) as usize * nx
}

/// Weg jeder Bachecke bis zur Mündung in Spielpunkten. Einmal Bestimmtes bleibt (`alt`, nach Weltlage), damit ein Bach beim Scrollen nicht die Richtung wechselt.
fn wege(k: &Karte, alt: &mut std::collections::HashMap<(i32, i32), f32>) -> Vec<f32> {
    const N: [(i32, i32); 6] = [(0, 1), (1, 0), (1, 1), (0, -1), (-1, 0), (-1, -1)];
    let len = |(i, j): (i32, i32)| ((16 * j - 8 * i) as f32).hypot((9 * i) as f32);
    let t = |i: i32, j: i32| if i < 0 || j < 0 || i >= NA as i32 || j >= k.nb as i32 { 255 } else { k.e(i as usize, j as usize).t };
    let w = |i: i32, j: i32| (i + k.kam.1, j + k.kam.0);
    let o = |i: i32, j: i32| i as usize + j as usize * NA;
    let mut pot = vec![f32::NAN; NA * k.nb];
    let mut offen = vec![];
    for j in 0..k.nb as i32 {
        for i in 0..NA as i32 {
            if bach(t(i, j)) {
                if let Some(&p) = alt.get(&w(i, j)) {
                    pot[o(i, j)] = p
                }
                offen.push((i, j))
            }
        }
    }
    // von Bekanntem aus weiter: am unteren Ende abwärts, sonst aufwärts
    let mut reihe: Vec<(i32, i32)> = offen.iter().copied().filter(|&(i, j)| pot[o(i, j)].is_finite()).collect();
    let weiter = |reihe: &mut Vec<(i32, i32)>, pot: &mut Vec<f32>| {
        let mut n = 0;
        while n < reihe.len() {
            let (i, j) = reihe[n];
            n += 1;
            let p = pot[o(i, j)];
            let nb: Vec<_> = N.iter().filter(|d| bach(t(i + d.0, j + d.1))).collect();
            let tiefer = nb.iter().any(|d| pot[o(i + d.0, j + d.1)] < p)
                || N.iter().any(|d| t(i + d.0, j + d.1) < 8)
                || nb.iter().all(|d| pot[o(i + d.0, j + d.1)].is_nan());
            for d in nb {
                let q = o(i + d.0, j + d.1);
                if pot[q].is_nan() {
                    pot[q] = if tiefer { p + len(*d) } else { p - len(*d) };
                    reihe.push((i + d.0, j + d.1))
                }
            }
        }
    };
    weiter(&mut reihe, &mut pot);
    // neue Bäche: Mündung ist das Wasser, sonst die tiefste Ecke
    let mut r: Vec<_> =
        offen.iter().copied().filter(|&(i, j)| pot[o(i, j)].is_nan() && N.iter().any(|d| t(i + d.0, j + d.1) < 8)).collect();
    for &(i, j) in &r {
        pot[o(i, j)] = 12.0
    }
    weiter(&mut r, &mut pot);
    offen.sort_by(|a, b| k.e(a.0 as usize, a.1 as usize).h.total_cmp(&k.e(b.0 as usize, b.1 as usize).h));
    for &(i, j) in &offen {
        if pot[o(i, j)].is_nan() {
            pot[o(i, j)] = 0.0;
            weiter(&mut vec![(i, j)], &mut pot)
        }
    }
    for &(i, j) in &offen {
        alt.insert(w(i, j), pot[o(i, j)]);
    }
    pot
}
/// Kantenlänge der Wellenfelder (Ausgabepunkte, umlaufend)
const WN: usize = 512;
/// Zwei Felder, je Bild neu gestellt: stehendes Wasser (Weltlage) und Bäche (Weg zur Mündung, Abstand zur Mitte). Je Punkt Helligkeit in 1/256 und Glanz.
struct Wellen {
    see: [Vec<f32>; 2],
    bach: [Vec<f32>; 2],
    feld: Vec<[i16; 2]>,
}
impl Wellen {
    fn neu() -> Wellen {
        let z = |x: usize, y: usize, s: u32| {
            let mut h = (x as u32).wrapping_mul(0x9E3779B1) ^ (y as u32).wrapping_mul(0x85EBCA77) ^ s.wrapping_mul(0xC2B2AE3D);
            h ^= h >> 15;
            h = h.wrapping_mul(0x2C1B3C6D);
            h ^= h >> 12;
            h = h.wrapping_mul(0x297A2D39);
            h ^= h >> 15;
            h as f32 / u32::MAX as f32 * 2.0 - 1.0
        };
        // glattes Zufallsfeld mit Gitter gx * gy; Zeilen und Spalten doppelt, damit das Verschieben ohne Umlauf auskommt
        let feld = |l: &[(usize, usize, f32)], s: u32| {
            let mut f = vec![0.0f32; (WN + 1) * (2 * WN + 1)];
            for y in 0..=WN {
                for x in 0..=2 * WN {
                    let mut v = 0.0;
                    for (n, &(gx, gy, st)) in l.iter().enumerate() {
                        let (i, j) = (x / gx, y / gy);
                        let g = |t: usize, g: usize| {
                            let t = (t % g) as f32 / g as f32;
                            t * t * (3.0 - 2.0 * t)
                        };
                        let (a, b) = (g(x, gx), g(y, gy));
                        let q = |c: usize, d: usize| z((i + c) % (WN / gx), (j + d) % (WN / gy), s + n as u32 * 11);
                        v += st * ((q(0, 0) * (1.0 - a) + q(1, 0) * a) * (1.0 - b) + (q(0, 1) * (1.0 - a) + q(1, 1) * a) * b)
                    }
                    f[x + y * (2 * WN + 1)] = v
                }
            }
            f
        };
        Wellen {
            see: [feld(&[(32, 8, 0.6), (16, 8, 0.6)], 3), feld(&[(32, 16, 0.5), (16, 4, 0.6)], 40)],
            bach: [feld(&[(32, 8, 0.5), (16, 4, 0.8)], 71), feld(&[(64, 8, 0.4), (32, 4, 0.8)], 90)],
            feld: vec![[0; 2]; 2 * WN * WN],
        }
    }
    fn stelle(&mut self, t: f64, see: bool, bach: bool) {
        // (Punkte je Sekunde längs, quer) für beide Lagen; Helligkeit, Glanz
        let arten =
            [(see, &self.see, [(11.0, 5.0), (-8.0, 6.0)], 30.0f32, 38.0f32), (bach, &self.bach, [(52.0, 0.0), (34.0, 0.0)], 48.0, 74.0)];
        std::thread::scope(|sc| {
            for ((an, l, v, he, gl), feld) in arten.into_iter().zip(self.feld.chunks_mut(WN * WN)) {
                if !an {
                    continue;
                }
                let teile = feld.chunks_mut(WN * WN / 4);
                for (nr, teil) in teile.enumerate() {
                    sc.spawn(move || {
                        for (y, z) in teil.chunks_mut(WN).enumerate() {
                            let y = y + nr * WN / 4;
                            let mut su = [0.0f32; WN];
                            let mut un = [0.0f32; WN];
                            for n in 0..2 {
                                let (ox, oy) = ((t * v[n].0).rem_euclid(WN as f64), (t * v[n].1).rem_euclid(WN as f64));
                                let (i, j) = (ox as usize, oy as usize);
                                let (a, b) = ((ox - i as f64) as f32, (oy - j as f64) as f32);
                                let r = |y: usize| &l[n][(y & (WN - 1)) * (2 * WN + 1) + i..][..WN + 1];
                                let (p, q) = (r(y + j), r(y + j + 1));
                                let vz = 1.0 - 2.0 * n as f32;
                                for x in 0..WN {
                                    let e = (p[x] * (1.0 - a) + p[x + 1] * a) * (1.0 - b) + (q[x] * (1.0 - a) + q[x + 1] * a) * b;
                                    su[x] += e;
                                    un[x] += e * vz
                                }
                            }
                            for x in 0..WN {
                                let s = su[x] * 0.8; /* Glanz: schmale Linien, wo sich beide Lagen treffen, nur auf den Kämmen */
                                let g = ((s - 0.40) * 3.0).clamp(0.0, 1.0) * (1.0 - un[x].abs() * 1.3).max(0.0);
                                z[x] = [(s * he) as i16, (g * g * (3.0 - 2.0 * g) * gl) as i16]
                            }
                        }
                    });
                }
            }
        });
    }
    #[inline(always)]
    fn auf(&self, p: u32, m: u32) -> u32 {
        let [h, g] = self.feld[(m & 0x7ffff) as usize];
        let st = (m >> 24) as i32;
        let (h, g) = (65536 + h as i32 * st, g as i32 * st * ((m >> 19 & 31) as i32 + 1) >> 5);
        let f = |c: u32, w: i32| ((c as i32 * h + g * w) >> 16).clamp(0, 255) as u32;
        f(p & 255, 200) | f(p >> 8 & 255, 230) << 8 | f(p >> 16 & 255, 240) << 16 | 0xff00_0000
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// Künstliche Kacheln: je Bodenart eine Farbe, leicht gemustert.
    pub(crate) fn kacheln(s: usize) -> Vec<u8> {
        let k = 128 * s;
        let mut b = [(k as u32).to_le_bytes(), (M as u32).to_le_bytes()].concat();
        for m in 0..M {
            for i in 0..k * k {
                let v = (i % k * 7 + i / k * 13) as u8 % 32;
                b.extend([60 + 15 * m as u8 + v, 200 - 12 * m as u8 - v, 40 + 9 * m as u8 + v, 4 * v]);
            }
        }
        b
    }

    /// Eine Karte, deren Ecken nur von der Weltlage abhängen.
    pub(crate) fn karte(kam: (i32, i32), fein: (i32, i32), art: impl Fn(i32, i32) -> u8) -> Karte {
        let mut e = vec![];
        for b in 0..NB as i32 {
            for a in 0..NA as i32 {
                let (z, s) = (a + kam.1, b + kam.0);
                e.push(Ecke { h: ((z / 3 + s / 4) % 5 * 3) as f32, l: (40 + (z * 5 + s * 3) % 60) as f32, t: art(z, s) });
            }
        }
        Karte { kam, fein, e, nb: NB }
    }

    /// Alle Bodenarten in Flecken, dazwischen Bäche, Wege und einzelne Sandecken.
    fn bunt(z: i32, s: i32) -> u8 {
        const ARTEN: [u8; 14] = [0x10, 0x30, 0x20, 7, 0x80, 0x90, 0x40, 0x50, 0xa0, 0x18, 3, 0x21, 0x41, 0x17];
        match (z % 9, s % 11) {
            (4, _) => 0x60,
            (_, 5) => 0x1c,
            (1, 1) => 0x30,
            _ => ARTEN[(z / 9 * 5 + s / 11 * 3).rem_euclid(14) as usize],
        }
    }

    const B: usize = 640;
    const H: usize = 400;

    fn bild(b: &Boden) -> Vec<u32> {
        let mut p = vec![0; B * H];
        for (y, z) in p.chunks_mut(B).enumerate() {
            b.zeile(y, z);
        }
        p
    }

    #[test]
    fn nur_passende_kacheln_werden_genommen() {
        let gut = kacheln(2);
        assert!(Boden::neu(&gut, 2).is_ok());
        assert!(Boden::neu(&gut, 3).is_err());
        assert!(Boden::neu(&kacheln(3), 2).is_err());
        assert!(Boden::neu(&gut[..gut.len() - 1], 2).is_err());
        for n in [0, 3, 7, 8] {
            assert!(Boden::neu(&gut[..n], 2).is_err());
        }
        let mut anzahl = gut;
        anzahl[4] = 10;
        assert!(Boden::neu(&anzahl, 2).is_err());
    }

    #[test]
    fn das_spielfeld_ist_lueckenlos_bedeckt() {
        let mut b = Boden::neu(&kacheln(2), 2).unwrap();
        b.stelle(&karte((40, 60), (5, 3), bunt), B, H, 2);
        b.wasser(1.5);
        assert!(bild(&b).iter().all(|&p| p >> 24 == 255 && p & 0xff_ffff != 0));
    }

    /// Unerkundetes hat kein Licht und bleibt schwarz.
    #[test]
    fn ohne_licht_ist_der_boden_schwarz() {
        let mut k = karte((40, 60), (0, 0), bunt);
        k.e.iter_mut().for_each(|e| e.l = 0.0);
        let mut b = Boden::neu(&kacheln(2), 2).unwrap();
        b.stelle(&k, B, H, 1);
        assert!(bild(&b).iter().all(|&p| p == 0xff00_0000));
    }

    /// Scrollen zeichnet nur neue Stücke; das Bild muss dasselbe sein wie ganz neu gezeichnet, bis auf Rundung (die
    /// Rechnung geht vom Ausschnitt aus): wenige Punkte, höchstens eine Stufe. Ohne Bäche: deren Richtung hängt absichtlich
    /// davon ab, was vorher zu sehen war.
    #[test]
    fn scrollen_ergibt_dasselbe_wie_neu_zeichnen() {
        let art = |z, s| match bunt(z, s) {
            0x60 => 0x10,
            t => t,
        };
        let kacheln = kacheln(2);
        let mut b = Boden::neu(&kacheln, 2).unwrap();
        for (kam, fein) in [((40, 60), (0, 0)), ((40, 60), (9, 4)), ((42, 61), (3, 0)), ((41, 66), (0, 8)), ((70, 20), (1, 1))] {
            let k = karte(kam, fein, art);
            b.stelle(&k, B, H, 3);
            while b.offen {
                b.stelle(&k, B, H, 3)
            }
            let mut neu = Boden::neu(&kacheln, 2).unwrap();
            neu.stelle(&k, B, H, 1);
            let (alt, neu) = (bild(&b), bild(&neu));
            let ab = |p: u32, q: u32| (0..3).map(|c| (p >> (8 * c) & 255).abs_diff(q >> (8 * c) & 255)).max().unwrap();
            let anders = alt.iter().zip(&neu).filter(|(p, q)| p != q).count();
            assert!(anders < B * H / 1000 && alt.iter().zip(&neu).all(|(&p, &q)| ab(p, q) <= 1), "{kam:?} {fein:?}: {anders}");
        }
    }

    /// Ändert sich eine Ecke (Bau, Fällen, Erkunden), entsteht nur ihre Umgebung neu; übrig bleiben darf nichts Altes.
    #[test]
    fn geaenderte_ecken_ergeben_dasselbe_wie_neu_zeichnen() {
        let kacheln = kacheln(2);
        let mut b = Boden::neu(&kacheln, 2).unwrap();
        let (mut kam, mut fein) = ((40, 60), (5, 3));
        let mut k = karte(kam, fein, bunt);
        b.stelle(&k, B, H, 3);
        let mut z = 1u32;
        let mut zufall = |n: u32| {
            z = z.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (z >> 8) % n
        };
        let mut neue: Vec<((i32, i32), Ecke)> = vec![];
        for runde in 0..60 {
            if runde % 3 == 2 {
                fein = (zufall(16) as i32, zufall(9) as i32);
                kam = (kam.0 + zufall(5) as i32 - 2, kam.1 + zufall(5) as i32 - 2)
            }
            for _ in 0..zufall(4) {
                let t = [0x10u8, 0x30, 0x60, 7, 0x1c, 0x20][zufall(6) as usize];
                let (i, j) = (zufall(50) as i32, zufall(50) as i32);
                neue.push(((i + kam.1, j + kam.0), Ecke { h: zufall(40) as f32, t, l: 20.0 + zufall(60) as f32 }))
            }
            k = karte(kam, fein, bunt);
            for &((i, j), e) in &neue {
                let (i, j) = (i - kam.1, j - kam.0);
                if i >= 0 && j >= 0 && i < NA as i32 && j < NB as i32 {
                    k.e[i as usize + j as usize * NA] = e
                }
            }
            // kleine Lichtschritte dürfen warten: stillstehen, bis alles nachgezogen ist
            for _ in 0..12 {
                b.stelle(&k, B, H, 3)
            }
            let mut neu = Boden::neu(&kacheln, 2).unwrap();
            neu.stelle(&k, B, H, 3);
            let (alt, neu) = (bild(&b), bild(&neu));
            let ab = |p: u32, q: u32| (0..3).map(|c| (p >> (8 * c) & 255).abs_diff(q >> (8 * c) & 255)).max().unwrap();
            let n: Vec<_> = (0..B * H).filter(|&i| ab(alt[i], neu[i]) > 1).map(|i| (i % B, i / B)).collect();
            assert!(n.is_empty(), "Runde {runde}: {} Punkte, {:?}", n.len(), &n[..n.len().min(5)]);
        }
    }

    /// Ändert sich der Boden außerhalb des Bildes, darf beim Zurückscrollen nichts Altes erscheinen.
    #[test]
    fn aenderung_ausserhalb_des_bildes_bleibt_nicht_alt() {
        let kacheln = kacheln(2);
        let mut schlecht = vec![];
        for (dx, dy) in [(4, 0), (8, 0), (11, 0), (14, 0), (-8, 0), (-11, 0), (0, 8), (0, 12), (0, -8), (0, -12), (6, 6), (11, 11)] {
            for (i, j) in [(8, 8), (8, 20), (20, 12), (24, 24), (30, 20), (16, 30)] {
                let mut b = Boden::neu(&kacheln, 2).unwrap();
                let ruhe = |b: &mut Boden, k: &Karte| (0..30).for_each(|_| b.stelle(k, B, H, 3));
                let bau = |kam: (i32, i32), neu: bool| {
                    let mut k = karte(kam, (0, 0), |_, _| 0x10);
                    let (a, c) = (i + 60 - kam.1, j + 40 - kam.0);
                    if neu && a >= 0 && c >= 0 && a < NA as i32 && c < NB as i32 {
                        k.e[a as usize + c as usize * NA] = Ecke { h: 9.0, l: 90.0, t: 0x30 }
                    }
                    k
                };
                let (da, weg) = ((40, 60), (40 + dx, 60 + dy));
                ruhe(&mut b, &bau(da, false));
                ruhe(&mut b, &bau(weg, false));
                ruhe(&mut b, &bau(weg, true));
                ruhe(&mut b, &bau(da, true));
                let mut neu = Boden::neu(&kacheln, 2).unwrap();
                neu.stelle(&bau(da, true), B, H, 3);
                let (alt, neu) = (bild(&b), bild(&neu));
                let ab = |p: u32, q: u32| (0..3).map(|c| (p >> (8 * c) & 255).abs_diff(q >> (8 * c) & 255)).max().unwrap();
                let n = alt.iter().zip(&neu).filter(|(p, q)| ab(**p, **q) > 1).count();
                if n > 0 {
                    schlecht.push(((dx, dy), (i, j), n))
                }
            }
        }
        assert!(schlecht.is_empty(), "{schlecht:?}");
    }

    /// Ein Kartensprung zeichnet erst grob: lückenlos, nah am scharfen Bild und nach wenigen Bildern ganz scharf. Ohne Bewegung bleibt alles sofort scharf.
    #[test]
    fn nach_einem_sprung_wird_grob_gezeichnet_und_nachgezogen() {
        let kacheln = kacheln(2);
        let mut b = Boden::neu(&kacheln, 2).unwrap();
        b.stelle(&karte((40, 60), (0, 0), bunt), B, H, 3);
        assert!(!b.offen);
        let k = karte((90, 20), (3, 2), bunt);
        b.stelle(&k, B, H, 3);
        assert!(b.offen);
        let grob = bild(&b);
        assert!(grob.iter().all(|&p| p >> 24 == 255 && p & 0xff_ffff != 0));
        let mut n = 0;
        while b.offen {
            b.stelle(&k, B, H, 3);
            n += 1;
            assert!(n <= (B * H) as i32 / NACH + 2);
        }
        let mut neu = Boden::neu(&kacheln, 2).unwrap();
        neu.stelle(&k, B, H, 3);
        let (fertig, neu) = (bild(&b), bild(&neu));
        assert!(fertig == neu);
        let ab: u64 = grob.iter().zip(&neu).map(|(p, q)| (0..3).map(|c| (p >> (8 * c) & 255).abs_diff(q >> (8 * c) & 255) as u64).sum::<u64>()).sum();
        assert!(ab / (B * H * 3) as u64 <= 12, "{}", ab / (B * H * 3) as u64);
    }

    #[cfg(target_arch = "x86_64")]
    #[test]
    fn mit_und_ohne_avx2_entsteht_dasselbe_bild() {
        if !is_x86_feature_detected!("avx2") {
            return;
        }
        for s in [2, 3] {
            let q = Kacheln::aus(&kacheln(s), s).unwrap();
            let k = karte((40, 60), (5, 3), bunt);
            let (fe, pot) = (Feld::aus(&k), wege(&k, &mut Default::default()));
            let (mut a, mut b) = (vec![0; B * H], vec![0; B * H]);
            let (mut na, mut nb) = (vec![], vec![]);
            stueck_(&k, &fe, &q, s, (0, 0), (B, H), [0, 0, B as i32, H as i32], &mut a, &pot, (0, 0), &mut na, 1);
            unsafe { stueck_avx2(&k, &fe, &q, s, (0, 0), (B, H), [0, 0, B as i32, H as i32], &mut b, &pot, (0, 0), &mut nb, 1) };
            assert!(a == b && na == nb && !na.is_empty());
        }
    }
}
