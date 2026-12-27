//! Deterministic synthetic test patterns for the FSR 1 comparisons (AP 4K-05).
//!
//! All patterns are RGBA8 with alpha 255 (the guest contract) and depend only on the pixel
//! coordinates, so every run reproduces them byte-exactly. `scale` is a direct port of the
//! `pattern_scale` function of `tools/renderer-probe/probe.c` so that FSR outputs can be compared
//! with the existing probe `scale` readbacks on the identical input.

/// The pattern kinds the CLI accepts.
pub const KINDS: &[&str] = &["scale", "pixelart", "text", "edges", "gradient"];

/// Generate a pattern as RGBA8 bytes (`w*h*4`).
pub fn generate(kind: &str, w: u32, h: u32) -> Result<Vec<u8>, String> {
    if w == 0 || h == 0 {
        return Err("pattern size must be positive".into());
    }
    let mut px = vec![0u8; (w * h * 4) as usize];
    match kind {
        "scale" => pattern_scale(&mut px, w, h),
        "pixelart" => pattern_pixelart(&mut px, w, h),
        "text" => pattern_text(&mut px, w, h),
        "edges" => pattern_edges(&mut px, w, h),
        "gradient" => pattern_gradient(&mut px, w, h),
        other => return Err(format!("unknown pattern {other:?}, use one of {KINDS:?}")),
    }
    Ok(px)
}

fn set(px: &mut [u8], w: u32, x: u32, y: u32, r: u8, g: u8, b: u8) {
    let i = ((y * w + x) * 4) as usize;
    px[i] = r;
    px[i + 1] = g;
    px[i + 2] = b;
    px[i + 3] = 255;
}

/// Port of `pattern_scale` in tools/renderer-probe/probe.c (identical bytes for identical sizes).
fn pattern_scale(px: &mut [u8], w: u32, h: u32) {
    for y in 0..h {
        for x in 0..w {
            let i = ((y * w + x) * 4) as usize;
            px[i] = ((x * 36) % 256) as u8;
            px[i + 1] = ((y * 36) % 256) as u8;
            px[i + 2] = (((x * 7 + y * 13) % 8) * 36) as u8;
            px[i + 3] = 255;
        }
    }
    set(px, w, w / 2, h / 2, 0, 255, 0); // green centre
    set(px, w, w / 2 + 1, h / 2, 0, 0, 255); // blue right next to it
    set(px, w, 0, 0, 255, 255, 255); // white corner
}

/// Pixel-art style: flat colour blocks with one-pixel dark outlines and single-pixel bright dots,
/// like game sprites on a tile background.
fn pattern_pixelart(px: &mut [u8], w: u32, h: u32) {
    for y in 0..h {
        for x in 0..w {
            let tile = ((x / 16) + (y / 16) * 3) % 4;
            let base = [[52, 82, 45], [70, 60, 40], [40, 55, 70], [60, 45, 60]][tile as usize];
            set(px, w, x, y, base[0], base[1], base[2]);
        }
    }
    // Block outlines every 16 pixels (1 px dark), like sprite borders.
    for y in 0..h {
        for x in 0..w {
            if x % 16 == 0 || y % 16 == 0 {
                set(px, w, x, y, 18, 18, 20);
            }
        }
    }
    // Single-pixel highlights and shadows inside the blocks.
    for y in 0..h {
        for x in 0..w {
            if x % 16 == 5 && y % 16 == 7 {
                set(px, w, x, y, 240, 240, 220);
            }
            if x % 16 == 11 && y % 16 == 3 {
                set(px, w, x, y, 10, 10, 12);
            }
        }
    }
    // A diagonal staircase edge (tests direction adaptation).
    for i in 0..w.min(h) {
        set(px, w, i, i, 230, 230, 230);
        set(px, w, i + 1, i, 230, 230, 230);
    }
}

