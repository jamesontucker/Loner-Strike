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
];

/// The sections whose lines are everyday chat: idle talk, a round won or lost, thanks, how are you, a death
const SECTIONS: &[&str] = &["idle", "round_win", "round_lose", "nice_shot", "r_ns_thanks", "r_lucky_back", "r_howru", "death", "tilt"];

/// Who said them: made-up handles, none a bot's or person's name in the game
const NAMES: &[&str] = &["n1k", "Frost", "ded", "Oxy", "Tank", "zz"];

fn pools() -> &'static HashMap<&'static str, Vec<String>> {
    static P: OnceLock<HashMap<&'static str, Vec<String>>> = OnceLock::new();
    P.get_or_init(|| FILES.iter().map(|(l, a, b)| (*l, [*a, *b].iter().flat_map(|t| lines(t)).collect())).collect())
}

/// A file's lines in SECTIONS, as typed: the condition before "|" and a leading "@" (team chat) off; none with a
/// placeholder, an answer asked for or a mark the plugin reads; 6 to 60 letters (Chinese 3), all shown by the game
fn lines(text: &str) -> Vec<String> {
    let mut out = Vec::new();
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
        let t = l.split_once('|').map_or(l, |(_, t)| t).trim().trim_start_matches('@').trim();
        let n = t.chars().count();
        // (Chinese says in 3 letters what takes 6 elsewhere)
        let least = if t.chars().any(|c| (0x3400..=0x9FFF).contains(&(c as u32))) { 3 } else { 6 };
        if t.contains(['{', '}', '>', '<', '%', '|']) || !(least..=60).contains(&n) {
            continue;
        }
        if let Some(t) = super::reply::game_text(t) {
            if !out.contains(&t) {
                out.push(t);
            }
        }
    }
    out
}

/// `n` lines of the language for a moment (`seed`: the same moment gets the same lines), as "Who>all: text"
/// chat lines; none for a language without our lines here
pub fn examples(lang: &str, seed: &str, n: usize) -> Vec<String> {
    let Some(pool) = super::lang::code(lang).and_then(|l| pools().get(l)).filter(|p| p.len() >= n) else { return Vec::new() };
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
            assert!(p.len() >= 100, "{l}: {}", p.len());
            assert!(p.iter().all(|t| !t.contains(['{', '>', '|']) && t.chars().count() <= 60), "{l}");
        }
        let a = examples("ru", "Gordon|привет", 3);
        assert_eq!(a.len(), 3);
        assert_eq!(a, examples("ru", "Gordon|привет", 3));
        assert!(a.iter().all(|l| l.contains(">all: ")), "{a:?}");
        assert!(a.iter().all(|l| crate::smartchat::lang::written_in(l.split_once(": ").unwrap().1, "ru")), "{a:?}");
        assert!(examples("en", "x", 3).is_empty() && examples("ja", "x", 3).is_empty());
        assert_eq!(examples("ua", "x", 2).len(), 2);
    }
}
