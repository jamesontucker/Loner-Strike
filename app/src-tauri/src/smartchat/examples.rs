//! Lines of our own bot chat in a language (botchat/<lang>/: written by native pub players of that country, crude
//! where the English is), shown to Loner-Strike's trained model as chat from a moment before, so its reply reads
//! the way that language's pub chat does. For the languages the Full model writes besides English (catalog
//! langs); English needs none (the model's own). Checked on the Full model, 2026-12-16 (smartchat
//! full_model_in_its_languages): see HANDOVER-integration.md, fix-ai-langs-120 round 3.

use std::collections::HashMap;
use std::sync::OnceLock;

/// (language, botchat.ini, botchat-replies.ini)
const FILES: &[(&str, &str, &str)] = &[
    ("de", include_str!("../../../../plugins/configs/gamemodes/botchat/de/botchat.ini"), include_str!("../../../../plugins/configs/gamemodes/botchat/de/botchat-replies.ini")),
    ("es", include_str!("../../../../plugins/configs/gamemodes/botchat/es/botchat.ini"), include_str!("../../../../plugins/configs/gamemodes/botchat/es/botchat-replies.ini")),
    ("pt-BR", include_str!("../../../../plugins/configs/gamemodes/botchat/pt-BR/botchat.ini"), include_str!("../../../../plugins/configs/gamemodes/botchat/pt-BR/botchat-replies.ini")),
    ("ru", include_str!("../../../../plugins/configs/gamemodes/botchat/ru/botchat.ini"), include_str!("../../../../plugins/configs/gamemodes/botchat/ru/botchat-replies.ini")),
    ("uk", include_str!("../../../../plugins/configs/gamemodes/botchat/uk/botchat.ini"), include_str!("../../../../plugins/configs/gamemodes/botchat/uk/botchat-replies.ini")),
    ("pl", include_str!("../../../../plugins/configs/gamemodes/botchat/pl/botchat.ini"), include_str!("../../../../plugins/configs/gamemodes/botchat/pl/botchat-replies.ini")),
    ("zh-CN", include_str!("../../../../plugins/configs/gamemodes/botchat/zh-CN/botchat.ini"), include_str!("../../../../plugins/configs/gamemodes/botchat/zh-CN/botchat-replies.ini")),
    ("fr", include_str!("../../../../plugins/configs/gamemodes/botchat/fr/botchat.ini"), include_str!("../../../../plugins/configs/gamemodes/botchat/fr/botchat-replies.ini")),
    ("it", include_str!("../../../../plugins/configs/gamemodes/botchat/it/botchat.ini"), include_str!("../../../../plugins/configs/gamemodes/botchat/it/botchat-replies.ini")),
    ("ja", include_str!("../../../../plugins/configs/gamemodes/botchat/ja/botchat.ini"), include_str!("../../../../plugins/configs/gamemodes/botchat/ja/botchat-replies.ini")),
    ("ko", include_str!("../../../../plugins/configs/gamemodes/botchat/ko/botchat.ini"), include_str!("../../../../plugins/configs/gamemodes/botchat/ko/botchat-replies.ini")),
    ("lv", include_str!("../../../../plugins/configs/gamemodes/botchat/lv/botchat.ini"), include_str!("../../../../plugins/configs/gamemodes/botchat/lv/botchat-replies.ini")),
    ("tr", include_str!("../../../../plugins/configs/gamemodes/botchat/tr/botchat.ini"), include_str!("../../../../plugins/configs/gamemodes/botchat/tr/botchat-replies.ini")),
    ("pt-PT", include_str!("../../../../plugins/configs/gamemodes/botchat/pt-PT/botchat.ini"), include_str!("../../../../plugins/configs/gamemodes/botchat/pt-PT/botchat-replies.ini")),
    ("zh-TW", include_str!("../../../../plugins/configs/gamemodes/botchat/zh-TW/botchat.ini"), include_str!("../../../../plugins/configs/gamemodes/botchat/zh-TW/botchat-replies.ini")),
    ("ro", include_str!("../../../../plugins/configs/gamemodes/botchat/ro/botchat.ini"), include_str!("../../../../plugins/configs/gamemodes/botchat/ro/botchat-replies.ini")),
    ("bg", include_str!("../../../../plugins/configs/gamemodes/botchat/bg/botchat.ini"), include_str!("../../../../plugins/configs/gamemodes/botchat/bg/botchat-replies.ini")),
    ("cs", include_str!("../../../../plugins/configs/gamemodes/botchat/cs/botchat.ini"), include_str!("../../../../plugins/configs/gamemodes/botchat/cs/botchat-replies.ini")),
    ("sr", include_str!("../../../../plugins/configs/gamemodes/botchat/sr/botchat.ini"), include_str!("../../../../plugins/configs/gamemodes/botchat/sr/botchat-replies.ini")),
    ("hr", include_str!("../../../../plugins/configs/gamemodes/botchat/hr/botchat.ini"), include_str!("../../../../plugins/configs/gamemodes/botchat/hr/botchat-replies.ini")),
    ("lt", include_str!("../../../../plugins/configs/gamemodes/botchat/lt/botchat.ini"), include_str!("../../../../plugins/configs/gamemodes/botchat/lt/botchat-replies.ini")),
    ("kk", include_str!("../../../../plugins/configs/gamemodes/botchat/kk/botchat.ini"), include_str!("../../../../plugins/configs/gamemodes/botchat/kk/botchat-replies.ini")),
    ("uz", include_str!("../../../../plugins/configs/gamemodes/botchat/uz/botchat.ini"), include_str!("../../../../plugins/configs/gamemodes/botchat/uz/botchat-replies.ini")),
    ("hu", include_str!("../../../../plugins/configs/gamemodes/botchat/hu/botchat.ini"), include_str!("../../../../plugins/configs/gamemodes/botchat/hu/botchat-replies.ini")),
];

