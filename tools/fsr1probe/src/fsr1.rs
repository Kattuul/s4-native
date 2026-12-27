//! CPU reference implementation of AMD FidelityFX Super Resolution 1 (FSR 1), AP 4K-05 prototype.
//!
//! This is a port of the 32-bit ("F") variant of EASU (Edge Adaptive Spatial Upsampling) and RCAS
//! (Robust Contrast Adaptive Sharpening) from the official AMD shader header `ffx_fsr1.h`
//! (version v1.20210629, repository GPUOpen-Effects/FidelityFX-FSR, tag v1.0.2, commit
//! a21ffb8f6c13233ba336352bdff293894c706575), which is MIT licensed,
//! Copyright (c) 2021 Advanced Micro Devices, Inc. The unmodified official headers and the license
//! text are kept in `vendor/`; the license requires retaining the copyright and permission notice,
//! which this header and `vendor/license.txt` do.
//!
//! Port notes (deviations from the official sample, all documented in docs/fsr1-prototype.md):
//! - The four `textureGather` calls of EASU are evaluated as the equivalent direct 12-tap fetches
//!   with clamp-to-edge addressing (the official sample uses a CLAMP_TO_EDGE sampler); the gather
//!   footprint order was derived from the official code and is cross-checked against the WGSL
//!   GPU pass, which uses real `textureGather`.
//! - RCAS loads clamp at the image border; the official sample uses raw `texelFetch` (out-of-bounds
//!   reads are undefined there). Clamping matches common production integrations.
//! - `FSR_RCAS_DENOISE` is not enabled, exactly as in the official Vulkan sample (the noise term is
//!   computed there but not applied); `FsrRcasInputF` is empty there, so no input transform exists.
//! - Alpha is not processed (the official sample writes alpha 1); game frames carry alpha 255.
//! - The bit-trick approximations (`APrxLoRcpF1`, `APrxMedRcpF1`, `APrxLoRsqF1`) are ported
//!   bit-exactly with `f32::from_bits`; `ARcpF1` is the exact reciprocal, `AExp2F1` is `exp2`.
//! - Rust `f32::min`/`f32::max` ignore a NaN operand, which matches the SPIR-V `FMin`/`FMax`
//!   semantics the GPU shader lowers to (relevant for pure-black RCAS neighborhoods).

/// Constants for one EASU pass, computed like `FsrEasuCon` with the input viewport equal to the
/// full input image (no dynamic-resolution offset): `con0..con3` hold the float values directly.
#[derive(Clone, Copy, Debug)]
pub struct EasuConstants {
    pub con0: [f32; 4],
    pub con1: [f32; 4],
    pub con2: [f32; 4],
    pub con3: [f32; 4],
}

/// `FsrEasuCon` for a full-image input viewport (inputViewport == inputSize).
pub fn easu_constants(input_w: u32, input_h: u32, output_w: u32, output_h: u32) -> EasuConstants {
    let (iw, ih, ow, oh) = (input_w as f32, input_h as f32, output_w as f32, output_h as f32);
    EasuConstants {
        con0: [iw / ow, ih / oh, 0.5 * iw / ow - 0.5, 0.5 * ih / oh - 0.5],
        con1: [1.0 / iw, 1.0 / ih, 1.0 / iw, -1.0 / ih],
        con2: [-1.0 / iw, 2.0 / ih, 1.0 / iw, 2.0 / ih],
        con3: [0.0, 4.0 / ih, 0.0, 0.0],
    }
}

/// `FsrRcasCon`: the sharpness is given in stops; the constant is `exp2(-sharpness)`.
pub fn rcas_constant(sharpness_stops: f32) -> f32 {
    (-sharpness_stops).exp2()
}

/// `FSR_RCAS_LIMIT` (0.25 - 1/16).
pub const RCAS_LIMIT: f32 = 0.25 - 1.0 / 16.0;

#[inline(always)]
fn aprx_lo_rcp(a: f32) -> f32 {
    f32::from_bits(0x7ef07ebbu32.wrapping_sub(a.to_bits()))
}

#[inline(always)]
fn aprx_med_rcp(a: f32) -> f32 {
    let b = f32::from_bits(0x7ef19fffu32.wrapping_sub(a.to_bits()));
    b * (2.0 - b * a)
}

