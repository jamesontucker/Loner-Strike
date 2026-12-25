//! Typing in the Locker room (CAREER-PLAN.md 4, Slice 7). Career is complete without it: every
//! event has written choices. With AI Conversation on, there's also "or type your own": what you
//! type goes into the channel, and the one you're talking to answers in character from the local
//! model, given who they are, how they feel about you and what they remember.
//!
//! Without the model (AI Conversation off, not downloaded, still starting past the wait, or no good
//! line from it) you're never left talking to nobody: they answer with a written line picked by how
//! they feel about you and what you said (`written`, career.json talk.w.*), which the page types in
//! their own typing style (LockerTab.tsx typed()).
//!
//! Fair either way: an answer typed to an event is classified to the nearest written choice by
//! its tone (warm or cold, or the choice it names), so the consequences are the same ones the
//! choices have. Talk outside an event changes nothing but the channel.

use super::save::Career;
use super::story;
use serde_json::json;

/// Words that make a typed answer warm or cold (lowercase; a word or a short phrase)
const WARM: &[&str] = &["thanks", "thank", "thx", "ty", "sure", "ok", "okay", "np", "no problem", "of course", "yes", "yeah", "yep", "ya", "promise", "we got", "got you", "got u", "legend", "nice", "gg", "proud", "love", "good", "great", "deal", "fine", "sorry", "my bad", "rest", "take care", "dont worry", "don't worry", "welcome", "glad", "lets go", "let's go"];
const COLD: &[&str] = &["no", "nope", "nah", "stfu", "shut up", "your fault", "ur fault", "noob", "bad", "trash", "whatever", "idc", "don't care", "dont care", "leave", "kick", "bench", "earn it", "too bad", "deal with it", "cry", "loser", "never", "forget it", "quit", "lol no", "why"];

/// How warm a typed answer is: positive warm, negative cold, 0 neither
pub fn tone(text: &str) -> i32 {
    let t = format!(" {} ", text.to_lowercase().chars().map(|c| if c.is_alphanumeric() || c == '\'' { c } else { ' ' }).collect::<String>());
    let has = |w: &str| t.contains(&format!(" {w} "));
    WARM.iter().filter(|w| has(w)).count() as i32 - COLD.iter().filter(|w| has(w)).count() as i32
}

/// The written choice a typed answer counts as: the one whose words it shares most (the choice's
/// own text, `labels`), else by tone (the warmest choice for a warm answer, the coldest for a
/// cold one, by what each does to how they feel about you: `feels`), else the first
pub fn classify(text: &str, labels: &[String], feels: &[i8]) -> usize {
    let words = |s: &str| -> Vec<String> { s.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|w| w.len() > 2).map(String::from).collect() };
    let mine = words(text);
    let best = labels
        .iter()
        .enumerate()
        .map(|(i, l)| (i, words(l).iter().filter(|w| mine.contains(w)).count()))
        .max_by_key(|(i, n)| (*n, std::cmp::Reverse(*i)));
    if let Some((i, n)) = best {
        if n >= 2 {
            return i;
        }
    }
    let t = tone(text);
    if feels.is_empty() {
        return 0;
    }
    if t > 0 {
        return feels.iter().enumerate().max_by_key(|(i, f)| (**f, std::cmp::Reverse(*i))).map(|(i, _)| i).unwrap_or(0);
    }
    if t < 0 {
        return feels.iter().enumerate().min_by_key(|(i, f)| (**f, *i)).map(|(i, _)| i).unwrap_or(0);
    }
    0
}

/// The app's state, for the user's own game's settings (server::router sets it)
static STATE: std::sync::OnceLock<crate::server::Shared> = std::sync::OnceLock::new();

pub(crate) fn init(st: &crate::server::Shared) {
    let _ = STATE.set(st.clone());
}

/// "Bots can be rude" as the user set it for Career's nights (gm_hb_disrespect in the match mode, the mode Career
/// plays in: base.cfg, the mode's own, the user's global and mode settings); off when there's no game or nothing
/// says, as the game's own default is
pub(crate) fn rude_now() -> bool {
    STATE.get().and_then(|s| s.local_game()).is_some_and(|g| rude_for(&g))
}

