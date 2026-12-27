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

use std::ffi::{c_void, CStr};
use std::ptr::{null, null_mut};

use sdl3_sys::everything::*;

use crate::lang::{say, tr};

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
    /// The SDL_GPU renderer (SDL_RENDER_DRIVER=gpu); on Linux a Vulkan-based backend (AP 3.5).
    Gpu,
    Software,
}

impl Choice {
    /// `auto|opengl|vulkan|gpu|software`; an empty value means `auto`.
    pub fn parse(s: &str) -> Result<Choice, String> {
        match s.trim().to_ascii_lowercase().as_str() {
            "" | "auto" => Ok(Choice::Auto),
            "opengl" => Ok(Choice::Opengl),
            "vulkan" => Ok(Choice::Vulkan),
            "gpu" => Ok(Choice::Gpu),
            "software" => Ok(Choice::Software),
            o => Err(tr!("unbekannter Renderer {o:?}: möglich sind auto, opengl, vulkan, gpu oder software", "unknown renderer {o:?}: use auto, opengl, vulkan, gpu or software")),
        }
    }

    /// The SDL driver name to force; `None` lets SDL choose (`SDL_RENDER_DRIVER`, then its own order).
    fn driver(self) -> Option<&'static str> {
        match self {
            Choice::Auto => None,
            Choice::Opengl => Some("opengl"),
            Choice::Vulkan => Some("vulkan"),
            Choice::Gpu => Some("gpu"),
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
// (`s4_host::present::Frame`), the fourth byte 255. The front end uploads those bytes unchanged
// into a streaming texture, so the SDL format it requests must store a pixel exactly as R, G, B
// in memory order. Two 32-bit formats qualify on a little-endian host:
// - ABGR8888: its 32-bit value 0xAABBGGRR lies in memory as R, G, B, A — the full guest byte
//   sequence including the alpha byte (PREFERRED_FRAME_FORMAT, AP 3.5).
// - XBGR8888: 0xXXBBGGRR lies in memory as R, G, B, X — the guest's fourth byte lands in an
//   unused byte (FRAME_FORMAT, the contractual fallback).
// The similarly named RGBA8888 would lie in memory as A, B, G, R and swap the colours — the
// contract test below guards exactly that confusion. Which of the two the front end requests
// depends on the active renderer's native format list (select_frame_format): the preferred format
// when the renderer lists it natively (no per-upload conversion), otherwise the contractual
// fallback, which SDL then silently substitutes with a "closest" native format and converts on
// every upload — reported visibly at start-up instead of passing silently.

/// The texture format the front end requests for the guest's byte-wise RGBA frames when no
/// better native choice exists (the contractual fallback).
#[cfg(target_endian = "little")]
pub const FRAME_FORMAT: SDL_PixelFormat = SDL_PIXELFORMAT_XBGR8888;
/// On a big-endian host the same memory byte sequence R, G, B, A is RGBA8888.
#[cfg(target_endian = "big")]
pub const FRAME_FORMAT: SDL_PixelFormat = SDL_PIXELFORMAT_RGBA8888;

/// The preferred upload format (AP 3.5): on little-endian ABGR8888, whose memory order R, G, B, A
/// matches the guest's byte sequence exactly — alpha byte included — and which the Vulkan renderer
/// (unlike XBGR8888) lists natively, avoiding SDL's per-upload conversion there. On big-endian it
/// is RGBA8888, the same format as the fallback. Chosen per renderer by [`select_frame_format`]
/// only when the renderer lists it natively.
#[cfg(target_endian = "little")]
pub const PREFERRED_FRAME_FORMAT: SDL_PixelFormat = SDL_PIXELFORMAT_ABGR8888;
/// On a big-endian host the memory sequence R, G, B, A is RGBA8888 (identical to the fallback).
#[cfg(target_endian = "big")]
pub const PREFERRED_FRAME_FORMAT: SDL_PixelFormat = SDL_PIXELFORMAT_RGBA8888;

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

/// The upload format for a renderer's native format list (AP 3.5), as `(format, native)`:
/// [`PREFERRED_FRAME_FORMAT`] when the renderer lists it natively — the upload then needs no
/// conversion — otherwise the contractual [`FRAME_FORMAT`]. `native` says whether the returned
/// format itself is in the list; when it is not, SDL substitutes a closest native format and
/// converts every upload (colours stay correct, mask-based), and the front end reports that
/// visibly. Pure function over the reported list, unit-tested with synthetic lists.
pub fn select_frame_format(formats: &[SDL_PixelFormat]) -> (SDL_PixelFormat, bool) {
    if formats.iter().any(|f| *f == PREFERRED_FRAME_FORMAT) {
        (PREFERRED_FRAME_FORMAT, true)
    } else {
        (FRAME_FORMAT, accepts_frame_format(formats))
    }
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
// SDL_GPU renderer (AP 3.5): the device pointer property SDL_render_gpu.c sets, and the device
// property strings SDL_gpu.h defines (SDL_GetGPUDeviceProperties, available since SDL 3.4.0).
const PROP_GPU_DEVICE: &CStr = c"SDL.renderer.gpu.device";
const PROP_GPU_DEVICE_NAME: &CStr = c"SDL.gpu.device.name";
const PROP_GPU_DRIVER_NAME: &CStr = c"SDL.gpu.device.driver_name";
const PROP_GPU_DRIVER_VERSION: &CStr = c"SDL.gpu.device.driver_version";
const PROP_GPU_DRIVER_INFO: &CStr = c"SDL.gpu.device.driver_info";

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

/// SDL_GPU facts about the active renderer (AP 3.5), as far as SDL's own GPU API reports them:
/// the backend driver name (`SDL_GetGPUDeviceDriver`) and the device property strings
/// (`SDL_GetGPUDeviceProperties`: name, driver name, driver version, driver info). The strings
/// are driver-reported and unstandardised (SDL_gpu.h says so itself); they are logged as
/// reported, never parsed. The device handle itself is never stored or logged.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GpuInfo {
    /// The SDL_GPU backend driver, e.g. "vulkan" on Linux.
    pub driver: String,
    /// `SDL.gpu.device.name`, e.g. the Vulkan deviceName ("AMD Radeon RX Vega (RADV VEGA10)").
    pub device_name: String,
    /// `SDL.gpu.device.driver_name`.
    pub driver_name: String,
    /// `SDL.gpu.device.driver_version`.
    pub driver_version: String,
    /// `SDL.gpu.device.driver_info`.
    pub driver_info: String,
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
    /// Present only for the SDL_GPU renderer (AP 3.5).
    pub gpu: Option<GpuInfo>,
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
                // The C function writes the FULL 824-byte struct, so the out parameter is typed
                // as *mut c_void here (not as the prefix pointer); the aligned 4096-byte buffer
                // (see VulkanPropertiesBuffer) holds the full write, and we read back only the
                // spec-fixed prefix.
                let query: unsafe extern "system" fn(VkPhysicalDevice, *mut c_void) = std::mem::transmute(f);
                let mut buf = VulkanPropertiesBuffer([0; 4096]);
                query(physical as VkPhysicalDevice, buf.0.as_mut_ptr() as *mut c_void);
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

/// The SDL_GPU facts of a renderer, or `None` when it is not the SDL_GPU renderer. Reached through
/// the device pointer property SDL_render_gpu.c sets on the renderer; all queries are read-only
/// (`SDL_GetGPUDeviceDriver`, `SDL_GetGPUDeviceProperties` string properties). No handle is stored
/// or logged; unset strings stay empty.
unsafe fn gpu_info(props: SDL_PropertiesID) -> Option<GpuInfo> {
    unsafe {
        let device = SDL_GetPointerProperty(props, PROP_GPU_DEVICE.as_ptr(), null_mut()) as *mut SDL_GPUDevice;
        if device.is_null() {
            return None;
        }
        let text = |p: *const std::ffi::c_char| -> String {
            if p.is_null() { String::new() } else { CStr::from_ptr(p).to_string_lossy().into_owned() }
        };
        let driver = text(SDL_GetGPUDeviceDriver(device));
        let dp = SDL_GetGPUDeviceProperties(device);
        let prop = |name: &CStr| -> String {
            if dp == 0 { String::new() } else { text(SDL_GetStringProperty(dp, name.as_ptr(), null())) }
        };
        Some(GpuInfo {
            driver,
            device_name: prop(PROP_GPU_DEVICE_NAME),
            driver_name: prop(PROP_GPU_DRIVER_NAME),
            driver_version: prop(PROP_GPU_DRIVER_VERSION),
            driver_info: prop(PROP_GPU_DRIVER_INFO),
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
            gpu: gpu_info(props),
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
    let (selected, native) = select_frame_format(&info.texture_formats);
    eprintln!(
        "renderer trace: frame format {} (memory order {}) selected, native: {} (preferred {} listed: {})",
        format_name(selected),
        memory_order(selected).map(|o| String::from_utf8_lossy(&o).into_owned()).unwrap_or_else(|| "?".into()),
        native,
        format_name(PREFERRED_FRAME_FORMAT),
        info.texture_formats.iter().any(|f| *f == PREFERRED_FRAME_FORMAT)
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
    if let Some(g) = &info.gpu {
        eprintln!(
            "renderer trace: gpu backend driver {:?}, device {:?}, driver name {:?}, driver version {:?}, driver info {:?}",
            g.driver, g.device_name, g.driver_name, g.driver_version, g.driver_info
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

// --- Robustness: cleanup state, fallback policy, failure bound (AP 3.4) --------------------
//
// Everything in this section is pure state and policy — no SDL handles — so the rules the front
// end runs by are unit-testable. `App` in main.rs mirrors its real handles with them.

/// A presentation-side resource, in dependency order: a texture belongs to its renderer, a
/// renderer to its window. Teardown must go texture → renderer → window, creation the other way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Resource {
    Texture,
    Renderer,
    Window,
}

/// Which presentation-side resources are currently held. Pure state without SDL handles; `App`
/// mirrors its real pointers with it. `Holdings` guards the state transitions (create/destroy
/// order and double operations are refused as errors, and the `App` create sites turn a refused
/// transition into a loud `expect` panic); the SDL pointers themselves remain in `App`, and the
/// cursor is protected separately by its null check.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Holdings {
    texture: bool,
    renderer: bool,
    window: bool,
}

impl Holdings {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn holds(&self, r: Resource) -> bool {
        match r {
            Resource::Texture => self.texture,
            Resource::Renderer => self.renderer,
            Resource::Window => self.window,
        }
    }

    /// Marks `r` as created. Error when it is already held (double creation) or its parent is
    /// missing: a texture needs its renderer, a renderer its window.
    pub fn create(&mut self, r: Resource) -> Result<(), &'static str> {
        if self.holds(r) {
            return Err("resource created twice");
        }
        match r {
            Resource::Texture if !self.renderer => return Err("texture without renderer"),
            Resource::Renderer if !self.window => return Err("renderer without window"),
            _ => {}
        }
        match r {
            Resource::Texture => self.texture = true,
            Resource::Renderer => self.renderer = true,
            Resource::Window => self.window = true,
        }
        Ok(())
    }

    /// Marks `r` as destroyed. Error when it is not held (double destruction) or a dependent is
    /// still alive: the renderer while its texture lives, the window while its renderer lives.
    pub fn destroy(&mut self, r: Resource) -> Result<(), &'static str> {
        if !self.holds(r) {
            return Err("resource destroyed twice");
        }
        match r {
            Resource::Renderer if self.texture => return Err("renderer destroyed before its texture"),
            Resource::Window if self.renderer => return Err("window destroyed before its renderer"),
            _ => {}
        }
        match r {
            Resource::Texture => self.texture = false,
            Resource::Renderer => self.renderer = false,
            Resource::Window => self.window = false,
        }
        Ok(())
    }
}

/// The controlled fallback order after `auto`: explicit driver names, each tried at most once,
/// ending with the software path that stays the reference and fallback (AGENTS.md). OpenGL comes
/// first because it is the observed working default on the reference system; the chain is finite,
/// so there is no endless recursion. A forced renderer never falls back (AP 3.2).
///
/// AP 3.5 places `gpu` (the SDL_GPU renderer) between vulkan and software: it mirrors SDL's own
/// static driver order (opengl, opengles2, vulkan, gpu, software), keeps the relative order of the
/// three established backends unchanged, and leaves software last as the reference. The chain only
/// runs after a real creation or draw failure of `auto` — the successful default path passes no
/// name to SDL and is unchanged. On the reference system the SDL_GPU renderer proved reliable
/// (external probe, see EVIDENZREGISTER S3-RENDERER-GPU); if it fails inside the chain, the chain
/// simply continues to software.
pub const FALLBACK_ORDER: [Choice; 4] = [Choice::Opengl, Choice::Vulkan, Choice::Gpu, Choice::Software];

/// The next backend to try after a failure, given the original request and what has been tried so
/// far (the initial `auto` attempt, which passed no name, counts as tried). `None` means no further
/// attempt: a forced renderer never falls back, and the chain is exhausted after its last entry.
pub fn next_fallback(requested: Choice, tried: &[Choice]) -> Option<Choice> {
    match requested {
        Choice::Auto => FALLBACK_ORDER.iter().copied().find(|c| !tried.contains(c)),
        _ => None,
    }
}

/// Maps the name of an active SDL renderer to a fallback-chain entry, if it is one. Backends
/// outside the chain (`opengles2`, ...) are not chain entries and are never re-tried by name;
/// `gpu` is a chain entry since AP 3.5, so an active SDL_GPU renderer is marked as tried.
pub fn choice_of_name(name: &str) -> Option<Choice> {
    FALLBACK_ORDER.iter().copied().find(|c| c.driver().is_some_and(|d| d.eq_ignore_ascii_case(name.trim())))
}

/// Records `c` as tried, unless it already is. Keeps the tried-list free of duplicates so the
/// fallback chain stays finite and each backend is attempted at most once.
pub fn mark_tried(tried: &mut Vec<Choice>, c: Choice) {
    if !tried.contains(&c) {
        tried.push(c);
    }
}

/// How many consecutive failed draws trigger the failure policy before it acts.
pub const DRAW_FAILURE_LIMIT: u32 = 5;

/// Counts consecutive failed draws and resets on success. Pure policy: below the limit a failure
/// is reported and the draw is skipped; at the limit the caller acts (controlled fallback for
/// `auto`, clear error and exit for a forced renderer). Consecutive counting, not a total, so a
/// recovered renderer is not punished for old errors.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FailureGuard {
    limit: u32,
    consecutive: u32,
}

impl FailureGuard {
    pub fn new(limit: u32) -> Self {
        FailureGuard { limit: limit.max(1), consecutive: 0 }
    }

    /// Records one failed draw; returns `(first, limit_reached)` — `first` marks the first failure
    /// of a streak (for the one bilingual report), `limit_reached` when the policy must act.
    pub fn failure(&mut self) -> (bool, bool) {
        self.consecutive += 1;
        (self.consecutive == 1, self.consecutive >= self.limit)
    }

    /// Records a successful draw; the streak is over.
    pub fn success(&mut self) {
        self.consecutive = 0;
    }

    pub fn consecutive(&self) -> u32 {
        self.consecutive
    }
}

// --- Vulkan validation layer (AP 3.4, opt-in) ------------------------------------------------

/// The Khronos validation layer `S4_RENDERER_VALIDATE=1` asks for.
pub const VALIDATION_LAYER: &str = "VK_LAYER_KHRONOS_validation";

/// Whether validation was requested: `S4_RENDERER_VALIDATE` is set and not `0`.
pub fn validate_requested() -> bool {
    std::env::var("S4_RENDERER_VALIDATE").is_ok_and(|v| v.trim() != "0" && !v.trim().is_empty())
}

/// The outcome of [`validation_env_setup`], for the report after SDL is up.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValidationState {
    /// `S4_RENDERER_VALIDATE` asked for validation.
    pub requested: bool,
    /// The renderer choice can create a Vulkan instance (`auto` or `vulkan`).
    pub applicable: bool,
    /// This setup set `VK_INSTANCE_LAYERS` itself (it was unset or empty).
    pub set_by_us: bool,
    /// The user had set `VK_INSTANCE_LAYERS` already; that value wins and stays untouched.
    pub user_value: Option<String>,
}

/// Opt-in for the Vulkan validation layer: when `S4_RENDERER_VALIDATE=1` and the renderer choice
/// can reach Vulkan, sets `VK_INSTANCE_LAYERS=VK_LAYER_KHRONOS_validation` so the loader enables
/// the layer when SDL creates the Vulkan instance inside `SDL_CreateRenderer`. An existing
/// `VK_INSTANCE_LAYERS` is a user setting and is never overwritten.
///
/// Must run on the main thread BEFORE `SDL_Init` and before the guest thread is spawned.
/// SAFETY (Rust 2024): `std::env::set_var` is unsafe because the process environment is shared
/// with all threads; at this point in `main` no other thread exists (none spawned yet, SDL not
/// initialized), so no concurrent environment access is possible. No environment variable is
/// written anywhere else in the program.
pub fn validation_env_setup(choice: Choice) -> ValidationState {
    let requested = validate_requested();
    let applicable = matches!(choice, Choice::Auto | Choice::Vulkan);
    let user_value = std::env::var("VK_INSTANCE_LAYERS").ok().filter(|v| !v.trim().is_empty());
    let mut set_by_us = false;
    if requested && applicable && user_value.is_none() {
        // SAFETY: see the function doc — main thread, before SDL_Init and before any thread exists.
        unsafe { std::env::set_var("VK_INSTANCE_LAYERS", VALIDATION_LAYER) };
        set_by_us = true;
    }
    ValidationState { requested, applicable, set_by_us, user_value }
}

/// `VkLayerProperties` (vulkan_core.h): `layerName[256]`, `specVersion`, `implementationVersion`,
/// `description[256]` — 520 bytes, alignment 4 (layout test below).
#[repr(C)]
struct VkLayerProperties {
    layer_name: [u8; 256],
    spec_version: u32,
    implementation_version: u32,
    description: [u8; 256],
}

/// VkResult values the enumeration retry policy distinguishes (vulkan_core.h).
pub const VK_SUCCESS: i32 = 0;
pub const VK_INCOMPLETE: i32 = 5;
/// Bounded attempts against a layer list that keeps growing between count and fill query.
pub const LAYER_QUERY_MAX_ATTEMPTS: u32 = 5;

/// One step of the bounded enumeration policy (pure, unit-testable). `result` is the VkResult of
/// one `vkEnumerateInstanceLayerProperties` call, `count` the count it reported (in/out
/// parameter), `attempt` the 1-based attempt number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QueryStep {
    /// VK_SUCCESS: use this many entries (count query: allocate; fill query: read them).
    Use(u32),
    /// VK_INCOMPLETE while attempts remain: the list grew, retry with the updated count.
    Retry,
    /// Anything else — another error, or VK_INCOMPLETE once the attempts are spent: the query
    /// failed. That is not evidence that a layer is missing.
    Failed,
}

/// The pure retry decision for one enumerate call.
pub fn layer_query_step(result: i32, count: u32, attempt: u32) -> QueryStep {
    match result {
        VK_SUCCESS => QueryStep::Use(count),
        VK_INCOMPLETE if attempt < LAYER_QUERY_MAX_ATTEMPTS => QueryStep::Retry,
        _ => QueryStep::Failed,
    }
}

/// Whether the Vulkan loader knows a layer of this name, checked read-only through SDL's own
/// loader (`vkEnumerateInstanceLayerProperties`, reached via `SDL_Vulkan_GetVkGetInstanceProcAddr`
/// with a null instance — valid for this global command before any instance exists).
///
/// Result meaning: `Some(true)`/`Some(false)` answer the presence question from a completed
/// enumeration (a missing layer is `Some(false)`); `None` means the loader or the query itself
/// failed (loader not loadable, no entry point, or a VkResult error / endlessly growing list) —
/// `None` is never reported as "layer not installed". The enumeration retries VK_INCOMPLETE with
/// the updated count, bounded by [`LAYER_QUERY_MAX_ATTEMPTS`]. No instance is created and no
/// Vulkan state changes.
pub fn vulkan_layer_present(wanted: &str) -> Option<bool> {
    unsafe {
        if !SDL_Vulkan_LoadLibrary(null()) {
            return None;
        }
        let get_proc = SDL_Vulkan_GetVkGetInstanceProcAddr()?;
        let raw = get_proc(null_mut(), c"vkEnumerateInstanceLayerProperties".as_ptr())?;
        let enumerate: unsafe extern "system" fn(*mut u32, *mut VkLayerProperties) -> i32 = std::mem::transmute(raw);
        let mut attempt = 0u32;
        loop {
            attempt += 1;
            let mut count: u32 = 0;
            let n = match layer_query_step(enumerate(&mut count, null_mut()), count, attempt) {
                QueryStep::Retry => continue,
                QueryStep::Failed => return None,
                QueryStep::Use(n) => n,
            };
            if n == 0 {
                return Some(false);
            }
            let mut props: Vec<VkLayerProperties> = (0..n)
                .map(|_| VkLayerProperties { layer_name: [0; 256], spec_version: 0, implementation_version: 0, description: [0; 256] })
                .collect();
            let mut filled = n;
            match layer_query_step(enumerate(&mut filled, props.as_mut_ptr()), filled, attempt) {
                QueryStep::Retry => continue,
                QueryStep::Failed => return None,
                QueryStep::Use(written) => {
                    props.truncate((written as usize).min(props.len()));
                    return Some(props.iter().any(|p| {
                        let end = p.layer_name.iter().position(|&b| b == 0).unwrap_or(p.layer_name.len());
                        &p.layer_name[..end] == wanted.as_bytes()
                    }));
                }
            }
        }
    }
}

/// Who requests the validation layer, given the setup state: the project opt-in, a user setting
/// that already includes the layer — or nobody, because a user setting without the layer wins
/// and suppresses the request (it is never overwritten). `None` when validation was not
/// requested or the renderer choice cannot reach Vulkan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValidationRequest {
    OptIn,
    UserSetting,
    SuppressedByUser,
}

/// The pure decision behind [`validation_report`], unit-testable without SDL or the environment.
pub fn validation_request(state: &ValidationState) -> Option<ValidationRequest> {
    if !state.requested || !state.applicable {
        return None;
    }
    if state.set_by_us {
        return Some(ValidationRequest::OptIn);
    }
    match &state.user_value {
        // Diagnostic parsing only: both list separators are recognised (':' on Linux, ';' in
        // Windows-style lists); this is not a platform promise.
        Some(v) if v.split([';', ':']).any(|n| n.trim() == VALIDATION_LAYER) => Some(ValidationRequest::UserSetting),
        Some(_) => Some(ValidationRequest::SuppressedByUser),
        None => None,
    }
}

/// Reports the validation state after `SDL_Init`: bilingually (`say!`) what was requested and
/// whether the layer is present, and in detail under `S4_RENDERER_TRACE`. A missing layer is
/// reported as "no validation takes place" — validation is never claimed without the layer; a
/// real layer run additionally needs the layer installed (or `VK_LAYER_PATH` pointing at it).
pub fn validation_report(state: &ValidationState) {
    let trace = std::env::var_os("S4_RENDERER_TRACE").is_some();
    if trace {
        eprintln!(
            "renderer trace: validation requested={} applicable={} set_by_us={} user VK_INSTANCE_LAYERS={:?}",
            state.requested, state.applicable, state.set_by_us, state.user_value
        );
    }
    match validation_request(state) {
        None => return,
        Some(ValidationRequest::SuppressedByUser) => {
            let v = state.user_value.as_deref().unwrap_or("");
            say!(
                "VK_INSTANCE_LAYERS ist bereits auf {v:?} gesetzt; die Nutzervorgabe bleibt unverändert, die Validierungsschicht wird nicht angefordert",
                "VK_INSTANCE_LAYERS is already set to {v:?}; the user setting stays unchanged, the validation layer is not requested"
            );
            if trace {
                eprintln!("renderer trace: validation layer not requested (user VK_INSTANCE_LAYERS wins)");
            }
            return;
        }
        Some(ValidationRequest::UserSetting) => {
            let v = state.user_value.as_deref().unwrap_or("");
            say!(
                "VK_INSTANCE_LAYERS ist bereits auf {v:?} gesetzt und enthält die Validierungsschicht; die Nutzervorgabe bleibt unverändert",
                "VK_INSTANCE_LAYERS is already set to {v:?} and includes the validation layer; the user setting stays unchanged"
            );
        }
        Some(ValidationRequest::OptIn) => {}
    }
    match vulkan_layer_present(VALIDATION_LAYER) {
        Some(true) => {
            say!(
                "Vulkan-Validierung: Schicht {VALIDATION_LAYER} ist vorhanden und wird über VK_INSTANCE_LAYERS angefordert",
                "vulkan validation: layer {VALIDATION_LAYER} is present and requested via VK_INSTANCE_LAYERS"
            );
            if trace {
                eprintln!("renderer trace: validation layer {VALIDATION_LAYER} present: true");
            }
        }
        Some(false) => {
            say!(
                "S4_RENDERER_VALIDATE=1, aber die Vulkan-Validierungsschicht {VALIDATION_LAYER} ist nicht installiert; es findet keine Validierung statt (Validierungsschicht-Paket installieren oder VK_LAYER_PATH auf ihr Verzeichnis setzen)",
                "S4_RENDERER_VALIDATE=1, but the Vulkan validation layer {VALIDATION_LAYER} is not installed; no validation takes place (install the validation layer package or point VK_LAYER_PATH at its directory)"
            );
            if trace {
                eprintln!("renderer trace: validation layer {VALIDATION_LAYER} present: false");
            }
        }
        None => {
            say!(
                "S4_RENDERER_VALIDATE=1, aber die Präsenz der Validierungsschicht ließ sich nicht prüfen (Vulkan-Lader oder Schicht-Abfrage fehlgeschlagen); es wird keine Validierung behauptet",
                "S4_RENDERER_VALIDATE=1, but the presence of the validation layer could not be checked (Vulkan loader or layer query failed); no validation is claimed"
            );
        }
    }
}

// --- Injected present failures (test hook, never an observed error) ---------------------------

/// Test hook `S4_RENDERER_INJECT_PRESENT_FAIL`: makes selected `SDL_RenderPresent` calls report a
/// failure that never happened — an INJECTED error to exercise the failure policy, never an
/// observed one (device lost / outdated swapchain have not been observed on the reference system).
/// Value: a 1-based present number `n` or an inclusive range `a-b`, counted process-wide.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PresentInjection {
    first: u32,
    last: u32,
    seen: u32,
}

impl PresentInjection {
    pub fn from_env() -> Self {
        Self::parse(&std::env::var("S4_RENDERER_INJECT_PRESENT_FAIL").unwrap_or_default())
    }

