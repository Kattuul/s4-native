//! Widescreen: 1072x600 with the 800x600 mode's interface.
//!
//! The game has three fixed screen modes. Its 800x600 mode (selector 1, mode number 2 in the game's screen block at
//! `0x730f08`) keeps its panels in widescreen; only the screen and the map view get wider. The lifted code reads the
//! sizes from guest memory (`--imm-from` and `--min-from` in `tools/lift_s3.sh`), which this program fills before the
//! game starts: with the original's constants, so that nothing changes, or with the widescreen ones.
//!
//! The menus stay at 800x600 (selector 1). The wide screen uses selector 2, which is 1024x768 otherwise, so that mode
//! cannot be chosen in widescreen and its key (F3) does not reach the game.

/// Guest address of the first of the [`COUNT`] 32-bit values (above the main thread's stack, like the Settlers IV
/// widescreen slots; see `tools/lift_s3.sh`).
pub const SLOTS: u32 = 0x7ff1_0000;

/// How many values there are.
pub const COUNT: usize = 7;

/// The screen size in widescreen.
pub const SIZE: (u32, u32) = (1072, 600);

/// The game's `Resolution` setting in widescreen: its 800x600 mode.
pub const MODE: usize = 1;

/// F3, the game's key for 1024x768.
pub const VK_F3: u8 = 0x72;

/// The values from [`SLOTS`] on: screen width and map view width of the 800x600 mode, the width that means selector 2,
/// selector 2's width and height, the largest map view width the camera's lower limit is worked out from, and the
/// largest map view width that decides whether a jump up redraws only the new strip.
pub fn slots(wide: bool) -> [u32; COUNT] {
    if wide {
        // The map view is the screen without the 176 pixels of the side panel. The limit is the 800x600 mode's:
        // the map view is no taller than there.
        // For jumps up the game compares the distance with the map view's width where it means the height (it uses the
        // height for jumps down). With the wide view, strips taller than the map's ring buffer (662 lines) would be
        // drawn past its end, into the map data; so the height it is.
        [SIZE.0, SIZE.0 - 176, SIZE.0, SIZE.0, SIZE.1, 624, SIZE.1]
    } else {
        [800, 624, 1024, 1024, 768, u32::MAX, u32::MAX]
    }
}

/// Whether `--resolution` asks for widescreen.
pub fn is_wide(resolution: &str) -> bool {
    resolution == "wide" || resolution == format!("{}x{}", SIZE.0, SIZE.1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn without_widescreen_the_slots_hold_the_original_constants() {
        assert_eq!(slots(false), [0x320, 0x270, 0x400, 0x400, 0x300, 0xffff_ffff, 0xffff_ffff]);
    }

    #[test]
    fn widescreen_slots() {
        assert_eq!(slots(true), [1072, 896, 1072, 1072, 600, 624, 600]);
    }

    #[test]
    fn names() {
        assert!(is_wide("wide") && is_wide("1072x600"));
        assert!(!is_wide("800x600") && !is_wide("auto") && !is_wide("keep"));
    }
}
