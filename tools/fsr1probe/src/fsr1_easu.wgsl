// EASU pass of AMD FidelityFX Super Resolution 1 (FSR 1), AP 4K-05 offscreen prototype.
//
// Port of the 32-bit ("F") variant of FsrEasuF from the official AMD header ffx_fsr1.h
// (v1.20210629, GPUOpen-Effects/FidelityFX-FSR tag v1.0.2, commit
// a21ffb8f6c13233ba336352bdff293894c706575). MIT license, Copyright (c) 2021 Advanced Micro
// Devices, Inc.; the unmodified official headers and the license text are in vendor/.
// The four textureGather callbacks (FsrEasuRF/GF/BF) are real textureGather calls here, with a
// clamp-to-edge filtering sampler exactly like the official Vulkan sample (FSR_Pass.glsl).
// Port notes and the CPU cross-check are documented in docs/fsr1-prototype.md.

struct EasuCons {
  con0: vec4<u32>,
  con1: vec4<u32>,
  con2: vec4<u32>,
  con3: vec4<u32>,
}

@group(0) @binding(0) var input_tex: texture_2d<f32>;
@group(0) @binding(1) var input_sampler: sampler;
@group(0) @binding(2) var<uniform> cons: EasuCons;
@group(0) @binding(3) var output_tex: texture_storage_2d<rgba32float, write>;

// Bit-trick approximations ported bit-exactly from ffx_a.h.
fn aprx_lo_rcp(a: f32) -> f32 {
  return bitcast<f32>(0x7ef07ebbu - bitcast<u32>(a));
}
fn aprx_lo_rsq(a: f32) -> f32 {
  return bitcast<f32>(0x5f347d74u - (bitcast<u32>(a) >> 1u));
}

// Approximate luma times 2, as the official code computes it: B*0.5 + (R*0.5 + G).
fn luma2(c: vec3<f32>) -> f32 {
  return c.z * 0.5 + (c.x * 0.5 + c.y);
}

// FsrEasuSetF: accumulate direction and length from one bilinear quadrant.
fn easu_set(dir: ptr<function, vec2<f32>>, len: ptr<function, f32>, pp: vec2<f32>, bi: vec4<bool>,
            la: f32, lb: f32, lc: f32, ld: f32, le: f32) {
  var w = 0.0;
  if (bi.x) { w = (1.0 - pp.x) * (1.0 - pp.y); }
  if (bi.y) { w = pp.x * (1.0 - pp.y); }
  if (bi.z) { w = (1.0 - pp.x) * pp.y; }
  if (bi.w) { w = pp.x * pp.y; }
  let dc = ld - lc;
  let cb = lc - lb;
  var lenx = max(abs(dc), abs(cb));
  lenx = aprx_lo_rcp(lenx);
  let dirx = ld - lb;
  (*dir).x = (*dir).x + dirx * w;
  lenx = clamp(abs(dirx) * lenx, 0.0, 1.0); // ASatF1(abs(dirX)*lenX)
  lenx = lenx * lenx;
  *len = *len + lenx * w;
  let ec = le - lc;
  let ca = lc - la;
  var leny = max(abs(ec), abs(ca));
  leny = aprx_lo_rcp(leny);
  let diry = le - la;
  (*dir).y = (*dir).y + diry * w;
  leny = clamp(abs(diry) * leny, 0.0, 1.0);
  leny = leny * leny;
  *len = *len + leny * w;
}

// FsrEasuTapF: accumulate one tap with the anisotropic lanczos2-approximation window.
fn easu_tap(ac: ptr<function, vec3<f32>>, aw: ptr<function, f32>, off: vec2<f32>, dir: vec2<f32>,
            len: vec2<f32>, lob: f32, clp: f32, c: vec3<f32>) {
  let vx = (off.x * dir.x + off.y * dir.y) * len.x;
  let vy = (off.x * (-dir.y) + off.y * dir.x) * len.y;
  let d2 = min(vx * vx + vy * vy, clp);
  var wb = (2.0 / 5.0) * d2 - 1.0;
  var wa = lob * d2 - 1.0;
  wb = wb * wb;
  wa = wa * wa;
  wb = (25.0 / 16.0) * wb - (25.0 / 16.0 - 1.0);
  let w = wb * wa;
  *ac = *ac + c * w;
  *aw = *aw + w;
}

