//! What Whisper heard, tidied for the bots: site letters it writes as words ("rush be"), bot
//! names it hears a little wrong ("Derrick" for Derek), fillers ("uh", "yo bro"), the same call
//! said three times. The bot chat (gm_botchat) does the understanding.
//!
//! In every language (lang.rs): fillers, the same call said again, bot names put right (written
//! in Cyrillic too: "Дерек" is Derek). English only: the site letters.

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
                // (Chinese and Japanese have no spaces between words: no word edges to look for. In Japanese a
                // word a line starts with goes only as a clause of its own or before a space: "おい" isn't cut
                // from "おいで")
                let (b, sep) = if no_spaces(l) { ("", r"[\s,，、]") } else { (r"\b", r"[\s,]") };
                let lead_end = if l == "ja" { format!("(?:{sep}+|$)") } else { format!("{sep}*") };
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
                    lead: r(&format!(r"(?i)^(?:(?:{}){b}{lead_end})+", crate::lang::lead_words(l))),
                    // (a clause that's only one of them goes too: "..., né.")
                    tail: r(&format!(r"(?i)(?:(?:^|{sep}+)(?:{}){b})+$", crate::lang::tail_words(l))),
                };
                (l, fixes)
            })
            .collect()
    });
    all.iter().find(|(l, _)| *l == lang).or_else(|| all.first()).map(|(_, f)| f).unwrap()
}

/// Languages written without spaces between words (lang.rs's prompts for them are in their script).
fn no_spaces(lang: &str) -> bool {
    matches!(lang, "zh" | "ja")
}

/// Full-width letters, digits and signs as plain ones ("ＡＷＰ", "Ｂ" -> "AWP", "B"), and the
/// ideographic space as a space: Whisper writes them in Japanese, Chinese and Korean lines, and the
/// bot chat's phrases (orders/<lang>.ini) have the plain ones.
fn narrow(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            '\u{FF01}'..='\u{FF5E}' => char::from_u32(c as u32 - 0xFEE0).unwrap_or(c),
            '\u{3000}' => ' ',
            _ => c,
        })
        .collect()
}

/// Serbian in Latin letters (Whisper writes it in Cyrillic or Latin; players type it, and the orders
/// file has it, in Latin): the two alphabets match letter for letter. Other languages as they are.
fn script(text: &str, lang: &str) -> String {
    if lang != "sr" {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        let up = c.is_uppercase();
        let lc: String = c.to_lowercase().collect();
        let t = match lc.as_str() {
            "а" => "a", "б" => "b", "в" => "v", "г" => "g", "д" => "d", "ђ" => "đ", "е" => "e", "ж" => "ž", "з" => "z", "и" => "i",
            "ј" => "j", "к" => "k", "л" => "l", "љ" => "lj", "м" => "m", "н" => "n", "њ" => "nj", "о" => "o", "п" => "p", "р" => "r",
            "с" => "s", "т" => "t", "ћ" => "ć", "у" => "u", "ф" => "f", "х" => "h", "ц" => "c", "ч" => "č", "џ" => "dž", "ш" => "š",
            _ => {
                out.push(c);
                continue;
            }
        };
        if up {
            let mut cs = t.chars();
            if let Some(f) = cs.next() {
                out.extend(f.to_uppercase());
                out.push_str(cs.as_str());
            }
        } else {
            out.push_str(t);
        }
    }
    out
}

/// Whisper's empty or made-up lines on silence and noise: dropped.
pub fn junk(text: &str, lang: &str) -> bool {
    // (Turkish's İ lowercases with a dot over it: dropped, so "izlediğiniz" matches)
    // (French puts a space before ! and ?, and Whisper writes ’ for ')
    let t = text.trim().trim_matches(|c: char| ".!?,¡¿。！？，… ".contains(c)).to_lowercase().replace('\u{307}', "").replace('’', "'");
    // (Romanian: Whisper writes ş and ţ with a cedilla or ș and ț with a comma: the comma ones, as lang.rs has them.
    // Turkish's ş stays)
    let t = if lang == "ro" { t.replace('ş', "ș").replace('ţ', "ț") } else { t };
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
        || prompt_back(&t)
}

/// Whisper writing its prompt back on noise (lang.rs's list of places in English, in any language's
/// prompt): "A, B, long, short, mid, catwalk, tunnels, CT spawn, T spawn". Three of the places in a
/// row is the prompt, not a call: a player names one or two.
fn prompt_back(t: &str) -> bool {
    ["long, short, mid", "short, mid, catwalk", "mid, catwalk, tunnels", "catwalk, tunnels, ct spawn", "tunnels, ct spawn, t spawn", "ct spawn, t spawn, ramp", "ramp, banana, apartments"]
        .iter()
        .any(|p| t.contains(p))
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

/// A word said over and over with nothing between (Whisper loops on a short call in Chinese and
/// Japanese, which have no spaces or commas there): "行け行け行け行け行け行け" -> "行け行け行け".
/// Runs of a 1-6 letter piece said 4 or more times keep 3.
fn unloop(text: &str) -> String {
    let c: Vec<char> = text.chars().collect();
    let mut out: Vec<char> = Vec::with_capacity(c.len());
    let mut i = 0;
    'next: while i < c.len() {
        for n in 1..=6 {
            let mut k = 1;
            while i + (k + 1) * n <= c.len() && c[i..i + n] == c[i + k * n..i + (k + 1) * n] {
                k += 1;
            }
            if k >= 4 && c[i..i + n].iter().any(|ch| ch.is_alphanumeric()) {
                for _ in 0..3 {
                    out.extend_from_slice(&c[i..i + n]);
                }
                i += k * n;
                continue 'next;
            }
        }
        out.push(c[i]);
        i += 1;
    }
    out.into_iter().collect()
}

