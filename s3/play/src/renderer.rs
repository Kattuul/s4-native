//! The presentation side of the boundary between the guest and the window.
//!
//! The contract (see docs/ARCHITECTURE.md, "Die Präsentationsgrenze"): the guest publishes its
//! picture as `s4_host::present::Frame` (RGBA8) with its texts through `s4_host::present`. Everything
//! that turns that into window pixels lives on this side — the renderer choice and creation here,
//! `Scale`, the drawing in `main.rs` and the mouse-coordinate conversion there. A later backend swap
//! replaces the SDL calls behind this module, not the contract: game logic, guest coordinates and
//! savegames never cross the boundary.
//!
//! This module also answers what the active renderer looks like (`info`, `drivers`): the front end
//! reports it with `--renderer list` and, under `S4_RENDERER_TRACE=1`, as debug output. Raw handles
//! never appear in those logs — only names, sizes and numbers derived from them.

use std::ffi::CStr;
use std::ptr::{null, null_mut};

use sdl3_sys::everything::*;

use crate::lang::tr;

/// How the game's picture is scaled to the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scale {
    /// Sharp pixels at integer scales, smooth edges in between (SDL 3.4; nearest on older SDL).
    PixelArt,
    /// Smooth (bilinear).
    Linear,
    /// Hard pixels at any scale.
    Nearest,
    /// Hard pixels, only whole-number scales (black borders around).
    Integer,
}

impl Scale {
    pub fn parse(s: &str) -> Result<Scale, String> {
        match s.trim().to_ascii_lowercase().as_str() {
            "" | "pixelart" | "sharp" => Ok(Scale::PixelArt),
            "linear" | "smooth" => Ok(Scale::Linear),
            "nearest" => Ok(Scale::Nearest),
            "integer" => Ok(Scale::Integer),
            o => Err(tr!("unbekannte Skalierung {o:?}: möglich sind pixelart, linear, nearest oder integer", "unknown scale {o:?}: use pixelart, linear, nearest or integer")),
        }
    }

    pub fn presentation(self) -> SDL_RendererLogicalPresentation {
        if self == Scale::Integer { SDL_LOGICAL_PRESENTATION_INTEGER_SCALE } else { SDL_LOGICAL_PRESENTATION_LETTERBOX }
    }

    pub unsafe fn apply(self, texture: *mut SDL_Texture) {
        unsafe {
            match self {
                Scale::PixelArt => {
                    if !SDL_SetTextureScaleMode(texture, SDL_SCALEMODE_PIXELART) {
                        SDL_SetTextureScaleMode(texture, SDL_SCALEMODE_NEAREST);
                    }
                }
                Scale::Linear => {
                    SDL_SetTextureScaleMode(texture, SDL_SCALEMODE_LINEAR);
                }
                Scale::Nearest | Scale::Integer => {
                    SDL_SetTextureScaleMode(texture, SDL_SCALEMODE_NEAREST);
                }
            }
        }
    }
}

/// The renderer the user asked for (`--renderer`, `S4_RENDERER`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    /// SDL's own choice, as before this option existed.
    Auto,
    Opengl,
    Vulkan,
    Software,
}

impl Choice {
    /// `auto|opengl|vulkan|software`; an empty value means `auto`.
    pub fn parse(s: &str) -> Result<Choice, String> {
        match s.trim().to_ascii_lowercase().as_str() {
            "" | "auto" => Ok(Choice::Auto),
            "opengl" => Ok(Choice::Opengl),
            "vulkan" => Ok(Choice::Vulkan),
            "software" => Ok(Choice::Software),
            o => Err(tr!("unbekannter Renderer {o:?}: möglich sind auto, opengl, vulkan oder software", "unknown renderer {o:?}: use auto, opengl, vulkan or software")),
        }
    }

    /// The SDL driver name to force; `None` lets SDL choose (`SDL_RENDER_DRIVER`, then its own order).
    fn driver(self) -> Option<&'static str> {
        match self {
            Choice::Auto => None,
            Choice::Opengl => Some("opengl"),
            Choice::Vulkan => Some("vulkan"),
            Choice::Software => Some("software"),
        }
    }
}

/// The request after precedence: `--renderer` beats `S4_RENDERER`. `Auto` (or neither set) passes no
/// name to SDL, so `SDL_RENDER_DRIVER` and then SDL's own order decide — exactly the behaviour before
/// this option existed. A forced choice beats `SDL_RENDER_DRIVER`, because SDL reads that variable
/// only when no name is passed.
pub fn choose(cli: Option<&str>, project_env: Option<&str>) -> Result<Choice, String> {
    match cli.or(project_env) {
        None => Ok(Choice::Auto),
        Some(s) => Choice::parse(s),
    }
}