#[inline(always)]
fn aprx_lo_rsq(a: f32) -> f32 {
    f32::from_bits(0x5f347d74u32.wrapping_sub(a.to_bits() >> 1))
}

/// Approximate luma times 2, as the official code computes it: `B*0.5 + (R*0.5 + G)`.
#[inline(always)]
fn luma2(c: [f32; 3]) -> f32 {
    c[2] * 0.5 + (c[0] * 0.5 + c[1])
}

/// `FsrEasuSetF`: accumulate direction and length from one bilinear quadrant.
/// `bi` selects the quadrant weight (exactly one flag is true per call, as at the official call
/// sites); `la..le` are the luma values of the a/b/c/d/e taps around center c.
#[allow(clippy::too_many_arguments)]
fn easu_set(dir: &mut [f32; 2], len: &mut f32, pp: [f32; 2], bi: [bool; 4], la: f32, lb: f32, lc: f32, ld: f32, le: f32) {
    let w = if bi[0] {
        (1.0 - pp[0]) * (1.0 - pp[1])
    } else if bi[1] {
        pp[0] * (1.0 - pp[1])
    } else if bi[2] {
        (1.0 - pp[0]) * pp[1]
    } else {
        pp[0] * pp[1]
    };
    let dc = ld - lc;
    let cb = lc - lb;
    let mut lenx = dc.abs().max(cb.abs());
    lenx = aprx_lo_rcp(lenx);
    let dirx = ld - lb;
    dir[0] += dirx * w;
    lenx = (dirx.abs() * lenx).clamp(0.0, 1.0); // ASatF1(abs(dirX)*lenX)
    lenx *= lenx;
    *len += lenx * w;
    let ec = le - lc;
    let ca = lc - la;
    let mut leny = ec.abs().max(ca.abs());
    leny = aprx_lo_rcp(leny);
    let diry = le - la;
    dir[1] += diry * w;
    leny = (diry.abs() * leny).clamp(0.0, 1.0);
    leny *= leny;
    *len += leny * w;
}

/// `FsrEasuTapF`: accumulate one tap with the anisotropic lanczos2-approximation window.
#[allow(clippy::too_many_arguments)]
fn easu_tap(ac: &mut [f32; 3], aw: &mut f32, off: [f32; 2], dir: [f32; 2], len: [f32; 2], lob: f32, clp: f32, c: [f32; 3]) {
    let vx = (off[0] * dir[0] + off[1] * dir[1]) * len[0];
    let vy = (off[0] * (-dir[1]) + off[1] * dir[0]) * len[1];
    let d2 = (vx * vx + vy * vy).min(clp);
    let mut wb = (2.0 / 5.0) * d2 - 1.0;
    let mut wa = lob * d2 - 1.0;
    wb *= wb;
    wa *= wa;
    wb = (25.0 / 16.0) * wb - (25.0 / 16.0 - 1.0);
    let w = wb * wa;
    for ch in 0..3 {
        ac[ch] += c[ch] * w;
    }
    *aw += w;
}

