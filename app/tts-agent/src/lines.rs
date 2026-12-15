//! What a line is said like (the made-ahead lines' way: experiments/bot-voice/cast/phase5w.py and
//! tts_live.py), and which take of it is kept.

/// Every instruction ends like this: the made-ahead lines' pacing ("a bit drawn out" without it)
pub const PACE: &str = " Quick, casual pace, talking to friends on a headset.";

/// The mood instruction for a chat line, from its words (tts_live.py's mood()), in any of the model's
/// languages (the instruction itself is English: the model takes it that way for every language)
pub fn mood(text: &str) -> &'static str {
    let l = text.to_lowercase();
    let words: Vec<&str> = l.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    let has = |set: &[&str]| words.iter().any(|w| set.contains(w));
    let starts = |set: &[&str]| words.iter().any(|w| set.iter().any(|s| w.starts_with(s)));
    // (scripts without spaces: anywhere in the line)
    let inside = |set: &[&str]| set.iter().any(|s| l.contains(s));
    if has(&["lol", "haha", "hahaha", "lmao", "xd", "jaja", "jajaja", "mdr", "asd", "ahah", "лол", "ахах", "хаха", "rárárá"]) || starts(&["kkk", "hahah", "jajaj", "ахаха", "хахах"])
        || inside(&["哈哈", "ははは", "ㅋㅋ", "크크", "하하", "ｗｗ", "笑死"])
    {
        "Amused, a little laugh."
    } else if has(&["fuck", "shit", "wtf", "ffs", "ugh", "bs", "scheiße", "scheisse", "mist", "joder", "mierda", "puta", "caralho", "porra", "merde", "putain",
        "cazzo", "блин", "бля", "блять", "сука", "пипец", "fds", "pqp"]) || text.matches('!').count() + text.matches('！').count() >= 2
        || inside(&["我靠", "妈的", "幹", "靠", "くそ", "クソ", "시발", "ㅅㅂ", "젠장"])
    {
        "Frustrated, a short outburst."
    } else if has(&["nice", "gg", "wp", "ty", "thanks", "good", "danke", "gracias", "valeu", "obrigado", "merci", "grazie", "спасибо", "найс", "gut", "bien", "boa", "bravo", "bella"])
        || inside(&["漂亮", "谢", "謝", "ナイス", "ありがと", "나이스", "감사", "고마워"])
    {
        "Friendly and casual."
    } else if text.trim_end().ends_with(['?', '？']) {
        "Curious, casual question."
    } else if has(&["rush", "go", "help", "back", "low", "bomb", "plant", "watch", "careful", "bombe", "bomba", "бомба", "раш", "го", "hilfe", "ayuda", "ajuda", "aide", "aiuto"])
        || starts(&["defus"]) || inside(&["炸弹", "包", "爆弾", "폭탄", "小心", "気をつけ", "조심"])
    {
        "Alert and quick, calling it out."
    } else {
        "Casual and relaxed."
    }
}

/// The text as said: control characters out, at most 180 characters (a chat line), trimmed
pub fn clean(text: &str) -> String {
    let t: String = text.chars().map(|c| if c.is_control() { ' ' } else { c }).take(180).collect();
    t.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The language the model is told for a line, from the request's language field: the game's code for the
/// line's own language ("de", "pt-BR", "en": gm_botchat knows what it wrote it in), or, from a plugin before
/// 2.0, the voice's language name ("English", "German"...) with the old guess (the voice's language when the
/// line is plain ASCII and the voice is English, else "auto"). Err: a language the model doesn't speak.
pub fn told(field: &str, text: &str, voice_language: &str) -> Result<Option<&'static str>, String> {
    if crate::speech::legacy_name(field) {
        return Ok(if voice_language.eq_ignore_ascii_case("english") && text.is_ascii() { Some("english") } else { None });
    }
    match crate::speech::lang(field) {
        Some(l) => Ok(Some(l.model)),
        None => Err(format!("bots don't speak {} aloud", if field.trim().is_empty() { "that language" } else { field.trim() })),
    }
}