    /// Parses the hook value; anything unusable means "off".
    pub fn parse(s: &str) -> Self {
        let s = s.trim();
        if s.is_empty() || s == "0" {
            return Self::default();
        }
        let (a, b) = s.split_once('-').unwrap_or((s, s));
        match (a.trim().parse::<u32>(), b.trim().parse::<u32>()) {
            (Ok(a), Ok(b)) if a >= 1 && b >= a => PresentInjection { first: a, last: b, seen: 0 },
            _ => Self::default(),
        }
    }

    pub fn active(&self) -> bool {
        self.first != 0
    }

    /// Counts one present; true when this one is injected to fail.
    pub fn inject(&mut self) -> bool {
        self.seen += 1;
        self.active() && self.seen >= self.first && self.seen <= self.last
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
        assert_eq!(Choice::parse("gpu"), Ok(Choice::Gpu));
        assert_eq!(Choice::parse(" Gpu "), Ok(Choice::Gpu));
        assert_eq!(Choice::parse("software"), Ok(Choice::Software));
        for bad in ["opengles2", "direct3d", "1", "auto vulkan", "vulkan software"] {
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
        assert_eq!(Choice::Gpu.driver(), Some("gpu"));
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
            // The preferred format (AP 3.5) keeps the full guest byte sequence incl. alpha.
            assert!(PREFERRED_FRAME_FORMAT == SDL_PIXELFORMAT_ABGR8888);
            assert_eq!(memory_order(PREFERRED_FRAME_FORMAT), Some([b'R', b'G', b'B', b'A']));
            // SDL_PIXELFORMAT_RGBA32 aliases ABGR8888 here and would also match byte-wise RGBA.
            assert_eq!(memory_order(SDL_PIXELFORMAT_ABGR8888), Some([b'R', b'G', b'B', b'A']));
            // The similarly named RGBA8888 lies in memory as A, B, G, R and would swap colours.
            assert_eq!(memory_order(SDL_PIXELFORMAT_RGBA8888), Some([b'A', b'B', b'G', b'R']));
            assert_eq!(memory_order(SDL_PIXELFORMAT_BGRA8888), Some([b'A', b'R', b'G', b'B']));
        }
        #[cfg(target_endian = "big")]
        {
            assert_eq!(memory_order(FRAME_FORMAT), Some([b'R', b'G', b'B', b'A']));
            assert!(PREFERRED_FRAME_FORMAT == FRAME_FORMAT);
            assert_eq!(memory_order(PREFERRED_FRAME_FORMAT), Some([b'R', b'G', b'B', b'A']));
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
    fn frame_format_selection() {
        // SDL_PixelFormat has no Debug derive in the bindings, so compare the raw values.
        fn sel(formats: &[SDL_PixelFormat]) -> (i32, bool) {
            let (f, native) = select_frame_format(formats);
            (f.0, native)
        }
        // AP 3.5: the preferred format wins when the renderer lists it natively.
        assert_eq!(
            sel(&[SDL_PIXELFORMAT_ARGB8888, PREFERRED_FRAME_FORMAT, SDL_PIXELFORMAT_INDEX8]),
            (PREFERRED_FRAME_FORMAT.0, true)
        );
        // Both listed (opengl/gpu on the reference system): the preferred one is chosen.
        #[cfg(target_endian = "little")]
        assert_eq!(
            sel(&[SDL_PIXELFORMAT_XBGR8888, SDL_PIXELFORMAT_ABGR8888]),
            (SDL_PIXELFORMAT_ABGR8888.0, true)
        );
        // Only the fallback listed (a renderer without the preferred format): fallback, native.
        #[cfg(target_endian = "little")]
        assert_eq!(sel(&[SDL_PIXELFORMAT_XBGR8888]), (SDL_PIXELFORMAT_XBGR8888.0, true));
        // Neither listed (the software renderer on the reference system lists only ARGB8888,
        // XRGB8888, INDEX8): the contractual fallback stays, flagged as not native so the
        // front end reports the per-upload conversion visibly.
        assert_eq!(
            sel(&[SDL_PIXELFORMAT_ARGB8888, SDL_PIXELFORMAT_XRGB8888, SDL_PIXELFORMAT_INDEX8]),
            (FRAME_FORMAT.0, false)
        );
        assert_eq!(sel(&[]), (FRAME_FORMAT.0, false));
        // The vulkan case on the reference system: ABGR8888 listed, XBGR8888 not — the preferred
        // format avoids the conversion the fixed XBGR8888 caused there.
        #[cfg(target_endian = "little")]
        assert_eq!(
            sel(&[
                SDL_PIXELFORMAT_ARGB8888,
                SDL_PIXELFORMAT_ABGR8888,
                SDL_PIXELFORMAT_ABGR2101010,
                SDL_PIXELFORMAT_RGBA64_FLOAT,
                SDL_PIXELFORMAT_INDEX8,
            ]),
            (SDL_PIXELFORMAT_ABGR8888.0, true)
        );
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

    #[test]
    fn holdings_lifecycle_and_order() {
        // Full lifecycle in dependency order: create window → renderer → texture, destroy back.
        let mut h = Holdings::new();
        assert!(!h.holds(Resource::Window));
        assert_eq!(h.create(Resource::Texture), Err("texture without renderer"));
        assert_eq!(h.create(Resource::Renderer), Err("renderer without window"));
        assert_eq!(h.create(Resource::Window), Ok(()));
        assert_eq!(h.create(Resource::Window), Err("resource created twice"));
        assert_eq!(h.create(Resource::Renderer), Ok(()));
        assert_eq!(h.create(Resource::Texture), Ok(()));
        assert_eq!(h.create(Resource::Texture), Err("resource created twice"));
        // Teardown must go texture → renderer → window; the reverse is refused.
        assert_eq!(h.destroy(Resource::Window), Err("window destroyed before its renderer"));
        assert_eq!(h.destroy(Resource::Renderer), Err("renderer destroyed before its texture"));
        assert_eq!(h.destroy(Resource::Texture), Ok(()));
        assert_eq!(h.destroy(Resource::Texture), Err("resource destroyed twice"));
        assert_eq!(h.destroy(Resource::Renderer), Ok(()));
        assert_eq!(h.destroy(Resource::Window), Ok(()));
        assert_eq!(h, Holdings::new());
        assert_eq!(h.destroy(Resource::Window), Err("resource destroyed twice"));
    }

    #[test]
    fn holdings_repeated_cycles_and_fallback() {
        // Repeated creation/destruction (recreation) never double-destroys or uses after free.
        let mut h = Holdings::new();
        for _ in 0..10 {
            assert_eq!(h.create(Resource::Window), Ok(()));
            assert_eq!(h.create(Resource::Renderer), Ok(()));
            assert_eq!(h.create(Resource::Texture), Ok(()));
            assert_eq!(h.destroy(Resource::Texture), Ok(()));
            assert_eq!(h.destroy(Resource::Renderer), Ok(()));
            assert_eq!(h.destroy(Resource::Window), Ok(()));
        }
        // The fallback cycle: texture and renderer go, the window stays, both come back.
        assert_eq!(h.create(Resource::Window), Ok(()));
        assert_eq!(h.create(Resource::Renderer), Ok(()));
        assert_eq!(h.create(Resource::Texture), Ok(()));
        for _ in 0..3 {
            assert_eq!(h.destroy(Resource::Texture), Ok(()));
            assert_eq!(h.destroy(Resource::Renderer), Ok(()));
            assert!(h.holds(Resource::Window));
            assert_eq!(h.create(Resource::Renderer), Ok(()));
            assert_eq!(h.create(Resource::Texture), Ok(()));
        }
        assert_eq!(h.destroy(Resource::Texture), Ok(()));
        assert_eq!(h.destroy(Resource::Renderer), Ok(()));
        assert_eq!(h.destroy(Resource::Window), Ok(()));
    }

    #[test]
    fn fallback_policy_is_finite_and_forced_never_falls_back() {
        // auto: the chain in order, each entry at most once, then None — no endless recursion.
        assert_eq!(next_fallback(Choice::Auto, &[]), Some(Choice::Opengl));
        assert_eq!(next_fallback(Choice::Auto, &[Choice::Auto]), Some(Choice::Opengl));
        assert_eq!(next_fallback(Choice::Auto, &[Choice::Auto, Choice::Opengl]), Some(Choice::Vulkan));
        assert_eq!(
            next_fallback(Choice::Auto, &[Choice::Auto, Choice::Opengl, Choice::Vulkan]),
            Some(Choice::Gpu)
        );
        assert_eq!(
            next_fallback(Choice::Auto, &[Choice::Auto, Choice::Opengl, Choice::Vulkan, Choice::Gpu]),
            Some(Choice::Software)
        );
        assert_eq!(
            next_fallback(Choice::Auto, &[Choice::Auto, Choice::Opengl, Choice::Vulkan, Choice::Gpu, Choice::Software]),
            None
        );
        // A forced renderer never falls back, whatever was tried.
        for forced in [Choice::Opengl, Choice::Vulkan, Choice::Gpu, Choice::Software] {
            assert_eq!(next_fallback(forced, &[]), None);
            assert_eq!(next_fallback(forced, &[forced]), None);
            assert_eq!(
                next_fallback(forced, &[Choice::Auto, Choice::Opengl, Choice::Vulkan, Choice::Gpu, Choice::Software]),
                None
            );
        }
        // Walking the chain from empty always terminates within its length.
        let mut tried = vec![Choice::Auto];
        let mut steps = 0;
        while let Some(next) = next_fallback(Choice::Auto, &tried) {
            mark_tried(&mut tried, next);
            steps += 1;
            assert!(steps <= FALLBACK_ORDER.len(), "chain must be finite");
        }
        assert_eq!(steps, FALLBACK_ORDER.len());
        assert_eq!(FALLBACK_ORDER, [Choice::Opengl, Choice::Vulkan, Choice::Gpu, Choice::Software]);
    }

    #[test]
    fn fallback_marks_and_names() {
        let mut tried = vec![Choice::Auto];
        mark_tried(&mut tried, Choice::Opengl);
        mark_tried(&mut tried, Choice::Opengl);
        assert_eq!(tried, vec![Choice::Auto, Choice::Opengl], "no duplicates");
        // The active renderer's name marks its chain entry as tried (auto started as opengl does
        // not get retried as "opengl" after a present failure).
        assert_eq!(choice_of_name("opengl"), Some(Choice::Opengl));
        assert_eq!(choice_of_name(" Vulkan "), Some(Choice::Vulkan));
        assert_eq!(choice_of_name("gpu"), Some(Choice::Gpu));
        assert_eq!(choice_of_name("GPU"), Some(Choice::Gpu));
        assert_eq!(choice_of_name("SOFTWARE"), Some(Choice::Software));
        assert_eq!(choice_of_name("opengles2"), None);
        assert_eq!(choice_of_name(""), None);
        // After auto resolved to opengl, the next fallback is vulkan, not opengl again.
        let mut tried = vec![Choice::Auto];
        if let Some(c) = choice_of_name("opengl") {
            mark_tried(&mut tried, c);
        }
        assert_eq!(next_fallback(Choice::Auto, &tried), Some(Choice::Vulkan));
        // An active gpu renderer (e.g. auto resolved through SDL_RENDER_DRIVER=gpu) counts as
        // tried and is not retried by name; the chain continues with the remaining entries.
        let mut tried = vec![Choice::Auto];
        if let Some(c) = choice_of_name("gpu") {
            mark_tried(&mut tried, c);
        }
        assert_eq!(next_fallback(Choice::Auto, &tried), Some(Choice::Opengl));
        mark_tried(&mut tried, Choice::Opengl);
        mark_tried(&mut tried, Choice::Vulkan);
        assert_eq!(next_fallback(Choice::Auto, &tried), Some(Choice::Software));
        assert_eq!(next_fallback(Choice::Auto, &[Choice::Auto, Choice::Gpu, Choice::Opengl, Choice::Vulkan, Choice::Software]), None);
    }

    #[test]
    fn failure_guard_counts_consecutive_and_resets() {
        let mut g = FailureGuard::new(DRAW_FAILURE_LIMIT);
        assert_eq!(g.consecutive(), 0);
        // First failure is flagged for the one bilingual report; the limit hits exactly at limit.
        assert_eq!(g.failure(), (true, false));
        assert_eq!(g.consecutive(), 1);
        for i in 2..DRAW_FAILURE_LIMIT {
            assert_eq!(g.failure(), (false, false), "failure {i}");
        }
        assert_eq!(g.failure(), (false, true), "limit reached exactly at {DRAW_FAILURE_LIMIT}");
        assert_eq!(g.consecutive(), DRAW_FAILURE_LIMIT);
        // Further failures keep reporting limit_reached (the caller acts and resets or exits).
        assert_eq!(g.failure(), (false, true));
        // A success ends the streak; old errors do not count against a recovered renderer.
        g.success();
        assert_eq!(g.consecutive(), 0);
        assert_eq!(g.failure(), (true, false));
        // A limit of 1 acts on the first failure; the constructor floors at 1.
        let mut one = FailureGuard::new(1);
        assert_eq!(one.failure(), (true, true));
        let mut zero = FailureGuard::new(0);
        assert_eq!(zero.failure(), (true, true));
    }

    #[test]
    fn validation_layer_properties_layout() {
        // Mirrors vulkan_core.h: 256 + 4 + 4 + 256 bytes, alignment 4.
        assert_eq!(std::mem::size_of::<VkLayerProperties>(), 520);
        assert_eq!(std::mem::align_of::<VkLayerProperties>(), 4);
        assert_eq!(std::mem::offset_of!(VkLayerProperties, spec_version), 256);
        assert_eq!(std::mem::offset_of!(VkLayerProperties, description), 264);
    }

    #[test]
    fn layer_query_retry_policy() {
        // VK_SUCCESS uses the reported count, including an empty list.
        assert_eq!(layer_query_step(VK_SUCCESS, 3, 1), QueryStep::Use(3));
        assert_eq!(layer_query_step(VK_SUCCESS, 0, 1), QueryStep::Use(0));
        // VK_INCOMPLETE retries while attempts remain, and fails once they are spent.
        for attempt in 1..LAYER_QUERY_MAX_ATTEMPTS {
            assert_eq!(layer_query_step(VK_INCOMPLETE, 7, attempt), QueryStep::Retry, "attempt {attempt}");
        }
        assert_eq!(layer_query_step(VK_INCOMPLETE, 7, LAYER_QUERY_MAX_ATTEMPTS), QueryStep::Failed);
        assert_eq!(layer_query_step(VK_INCOMPLETE, 7, LAYER_QUERY_MAX_ATTEMPTS + 1), QueryStep::Failed);
        // Any other result fails the query — it is not evidence of a missing layer.
        assert_eq!(layer_query_step(-3, 0, 1), QueryStep::Failed, "VK_ERROR_INITIALIZATION_FAILED");
        assert_eq!(layer_query_step(-1, 0, 1), QueryStep::Failed, "VK_ERROR_OUT_OF_HOST_MEMORY");
        assert_eq!(layer_query_step(1, 0, 1), QueryStep::Failed, "undefined positive result");
        // A simulated growing list, walked exactly like the FFI loop walks it: attempt 1 has a
        // successful count query (2) and a fill reporting VK_INCOMPLETE with the grown count (3);
        // attempt 2 completes with count 3.
        let mut attempt = 0u32;
        let written = loop {
            attempt += 1;
            let n = match layer_query_step(VK_SUCCESS, if attempt == 1 { 2 } else { 3 }, attempt) {
                QueryStep::Use(n) => n,
                other => panic!("count query: unexpected {other:?}"),
            };
            let (fill_result, filled) = if attempt == 1 { (VK_INCOMPLETE, 3) } else { (VK_SUCCESS, n) };
            match layer_query_step(fill_result, filled, attempt) {
                QueryStep::Retry => continue,
                QueryStep::Use(w) => break w,
                QueryStep::Failed => panic!("fill query failed unexpectedly"),
            }
        };
        assert_eq!(attempt, 2, "one retry within the bound");
        assert_eq!(written, 3);
    }

    #[test]
    fn validation_request_decision() {
        let state = |requested: bool, applicable: bool, set_by_us: bool, user: Option<&str>| ValidationState {
            requested,
            applicable,
            set_by_us,
            user_value: user.map(String::from),
        };
        // Not requested, or a choice that cannot reach Vulkan: no request at all.
        assert_eq!(validation_request(&state(false, true, false, None)), None);
        assert_eq!(validation_request(&state(true, false, false, None)), None);
        // The opt-in set the variable itself.
        assert_eq!(validation_request(&state(true, true, true, None)), Some(ValidationRequest::OptIn));
        // A user setting that already includes the layer requests it (and stays untouched).
        assert_eq!(
            validation_request(&state(true, true, false, Some("VK_LAYER_KHRONOS_validation"))),
            Some(ValidationRequest::UserSetting)
        );
        assert_eq!(
            validation_request(&state(true, true, false, Some("VK_LAYER_MESA_device_select:VK_LAYER_KHRONOS_validation"))),
            Some(ValidationRequest::UserSetting)
        );
        // A user setting without the layer wins and suppresses the request.
        assert_eq!(
            validation_request(&state(true, true, false, Some("VK_LAYER_MESA_device_select"))),
            Some(ValidationRequest::SuppressedByUser)
        );
        // Windows-style semicolon lists are recognised too (diagnostic parsing only, no
        // platform promise): with the layer, and without it.
        assert_eq!(
            validation_request(&state(true, true, false, Some("VK_LAYER_MESA_device_select;VK_LAYER_KHRONOS_validation"))),
            Some(ValidationRequest::UserSetting)
        );
        assert_eq!(
            validation_request(&state(true, true, false, Some("VK_LAYER_A;VK_LAYER_B"))),
            Some(ValidationRequest::SuppressedByUser)
        );
        assert_eq!(
            validation_request(&state(true, true, false, Some("VK_LAYER_A:VK_LAYER_KHRONOS_validation;VK_LAYER_B"))),
            Some(ValidationRequest::UserSetting)
        );
        // Requested and applicable, but nothing was set and no user value exists: no request.
        assert_eq!(validation_request(&state(true, true, false, None)), None);
    }

    #[test]
    fn present_injection_parsing_and_firing() {
        assert_eq!(PresentInjection::parse(""), PresentInjection::default());
        assert_eq!(PresentInjection::parse("0"), PresentInjection::default());
        assert_eq!(PresentInjection::parse("abc"), PresentInjection::default());
        assert_eq!(PresentInjection::parse("6-2"), PresentInjection::default());
        assert_eq!(PresentInjection::parse("-3"), PresentInjection::default());
        assert!(!PresentInjection::parse("").active());
        // A single number fires exactly once, at that present.
        let mut one = PresentInjection::parse("3");
        assert!(one.active());
        assert!(!one.inject());
        assert!(!one.inject());
        assert!(one.inject(), "present 3 is injected");
        assert!(!one.inject(), "only once");
        assert_eq!(one.seen, 4);
        // A range fires at every present inside it, before and after not.
        let mut range = PresentInjection::parse("2-4");
        assert!(!range.inject());
        assert!(range.inject());
        assert!(range.inject());
        assert!(range.inject());
        assert!(!range.inject());
        assert!(!range.inject());
        // Whitespace is tolerated.
        assert!(PresentInjection::parse(" 5 ").active());
        assert!(PresentInjection::parse(" 2 - 3 ").active());
    }
}
