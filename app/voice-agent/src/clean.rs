//! What Whisper heard, tidied for the bots: site letters it writes as words ("rush be"), bot
//! names it hears a little wrong ("Derrick" for Derek), fillers ("uh", "yo bro"), the same call
//! said three times. The bot chat (gm_botchat) does the understanding.
//!
//! In every language (lang.rs): fillers, the same call said again, bot names put right (written
//! in Cyrillic too: "Дерек" is Derek). English only: the site letters and the understanding
//! model's commands (with_intent), which are English; other languages go to the bots as said.

use regex::Regex;
use std::sync::OnceLock;

struct Fixes {
    rules: Vec<(Regex, &'static str)>,
    filler: Regex,
    lead: Regex,
    tail: Regex,
}

/// A language's fixes (English's for a language it doesn't know).
fn fixes(lang: &str) -> &'static Fixes {
    static F: OnceLock<Vec<(&'static str, Fixes)>> = OnceLock::new();
    let all = F.get_or_init(|| {
        let r = |p: &str| Regex::new(p).unwrap();
        let verbs = "to|rush|go|at|on|in|hit|take|rotate|site|bombsite|stack|push|retake|plant|smoke|flash|fake";
        crate::lang::ALL
            .iter()
            .map(|&l| {
                // (Chinese has no spaces between words: no word edges to look for)
                let (b, sep) = if l == "zh" { ("", r"[\s,，、]") } else { (r"\b", r"[\s,]") };
                let fixes = Fixes {
                    rules: if l == "en" {
                        vec![
                            (r(r"(?i)\brush(?:ay|a)\b"), "rush A"),
                            (r(&format!(r"(?i)\b({verbs})\s+(?:be|bee)\b")), "$1 B"),
                            (r(&format!(r"(?i)\b({verbs})\s+(?:a|ay|eh)(\s*(?:[.,!?]|$))")), "$1 A$2"),
                            (r(r"(?i)\bbomb ?sight\b"), "bombsite"),
                            (r(r"(?i)\bbon ?sight\b"), "bombsite"),
                        ]
                    } else {
                        Vec::new()
                    },
                    filler: if l == "en" {
                        r(r"(?i)\b(?:uh+|um+|erm+|uhm+|hmm+)\b,?\s*|\b(?:like|you know|i mean),\s*")
                    } else {
                        r(&format!(r"(?i){b}(?:{}){b}[,，]?\s*", crate::lang::fillers(l)))
                    },
                    lead: r(&format!(r"(?i)^(?:(?:{}){b}{sep}*)+", crate::lang::lead_words(l))),
                    // (a clause that's only one of them goes too: "..., né.")
                    tail: r(&format!(r"(?i)(?:(?:^|{sep}+)(?:{}){b})+$", crate::lang::tail_words(l))),
                };
                (l, fixes)
            })
            .collect()
    });
    all.iter().find(|(l, _)| *l == lang).or_else(|| all.first()).map(|(_, f)| f).unwrap()
}

/// Whisper's empty or made-up lines on silence and noise: dropped.
pub fn junk(text: &str, lang: &str) -> bool {
    // (Turkish's İ lowercases with a dot over it: dropped, so "izlediğiniz" matches)
    let t = text.trim().trim_matches(|c: char| ".!?,¡¿。！？，…".contains(c)).to_lowercase().replace('\u{307}', "");
    if crate::lang::made_up(lang).contains(&t.as_str()) || crate::lang::CREDITS.iter().any(|c| t.contains(c)) {
        return true;
    }
    // (a sound, not words: "Mm-.", "Hmm", "Uh")
    let letters: String = t.chars().filter(|c| c.is_alphabetic()).collect();
    let mumble = !letters.is_empty() && letters.len() <= 4 && ["m", "h", "u", "a", "e", "o"].iter().any(|s| letters.starts_with(s))
        && letters.chars().all(|c| "mhuaeo".contains(c));
    mumble
        || t.is_empty()
        || t.starts_with('[')
        || t.starts_with('(')
        || t.starts_with('*')
        || ["you", "thank you", "thanks for watching", "bye", "blank_audio", "silence", "music"].contains(&t.as_str())
}

fn callouts(text: &str, lang: &str) -> String {
    let mut t = text.to_string();
    for (re, to) in &fixes(lang).rules {
        t = re.replace_all(&t, *to).into_owned();
    }
    t
}

/// A rough sound of a name: Derek, Derrick and Deric all "drk".
fn sound_key(w: &str) -> String {
    let mut w = w.to_lowercase();
    for (a, b) in [("ph", "f"), ("ck", "k"), ("q", "k"), ("c", "k"), ("z", "s"), ("y", "i"), ("wh", "w")] {
        w = w.replace(a, b);
    }
    let mut out = String::new();
    for (i, ch) in w.chars().enumerate() {
        if i > 0 && "aeiouh".contains(ch) {
            continue;
        }
        if out.chars().last() != Some(ch) {
            out.push(ch);
        }
    }
    out
}

fn edits(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.iter().enumerate() {
        let mut cur = vec![i + 1];
        for (j, cb) in b.iter().enumerate() {
            cur.push((prev[j + 1] + 1).min(cur[j] + 1).min(prev[j] + usize::from(ca != cb)));
        }
        prev = cur;
    }
    prev[b.len()]
}

const COMMON: &[&str] = &[
    "a", "an", "the", "to", "go", "me", "my", "you", "your", "we", "us", "they", "them", "he", "she", "it", "is", "are", "was", "be",
    "b", "on", "in", "at", "of", "for", "and", "or", "but", "so", "no", "yes", "ok", "okay", "hey", "yo", "bro", "dude", "guys", "man",
    "come", "rush", "push", "wait", "hold", "stop", "follow", "cover", "drop", "give", "bomb", "money", "gun", "nice", "good", "bad",
    "one", "two", "three", "four", "five", "long", "short", "mid", "site", "spawn", "left", "right", "back", "front", "here", "there",
    "that", "this", "what", "where", "how", "who", "why", "when", "lets", "let", "get", "got", "have", "has", "just", "now", "all",
    "some", "any", "every", "everyone", "team", "please", "thanks", "low", "high", "up", "down", "out", "over", "under", "behind",
    "check", "watch", "look", "see", "saw", "shot", "dead", "kill", "killed", "flash", "smoke", "nade", "eco", "force", "buy", "awp",
    "fake", "plant", "defuse", "rotate", "trade", "split", "save", "fall",
];

/// The parts of the bots' names worth matching ("Derek S." -> "Derek"; "::CoD:: Gill" -> "CoD", "Gill").
pub fn name_parts(bots: &[String]) -> Vec<String> {
    let mut parts: Vec<String> = Vec::new();
    for b in bots {
        for p in b.split(|c: char| !c.is_alphanumeric()) {
            if p.len() >= 3 && !COMMON.contains(&p.to_lowercase().as_str()) && !parts.iter().any(|x| x.eq_ignore_ascii_case(p)) {
                parts.push(p.to_string());
            }
        }
    }
    parts
}

/// A name in the first two words of each part of the line, heard a little off, put right.
fn fix_names(text: &str, parts: &[String]) -> String {
    let fix_clause = |clause: &str| -> String {
        let mut words: Vec<String> = clause.split(' ').map(str::to_string).collect();
        let mut seen = 0;
        for w in words.iter_mut() {
            let core: String = w.chars().filter(|c| c.is_alphanumeric()).collect();
            if core.is_empty() {
                continue;
            }
            seen += 1;
            if seen > 2 {
                break;
            }
            // (a name Whisper wrote in Cyrillic is matched as Latin letters: "Дерек", Derek)
            let lw = crate::lang::latin(&core);
            if COMMON.contains(&lw.as_str()) || lw.chars().count() < 3 || parts.iter().any(|p| p.eq_ignore_ascii_case(&core)) {
                continue;
            }
            let hit = parts.iter().find(|p| {
                let pl = p.to_lowercase();
                pl.chars().next() == lw.chars().next()
                    // (by sound only from 4 letters: Turkish "gel" sounds like Gill)
                    && ((lw.chars().count() >= 4 && sound_key(&lw) == sound_key(p)) || edits(&lw, &pl) <= if p.len() <= 5 { 1 } else { 2 })
            });
            if let Some(p) = hit {
                *w = w.replace(&core, p);
            }
        }
        words.join(" ")
    };
    let mut out = String::new();
    let mut clause = String::new();
    for ch in text.chars() {
        if ",.!?，。！？、".contains(ch) {
            out.push_str(&fix_clause(&clause));
            out.push(ch);
            clause.clear();
        } else {
            clause.push(ch);
        }
    }
    out.push_str(&fix_clause(&clause));
    out
}

fn key(c: &str) -> String {
    // ("come to b, guys" and "come to b" are the same thing said twice)
    let c = Regex::new(r"(?i)[\s,]*\bguys\b").unwrap().replace_all(c, "");
    c.chars().filter(|c| c.is_alphanumeric()).collect::<String>().to_lowercase()
}

/// Fillers out, repeats said once: "Uh, rush be, rush be, rush be, guys." -> "Rush B."
fn tidy(text: &str, lang: &str) -> String {
    let f = fixes(lang);
    let text = f.filler.replace_all(text, "").into_owned();
    const ENDS: [char; 6] = ['.', '!', '?', '。', '！', '？'];
    // (Chinese: its own commas, and no space after them)
    let (commas, join): (&[char], &str) = if lang == "zh" { (&[',', '，', '、'], "，") } else { (&[','], ", ") };
    let mut sentences: Vec<String> = Vec::new();
    let mut rest = text.trim();
    while !rest.is_empty() {
        let cut = rest.find(ENDS).map(|i| i + rest[i..].chars().next().map_or(1, char::len_utf8)).unwrap_or(rest.len());
        let s = &rest[..cut];
        rest = rest[cut..].trim_start();
        let body = s.trim_end_matches(|c: char| ENDS.contains(&c) || c == ' ');
        let end = s[body.len()..].trim().chars().next().map(String::from).unwrap_or_default();
        let mut clauses: Vec<String> = Vec::new();
        for c in body.split(commas) {
            let c = f.lead.replace(c.trim(), "").into_owned();
            let c = f.tail.replace(c.trim(), "").trim().to_string();
            if !c.is_empty() && clauses.last().map(|l| key(l) != key(&c)).unwrap_or(true) {
                clauses.push(c);
            }
        }
        if clauses.is_empty() {
            continue;
        }
        let sent = format!("{}{}", clauses.join(join), end);
        if sentences.last().map(|l| key(l) != key(&sent)).unwrap_or(true) {
            sentences.push(sent);
        }
    }
    let t = sentences.join(if lang == "zh" { "" } else { " " });
    let mut c = t.chars();
    match c.next() {
        // (not in Turkish, whose capital i is İ)
        Some(first) if lang != "tr" => first.to_uppercase().collect::<String>() + c.as_str(),
        _ => t,
    }
}

/// The whole tidy-up, and safe to put in quotes on a console line: at most 120 letters and 190
/// bytes (about what chat shows: 85 Cyrillic letters, 60 Chinese).
pub fn clean(text: &str, name_parts: &[String], lang: &str) -> String {
    let t = tidy(&fix_names(&callouts(text.trim(), lang), name_parts), lang);
    let mut out = String::new();
    for c in t.replace('"', "'").replace(';', ",").chars().filter(|c| !c.is_control()).take(120) {
        if out.len() + c.len_utf8() > 190 {
            break;
        }
        out.push(c);
    }
    out
}

// ---- the understanding model's answers ---------------------------------------------------------

fn command_re() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| {
        let place = r"[a-z0-9][a-z0-9 ]{0,24}";
        let one = [
            format!(r"go {place}( slow)?"),
            r"fake (a|b)".into(),
            r"fall back|watch flank|follow me|come here|wait here|release|eco|force|full buy|go defuse|give me the bomb".into(),
            r"buy me [a-z0-9]{2,8}|drop me ([a-z0-9]{2,8}|your gun)".into(),
            format!(r"plant( (a|b|here))?|flash for me|flash {place}|smoke {place}|nade (them|{place})"),
            format!(r"[1-5] {place}|they are {place}|awp {place}"),
            r"money\?|what gun\?|hp\?|how many left\?|where are they\?|where are you\?|wheres the bomb\?|what do they have\?|who has [a-z0-9]{2,8}\?".into(),
            r"jump|crouch|spray that wall".into(),
        ]
        .join("|");
        let part = format!(r"([a-z0-9]{{2,24}}, )*({one})");
        Regex::new(&format!(r"^{part}( and {part})*$")).unwrap()
    })
}