/// About the syllables said, in any of the model's scripts: Latin, Cyrillic and Greek words by their vowel
/// groups (a word without one is spelled out: a syllable a letter), numbers by their digits, Chinese characters
/// and Korean syllables one each, kana by morae (a small kana or the long mark goes with the one before;
/// Japanese is said at more morae a second, so a mora counts 0.75), kanji in Japanese text a little more
/// than one (most are read with two morae)
pub fn syllables(text: &str) -> usize {
    const VOWELS: &str = "aeiouyäöüéèêëàáâãåæíìîïóòôõøœúùûůýÿąęėįųаеёиоуыэюяіїєαεηιουωάέήίόύώ";
    let text = text.to_lowercase();
    let japanese = text.chars().any(|c| ('\u{3040}'..='\u{30FF}').contains(&c));
    let mut n = 0f32;
    let mut word = String::new();
    let flush = |w: &mut String, n: &mut f32| {
        if w.is_empty() {
            return;
        }
        let mut groups = 0;
        let mut prev = false;
        for c in w.chars() {
            let v = VOWELS.contains(c);
            if v && !prev {
                groups += 1;
            }
            prev = v;
        }
        let letters = w.chars().filter(|c| c.is_alphabetic()).count();
        *n += if groups > 0 { groups as f32 } else { letters.min(6) as f32 };
        w.clear();
    };
    let mut digits = 0;
    for c in text.chars() {
        let u = c as u32;
        let hira_kata = (0x3040..=0x30FF).contains(&u) || (0xFF66..=0xFF9F).contains(&u);
        let han = (0x3400..=0x4DBF).contains(&u) || (0x4E00..=0x9FFF).contains(&u) || (0xF900..=0xFAFF).contains(&u) || (0x20000..=0x2FFFF).contains(&u);
        let hangul = (0xAC00..=0xD7A3).contains(&u) || (0x3131..=0x318E).contains(&u);
        if c.is_ascii_digit() {
            flush(&mut word, &mut n);
            digits += 1;
            continue;
        }
        if digits > 0 {
            // (a number: about one and a half syllables a digit, "4" "vier" "четыре")
            n += 1.0 + (digits - 1) as f32 * 1.5;
            digits = 0;
        }
        if hira_kata {
            flush(&mut word, &mut n);
            if !"ぁぃぅぇぉゃゅょゎァィゥェォャュョヮ・".contains(c) {
                n += 0.75;
            }
        } else if han {
            flush(&mut word, &mut n);
            n += if japanese { 1.3 } else { 1.0 };
        } else if hangul {
            flush(&mut word, &mut n);
            n += 1.0;
        } else if c.is_alphabetic() {
            word.push(c);
        } else {
            flush(&mut word, &mut n);
        }
    }
    if digits > 0 {
        n += 1.0 + (digits - 1) as f32 * 1.5;
    }
    flush(&mut word, &mut n);
    n.round().max(if text.chars().any(char::is_alphanumeric) { 1.0 } else { 0.0 }) as usize
}

/// The most frames a line may take (12.5 a second): about its own length with room to breathe, never
/// a runaway take: the made-ahead lines' 1.2 a character, or what its syllables need at the slowest pace a
/// take may have (take_score: 2.5 a second, plus 1.2 s) when that's more (Chinese and Japanese say a lot in
/// few characters), 40 to 240
pub fn max_frames(text: &str) -> i32 {
    let by_chars = text.chars().count() as f32 * 1.2;
    let by_syllables = (1.2 + syllables(text) as f32 / 2.5) * 12.5 + 4.0;
    (by_chars.max(by_syllables) as i32).clamp(40, 240)
}

const SR: usize = 24000;

/// Silence trimmed at both ends and every pause longer than 0.3 s cut to 0.2 s (vlib.py's tighten:
/// 40 dB under the loudest part, in 1024-sample frames)
pub fn tighten(x: &[f32]) -> Vec<f32> {
    const HOP: usize = 256;
    const WIN: usize = 1024;
    if x.len() < WIN {
        return x.to_vec();
    }
    let n = (x.len() - WIN) / HOP + 1;
    let rms: Vec<f32> = (0..n).map(|i| (x[i * HOP..i * HOP + WIN].iter().map(|v| v * v).sum::<f32>() / WIN as f32).sqrt()).collect();
    let peak = rms.iter().cloned().fold(0.0f32, f32::max);
    if peak <= 0.0 {
        return Vec::new();
    }
    let floor = peak * 10f32.powf(-38.0 / 20.0);
    let loud: Vec<bool> = rms.iter().map(|r| *r >= floor).collect();
    // runs of loud frames -> sample spans
    let mut spans: Vec<(usize, usize)> = Vec::new();
    let mut i = 0;
    while i < n {
        if !loud[i] {
            i += 1;
            continue;
        }
        let s = i;
        while i < n && loud[i] {
            i += 1;
        }
        spans.push((s * HOP, ((i - 1) * HOP + WIN).min(x.len())));
    }
    if spans.is_empty() {
        return Vec::new();
    }
    // (runs a hop or two apart overlap through the window: one span)
    let mut merged: Vec<(usize, usize)> = Vec::new();
    for sp in spans {
        match merged.last_mut() {
            Some(last) if sp.0 <= last.1 => last.1 = last.1.max(sp.1),
            _ => merged.push(sp),
        }
    }
    let spans = merged;
    let mut out = Vec::with_capacity(x.len());
    out.extend_from_slice(&x[spans[0].0..spans[0].1]);
    for w in spans.windows(2) {
        let (a, b) = (w[0], w[1]);
        let gap = b.0.saturating_sub(a.1);
        let keep = if gap > SR * 3 / 10 { SR / 5 } else { gap };
        out.extend_from_slice(&x[a.1..a.1 + keep]);
        out.extend_from_slice(&x[b.0..b.1]);
    }
    out
}