/// Text-like pattern: bright glyph bars of varying stroke width (1-3 px) on a dark background,
/// with tight line spacing, like HUD text.
fn pattern_text(px: &mut [u8], w: u32, h: u32) {
    for y in 0..h {
        for x in 0..w {
            set(px, w, x, y, 24, 26, 32);
        }
    }
    let glyph_w = 9u32;
    let line_h = 14u32;
    for line in 0..(h / line_h).max(1) {
        for g in 0..(w / glyph_w).max(1) {
            let gx = g * glyph_w;
            let gy = line * line_h;
            // Deterministic pseudo-glyph: vertical strokes at hash-dependent positions.
            let hash = g.wrapping_mul(2654435761u32) ^ line.wrapping_mul(40503u32);
            for s in 0..3u32 {
                let sx = gx + 1 + (hash >> (s * 5)) % (glyph_w - 3);
                let stroke = 1 + (hash >> (s * 3 + 1)) % 3;
                let top = gy + 2 + (hash >> (s * 7)) % 4;
                let bottom = gy + line_h - 3 - (hash >> (s * 4 + 2)) % 4;
                for x in sx..(sx + stroke).min(w) {
                    for y in top..bottom.min(h) {
                        set(px, w, x, y, 235, 235, 240);
                    }
                }
            }
            // A horizontal bar (like an underscore or crossbar).
            if hash % 3 == 0 {
                let by = gy + line_h / 2;
                for x in gx + 1..(gx + glyph_w - 1).min(w) {
                    if by < h {
                        set(px, w, x, by, 235, 235, 240);
                    }
                }
            }
        }
    }
}

/// Edge pattern: diagonal edges at several angles, a circle and a checkerboard, on mid-grey.
fn pattern_edges(px: &mut [u8], w: u32, h: u32) {
    let (cx, cy) = (w as f32 / 2.0, h as f32 / 2.0);
    let radius = w.min(h) as f32 * 0.3;
    for y in 0..h {
        for x in 0..w {
            let (fx, fy) = (x as f32, y as f32);
            // Three diagonal half-planes at different angles.
            let d1 = fx * 0.7071 + fy * 0.7071 - cx * 0.7071 - cy * 0.7071 + radius * 0.4;
            let d2 = fx * 0.3827 - fy * 0.9239 - cx * 0.3827 + cy * 0.9239;
            let d3 = fx * 0.9239 + fy * 0.3827 - cx * 0.9239 - cy * 0.3827 - radius * 0.5;
            let mut v = 128u8;
            if d1 > 0.0 {
                v = v.saturating_add(60);
            }
            if d2 > 0.0 {
                v = v.saturating_sub(70);
            }
            if d3 > 0.0 {
                v = v.saturating_add(40);
            }
            // Circle outline (2 px).
            let dist = ((fx - cx) * (fx - cx) + (fy - cy) * (fy - cy)).sqrt();
            if (dist - radius).abs() < 1.5 {
                v = 245;
            }
            // Checkerboard corner (8 px squares) for high-frequency content.
            if x < w / 4 && y < h / 4 && ((x / 8) + (y / 8)) % 2 == 0 {
                v = 255 - v;
            }
            set(px, w, x, y, v, v, v);
        }
    }
}

/// Smooth gradients plus deterministic fine noise: exposes ringing/overshoot of sharpening filters.
fn pattern_gradient(px: &mut [u8], w: u32, h: u32) {
    for y in 0..h {
        for x in 0..w {
            let gx = x * 255 / w.max(1);
            let gy = y * 255 / h.max(1);
            let noise = ((x * 73 + y * 151 + (x * y) % 251) % 7) as u8; // 0..6, deterministic
            let r = (gx as u16 + noise as u16).min(255) as u8;
            let g = (gy as u16 + noise as u16).min(255) as u8;
            let b = (((gx as u16 + gy as u16) / 2) + noise as u16).min(255) as u8;
            set(px, w, x, y, r, g, b);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patterns_are_deterministic_and_sized() {
        for kind in KINDS {
            let a = generate(kind, 64, 48).unwrap();
            let b = generate(kind, 64, 48).unwrap();
            assert_eq!(a, b, "pattern {kind} is not deterministic");
            assert_eq!(a.len(), 64 * 48 * 4);
            assert!(a.chunks_exact(4).all(|p| p[3] == 255), "pattern {kind} alpha");
        }
    }

    #[test]
    fn scale_pattern_matches_probe_c() {
        // Spot-check the ported pattern_scale against the C original's formulas.
        let px = generate("scale", 8, 8).unwrap();
        let at = |x: u32, y: u32| -> [u8; 4] {
            let i = ((y * 8 + x) * 4) as usize;
            [px[i], px[i + 1], px[i + 2], px[i + 3]]
        };
        assert_eq!(at(1, 0), [36, 0, (7 % 8) * 36, 255]);
        assert_eq!(at(0, 1), [0, 36, (13 % 8) * 36, 255]);
        assert_eq!(at(0, 0), [255, 255, 255, 255]); // white corner override
        assert_eq!(at(4, 4), [0, 255, 0, 255]); // green centre override
        assert_eq!(at(5, 4), [0, 0, 255, 255]); // blue next to it
    }

    #[test]
    fn unknown_kind_is_an_error() {
        assert!(generate("nope", 4, 4).is_err());
        assert!(generate("scale", 0, 4).is_err());
    }
}