/// What goes to the bots for a line, given the understanding model's answer: its command
/// when it's one the bot chat knows (names put right, "release" said as "nvm"); otherwise,
/// and for "nothing" (chatter, trash talk), the words as heard, so the bots still react.
/// Only for English: the model and the checks below know English words, so in any other
/// language the words go as heard (the bot chat understands them there).
pub fn with_intent(heard: &str, answer: Option<&str>, name_parts: &[String], lang: &str) -> String {
    if lang != "en" {
        return heard.to_string();
    }
    let Some(a) = answer.map(|a| a.trim().to_lowercase()) else { return heard.to_string() };
    if a == "nothing" || a.is_empty() || !command_re().is_match(&a) {
        return heard.to_string();
    }
    // (the small model can make an order out of small talk: "don't be shy, lamb, tell me" as
    // "lamb, drop me your gun", "what time is it where you guys are" as "where are you?"; each
    // part of its answer has to be something the line itself says)
    if !grounded(heard, &a) {
        return heard.to_string();
    }
    let a = Regex::new(r"\brelease\b").unwrap().replace_all(&a, "nvm").into_owned();
    // ("gil, go mid": the bot's name as the server has it)
    let fixed = said_to(heard, &fix_names(&a, name_parts), name_parts);
    fixed.replace('"', "'").replace(';', ",")
}