/// The sections whose lines are everyday chat: idle talk, a round won or lost, thanks, how are you, a death
const SECTIONS: &[&str] = &["idle", "round_win", "round_lose", "nice_shot", "r_ns_thanks", "r_lucky_back", "r_howru", "death", "tilt"];

/// Who said them: made-up handles, none a bot's or person's name in the game
const NAMES: &[&str] = &["n1k", "Frost", "ded", "Oxy", "Tank", "zz"];

/// A language's lines: every one (for "Bots can be rude" on), and the ones for rude off
struct Pool {
    all: Vec<String>,
    polite: Vec<String>,
}

fn pools() -> &'static HashMap<&'static str, Pool> {
    static P: OnceLock<HashMap<&'static str, Pool>> = OnceLock::new();
    P.get_or_init(|| {
        FILES
            .iter()
            .map(|(l, a, b)| {
                // (one line written both with rude=1 and without it: fit for rude off)
                let every: Vec<(String, bool)> = [*a, *b].iter().flat_map(|t| lines(t)).collect();
                let mut lines: Vec<(String, bool)> = Vec::new();
                for (t, rude) in &every {
                    if !lines.iter().any(|(u, _)| u == t) {
                        lines.push((t.clone(), *rude && every.iter().all(|(u, r)| u != t || *r)));
                    }
                }
                // never a slur; with rude off none the game says only with rude on (rude=1), and none the reply filter
                // would drop from a reply with rude off: read in the language, its twin and the line's own letters'
                // languages (wordlist::scope without guessing the language: the line is known to be this one, and
                // guessing every line's language would make the first request wait)
                let me: Vec<usize> = super::lang::index(l).into_iter().chain(super::lang::index(l).and_then(super::lang::twin)).collect();
                let langs = |t: &str| -> Vec<usize> { me.iter().copied().chain(super::wordlist::script_langs(t)).collect() };
                // (nor "kill yourself" talk, nor a line asking for pictures, where they live or to meet: the model is never
                // shown them, rude or not)
                let lines: Vec<(String, bool)> = lines
                    .into_iter()
                    .filter(|(t, _)| {
                        !super::reply::has_slur(t) && !super::reply::slur_in(t, &langs(t)) && !super::reply::has_self_harm(t) && !super::reply::self_harm_in(t, &langs(t))
                            && !super::reply::has_seek(t) && !super::reply::seek_in(t, &langs(t))
                    })
                    .collect();
                let polite = lines.iter().filter(|(t, rude)| !rude && !super::reply::has_insult(t) && !super::reply::insult_in(t, &langs(t))).map(|(t, _)| t.clone()).collect();
                (*l, Pool { all: lines.into_iter().map(|(t, _)| t).collect(), polite })
            })
            .collect()
    })
}

/// A file's lines in SECTIONS, as typed, and whether the game says it only with "Bots can be rude" on (its
/// condition has rude=1): the condition before "|" and a leading "@" (team chat) off; none with a placeholder,
/// an answer asked for or a mark the plugin reads; 6 to 60 letters (Chinese 3), all shown by the game
fn lines(text: &str) -> Vec<(String, bool)> {
    let mut out: Vec<(String, bool)> = Vec::new();
    let mut keep = false;
    for l in text.trim_start_matches('\u{feff}').lines() {
        let l = l.trim();
        if l.starts_with('[') {
            keep = SECTIONS.iter().any(|s| l == format!("[{s}]"));
            continue;
        }
        if !keep || l.is_empty() || l.starts_with(';') {
            continue;
        }
        let (cond, t) = l.split_once('|').unwrap_or(("", l));
        let rude = cond.split_whitespace().any(|c| c == "rude=1");
        let t = t.trim().trim_start_matches('@').trim();
        let n = t.chars().count();
        // (Chinese says in 3 letters what takes 6 elsewhere)
        let least = if t.chars().any(|c| (0x3400..=0x9FFF).contains(&(c as u32))) { 3 } else { 6 };
        if t.contains(['{', '}', '>', '<', '%', '|']) || !(least..=60).contains(&n) {
            continue;
        }
        if let Some(t) = super::reply::game_text(t) {
            // (duplicates stay: pools() keeps one, fit for rude off when any copy is)
            out.push((t, rude));
        }
    }
    out
}

