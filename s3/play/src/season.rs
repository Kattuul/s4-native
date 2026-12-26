//! The season derived from the game's clock, for optional season graphics over the HD packs (`hdpack.rs`).
//! Purely graphical: nothing of the game's state is read but the clock, and nothing is written.
//!
//! In the G0 loading measurements the clock was not restored from the savegame and started at 0 again, so
//! the derived season was spring until the clock advanced (limits: EVIDENZREGISTER.md, S3-CLOCK). No new persistent
//! time base is introduced here; a season that survives saving and loading would be a separate work package.

/// The four seasons, in the order the clock runs through them. `name` is the subfolder of the pack directory.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Season {
    Spring,
    Summer,
    Autumn,
    Winter,
}

impl Season {
    pub const ALL: [Season; 4] = [Season::Spring, Season::Summer, Season::Autumn, Season::Winter];

    /// The subfolder of the pack directory the packs of this season lie in.
    pub fn name(self) -> &'static str {
        match self {
            Season::Spring => "spring",
            Season::Summer => "summer",
            Season::Autumn => "autumn",
            Season::Winter => "winter",
        }
    }

    pub fn parse(s: &str) -> Option<Season> {
        Season::ALL.into_iter().find(|s2| s2.name() == s.trim().to_ascii_lowercase())
    }
}

/// Clock units per year, unless `S3_HD_SEASON_YEAR` says otherwise. The clock gains +4 per map loop turn (statically
/// confirmed, S3-CLOCK). The measured SDL-dummy median was 64 ms per step; the game's speed setting and real hardware
/// remain unmeasured, so a year's real time is undefined — at that median it would be about 4 1/4 minutes, a minute
/// per season.
pub const YEAR: i32 = 16000;

/// The season at `clock`, with a year of `year` clock units. The boundaries lie at every quarter of the year
/// (rounded up to whole units); the clock wraps around, and negative values count back from the year's end.
pub fn of(clock: i32, year: i32) -> Season {
    let year = (year as i64).max(4);
    match (clock as i64).rem_euclid(year) * 4 / year {
        0 => Season::Spring,
        1 => Season::Summer,
        2 => Season::Autumn,
        _ => Season::Winter,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_and_parse_roundtrip() {
        for s in Season::ALL {
            assert_eq!(Season::parse(s.name()), Some(s));
            assert_eq!(Season::parse(&s.name().to_uppercase()), Some(s));
        }
        assert_eq!(Season::parse("harvest"), None);
        assert_eq!(Season::parse(""), None);
    }

    #[test]
    fn starts_in_spring_and_wraps_at_the_years_end() {
        // In the measured loading cases, the clock starts at 0: spring.
        assert_eq!(of(0, YEAR), Season::Spring);
        assert_eq!(of(YEAR - 1, YEAR), Season::Winter);
        assert_eq!(of(YEAR, YEAR), Season::Spring);
        assert_eq!(of(2 * YEAR + 1, YEAR), Season::Spring);
    }

    #[test]
    fn boundaries_lie_at_the_quarters() {
        let q = YEAR / 4;
        for (i, s) in Season::ALL.into_iter().enumerate() {
            let at = i as i32 * q;
            assert_eq!(of(at, YEAR), s, "first unit of {}", s.name());
            if i > 0 {
                assert_eq!(of(at - 1, YEAR), Season::ALL[i - 1], "last unit before {}", s.name());
            }
        }
    }

    #[test]
    fn negative_clocks_count_back_from_the_years_end() {
        assert_eq!(of(-1, YEAR), Season::Winter);
        assert_eq!(of(-(YEAR / 4), YEAR), Season::Winter);
        assert_eq!(of(-(YEAR / 4) - 1, YEAR), Season::Autumn);
        assert_eq!(of(-YEAR, YEAR), Season::Spring);
        assert_eq!(of(i32::MIN, YEAR), of(i32::MIN.rem_euclid(YEAR), YEAR));
    }

    #[test]
    fn a_short_year_still_covers_every_unit() {
        // With a year of 4 units every unit is its own season; uneven years round the boundaries up.
        for (clock, s) in [(0, Season::Spring), (1, Season::Summer), (2, Season::Autumn), (3, Season::Winter), (4, Season::Spring)] {
            assert_eq!(of(clock, 4), s);
        }
        let seen: std::collections::HashSet<_> = (0..7).map(|c| of(c, 7)).collect();
        assert_eq!(seen.len(), 4);
        // A year of 0 or less must not divide by zero; it is treated as the shortest year.
        assert_eq!(of(5, 0), of(5, 4));
        assert_eq!(of(5, -3), of(5, 4));
    }
}