/// The model's command with who it was said to, when the model left that out: "Reaper, you go
/// B." answered "go b" is Reaper's order, not the whole team's ("reaper, go b"); "You guys,
/// follow me" answered "follow me" is everyone's, not the nearest one's. A question or a command
/// that already names someone stays as it is.
fn said_to(heard: &str, a: &str, name_parts: &[String]) -> String {
    let words = |s: &str| -> Vec<String> { s.split(|c: char| !c.is_alphanumeric() && c != '\'').filter(|w| !w.is_empty()).map(str::to_lowercase).collect() };
    let name = |w: &String| name_parts.iter().find(|p| p.eq_ignore_ascii_case(w));
    let said = words(heard);
    if a.contains('?') || words(a).iter().any(|w| name(w).is_some()) {
        return a.to_string();
    }
    // (called by name: first, after a "hey" or "can" at most, or last)
    const LEAD: &[&str] = &["hey", "yo", "ok", "okay", "and", "so", "no", "now", "can", "could", "please"];
    let first = said.iter().find(|w| !LEAD.contains(&w.as_str()));
    if let Some(n) = first.and_then(name).or_else(|| said.last().and_then(name)) {
        return format!("{n}, {a}");
    }
    const ALL: &[&str] = &["guys", "everyone", "everybody", "y'all", "yall", "team", "boys"];
    if said.iter().any(|w| ALL.contains(&w.as_str())) && Regex::new(r"^(follow me|come here|wait here)$").unwrap().is_match(a) {
        return format!("everyone, {a}");
    }
    a.to_string()
}