/// What `--renderer`/`S4_RENDERER` asked for: a driver choice, or the `list` information query
/// (like `--display list`, which also works through its variable).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Request {
    Choose(Choice),
    /// `--renderer list`: print the available SDL render drivers and exit, before anything is set up.
    List,
}

/// Like `choose`, but recognises `list` first; the same precedence applies (`--renderer` beats
/// `S4_RENDERER`, so `--renderer vulkan` with `S4_RENDERER=list` is a choice, not a query).
pub fn request(cli: Option<&str>, project_env: Option<&str>) -> Result<Request, String> {
    match cli.or(project_env) {
        Some(s) if s.trim().eq_ignore_ascii_case("list") => Ok(Request::List),
        _ => choose(cli, project_env).map(Request::Choose),
    }
}

/// The names of the render drivers this SDL build provides
/// (`SDL_GetNumRenderDrivers`/`SDL_GetRenderDriver`; a static list, no `SDL_Init` needed).
pub fn drivers() -> Vec<String> {
    unsafe {
        (0..SDL_GetNumRenderDrivers())
            .filter_map(|i| {
                let p = SDL_GetRenderDriver(i);
                (!p.is_null()).then(|| CStr::from_ptr(p).to_string_lossy().into_owned())
            })
            .collect()
    }
}

/// The last SDL error text.
pub fn sdl_error() -> String {
    unsafe { CStr::from_ptr(SDL_GetError()).to_string_lossy().into_owned() }
}

/// The name of the renderer SDL actually created (`SDL_GetRendererName`).
pub unsafe fn name(renderer: *mut SDL_Renderer) -> String {
    unsafe {
        let p = SDL_GetRendererName(renderer);
        if p.is_null() { String::new() } else { CStr::from_ptr(p).to_string_lossy().into_owned() }
    }
}

/// Creates the renderer for `window` as requested.
///
/// `Auto` passes no name — the same call as before this option existed. A forced renderer that SDL
/// cannot create is an error, never a silent fallback to another backend: SDL tries only the named
/// driver, and the name SDL reports afterwards must match the request.
pub unsafe fn create(window: *mut SDL_Window, choice: Choice) -> Result<*mut SDL_Renderer, String> {
    unsafe {
        let cname = choice.driver().map(|d| std::ffi::CString::new(d).unwrap());
        let renderer = SDL_CreateRenderer(window, cname.as_ref().map_or(null(), |c| c.as_ptr()));
        if renderer.is_null() {
            let e = sdl_error();
            return Err(match choice.driver() {
                None => tr!("kein Renderer ließ sich erzeugen: {e}", "no renderer could be created: {e}"),
                Some(d) => tr!("der Renderer {d:?} ließ sich nicht erzeugen: {e}", "the renderer {d:?} could not be created: {e}"),
            });
        }
        if let Some(wanted) = choice.driver() {
            let active = name(renderer);
            if !active.eq_ignore_ascii_case(wanted) {
                SDL_DestroyRenderer(renderer);
                return Err(tr!(
                    "statt {wanted:?} ist {active:?} aktiv geworden; kein Ausweichen auf ein anderes Backend",
                    "instead of {wanted:?}, {active:?} became active; not falling back to another backend"
                ));
            }
        }
        Ok(renderer)
    }
}

// --- The texture format contract -------------------------------------------
//
// The guest publishes byte-wise RGBA8: every pixel is the four bytes R, G, B, A in memory order
// (`s4_host::present::Frame`). The front end uploads those bytes unchanged into a streaming texture,
// so the SDL format it requests must store a pixel exactly as R, G, B in memory order. On a
// little-endian host that is XBGR8888 (its 32-bit value 0xXXBBGGRR lies in memory as R, G, B, X; the
// guest's fourth byte is not used). The similarly named RGBA8888 would lie in memory as A, B, G, R
// and swap the colours — the contract test below guards exactly that confusion.

/// The texture format the front end requests for the guest's byte-wise RGBA frames.
#[cfg(target_endian = "little")]
pub const FRAME_FORMAT: SDL_PixelFormat = SDL_PIXELFORMAT_XBGR8888;
/// On a big-endian host the same memory byte sequence R, G, B, A is RGBA8888.
#[cfg(target_endian = "big")]
pub const FRAME_FORMAT: SDL_PixelFormat = SDL_PIXELFORMAT_RGBA8888;