/// `n` lines of the language for a moment (`seed`: the same moment gets the same lines), as "Who>all: text"
/// chat lines; none for a language without our lines here. With `rude` off, only lines fit for rude off: the
/// model writes like the lines it's shown.
pub fn examples(lang: &str, seed: &str, n: usize, rude: bool) -> Vec<String> {
    let Some(pool) = super::lang::code(lang).and_then(|l| pools().get(l)).map(|p| if rude { &p.all } else { &p.polite }).filter(|p| p.len() >= n) else { return Vec::new() };
    // (FNV-1a of the seed: no randomness, so a request asked twice reads the same)
    let mut h: u64 = 0xcbf29ce484222325;
    for b in seed.bytes() {
        h = (h ^ b as u64).wrapping_mul(0x100000001b3);
    }
    let mut out: Vec<String> = Vec::new();
    let mut used: Vec<usize> = Vec::new();
    for k in 0..n as u64 {
        let mut i = ((h >> (k * 7)) as usize ^ (k as usize * 7919)) % pool.len();
        while used.contains(&i) {
            i = (i + 1) % pool.len();
        }
        used.push(i);
        out.push(format!("{}>all: {}", NAMES[(h as usize + k as usize) % NAMES.len()], pool[i]));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_full_language_has_lines_to_show() {
        for (l, _, _) in FILES {
            let p = &pools()[l];
            assert!(p.all.len() >= 100 && p.polite.len() >= 100, "{l}: {} {}", p.all.len(), p.polite.len());
            assert!(p.all.iter().all(|t| !t.contains(['{', '>', '|']) && t.chars().count() <= 60), "{l}");
        }
        let a = examples("ru", "Gordon|привет", 3, true);
        assert_eq!(a.len(), 3);
        assert_eq!(a, examples("ru", "Gordon|привет", 3, true));
        assert!(a.iter().all(|l| l.contains(">all: ")), "{a:?}");
        assert!(a.iter().all(|l| crate::smartchat::lang::written_in(l.split_once(": ").unwrap().1, "ru")), "{a:?}");
        assert!(examples("en", "x", 3, true).is_empty() && examples("nl", "x", 3, false).is_empty());
        assert_eq!(examples("ua", "x", 2, false).len(), 2);
    }

    /// With "Bots can be rude" off the model is never shown a line the game keeps for rude on, nor one the reply
    /// filter would drop; with it on it sees the crude ones too; never a slur or "kill yourself" talk
    #[test]
    fn rude_off_examples_are_clean() {
        use crate::smartchat::reply::{has_insult_in, has_self_harm_in, has_slur_in};
        let (mut all, mut polite) = (0, 0);
        for (l, a, b) in FILES {
            let p = &pools()[l];
            // (a line written both with rude=1 and without it is fit for rude off)
            let every: Vec<(String, bool)> = [a, b].iter().flat_map(|t| lines(t)).collect();
            let rude_only: Vec<&String> = every.iter().filter(|(t, r)| *r && !every.iter().any(|(u, q)| u == t && !q)).map(|(t, _)| t).collect();
            for t in &p.polite {
                assert!(!rude_only.contains(&t) && !has_insult_in(t, l) && !has_slur_in(t, l), "{l}: {t}");
            }
            assert!(p.all.iter().all(|t| !has_slur_in(t, l) && !has_self_harm_in(t, l) && !crate::smartchat::reply::has_seek_in(t, l)), "{l}");
            assert!(p.all.len() >= p.polite.len(), "{l}");
            (all, polite) = (all + p.all.len(), polite + p.polite.len());
            // (every seed, both ways)
            for seed in ["Gordon|hi", "Mira|gg", "x|y", "Sven|ну и лаги", "Kev|rush b"] {
                for line in examples(l, seed, 3, false) {
                    let t = line.split_once(": ").unwrap().1;
                    assert!(p.polite.iter().any(|x| x == t), "{l}: {t}");
                }
            }
        }
        // (some lines are for rude on only)
        assert!(all > polite, "{all} {polite}");
    }
}
