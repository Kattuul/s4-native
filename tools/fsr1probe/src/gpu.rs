//! wgpu GPU pass for the FSR 1 prototype (AP 4K-05): runs the WGSL EASU/RCAS compute shaders on a
//! real adapter (reference system: AMD Radeon RX Vega, RADV/Vulkan) offscreen, with readback and
//! per-iteration timing that waits for real GPU completion (a blocking `device.poll` wait for the
//! submission).
//!
//! The shader feature set actually exercised here (and verified by the runs, see
//! docs/fsr1-prototype.md): compute pipelines, sampled `texture_2d<f32>` with a filtering
//! clamp-to-edge sampler, `textureGather` (EASU), `textureLoad` (RCAS), write-only storage
//! textures (`rgba32float` EASU output, `rgba8unorm` RCAS output), uniform buffers and `bitcast`
//! bit tricks. No ray tracing, no temporal features.

use std::borrow::Cow;
use std::time::Instant;

use wgpu::util::DeviceExt;

use crate::fsr1::{self, EasuConstants};

pub const EASU_WGSL: &str = include_str!("fsr1_easu.wgsl");
pub const RCAS_WGSL: &str = include_str!("fsr1_rcas.wgsl");

/// Which pass(es) a run executes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    /// EASU only (output read back from the rgba32float intermediate).
    Easu,
    /// RCAS only, on the uploaded input (for isolated RCAS tests).
    Rcas,
    /// EASU followed by RCAS in one submission (the FSR 1 chain of the official sample).
    Fsr1,
}

impl Method {
    pub fn parse(s: &str) -> Result<Method, String> {
        match s {
            "easu" => Ok(Method::Easu),
            "rcas" => Ok(Method::Rcas),
            "fsr1" => Ok(Method::Fsr1),
            other => Err(format!("unknown method {other:?}, use easu, rcas or fsr1")),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Method::Easu => "easu",
            Method::Rcas => "rcas",
            Method::Fsr1 => "fsr1",
        }
    }
}

/// One adapter as reported by wgpu (names only, no raw handles).
#[derive(Clone, Debug)]
pub struct AdapterInfo {
    pub name: String,
    pub vendor: u32,
    pub device: u32,
    pub device_type: String,
    pub backend: String,
    pub driver: String,
    pub driver_info: String,
}

fn adapter_info(a: &wgpu::Adapter) -> AdapterInfo {
    let i = a.get_info();
    AdapterInfo {
        name: i.name,
        vendor: i.vendor,
        device: i.device,
        device_type: format!("{:?}", i.device_type),
        backend: format!("{:?}", i.backend),
        driver: i.driver,
        driver_info: i.driver_info,
    }
}

/// A created GPU context: device, queue and the adapter description.
pub struct Gpu {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub adapter: AdapterInfo,
    pub all_adapters: Vec<AdapterInfo>,
}

/// Enumerate all adapters and create a device on the preferred one.
///
/// Preference: an adapter whose name contains "vega" (the reference system), then a discrete GPU,
/// then the first adapter. All adapters are reported so a run log shows what the machine has; a
/// software adapter (llvmpipe/lavapipe) is printed as a warning, it is not a Vega proof.
pub fn create() -> Result<Gpu, String> {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: wgpu::Backends::all(),
        ..wgpu::InstanceDescriptor::new_without_display_handle()
    });
    let adapters: Vec<wgpu::Adapter> = pollster::block_on(instance.enumerate_adapters(wgpu::Backends::all()));
    if adapters.is_empty() {
        return Err("no wgpu adapters found (no Vulkan/GL driver?)".into());
    }
    let infos: Vec<AdapterInfo> = adapters.iter().map(adapter_info).collect();
    let pick = adapters
        .iter()
        .position(|a| a.get_info().name.to_ascii_lowercase().contains("vega"))
        .or_else(|| adapters.iter().position(|a| a.get_info().device_type == wgpu::DeviceType::DiscreteGpu))
        .unwrap_or(0);
    let adapter = &adapters[pick];
    let info = adapter_info(adapter);
    if info.name.to_ascii_lowercase().contains("llvmpipe") || info.name.to_ascii_lowercase().contains("lavapipe") {
        eprintln!("warning: selected adapter looks like a software rasterizer ({}), not a GPU proof", info.name);
    }
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("fsr1probe"),
        ..Default::default()
    }))
    .map_err(|e| format!("request_device failed on {}: {e}", info.name))?;
    Ok(Gpu { device, queue, adapter: info, all_adapters: infos })
}

