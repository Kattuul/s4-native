// RCAS pass of AMD FidelityFX Super Resolution 1 (FSR 1), AP 4K-05 offscreen prototype.
//
// Port of the 32-bit ("F") variant of FsrRcasF from the official AMD header ffx_fsr1.h
// (v1.20210629, GPUOpen-Effects/FidelityFX-FSR tag v1.0.2, commit
// a21ffb8f6c13233ba336352bdff293894c706575). MIT license, Copyright (c) 2021 Advanced Micro
// Devices, Inc.; the unmodified official headers and the license text are in vendor/.
// Deviations from the official Vulkan sample (documented in docs/fsr1-prototype.md):
// - loads clamp at the image border (the sample uses raw texelFetch, whose out-of-bounds reads are
//   undefined); FSR_RCAS_DENOISE is not enabled, exactly as in the sample; FsrRcasInputF is empty.

struct RcasCons {
  con: vec4<f32>, // con.x = exp2(-sharpness_stops), from FsrRcasCon
}

@group(0) @binding(0) var input_tex: texture_2d<f32>;
@group(0) @binding(1) var<uniform> cons: RcasCons;
@group(0) @binding(2) var output_tex: texture_storage_2d<rgba8unorm, write>;

// APrxMedRcpF1 from ffx_a.h, ported bit-exactly.
fn aprx_med_rcp(a: f32) -> f32 {
  let b = bitcast<f32>(0x7ef19fffu - bitcast<u32>(a));
  return b * (2.0 - b * a);
}

fn load_clamped(p: vec2<i32>) -> vec3<f32> {
  let dims = vec2<i32>(textureDimensions(input_tex));
  let q = clamp(p, vec2<i32>(0, 0), dims - vec2<i32>(1, 1));
  return textureLoad(input_tex, q, 0).xyz;
}

@compute @workgroup_size(8, 8)
fn rcas_main(@builtin(global_invocation_id) gid: vec3<u32>) {
  let dims = vec2<i32>(textureDimensions(output_tex));
  let ip = vec2<i32>(gid.xy);
  if (ip.x >= dims.x || ip.y >= dims.y) { return; }
  // Minimal 3x3 neighbourhood: b / d e f / h.
  let b = load_clamped(ip + vec2<i32>(0, -1));
  let d = load_clamped(ip + vec2<i32>(-1, 0));
  let e = load_clamped(ip);
  let f = load_clamped(ip + vec2<i32>(1, 0));
  let h = load_clamped(ip + vec2<i32>(0, 1));
  // Min and max of the ring, per channel.
  let mn4 = min(min(min(b, d), f), h);
  let mx4 = max(max(max(b, d), f), h);
  // Limiters (ARcpF1 is the exact reciprocal); peakC = (1.0, -4.0).
  let hit_min = min(mn4, e) * (1.0 / (4.0 * mx4));
  let hit_max = (vec3<f32>(1.0, 1.0, 1.0) - max(mx4, e)) * (1.0 / (4.0 * mn4 - vec3<f32>(4.0, 4.0, 4.0)));
  let lobe_ch = max(-hit_min, hit_max);
  // FSR_RCAS_LIMIT = 0.25 - 1/16 = 0.1875.
  let lobe = max(-0.1875, min(max(max(lobe_ch.x, lobe_ch.y), lobe_ch.z), 0.0)) * cons.con.x;
  // Resolve with the medium-precision reciprocal.
  let rcp_l = aprx_med_rcp(4.0 * lobe + 1.0);
  let pix = (lobe * (b + d + h + f) + e) * rcp_l;
  textureStore(output_tex, ip, vec4<f32>(pix, 1.0));
}