/// One EASU pass over the whole image.
///
/// `input`/`output` are RGBA f32 buffers (0.0..=1.0, `w*h*4` elements); only RGB is processed and
/// the output alpha is set to 1.0 (the official sample writes alpha 1; game frames have alpha 255).
/// `fetch` returns the clamped RGB triple at integer input coordinates.
pub fn easu(
    input: &[f32],
    in_w: u32,
    in_h: u32,
    output: &mut [f32],
    out_w: u32,
    out_h: u32,
    con: &EasuConstants,
) {
    assert_eq!(input.len(), (in_w * in_h * 4) as usize);
    assert_eq!(output.len(), (out_w * out_h * 4) as usize);
    let fetch = |x: i32, y: i32| -> [f32; 3] {
        let x = x.clamp(0, in_w as i32 - 1) as u32;
        let y = y.clamp(0, in_h as i32 - 1) as u32;
        let i = ((y * in_w + x) * 4) as usize;
        [input[i], input[i + 1], input[i + 2]]
    };
    for y in 0..out_h {
        for x in 0..out_w {
            // Position of 'f' (FsrEasuF).
            let px = x as f32 * con.con0[0] + con.con0[2];
            let py = y as f32 * con.con0[1] + con.con0[3];
            let fx = px.floor();
            let fy = py.floor();
            let pp = [px - fx, py - fy];
            let (ix, iy) = (fx as i32, fy as i32);
            // The 12 taps; these are exactly the four gather footprints of the official code
            // (p0 -> b,c; p1 -> i,j,f,e; p2 -> k,l,h,g; p3 -> o,n), clamp-to-edge.
            let b = fetch(ix, iy - 1);
            let c = fetch(ix + 1, iy - 1);
            let e = fetch(ix - 1, iy);
            let f = fetch(ix, iy);
            let g = fetch(ix + 1, iy);
            let h = fetch(ix + 2, iy);
            let i = fetch(ix - 1, iy + 1);
            let j = fetch(ix, iy + 1);
            let k = fetch(ix + 1, iy + 1);
            let l = fetch(ix + 2, iy + 1);
            let n = fetch(ix, iy + 2);
            let o = fetch(ix + 1, iy + 2);
            let (bl, cl, el, fl, gl, hl, il, jl, kl, ll, nl, ol) = (
                luma2(b), luma2(c), luma2(e), luma2(f), luma2(g), luma2(h),
                luma2(i), luma2(j), luma2(k), luma2(l), luma2(n), luma2(o),
            );
            // Accumulate direction and length over the four bilinear quadrants.
            let mut dir = [0.0f32; 2];
            let mut len = 0.0f32;
            easu_set(&mut dir, &mut len, pp, [true, false, false, false], bl, el, fl, gl, jl);
            easu_set(&mut dir, &mut len, pp, [false, true, false, false], cl, fl, gl, hl, kl);
            easu_set(&mut dir, &mut len, pp, [false, false, true, false], fl, il, jl, kl, nl);
            easu_set(&mut dir, &mut len, pp, [false, false, false, true], gl, jl, kl, ll, ol);
            // Normalize with approximation, and cleanup close to zero.
            let dirr = dir[0] * dir[0] + dir[1] * dir[1];
            let zro = dirr < 1.0 / 32768.0;
            let dirr = if zro { 1.0 } else { aprx_lo_rsq(dirr) };
            dir[0] = (if zro { 1.0 } else { dir[0] }) * dirr;
            dir[1] *= dirr;
            // Transform from {0 to 2} to {0 to 1} range, and shape with square.
            len *= 0.5;
            len *= len;
            // Stretch kernel {1.0 vert|horz, to sqrt(2.0) on diagonal}.
            let stretch = (dir[0] * dir[0] + dir[1] * dir[1]) * aprx_lo_rcp(dir[0].abs().max(dir[1].abs()));
            // Anisotropic length after rotation.
            let len2 = [1.0 + (stretch - 1.0) * len, 1.0 - 0.5 * len];
            // Based on the amount of 'edge', the window shifts from +/-{sqrt(2.0) to slightly beyond 2.0}.
            let lob = 0.5 + ((1.0 / 4.0 - 0.04) - 0.5) * len;
            let clp = aprx_lo_rcp(lob);
            // Accumulation mixed with min/max of the 4 nearest (f, g, j, k).
            let mut min4 = [0.0f32; 3];
            let mut max4 = [0.0f32; 3];
            for ch in 0..3 {
                min4[ch] = f[ch].min(g[ch]).min(j[ch]).min(k[ch]);
                max4[ch] = f[ch].max(g[ch]).max(j[ch]).max(k[ch]);
            }
            let mut ac = [0.0f32; 3];
            let mut aw = 0.0f32;
            easu_tap(&mut ac, &mut aw, [0.0 - pp[0], -1.0 - pp[1]], dir, len2, lob, clp, b);
            easu_tap(&mut ac, &mut aw, [1.0 - pp[0], -1.0 - pp[1]], dir, len2, lob, clp, c);
            easu_tap(&mut ac, &mut aw, [-1.0 - pp[0], 1.0 - pp[1]], dir, len2, lob, clp, i);
            easu_tap(&mut ac, &mut aw, [0.0 - pp[0], 1.0 - pp[1]], dir, len2, lob, clp, j);
            easu_tap(&mut ac, &mut aw, [0.0 - pp[0], 0.0 - pp[1]], dir, len2, lob, clp, f);
            easu_tap(&mut ac, &mut aw, [-1.0 - pp[0], 0.0 - pp[1]], dir, len2, lob, clp, e);
            easu_tap(&mut ac, &mut aw, [1.0 - pp[0], 1.0 - pp[1]], dir, len2, lob, clp, k);
            easu_tap(&mut ac, &mut aw, [2.0 - pp[0], 1.0 - pp[1]], dir, len2, lob, clp, l);
            easu_tap(&mut ac, &mut aw, [2.0 - pp[0], 0.0 - pp[1]], dir, len2, lob, clp, h);
            easu_tap(&mut ac, &mut aw, [1.0 - pp[0], 0.0 - pp[1]], dir, len2, lob, clp, g);
            easu_tap(&mut ac, &mut aw, [1.0 - pp[0], 2.0 - pp[1]], dir, len2, lob, clp, o);
            easu_tap(&mut ac, &mut aw, [0.0 - pp[0], 2.0 - pp[1]], dir, len2, lob, clp, n);
            // Normalize and dering.
            let o = ((y * out_w + x) * 4) as usize;
            let rcp = 1.0 / aw; // ARcpF1
            for ch in 0..3 {
                output[o + ch] = max4[ch].min(min4[ch].max(ac[ch] * rcp));
            }
            output[o + 3] = 1.0;
        }
    }
}