/// The voice's pitch in a clip: the median of its voiced 40 ms frames (autocorrelation, 70-400 Hz),
/// None when too little of it is voiced
pub fn pitch(x: &[f32]) -> Option<f32> {
    const WIN: usize = 960;
    let (lo, hi) = (SR / 400, SR / 70);
    let mut found: Vec<f32> = Vec::new();
    let mut i = 0;
    while i + WIN + hi < x.len() {
        let f = &x[i..i + WIN + hi];
        let e: f32 = f[..WIN].iter().map(|v| v * v).sum();
        if e / WIN as f32 > 1e-4 {
            let rs: Vec<f32> = (lo..=hi)
                .map(|lag| {
                    let (mut c, mut e2) = (0f32, 0f32);
                    for k in 0..WIN {
                        c += f[k] * f[k + lag];
                        e2 += f[k + lag] * f[k + lag];
                    }
                    c / (e * e2).sqrt().max(1e-9)
                })
                .collect();
            let top = rs.iter().cloned().fold(0f32, f32::max);
            // (the shortest period near the best: its multiples correlate as well, an octave low)
            if top > 0.6 {
                if let Some(mut i) = rs.iter().position(|r| *r >= top * 0.9) {
                    // (then up to that peak's top)
                    while i + 1 < rs.len() && rs[i + 1] > rs[i] {
                        i += 1;
                    }
                    found.push(SR as f32 / (lo + i) as f32);
                }
            }
        }
        i += WIN / 2;
    }
    if found.len() < 4 {
        return None;
    }
    found.sort_by(|a, b| a.partial_cmp(b).unwrap());
    Some(found[found.len() / 2])
}