/// The offscreen FSR pipeline set for one input/output size pair.
pub struct FsrGpu {
    device: wgpu::Device,
    queue: wgpu::Queue,
    in_w: u32,
    in_h: u32,
    out_w: u32,
    out_h: u32,
    input_tex: wgpu::Texture,
    easu_out: wgpu::Texture,
    rcas_out: wgpu::Texture,
    easu_pipeline: wgpu::ComputePipeline,
    rcas_pipeline: wgpu::ComputePipeline,
    easu_bg: wgpu::BindGroup,
    /// RCAS bind group reading the EASU intermediate (the Fsr1 chain).
    rcas_bg: wgpu::BindGroup,
    /// RCAS bind group reading the uploaded input texture (Rcas-only runs, where the EASU pass
    /// is skipped and the input lives in `input_tex`, not in the EASU intermediate).
    rcas_bg_input: wgpu::BindGroup,
    rcas_uniform: wgpu::Buffer,
}

fn align_up(v: u32, a: u32) -> u32 {
    v.div_ceil(a) * a
}

impl FsrGpu {
    /// Build textures, uniforms, pipelines and bind groups for `in_w`x`in_h` -> `out_w`x`out_h`.
    pub fn new(gpu: &Gpu, in_w: u32, in_h: u32, out_w: u32, out_h: u32, sharpness_stops: f32) -> Result<FsrGpu, String> {
        let device = &gpu.device;
        let usage_sampled_upload = wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST;
        let input_tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("fsr1-input"),
            size: wgpu::Extent3d { width: in_w, height: in_h, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: usage_sampled_upload,
            view_formats: &[],
        });
        // EASU intermediate: rgba32float so the RCAS pass reads full f32 precision (the official
        // sample uses rgba32f/rgba16f intermediates as well).
        let easu_out = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("fsr1-easu-out"),
            size: wgpu::Extent3d { width: out_w, height: out_h, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba32Float,
            usage: wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let rcas_out = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("fsr1-rcas-out"),
            size: wgpu::Extent3d { width: out_w, height: out_h, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let input_view = input_tex.create_view(&wgpu::TextureViewDescriptor::default());
        let easu_view = easu_out.create_view(&wgpu::TextureViewDescriptor::default());
        let rcas_view = rcas_out.create_view(&wgpu::TextureViewDescriptor::default());
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("fsr1-sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        // EASU constants as uint4 bit patterns, exactly like the official AU4 constants.
        let con = fsr1::easu_constants(in_w, in_h, out_w, out_h);
        let cons_u32: [[u32; 4]; 4] = [con.con0, con.con1, con.con2, con.con3].map(|c| c.map(f32::to_bits));
        let easu_uniform = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("fsr1-easu-cons"),
            contents: bytemuck::cast_slice(&cons_u32),
            // COPY_DST so the constants can be rewritten with queue.write_buffer (set_sharpness
            // does this for the RCAS uniform; write_buffer requires COPY_DST in addition to
            // UNIFORM, otherwise the write is a validation error).
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let rcas_con = [fsr1::rcas_constant(sharpness_stops), 0.0f32, 0.0, 0.0];
        let rcas_uniform = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("fsr1-rcas-cons"),
            contents: bytemuck::cast_slice(&rcas_con),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let easu_module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("fsr1-easu"),
            source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(EASU_WGSL)),
        });
        let rcas_module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("fsr1-rcas"),
            source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(RCAS_WGSL)),
        });
        let easu_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("fsr1-easu-layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::StorageTexture {
                        access: wgpu::StorageTextureAccess::WriteOnly,
                        format: wgpu::TextureFormat::Rgba32Float,
                        view_dimension: wgpu::TextureViewDimension::D2,
                    },
                    count: None,
                },
            ],
        });
        let rcas_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("fsr1-rcas-layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: false },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::StorageTexture {
                        access: wgpu::StorageTextureAccess::WriteOnly,
                        format: wgpu::TextureFormat::Rgba8Unorm,
                        view_dimension: wgpu::TextureViewDimension::D2,
                    },
                    count: None,
                },
            ],
        });
        let easu_pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("fsr1-easu-pl"),
            bind_group_layouts: &[Some(&easu_layout)],
            immediate_size: 0,
        });
        let rcas_pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("fsr1-rcas-pl"),
            bind_group_layouts: &[Some(&rcas_layout)],
            immediate_size: 0,
        });
        let easu_pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("fsr1-easu-pipeline"),
            layout: Some(&easu_pipeline_layout),
            module: &easu_module,
            entry_point: Some("easu_main"),
            compilation_options: Default::default(),
            cache: None,
        });
        let rcas_pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("fsr1-rcas-pipeline"),
            layout: Some(&rcas_pipeline_layout),
            module: &rcas_module,
            entry_point: Some("rcas_main"),
            compilation_options: Default::default(),
            cache: None,
        });
        let easu_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("fsr1-easu-bg"),
            layout: &easu_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&input_view) },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&sampler) },
                wgpu::BindGroupEntry { binding: 2, resource: easu_uniform.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::TextureView(&easu_view) },
            ],
        });
        let rcas_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("fsr1-rcas-bg"),
            layout: &rcas_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&easu_view) },
                wgpu::BindGroupEntry { binding: 1, resource: rcas_uniform.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(&rcas_view) },
            ],
        });
        // Rcas-only variant: binding 0 reads the uploaded input (rgba8unorm, textureLoad only,
        // so the unfilterable-float layout entry accepts this filterable format). Without this
        // group a Rcas-only run read the never-written EASU intermediate and produced zeros.
        let rcas_bg_input = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("fsr1-rcas-bg-input"),
            layout: &rcas_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&input_view) },
                wgpu::BindGroupEntry { binding: 1, resource: rcas_uniform.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(&rcas_view) },
            ],
        });
        Ok(FsrGpu {
            device: device.clone(),
            queue: gpu.queue.clone(),
            in_w,
            in_h,
            out_w,
            out_h,
            input_tex,
            easu_out,
            rcas_out,
            easu_pipeline,
            rcas_pipeline,
            easu_bg,
            rcas_bg,
            rcas_bg_input,
            rcas_uniform,
        })
    }

    /// Update the RCAS sharpness constant (stops) without rebuilding the pipelines.
    ///
    /// Uses `queue.write_buffer`, which requires the buffer to have `COPY_DST` in addition to
    /// `UNIFORM` (both uniform buffers are created with `UNIFORM | COPY_DST` for this reason).
    pub fn set_sharpness(&self, sharpness_stops: f32) {
        let con = [fsr1::rcas_constant(sharpness_stops), 0.0f32, 0.0, 0.0];
        self.queue.write_buffer(&self.rcas_uniform, 0, bytemuck::cast_slice(&con));
    }

    /// Upload an RGBA8 input image.
    pub fn upload(&self, rgba8: &[u8]) -> Result<(), String> {
        if rgba8.len() != (self.in_w * self.in_h * 4) as usize {
            return Err(format!("upload buffer {} bytes does not match {}x{}", rgba8.len(), self.in_w, self.in_h));
        }
        self.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.input_tex,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            rgba8,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(self.in_w * 4),
                rows_per_image: Some(self.in_h),
            },
            wgpu::Extent3d { width: self.in_w, height: self.in_h, depth_or_array_layers: 1 },
        );
        Ok(())
    }

    fn encode(&self, encoder: &mut wgpu::CommandEncoder, method: Method) {
        let wx = self.out_w.div_ceil(8);
        let wy = self.out_h.div_ceil(8);
        if method != Method::Rcas {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("fsr1-easu-pass"),
                timestamp_writes: None,
            });
            pass.set_pipeline(&self.easu_pipeline);
            pass.set_bind_group(0, &self.easu_bg, &[]);
            pass.dispatch_workgroups(wx, wy, 1);
        }
        if method != Method::Easu {
            // Rcas-only reads the uploaded input; the Fsr1 chain reads the EASU intermediate.
            let bg = if method == Method::Rcas { &self.rcas_bg_input } else { &self.rcas_bg };
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("fsr1-rcas-pass"),
                timestamp_writes: None,
            });
            pass.set_pipeline(&self.rcas_pipeline);
            pass.set_bind_group(0, bg, &[]);
            pass.dispatch_workgroups(wx, wy, 1);
        }
    }

    /// Run `iterations` submissions of `method`, each timed from before submit to after real GPU
    /// completion (a blocking `device.poll` wait for the submission). Returns (submit_ms, total_ms)
    /// per iteration.
    ///
    /// The iterations are serialized (each waits for completion), so this measures single-frame
    /// latency including GPU completion, not a pipelined throughput. The input upload
    /// (`queue.write_texture`) is submitted once before the loop; the completion wait of
    /// iteration 0 can therefore still include that upload's GPU time — "without upload" holds
    /// strictly from iteration 1 (the second iteration) on.
    pub fn bench(&self, method: Method, iterations: u32) -> Result<Vec<(f64, f64)>, String> {
        let mut out = Vec::with_capacity(iterations as usize);
        for _ in 0..iterations {
            let t0 = Instant::now();
            let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("fsr1-bench") });
            self.encode(&mut encoder, method);
            self.queue.submit([encoder.finish()]);
            let t1 = Instant::now();
            self.device
                .poll(wgpu::PollType::wait_indefinitely())
                .map_err(|e| format!("device poll (GPU completion wait): {e:?}"))?;
            let t2 = Instant::now();
            out.push(((t1 - t0).as_secs_f64() * 1000.0, (t2 - t0).as_secs_f64() * 1000.0));
        }
        Ok(out)
    }

    /// Read back the result of `method` as RGBA8 (`out_w*out_h*4` bytes).
    pub fn readback(&self, method: Method) -> Result<Vec<u8>, String> {
        let (texture, bytes_per_pixel) = match method {
            Method::Easu => (&self.easu_out, 16u32), // rgba32float
            _ => (&self.rcas_out, 4u32),             // rgba8unorm
        };
        let padded_bpr = align_up(self.out_w * bytes_per_pixel, 256);
        let buf = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("fsr1-readback"),
            size: (padded_bpr * self.out_h) as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("fsr1-readback-enc") });
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &buf,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded_bpr),
                    rows_per_image: Some(self.out_h),
                },
            },
            wgpu::Extent3d { width: self.out_w, height: self.out_h, depth_or_array_layers: 1 },
        );
        self.queue.submit([encoder.finish()]);
        let slice = buf.slice(..);
        let (tx, rx) = std::sync::mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |r| {
            let _ = tx.send(r);
        });
        self.device.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| format!("device poll: {e:?}"))?;
        rx.recv().map_err(|e| format!("map channel: {e}"))?.map_err(|e| format!("map_async: {e:?}"))?;
        let data = slice.get_mapped_range().map_err(|e| format!("get_mapped_range: {e:?}"))?;
        let row_bytes = (self.out_w * bytes_per_pixel) as usize;
        let mut out = vec![0u8; (self.out_w * self.out_h * 4) as usize];
        if bytes_per_pixel == 4 {
            for y in 0..self.out_h as usize {
                let src = &data[y * padded_bpr as usize..y * padded_bpr as usize + row_bytes];
                out[y * row_bytes..(y + 1) * row_bytes].copy_from_slice(src);
            }
        } else {
            // rgba32float -> RGBA8 with the same conversion as the CPU path (clamp, round, NaN->0).
            for y in 0..self.out_h as usize {
                let row = &data[y * padded_bpr as usize..y * padded_bpr as usize + row_bytes];
                for (x, px) in row.chunks_exact(16).enumerate() {
                    let o = (y * self.out_w as usize + x) * 4;
                    for ch in 0..4 {
                        let v = f32::from_le_bytes([px[ch * 4], px[ch * 4 + 1], px[ch * 4 + 2], px[ch * 4 + 3]]);
                        out[o + ch] = if v.is_nan() { 0 } else { (v.clamp(0.0, 1.0) * 255.0).round() as u8 };
                    }
                }
            }
        }
        drop(data);
        buf.unmap();
        Ok(out)
    }
}

