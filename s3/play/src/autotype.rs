//! S3_AUTOTYPE="secs:action;...": key events that take the same way as the keyboard's, through SDL's event queue (for tests; S4_AUTOKEY
//! goes past `App::handle`). Actions: `text=...` types it, `tap=Name`, `down=Name`, `up=Name`, `repeat=Name`, `blur` (Name as SDL has it);
//! for the mouse `to=x,y` (game coordinates), `by=x,y` (as while the pointer is grabbed), `press=n`, `release=n` (1 left, 2 middle, 3 right)
//! and `wheel=x,y`.

use sdl3_sys::everything::*;
use std::ffi::CString;

enum Act {
    Key { name: String, down: bool, repeat: bool },
    Text(char),
    Blur,
    To(f32, f32),
    By(f32, f32),
    Button(u8, bool),
    Wheel(f32, f32),
}

fn pair(s: &str) -> (f32, f32) {
    let (x, y) = s.split_once(',').unwrap_or((s, "0"));
    (x.trim().parse().unwrap_or(0.0), y.trim().parse().unwrap_or(0.0))
}

pub struct Script(Vec<(f32, Act)>);

impl Script {
    pub fn from_env() -> Script {
        let mut v = Vec::new();
        for item in std::env::var("S3_AUTOTYPE").unwrap_or_default().split(';') {
            let Some((t, act)) = item.split_once(':') else { continue };
            let Ok(t) = t.trim().parse::<f32>() else { continue };
            let (what, arg) = act.split_once('=').unwrap_or((act, ""));
            let key = |down, repeat| Act::Key { name: arg.to_string(), down, repeat };
            match what {
                "text" => {
                    for (i, ch) in arg.chars().enumerate() {
                        let (t, name) = (t + 0.08 * i as f32, ch.to_uppercase().to_string());
                        v.push((t, Act::Key { name: name.clone(), down: true, repeat: false }));
                        v.push((t, Act::Text(ch)));
                        v.push((t + 0.04, Act::Key { name, down: false, repeat: false }));
                    }
                }
                "tap" => {
                    v.push((t, key(true, false)));
                    v.push((t + 0.06, key(false, false)));
                }
                "down" => v.push((t, key(true, false))),
                "up" => v.push((t, key(false, false))),
                "repeat" => v.push((t, key(true, true))),
                "to" => v.push((t, Act::To(pair(arg).0, pair(arg).1))),
                "by" => v.push((t, Act::By(pair(arg).0, pair(arg).1))),
                "wheel" => v.push((t, Act::Wheel(pair(arg).0, pair(arg).1))),
                "press" => v.push((t, Act::Button(arg.parse().unwrap_or(1), true))),
                "release" => v.push((t, Act::Button(arg.parse().unwrap_or(1), false))),
                "blur" => v.push((t, Act::Blur)),
                _ => eprintln!("S3_AUTOTYPE: unknown action {item:?}"),
            }
        }
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        v.reverse(); // the next one is the last; those of the same moment keep their order
        Script(v)
    }

    pub fn tick(&mut self, now: f32, window: *mut SDL_Window, renderer: *mut SDL_Renderer) {
        while self.0.last().is_some_and(|a| a.0 <= now) {
            let act = self.0.pop().unwrap().1;
            unsafe {
                let mut ev: SDL_Event = std::mem::zeroed();
                match act {
                    Act::Key { name, down, repeat } => {
                        let name = CString::new(name).unwrap_or_default();
                        ev.key.scancode = SDL_GetScancodeFromName(name.as_ptr());
                        if ev.key.scancode == SDL_SCANCODE_UNKNOWN {
                            ev.key.scancode = SDL_SCANCODE_LEFTBRACKET; // an umlaut: some key the game knows
                        }
                        ev.key.key = SDL_GetKeyFromScancode(ev.key.scancode, SDL_KMOD_NONE, true);
                        ev.key.down = down;
                        ev.key.repeat = repeat;
                        ev.r#type = if down { SDL_EVENT_KEY_DOWN.0 } else { SDL_EVENT_KEY_UP.0 } as u32;
                    }
                    Act::Text(ch) => {
                        // SDL keeps the pointer only: the few bytes stay allocated.
                        ev.text.text = CString::new(ch.to_string()).unwrap_or_default().into_raw();
                        ev.r#type = SDL_EVENT_TEXT_INPUT.0 as u32;
                    }
                    Act::To(x, y) => {
                        SDL_RenderCoordinatesToWindow(renderer, x + 0.5, y + 0.5, &mut ev.motion.x, &mut ev.motion.y);
                        ev.motion.windowID = SDL_GetWindowID(window);
                        ev.r#type = SDL_EVENT_MOUSE_MOTION.0 as u32;
                    }
                    Act::By(x, y) => {
                        (ev.motion.xrel, ev.motion.yrel) = (x, y);
                        ev.r#type = SDL_EVENT_MOUSE_MOTION.0 as u32;
                    }
                    Act::Button(button, down) => {
                        ev.button.button = button;
                        ev.button.down = down;
                        ev.r#type = if down { SDL_EVENT_MOUSE_BUTTON_DOWN.0 } else { SDL_EVENT_MOUSE_BUTTON_UP.0 } as u32;
                    }
                    Act::Wheel(x, y) => {
                        (ev.wheel.x, ev.wheel.y) = (x, y);
                        ev.r#type = SDL_EVENT_MOUSE_WHEEL.0 as u32;
                    }
                    Act::Blur => ev.r#type = SDL_EVENT_WINDOW_FOCUS_LOST.0 as u32,
                }
                SDL_PushEvent(&mut ev);
            }
        }
    }
}
