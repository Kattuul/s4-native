//! The presentation side of the boundary between the guest and the window.
//!
//! The contract (see docs/ARCHITECTURE.md, "Die Präsentationsgrenze"): the guest publishes its
//! picture as `s4_host::present::Frame` (RGBA8) with its texts through `s4_host::present`. Everything
//! that turns that into window pixels lives on this side — the renderer choice and creation here,
//! `Scale`, the drawing in `main.rs` and the mouse-coordinate conversion there. A later backend swap
//! replaces the SDL calls behind this module, not the contract: game logic, guest coordinates and
//! savegames never cross the boundary.

use std::ffi::CStr;
use std::ptr::null;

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
}