//! Text the app writes into the plugins' data files (career_match.ini, people_fixed.ini,
//! career_talk.ini, people.ini...) (F7 audit, F7-01 and F7-03). The plugins read those files a
//! line at a time and split each line on a few characters, so a value from a career file, a
//! roster or the person never holds a line break or any other control character (it would add
//! lines of its own), nor the characters its format splits on or quotes with.
//!
//! One sanitizer for every file: `field` drops what a value may not hold, `word` is a value that
//! sits between spaces, `line` a `key=value` line. `clean` says whether a value is already fine
//! (for the checks that refuse rather than clean).

/// What a value in a `key=value` line that a plugin may put in quotes or a console command holds
/// none of: a quote would end the quoted part, a ";" ends a console command
pub const QUOTED: &str = "\";";
/// What a word on a line of words holds none of: "|" splits gm_people's fields, "=" a trait's
/// key from its value (a word with an "=" reads as a trait), and the quote and ";" as above
pub const WORD: &str = "\";|=";

/// Whether a character never goes into a data file: a control character (CR, LF, tab, NUL...),
/// and the line and paragraph separators some readers break lines on
pub fn forbidden(ch: char) -> bool {
    ch.is_control() || matches!(ch, '\u{2028}' | '\u{2029}')
}

/// A value with every control character and every character in `forbid` dropped
pub fn field(s: &str, forbid: &str) -> String {
    s.chars().filter(|ch| !forbidden(*ch) && !forbid.contains(*ch)).collect()
}

/// A word on a line of words: `field` with WORD and spaces dropped as well (a space would make
/// it two words)
pub fn word(s: &str) -> String {
    s.chars().filter(|ch| !forbidden(*ch) && !ch.is_whitespace() && !WORD.contains(*ch)).collect()
}

/// A `key=value` line: the key is the code's own, the value a field with `forbid` dropped
pub fn line(key: &str, value: impl std::fmt::Display, forbid: &str) -> String {
    format!("{}={}", field(key, "="), field(&value.to_string(), forbid))
}

/// Whether a value already holds no control character and nothing in `forbid`
pub fn clean(s: &str, forbid: &str) -> bool {
    !s.chars().any(|ch| forbidden(ch) || forbid.contains(ch))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Hostile values never add a line, a field or a console command
    #[test]
    fn hostile_values_stay_one_value() {
        let evil = "x\r\nbots1=y\";quit;\"\u{0}\t\u{1b}[2J\u{2028}z";
        let f = field(evil, QUOTED);
        assert!(!f.contains(['\r', '\n', '"', ';', '\0', '\t', '\u{1b}', '\u{2028}']), "{f:?}");
        assert_eq!(f, "xbots1=yquit[2Jz");
        assert_eq!(word("arch|x y=z\n;\"w"), "archxyzw");
        assert_eq!(line("kind", "match\r\nbots1=x\";say hi;\"", QUOTED), "kind=matchbots1=xsay hi");
        assert_eq!(line("k\n=ey", 5, ""), "key=5");
        assert_eq!(line("map", "de_dust2", "").lines().count(), 1);
        // (what a plain value holds is kept: names with tags, accents, bars where they're fine)
        assert_eq!(field("[bH]Leek Ñandú|2", QUOTED), "[bH]Leek Ñandú|2");
        assert!(clean("de_dust2", WORD) && clean("bH|Leek", QUOTED));
        assert!(!clean("a\nb", "") && !clean("a|b", WORD) && !clean("a;b", QUOTED) && !clean("a\u{7f}", ""));
    }
}
