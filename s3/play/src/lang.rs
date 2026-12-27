//! The language of what s3play says itself: the terminal's messages, `--help` and the lines `--slot-names` adds to the save menu.
//! German or English. Traces and other output for developers (`S3_*_TRACE`, `S4_FPS` ...) and `--display list`, which the launcher
//! reads, are the same in both.

use std::sync::OnceLock;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    De,
    En,
}

static LANG: OnceLock<Lang> = OnceLock::new();

/// `--lang` or `S3_LANG`: None for a value that is neither a language nor `auto`; `Some(None)` for the system's language.
fn parse(s: &str) -> Option<Option<Lang>> {
    match s.trim().to_ascii_lowercase().as_str() {
        "" | "auto" => Some(None),
        "de" => Some(Some(Lang::De)),
        "en" => Some(Some(Lang::En)),
        _ => None,
    }
}

/// The system's language, from the variables gettext uses: German for German and where none is set (German is the project's
/// first language), else English. The launcher follows the same rules (`s3/launcher/sprache.py`).
fn system(var: impl Fn(&str) -> Option<String>) -> Lang {
    let locale = ["LC_ALL", "LC_MESSAGES", "LANG"].into_iter().filter_map(&var).find(|v| !v.is_empty()).unwrap_or_default();
    let code = |s: &str| s.split(['_', '.', '@']).next().unwrap_or("").to_ascii_lowercase();
    if matches!(code(&locale).as_str(), "" | "c" | "posix") {
        return Lang::De;
    }
    let list = var("LANGUAGE").unwrap_or_default();
    let known = |s: &str| match code(s).as_str() {
        "de" => Some(Lang::De),
        "en" => Some(Lang::En),
        _ => None,
    };
    list.split(':').chain([locale.as_str()]).find_map(known).unwrap_or(Lang::En)
}

/// Decides the language, before anything is said. `option`: the value of `--lang`, which goes before `S3_LANG`.
/// Returns a value that is no language; the system's language applies then.
pub fn init(option: Option<String>) -> Result<(), String> {
    let var = |n: &str| std::env::var(n).ok();
    let wanted = option.or_else(|| var("S3_LANG")).unwrap_or_default();
    let parsed = parse(&wanted);
    let _ = LANG.set(parsed.flatten().unwrap_or_else(|| system(var)));
    parsed.map(|_| ()).ok_or(wanted)
}

pub fn german() -> bool {
    *LANG.get().unwrap_or(&Lang::De) == Lang::De
}

/// The German or the English text.
pub fn pick<'a>(de: &'a str, en: &'a str) -> &'a str {
    if german() { de } else { en }
}

/// Like `format!`, with a German and an English text for the same arguments.
macro_rules! tr {
    ($de:literal, $en:literal $(, $a:expr)* $(,)?) => {
        if $crate::lang::german() { format!($de $(, $a)*) } else { format!($en $(, $a)*) }
    };
}

/// Like `eprintln!`, with a German and an English text for the same arguments.
macro_rules! say {
    ($($a:tt)*) => { eprintln!("{}", $crate::lang::tr!($($a)*)) };
}

pub(crate) use {say, tr};

pub const HELP_DE: &str = include_str!("help.de.txt");
pub const HELP_EN: &str = include_str!("help.en.txt");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_of_the_option() {
        assert_eq!(parse(""), Some(None));
        assert_eq!(parse("Auto"), Some(None));
        assert_eq!(parse(" DE "), Some(Some(Lang::De)));
        assert_eq!(parse("en"), Some(Some(Lang::En)));
        assert_eq!(parse("fr"), None);
    }

    #[test]
    fn language_of_the_system() {
        // The same cases as in s3/launcher/tests/test_kern.py.
        for (vars, lang) in [
            ("", Lang::De),
            ("LANG=C.UTF-8", Lang::De),
            ("LANG=POSIX", Lang::De),
            ("LANG=de_DE.UTF-8", Lang::De),
            ("LANG=de_AT@euro", Lang::De),
            ("LANG=en_US.UTF-8", Lang::En),
            ("LANG=fr_FR.UTF-8", Lang::En),
            ("LANG=de_DE.UTF-8 LC_MESSAGES=en_GB.UTF-8", Lang::En),
            ("LANG=en_US.UTF-8 LC_MESSAGES= LC_ALL=de_DE.UTF-8", Lang::De),
            ("LANG=en_US.UTF-8 LANGUAGE=de", Lang::De),
            ("LANG=fr_FR.UTF-8 LANGUAGE=fr:de:en", Lang::De),
            ("LANG=C LANGUAGE=en", Lang::De),
        ] {
            let var = |n: &str| vars.split(' ').find_map(|v| v.strip_prefix(n)?.strip_prefix('=')).map(String::from);
            assert_eq!(system(var), lang, "{vars}");
        }
    }

    #[test]
    fn both_helps_name_the_same_options() {
        let names = |help: &str| {
            let mut n: Vec<String> = help
                .split(|c: char| c.is_whitespace() || "[](),;:=|/<>".contains(c))
                .filter(|w| w.starts_with("--") || w.starts_with("S3_") || w.starts_with("S4_"))
                .map(|w| w.trim_end_matches('.').to_string())
                .collect();
            n.sort();
            n.dedup();
            n
        };
        assert!(names(HELP_DE).contains(&"--lang".to_string()));
        assert_eq!(names(HELP_DE), names(HELP_EN));
    }
}
