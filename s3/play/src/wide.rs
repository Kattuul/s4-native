//! Widescreen: 1072x600 and 1280x720 with the 800x600 mode's interface.
//!
//! The game has three fixed screen modes. Its 800x600 mode (selector 1, mode number 2 in the game's screen block at
//! `0x730f08`) keeps its panels in widescreen; only the screen and the map view grow. The lifted code reads the
//! sizes from guest memory (`--imm-from` and `--min-from` in `tools/lift_s3.sh`), which this program fills before the
//! game starts: with the original's constants, so that nothing changes, or with the widescreen ones.
//!
//! The menus stay at 800x600 (selector 1). The wide screen uses selector 2, which is 1024x768 otherwise, so that mode
//! cannot be chosen in widescreen and its key (F3) does not reach the game.
//!
//! The game keeps the visible map tiles in a grid it never checks: 130 rows and, since `tools/lift_s3.sh` makes room,
//! 150 columns (130 originally). [`tiles`] says what a size needs. The map view's width must be 624 + 16k, or a strip at
//! the right edge stays empty.

use s4_host::present::Frame;

/// Guest address of the first of the [`COUNT`] 32-bit values (above the main thread's stack, like the Settlers IV
/// widescreen slots; see `tools/lift_s3.sh`).
pub const SLOTS: u32 = 0x7ff1_0000;

/// How many values there are.
pub const COUNT: usize = 7;

/// Guest address of the 800x600 mode's height, apart from the others: the addresses right behind them are for other uses.
pub const HEIGHT_SLOT: u32 = SLOTS + 0x40;

/// The widescreen sizes; `wide` means the first.
pub const SIZES: [(u32, u32); 2] = [(1072, 600), (1280, 720)];

/// Width and height of the 800x600 mode's side panel.
const PANEL: (u32, u32) = (176, 600);

/// The game's `Resolution` setting in widescreen: its 800x600 mode.
pub const MODE: usize = 1;

/// F3, the game's key for 1024x768.
pub const VK_F3: u8 = 0x72;

/// The values from [`SLOTS`] on: screen width and map view width of the 800x600 mode, the width that means selector 2,
/// selector 2's width and height, the largest map view width the camera's lower limit is worked out from, and the
/// largest map view width that decides whether a jump up redraws only the new strip.
pub fn slots(size: Option<(u32, u32)>) -> [u32; COUNT] {
    match size {
        // The map view is the screen without the side panel. The camera's limit is the 800x600 mode's, moved by the
        // height the map view gains (there the width, 624, is 24 more than the height).
        // For jumps up the game compares the distance with the map view's width where it means the height (it uses the
        // height for jumps down). With the wide view, strips taller than the map's ring buffer (62 lines more than the
        // map view) would be drawn past its end, into the map data; so the height it is.
        Some((w, h)) => [w, w - PANEL.0, w, w, h, h + 24, h],
        None => [800, 624, 1024, 1024, 768, u32::MAX, u32::MAX],
    }
}

/// The value at [`HEIGHT_SLOT`]: the height of the screen and the map view in the 800x600 mode.
pub fn height(size: Option<(u32, u32)>) -> u32 {
    size.map_or(600, |(_, h)| h)
}

/// The widescreen size `--resolution` asks for, if it does.
pub fn size(resolution: &str) -> Option<(u32, u32)> {
    if resolution == "wide" {
        return Some(SIZES[0]);
    }
    SIZES.into_iter().find(|(w, h)| resolution == format!("{w}x{h}"))
}

/// Paints the screen below the side panel black, which the game never draws to: it would keep what was there before.
/// `None` if the frame has no such place, or if it is the loading picture: that is 1024 pixels wide and centred, with black
/// margins, and reaches below the panel. (During a game the panel fills the left margin.)
pub fn below_panel(frame: &Frame, size: (u32, u32)) -> Option<Frame> {
    if (frame.w, frame.h) != size || frame.h <= PANEL.1 {
        return None;
    }
    let row = frame.w as usize * 4;
    let margin = (frame.w as usize).saturating_sub(1024) / 2 * 4;
    let mut left = frame.pixels.chunks_exact(row).take(PANEL.1 as usize).flat_map(|line| line[..margin].chunks_exact(4));
    if left.all(|px| px[..3] == [0, 0, 0]) {
        return None;
    }
    let mut out = frame.clone();
    for line in out.pixels.chunks_exact_mut(row).skip(PANEL.1 as usize) {
        for px in line[..PANEL.0 as usize * 4].chunks_exact_mut(4) {
            px.copy_from_slice(&[0, 0, 0, 255]);
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The last row and column of the tile grid the game fills for a map view (`0x51f990`).
    fn tiles(view: (u32, u32)) -> (u32, u32) {
        let row = (view.1 + 255) / 9 + 11;
        (row, (view.0 + 23) / 16 + 10 + row.div_ceil(2))
    }

    #[test]
    fn without_widescreen_the_slots_hold_the_original_constants() {
        assert_eq!(slots(None), [0x320, 0x270, 0x400, 0x400, 0x300, 0xffff_ffff, 0xffff_ffff]);
        assert_eq!(height(None), 0x258);
    }

    #[test]
    fn widescreen_slots() {
        assert_eq!(slots(Some((1072, 600))), [1072, 896, 1072, 1072, 600, 624, 600]);
        assert_eq!(slots(Some((1280, 720))), [1280, 1104, 1280, 1280, 720, 744, 720]);
        assert_eq!((height(Some((1072, 600))), height(Some((1280, 720)))), (600, 720));
    }

    #[test]
    fn the_sizes_fit_the_grid_and_the_tile_width() {
        for (w, h) in SIZES {
            let view = (w - PANEL.0, h);
            let (row, column) = tiles(view);
            // Drawing reads the column after the last, too.
            assert!(row < 130 && column + 1 < 150, "{w}x{h}: {row} {column}");
            assert_eq!((view.0 - 624) % 16, 0, "{w}x{h}");
        }
    }

    #[test]
    fn names() {
        assert_eq!(size("wide"), Some((1072, 600)));
        assert_eq!(size("1072x600"), Some((1072, 600)));
        assert_eq!(size("1280x720"), Some((1280, 720)));
        for other in ["800x600", "auto", "keep", ""] {
            assert_eq!(size(other), None);
        }
    }

    #[test]
    fn only_the_place_below_the_panel_turns_black() {
        let frame = Frame { w: 1280, h: 720, pixels: vec![7; 1280 * 720 * 4] };
        let out = below_panel(&frame, (1280, 720)).unwrap();
        let at = |x: usize, y: usize| out.pixels[(y * 1280 + x) * 4];
        assert_eq!((at(0, 599), at(0, 600), at(175, 719), at(176, 719)), (7, 0, 0, 7));
        let mut loading = frame.clone();
        for line in loading.pixels.chunks_exact_mut(1280 * 4) {
            line[..128 * 4].fill(0);
        }
        assert!(below_panel(&loading, (1280, 720)).is_none());
        let menu = Frame { w: 800, h: 600, pixels: vec![7; 800 * 600 * 4] };
        assert!(below_panel(&menu, (1280, 720)).is_none());
        let low = Frame { w: 1072, h: 600, pixels: vec![7; 1072 * 600 * 4] };
        assert!(below_panel(&low, (1072, 600)).is_none());
    }
}
