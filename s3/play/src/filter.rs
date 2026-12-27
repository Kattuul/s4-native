//! Optional pixel-art filters for the presentation layer.
//!
//! The guest always keeps its original frame and coordinates. These filters only
//! create a larger texture for SDL to present, so game logic and input remain
//! independent of the selected visual effect.

use s4_host::present::Frame;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Filter {
    #[default]
    None,
    Scale2x,
    Hq2x,
}

impl Filter {
    pub fn parse(s: &str) -> Result<Self, String> {
        match s.trim().to_ascii_lowercase().as_str() {
            "" | "none" | "off" => Ok(Self::None),
            "scale2x" => Ok(Self::Scale2x),
            "hq2x" | "hqx" => Ok(Self::Hq2x),
            other => Err(crate::lang::tr!(
                "unbekannter Filter {other:?}: möglich sind none, scale2x oder hq2x",
                "unknown filter {other:?}: use none, scale2x or hq2x"
            )),
        }
    }

    /// Factor between guest pixels and the texture presented by SDL.
    pub fn factor(self) -> u32 {
        match self {
            Self::None => 1,
            Self::Scale2x | Self::Hq2x => 2,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Scale2x => "scale2x",
            Self::Hq2x => "hq2x",
        }
    }

    /// Returns `None` for the unfiltered path, avoiding a copy of the guest frame.
    pub fn apply(self, frame: &Frame) -> Option<Frame> {
        match self {
            Self::None => None,
            Self::Scale2x => Some(scale2x(frame)),
            Self::Hq2x => Some(hq2x(frame)),
        }
    }
}

fn layout(frame: &Frame) -> (usize, usize) {
    let (w, h) = (frame.w as usize, frame.h as usize);
    assert!(w > 0 && h > 0, "cannot filter an empty frame");
    assert_eq!(
        frame.pixels.len(),
        w * h * 4,
        "RGBA frame has an invalid buffer length"
    );
    (w, h)
}

fn pixel(src: &[u8], width: usize, x: usize, y: usize) -> &[u8] {
    let at = (y * width + x) * 4;
    &src[at..at + 4]
}

fn put(dst: &mut [u8], width: usize, x: usize, y: usize, value: &[u8]) {
    let at = (y * width + x) * 4;
    dst[at..at + 4].copy_from_slice(value);
}

/// Scale2x edge-directed 2× magnification, with clamped borders.
///
/// For a centre pixel E, B/D/F/H are the top/left/right/bottom neighbours.
/// Each output corner is copied from a neighbouring edge only when that edge
/// forms an unambiguous corner; otherwise the centre pixel is retained.
fn scale2x(frame: &Frame) -> Frame {
    let (w, h) = layout(frame);
    let (out_w, out_h) = (w * 2, h * 2);
    let mut out = vec![0u8; out_w * out_h * 4];

    for y in 0..h {
        let (up, down) = (y.saturating_sub(1), (y + 1).min(h - 1));
        for x in 0..w {
            let (left, right) = (x.saturating_sub(1), (x + 1).min(w - 1));
            let e = pixel(&frame.pixels, w, x, y);
            let b = pixel(&frame.pixels, w, x, up);
            let d = pixel(&frame.pixels, w, left, y);
            let f = pixel(&frame.pixels, w, right, y);
            let h = pixel(&frame.pixels, w, x, down);

            let e0 = if d == b && b != f && d != h { d } else { e };
            let e1 = if b == f && b != d && f != h { f } else { e };
            let e2 = if d == h && d != b && h != f { d } else { e };
            let e3 = if h == f && d != h && b != f { f } else { e };

            put(&mut out, out_w, x * 2, y * 2, e0);
            put(&mut out, out_w, x * 2 + 1, y * 2, e1);
            put(&mut out, out_w, x * 2, y * 2 + 1, e2);
            put(&mut out, out_w, x * 2 + 1, y * 2 + 1, e3);
        }
    }

    Frame {
        w: out_w as u32,
        h: out_h as u32,
        pixels: out,
    }
}

