//! Raw image IO for the FSR 1 prototype: raw RGBA8 buffers and the PPM (P6) dumps that
//! `s3play` writes with `S4_FRAME_DUMP`/`S3_HD_DUMP`.

use std::fs;
use std::path::Path;

/// An RGBA8 image.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Image {
    pub w: u32,
    pub h: u32,
    /// `w*h*4` bytes, row-major, byte order R, G, B, A.
    pub pixels: Vec<u8>,
}

impl Image {
    pub fn new(w: u32, h: u32, pixels: Vec<u8>) -> Result<Image, String> {
        if pixels.len() != (w * h * 4) as usize {
            return Err(format!("pixel buffer {} bytes does not match {w}x{h} RGBA", pixels.len()));
        }
        Ok(Image { w, h, pixels })
    }
}

/// Read an image from a file. The format is auto-detected: a file starting with `P6` is parsed as
/// a binary PPM (the `s3play` frame-dump format, alpha set to 255), anything else is read as raw
/// RGBA8 with the given dimensions.
pub fn read_auto(path: &Path, raw_w: Option<u32>, raw_h: Option<u32>) -> Result<Image, String> {
    let bytes = fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    if bytes.starts_with(b"P6") {
        parse_ppm(&bytes).map_err(|e| format!("{}: {e}", path.display()))
    } else {
        let (w, h) = match (raw_w, raw_h) {
            (Some(w), Some(h)) => (w, h),
            _ => return Err(format!("{}: raw input needs --width/--height", path.display())),
        };
        Image::new(w, h, bytes).map_err(|e| format!("{}: {e}", path.display()))
    }
}

/// Parse a binary PPM (P6, maxval 255) into an RGBA image (alpha 255).
pub fn parse_ppm(bytes: &[u8]) -> Result<Image, String> {
    // Header: "P6" whitespace width whitespace height whitespace "255" single whitespace, then data.
    let mut pos = 0usize;
    let mut tokens = Vec::new();
    while tokens.len() < 4 {
        while pos < bytes.len() && (bytes[pos] as char).is_ascii_whitespace() {
            pos += 1;
        }
        if pos < bytes.len() && bytes[pos] == b'#' {
            while pos < bytes.len() && bytes[pos] != b'\n' {
                pos += 1;
            }
            continue;
        }
        let start = pos;
        while pos < bytes.len() && !(bytes[pos] as char).is_ascii_whitespace() {
            pos += 1;
        }
        tokens.push(&bytes[start..pos]);
    }
    if tokens[0] != b"P6" {
        return Err("not a P6 PPM".into());
    }
    let w: u32 = std::str::from_utf8(tokens[1]).ok().and_then(|s| s.parse().ok()).ok_or("bad PPM width")?;
    let h: u32 = std::str::from_utf8(tokens[2]).ok().and_then(|s| s.parse().ok()).ok_or("bad PPM height")?;
    let maxval: u32 = std::str::from_utf8(tokens[3]).ok().and_then(|s| s.parse().ok()).ok_or("bad PPM maxval")?;
    if maxval != 255 {
        return Err(format!("unsupported PPM maxval {maxval}"));
    }
    pos += 1; // the single whitespace after maxval
    let need = (w * h * 3) as usize;
    if bytes.len() < pos + need {
        return Err(format!("PPM data too short: {} < {need}", bytes.len() - pos));
    }
    let mut pixels = vec![0u8; (w * h * 4) as usize];
    for (i, chunk) in bytes[pos..pos + need].chunks_exact(3).enumerate() {
        pixels[i * 4] = chunk[0];
        pixels[i * 4 + 1] = chunk[1];
        pixels[i * 4 + 2] = chunk[2];
        pixels[i * 4 + 3] = 255;
    }
    Ok(Image { w, h, pixels })
}

/// Write an image as raw RGBA8 bytes.
pub fn write_raw(path: &Path, img: &Image) -> Result<(), String> {
    fs::write(path, &img.pixels).map_err(|e| format!("{}: {e}", path.display()))
}

/// Resident set size in kB from /proc/self/status (Linux); None when unavailable.
pub fn rss_kb() -> Option<u64> {
    let status = fs::read_to_string("/proc/self/status").ok()?;
    for line in status.lines() {
        if let Some(rest) = line.strip_prefix("VmRSS:") {
            return rest.trim().trim_end_matches("kB").trim().parse().ok();
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ppm_roundtrip() {
        // Build a small PPM by hand (as s3play writes it: "P6\n<w> <h>\n255\n" + RGB bytes).
        let (w, h) = (3u32, 2u32);
        let mut ppm = format!("P6\n{w} {h}\n255\n").into_bytes();
        for i in 0..(w * h) {
            ppm.extend_from_slice(&[(i * 3) as u8, (i * 3 + 1) as u8, (i * 3 + 2) as u8]);
        }
        let img = parse_ppm(&ppm).unwrap();
        assert_eq!((img.w, img.h), (w, h));
        assert_eq!(img.pixels.len(), (w * h * 4) as usize);
        assert_eq!(&img.pixels[0..4], &[0, 1, 2, 255]);
        assert_eq!(&img.pixels[4..8], &[3, 4, 5, 255]);
        assert!(img.pixels.chunks_exact(4).all(|p| p[3] == 255));
    }

    #[test]
    fn ppm_rejects_bad_input() {
        assert!(parse_ppm(b"P3\n1 1\n255\n0 0 0").is_err());
        assert!(parse_ppm(b"P6\n2 2\n255\n\x00\x01").is_err()); // too short
        assert!(parse_ppm(b"P6\n1 1\n100\n\x00\x00\x00").is_err()); // maxval != 255
    }

    #[test]
    fn raw_size_mismatch_is_an_error() {
        assert!(Image::new(4, 4, vec![0u8; 10]).is_err());
        assert!(Image::new(4, 4, vec![0u8; 64]).is_ok());
    }
}
