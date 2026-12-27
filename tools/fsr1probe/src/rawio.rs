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
        if w == 0 || h == 0 {
            return Err("image dimensions must be positive".into());
        }
        let want = (w as usize)
            .checked_mul(h as usize)
            .and_then(|n| n.checked_mul(4))
            .ok_or("image dimensions too large")?;
        if pixels.len() != want {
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
    decode_auto(&bytes, raw_w, raw_h).map_err(|e| format!("{}: {e}", path.display()))
}

/// Decode an in-memory buffer like [`read_auto`] does for a file (split out so the format
/// detection and its error messages are unit-testable without the filesystem).
pub fn decode_auto(bytes: &[u8], raw_w: Option<u32>, raw_h: Option<u32>) -> Result<Image, String> {
    if bytes.starts_with(b"P6") {
        parse_ppm(bytes)
    } else {
        let (w, h) = match (raw_w, raw_h) {
            (Some(w), Some(h)) => (w, h),
            _ => return Err("raw input needs --in-w/--in-h".into()),
        };
        Image::new(w, h, bytes.to_vec())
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
    if w == 0 || h == 0 {
        return Err("PPM width/height must be positive".into());
    }
    // Exactly one whitespace byte after maxval (the s3play dump contract is "\n"; CRLF is not
    // part of the contract). Guard against a header that ends right after maxval: without this
    // check `pos + 1` would move past the end and the length math below could underflow.
    if pos >= bytes.len() {
        return Err("PPM header ends after maxval without image data".into());
    }
    pos += 1;
    // Checked usize arithmetic: w*h*3 (and w*h*4 below) must not wrap, otherwise a malformed
    // header with huge dimensions could pass the length check with a wrapped-around size.
    let npix = (w as usize).checked_mul(h as usize).ok_or("PPM dimensions too large")?;
    let need = npix.checked_mul(3).ok_or("PPM dimensions too large")?;
    let end = pos.checked_add(need).ok_or("PPM dimensions too large")?;
    if bytes.len() < end {
        return Err(format!("PPM data too short: {} < {need}", bytes.len() - pos));
    }
    let px_len = npix.checked_mul(4).ok_or("PPM dimensions too large")?;
    let mut pixels = vec![0u8; px_len];
    for (i, chunk) in bytes[pos..end].chunks_exact(3).enumerate() {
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

    #[test]
    fn image_new_rejects_degenerate_and_overflowing_sizes() {
        assert!(Image::new(0, 4, vec![]).is_err());
        assert!(Image::new(4, 0, vec![]).is_err());
        // u32::MAX x u32::MAX would wrap a u32 w*h*4; the checked usize math must error cleanly.
        let err = Image::new(u32::MAX, u32::MAX, vec![]).unwrap_err();
        assert!(err.contains("too large"), "unexpected error: {err}");
    }

    #[test]
    fn ppm_malformed_headers_are_clean_errors() {
        // Header ends right after maxval (no whitespace, no data): previously `pos + 1` moved
        // past the end and the length message underflowed (panic in debug builds).
        assert!(parse_ppm(b"P6\n1 1\n255").is_err());
        // Whitespace after maxval but no data at all.
        assert!(parse_ppm(b"P6\n1 1\n255\n").is_err());
        // Huge dimensions: w*h wraps in u32 (65536*65536 == 2^32 == 0 mod 2^32); the checked
        // arithmetic must reject this instead of accepting an empty image or panicking.
        let mut huge = b"P6\n65536 65536\n255\n".to_vec();
        huge.extend_from_slice(&[0u8; 16]);
        assert!(parse_ppm(&huge).is_err());
        // Zero dimensions are rejected.
        assert!(parse_ppm(b"P6\n0 0\n255\n").is_err());
        assert!(parse_ppm(b"P6\n0 5\n255\n").is_err());
        // Truncated token list.
        assert!(parse_ppm(b"P6\n2").is_err());
        assert!(parse_ppm(b"").is_err());
    }

    #[test]
    fn decode_auto_names_the_right_options_and_decodes_raw() {
        // The raw-input error must name the CLI options --in-w/--in-h (not --width/--height).
        let err = decode_auto(&[1u8, 2, 3, 4], None, None).unwrap_err();
        assert!(err.contains("--in-w/--in-h"), "unexpected error: {err}");
        assert!(!err.contains("--width"), "unexpected error: {err}");
        let img = decode_auto(&[1u8, 2, 3, 4], Some(1), Some(1)).unwrap();
        assert_eq!((img.w, img.h), (1, 1));
        assert_eq!(img.pixels, vec![1, 2, 3, 4]);
        // A P6 magic routes to the PPM parser even when raw dims are given.
        assert!(decode_auto(b"P6\n1 1\n255\n\x00\x01\x02", Some(9), Some(9)).is_ok());
        // Raw size mismatch stays an error.
        assert!(decode_auto(&[1u8, 2, 3], Some(1), Some(1)).is_err());
    }
}