@compute @workgroup_size(8, 8)
fn easu_main(@builtin(global_invocation_id) gid: vec3<u32>) {
  let dims = textureDimensions(output_tex);
  let ip = gid.xy;
  if (ip.x >= dims.x || ip.y >= dims.y) { return; }
  let con0 = bitcast<vec4<f32>>(cons.con0);
  let con1 = bitcast<vec4<f32>>(cons.con1);
  let con2 = bitcast<vec4<f32>>(cons.con2);
  let con3 = bitcast<vec4<f32>>(cons.con3);
  // Get position of 'f'.
  var pp = vec2<f32>(f32(ip.x), f32(ip.y)) * con0.xy + con0.zw;
  let fp = floor(pp);
  pp = pp - fp;
  // Gather positions (official FsrEasuF).
  let p0 = fp * con1.xy + con1.zw;
  let p1 = p0 + con2.xy;
  let p2 = p0 + con2.zw;
  let p3 = p0 + con3.xy;
  // The four gathers per channel (official FsrEasuRF/GF/BF callbacks).
  let bczzr = textureGather(0u, input_tex, input_sampler, p0);
  let bczzg = textureGather(1u, input_tex, input_sampler, p0);
  let bczzb = textureGather(2u, input_tex, input_sampler, p0);
  let ijfer = textureGather(0u, input_tex, input_sampler, p1);
  let ijfeg = textureGather(1u, input_tex, input_sampler, p1);
  let ijfeb = textureGather(2u, input_tex, input_sampler, p1);
  let klhgr = textureGather(0u, input_tex, input_sampler, p2);
  let klhgg = textureGather(1u, input_tex, input_sampler, p2);
  let klhgb = textureGather(2u, input_tex, input_sampler, p2);
  let zzonr = textureGather(0u, input_tex, input_sampler, p3);
  let zzong = textureGather(1u, input_tex, input_sampler, p3);
  let zzonb = textureGather(2u, input_tex, input_sampler, p3);
  // Rename to the 12 taps (official mapping: bczz=(b,c), ijfe=(i,j,f,e), klhg=(k,l,h,g), zzon=(o,n)).
  let b = vec3<f32>(bczzr.x, bczzg.x, bczzb.x);
  let c = vec3<f32>(bczzr.y, bczzg.y, bczzb.y);
  let i = vec3<f32>(ijfer.x, ijfeg.x, ijfeb.x);
  let j = vec3<f32>(ijfer.y, ijfeg.y, ijfeb.y);
  let f = vec3<f32>(ijfer.z, ijfeg.z, ijfeb.z);
  let e = vec3<f32>(ijfer.w, ijfeg.w, ijfeb.w);
  let k = vec3<f32>(klhgr.x, klhgg.x, klhgb.x);
  let l = vec3<f32>(klhgr.y, klhgg.y, klhgb.y);
  let h = vec3<f32>(klhgr.z, klhgg.z, klhgb.z);
  let g = vec3<f32>(klhgr.w, klhgg.w, klhgb.w);
  let o = vec3<f32>(zzonr.z, zzong.z, zzonb.z);
  let n = vec3<f32>(zzonr.w, zzong.w, zzonb.w);
  let bl = luma2(b);
  let cl = luma2(c);
  let el = luma2(e);
  let fl = luma2(f);
  let gl = luma2(g);
  let hl = luma2(h);
  let il = luma2(i);
  let jl = luma2(j);
  let kl = luma2(k);
  let ll = luma2(l);
  let nl = luma2(n);
  let ol = luma2(o);
  // Accumulate direction and length over the four bilinear quadrants.
  var dir = vec2<f32>(0.0, 0.0);
  var len = 0.0;
  easu_set(&dir, &len, pp, vec4<bool>(true, false, false, false), bl, el, fl, gl, jl);
  easu_set(&dir, &len, pp, vec4<bool>(false, true, false, false), cl, fl, gl, hl, kl);
  easu_set(&dir, &len, pp, vec4<bool>(false, false, true, false), fl, il, jl, kl, nl);
  easu_set(&dir, &len, pp, vec4<bool>(false, false, false, true), gl, jl, kl, ll, ol);
  // Normalize with approximation, and cleanup close to zero.
  let dirr0 = dir.x * dir.x + dir.y * dir.y;
  let zro = dirr0 < (1.0 / 32768.0);
  var dirr = aprx_lo_rsq(dirr0);
  if (zro) { dirr = 1.0; }
  dir.x = select(dir.x, 1.0, zro) * dirr;
  dir.y = dir.y * dirr;
  // Transform from {0 to 2} to {0 to 1} range, and shape with square.
  len = len * 0.5;
  len = len * len;
  // Stretch kernel {1.0 vert|horz, to sqrt(2.0) on diagonal}.
  let stretch = (dir.x * dir.x + dir.y * dir.y) * aprx_lo_rcp(max(abs(dir.x), abs(dir.y)));
  // Anisotropic length after rotation.
  let len2 = vec2<f32>(1.0 + (stretch - 1.0) * len, 1.0 + (-0.5) * len);
  // Based on the amount of 'edge', the window shifts from +/-{sqrt(2.0) to slightly beyond 2.0}.
  let lob = 0.5 + ((1.0 / 4.0 - 0.04) - 0.5) * len;
  let clp = aprx_lo_rcp(lob);
  // Accumulation mixed with min/max of the 4 nearest (f, g, j, k).
  let min4 = min(min(min(f, g), j), k);
  let max4 = max(max(max(f, g), j), k);
  var ac = vec3<f32>(0.0, 0.0, 0.0);
  var aw = 0.0;
  easu_tap(&ac, &aw, vec2<f32>(0.0, -1.0) - pp, dir, len2, lob, clp, b);
  easu_tap(&ac, &aw, vec2<f32>(1.0, -1.0) - pp, dir, len2, lob, clp, c);
  easu_tap(&ac, &aw, vec2<f32>(-1.0, 1.0) - pp, dir, len2, lob, clp, i);
  easu_tap(&ac, &aw, vec2<f32>(0.0, 1.0) - pp, dir, len2, lob, clp, j);
  easu_tap(&ac, &aw, vec2<f32>(0.0, 0.0) - pp, dir, len2, lob, clp, f);
  easu_tap(&ac, &aw, vec2<f32>(-1.0, 0.0) - pp, dir, len2, lob, clp, e);
  easu_tap(&ac, &aw, vec2<f32>(1.0, 1.0) - pp, dir, len2, lob, clp, k);
  easu_tap(&ac, &aw, vec2<f32>(2.0, 1.0) - pp, dir, len2, lob, clp, l);
  easu_tap(&ac, &aw, vec2<f32>(2.0, 0.0) - pp, dir, len2, lob, clp, h);
  easu_tap(&ac, &aw, vec2<f32>(1.0, 0.0) - pp, dir, len2, lob, clp, g);
  easu_tap(&ac, &aw, vec2<f32>(1.0, 2.0) - pp, dir, len2, lob, clp, o);
  easu_tap(&ac, &aw, vec2<f32>(0.0, 2.0) - pp, dir, len2, lob, clp, n);
  // Normalize and dering (ARcpF1 is the exact reciprocal).
  let pix = min(max4, max(min4, ac * (1.0 / aw)));
  textureStore(output_tex, vec2<i32>(ip), vec4<f32>(pix, 1.0));
}