/// Whether every part of the model's command `a` is backed by a word in what was `heard`.
fn grounded(heard: &str, a: &str) -> bool {
    let h = heard.to_lowercase();
    let h = Regex::new(r"[^a-z0-9?']+").unwrap().replace_all(&h, " ").trim().to_string();
    // (a question back as an order: "who threw that flash?" isn't "flash for me", but a polite
    // "can someone flash for me?" is)
    let question = h.ends_with('?') || Regex::new(r"^(?:what|who|why|how|when|where|which|whose|is|are|did|does|do|was)\b").unwrap().is_match(&h);
    let polite = Regex::new(r"^(?:[a-z0-9]+ )?(?:can|could|will|would|can't|someone|somebody|anyone|anybody|pls|please)\b").unwrap().is_match(&h);
    if question && !polite && !a.split(" and ").all(|p| p.trim_end().ends_with('?')) {
        return false;
    }
    let has = |re: &str| Regex::new(&format!(r"\b(?:{re})")).unwrap().is_match(&h);
    // (a question has to be asked as one: "where are you?" from a line that starts with where)
    let asks = |w: &str| {
        Regex::new(&format!(r"^\s*(?:[a-z0-9]+ )?(?:hey |yo |so |ok |okay |guys |um |uh )*{w}\b")).unwrap().is_match(&h)
    };
    let name = Regex::new(r"^([a-z0-9]{2,24}, )+").unwrap();
    a.split(" and ").all(|part| {
        let p = name.replace(part.trim(), "").into_owned();
        let place_said = |rest: &str| rest.split_whitespace().any(|w| w.len() >= 1 && has(&regex::escape(w)));
        if let Some(rest) = p.strip_prefix("go defuse") {
            let _ = rest;
            return has("defus");
        }
        if let Some(rest) = p.strip_prefix("go ") {
            let rest = rest.trim_end_matches(" slow");
            return has("go|get|head|move|run|rush|push|rotate|over|to|walk|hold|watch|cover|stay|check|play") && place_said(rest);
        }
        if p.starts_with("fake") {
            return has("fake");
        }
        if let Some(rest) = p.strip_prefix("they are ") {
            return place_said(rest);
        }
        if let Some(rest) = p.strip_prefix("awp ") {
            return has("awp|sniper") && place_said(rest);
        }
        if p.chars().next().is_some_and(|c| c.is_ascii_digit()) {
            let rest = p.splitn(2, ' ').nth(1).unwrap_or("");
            return has("[1-5]|one|two|three|four|five|won|to|too|for") && place_said(rest);
        }
        let cue = match p.as_str() {
            "follow me" => "follow|with me|behind me|come",
            "come here" => "come|here|over|to me",
            "wait here" => "wait|stay|hold|stop|don't move",
            "fall back" => "back|retreat",
            "watch flank" => "flank|behind|watch",
            "release" | "nvm" => "never ?mind|nvm|cancel|forget|release|own thing",
            "eco" => "eco|save",
            "force" => "force",
            "full buy" => "buy",
            "give me the bomb" | "wheres the bomb?" => "bomb|c4",
            "money?" => "money|cash|broke|dollars",
            "what gun?" => "gun|weapon",
            "hp?" => "hp|health|hurt|lit|life",
            "how many left?" => "how many|left|alive",
            "where are they?" => return asks("where") && has("they|them|enem"),
            "where are you?" => return asks("where") && has("you|u"),
            "what do they have?" => "have|got",
            "jump" => "jump",
            "crouch" => "crouch|duck",
            "spray that wall" => "spray",
            _ if p.starts_with("buy me") => "buy",
            _ if p.starts_with("drop me") => "drop|give|pass|toss|throw",
            _ if p.starts_with("who has") => return asks("who"),
            _ if p.starts_with("plant") => "plant",
            _ if p.starts_with("flash") => "flash",
            _ if p.starts_with("smoke") => "smoke",
            _ if p.starts_with("nade") => "nade|grenade",
            _ => return true,
        };
        has(cue)
    })
}