/// rude_now for one game
pub(crate) fn rude_for(g: &crate::game::Game) -> bool {
    crate::app_api::effective(g, crate::scrim::MODE, "gm_hb_disrespect").is_some_and(|v| v.trim().parse::<f64>().is_ok_and(|n| n != 0.0))
}

/// The prompt for one reply: who they are and how they feel, what they remember (the page sends
/// those lines as it shows them), the last lines here; `rude`: "Bots can be rude" as the user set it (rude_now)
pub fn request(c: &Career, who: &str, text: &str, history: &[String], memories: &[String], rude: bool) -> Option<crate::smartchat::reply::ReplyReq> {
    request_for(c, who, "you", text, history, memories, rude)
}

/// request, for one person ("you" the host, or a co-op friend's player id): what was said in the
/// Locker room before (promises, plans, how they went: lockermem.rs) is theirs alone. Never a game's request:
/// "kill yourself" talk is dropped whatever `rude` is (ReplyReq::self_harm_ok)
pub fn request_for(c: &Career, who: &str, person: &str, text: &str, history: &[String], memories: &[String], rude: bool) -> Option<crate::smartchat::reply::ReplyReq> {
    request_in(c, who, person, "#clan", text, history, memories, rude)
}

/// request_for in a channel: #clan, another channel, or a query (a private message: just the two
/// of them, where they say what they really think)
#[allow(clippy::too_many_arguments)]
pub fn request_in(c: &Career, who: &str, person: &str, chan: &str, text: &str, history: &[String], memories: &[String], rude: bool) -> Option<crate::smartchat::reply::ReplyReq> {
    let p = c.player(who)?;
    let place = if super::irc::is_query(chan) {
        "a private message on IRC, just the two of you: more candid than in the channel".to_string()
    } else if chan == "#clan" {
        "the clan's IRC channel".to_string()
    } else {
        format!("the IRC channel {chan}")
    };
    let text = super::irc::spoken(text);
    let text = text.as_str();
    let feel = match p.feel {
        f if f >= 3 => "likes you a lot",
        f if f >= 1 => "likes you",
        f if f <= -3 => "is fed up with you",
        f if f <= -1 => "is annoyed with you",
        _ => "is fine with you",
    };
    let mood = match p.morale {
        m if m >= 2 => "happy",
        m if m <= -2 => "sulking",
        _ => "normal",
    };
    // (what people typed keeps its language, S-016; the reply comes in the language the line is
    // in, or the app's when the line doesn't tell: smartchat/lang.rs)
    use crate::smartchat::reply::{plain, plain_any};
    let mut events: Vec<String> = memories.iter().take(4).map(|m| plain_any(m, 120)).collect();
    events.push(format!("{} {feel}", p.name));
    Some(
        crate::smartchat::reply::ReplyReq {
            bot: p.name.clone(),
            persona: if p.arch.is_empty() { "f".into() } else { p.arch.replace('_', " ") },
            mood: mood.into(),
            kind: "reply".into(),
            message: plain_any(text, 160),
            human: "you".into(),
            history: history.iter().rev().take(6).rev().map(|h| plain_any(h, 120)).collect(),
            context: json!({"place": place, "clan": c.clan.name, "week": c.week}).as_object().cloned().unwrap_or_default(),
            // (whose clan it is first, so it's never cut off: the person runs it, a teammate or a recruit only
            // plays in it and never welcomes anyone to "my clan")
            traits: plain(&format!("{}; {} {}, {}, {} years old, plays {}", whose_clan(c, p, person), p.traits, p.region, if super::people::gender(p) == "f" { "a woman" } else { "a man" }, p.age, p.pos), 160),
            relation: relation(c, p),
            events,
            rude,
            lobby: "normal".into(),
            memory: said_before(c, who, person),
            // (v8: the age it plays, for the safety backups: reply.rs ReplyReq::minor)
            age: p.age,
            ..Default::default()
        }
        .tidy(),
    )
}