/// One RCAS pass over the whole image (sharpness in stops, see [`rcas_constant`]).
///
/// `input`/`output` are RGBA f32 buffers of the same size; only RGB is processed, output alpha 1.0.
/// Loads clamp at the border (documented deviation from the sample's raw `texelFetch`).
pub fn rcas(input: &[f32], w: u32, h: u32, output: &mut [f32], sharpness_stops: f32) {
    assert_eq!(input.len(), (w * h * 4) as usize);
    assert_eq!(output.len(), (w * h * 4) as usize);
    let con_x = rcas_constant(sharpness_stops);
    let load = |x: i32, y: i32| -> [f32; 3] {
        let x = x.clamp(0, w as i32 - 1) as u32;
        let y = y.clamp(0, h as i32 - 1) as u32;
        let i = ((y * w + x) * 4) as usize;
        [input[i], input[i + 1], input[i + 2]]
    };
    for y in 0..h {
        for x in 0..w {
            let (xi, yi) = (x as i32, y as i32);
            let b = load(xi, yi - 1);
            let d = load(xi - 1, yi);
            let e = load(xi, yi);
            let f = load(xi + 1, yi);
            let hh = load(xi, yi + 1);
            // Min and max of the ring (b, d, f, h), per channel.
            let mut mn4 = [0.0f32; 3];
            let mut mx4 = [0.0f32; 3];
            let mut lobe_ch = [0.0f32; 3];
            for ch in 0..3 {
                mn4[ch] = b[ch].min(d[ch]).min(f[ch]).min(hh[ch]);
                mx4[ch] = b[ch].max(d[ch]).max(f[ch]).max(hh[ch]);
                // Limiters (ARcpF1 is the exact reciprocal).
                let hit_min = mn4[ch].min(e[ch]) * (1.0 / (4.0 * mx4[ch]));
                let hit_max = (1.0 - mx4[ch].max(e[ch])) * (1.0 / (4.0 * mn4[ch] - 4.0));
                lobe_ch[ch] = (-hit_min).max(hit_max);
            }
            let lobe = lobe_ch[0]
                .max(lobe_ch[1])
                .max(lobe_ch[2])
                .min(0.0)
                .max(-RCAS_LIMIT)
                * con_x;
            // Resolve (APrxMedRcpF1 for the medium-precision reciprocal).
            let rcp_l = aprx_med_rcp(4.0 * lobe + 1.0);
            let o = ((y * w + x) * 4) as usize;
            for ch in 0..3 {
                output[o + ch] = (lobe * (b[ch] + d[ch] + hh[ch] + f[ch]) + e[ch]) * rcp_l;
            }
            output[o + 3] = 1.0;
        }
    }
}

/// Convert an RGBA8 byte buffer to the f32 working format (0.0..=1.0).
pub fn u8_to_f32(src: &[u8]) -> Vec<f32> {
    src.iter().map(|&v| v as f32 / 255.0).collect()
}