/// The channel masks (R, G, B, A) of the 32-bit RGBA-family formats, as `SDL_pixels.h` defines them
/// (cross-checked against `SDL_GetMasksForPixelFormat` in the tests); a zero alpha mask marks an
/// unused fourth byte (X).
fn channel_masks(format: SDL_PixelFormat) -> Option<(u32, u32, u32, u32)> {
    const MASKS: &[(SDL_PixelFormat, (u32, u32, u32, u32))] = &[
        (SDL_PIXELFORMAT_RGBA8888, (0xff000000, 0x00ff0000, 0x0000ff00, 0x000000ff)),
        (SDL_PIXELFORMAT_BGRA8888, (0x0000ff00, 0x00ff0000, 0xff000000, 0x000000ff)),
        (SDL_PIXELFORMAT_ARGB8888, (0x00ff0000, 0x0000ff00, 0x000000ff, 0xff000000)),
        (SDL_PIXELFORMAT_ABGR8888, (0x000000ff, 0x0000ff00, 0x00ff0000, 0xff000000)),
        (SDL_PIXELFORMAT_RGBX8888, (0xff000000, 0x00ff0000, 0x0000ff00, 0)),
        (SDL_PIXELFORMAT_BGRX8888, (0x0000ff00, 0x00ff0000, 0xff000000, 0)),
        (SDL_PIXELFORMAT_XRGB8888, (0x00ff0000, 0x0000ff00, 0x000000ff, 0)),
        (SDL_PIXELFORMAT_XBGR8888, (0x000000ff, 0x0000ff00, 0x00ff0000, 0)),
    ];
    MASKS.iter().find(|(f, _)| *f == format).map(|(_, m)| *m)
}

/// The memory byte order of a 32-bit format on this host, as channel letters (`R`/`G`/`B`/`A`, `X`
/// for an unused byte): address offset 0 first. Derived from the masks — on little-endian the lowest
/// byte of the 32-bit value is stored first, on big-endian the highest.
fn memory_order(format: SDL_PixelFormat) -> Option<[u8; 4]> {
    let (r, g, b, a) = channel_masks(format)?;
    let mut out = [b'X'; 4];
    for byte in 0..4u32 {
        let shift = if cfg!(target_endian = "little") { 8 * byte } else { 8 * (3 - byte) };
        let m = 0xffu32 << shift;
        out[byte as usize] = if r & m != 0 {
            b'R'
        } else if g & m != 0 {
            b'G'
        } else if b & m != 0 {
            b'B'
        } else if a & m != 0 {
            b'A'
        } else {
            b'X'
        };
    }
    Some(out)
}

/// Whether a renderer's texture-format list contains `FRAME_FORMAT` natively. SDL does not fail when
/// it is missing: it silently substitutes a "closest" native format and converts every upload
/// (SDL_render.c, `GetClosestSupportedFormat`; the conversion is mask-based, so colours stay correct).
/// The front end reports the deviation at start-up instead of letting it pass silently.
pub fn accepts_frame_format(formats: &[SDL_PixelFormat]) -> bool {
    formats.iter().any(|f| *f == FRAME_FORMAT)
}

// --- State information about the active renderer ----------------------------

// The property names are the stable strings from SDL_render.h (sdl3-sys does not generate the
// `#define`s as constants).
const PROP_MAX_TEXTURE_SIZE: &CStr = c"SDL.renderer.max_texture_size";
const PROP_TEXTURE_FORMATS: &CStr = c"SDL.renderer.texture_formats";
const PROP_OUTPUT_COLORSPACE: &CStr = c"SDL.renderer.output_colorspace";
const PROP_VK_INSTANCE: &CStr = c"SDL.renderer.vulkan.instance";
const PROP_VK_SURFACE: &CStr = c"SDL.renderer.vulkan.surface";
const PROP_VK_PHYSICAL_DEVICE: &CStr = c"SDL.renderer.vulkan.physical_device";
const PROP_VK_GRAPHICS_QUEUE: &CStr = c"SDL.renderer.vulkan.graphics_queue_family_index";
const PROP_VK_PRESENT_QUEUE: &CStr = c"SDL.renderer.vulkan.present_queue_family_index";
const PROP_VK_SWAPCHAIN_IMAGE_COUNT: &CStr = c"SDL.renderer.vulkan.swapchain_image_count";

/// The spec-fixed prefix of `VkPhysicalDeviceProperties` (vulkan_core.h): the fields up to and
/// including `pipelineCacheUUID`, at their spec offsets (measured against the Khronos header bundled
/// with SDL 3.4.18, VK_HEADER_VERSION 282: deviceName at 20, pipelineCacheUUID at 276, prefix size
/// 292 — no padding anywhere, every field is 4-aligned).
#[repr(C)]
struct VkPhysicalDevicePropertiesPrefix {
    api_version: u32,
    driver_version: u32,
    vendor_id: u32,
    device_id: u32,
    device_type: u32,
    device_name: [u8; 256], // VK_MAX_PHYSICAL_DEVICE_NAME_SIZE
    pipeline_cache_uuid: [u8; 16], // VK_UUID_SIZE
}