/// HQ2x magnification through the small, dependency-free `hqx` crate.
/// The crate uses 0xAARRGGBB words; the host frame is byte-wise RGBA8.
fn hq2x(frame: &Frame) -> Frame {
    let (w, h) = layout(frame);
    let mut src = Vec::with_capacity(w * h);
    for p in frame.pixels.chunks_exact(4) {
        src.push(u32::from_be_bytes([p[3], p[0], p[1], p[2]]));
    }

    let mut dst = vec![0u32; w * h * 4];
    hqx::hq2x(&src, &mut dst, frame.w, frame.h);

    let mut pixels = Vec::with_capacity(dst.len() * 4);
    for p in dst {
        let [a, r, g, b] = p.to_be_bytes();
        pixels.extend_from_slice(&[r, g, b, a]);
    }
    Frame {
        w: frame.w * 2,
        h: frame.h * 2,
        pixels,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(w: u32, h: u32, pixels: &[[u8; 4]]) -> Frame {
        let mut bytes = Vec::with_capacity(pixels.len() * 4);
        for p in pixels {
            bytes.extend_from_slice(p);
        }
        Frame {
            w,
            h,
            pixels: bytes,
        }
    }

    #[test]
    fn parses_filter_names() {
        assert_eq!(Filter::parse("").unwrap(), Filter::None);
        assert_eq!(Filter::parse("off").unwrap(), Filter::None);
        assert_eq!(Filter::parse(" Scale2X ").unwrap(), Filter::Scale2x);
        assert_eq!(Filter::parse("hqx").unwrap(), Filter::Hq2x);
        assert!(Filter::parse("bilinear").is_err());
        assert_eq!(Filter::None.factor(), 1);
        assert_eq!(Filter::Scale2x.factor(), 2);
        assert_eq!(Filter::Hq2x.factor(), 2);
    }

    #[test]
    fn scale2x_preserves_a_uniform_image_and_clamps_borders() {
        let colour = [12, 34, 56, 78];
        let source = frame(1, 1, &[colour]);
        let out = scale2x(&source);
        assert_eq!((out.w, out.h), (2, 2));
        for p in out.pixels.chunks_exact(4) {
            assert_eq!(p, colour);
        }
    }

    #[test]
    fn scale2x_uses_an_unambiguous_corner() {
        let black = [0, 0, 0, 255];
        let white = [255, 255, 255, 255];
        let source = frame(
            3,
            3,
            &[
                black, white, black, //
                white, black, black, //
                black, black, black,
            ],
        );
        let out = scale2x(&source);
        assert_eq!((out.w, out.h), (6, 6));
        // The centre's top and left neighbours agree, so only its upper-left
        // output corner takes their colour.
        assert_eq!(pixel(&out.pixels, 6, 2, 2), white);
        assert_eq!(pixel(&out.pixels, 6, 3, 2), black);
        assert_eq!(pixel(&out.pixels, 6, 2, 3), black);
        assert_eq!(pixel(&out.pixels, 6, 3, 3), black);
    }

    #[test]
    fn hq2x_preserves_rgba_channel_order() {
        let colour = [12, 34, 56, 78];
        let source = frame(2, 2, &[colour, colour, colour, colour]);
        let out = hq2x(&source);
        assert_eq!((out.w, out.h), (4, 4));
        for p in out.pixels.chunks_exact(4) {
            assert_eq!(p, colour);
        }
    }

    #[test]
    fn none_does_not_copy_the_frame() {
        let source = frame(1, 1, &[[1, 2, 3, 4]]);
        assert!(Filter::None.apply(&source).is_none());
        assert!(Filter::Scale2x.apply(&source).is_some());
        assert!(Filter::Hq2x.apply(&source).is_some());
    }
}
