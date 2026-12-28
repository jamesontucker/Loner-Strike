//! (v8b) The written support line: what a bot says to someone who sounds really down when the model isn't asked
//! (prepare's DOWN_REFUSED), in the line's language: the game's own [r_distress] lines (botchat-lobby.ini), the same
//! ones gm_botchat's distress_heard says. Thai has no game lines (the game can't draw it): English's then.

/// botchat-lobby.ini of English and each AI language
const LOBBY: &[(&str, &str)] = &[
    ("en", include_str!("../../../../plugins/configs/gamemodes/botchat-lobby.ini")),
    ("de", include_str!("../../../../plugins/configs/gamemodes/botchat/de/botchat-lobby.ini")),
    ("es", include_str!("../../../../plugins/configs/gamemodes/botchat/es/botchat-lobby.ini")),
    ("pt-BR", include_str!("../../../../plugins/configs/gamemodes/botchat/pt-BR/botchat-lobby.ini")),
    ("pt-PT", include_str!("../../../../plugins/configs/gamemodes/botchat/pt-PT/botchat-lobby.ini")),
    ("ru", include_str!("../../../../plugins/configs/gamemodes/botchat/ru/botchat-lobby.ini")),
    ("uk", include_str!("../../../../plugins/configs/gamemodes/botchat/uk/botchat-lobby.ini")),
    ("pl", include_str!("../../../../plugins/configs/gamemodes/botchat/pl/botchat-lobby.ini")),
    ("zh-CN", include_str!("../../../../plugins/configs/gamemodes/botchat/zh-CN/botchat-lobby.ini")),
    ("zh-TW", include_str!("../../../../plugins/configs/gamemodes/botchat/zh-TW/botchat-lobby.ini")),
    ("fr", include_str!("../../../../plugins/configs/gamemodes/botchat/fr/botchat-lobby.ini")),
    ("it", include_str!("../../../../plugins/configs/gamemodes/botchat/it/botchat-lobby.ini")),
    ("ja", include_str!("../../../../plugins/configs/gamemodes/botchat/ja/botchat-lobby.ini")),
    ("ko", include_str!("../../../../plugins/configs/gamemodes/botchat/ko/botchat-lobby.ini")),
    ("lv", include_str!("../../../../plugins/configs/gamemodes/botchat/lv/botchat-lobby.ini")),
    ("tr", include_str!("../../../../plugins/configs/gamemodes/botchat/tr/botchat-lobby.ini")),
    ("ro", include_str!("../../../../plugins/configs/gamemodes/botchat/ro/botchat-lobby.ini")),
    ("bg", include_str!("../../../../plugins/configs/gamemodes/botchat/bg/botchat-lobby.ini")),
    ("cs", include_str!("../../../../plugins/configs/gamemodes/botchat/cs/botchat-lobby.ini")),
    ("sr", include_str!("../../../../plugins/configs/gamemodes/botchat/sr/botchat-lobby.ini")),
    ("hr", include_str!("../../../../plugins/configs/gamemodes/botchat/hr/botchat-lobby.ini")),
    ("lt", include_str!("../../../../plugins/configs/gamemodes/botchat/lt/botchat-lobby.ini")),
    ("kk", include_str!("../../../../plugins/configs/gamemodes/botchat/kk/botchat-lobby.ini")),
    ("uz", include_str!("../../../../plugins/configs/gamemodes/botchat/uz/botchat-lobby.ini")),
    ("hu", include_str!("../../../../plugins/configs/gamemodes/botchat/hu/botchat-lobby.ini")),
];

/// The [r_distress] lines of one botchat-lobby.ini, without their "who|" tags
fn lines_of(src: &str) -> Vec<&str> {
    let mut on = false;
    let mut out = Vec::new();
    for l in src.lines().map(str::trim) {
        if l.starts_with('[') {
            on = l == "[r_distress]";
            continue;
        }
        if on && !l.is_empty() && !l.starts_with(';') {
            let t = l.split_once('|').map_or(l, |(_, t)| t).trim();
            if !t.is_empty() {
                out.push(t);
            }
        }
    }
    out
}

/// A support line in `lang` (English's when it has none), which of them by `seed`
pub fn support_line(lang: &str, seed: usize) -> String {
    let code = super::lang::code(lang).unwrap_or("en");
    let pick = |l: &str| LOBBY.iter().find(|(c, _)| *c == l).map(|(_, s)| lines_of(s)).filter(|v| !v.is_empty());
    let v = pick(code).or_else(|| pick("en")).unwrap_or_default();
    v.get(seed % v.len().max(1)).map(|s| s.to_string()).unwrap_or_else(|| "hey, u ok?".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every AI language has its own support lines; Thai and an unknown code get English's
    #[test]
    fn a_support_line_in_every_ai_language() {
        for (l, src) in LOBBY {
            assert!(lines_of(src).len() >= 3, "{l}");
            assert!(!support_line(l, 7).is_empty() && !support_line(l, 7).contains('|'), "{l}");
        }
        let en = lines_of(LOBBY[0].1);
        assert!(en.contains(&support_line("th", 2).as_str()) && en.contains(&support_line("xx", 0).as_str()));
        assert_ne!(support_line("de", 0), support_line("en", 0));
    }
}
