//! `--day-night`: an optional day-night rhythm as pure presentation (ROADMAP goal 5, first increment).
//!
//! No day-night cycle of its own has been established in the repository; this module adds an optional
//! presentation-layer rhythm. It only darkens the finished frame the window presents, derived from the
//! game's own clock (`gamestate::current()`), which the map loop turns up by 4 per step (64 ms median
//! under the SDL dummy driver) and which stands still while the game is paused. The module only reads
//! game state and clones the finished frame; it writes neither game state nor save games. Without the flag
//! the previous composition path is kept with factor 255 and no additional frame copy.
//!
//! The curve: a day is `DAY_UNITS` clock units (at +4 per step and the measured dummy-driver median of 64 ms,
//! about 8 minutes — a presentation choice, not a game value). The brightness follows a cosine over the day,
//! brightest at phase 0 (clock 0, and every whole day after it) and darkest at half a day, between full
//! brightness and `MIN_BRIGHTNESS`. Phase 0 being the brightest point means that
//! after loading a save game — in the G0 measurements the clock was not restored and started at 0 again
//! (see `EVIDENZREGISTER.md` S3-CLOCK and S3-DAYNIGHT for limits) — the tint jumps back to the brightest phase. That reset is a documented boundary of this
//! increment; no own persistent time file is kept (a maintainer decision that stays open).
//!
//! Pause: the clock stands, so the tint stands. The map loop keeps turning while paused (the +4 is
//! skipped by a jump inside the loop function, static evidence in S3-CLOCK), so `live` stays true and
//! the last factor keeps being applied.
//!
//! Delineation: on a live map the whole presented frame is tinted alike — panel, selection marks and
//! fog of war included; the software path has no layer information to spare them. Menus without a live
//! map, briefings and loading screens where no map loop runs (`live` false), stay as the game drew them.
//! A menu opened over a live map is tinted with that map. The HD path (`--hd`) is a separate step and
//! the combination is refused at the options; a later Vulkan path is out of scope here.

use crate::mousescroll::Game;
use s4_host::present::Frame;

/// Clock units per full day. At +4 per step and the measured dummy-driver median of 64 ms, one day is about 8 minutes.
pub const DAY_UNITS: i32 = 30_000;

/// The brightness at the darkest point of the day (factor 140 of 255).
const MIN_BRIGHTNESS: f64 = 0.55;

/// The brightness factor for a clock value: 255 (unchanged) at the brightest point of the day,
/// 140 at the darkest, a cosine in between. Pure: the same clock always gives the same factor.
pub fn factor_at(clock: i32) -> u8 {
    let phase = clock.rem_euclid(DAY_UNITS) as f64 / DAY_UNITS as f64;
    let brightness = MIN_BRIGHTNESS + (1.0 - MIN_BRIGHTNESS) * (0.5 + 0.5 * (phase * std::f64::consts::TAU).cos());
    (brightness * 255.0).round() as u8
}

/// The factor for the frame being presented now. No map on the screen (menus, briefing, loading):
/// 255, the picture stays as the game made it. On a live map: the curve at the game's clock.
pub fn factor(game: &Game) -> u8 {
    if game.live { factor_at(game.clock) } else { 255 }
}