/// The buffer `vkGetPhysicalDeviceProperties` writes into.
///
/// The call writes the FULL struct — prefix plus `VkPhysicalDeviceLimits` and
/// `VkPhysicalDeviceSparseProperties` — not just the prefix, so the buffer must hold all of it.
/// Measured against the Khronos header bundled with SDL 3.4.18 (VK_HEADER_VERSION 282):
/// `sizeof(VkPhysicalDeviceProperties)` = 824 bytes (limits at offset 296, sparseProperties at 800);
/// 4096 bytes leave a margin of almost 5x, which also covers newer headers with added limit fields.
/// `align(16)` matters: the full struct needs alignment 8 (it contains uint64 fields) and the prefix
/// alignment 4, while a plain `[u8; N]` only guarantees alignment 1 — casting that to the struct
/// pointer and writing/reading through it would be undefined behaviour.
#[repr(C, align(16))]
struct VulkanPropertiesBuffer([u8; 4096]);

/// Vulkan facts about the active renderer, as far as SDL's properties and a read-only
/// `vkGetPhysicalDeviceProperties` query report them. Handles themselves are never stored here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VulkanInfo {
    pub device_name: String,
    /// The raw `VkPhysicalDeviceType` value (0 other, 1 integrated, 2 discrete, 3 virtual, 4 cpu).
    pub device_type: u32,
    pub vendor_id: u32,
    pub device_id: u32,
    /// The raw `driverVersion`; its packing is vendor-specific (Mesa: major.minor.patch in bits
    /// 22/12/0), so it is reported as reported, not decoded.
    pub driver_version: u32,
    /// The raw `apiVersion` (spec packing: major/minor/patch in bits 22/12/0).
    pub api_version: u32,
    pub graphics_queue_family: i64,
    pub present_queue_family: i64,
    pub swapchain_image_count: i64,
    /// Whether SDL reports a surface for the renderer (the handle itself is never logged).
    pub surface: bool,
}

/// Everything the front end can ask SDL about the active renderer, without raw pointers.
/// (No `Debug` derive: the SDL binding types implement it only behind a feature.)
#[derive(Clone)]
pub struct Info {
    pub name: String,
    /// The render drivers this SDL build provides.
    pub drivers: Vec<String>,
    /// The real output size in pixels (`SDL_GetRenderOutputSize`).
    pub output: (i32, i32),
    /// The output size of the current target with logical presentation applied
    /// (`SDL_GetCurrentRenderOutputSize`).
    pub current_output: (i32, i32),
    /// The logical presentation (`SDL_GetRenderLogicalPresentation`), if any is in effect.
    pub logical: Option<(i32, i32, SDL_RendererLogicalPresentation)>,
    /// The current VSync setting (`SDL_GetRenderVSync`).
    pub vsync: i32,
    pub max_texture_size: i64,
    /// The texture formats the renderer accepts (`SDL.renderer.texture_formats`).
    pub texture_formats: Vec<SDL_PixelFormat>,
    /// The output colorspace as an `SDL_Colorspace` value (`SDL.renderer.output_colorspace`).
    pub output_colorspace: i64,
    /// Present only for the Vulkan renderer.
    pub vulkan: Option<VulkanInfo>,
}

/// The name of an `SDL_RendererLogicalPresentation` value for the trace.
pub fn logical_presentation_name(mode: SDL_RendererLogicalPresentation) -> &'static str {
    match mode.0 {
        0 => "disabled",
        1 => "stretch",
        2 => "letterbox",
        3 => "overscan",
        4 => "integer-scale",
        _ => "unknown",
    }
}

/// The name of an `SDL_Colorspace` value for the trace; unknown values stay numeric.
pub fn colorspace_name(value: i64) -> String {
    match value as u64 {
        0 => "unknown".into(),               // SDL_COLORSPACE_UNKNOWN
        0x120005a0 => "srgb".into(),         // SDL_COLORSPACE_SRGB
        0x12000500 => "srgb-linear".into(),  // SDL_COLORSPACE_SRGB_LINEAR
        0x12002600 => "hdr10".into(),        // SDL_COLORSPACE_HDR10
        0x220004c6 => "jpeg".into(),         // SDL_COLORSPACE_JPEG
        0x211018c6 => "bt601-limited".into(),// SDL_COLORSPACE_BT601_LIMITED
        o => format!("{o:#x}"),
    }
}