/// The places to tell the model about, for the maps people play most (the map's callouts);
/// anything else gets the usual few.
pub fn places(map: &str) -> &'static str {
    match map {
        "de_dust2" => "long, short, mid, catwalk, tunnels, upper tunnels, lower tunnels, ct spawn, t spawn, pit, car, goose, doors, outside long",
        "de_inferno" => "banana, apartments, mid, pit, library, arch, graveyard, boiler, second mid, ct spawn, t spawn, construction",
        "de_nuke" => "outside, ramp, hut, lobby, heaven, hell, secret, vents, squeaky, silo",
        "de_aztec" => "bridge, water, ramp, double doors, cave, palace, ct spawn, t spawn, jungle",
        "de_train" => "ivy, pop dog, z connector, ladder room, upper, lower, brown halls, sandwich",
        "cs_office" => "front door, back hall, kitchen, snowy, conference, garage, fire exit, long hall",
        "de_cbble" => "long a, drop, fountain, hut, connector, rock, b long, sewers",
        "cs_italy" => "market, wine cellar, long hall, apartments, ct spawn, t spawn",
        _ => "long, short, mid, ct spawn, t spawn, a site, b site",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names() -> Vec<String> {
        name_parts(&["Derek S.".into(), "::CoD:: Gill".into(), "Kale".into(), "Andre F.".into()])
    }

    #[test]
    fn cleans_what_whisper_hears() {
        let n = names();
        for (heard, want) in [
            ("Derrick, how much money do you have?", "Derek, how much money do you have?"),
            ("Uh, rush be, rush be, rush be.", "Rush B."),
            ("Come to be, guys. Come to be.", "Come to B, guys."),
            ("Yo bro, two coming long.", "Two coming long."),
            ("Um, Rushay, rushay.", "Rush A."),
            ("Gil, follow me, man.", "Gill, follow me."),
            ("Okay so, Andray, drop me your gun.", "Andre, drop me your gun."),
            ("Bomb sight A.", "Bombsite A."),
        ] {
            assert_eq!(clean(heard, &n, "en"), want, "{heard}");
        }
    }

    #[test]
    fn uses_the_models_command_only_when_it_is_one() {
        let n = names();
        assert_eq!(with_intent("Can somebody get over to B real quick", Some("go b"), &n, "en"), "go b");
        assert_eq!(with_intent("Yo Gil hold mid for me", Some("gil, go mid"), &n, "en"), "Gill, go mid");
        assert_eq!(with_intent("Never mind", Some("release"), &n, "en"), "nvm");
        // who it was said to isn't lost (a playtest: "Reaper, you go B." sent the whole team)
        assert_eq!(with_intent("Gill, you go B.", Some("go b"), &n, "en"), "Gill, go b");
        assert_eq!(with_intent("Go B, Gill.", Some("go b"), &n, "en"), "Gill, go b");
        assert_eq!(with_intent("You guys, follow me, let's go long A.", Some("follow me"), &n, "en"), "everyone, follow me");
        assert_eq!(with_intent("You're trash", Some("nothing"), &n, "en"), "You're trash");
        assert_eq!(with_intent("Anyone play Warcraft 3", Some("fake warcraft"), &n, "en"), "Anyone play Warcraft 3");
        assert_eq!(with_intent("Money and HP?", Some("money? and hp?"), &n, "en"), "money? and hp?");
        assert_eq!(with_intent("Two long", Some("2 long"), &n, "en"), "2 long");
        assert_eq!(with_intent("Rush B", None, &n, "en"), "Rush B");
        // ("guys" says it's for everyone: kept, so more than one answers)
        assert_eq!(clean("Yo, what's up guys?", &n, "en"), "What's up guys?");
        // (small talk the model took for an order stays as it was said)
        assert_eq!(with_intent("Don't be shy, Kale, tell me.", Some("kale, drop me your gun"), &n, "en"), "Don't be shy, Kale, tell me.");
        assert_eq!(with_intent("What time is it where you guys are", Some("where are you?"), &n, "en"), "What time is it where you guys are");
        assert_eq!(with_intent("Kale, where are you at", Some("kale, where are you?"), &n, "en"), "kale, where are you?");
        assert_eq!(with_intent("Someone throw me a rifle", Some("drop me your gun"), &n, "en"), "drop me your gun");
        assert_eq!(with_intent("Tell me a bedtime story", Some("come here"), &n, "en"), "Tell me a bedtime story");
        assert_eq!(with_intent("The fuck through that flash?", Some("flash for me"), &n, "en"), "The fuck through that flash?");
        assert_eq!(with_intent("Use good maxing.", Some("go defuse"), &n, "en"), "Use good maxing.");
        assert_eq!(with_intent("Do a little dance, jump up and down and be silly.", Some("go a slow and jump and the bomb"), &n, "en"), "Do a little dance, jump up and down and be silly.");
        assert_eq!(with_intent("Can someone flash for me?", Some("flash for me"), &n, "en"), "flash for me");
    }

    #[test]
    fn drops_junk() {
        assert!(junk(" [BLANK_AUDIO]", "en"));
        assert!(junk("Thank you.", "en"));
        assert!(junk("Mm-.", "en") && junk("Hmm", "en") && junk("Uh.", "en"));
        assert!(!junk("Ok", "en") && !junk("Go", "en") && !junk("Eco", "en"));
        assert!(!junk("Rush B.", "en"));
    }

    #[test]
    fn other_languages_get_a_light_cleanup() {
        let n = names();
        for (lang, heard, want) in [
            ("de", "Äh, Derrick, folg mir, folg mir.", "Derek, folg mir."),
            ("de", "Alter, kommt her, Digga.", "Kommt her."),
            ("es", "Eh, Gil, ven aquí, tío.", "Gill, ven aquí."),
            ("lv", "Nu, sekojiet man, sekojiet man.", "Sekojiet man."),
            ("pl", "Yyy, Kale, chodź tu, ziom.", "Kale, chodź tu."),
            ("pt", "Mano, me passa a AWP, né.", "Me passa a AWP."),
            ("ru", "Ну, Дерек, иди сюда.", "Derek, иди сюда."),
            ("tr", "Kanka, buraya gel, buraya gel.", "buraya gel."),
            ("uk", "Ну, Гілл, всі за мною.", "Gill, всі за мною."),
            ("zh", "嗯，大家跟我走，大家跟我走。", "大家跟我走。"),
        ] {
            assert_eq!(clean(heard, &n, lang), want, "{lang}: {heard}");
        }
        // (English's own fixes stay English: "be" is a word in other languages' lines)
        assert_eq!(clean("Rush be.", &n, "de"), "Rush be.");
        // (long lines stop at what chat shows, between letters)
        let long = "Все за мной на точку Б, быстро, ".repeat(10);
        let c = clean(&long, &n, "ru");
        assert!(c.len() <= 190 && c.chars().count() <= 120, "{c}");
    }

    #[test]
    fn no_model_orders_outside_english() {
        let n = names();
        // (whatever the understanding model answers, a line in another language goes as said)
        for (lang, heard) in [
            ("de", "Erzähl mir eine Geschichte"),
            ("es", "Cuéntame una historia"),
            ("lv", "Pastāsti man stāstu"),
            ("pl", "Opowiedz mi historię"),
            ("pt", "Me conta uma história"),
            ("ru", "Расскажи мне историю"),
            ("tr", "Bana bir hikaye anlat"),
            ("uk", "Розкажи мені історію"),
            ("zh", "给我讲个故事"),
        ] {
            for answer in [Some("come here"), Some("follow me"), Some("kale, drop me your gun"), Some("go b"), Some("nothing"), None] {
                assert_eq!(with_intent(heard, answer, &n, lang), heard, "{lang}: {answer:?}");
            }
        }
    }

    #[test]
    fn drops_made_up_lines_in_every_language() {
        for (lang, line) in [
            ("de", "Untertitel im Auftrag des ZDF, 2021"),
            ("de", "Danke fürs Zuschauen!"),
            ("es", "¡Gracias por ver el video!"),
            ("pl", "Napisy stworzone przez społeczność Amara.org"),
            ("pt", "Obrigado por assistir."),
            ("ru", "Субтитры сделал DimaTorzok"),
            ("ru", "Продолжение следует..."),
            ("tr", "İzlediğiniz için teşekkürler."),
            ("uk", "Дякую за перегляд!"),
            ("zh", "字幕由Amara.org社区提供"),
            ("zh", "谢谢观看。"),
            ("lv", "Paldies par uzmanību!"),
        ] {
            assert!(junk(line, lang), "{lang}: {line}");
        }
        for (lang, line) in [("de", "Folgt mir"), ("ru", "Иди сюда"), ("zh", "过来"), ("tr", "Buraya gel"), ("es", "Ven aquí")] {
            assert!(!junk(line, lang), "{lang}: {line}");
        }
    }
}