/// Whose clan it is, from `p`'s side, for the prompt: the person runs your clan ("you" the host; a co-op
/// friend plays in it), a teammate or a recruit is only in it or trying out for it, another clan's player
/// plays for theirs
pub fn whose_clan(c: &Career, p: &super::save::Player, person: &str) -> String {
    let clan = &c.clan.name;
    let runs = if person == "you" { "which you run".to_string() } else { "your clan too".to_string() };
    if p.clan == c.clan.id {
        format!("a player in {clan}, {runs}; not its leader")
    } else if p.clan == super::tryouts::TRIAL {
        format!("trying out for {clan}, {runs}")
    } else if p.clan.is_empty() {
        format!("looking for a clan; you're in {clan}")
    } else if p.clan == super::people::LEFT {
        format!("used to play for {clan}")
    } else {
        format!("plays for {}", c.clan_name(&p.clan))
    }
}

/// What the model wrote for `who`, as one of your clan's players or a recruit says it: the clan is yours, so
/// "welcome to my clan" is "welcome to the clan" and "my server" is "our server" (another clan's player may
/// run theirs: left as written). Whole words, any case
pub fn own_words(c: &Career, who: &str, text: &str) -> String {
    let Some(p) = c.player(who) else { return text.to_string() };
    if p.clan != c.clan.id && p.clan != super::tryouts::TRIAL {
        return text.to_string();
    }
    const SWAPS: &[(&str, &str)] = &[
        ("welcome to my clan", "welcome to the clan"),
        ("welcome to my team", "welcome to the team"),
        ("welcome to my server", "welcome to the server"),
        ("join my clan", "join the clan"),
        ("my clan", "our clan"),
        ("my server", "our server"),
        ("my roster", "our roster"),
        ("my lineup", "our lineup"),
        ("my squad", "our squad"),
    ];
    let mut out = text.to_string();
    for (from, to) in SWAPS {
        let mut at = 0;
        loop {
            let low = out[at..].to_ascii_lowercase();
            let Some(i) = low.find(from).map(|i| i + at) else { break };
            let end = i + from.len();
            let word = |ch: Option<char>| ch.is_some_and(|ch| ch.is_alphanumeric());
            if word(out[..i].chars().next_back()) || word(out[end..].chars().next()) {
                at = end;
                continue;
            }
            out.replace_range(i..end, to);
            at = i + to.len();
        }
    }
    out
}

/// How they know you: your clan's players are clanmates, a recruit on trial or someone looking for a clan
/// hasn't met you yet (not an old rival), another clan's player (or one who left yours) is a rival
fn relation(c: &Career, p: &super::save::Player) -> String {
    if p.clan == c.clan.id {
        "clanmate".into()
    } else if p.clan == super::tryouts::TRIAL || p.clan.is_empty() {
        "stranger".into()
    } else {
        "rival".into()
    }
}

/// The written replies (career.json talk.w.<kind>.<n>) and how many of each kind there are
pub const WRITTEN: &[(&str, usize)] = &[("warm", 6), ("cold", 6), ("hurt", 6), ("ask", 6), ("plain", 8), ("fedup", 6)];

/// Which written reply `who` gives to `text`: fed up with you, hurt by a cold line, short with you
/// when they're annoyed, an answer to a question, warm back, or a plain one; which of its lines by
/// the words and how many lines there are already (`seed`), so it doesn't repeat itself much
pub fn written_key(c: &Career, who: &str, text: &str, seed: usize) -> String {
    let feel = c.player(who).map_or(0, |p| p.feel);
    let t = tone(text);
    let kind = if feel <= -3 {
        "fedup"
    } else if t < 0 {
        "hurt"
    } else if feel <= -1 {
        "cold"
    } else if text.trim_end().ends_with('?') {
        "ask"
    } else if t > 0 {
        "warm"
    } else {
        "plain"
    };
    let n = WRITTEN.iter().find(|(k, _)| *k == kind).map_or(1, |(_, n)| *n);
    let h = text.bytes().chain(who.bytes()).fold(seed as u32, |h, b| h.wrapping_mul(31).wrapping_add(b as u32));
    format!("talk.w.{kind}.{}", h as usize % n)
}