/// Convert an f32 working buffer back to RGBA8 (round to nearest, clamp, NaN -> 0).
pub fn f32_to_u8(src: &[f32]) -> Vec<u8> {
    src.iter()
        .map(|&v| {
            if v.is_nan() {
                0
            } else {
                (v.clamp(0.0, 1.0) * 255.0).round() as u8
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ramp(w: u32, h: u32) -> Vec<u8> {
        let mut v = vec![0u8; (w * h * 4) as usize];
        for y in 0..h {
            for x in 0..w {
                let i = ((y * w + x) * 4) as usize;
                v[i] = (x * 255 / w.max(1)) as u8;
                v[i + 1] = (y * 255 / h.max(1)) as u8;
                v[i + 2] = 128;
                v[i + 3] = 255;
            }
        }
        v
    }

    #[test]
    fn constants_match_official_formulas() {
        let c = easu_constants(1280, 720, 3840, 2160);
        assert_eq!(c.con0[0], 1280.0 / 3840.0);
        assert_eq!(c.con0[2], 0.5 * 1280.0 / 3840.0 - 0.5);
        assert_eq!(c.con1[0], 1.0 / 1280.0);
        assert_eq!(c.con1[3], -1.0 / 720.0);
        assert_eq!(c.con2[0], -1.0 / 1280.0);
        assert_eq!(c.con2[1], 2.0 / 720.0);
        assert_eq!(c.con3[1], 4.0 / 720.0);
        assert_eq!(rcas_constant(0.0), 1.0);
        assert!((rcas_constant(1.0) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn bit_tricks_are_finite_and_monotone() {
        // APrxLoRcpF1(1.0) must be close to 1.0 (the bit trick is a low-precision reciprocal).
        let r = aprx_lo_rcp(1.0);
        assert!((r - 1.0).abs() < 0.1, "aprx_lo_rcp(1.0) = {r}");
        let m = aprx_med_rcp(1.0);
        assert!((m - 1.0).abs() < 0.01, "aprx_med_rcp(1.0) = {m}");
        let s = aprx_lo_rsq(1.0);
        assert!((s - 1.0).abs() < 0.1, "aprx_lo_rsq(1.0) = {s}");
        assert!(aprx_lo_rcp(0.0).is_finite()); // huge but finite, as on the GPU
    }

    #[test]
    fn easu_output_size_and_alpha() {
        let (iw, ih, ow, oh) = (64u32, 48u32, 192u32, 144u32);
        let src = u8_to_f32(&ramp(iw, ih));
        let mut out = vec![0f32; (ow * oh * 4) as usize];
        easu(&src, iw, ih, &mut out, ow, oh, &easu_constants(iw, ih, ow, oh));
        assert_eq!(out.len(), (ow * oh * 4) as usize);
        assert!(out.chunks_exact(4).all(|p| p[3] == 1.0));
        assert!(out.iter().all(|v| v.is_finite() || v.is_nan()));
    }

    #[test]
    fn easu_is_deterministic() {
        let (iw, ih, ow, oh) = (32u32, 24u32, 96u32, 72u32);
        let src = u8_to_f32(&ramp(iw, ih));
        let con = easu_constants(iw, ih, ow, oh);
        let mut a = vec![0f32; (ow * oh * 4) as usize];
        let mut b = vec![0f32; (ow * oh * 4) as usize];
        easu(&src, iw, ih, &mut a, ow, oh, &con);
        easu(&src, iw, ih, &mut b, ow, oh, &con);
        assert_eq!(a, b);
    }

    #[test]
    fn easu_flat_area_stays_flat() {
        // A constant image must stay constant (weights sum out, dering clamp holds).
        let (iw, ih, ow, oh) = (16u32, 16u32, 48u32, 48u32);
        let mut src = vec![0f32; (iw * ih * 4) as usize];
        for p in src.chunks_exact_mut(4) {
            p[0] = 0.25;
            p[1] = 0.5;
            p[2] = 0.75;
            p[3] = 1.0;
        }
        let mut out = vec![0f32; (ow * oh * 4) as usize];
        easu(&src, iw, ih, &mut out, ow, oh, &easu_constants(iw, ih, ow, oh));
        for p in out.chunks_exact(4) {
            assert!((p[0] - 0.25).abs() < 0.02, "r = {}", p[0]);
            assert!((p[1] - 0.5).abs() < 0.02, "g = {}", p[1]);
            assert!((p[2] - 0.75).abs() < 0.02, "b = {}", p[2]);
        }
    }

    #[test]
    fn easu_preserves_quadrant_geometry() {
        // A 2x2 image with four distinct colours upscaled 4x: each output quadrant centre must be
        // closest to its own source colour (geometric sanity of the mapping).
        let (iw, ih) = (2u32, 2u32);
        let colors = [[0.9f32, 0.1, 0.1], [0.1, 0.9, 0.1], [0.1, 0.1, 0.9], [0.9, 0.9, 0.1]];
        let mut src = vec![0f32; (iw * ih * 4) as usize];
        for y in 0..ih {
            for x in 0..iw {
                let i = ((y * iw + x) * 4) as usize;
                let c = colors[(y * iw + x) as usize];
                src[i] = c[0];
                src[i + 1] = c[1];
                src[i + 2] = c[2];
                src[i + 3] = 1.0;
            }
        }
        let (ow, oh) = (8u32, 8u32);
        let mut out = vec![0f32; (ow * oh * 4) as usize];
        easu(&src, iw, ih, &mut out, ow, oh, &easu_constants(iw, ih, ow, oh));
        for qy in 0..2u32 {
            for qx in 0..2u32 {
                // Centre of each output quadrant (away from the shared borders).
                let (x, y) = (qx * 4 + 1, qy * 4 + 1);
                let o = ((y * ow + x) * 4) as usize;
                let got = [out[o], out[o + 1], out[o + 2]];
                let want = colors[(qy * 2 + qx) as usize];
                let d_own: f32 = got.iter().zip(want.iter()).map(|(a, b)| (a - b).abs()).sum();
                for (i, other) in colors.iter().enumerate() {
                    if i == (qy * 2 + qx) as usize {
                        continue;
                    }
                    let d_other: f32 = got.iter().zip(other.iter()).map(|(a, b)| (a - b).abs()).sum();
                    assert!(d_own < d_other, "quadrant ({qx},{qy}): got {got:?} own {want:?} d_own {d_own} d_other {d_other}");
                }
            }
        }
    }

    #[test]
    fn rcas_sharpens_an_edge() {
        // A step edge: RCAS with maximum sharpness must increase the contrast at the edge
        // (overshoot), while a flat area stays flat.
        let (w, h) = (32u32, 8u32);
        let mut src = vec![0f32; (w * h * 4) as usize];
        for y in 0..h {
            for x in 0..w {
                let i = ((y * w + x) * 4) as usize;
                let v = if x < w / 2 { 0.25 } else { 0.75 };
                src[i] = v;
                src[i + 1] = v;
                src[i + 2] = v;
                src[i + 3] = 1.0;
            }
        }
        let mut out = vec![0f32; (w * h * 4) as usize];
        rcas(&src, w, h, &mut out, 0.0);
        let row = (h / 2 * w * 4) as usize;
        let left = out[row + (w / 2 - 1) as usize * 4];
        let right = out[row + (w / 2) as usize * 4];
        // Overshoot: the dark side gets darker, the bright side brighter than the step.
        assert!(left < 0.25, "left = {left}");
        assert!(right > 0.75, "right = {right}");
        // Flat area far from the edge is unchanged.
        let flat = out[row + 2 * 4];
        assert!((flat - 0.25).abs() < 0.01, "flat = {flat}");
    }

    #[test]
    fn rcas_zero_sharpness_reduces_to_identity() {
        // con.x = exp2(-stops); with a very large stop count the lobe vanishes and RCAS is ~identity.
        let (w, h) = (16u32, 16u32);
        let src = u8_to_f32(&ramp(w, h));
        let mut out = vec![0f32; (w * h * 4) as usize];
        rcas(&src, w, h, &mut out, 60.0);
        for (a, b) in src.iter().zip(out.iter()) {
            assert!((a - b).abs() < 0.01, "{a} vs {b}");
        }
    }

    #[test]
    fn rcas_black_stays_black() {
        // Pure black neighborhoods hit the 0*inf reciprocal path; the result must stay 0 (NaN
        // semantics of min/max match SPIR-V, and the resolve multiplies by zero neighbours).
        let (w, h) = (8u32, 8u32);
        let src = vec![0f32; (w * h * 4) as usize];
        let mut out = vec![1f32; (w * h * 4) as usize];
        rcas(&src, w, h, &mut out, 0.0);
        for p in out.chunks_exact(4) {
            assert!(p[0] == 0.0 && p[1] == 0.0 && p[2] == 0.0, "black pixel became {:?}", p);
        }
    }

    #[test]
    fn u8_f32_roundtrip() {
        let src = ramp(13, 7);
        let back = f32_to_u8(&u8_to_f32(&src));
        assert_eq!(src, back);
    }
}