/// The name of a `VkPhysicalDeviceType` value for the trace.
pub fn device_type_name(device_type: u32) -> &'static str {
    match device_type {
        0 => "other",
        1 => "integrated-gpu",
        2 => "discrete-gpu",
        3 => "virtual-gpu",
        4 => "cpu",
        _ => "unknown",
    }
}

/// The major/minor/patch of a Vulkan `apiVersion` (spec packing: bits 22/12/0).
pub fn decode_api_version(version: u32) -> (u32, u32, u32) {
    (version >> 22, (version >> 12) & 0x3ff, version & 0xfff)
}

/// The name of a pixel format for the trace (`SDL_GetPixelFormatName`).
pub fn format_name(format: SDL_PixelFormat) -> String {
    unsafe {
        let p = SDL_GetPixelFormatName(format);
        if p.is_null() { format!("{:#x}", format.0) } else { CStr::from_ptr(p).to_string_lossy().into_owned() }
    }
}

/// The texture-format list a renderer reports (`SDL.renderer.texture_formats`, terminated by
/// `SDL_PIXELFORMAT_UNKNOWN`).
unsafe fn texture_formats(props: SDL_PropertiesID) -> Vec<SDL_PixelFormat> {
    unsafe {
        let ptr = SDL_GetPointerProperty(props, PROP_TEXTURE_FORMATS.as_ptr(), null_mut()) as *const SDL_PixelFormat;
        let mut out = Vec::new();
        if !ptr.is_null() {
            // The list is terminated by SDL_PIXELFORMAT_UNKNOWN; the bound only guards against a
            // broken driver, real lists are a dozen entries.
            for i in 0..1024 {
                let f = *ptr.add(i);
                if f == SDL_PIXELFORMAT_UNKNOWN {
                    break;
                }
                out.push(f);
            }
        }
        out
    }
}

/// The Vulkan facts of a renderer, or `None` when it is not the Vulkan renderer. The device
/// name/type/versions come from a read-only `vkGetPhysicalDeviceProperties` call, reached through
/// SDL's own Vulkan loader (`SDL_Vulkan_GetVkGetInstanceProcAddr`) on the instance and physical
/// device SDL selected — no Vulkan state is changed, and no handle is logged.
unsafe fn vulkan_info(props: SDL_PropertiesID) -> Option<VulkanInfo> {
    unsafe {
        let instance = SDL_GetPointerProperty(props, PROP_VK_INSTANCE.as_ptr(), null_mut());
        let physical = SDL_GetPointerProperty(props, PROP_VK_PHYSICAL_DEVICE.as_ptr(), null_mut());
        if instance.is_null() || physical.is_null() {
            return None;
        }
        let surface = SDL_GetNumberProperty(props, PROP_VK_SURFACE.as_ptr(), 0) != 0;
        let graphics_queue_family = SDL_GetNumberProperty(props, PROP_VK_GRAPHICS_QUEUE.as_ptr(), -1);
        let present_queue_family = SDL_GetNumberProperty(props, PROP_VK_PRESENT_QUEUE.as_ptr(), -1);
        let swapchain_image_count = SDL_GetNumberProperty(props, PROP_VK_SWAPCHAIN_IMAGE_COUNT.as_ptr(), -1);
        let (mut device_name, mut device_type, mut vendor_id, mut device_id, mut driver_version, mut api_version) =
            (String::new(), 0, 0, 0, 0, 0);
        if let Some(get_proc) = SDL_Vulkan_GetVkGetInstanceProcAddr() {
            let raw = get_proc(instance as VkInstance, c"vkGetPhysicalDeviceProperties".as_ptr());
            if let Some(f) = raw {
                let query: unsafe extern "system" fn(VkPhysicalDevice, *mut VkPhysicalDevicePropertiesPrefix) = std::mem::transmute(f);
                // Aligned buffer (see VulkanPropertiesBuffer): the call writes the full 824-byte
                // struct, we read back only the spec-fixed prefix.
                let mut buf = VulkanPropertiesBuffer([0; 4096]);
                query(physical as VkPhysicalDevice, buf.0.as_mut_ptr() as *mut VkPhysicalDevicePropertiesPrefix);
                let p = &*(buf.0.as_ptr() as *const VkPhysicalDevicePropertiesPrefix);
                api_version = p.api_version;
                driver_version = p.driver_version;
                vendor_id = p.vendor_id;
                device_id = p.device_id;
                device_type = p.device_type;
                let end = p.device_name.iter().position(|&b| b == 0).unwrap_or(p.device_name.len());
                device_name = String::from_utf8_lossy(&p.device_name[..end]).into_owned();
            }
        }
        Some(VulkanInfo {
            device_name,
            device_type,
            vendor_id,
            device_id,
            driver_version,
            api_version,
            graphics_queue_family,
            present_queue_family,
            swapchain_image_count,
            surface,
        })
    }
}