/// Fillers out, repeats said once: "Uh, rush be, rush be, rush be, guys." -> "Rush B."
fn tidy(text: &str, lang: &str) -> String {
    let f = fixes(lang);
    let text = f.filler.replace_all(text, "").into_owned();
    let text = if no_spaces(lang) { unloop(&text) } else { text };
    const ENDS: [char; 6] = ['.', '!', '?', '。', '！', '？'];
    // (Chinese and Japanese: their own commas, and no space after them)
    let (commas, join): (&[char], &str) = match lang {
        "zh" => (&[',', '，', '、'], "，"),
        "ja" => (&[',', '，', '、'], "、"),
        _ => (&[','], ", "),
    };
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
    let t = sentences.join(if no_spaces(lang) { "" } else { " " });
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
    let t = tidy(&fix_names(&callouts(script(&narrow(text), lang).trim(), lang), name_parts), lang);
    let mut out = String::new();
    for c in t.replace('"', "'").replace(';', ",").chars().filter(|c| !c.is_control()).take(120) {
        if out.len() + c.len_utf8() > 190 {
            break;
        }
        out.push(c);
    }
    out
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
    fn keeps_who_its_for() {
        // ("guys" says it's for everyone: kept, so more than one answers)
        assert_eq!(clean("Yo, what's up guys?", &names(), "en"), "What's up guys?");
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
            ("fr", "Euh, Gil, suis-moi, mec.", "Gill, suis-moi."),
            ("fr", "Wesh, rush B, rush B.", "Rush B."),
            ("it", "Ehm, Derrick, seguimi, raga.", "Derek, seguimi."),
            ("ja", "えっと、みんなついてきて、みんなついてきて。", "みんなついてきて。"),
            ("ja", "おい、ＡＷＰ落として。", "AWP落として。"),
            ("ja", "おいでよ。", "おいでよ。"),
            ("ja", "行け行け行け行け行け行け行け行け行け行け", "行け行け行け"),
            ("ja", "ラッシュラッシュ", "ラッシュラッシュ"),
            ("zh", "冲冲冲冲冲冲冲冲B", "冲冲冲B"),
            ("ko", "어, 다들 따라와, 다들 따라와.", "다들 따라와."),
            ("ko", "야, Ｂ 러쉬, 형.", "B 러쉬."),
            ("ro", "Frate, Derrick, vino aici, mă.", "Derek, vino aici."),
            ("bg", "Абе, Дерек, ела тук, брат.", "Derek, ела тук."),
            ("cs", "Hele, Gil, pojď sem, kámo.", "Gill, pojď sem."),
            ("sr", "Брате, Дерек, дођи овамо, бре.", "Derek, dođi ovamo."),
            ("sr", "Ajde za mnom, brate.", "Ajde za mnom."),
            ("hr", "Ovaj, Kale, dođi ovamo, stari.", "Kale, dođi ovamo."),
            ("lt", "Nu, Gil, ateik čia, bro.", "Gill, ateik čia."),
            ("kk", "Енді, Дерек, мұнда кел, братан.", "Derek, мұнда кел."),
            ("uz", "Xullas, Derek, bu yoqqa kel, aka.", "Derek, bu yoqqa kel."),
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
            ("fr", "Sous-titres réalisés par la communauté d'Amara.org"),
            ("fr", "Merci d'avoir regardé !"),
            ("it", "Sottotitoli a cura di QTSS"),
            ("ja", "ご視聴ありがとうございました。"),
            ("ko", "시청해주셔서 감사합니다."),
            ("ko", "MBC 뉴스 이덕영입니다."),
            ("ko", "A, B, long, short, mid, catwalk, tunnels, CT spawn, T spawn, T"),
            ("cs", "Titulky vytvořil JohnyX"),
            ("cs", "Děkuji za pozornost."),
            ("ro", "Vă mulţumesc pentru vizionare!"),
            ("bg", "Благодаря за вниманието!"),
            ("sr", "Хвала што сте гледали."),
            ("sr", "Hvala na pažnji."),
            ("hr", "Hvala na gledanju!"),
            ("lt", "Ačiū už dėmesį."),
            ("kk", "Көргеніңіз үшін рахмет!"),
            ("uz", "E'tiboringiz uchun rahmat!"),
            ("ja", "Aサイト、Bサイト、ミッド、long, short, mid, catwalk, tunnels"),
        ] {
            assert!(junk(line, lang), "{lang}: {line}");
        }
        for (lang, line) in [
            ("de", "Folgt mir"), ("ru", "Иди сюда"), ("zh", "过来"), ("tr", "Buraya gel"), ("es", "Ven aquí"), ("fr", "Viens là"),
            ("it", "Vieni qui"), ("ja", "こっち来て"), ("ko", "이리 와"),
            ("ro", "Vino aici"), ("bg", "Ела тук"), ("cs", "Pojď sem"), ("sr", "Dođi ovamo"), ("hr", "Dođi ovamo"), ("lt", "Ateik čia"),
            ("kk", "Мұнда кел"), ("uz", "Bu yoqqa kel"),
        ] {
            assert!(!junk(line, lang), "{lang}: {line}");
        }
    }
}