/// How far a take is from an ordinary one, lower is better (tts_live.py: goofiness against the voice's
/// own bake, plus how far its length is from the text's): None for a take that can't be used
pub fn take_score(clip: &[f32], text: &str, voice_hz: Option<f32>) -> Option<f32> {
    let d = clip.len() as f32 / SR as f32;
    let syl = syllables(text).max(1) as f32;
    // (phase5w.py keeps 0.25-3.2 s for its short lines; a chat line may be longer, never slower than
    // 2.5 syllables a second, and a few words can't take a breath of ten)
    if d < 0.25 || d > 1.2 + syl / 2.5 {
        return None;
    }
    let expect = (syl / 5.0).max(0.4);
    let mut s = (d / expect).ln().abs();
    if let (Some(v), Some(p)) = (voice_hz, pitch(clip)) {
        // (a take well above the voice's own pitch is the "goofy" one, goofy.py's test: in semitones,
        // past 2; a lower one is just calmer)
        let st = 12.0 * (p / v).log2();
        s += (st - 2.0).max(0.0) * 0.3;
    }
    Some(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moods_follow_the_words() {
        assert_eq!(mood("lol ok"), "Amused, a little laugh.");
        assert_eq!(mood("wtf was that"), "Frustrated, a short outburst.");
        assert_eq!(mood("no way!!"), "Frustrated, a short outburst.");
        assert_eq!(mood("nice shot man"), "Friendly and casual.");
        assert_eq!(mood("where did he go?"), "Curious, casual question.");
        assert_eq!(mood("they are going to rush b"), "Alert and quick, calling it out.");
        assert_eq!(mood("anyone have a spare awp?"), "Curious, casual question.");
        assert_eq!(mood("im defusing"), "Alert and quick, calling it out.");
        assert_eq!(mood("i had dinner at six"), "Casual and relaxed.");
        // (whole words: "go" isn't in "gonna")
        assert_eq!(mood("gonna eat"), "Casual and relaxed.");
    }

    #[test]
    fn text_and_language() {
        assert_eq!(clean("  hey\tthere\n you "), "hey there you");
        assert_eq!(clean(&"a".repeat(300)).len(), 180);
        // the line's own language, as bot chat says it: plain ASCII isn't English
        assert_eq!(told("de", "drauf sitzen jungs", "English"), Ok(Some("german")));
        assert_eq!(told("pt-BR", "puta que pariu", "English"), Ok(Some("portuguese")));
        assert_eq!(told("en", "they are all rushing b", "German"), Ok(Some("english")));
        assert_eq!(told("zh-TW", "好啦", "Chinese"), Ok(Some("chinese")));
        assert!(told("pl", "kurwa", "English").is_err());
        assert!(told("uk", "привіт", "Russian").is_err());
        // (a plugin before 2.0 sends the voice's language: its old guess)
        assert_eq!(told("English", "one b", "English"), Ok(Some("english")));
        assert_eq!(told("German", "one b", "German"), Ok(None));
        assert_eq!(told("English", "scheiße", "English"), Ok(None));
        assert_eq!(syllables("they are all rushing b"), 7);
        // (letters without a vowel are spelled: "gee gee")
        assert_eq!(syllables("gg"), 2);
        assert_eq!(max_frames("ok"), 40);
        assert_eq!(max_frames(&"x".repeat(500)), 240);
    }

    fn tone(hz: f32, secs: f32) -> Vec<f32> {
        (0..(SR as f32 * secs) as usize).map(|i| (i as f32 * hz * std::f32::consts::TAU / SR as f32).sin() * 0.3).collect()
    }

    #[test]
    fn syllables_in_every_script() {
        // Cyrillic by its vowels (it was one a word)
        assert_eq!(syllables("спасибо брат"), 4);
        assert_eq!(syllables("у кого бомба"), 5);
        // Chinese: one a character
        assert_eq!(syllables("我觉得这局我们慢慢打吧"), 11);
        // Korean: one a syllable block
        assert_eq!(syllables("폭탄 누가 갖고 있어"), 8);
        // Japanese: morae, small kana go with the one before
        let ja = syllables("ちょっと待って");
        assert!((4..=6).contains(&ja), "{ja}");
        // numbers count
        assert!(syllables("4 hp") >= 3);
        assert_eq!(syllables(""), 0);
        // a short Chinese or Russian line gets the room it needs (it was refused as "no usable take")
        let zh = "嗯，那个，我觉得这局我们慢慢打吧";
        assert!(max_frames(zh) as f32 / 12.5 >= 1.2 + 14.0 / 2.5, "{}", max_frames(zh));
    }

    #[test]
    fn short_lines_in_other_scripts_are_usable() {
        // the listening test's refused lines ("no usable take"): a Latin-vowel count gave each Cyrillic or
        // Chinese word one syllable, so these takes were "too long" past 2.0 s
        assert!(take_score(&tone(120.0, 2.3), "ха, спс", None).is_some());
        assert!(take_score(&tone(120.0, 2.4), "блин 4 хп", None).is_some());
        assert!(take_score(&tone(120.0, 2.2), "嘿嘿 谢", None).is_some());
        assert!(take_score(&tone(120.0, 2.6), "аккуратно long a", None).is_some());
        // still not a runaway take
        assert!(take_score(&tone(120.0, 9.0), "ха, спс", None).is_none());
    }

    #[test]
    fn silence_is_trimmed_and_pauses_shortened() {
        let mut x = vec![0.0; SR / 2];
        x.extend(tone(150.0, 0.5));
        x.extend(vec![0.0; SR]);
        x.extend(tone(150.0, 0.5));
        x.extend(vec![0.0; SR / 2]);
        let t = tighten(&x);
        let secs = t.len() as f32 / SR as f32;
        // 0.5 + 0.2 + 0.5, give or take a frame at each edge
        assert!((1.15..1.45).contains(&secs), "{secs}");
        assert!(tighten(&vec![0.0; SR]).is_empty());
        // a dip of two hops inside a word repeats nothing: never longer than the clip (the last
        // partial frame may go)
        let mut y = tone(150.0, 0.5);
        y.extend(vec![0.0; 512]);
        y.extend(tone(150.0, 0.5));
        let t = tighten(&y);
        assert!(t.len() <= y.len() && t.len() + 256 > y.len(), "{} {}", t.len(), y.len());
    }

    #[test]
    fn pitch_and_takes() {
        let p = pitch(&tone(120.0, 1.0)).unwrap();
        assert!((115.0..125.0).contains(&p), "{p}");
        assert!(pitch(&vec![0.0; SR]).is_none());
        // a take as long as the words is better than one far too long; one too short is out
        let text = "they are all rushing b";
        let ok = take_score(&tone(120.0, 1.3), text, Some(120.0)).unwrap();
        let long = take_score(&tone(120.0, 3.5), text, Some(120.0)).unwrap();
        assert!(ok < long);
        assert!(take_score(&tone(120.0, 0.1), text, None).is_none());
        assert!(take_score(&tone(120.0, 9.0), text, None).is_none());
        // and one well above the voice's pitch is worse than one at it
        let high = take_score(&tone(200.0, 1.3), text, Some(120.0)).unwrap();
        assert!(ok < high);
    }
}