/// Everything SDL reports about the active renderer. Call on the thread that owns the renderer.
pub unsafe fn info(renderer: *mut SDL_Renderer) -> Info {
    unsafe {
        let props = SDL_GetRendererProperties(renderer);
        let (mut w, mut h) = (0, 0);
        SDL_GetRenderOutputSize(renderer, &mut w, &mut h);
        let (mut cw, mut ch) = (0, 0);
        SDL_GetCurrentRenderOutputSize(renderer, &mut cw, &mut ch);
        let (mut lw, mut lh, mut mode) = (0, 0, SDL_LOGICAL_PRESENTATION_DISABLED);
        let logical = SDL_GetRenderLogicalPresentation(renderer, &mut lw, &mut lh, &mut mode)
            .then_some((lw, lh, mode));
        let mut vsync = 0;
        SDL_GetRenderVSync(renderer, &mut vsync);
        Info {
            name: name(renderer),
            drivers: drivers(),
            output: (w, h),
            current_output: (cw, ch),
            logical,
            vsync,
            max_texture_size: SDL_GetNumberProperty(props, PROP_MAX_TEXTURE_SIZE.as_ptr(), -1),
            texture_formats: texture_formats(props),
            output_colorspace: SDL_GetNumberProperty(props, PROP_OUTPUT_COLORSPACE.as_ptr(), 0),
            vulkan: vulkan_info(props),
        }
    }
}

/// `S4_RENDERER_TRACE=1`: the detailed state of the active renderer at start-up (debug output,
/// English only). Raw handles never appear here.
pub fn trace(info: &Info) {
    eprintln!("renderer trace: active={}", info.name);
    eprintln!("renderer trace: drivers available: {}", info.drivers.join(", "));
    eprintln!(
        "renderer trace: output {}x{} px, current output {}x{} px",
        info.output.0, info.output.1, info.current_output.0, info.current_output.1
    );
    match info.logical {
        Some((w, h, mode)) => eprintln!("renderer trace: logical presentation {w}x{h} {}", logical_presentation_name(mode)),
        None => eprintln!("renderer trace: logical presentation none"),
    }
    eprintln!(
        "renderer trace: vsync={}, max texture size={}, output colorspace={} ({:#x})",
        info.vsync,
        info.max_texture_size,
        colorspace_name(info.output_colorspace),
        info.output_colorspace
    );
    let names: Vec<String> = info.texture_formats.iter().map(|f| format_name(*f)).collect();
    eprintln!("renderer trace: texture formats ({}): {}", names.len(), names.join(", "));
    eprintln!(
        "renderer trace: frame format {} (memory order {}) accepted: {}",
        format_name(FRAME_FORMAT),
        memory_order(FRAME_FORMAT).map(|o| String::from_utf8_lossy(&o).into_owned()).unwrap_or_else(|| "?".into()),
        accepts_frame_format(&info.texture_formats)
    );
    if let Some(v) = &info.vulkan {
        let (major, minor, patch) = decode_api_version(v.api_version);
        eprintln!(
            "renderer trace: vulkan device {:?} type {} vendor {:#06x} device {:#06x} driver {:#x} api {}.{}.{}",
            v.device_name,
            device_type_name(v.device_type),
            v.vendor_id,
            v.device_id,
            v.driver_version,
            major,
            minor,
            patch
        );
        eprintln!(
            "renderer trace: vulkan queues graphics={} present={}, swapchain images={}, surface present={}",
            v.graphics_queue_family, v.present_queue_family, v.swapchain_image_count, v.surface
        );
    }
}

