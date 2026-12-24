//! The screen: the last image the guest showed (a flip of, or a blit to, the
//! primary DirectDraw surface), for the window front end to display.

use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct Frame {
    pub w: u32,
    pub h: u32,
    /// RGBA8, `w * h * 4` bytes (the window's texture takes it as `SDL_PIXELFORMAT_XBGR8888`).
    pub pixels: Vec<u8>,
}

/// The texts on a frame, in drawing order (see [`crate::sharptext`]).
pub type Texts = Arc<Vec<crate::sharptext::Placed>>;

/// Number, frame, scene, texts.
type Published = (u64, Arc<Frame>, u64, Texts);

static FRAME: Mutex<Option<Published>> = Mutex::new(None);

/// The number of the scene a front end has last seen the guest draw (0: none), and of the one whose picture was last
/// copied to the screen surface. A published frame carries the latter (see [`newer_with_texts`]).
pub static SCENE: AtomicU64 = AtomicU64::new(0);
static ON_SCREEN: AtomicU64 = AtomicU64::new(0);

/// The guest copied its picture to the screen surface.
pub(crate) fn mark() {
    ON_SCREEN.store(SCENE.load(Relaxed), Relaxed);
}

/// The last frame the guest itself showed (a video shown over it does not replace it).
static GAME: Mutex<Option<(Arc<Frame>, Texts)>> = Mutex::new(None);

pub fn publish(frame: Frame) {
    publish_with(frame, Vec::new());
}

/// Publishes the guest's picture together with the texts on it.
pub fn publish_with(frame: Frame, texts: Vec<crate::sharptext::Placed>) {
    let (frame, texts) = (Arc::new(frame), Arc::new(texts));
    *GAME.lock().unwrap() = Some((frame.clone(), texts.clone()));
    let mut g = FRAME.lock().unwrap();
    let seq = g.as_ref().map(|f| f.0 + 1).unwrap_or(1);
    *g = Some((seq, frame, ON_SCREEN.load(Relaxed), texts));
}

/// Shows a frame that is not the guest's own (a movie): the guest's last frame stays remembered.
pub fn publish_overlay(frame: Frame) {
    let mut g = FRAME.lock().unwrap();
    let seq = g.as_ref().map(|f| f.0 + 1).unwrap_or(1);
    *g = Some((seq, Arc::new(frame), 0, Texts::default()));
}

/// Shows the guest's own last frame again (after a movie).
pub fn restore_game_frame() {
    if let Some((f, texts)) = GAME.lock().unwrap().clone() {
        let mut g = FRAME.lock().unwrap();
        let seq = g.as_ref().map(|f| f.0 + 1).unwrap_or(1);
        *g = Some((seq, f, 0, texts));
    }
}

/// Size of the guest's own last frame (800x600 before it has shown one).
pub fn game_frame_size() -> (u32, u32) {
    GAME.lock().unwrap().as_ref().map_or((800, 600), |(f, _)| (f.w, f.h))
}

/// The frame newer than `seen` (its sequence number), if any.
pub fn newer_than(seen: u64) -> Option<(u64, Arc<Frame>)> {
    newer_with_texts(seen).map(|(seq, f, ..)| (seq, f))
}

/// The same, with the number of the scene the frame shows (0: none) and the texts on it.
pub fn newer_with_texts(seen: u64) -> Option<(u64, Arc<Frame>, u64, Texts)> {
    let g = FRAME.lock().unwrap();
    match g.as_ref() {
        Some((seq, f, scene, texts)) if *seq > seen => Some((*seq, Arc::clone(f), *scene, Arc::clone(texts))),
        _ => None,
    }
}