/// Validate both WGSL modules with naga without a GPU (used by the unit tests).
pub fn validate_shaders() -> Result<(), String> {
    for (name, src) in [("easu", EASU_WGSL), ("rcas", RCAS_WGSL)] {
        let module = wgpu::naga::front::wgsl::parse_str(src).map_err(|e| format!("{name}: parse: {e}"))?;
        let mut validator = wgpu::naga::valid::Validator::new(
            wgpu::naga::valid::ValidationFlags::all(),
            wgpu::naga::valid::Capabilities::all(),
        );
        validator.validate(&module).map_err(|e| format!("{name}: validation: {e}"))?;
    }
    Ok(())
}

/// Compare two RGBA8 images; returns (max_abs_diff, pixels_with_diff_gt_1, pixels_with_diff_gt_2).
pub fn compare_rgba8(a: &[u8], b: &[u8]) -> (u8, usize, usize) {
    let mut max_diff = 0u8;
    let mut gt1 = 0usize;
    let mut gt2 = 0usize;
    for (pa, pb) in a.chunks_exact(4).zip(b.chunks_exact(4)) {
        let mut pixel_max = 0u8;
        for ch in 0..4 {
            let d = pa[ch].abs_diff(pb[ch]);
            if d > pixel_max {
                pixel_max = d;
            }
        }
        if pixel_max > max_diff {
            max_diff = pixel_max;
        }
        if pixel_max > 1 {
            gt1 += 1;
        }
        if pixel_max > 2 {
            gt2 += 1;
        }
    }
    (max_diff, gt1, gt2)
}