/// `S4_RENDERER_TRACE=1`: the output state after a window/display event (debug output, English
/// only) — who owns the surface and swapchain is SDL; this only reads what SDL reports now.
pub unsafe fn trace_output(window: *mut SDL_Window, renderer: *mut SDL_Renderer, reason: &str) {
    unsafe {
        let info = info(renderer);
        let (mut ww, mut wh) = (0, 0);
        SDL_GetWindowSizeInPixels(window, &mut ww, &mut wh);
        let mode = SDL_GetCurrentDisplayMode(SDL_GetDisplayForWindow(window));
        let display = if mode.is_null() {
            "unknown".to_string()
        } else {
            format!("{}x{}@{:.2} Hz", (*mode).w, (*mode).h, (*mode).refresh_rate)
        };
        eprintln!(
            "renderer trace: {reason}: window {ww}x{wh} px, output {}x{} px, current {}x{} px, display {display}",
            info.output.0, info.output.1, info.current_output.0, info.current_output.1
        );
        if let Some(v) = &info.vulkan {
            eprintln!(
                "renderer trace: {reason}: vulkan swapchain images={}, surface present={}",
                v.swapchain_image_count, v.surface
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_values() {
        assert_eq!(Choice::parse(""), Ok(Choice::Auto));
        assert_eq!(Choice::parse("auto"), Ok(Choice::Auto));
        assert_eq!(Choice::parse(" Auto "), Ok(Choice::Auto));
        assert_eq!(Choice::parse("opengl"), Ok(Choice::Opengl));
        assert_eq!(Choice::parse("VULKAN"), Ok(Choice::Vulkan));
        assert_eq!(Choice::parse("software"), Ok(Choice::Software));
        for bad in ["gpu", "opengles2", "direct3d", "1", "auto vulkan", "vulkan software"] {
            assert!(Choice::parse(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn precedence_and_default() {
        // The command line beats the project variable, even with an explicit auto.
        assert_eq!(choose(Some("vulkan"), Some("software")), Ok(Choice::Vulkan));
        assert_eq!(choose(Some("auto"), Some("vulkan")), Ok(Choice::Auto));
        assert_eq!(choose(Some("opengl"), None), Ok(Choice::Opengl));
        // The project variable applies when the command line is silent.
        assert_eq!(choose(None, Some("software")), Ok(Choice::Software));
        assert_eq!(choose(None, Some("auto")), Ok(Choice::Auto));
        // Neither set: auto, which passes no name to SDL — SDL_RENDER_DRIVER and SDL's own order
        // decide, exactly as before this option existed.
        assert_eq!(choose(None, None), Ok(Choice::Auto));
        assert_eq!(Choice::Auto.driver(), None);
        assert_eq!(Choice::Opengl.driver(), Some("opengl"));
        assert_eq!(Choice::Vulkan.driver(), Some("vulkan"));
        assert_eq!(Choice::Software.driver(), Some("software"));
        // An invalid value is an error, whichever source it came from.
        assert!(choose(Some("bogus"), Some("vulkan")).is_err());
        assert!(choose(None, Some("bogus")).is_err());
    }

    #[test]
    fn list_query() {
        // `list` is a query, not a driver name, and follows the same precedence.
        assert_eq!(request(Some("list"), None), Ok(Request::List));
        assert_eq!(request(Some(" List "), None), Ok(Request::List));
        assert_eq!(request(None, Some("list")), Ok(Request::List));
        assert_eq!(request(Some("list"), Some("vulkan")), Ok(Request::List));
        // The command line beats the variable in both directions.
        assert_eq!(request(Some("vulkan"), Some("list")), Ok(Request::Choose(Choice::Vulkan)));
        assert_eq!(request(Some("auto"), Some("list")), Ok(Request::Choose(Choice::Auto)));
        assert_eq!(request(None, None), Ok(Request::Choose(Choice::Auto)));
        assert_eq!(request(Some("opengl"), None), Ok(Request::Choose(Choice::Opengl)));
        // Anything else invalid stays an error.
        assert!(request(Some("bogus"), None).is_err());
        assert!(request(None, Some("bogus")).is_err());
    }

    #[test]
    fn frame_format_memory_order() {
        // The contract: the guest's byte-wise RGBA must land in R, G, B memory order.
        #[cfg(target_endian = "little")]
        {
            assert_eq!(memory_order(FRAME_FORMAT), Some([b'R', b'G', b'B', b'X']));
            // SDL_PIXELFORMAT_RGBA32 aliases ABGR8888 here and would also match byte-wise RGBA.
            assert_eq!(memory_order(SDL_PIXELFORMAT_ABGR8888), Some([b'R', b'G', b'B', b'A']));
            // The similarly named RGBA8888 lies in memory as A, B, G, R and would swap colours.
            assert_eq!(memory_order(SDL_PIXELFORMAT_RGBA8888), Some([b'A', b'B', b'G', b'R']));
            assert_eq!(memory_order(SDL_PIXELFORMAT_BGRA8888), Some([b'A', b'R', b'G', b'B']));
        }
        #[cfg(target_endian = "big")]
        {
            assert_eq!(memory_order(FRAME_FORMAT), Some([b'R', b'G', b'B', b'A']));
            assert_eq!(memory_order(SDL_PIXELFORMAT_XBGR8888), Some([b'X', b'B', b'G', b'R']));
        }
        // Formats outside the table have no derived order.
        assert_eq!(memory_order(SDL_PIXELFORMAT_UNKNOWN), None);
    }

    #[test]
    fn frame_format_acceptance() {
        assert!(accepts_frame_format(&[FRAME_FORMAT]));
        assert!(accepts_frame_format(&[SDL_PIXELFORMAT_ARGB8888, FRAME_FORMAT, SDL_PIXELFORMAT_RGBA8888]));
        // A list without the frame format is a visible deviation, not a silent colour swap.
        assert!(!accepts_frame_format(&[]));
        assert!(!accepts_frame_format(&[SDL_PIXELFORMAT_RGBA8888, SDL_PIXELFORMAT_BGRA8888]));
        assert!(!accepts_frame_format(&[SDL_PIXELFORMAT_UNKNOWN]));
    }

    #[test]
    fn masks_match_sdl() {
        // The hard-coded table mirrors SDL_pixels.h; check it against SDL itself.
        for f in [
            SDL_PIXELFORMAT_RGBA8888,
            SDL_PIXELFORMAT_BGRA8888,
            SDL_PIXELFORMAT_ARGB8888,
            SDL_PIXELFORMAT_ABGR8888,
            SDL_PIXELFORMAT_RGBX8888,
            SDL_PIXELFORMAT_BGRX8888,
            SDL_PIXELFORMAT_XRGB8888,
            SDL_PIXELFORMAT_XBGR8888,
        ] {
            let (mut bpp, mut r, mut g, mut b, mut a) = (0, 0, 0, 0, 0);
            assert!(unsafe { SDL_GetMasksForPixelFormat(f, &mut bpp, &mut r, &mut g, &mut b, &mut a) });
            assert_eq!(bpp, 32);
            assert_eq!(channel_masks(f), Some((r, g, b, a)), "{:#x}", f.0);
        }
    }

    #[test]
    fn vulkan_properties_buffer_layout() {
        // The buffer must hold the full struct the call writes and be aligned for the prefix we
        // read back; casting a merely byte-aligned array to the struct pointer would be UB.
        assert_eq!(std::mem::size_of::<VulkanPropertiesBuffer>(), 4096);
        assert_eq!(std::mem::align_of::<VulkanPropertiesBuffer>(), 16);
        assert!(std::mem::align_of::<VulkanPropertiesBuffer>() >= std::mem::align_of::<VkPhysicalDevicePropertiesPrefix>());
        // Measured against the Khronos header bundled with SDL 3.4.18 (VK_HEADER_VERSION 282):
        // the full VkPhysicalDeviceProperties is 824 bytes with alignment 8, so 4096 bytes hold it
        // with a wide margin and align(16) covers both the full struct (8) and the prefix (4).
        assert!(std::mem::size_of::<VulkanPropertiesBuffer>() >= 824);
        // The prefix fields sit at their spec offsets, with no padding before deviceName.
        assert_eq!(std::mem::size_of::<VkPhysicalDevicePropertiesPrefix>(), 292);
        assert_eq!(std::mem::align_of::<VkPhysicalDevicePropertiesPrefix>(), 4);
        assert_eq!(std::mem::offset_of!(VkPhysicalDevicePropertiesPrefix, device_type), 16);
        assert_eq!(std::mem::offset_of!(VkPhysicalDevicePropertiesPrefix, device_name), 20);
        assert_eq!(std::mem::offset_of!(VkPhysicalDevicePropertiesPrefix, pipeline_cache_uuid), 276);
    }

    #[test]
    fn decoders() {
        assert_eq!(logical_presentation_name(SDL_LOGICAL_PRESENTATION_DISABLED), "disabled");
        assert_eq!(logical_presentation_name(SDL_LOGICAL_PRESENTATION_LETTERBOX), "letterbox");
        assert_eq!(logical_presentation_name(SDL_LOGICAL_PRESENTATION_INTEGER_SCALE), "integer-scale");
        assert_eq!(logical_presentation_name(SDL_RendererLogicalPresentation(99)), "unknown");
        assert_eq!(colorspace_name(0), "unknown");
        assert_eq!(colorspace_name(0x120005a0), "srgb");
        assert_eq!(colorspace_name(0x12000500), "srgb-linear");
        assert_eq!(colorspace_name(0x12002600), "hdr10");
        assert_eq!(colorspace_name(0xdead), "0xdead");
        assert_eq!(device_type_name(2), "discrete-gpu");
        assert_eq!(device_type_name(4), "cpu");
        assert_eq!(device_type_name(99), "unknown");
        // Vulkan spec packing: 1.4.363 = (1 << 22) | (4 << 12) | 363.
        assert_eq!(decode_api_version((1 << 22) | (4 << 12) | 363), (1, 4, 363));
        assert_eq!(decode_api_version(0), (0, 0, 0));
    }
}