/// Darkens a finished frame by `factor` (255 is the identity): the colour channels are scaled by
/// `factor`/255, rounded; alpha and the dimensions stay as they are. The input frame is not changed.
pub fn tint(frame: &Frame, factor: u8) -> Frame {
    let mut pixels = frame.pixels.clone();
    for p in pixels.chunks_exact_mut(4) {
        for c in &mut p[..3] {
            *c = ((u32::from(*c) * u32::from(factor) + 127) / 255) as u8;
        }
    }
    Frame { w: frame.w, h: frame.h, pixels }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(w: u32, h: u32, pixels: &[[u8; 4]]) -> Frame {
        let mut bytes = Vec::with_capacity(pixels.len() * 4);
        for p in pixels {
            bytes.extend_from_slice(p);
        }
        Frame { w, h, pixels: bytes }
    }

    #[test]
    fn the_curve_has_its_key_points() {
        // Brightest at phase 0 (clock 0 and every whole day), darkest at half a day.
        assert_eq!(factor_at(0), 255);
        assert_eq!(factor_at(DAY_UNITS), 255);
        assert_eq!(factor_at(2 * DAY_UNITS), 255);
        assert_eq!(factor_at(DAY_UNITS / 2), 140);
        // A quarter and three quarters of the day: the middle of the cosine (0.775 * 255 = 197.625).
        assert_eq!(factor_at(DAY_UNITS / 4), 198);
        assert_eq!(factor_at(3 * DAY_UNITS / 4), 198);
    }

    #[test]
    fn the_curve_wraps_and_takes_negative_clocks() {
        assert_eq!(factor_at(-DAY_UNITS), factor_at(0));
        assert_eq!(factor_at(-1), factor_at(DAY_UNITS - 1));
        assert_eq!(factor_at(-DAY_UNITS / 2), 140);
        // Overflowed clocks are just other phases; they must not panic and stay in range.
        for clock in [i32::MAX, i32::MAX - 1, i32::MIN] {
            assert!((140..=255).contains(&factor_at(clock)), "clock {clock}");
        }
    }

    #[test]
    fn the_curve_falls_to_the_middle_of_the_day_and_rises_back() {
        let mut previous = factor_at(0);
        for clock in (0..=DAY_UNITS / 2).step_by(97) {
            let f = factor_at(clock);
            assert!((140..=255).contains(&f), "clock {clock}: factor {f}");
            assert!(f <= previous, "clock {clock}: {f} after {previous}");
            previous = f;
        }
        for clock in (DAY_UNITS / 2..=DAY_UNITS).step_by(97) {
            let f = factor_at(clock);
            assert!(f >= previous, "clock {clock}: {f} after {previous}");
            previous = f;
        }
        assert_eq!(previous, 255);
    }

    #[test]
    fn no_live_map_means_no_tint() {
        // Menus, briefing, loading: the picture stays as the game made it, whatever the clock says.
        assert_eq!(factor(&Game::default()), 255);
        assert_eq!(factor(&Game { live: false, clock: DAY_UNITS / 2, ..Game::default() }), 255);
        // On a live map the clock drives the curve; a standing clock (pause) stands the factor.
        assert_eq!(factor(&Game { live: true, clock: 0, ..Game::default() }), 255);
        assert_eq!(factor(&Game { live: true, clock: DAY_UNITS / 2, ..Game::default() }), 140);
        let paused = Game { live: true, paused: true, clock: DAY_UNITS / 4, ..Game::default() };
        assert_eq!(factor(&paused), factor(&Game { live: true, clock: DAY_UNITS / 4, ..Game::default() }));
    }

    #[test]
    fn tint_scales_the_colours_and_keeps_alpha_and_size() {
        let source = frame(2, 1, &[[255, 255, 255, 255], [200, 100, 50, 7]]);
        let out = tint(&source, 140);
        assert_eq!((out.w, out.h), (2, 1));
        // White maps to exactly the factor; alpha is untouched.
        assert_eq!(&out.pixels[0..4], &[140, 140, 140, 255]);
        assert_eq!(&out.pixels[4..8], &[110, 55, 27, 7]);
        // The input frame is not changed.
        assert_eq!(&source.pixels[0..4], &[255, 255, 255, 255]);
    }

    #[test]
    fn tint_rounds_and_is_the_identity_at_255() {
        // 200 * 200 / 255 = 156.86: rounded 157, truncated 156.
        let source = frame(1, 2, &[[200, 200, 200, 9], [12, 34, 56, 78]]);
        let out = tint(&source, 200);
        assert_eq!(&out.pixels[0..4], &[157, 157, 157, 9]);
        let same = tint(&source, 255);
        assert_eq!(same.pixels, source.pixels);
        // Black stays black at any factor.
        let black = frame(1, 1, &[[0, 0, 0, 255]]);
        assert_eq!(tint(&black, 140).pixels, vec![0, 0, 0, 255]);
    }
}