/// Re-export for tests: the EASU constants type used to build the GPU uniform.
pub type EasuCons = EasuConstants;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::patterns;

    #[test]
    fn wgsl_shaders_parse_and_validate() {
        validate_shaders().expect("WGSL shaders must parse and validate with naga");
    }

    #[test]
    fn method_parse() {
        assert_eq!(Method::parse("fsr1").unwrap(), Method::Fsr1);
        assert!(Method::parse("fsr2").is_err());
    }

    #[test]
    fn compare_detects_differences() {
        let a = vec![10u8; 8];
        let mut b = a.clone();
        assert_eq!(compare_rgba8(&a, &b), (0, 0, 0));
        b[0] = 12; // diff 2 in one channel of pixel 0
        b[4] = 20; // diff 10 in pixel 1
        assert_eq!(compare_rgba8(&a, &b), (10, 2, 1));
    }

    #[test]
    fn easu_constants_bits_roundtrip() {
        let con = fsr1::easu_constants(1280, 720, 3840, 2160);
        let bits: [[u32; 4]; 4] = [con.con0, con.con1, con.con2, con.con3].map(|c| c.map(f32::to_bits));
        let back: EasuConstants = EasuConstants {
            con0: bits[0].map(f32::from_bits),
            con1: bits[1].map(f32::from_bits),
            con2: bits[2].map(f32::from_bits),
            con3: bits[3].map(f32::from_bits),
        };
        assert_eq!(back.con0, con.con0);
        assert_eq!(back.con3, con.con3);
    }

    // ---- GPU tests: they run when an adapter is available (on the reference system the Vega,
    // RADV/Vulkan) and skip with a note otherwise, so `cargo test` also passes on GPU-less
    // machines. The performance proof runs stay CLI runs logged in the evidence register. ----

    /// Create a GPU context or return None (test skips) when no adapter/device is available.
    fn try_gpu() -> Option<Gpu> {
        match create() {
            Ok(g) => Some(g),
            Err(e) => {
                eprintln!("gpu test skipped, no adapter/device: {e}");
                None
            }
        }
    }

    /// CPU reference for one method, mirroring the CLI `run` path.
    fn cpu_reference(img: &[u8], in_w: u32, in_h: u32, out_w: u32, out_h: u32, method: Method, sharpness: f32) -> Vec<u8> {
        let src = fsr1::u8_to_f32(img);
        let mut buf = vec![0f32; (out_w * out_h * 4) as usize];
        match method {
            Method::Easu => {
                fsr1::easu(&src, in_w, in_h, &mut buf, out_w, out_h, &fsr1::easu_constants(in_w, in_h, out_w, out_h));
            }
            Method::Rcas => {
                fsr1::rcas(&src, in_w, in_h, &mut buf, sharpness);
            }
            Method::Fsr1 => {
                let mut mid = vec![0f32; (out_w * out_h * 4) as usize];
                fsr1::easu(&src, in_w, in_h, &mut mid, out_w, out_h, &fsr1::easu_constants(in_w, in_h, out_w, out_h));
                fsr1::rcas(&mid, out_w, out_h, &mut buf, sharpness);
            }
        }
        fsr1::f32_to_u8(&buf)
    }

    fn run_gpu(g: &Gpu, img: &[u8], in_w: u32, in_h: u32, out_w: u32, out_h: u32, method: Method, sharpness: f32) -> Vec<u8> {
        let pipe = FsrGpu::new(g, in_w, in_h, out_w, out_h, sharpness).expect("pipeline creation");
        pipe.upload(img).expect("upload");
        pipe.bench(method, 1).expect("one submission");
        pipe.readback(method).expect("readback")
    }

    #[test]
    fn fsr1_chain_gpu_matches_cpu() {
        let Some(g) = try_gpu() else { return };
        let (in_w, in_h, out_w, out_h) = (64u32, 48u32, 128u32, 96u32);
        let img = patterns::generate("edges", in_w, in_h).unwrap();
        let gpu_out = run_gpu(&g, &img, in_w, in_h, out_w, out_h, Method::Fsr1, 0.2);
        let cpu_out = cpu_reference(&img, in_w, in_h, out_w, out_h, Method::Fsr1, 0.2);
        let (max_diff, gt1, gt2) = compare_rgba8(&cpu_out, &gpu_out);
        assert!(
            max_diff <= 2,
            "Fsr1 chain CPU/GPU differ too much: max_abs_diff={max_diff} gt1={gt1} gt2={gt2}"
        );
    }

    #[test]
    fn rcas_only_gpu_matches_cpu_and_is_not_black() {
        // Regression: Method::Rcas bound the RCAS input to the EASU intermediate, which the
        // skipped EASU pass never wrote — RCAS-only processed zeros (black output). It must now
        // bind the uploaded input texture and agree with the CPU reference.
        let Some(g) = try_gpu() else { return };
        let (w, h) = (64u32, 48u32);
        let img = patterns::generate("edges", w, h).unwrap();
        let gpu_out = run_gpu(&g, &img, w, h, w, h, Method::Rcas, 0.2);
        let max_channel = gpu_out.iter().copied().max().unwrap_or(0);
        assert!(
            max_channel > 32,
            "RCAS-only GPU output looks black (max channel {max_channel}); wrong input binding?"
        );
        let cpu_out = cpu_reference(&img, w, h, w, h, Method::Rcas, 0.2);
        let (max_diff, gt1, gt2) = compare_rgba8(&cpu_out, &gpu_out);
        assert!(
            max_diff <= 2,
            "RCAS-only CPU/GPU differ too much: max_abs_diff={max_diff} gt1={gt1} gt2={gt2}"
        );
    }

    #[test]
    fn set_sharpness_reaches_the_gpu() {
        // Regression: the uniform buffers had only UNIFORM usage, so queue.write_buffer (used by
        // set_sharpness) was a validation error. With UNIFORM|COPY_DST the new sharpness must
        // change the output and match the CPU reference at the new value.
        let Some(g) = try_gpu() else { return };
        let (w, h) = (64u32, 48u32);
        let img = patterns::generate("edges", w, h).unwrap();
        let pipe = FsrGpu::new(&g, w, h, w, h, 0.0).expect("pipeline creation");
        pipe.upload(&img).expect("upload");
        pipe.bench(Method::Rcas, 1).expect("submission at sharpness 0");
        let soft = pipe.readback(Method::Rcas).expect("readback at sharpness 0");
        let cpu_soft = cpu_reference(&img, w, h, w, h, Method::Rcas, 0.0);
        let (max_diff_soft, _, _) = compare_rgba8(&cpu_soft, &soft);
        assert!(max_diff_soft <= 2, "sharpness 0 CPU/GPU differ: max_abs_diff={max_diff_soft}");

        pipe.set_sharpness(2.0);
        pipe.bench(Method::Rcas, 1).expect("submission at sharpness 2");
        let sharp = pipe.readback(Method::Rcas).expect("readback at sharpness 2");
        let (max_diff_change, _, _) = compare_rgba8(&soft, &sharp);
        assert!(
            max_diff_change > 0,
            "set_sharpness(2.0) did not change the GPU output; the uniform write did not reach the GPU"
        );
        let cpu_sharp = cpu_reference(&img, w, h, w, h, Method::Rcas, 2.0);
        let (max_diff_sharp, gt1, gt2) = compare_rgba8(&cpu_sharp, &sharp);
        assert!(
            max_diff_sharp <= 2,
            "sharpness 2 CPU/GPU differ too much: max_abs_diff={max_diff_sharp} gt1={gt1} gt2={gt2}"
        );
    }
}