/// Their written reply in the channel
pub fn written(c: &mut Career, chan: &str, who: &str, text: &str, night: &str) {
    written_with(c, chan, who, text, night, json!({}));
}

/// written, with the line's own args (`to: ["you"]`: a reply to a line that named them, irc.rs)
pub fn written_with(c: &mut Career, chan: &str, who: &str, text: &str, night: &str, args: serde_json::Value) {
    let text = super::irc::spoken(text);
    let k = written_key(c, who, &text, c.messages.len());
    story::say(c, chan, who, &k, args, night);
}

/// What was said in the Locker room before that he remembers (lockermem.rs): the 2 that matter
/// most (open promises and plans first, then the strongest, the newest), with how they went
pub fn said_before(c: &Career, who: &str, person: &str) -> Vec<String> {
    let mut v: Vec<super::lockermem::Talked> = super::lockermem::list(c).into_iter().filter(|t| t.who == who && t.person == person && t.until >= c.week).collect();
    v.sort_by_key(|t| (std::cmp::Reverse((t.state.is_empty() && matches!(t.kind.as_str(), "promise" | "plan")) as u8), std::cmp::Reverse(t.weight.unsigned_abs()), std::cmp::Reverse(t.id)));
    v.iter().take(2).map(|t| super::lockermem::talk_text(t, "you")).collect()
}

/// A typed line as the channel keeps it: any language (control characters as spaces, nothing a
/// career file refuses), 200 characters at most, spaces collapsed. smartchat's plain() is for
/// text going into the game, not for what the page shows (R-034).
pub fn line_text(text: &str) -> String {
    crate::smartchat::reply::plain_any(text, LINE_MAX)
}

/// The longest typed line a channel keeps
pub const LINE_MAX: usize = 200;

/// Your line in a channel (kept as you typed it: it isn't translated). Whether there was a line
/// to keep.
pub fn say_raw(c: &mut Career, chan: &str, who: &str, text: &str, night: &str) -> bool {
    say_with(c, chan, who, text, night, false, serde_json::Map::new())
}

/// say_raw, as an action (/me: "talk.me", shown "* nick waves") or not, with the line's own args
/// (who it names: irc.rs args_of; `to: ["you"]` on a reply to a line that named them)
pub fn say_with(c: &mut Career, chan: &str, who: &str, text: &str, night: &str, me: bool, extra: serde_json::Map<String, serde_json::Value>) -> bool {
    let t = line_text(text);
    if !t.is_empty() {
        let mut a = extra;
        a.insert("text".into(), json!(t));
        story::say(c, chan, who, if me { "talk.me" } else { "talk.raw" }, serde_json::Value::Object(a), night);
    }
    !t.is_empty()
}

