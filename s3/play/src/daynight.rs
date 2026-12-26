//! `--day-night` (experimental): an optional day-night rhythm as pure presentation (ROADMAP goal 5).
//!
//! No day-night cycle of the game's own has been established in the repository; this adds one to the finished picture. It
//! follows the game's clock (`gamestate::current()`), which the map loop turns up by 4 per step (64 ms median under the
//! SDL dummy driver) and which stands still while the game is paused. Game state and save games are only read or left
//! alone. Without the flag the picture is composed as before, without another copy.
//!
//! The curve: a day is `DAY_UNITS` clock units (about 8 minutes, a presentation choice, not a game value). The colour
//! goes from `DAY` (unchanged) at phase 0 along a cosine to `NIGHT` at half a day and back: dark, and blue darkened least.
//! After loading a save game the clock started at 0 again in the measurements (`EVIDENZREGISTER.md` S3-CLOCK), so that it
//! is day again then; no time file of its own is kept.
//!
//! Only the map is coloured. `hd::Scene::colour` knows it by the copy of the map's picture taken once the figures and buildings are
//! on it: a pixel that is still the same shows the map, and all else (panel, minimap, windows, texts, selection, pointer)
//! was drawn later and stays bright. This works with and without `--hd`. Pictures without a map (menus, briefings, loading)
//! stay as they are.
//!
//! S3_DAY_NIGHT_AT=<clock> holds the time of day, to look at it (15000 is midnight).

use crate::mousescroll::Game;
use std::sync::OnceLock;

/// Clock units per full day.
pub const DAY_UNITS: i32 = 30_000;

/// What is left of red, green and blue, of 255.
pub type Tint = [u8; 3];
pub const DAY: Tint = [255; 3];
/// The darkest colour, at half a day.
pub const NIGHT: Tint = [78, 100, 160];

/// The colour at a clock value.
pub fn at(clock: i32) -> Tint {
    let phase = clock.rem_euclid(DAY_UNITS) as f64 / DAY_UNITS as f64;
    let light = 0.5 + 0.5 * (phase * std::f64::consts::TAU).cos();
    NIGHT.map(|n| (n as f64 + (255.0 - n as f64) * light).round() as u8)
}

/// The colour for the picture shown now; without a map on the screen the day's.
pub fn now(game: &Game) -> Tint {
    static HELD: OnceLock<Option<i32>> = OnceLock::new();
    let held = HELD.get_or_init(|| std::env::var("S3_DAY_NIGHT_AT").ok()?.parse().ok());
    if game.live { at(held.unwrap_or(game.clock)) } else { DAY }
}

/// Colours RGBA pixels; alpha stays.
pub fn colour(pixels: &mut [u8], tint: Tint) {
    // Divided by 255 and rounded, in 16 bits and four pixels a time, so that the compiler can do many at once.
    let part = |c: u8, t: u16| {
        let v = c as u16 * t + 128;
        ((v + (v >> 8)) >> 8) as u8
    };
    let [r, g, b] = tint.map(u16::from);
    let four: [u16; 16] = std::array::from_fn(|i| [r, g, b, 255][i % 4]);
    let (many, rest) = pixels.as_chunks_mut::<16>();
    for p in many {
        *p = std::array::from_fn(|i| part(p[i], four[i]));
    }
    for (c, t) in rest.iter_mut().zip(four) {
        *c = part(*c, t);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_curve_has_its_key_points() {
        for day in [0, DAY_UNITS, 2 * DAY_UNITS, -DAY_UNITS] {
            assert_eq!(at(day), DAY);
        }
        assert_eq!(at(DAY_UNITS / 2), NIGHT);
        assert_eq!(at(-DAY_UNITS / 2), NIGHT);
        assert_eq!(at(DAY_UNITS / 4), NIGHT.map(|n| ((255.0 + n as f64) / 2.0).round() as u8));
        assert_eq!(at(DAY_UNITS / 4), at(3 * DAY_UNITS / 4));
        assert_eq!(at(-1), at(DAY_UNITS - 1));
        // An overflowed clock is just another phase.
        for clock in [i32::MAX, i32::MIN] {
            assert!(at(clock).iter().zip(NIGHT).all(|(&c, n)| c >= n));
        }
    }

    #[test]
    fn it_gets_darker_until_midnight_and_lighter_after() {
        let half = DAY_UNITS / 2;
        for clock in (0..half - 97).step_by(97) {
            for (one, two) in [(at(clock), at(clock + 97)), (at(2 * half - clock), at(2 * half - clock - 97))] {
                assert!(one.iter().zip(two).all(|(&a, b)| a >= b), "clock {clock}");
            }
        }
    }

    #[test]
    fn the_night_is_dark_and_blue() {
        let [r, g, b] = NIGHT;
        assert!(r < g && g < b && b < 170, "{NIGHT:?}");
    }

    #[test]
    fn no_map_means_no_night() {
        let game = Game { clock: DAY_UNITS / 2, ..Game::default() };
        assert_eq!(now(&game), DAY);
        assert_eq!(now(&Game { live: true, ..game }), NIGHT);
        // The clock stands while the game is paused, and so does the night.
        assert_eq!(now(&Game { live: true, paused: true, ..game }), NIGHT);
    }

    #[test]
    fn colours_are_rounded_and_alpha_stays() {
        let mut p = [200, 255, 0, 9, 12, 34, 56, 78];
        colour(&mut p, [200, 88, 135]);
        assert_eq!(p, [157, 88, 0, 9, 9, 12, 30, 78]);
        let mut same = [1, 2, 3, 4];
        colour(&mut same, DAY);
        assert_eq!(same, [1, 2, 3, 4]);
    }
}