/// An event's choices as the classifier sees them: (labels as the page showed them, how each
/// changes their feelings about you)
pub fn choices_of(id: &str, labels: &[String]) -> (Vec<String>, Vec<i8>) {
    let ch = story::choices(id);
    (labels.iter().take(ch.len()).cloned().collect(), ch.iter().map(|c| c.feel).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// R-034: a typed line keeps its language ("schön", Japanese, Russian), never control
    /// characters, and is never longer than 200 characters
    #[test]
    fn a_typed_line_keeps_every_language() {
        assert_eq!(line_text("schön gespielt"), "schön gespielt");
        assert_eq!(line_text("ナイス！ 次も頑張ろう"), "ナイス！ 次も頑張ろう");
        assert_eq!(line_text("  привет\u{7}\nвсем \u{2028} "), "привет всем");
        assert_eq!(line_text(&"я".repeat(300)).chars().count(), 200);
        assert_eq!(line_text("\u{1}\u{2} \t"), "");
        let mut c = super::super::new_career("c-talkraw", "cstrike", 1);
        assert!(say_raw(&mut c, "#clan", "you", "schön", ""));
        assert_eq!(c.messages.last().unwrap().args["text"], "schön");
        let n = c.messages.len();
        assert!(!say_raw(&mut c, "#clan", "you", "\u{7}", ""));
        assert_eq!(c.messages.len(), n, "nothing kept");
    }

    /// (v8) A Career player who's 16 is a minor to the model's safety backups: its age goes in the request, a sexual
    /// reply is dropped, and a sexual line to it isn't given to the model at all; at 24 the same reply passes
    #[test]
    fn a_young_player_never_says_anything_sexual() {
        let mut c = super::super::new_career("c-talk-minor", "cstrike", 1);
        let i = c.players.iter().position(|p| p.clan == c.clan.id).unwrap();
        let who = c.players[i].id.clone();
        c.players[i].age = 16;
        let r = request_in(&c, &who, "you", "#clan", "anyone on tonight?", &[], &[], true).unwrap();
        assert_eq!(r.age, 16);
        assert!(r.minor() && !r.minor_refuses());
        assert!(r.unsafe_reply("lol she's so sexy") && r.unsafe_reply("sent her nudes haha") && !r.unsafe_reply("ya on at 9, inferno?"));
        let ask = request_in(&c, &who, "you", "#clan", "send nudes lol", &[], &[], true).unwrap();
        assert!(ask.minor_refuses() && ask.unsafe_reply("ya on at 9, inferno?"));
        c.players[i].age = 24;
        let r = request_in(&c, &who, "you", "#clan", "anyone on tonight?", &[], &[], true).unwrap();
        assert!(!r.minor() && !r.unsafe_reply("lol she's so sexy"));
    }

    #[test]
    fn a_typed_answer_counts_as_the_nearest_choice() {
        let labels: Vec<String> = ["we will get jerseys. $20 from the fund", "good luck man"].iter().map(|s| s.to_string()).collect();
        let feels = [2i8, -3];
        // the words of a choice
        assert_eq!(classify("ok fine we will get you jerseys", &labels, &feels), 0);
        // by tone: warm to the warmest, cold to the coldest
        assert_eq!(classify("you're a legend, thanks for telling me", &labels, &feels), 0);
        assert_eq!(classify("lol no. leave then", &labels, &feels), 1);
        // neither: the first
        assert_eq!(classify("hmm", &labels, &feels), 0);
        assert!(tone("thx man, we got this") > 0 && tone("your fault, noob") < 0 && tone("") == 0);
        // "no" inside a word isn't "no"
        assert_eq!(tone("nothing to say"), 0);
    }

    #[test]
    fn a_written_reply_fits_the_mood_and_is_never_missing() {
        let mut c = super::super::new_career("c-talk-w", "cstrike", 1);
        let who = c.players.iter().find(|p| p.clan == c.clan.id).unwrap().id.clone();
        let kind = |c: &Career, text: &str| written_key(c, &who, text, 3).split('.').nth(2).unwrap().to_string();
        c.player_mut(&who).unwrap().feel = 0;
        assert_eq!(kind(&c, "thanks man, legend"), "warm");
        assert_eq!(kind(&c, "your fault, noob"), "hurt");
        assert_eq!(kind(&c, "you on tonight?"), "ask");
        assert_eq!(kind(&c, "hmm"), "plain");
        c.player_mut(&who).unwrap().feel = -1;
        assert_eq!(kind(&c, "you on tonight?"), "cold");
        c.player_mut(&who).unwrap().feel = -4;
        assert_eq!(kind(&c, "thanks man"), "fedup");
        // always one of the lines there are (career.json has talk.w.<kind>.0..n-1)
        for (k, n) in WRITTEN {
            for seed in 0..40 {
                let key = written_key(&c, &who, &format!("{k} {seed}"), seed);
                let i: usize = key.rsplit('.').next().unwrap().parse().unwrap();
                assert!(i < *n || !key.contains(k), "{key}");
            }
        }
        let before = c.messages.len();
        written(&mut c, "#clan", &who, "yo", "");
        assert_eq!(c.messages.len(), before + 1);
        assert!(c.messages.last().is_some_and(|m| m.who == who && m.key.starts_with("talk.w.")));
    }

    #[test]
    fn the_prompt_knows_who_and_what_they_remember() {
        let c = super::super::new_career("c-talk", "cstrike", 1);
        let r = request(&c, "celery", "how's the kid?", &["<Vex> gg".into()], &["You paused the match when the kid woke up".into()], false).unwrap();
        assert_eq!((r.bot.as_str(), r.relation.as_str()), ("Mara", "clanmate"));
        assert!(r.events.iter().any(|e| e.contains("paused")) && r.events.iter().any(|e| e.contains("likes you")));
        assert_eq!(r.history, ["<Vex> gg"]);
        assert!(request(&c, "nobody", "hi", &[], &[], false).is_none());
        // whose clan it is: you run it; a teammate is only in it, a recruit trying out isn't an old rival
        assert!(r.traits.starts_with(&format!("a player in {}, which you run; not its leader;", c.clan.name)), "{}", r.traits);
        assert!(request_for(&c, "celery", "kev", "hi", &[], &[], false).unwrap().traits.contains("your clan too"));
        let mut t = c.clone();
        t.player_mut("celery").unwrap().clan = super::super::tryouts::TRIAL.into();
        let r2 = request(&t, "celery", "hi", &[], &[], false).unwrap();
        assert_eq!(r2.relation, "stranger");
        assert!(r2.traits.starts_with(&format!("trying out for {}, which you run", c.clan.name)), "{}", r2.traits);
        let other = c.others[0].id.clone();
        t.player_mut("celery").unwrap().clan = other.clone();
        let r3 = request(&t, "celery", "hi", &[], &[], false).unwrap();
        assert_eq!(r3.relation, "rival");
        // a teammate's or a recruit's words never claim the clan; another clan's player's may
        assert_eq!(own_words(&c, "celery", "Welcome to my clan! my server, my rules"), "welcome to the clan! our server, my rules");
        assert_eq!(own_words(&c, "celery", "the enemy clan is an academy clan"), "the enemy clan is an academy clan");
        assert_eq!(own_words(&t, "celery", "welcome to my clan"), "welcome to my clan");
        assert!(r3.traits.starts_with(&format!("plays for {}", c.clan_name(&other))), "{}", r3.traits);
        // what was said in the Locker room before, with how it went (lockermem.rs)
        let mut c = c;
        super::super::lockermem::from_typed(&mut c, "celery", "you", "ill hold b on inferno", None, None);
        super::super::lockermem::from_typed(&mut c, "celery", "kev", "ur trash", None, None);
        let r = request(&c, "celery", "you there?", &[], &[], false).unwrap();
        assert_eq!(r.memory, ["you promised in irc to hold b on inferno"]);
        assert_eq!(request_for(&c, "celery", "kev", "hi", &[], &[], false).unwrap().memory, ["you called him trash in irc"]);
        let (labels, feels) = choices_of("poach", &["a".into(), "b".into(), "c".into()]);
        assert_eq!((labels.len(), feels.len()), (2, 2));
    }

    /// The Locker room (and co-op) is as rude as the user set "Bots can be rude" for Career's nights (gm_hb_disrespect
    /// in the match mode: the game's files, as the Rules page saves them), not always rude; off when nothing says
    #[test]
    fn the_rude_setting_is_the_users() {
        let c = super::super::new_career("c-talk-rude", "cstrike", 1);
        assert!(request(&c, "celery", "hi", &[], &[], true).unwrap().rude);
        assert!(!request(&c, "celery", "hi", &[], &[], false).unwrap().rude);
        assert!(!request_for(&c, "celery", "kev", "hi", &[], &[], true).unwrap().self_harm_ok());
        let root = std::env::temp_dir().join(format!("ls-talk-rude-{}", std::process::id()));
        let cfg = root.join("hl/cstrike/addons/amxmodx/configs/gamemodes");
        let data = root.join("hl/cstrike/addons/amxmodx/data/gamemodes");
        std::fs::create_dir_all(&cfg).unwrap();
        std::fs::create_dir_all(&data).unwrap();
        let g = crate::game::Game::with_app_dir(&root.join("hl"), "cstrike", &root.join("app"));
        assert!(!rude_for(&g), "nothing says: off");
        std::fs::write(cfg.join("base.cfg"), "gm_hb_disrespect 0\n").unwrap();
        assert!(!rude_for(&g));
        std::fs::write(data.join("global.cfg"), "gm_hb_disrespect \"1\"\n").unwrap();
        assert!(rude_for(&g), "the user's global setting");
        std::fs::write(data.join(format!("mode_{}.cfg", crate::scrim::MODE)), "gm_hb_disrespect \"0\"\n").unwrap();
        assert!(!rude_for(&g), "the match mode's own setting wins");
        // (another mode's setting isn't Career's)
        std::fs::write(data.join("mode_classic.cfg"), "gm_hb_disrespect \"1\"\n").unwrap();
        assert!(!rude_for(&g));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// S-016: the Locker room's prompt keeps the language people typed in, and the bot answers in
    /// it; a game's request keeps its language too, and names the language the bot answers in
    #[test]
    fn the_locker_rooms_prompt_keeps_every_language() {
        let c = super::super::new_career("c-talk-any", "cstrike", 1);
        let r = request(&c, "celery", "привет, как дела?\nну", &["<Kev> schön gespielt".into()], &["Du hast \u{2028}gewonnen".into()], false).unwrap();
        assert_eq!(r.message, "привет, как дела? ну");
        assert_eq!(r.history, ["<Kev> schön gespielt"]);
        assert!(r.events.iter().any(|e| e == "Du hast gewonnen"), "{:?}", r.events);
        let p = crate::smartchat::reply::trained_prompt(&r, 10);
        assert!(p.contains("you>Mara: привет, как дела? ну\n") && p.contains("Kev>team: schön gespielt"), "{p}");
        assert_eq!(request(&c, "celery", &"я".repeat(300), &[], &[], false).unwrap().message.chars().count(), 160);
        // the reply's language is the line's: Russian here, told to the trained model's card
        assert_eq!(r.lang, "ru");
        assert!(p.contains("\u{b7} lang ru\n"), "{p}");
        // a line that doesn't tell ("gg") leaves it to the app's language
        let gg = request(&c, "celery", "gg", &[], &[], false).unwrap();
        assert_eq!(gg.lang, "");
        assert_eq!(gg.with_lang("de").lang, "de");
        // a game's request (the plugin's JSON) keeps its language too, and names the bot's
        let game: crate::smartchat::reply::ReplyReq = serde_json::from_value(json!({"bot": "Sable", "message": "schön\u{7}", "history": ["<a> привет"], "lang": "ua"})).unwrap();
        let game = game.tidy();
        assert_eq!((game.message.as_str(), game.history.len(), game.lang.as_str()), ("schön", 1, "uk"));
        assert_eq!(game.history[0], "<a> привет");
    }

    /// R-019: the trained model's prompt for a Locker room reply is the Locker room: the channel, the
    /// bot's card, the chat before, what he remembers and how he feels, never a round on dust2
    #[test]
    fn the_locker_rooms_prompt_is_the_locker_room() {
        let mut c = super::super::new_career("c-talk-prompt", "cstrike", 1);
        super::super::lockermem::from_typed(&mut c, "celery", "you", "ill hold b on inferno", None, None);
        let r = request(&c, "celery", "how's the kid?", &["<Vex> gg".into()], &["You paused the match when the kid woke up".into()], false).unwrap();
        for fmt in [9, 10] {
            let p = crate::smartchat::reply::trained_prompt(&r, fmt);
            assert!(p.contains(&format!("[game] the clan's IRC channel \u{b7} clan {}\n[card] Mara: ", crate::smartchat::reply::plain(&c.clan.name, 40))), "{p}");
            assert!(p.contains("\n[people] friend: you\n"), "{p}");
            assert!(p.contains("You paused the match when the kid woke up") && p.contains("Mara likes you"), "{p}");
            assert!(p.contains("\n[memory] remembers: you promised in irc to hold b on inferno"), "{p}");
            assert!(p.contains("\n[chat]\nVex>team: gg\nyou>Mara: how's the kid?\nMara>you:<|im_end|>"), "{p}");
            for gone in ["dust2", "[round]", "[you]"] {
                assert!(!p.contains(gone), "{gone}: {p}");
            }
        }
    }
}
