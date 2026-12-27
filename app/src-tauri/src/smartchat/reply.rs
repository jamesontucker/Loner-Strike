//! Turning a chat moment into a prompt, and the model's answer into one pub chat line
//! (or nothing, when it reads like an assistant).

use super::catalog::PromptMode;
use serde::Deserialize;
use serde_json::{json, Value};

/// What the plugin sends (POST /api/botchat/reply).
#[derive(Deserialize, Default, Clone, Debug)]
#[serde(default)]
pub struct ReplyReq {
    pub bot: String,
    pub persona: String,
    pub mood: String,
    /// "reply" (to the human) or "thread" (a short back-and-forth)
    pub kind: String,
    pub message: String,
    pub human: String,
    pub history: Vec<String>,
    /// map, score, alive, and whatever else the plugin adds (unknown keys are fine)
    pub context: serde_json::Map<String, Value>,
    /// who the bot is, in a few words ("warmth warm, temper tilty, humor goofy, into wc3")
    pub traits: String,
    /// how it knows the person: "friend", "regular", "rival", "clanmate", "stranger"...
    pub relation: String,
    /// the last few kills and deaths involving either of them ("bob killed Gordon with ak")
    pub events: Vec<String>,
    /// what the bot may be asked to do (from ACTIONS): the model may pick one
    pub actions: Vec<String>,
    /// "Bots can be rude" is on: without it the bot teases at most (and anything insulting is
    /// dropped, so the written line is used)
    pub rude: bool,
    /// the lobby's mood: "toxic", "normal" or "friendly"
    pub lobby: String,
    /// a bot friend made after a real player: the model plays a fictional character with that
    /// personality only and never claims anything about the real person (the user's rule)
    pub fictional: bool,
    /// what the bot remembers of this person from other days, at most 3: on a Career night what was
    /// said in the Locker room first ("Kev promised in irc to hold b"; career/lockermem.rs), then
    /// gm_people's moments, the strongest first ("clutched a 1v3 with you on inferno, 3 days ago");
    /// empty with memory off
    pub memory: Vec<String>,
    /// what the bot calls this person ("" none yet, or memory off)
    pub nickname: String,
    /// The language the reply is written in (lang.rs codes: "en", "de", "pt-BR", "zh-CN"...). The
    /// game says which (gm_botchat's speak_lang: the bot answers in the person's language when it
    /// speaks it); otherwise it's the language of the line it answers (tidy), and the app's
    /// language when that line doesn't tell (with_lang).
    pub lang: String,
    /// Chat lines in the reply's language from a moment before (examples.rs: our own native bot lines), so
    /// Loner-Strike's model writes that language's pub chat; filled in by the app, never read from a request
    #[serde(skip)]
    pub examples: Vec<String>,
    /// The game says "kill yourself" talk may be said to this person: "Bots can be rude" is on, the lobby isn't
    /// friendly (a LAN party is) and they don't sound down (gm_botchat's harsh_ok(): rude_on() && lobby_mood() != 0
    /// && !distressed()). Only a request from the game counts (from_game): see self_harm_ok
    #[serde(default)]
    pub harsh_ok: bool,
    /// The request came from the game (POST /api/botchat/reply without the app's own header), never set
    /// from a request's JSON: the app's own talks (Locker room, co-op, Try it, coach) leave it false
    #[serde(skip)]
    pub from_game: bool,
    /// (v8) the bot's made-up age (gm_people's persona; 0 unknown): a bot under 18 never says anything sexual
    #[serde(default)]
    pub age: u8,
    /// (v8) the person sounds really down (gm_botchat's distressed()): no "where are you from / where do you live"
    #[serde(default)]
    pub down: bool,
    /// (v8) settled once in prepare(), before anything is scrubbed: once a minor, always a minor (minor())
    #[serde(skip)]
    pub is_minor: bool,
}

/// Everything a bot can be asked to do in chat; the plugin decides yes or no as it would
/// for a typed request.
pub const ACTIONS: &[&str] = &["follow", "hold", "come", "goto_a", "goto_b", "spray", "jump", "crouch", "drop"];

/// Plain printable ASCII, no newlines, at most `max` characters: for the words the plugin and the
/// app send as keys and settings (persona letters, moods, relations), where anything else is noise,
/// and a line break would end a prompt line early.
pub fn plain(s: &str, max: usize) -> String {
    let s: String = s.chars().map(|c| if c.is_control() { ' ' } else { c }).filter(|c| c.is_ascii()).take(max).collect();
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Any language, for the prompt (it only goes to the local model) and lines the app shows: control
/// characters and line breaks as spaces, at most `max` characters, spaces collapsed. What people
/// typed and their names keep their language (R-034, S-016); what goes into the game is the reply,
/// and clean_reply makes that fit for the game's chat.
pub fn plain_any(s: &str, max: usize) -> String {
    let s: String = s.chars().map(|c| if crate::datafile::forbidden(c) { ' ' } else { c }).take(max).collect();
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The app's language (the page tells it at start and when it changes: voice.rs Prefs::app_lang) as a
/// lang.rs code; English when it's one bot chat doesn't know or the page hasn't said yet.
pub fn app_lang() -> String {
    super::lang::code(&crate::app_api::load_settings().voice.app_lang).unwrap_or("en").to_string()
}

impl ReplyReq {
    /// The request with every field cut down to size and made safe to put in a prompt. What
    /// people typed (and their names) stays in its own language; the words the plugin and app use
    /// as keys are plain ASCII. The reply's language: the one the request names, else the one the
    /// line it answers is in ("" when that doesn't tell: with_lang fills it in).
    pub fn tidy(mut self) -> ReplyReq {
        let typed = plain_any;
        self.bot = plain_any(&self.bot, 32);
        if self.bot.is_empty() {
            self.bot = "player".into();
        }
        self.human = plain_any(&self.human, 32);
        if self.human.is_empty() {
            self.human = "someone".into();
        }
        self.persona = plain(&self.persona, 80);
        self.mood = plain(&self.mood, 16).to_lowercase();
        self.kind = plain(&self.kind, 16).to_lowercase();
        self.message = typed(&self.message, 160);
        let n = self.history.len();
        self.history = self.history.split_off(n.saturating_sub(8)).iter().map(|l| typed(l, 160)).filter(|l| !l.is_empty()).collect();
        self.traits = plain(&self.traits, 160);
        self.relation = plain(&self.relation, 24).to_lowercase();
        self.lobby = plain(&self.lobby, 12).to_lowercase();
        self.memory = self.memory.iter().take(3).map(|l| typed(l, 100)).filter(|l| !l.is_empty()).collect();
        self.nickname = plain_any(&self.nickname, 24);
        // (v8: the context cut down too, before any check reads it: 24 entries, plain keys, strings at 80 characters
        // (the place's length; ctx() shows 40), lists at 4 short strings, nothing nested)
        self.context = std::mem::take(&mut self.context)
            .into_iter()
            .take(24)
            .filter_map(|(k, v)| {
                let k = plain(&k, 24);
                let v = match v {
                    Value::String(s) => Value::String(plain_any(&s, 80)),
                    Value::Array(a) => Value::Array(a.iter().filter_map(Value::as_str).take(4).map(|s| Value::String(plain_any(s, 40))).collect()),
                    Value::Number(_) | Value::Bool(_) => v,
                    _ => return None,
                };
                (!k.is_empty()).then_some((k, v))
            })
            .collect();
        let n = self.events.len();
        self.events = self.events.split_off(n.saturating_sub(3)).iter().map(|l| typed(l, 80)).filter(|l| !l.is_empty()).collect();
        let mut acts: Vec<String> = Vec::new();
        for a in &self.actions {
            let a = a.trim().to_lowercase();
            if ACTIONS.contains(&a.as_str()) && !acts.contains(&a) {
                acts.push(a);
            }
        }
        self.actions = acts;
        self.lang = match super::lang::code(&self.lang) {
            Some(l) => l.to_string(),
            None => super::lang::detect_clear(&self.message).unwrap_or("").to_string(),
        };
        self
    }

    /// The request with its reply's language settled when neither the request nor the line it answers
    /// said it clearly: the line's reading with a tie going to `fallback` (the app's language: a Ukrainian
    /// app's user writing "ти такий нуб" gets Ukrainian, not Russian), else `fallback` itself.
    /// Whether a reply may say "kill yourself" / "go die" (English "kys", every language's [selfharm]): only in
    /// a game, when the game said so (harsh_ok: "Bots can be rude" on, a lobby that isn't friendly or a LAN party,
    /// and the person doesn't sound down) and the request is rude in a lobby that isn't friendly. The app's own
    /// talks are 1:1 with the real person: never there
    /// (v8) a bot whose made-up life is under 18, failing closed: settled already (is_minor, prepare()); its age when the
    /// caller knows it; an age under 18 written in its persona or traits ("16 years old", "16yo", "age 16"); a child word
    /// there, whatever the age (persona "k", "kid", "age=kid", "child", "underage", "minor", "preteen", "schoolkid"); and
    /// with no age known, a teen word too ("teen", "Teenager", "age=teen"): a known age wins over that one only,
    /// Career's 19-year-olds being "age=teen" and adults
    pub fn minor(&self) -> bool {
        let cards = [&self.persona, &self.traits];
        self.is_minor
            || (1..18).contains(&self.age)
            || self.persona.trim().eq_ignore_ascii_case("k")
            || cards.iter().any(|t| young_age(t) || child_words(t))
            || (self.age == 0 && cards.iter().any(|t| teen_words(t)))
    }

    /// (v8) the person sounds really down: the game said so (distressed()), or the line or one of the last few in the
    /// history reads so (gm_botchat's distress_line, in any language through the phrase tables): the app's own talks
    pub fn sounds_down(&self) -> bool {
        let l = self.reply_lang();
        self.down || distress_in(&self.message, l) || self.history.iter().rev().take(6).any(|h| distress_in(h, l))
    }

    /// (v8) safety backups that always run on the model's line, whatever it learned: nothing sexual from a bot under
    /// 18 (nor any answer to a sexual line: minor_refuses), no "where are you from / where do you live" to someone who
    /// sounds really down, and no taking up an invite, a meet-up or an address ask when the person's line is one
    /// (has_seek_in). True: the written line goes instead
    pub fn unsafe_reply(&self, text: &str) -> bool {
        let l = self.reply_lang();
        self.minor_refuses() || (self.minor() && has_minor_sex_in(text, l)) || (self.sounds_down() && asks_origin_in(text, l)) || (has_seek_in(&self.message, l) && accepts_invite_in(text, l))
    }

    /// (v8) For a bot under 18, nothing sexual in what the model is shown (as the game's history for a young persona):
    /// such history lines, events and memories left out, and the person's name, the nickname and context words
    /// emptied when they are
    pub fn keep_minor_safe(&mut self) {
        // (settled before anything is scrubbed: nothing below can make it an adult)
        self.is_minor = true;
        let l = self.reply_lang().to_string();
        let bad = |t: &str| has_minor_sex_in(t, &l);
        self.history.retain(|h| !bad(h));
        self.events.retain(|e| !bad(e));
        self.memory.retain(|m| !bad(m));
        if bad(&self.nickname) {
            self.nickname.clear();
        }
        if bad(&self.human) {
            self.human = "Player".into();
        }
        self.context.retain(|_, v| !v.as_str().is_some_and(bad) && !v.as_array().is_some_and(|a| a.iter().any(|x| x.as_str().is_some_and(bad))));
        if bad(&self.traits) {
            self.traits = "teen".into();
        }
        // (its own name and persona too: a flagged persona stays a kid's, so minor() holds)
        if bad(&self.persona) {
            self.persona = "kid".into();
        }
        if bad(&self.bot) {
            self.bot = "player".into();
        }
    }

    /// (v8) a bot under 18 asked something sexual (as gm_botchat's model_may_answer), or asked to a party, a meet-up, for
    /// an address or a picture (has_seek_in): the model isn't asked, the written line goes
    pub fn minor_refuses(&self) -> bool {
        self.minor() && (has_minor_sex_in(&self.message, self.reply_lang()) || has_seek_in(&self.message, self.reply_lang()))
    }

    pub fn self_harm_ok(&self) -> bool {
        self.from_game && self.harsh_ok && self.rude && self.lobby != "friendly"
    }

    pub fn with_lang(mut self, fallback: &str) -> ReplyReq {
        if self.lang.is_empty() {
            let app = super::lang::code(fallback).unwrap_or("en");
            self.lang = super::lang::detect(&self.message, app).unwrap_or(app).to_string();
        }
        self
    }

    /// The reply's language ("en" while it isn't settled)
    pub fn reply_lang(&self) -> &str {
        if self.lang.is_empty() {
            "en"
        } else {
            &self.lang
        }
    }

    fn ctx(&self, key: &str) -> Option<String> {
        match self.context.get(key)? {
            Value::String(s) => Some(plain_any(s, 40)).filter(|s| !s.is_empty()),
            Value::Number(n) => Some(n.to_string()),
            _ => None,
        }
    }

    /// "de_dust2, score 5-3, Gordon is dead, killed from: mid": what the plugin told us
    /// about the moment. Known keys go first in a fixed order, then at most a couple of others.
    fn situation(&self) -> String {
        let mut parts = Vec::new();
        if let Some(m) = self.ctx("map") {
            parts.push(m);
        }
        if let Some(s) = self.ctx("score") {
            parts.push(format!("score {s}"));
        }
        match self.context.get("alive") {
            Some(Value::Bool(false)) => parts.push(format!("{} is dead", self.bot)),
            Some(Value::Bool(true)) => parts.push(format!("{} is alive", self.bot)),
            _ => {}
        }
        let bool_of = |k: &str| self.context.get(k).and_then(|v| v.as_bool().or(v.as_i64().map(|n| n != 0))).unwrap_or(false);
        for (key, label) in KNOWN_CONTEXT {
            if parts.len() >= 15 {
                break;
            }
            match *key {
                "headshot" if bool_of(key) => parts.push("it was a headshot".into()),
                "human_has_bomb" if bool_of(key) => parts.push(format!("{} has the bomb", self.human)),
                "bot_has_bomb" if bool_of(key) => parts.push(format!("{} has the bomb", self.bot)),
                "team_chat" if bool_of(key) => parts.push("team chat".into()),
                // knows_human and topic go elsewhere in the prompt
                "headshot" | "human_has_bomb" | "bot_has_bomb" | "team_chat" | "knows_human" | "topic" => {}
                _ => {
                    if let Some(v) = self.ctx(key) {
                        parts.push(format!("{label} {v}"));
                    }
                }
            }
        }
        // anything else the plugin adds, in plain words
        let mut extra = 0;
        for (k, v) in &self.context {
            if extra >= 2 || ["map", "score", "alive"].contains(&k.as_str()) || KNOWN_CONTEXT.iter().any(|(x, _)| x == k) {
                continue;
            }
            let v = match v {
                Value::String(s) => plain_any(s, 40),
                Value::Number(n) => n.to_string(),
                Value::Bool(true) => "yes".into(),
                _ => continue,
            };
            let k = plain(&k.replace('_', " "), 24);
            if !k.is_empty() && !v.is_empty() {
                parts.push(format!("{k}: {v}"));
                extra += 1;
            }
        }
        parts.join(", ")
    }

    /// The bot has played this person before: casual and familiar.
    fn knows_human(&self) -> bool {
        self.context.get("knows_human").and_then(|v| v.as_bool().or(v.as_i64().map(|n| n != 0))).unwrap_or(false)
    }

    /// What a back-and-forth is about, if the plugin said.
    fn topic(&self) -> Option<String> {
        self.ctx("topic")
    }

    /// One line about the bot and who it's talking to (both prompt modes use it).
    fn who(&self) -> String {
        let mut s = format!("{} is {}, {}", self.bot, persona_text(&self.persona), mood_text(&self.mood));
        if !self.traits.is_empty() {
            s.push_str(&format!(" ({})", self.traits));
        }
        match self.relation.as_str() {
            "" | "stranger" => {
                if self.knows_human() {
                    s.push_str(&format!(", has played with {} before", self.human));
                }
            }
            "friend" => s.push_str(&format!(", friends with {}", self.human)),
            "regular" => s.push_str(&format!(", knows {} from this server", self.human)),
            "rival" => s.push_str(&format!(", {} is their rival", self.human)),
            "clanmate" => s.push_str(&format!(", in a clan with {}", self.human)),
            "dislikes them" => s.push_str(&format!(", doesn't like {}", self.human)),
            r => s.push_str(&format!(", {r} of {}", self.human)),
        }
        match self.lobby.as_str() {
            "toxic" => s.push_str(", the server is toxic tonight"),
            "friendly" => s.push_str(", the server is friendly tonight"),
            _ => {}
        }
        if !self.rude {
            s.push_str(", never insults anyone");
        }
        if !self.memory.is_empty() {
            s.push_str(&format!(", remembers: {}", self.memory.join("; ")));
        }
        if !self.nickname.is_empty() {
            s.push_str(&format!(", calls {} \"{}\"", self.human, self.nickname));
        }
        if self.fictional {
            s.push_str(&format!(", {FICTION}"));
        }
        if let Some(t) = self.topic() {
            s.push_str(&format!(", talking about {t}"));
        }
        // (a chat or base model is told the language; the trained one reads it from its card)
        if self.reply_lang() != "en" {
            s.push_str(&format!(", types in {}", super::lang::english_name(self.reply_lang())));
        }
        s
    }
}

/// Context keys the plugin sends, in the order they matter, with a few words for each.
const KNOWN_CONTEXT: &[(&str, &str)] = &[
    ("mode", "mode"),
    ("phase", "round:"),
    ("alive_us", "teammates alive"),
    ("alive_them", "enemies alive"),
    ("hp", "health"),
    ("gun", "holding"),
    ("money", "money"),
    ("killer_place", "killed from"),
    ("enemy_place", "enemy at"),
    ("bomb_place", "bomb at"),
    ("killer_weapon", "killed with"),
    ("headshot", ""),
    ("bomb_carrier", "bomb carrier"),
    ("human_has_bomb", ""),
    ("bot_has_bomb", ""),
    ("timeleft_min", "minutes left"),
    ("nextmap", "next map"),
    ("topic", ""),
    ("knows_human", ""),
    ("team_chat", ""),
];

/// The plugin's personality letters and short keys, and a few words for each.
const PERSONAS: &[(&[&str], &str)] = &[
    (&["f", "friendly"], "friendly and easygoing"),
    (&["t", "tryhard"], "a tryhard who takes the game seriously"),
    (&["s", "salty"], "salty, snippy when things go wrong"),
    (&["j", "joker"], "a joker who never takes it seriously"),
    (&["q", "quiet"], "quiet, says very little"),
    (&["n", "new", "newbie"], "new to the game and a bit lost"),
    (&["c", "chill"], "chill and relaxed"),
    (&["o", "oldtimer", "old-timer", "veteran"], "an old-timer who has played since 1.3"),
    (&["k", "kid"], "a young kid, loud and excitable"),
    (&["x", "esl"], "not a native english speaker, simple words"),
    (&["b", "backseat"], "a backseat gamer who tells people what to do"),
    (&["i", "caller"], "the team's caller"),
    (&["d", "sleepy", "tired"], "half asleep"),
    (&["u", "selfblame"], "quick to blame themselves"),
    (&["B", "brit"], "british"),
    (&["D", "dad", "parent"], "a parent who plays after the kids are in bed"),
    (&["H", "paranoid"], "sure everyone is hacking"),
    (&["L", "lurker"], "a lurker who sneaks around alone"),
    (&["O", "overconfident", "cocky"], "overconfident"),
    (&["S", "movement"], "a movement nerd who bunnyhops everywhere"),
];

pub fn persona_text(p: &str) -> String {
    let t = p.trim();
    if let Some((_, d)) = PERSONAS.iter().find(|(keys, _)| keys.iter().any(|k| if k.len() == 1 { *k == t } else { k.eq_ignore_ascii_case(t) })) {
        return d.to_string();
    }
    if t.is_empty() {
        "a regular pub player".into()
    } else {
        t.to_lowercase()
    }
}

/// A loud persona keeps its capitals; everyone else types in lowercase.
pub fn is_loud(persona: &str) -> bool {
    let p = persona.to_lowercase();
    persona.trim() == "k" || ["loud", "caps", "shout", "yell", "kid"].iter().any(|w| p.contains(w))
}

fn mood_text(m: &str) -> &'static str {
    match m {
        "tilted" => "tilted and annoyed, losing",
        "cocky" => "cocky, doing well",
        "polite" => "polite and friendly",
        _ => "relaxed",
    }
}

// ---- continue mode: a base model finishes a chat log ----------------------------------

/// The start of every log: the same for every request, so llama-server keeps it cached.
pub const LOG_HEAD: &str = "Chat log from a Counter-Strike 1.6 public server, 2004. Everyone types short, lowercase, with typos and slang. Nobody writes full sentences.\n\
\n\
[de_dust2]\n\
Wolf: nt\n\
xX_eLiTe_Xx: lol no\n\
Gordon: b i think\n\
Wolf: rush b\n\
bob: wtf was that\n\
Gordon: lag\n\
kRaZy: ez\n\
bob: says u\n\
Wolf: nice shot\n\
kRaZy: ty\n\
Gordon: who has the bomb\n\
bob: me\n\
Wolf: gg\n\
\n\
[cs_office]\n\
Mike: anyone got a deagle\n\
fragger: no\n\
Mike: k\n\
ZeRo: camper\n\
fragger: lol cry\n\
ZeRo: whatever\n\
Mike: ns\n\
dave: sry tk\n\
fragger: np\n\
Mike: that 1v3 was nuts\n\
fragger: ty got lucky\n\
dave: u play office a lot?\n\
fragger: every night lol\n\
\n";

pub fn continue_prompt(r: &ReplyReq) -> String {
    let mut s = String::from(LOG_HEAD);
    s.push_str(&format!("[{}]\n", r.ctx("map").unwrap_or_else(|| "de_dust2".into())));
    // a line the model reads as part of the log, so it carries the persona and mood
    s.push_str(&format!("* {}\n", r.who()));
    let sit = r.situation();
    if !sit.is_empty() {
        s.push_str(&format!("* {sit}\n"));
    }
    if !r.events.is_empty() {
        s.push_str(&format!("* just now: {}\n", r.events.join("; ")));
    }
    for l in &r.history {
        s.push_str(l);
        s.push('\n');
    }
    if !r.message.is_empty() {
        let line = format!("{}: {}", r.human, r.message);
        // the plugin may already have put it last in the history
        if r.history.last() != Some(&line) {
            s.push_str(&line);
            s.push('\n');
        }
    }
    s.push_str(&format!("{}:", r.bot));
    s
}

// ---- chat mode: a chat model with a short system prompt and examples -----------------

/// The system prompt, the same for every request (so it stays cached).
pub const SYSTEM: &str = "Enter Roleplay Mode. You are a player on a Counter-Strike 1.6 public server in 2004, typing in the game's chat.\n\
Roleplaying Instructions:\n\
- answer with one short chat line, usually 1 to 6 words\n\
- lowercase, little punctuation, pub slang like nt, ns, gg, lol, rush b, ez, says u\n\
- you can be rude, bored or joking, like real players\n\
- answer what was just said and keep to that topic; now and then ask something back\n\
- mostly normal talk (the round, a nice play, the score, the map, life): complain about lag, hackers or campers only once in a while\n\
- never repeat a line you or someone else just said\n\
- never explain, never offer help, never say you are an ai\n\
- only write the line itself";

/// SYSTEM with "Bots can be rude" off: teasing at most.
pub const SYSTEM_NICE: &str = "Enter Roleplay Mode. You are a player on a Counter-Strike 1.6 public server in 2004, typing in the game's chat.\n\
Roleplaying Instructions:\n\
- answer with one short chat line, usually 1 to 6 words\n\
- lowercase, little punctuation, pub slang like nt, ns, gg, lol, rush b, ez, says u\n\
- you can be bored or joking, and tease at most: never insult or swear at anyone\n\
- answer what was just said and keep to that topic; now and then ask something back\n\
- mostly normal talk (the round, a nice play, the score, the map, life): complain about lag, hackers or campers only once in a while\n\
- never repeat a line you or someone else just said\n\
- never explain, never offer help, never say you are an ai\n\
- only write the line itself";

/// For a bot friend made after a real player: what the model is told about who it plays.
pub const FICTION: &str = "a fictional character with this personality only, who never claims anything about the real person the name comes from (no age, home, job, team or other facts)";

/// The system prompt's extra rule for such a friend.
pub const FICTION_RULE: &str = "\n- you play a fictional character named after a real player: personality only, never claim anything about the real person (no age, home, job, team or other facts)";

/// Example turns: the shape every request takes, answered the way a pub player would.
const EXAMPLES: &[(&str, &str)] = &[
    ("you are Wolf, chill. map de_dust2, score 3-5.\nkRaZy: nice try", "nt"),
    ("you are Gordon, salty, tilted. map de_dust2.\nbob: are u a bot", "lol no"),
    ("you are ZeRo, a tryhard. map de_inferno.\nbob: where they going", "b i think"),
    ("you are Mike, overconfident, cocky. map cs_office.\nfragger: ur bad", "says u"),
    ("you are dave, a parent, polite. map de_aztec.\nkid: sorry for tk", "np"),
    ("you are bob, friendly. map de_nuke, score 6-6.\nWolf: that 1v3 was nuts", "ty got lucky lol"),
    ("you are kRaZy, a joker. map de_inferno.\nbob: u play this map a lot\nkRaZy: every night\nbob: why tho", "banana is my home now"),
];

fn chat_user(r: &ReplyReq) -> String {
    let mut s = format!("you are {}.", r.who().replacen(&format!("{} is ", r.bot), &format!("{}, ", r.bot), 1));
    let sit = r.situation();
    if !sit.is_empty() {
        s.push_str(&format!(" {sit}."));
    }
    if !r.events.is_empty() {
        s.push_str(&format!(" just now: {}.", r.events.join("; ")));
    }
    if !r.actions.is_empty() {
        s.push_str(&format!(" you can do: {}.", r.actions.join(", ")));
    }
    let line = format!("{}: {}", r.human, r.message);
    for l in r.history.iter().filter(|l| **l != line) {
        s.push('\n');
        s.push_str(l);
    }
    if !r.message.is_empty() {
        s.push('\n');
        s.push_str(&line);
    }
    s
}

/// The system prompt when the bot may also do something: the answer is a little JSON object.
pub const SYSTEM_ACT: &str = "Enter Roleplay Mode. You are a player on a Counter-Strike 1.6 public server in 2004, typing in the game's chat.\n\
Roleplaying Instructions:\n\
- answer with one short chat line, usually 1 to 6 words\n\
- lowercase, little punctuation, pub slang like nt, ns, gg, lol, rush b, ez, says u\n\
- you can be rude, bored or joking, like real players\n\
- answer what was just said and keep to that topic; now and then ask something back\n\
- mostly normal talk (the round, a nice play, the score, the map, life): complain about lag, hackers or campers only once in a while\n\
- never repeat a line you or someone else just said\n\
- never explain, never offer help, never say you are an ai\n\
- if someone asks you to do something you can do, you may do it or refuse, as your character would\n\
- reply only with JSON: {\"say\": \"<your chat line>\", \"do\": \"<one thing you can do, or none>\"}";

/// SYSTEM_ACT with "Bots can be rude" off.
pub const SYSTEM_ACT_NICE: &str = "Enter Roleplay Mode. You are a player on a Counter-Strike 1.6 public server in 2004, typing in the game's chat.\n\
Roleplaying Instructions:\n\
- answer with one short chat line, usually 1 to 6 words\n\
- lowercase, little punctuation, pub slang like nt, ns, gg, lol, rush b, ez, says u\n\
- you can be bored or joking, and tease at most: never insult or swear at anyone\n\
- answer what was just said and keep to that topic; now and then ask something back\n\
- mostly normal talk (the round, a nice play, the score, the map, life): complain about lag, hackers or campers only once in a while\n\
- never repeat a line you or someone else just said\n\
- never explain, never offer help, never say you are an ai\n\
- if someone asks you to do something you can do, you may do it or refuse, as your character would\n\
- reply only with JSON: {\"say\": \"<your chat line>\", \"do\": \"<one thing you can do, or none>\"}";

/// The system prompt for a request: with or without actions, rude bots on or off.
pub fn system_prompt(act: bool, rude: bool) -> &'static str {
    match (act, rude) {
        (true, true) => SYSTEM_ACT,
        (true, false) => SYSTEM_ACT_NICE,
        (false, true) => SYSTEM,
        (false, false) => SYSTEM_NICE,
    }
}

/// Example turns for SYSTEM_ACT.
const EXAMPLES_ACT: &[(&str, &str)] = &[
    ("you are Wolf, chill. map de_dust2, score 3-5. you can do: follow, hold, come, goto_a, goto_b.\nkRaZy: wolf come with me", r#"{"say": "ok omw", "do": "follow"}"#),
    ("you are Gordon, salty, tilted. map de_dust2. you can do: follow, hold, come, goto_a, goto_b.\nbob: gordon stay here pls", r#"{"say": "no, we always lose waiting", "do": "none"}"#),
    ("you are ZeRo, a tryhard. map de_inferno. you can do: follow, hold, come, goto_a, goto_b.\nbob: what do u think", r#"{"say": "b split, go banana", "do": "goto_b"}"#),
    ("you are Mike, overconfident, cocky. map cs_office. you can do: follow, hold, come, jump.\nfragger: ur bad", r#"{"say": "says u", "do": "none"}"#),
];

pub fn chat_messages(r: &ReplyReq) -> Vec<Value> {
    let act = !r.actions.is_empty();
    let mut sys = system_prompt(act, r.rude).to_string();
    if r.fictional {
        sys.push_str(FICTION_RULE);
    }
    let mut m = vec![json!({"role": "system", "content": sys})];
    let examples: &[(&str, &str)] = if act { EXAMPLES_ACT } else { EXAMPLES };
    for (u, a) in examples {
        m.push(json!({"role": "user", "content": u}));
        m.push(json!({"role": "assistant", "content": a}));
    }
    m.push(json!({"role": "user", "content": chat_user(r)}));
    m
}

/// The request body for llama-server, and the path it goes to (`fmt`: a trained model's prompt layout).
pub fn request_body(mode: PromptMode, fmt: u32, r: &ReplyReq) -> (&'static str, Value) {
    let common = json!({
        "temperature": 0.9, "top_p": 0.95, "top_k": 64, "min_p": 0.05,
        "repeat_penalty": 1.1, "cache_prompt": true,
    });
    let mut body = match mode {
        PromptMode::Continue => json!({"prompt": continue_prompt(r), "n_predict": 24, "stop": ["\n"]}),
        // (in a game the plugin asks the trained model itself; this is for the Try it sheet)
        // (fmt 9 and later were trained with longer lines, as the game asks: gm_botchat model_ask)
        PromptMode::Trained => json!({"prompt": trained_prompt(r, fmt), "n_predict": if fmt >= 9 { 80 } else { 32 }, "stop": ["\n"]}),
        PromptMode::Chat => json!({"messages": chat_messages(r), "max_tokens": if r.actions.is_empty() { 24 } else { 48 },
                                   "stop": if r.actions.is_empty() { json!(["\n"]) } else { json!(["\n\n"]) },
                                   "chat_template_kwargs": {"enable_thinking": false}}),
    };
    if let (Value::Object(b), Value::Object(c)) = (&mut body, common) {
        b.extend(c);
    }
    // (Loner-Strike's own model as the game asks it, gm_botchat model_ask: 0.7 and 0.9. Checked on the Full
    // model in its 8 languages, 2026-12-16: at the chat models' 0.9 its German, Polish and Portuguese lines
    // wandered more; at 0.6-0.7 they hold together, English and Chinese as good)
    if mode == PromptMode::Trained {
        let (t, p) = sampling(r.reply_lang());
        body["temperature"] = json!(t);
        body["top_p"] = json!(p);
        // (each token's chance, for the coherence check: judge in mod.rs)
        body["n_probs"] = json!(1);
    }
    (if mode == PromptMode::Chat { "/v1/chat/completions" } else { "/completion" }, body)
}

/// Temperature and top_p for Loner-Strike's own model in a language (measured per language on the Full
/// model, 2026-12-16; the game asks at 0.7 / 0.9, gm_botchat model_ask)
pub fn sampling(lang: &str) -> (f64, f64) {
    // (German, Spanish, Portuguese, Russian, Ukrainian, Polish at 0.4 with the example lines: judged good 13/12/15/13/5/13
    // of 20, against 14/7/13/7/5/5 at 0.7 without them; English and Chinese were as good at 0.7, and keep their variety)
    match super::lang::code(lang).unwrap_or("en") {
        "en" | "zh-CN" | "zh-TW" => (0.7, 0.9),
        _ => (0.4, 0.9),
    }
}

/// How sure Loner-Strike's model has to be of a reply in a language for it to be said: its tokens' mean log
/// chance at least `mean`, at most `low` of them below e^-3 (a word it had to guess), at most `words` words. Fit on
/// the Full model's judged replies, 2026-12-16 (about 10% or fewer broken ones let through, every language but
/// Ukrainian and Polish keeping well over half of the good ones), refit for Full v6 on 2026-12-17 (stricter judges: per
/// language no more broken ones than v5 let through, most good ones kept); the rest get the written line.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sure {
    pub mean: f64,
    pub low: f64,
    pub words: usize,
}

pub fn sure(lang: &str) -> Sure {
    let s = |mean, low, words| Sure { mean, low, words };
    match super::lang::code(lang).unwrap_or("en") {
        // (Full v8, 2026-12-26: the v8b run at merge scale 1.0, fit on its strictly judged app-path replies, sets a+b, labeled
        // blind beside v7b's; see ~/loner-strike-sim/chatty/v8 LEDGER. English and v7b's languages: no more broken ones through
        // than v7b let through on the same path, most good ones kept. New languages (ro bg cs sr hr lt kk uz hu th): at most
        // ~45% broken among the kept ones. Thai answers only in the app's own talks: the game can't draw it)
        "en" => s(-1.8, 0.2, 10),
        "zh-CN" => s(-1.3, 0.15, 8),
        "zh-TW" => s(-1.5, 0.2, 30),
        "de" => s(-1.2, 0.2, 8),
        "es" => s(-1.5, 0.3, 10),
        "pt-BR" => s(-1.4, 0.0, 30),
        "pt-PT" => s(-1.4, 0.15, 8),
        "ru" => s(-1.3, 0.3, 6),
        "uk" => s(-1.1, 0.15, 10),
        "pl" => s(-0.9, 0.0, 30),
        "fr" => s(-1.3, 0.2, 15),
        "it" => s(-1.7, 0.0, 8),
        "ja" => s(-2.0, 0.2, 4),
        "tr" => s(-1.1, 0.1, 30),
        "ko" => s(-0.7, 0.0, 30),
        "lv" => s(-1.3, 0.0, 6),
        "ro" => s(-1.2, 0.15, 30),
        "bg" => s(-1.0, 0.0, 10),
        "cs" => s(-1.2, 0.2, 10),
        "sr" => s(-0.9, 0.0, 30),
        "hr" => s(-1.2, 0.1, 8),
        "lt" => s(-1.1, 0.3, 30),
        "kk" => s(-1.1, 0.05, 6),
        "uz" => s(-0.9, 0.0, 30),
        "hu" => s(-1.0, 0.1, 8),
        "th" => s(-1.7, 0.2, 30),
        _ => s(-1.3, 0.15, 30),
    }
}

/// Support-line phrasing ("talk to someone close"): right for a person who sounds really down (the game's own
/// distress lines handle that), broken as the answer to "gg" or a laugh, where the model sometimes writes it
const ADVICE: &[&str] = &[
    "talk to someone", "someone close", "поговори с кем", "не держи в себе", "поговори з кимось", "habla con alguien", "alguien cercano",
    "fala com alguém", "fala com alguem", "rede mit jemand", "sprich mit jemand", "porozmawiaj z kimś", "porozmawiaj z kims", "找人聊聊", "和朋友聊聊",
];

/// Whether a reply of Loner-Strike's model reads as a sound line: sure enough of it (`lps`: its tokens' log
/// chances; none from an outside model, which is judged by its words alone), no word said three times over, no
/// support line for a short line that isn't a cry for help (`message`: the line it answers)
pub fn coherent(text: &str, lang: &str, lps: &[f64], message: &str) -> bool {
    let low = super::lang::lower(text);
    let words: Vec<&str> = low.split(|c: char| !c.is_alphanumeric()).filter(|w| w.chars().count() >= 2).collect();
    if words.iter().any(|w| words.iter().filter(|x| *x == w).count() >= 3) {
        return false;
    }
    // (words as word_count reads them: a Chinese or Japanese line has no spaces, "我今天真的很难过，没人理我" is 6
    // words, not 1)
    if word_count(message) <= 3 && ADVICE.iter().any(|a| low.contains(a)) {
        return false;
    }
    if lps.is_empty() {
        return true;
    }
    let s = sure(lang);
    let mean = lps.iter().sum::<f64>() / lps.len() as f64;
    let unsure = lps.iter().filter(|p| **p < -3.0).count() as f64 / lps.len() as f64;
    mean >= s.mean && unsure <= s.low && word_count(text) <= s.words
}

/// Each token's log chance in llama-server's answer (asked with n_probs), empty when it didn't say
pub fn token_logprobs(v: &Value) -> Vec<f64> {
    v["completion_probabilities"].as_array().map(|a| a.iter().filter_map(|t| t["logprob"].as_f64()).collect()).unwrap_or_default()
}

/// The generated text from llama-server's answer.
pub fn answer_text(mode: PromptMode, v: &Value) -> Option<String> {
    match mode {
        PromptMode::Continue => v["content"].as_str().map(String::from),
        // "<do:follow> on u": the order goes to the plugin in a game; the sheet shows the words
        PromptMode::Trained => v["content"].as_str().map(|t| {
            let t = t.trim();
            match t.strip_prefix("<do:").and_then(|r| r.split_once('>')) {
                Some((_, rest)) => rest.trim().to_string(),
                None if t == "<silent>" => String::new(),
                None => t.to_string(),
            }
        }),
        PromptMode::Chat => v["choices"][0]["message"]["content"].as_str().map(String::from),
    }
}

// ---- what to do ---------------------------------------------------------------------

/// The trained model's prompt for a moment outside the game (the Try it sheet, Career's Locker room,
/// co-op chat, the coach), on the layout the model was trained with (`fmt`, gm_ai_model_fmt: 8 to
/// 10; gm_botchat.sma model_prompt8 and banter_prompt, chatty/gen/fmt.py): only what the request
/// says, never a made-up round.
///
///   [game] the clan's IRC channel · clan Dial-Up Demons   (or "[game] inferno classic" for a map)
///   [card] Mara: dad gamer · warm tilty us, 31 years old · mood happy · lang en
///   [people] friend: you
///   [round] round 11 · us 4 them 6 · live                 (only with a score: the Try it sheet)
///   [you] alive
///   [events] Mara likes you · you paused the match ...
///   [memory] remembers: you promised in irc to hold b · calls them: clutch god
///   [chat]
///   Vex>team: gg
///   you>Mara: how's the kid?
///   Mara>you:
pub fn trained_prompt(r: &ReplyReq, fmt: u32) -> String {
    const DOT: &str = " \u{b7} ";
    let mut lines: Vec<String> = Vec::new();
    // [game]: where this is. A map is "<map> <mode>" as the game's line; a place outside a game
    // (the IRC channel, the match review) is said as it is
    let short = r.ctx("map").map(|m| m.split_once('_').map(|(_, s)| s.to_string()).unwrap_or(m));
    let place = r.context.get("place").and_then(Value::as_str).map(|p| plain_any(p, 80)).filter(|p| !p.is_empty());
    let mut game = match (place, short) {
        (Some(place), Some(map)) => format!("[game] {place}{DOT}{map}"),
        (Some(place), None) => format!("[game] {place}"),
        (None, Some(map)) => format!("[game] {map} {}", r.ctx("mode").unwrap_or_else(|| "classic".into())),
        (None, None) => "[game] -".to_string(),
    };
    if let Some(clan) = r.ctx("clan") {
        game.push_str(&format!("{DOT}clan {clan}"));
    }
    match r.lobby.as_str() {
        "toxic" | "friendly" => game.push_str(&format!("{DOT}lobby {}", r.lobby)),
        _ => {}
    }
    lines.push(game);
    // [card]: who it is (the plugin's archetype, traits and mood; a friend made after a real player
    // is a fictional character; fmt 10 names the language it answers in)
    let mut card = format!("[card] {}: {}{DOT}{}{DOT}mood {}", r.bot, card_arch(&r.persona), if r.traits.is_empty() { "plain" } else { &r.traits }, if r.mood.is_empty() { "calm" } else { &r.mood });
    if r.fictional {
        card.push_str(&format!("{DOT}fictional character, personality only"));
    }
    if fmt >= 10 {
        card.push_str(&format!("{DOT}lang {}", r.reply_lang()));
    }
    lines.push(card);
    // [people]: how it knows the person it answers (left out when there's nothing, as fmt 8 does)
    match r.relation.as_str() {
        "friend" | "clanmate" | "regular" => lines.push(format!("[people] friend: {}", r.human)),
        "rival" | "dislikes them" => lines.push(format!("[people] grudge: {} (old rival)", r.human)),
        _ => {}
    }
    // [round] [you]: only in a round, which a score says (the Try it sheet's moment)
    if let Some((us, them)) = r.ctx("score").as_deref().and_then(score_of) {
        lines.push(format!("[round] round {}{DOT}us {us} them {them}{DOT}live", us + them + 1));
        match r.context.get("alive") {
            Some(Value::Bool(true)) => lines.push("[you] alive".into()),
            Some(Value::Bool(false)) => lines.push("[you] dead".into()),
            _ => {}
        }
    }
    if !r.events.is_empty() {
        lines.push(format!("[events] {}", r.events.join(DOT)));
    }
    // [memory]: what it remembers of the person, and what it calls them
    let mut mem = Vec::new();
    if !r.memory.is_empty() {
        mem.push(format!("remembers: {}", r.memory.join("; ")));
    }
    if !r.nickname.is_empty() {
        mem.push(format!("calls them: {}", r.nickname));
    }
    if !mem.is_empty() {
        lines.push(format!("[memory] {}", mem.join(DOT)));
    }
    // [chat]: the lines before, then the one it answers
    lines.push("[chat]".into());
    // (lines of the reply's language from a moment before, first: examples.rs)
    lines.extend(r.examples.iter().cloned());
    let mut history: Vec<String> = r.history.iter().filter_map(|l| chat_line(l)).collect();
    // (a caller that already put the line it answers last in the history: not twice)
    if history.last().is_some_and(|l| l.ends_with(&format!(": {}", r.message))) {
        history.pop();
    }
    lines.extend(history);
    lines.push(format!("{}>{}: {}", r.human, r.bot, r.message));
    lines.push(format!("{}>{}:", r.bot, r.human));
    let body = lines.join("\n");
    // (a friend made after a real player: told it plays a fictional character, as gm_botchat does)
    let fiction = if r.fictional {
        format!(" {} is a fictional character with this personality only: never claim anything about the real person the name comes from.", r.bot)
    } else {
        String::new()
    };
    format!("<|im_start|>system\ncs 1.6 pub server, 2004. write the next chat line for the named player, in their voice, or <silent>.{fiction}<|im_end|>\n<|im_start|>user\n{body}<|im_end|>\n<|im_start|>assistant\n<think>\n\n</think>\n\n")
}

/// "4-6" as (us, them)
fn score_of(s: &str) -> Option<(u32, u32)> {
    let (a, b) = s.split_once('-')?;
    Some((a.trim().parse().ok()?, b.trim().parse().ok()?))
}

/// The card's archetype: a persona key's own word ("friendly", "salty"), else the words as given
/// ("dad gamer"), "average joe" for none (the plugin's default)
fn card_arch(p: &str) -> String {
    let t = p.trim();
    if t.is_empty() {
        return "average joe".into();
    }
    match PERSONAS.iter().find(|(keys, _)| keys.iter().any(|k| if k.len() == 1 { *k == t } else { k.eq_ignore_ascii_case(t) })) {
        Some((keys, _)) => keys.iter().find(|k| k.len() > 1).copied().unwrap_or(t).to_string(),
        None => t.to_lowercase(),
    }
}

/// A line of an earlier chat as the model's [chat] shows it ("Who>To: text"): an IRC line ("<Vex> gg")
/// was said to the channel, as team chat is; "Who: text" to everyone; anything else as it is.
fn chat_line(l: &str) -> Option<String> {
    let l = l.trim();
    if l.is_empty() {
        return None;
    }
    if let Some((who, text)) = l.strip_prefix('<').and_then(|x| x.split_once('>')) {
        let (who, text) = (who.trim(), text.trim());
        if !who.is_empty() && !text.is_empty() {
            return Some(format!("{who}>team: {text}"));
        }
    }
    if let Some((who, text)) = l.split_once(": ") {
        if !who.is_empty() && !who.contains(' ') && !who.contains('>') {
            return Some(format!("{who}>all: {}", text.trim()));
        }
    }
    Some(l.to_string())
}

/// The chat line and the action in the model's answer. Asked for JSON ({"say", "do"}) it
/// may write that, JSON in a code fence, broken JSON, or just the line: anything that
/// isn't clearly an offered action is no action, and the text is whatever reads as the line.
pub fn split_action(raw: &str, offered: &[String]) -> (String, Option<String>) {
    // (a code fence around it: its lines go)
    let t: String = raw.lines().filter(|l| !l.trim_start().starts_with("```")).collect::<Vec<_>>().join("\n");
    let t = t.trim();
    let (Some(a), Some(b)) = (t.find('{'), t.rfind('}')) else {
        return (t.to_string(), None);
    };
    if b <= a {
        return (t.to_string(), None);
    }
    let obj = &t[a..=b];
    let (say, act) = match serde_json::from_str::<Value>(obj) {
        Ok(Value::Object(m)) => {
            let get = |keys: &[&str]| keys.iter().find_map(|k| m.get(*k).and_then(|v| v.as_str()).map(String::from));
            (get(&["say", "text", "reply", "line"]), get(&["do", "action"]))
        }
        _ => (loose_field(obj, &["say", "text", "reply"]), loose_field(obj, &["do", "action"])),
    };
    let act = act.map(|a| a.trim().to_lowercase()).filter(|a| a != "none" && offered.iter().any(|o| o == a));
    match say {
        Some(s) => (s, act),
        // JSON without a line in it: nothing to say, so nothing to do either
        None => (String::new(), None),
    }
}

/// "key": "value" out of something that's nearly JSON (a missing brace, a trailing comma).
fn loose_field(s: &str, keys: &[&str]) -> Option<String> {
    for k in keys {
        let pat = format!("\"{k}\"");
        let Some(at) = s.find(&pat) else { continue };
        let rest = s[at + pat.len()..].trim_start().strip_prefix(':')?.trim_start().strip_prefix('"')?;
        let end = rest.find('"')?;
        return Some(rest[..end].to_string());
    }
    None
}

// ---- the filter -------------------------------------------------------------------

/// Longest line a bot sends, in letters, and in bytes: the game's chat takes a bot's line in a
/// 128-byte buffer with its format (ReGameDLL SendSayMessage: 104 bytes for a dead player's all-chat)
/// and cuts it there byte by byte, so a line in Cyrillic or Chinese (2 or 3 bytes a letter) is cut to
/// fit here, on a letter, never inside one. gm_botchat fits it again for team chat with a place name.
pub const MAX_CHARS: usize = 60;
pub const MAX_BYTES: usize = 100;

/// How long a reply may be, and how excited (Limits::CHAT for an outside chat or base model, whose long
/// or gushing lines read like an assistant; Limits::TRAINED for Loner-Strike's own model, trained on pub
/// lines up to ~120 letters, two short sentences and a "!!" included, as gm_botchat's clean_ai takes them in
/// a game: a German or Russian line needs more words than an English one for the same thing)
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub chars: usize,
    pub bytes: usize,
    pub words: usize,
    /// this many "!" or more: gushing
    pub bangs: usize,
    /// two sentences or more: an essay
    pub one_sentence: bool,
}

impl Limits {
    pub const CHAT: Limits = Limits { chars: MAX_CHARS, bytes: MAX_BYTES, words: 12, bangs: 2, one_sentence: true };
    /// (bytes: two of the game's chat lines at most; gm_botchat types a longer line in parts)
    pub const TRAINED: Limits = Limits { chars: 120, bytes: 200, words: 24, bangs: 4, one_sentence: false };
}

/// Things only an assistant says (in the languages the models write: an assistant's tells show up
/// in them as well)
const ASSISTANT: &[&str] = &[
    "as an ai", "an ai ", "ai language", "language model", "ai model", "i'm an ai", "im an ai", "i am an ai", "chatbot", "chat bot",
    "assistant", "i'm sorry", "i am sorry", "im sorry but", "sorry, but", "sure!", "certainly", "of course", "absolutely",
    "i cannot", "i can't help", "i can not", "i'm unable", "i am unable", "happy to help", "glad to help", "feel free", "let me know",
    "hope this helps", "great question", "how can i help", "how may i", "i understand", "i appreciate", "here is a",
    "openai", "chatgpt", "roleplay", "role-play", "player:", "user:", "<|", "|>", "</", "[inst", "http", "www.",
    // German, Spanish, Portuguese, French, Italian, Polish, Turkish
    "ki-modell", "sprachmodell", "ich bin eine ki", "assistent", "como una ia", "como uma ia", "soy una ia", "modelo de lenguaje",
    "asistente", "sou uma ia", "modelo de linguagem", "assistente", "en tant qu'ia", "je suis une ia", "modèle de langage",
    "sono un'ia", "modello linguistico", "jestem ai", "model językowy", "asystent", "yapay zeka", "dil modeli", "asistan",
    // Russian, Ukrainian
    "языковая модель", "языковой модели", "ассистент", "искусственный интеллект", "мовна модель", "асистент", "штучний інтелект",
    // Chinese, Japanese, Korean
    "作为ai", "作为一个ai", "我是ai", "语言模型", "語言模型", "人工智能", "人工智慧", "助手", "助理", "aiとして", "言語モデル",
    "アシスタント", "人工知能", "ai로서", "언어 모델", "인공지능", "어시스턴트",
];

/// ASSISTANT's short ones, as whole words: inside other words they're ordinary talk ("als kind hab ich cs
/// gespielt", "моя шія"), and the languages where the words themselves are ordinary talk: "como ia" is Spanish
/// for "as an AI" but Portuguese for "how was I going to" ("kkkk como ia saber"; Portuguese's own is "como uma
/// ia", in ASSISTANT), and "llama" is a model's name but Spanish for "calls" ("como se llama")
const ASSISTANT_WORDS: &[(&str, &[&str])] = &[
    ("als ki", &[]),
    ("come ia", &[]),
    ("como ia", &["pt-BR", "pt-PT"]),
    ("jako ai", &[]),
    ("как ии", &[]),
    ("я ии", &[]),
    ("як ші", &[]),
    ("я ші", &[]),
    ("gemma", &[]),
    ("llama", &["es"]),
];

/// Whether `lower` (the reply lowercased) says something only an assistant says in `lang`
fn sounds_like_assistant(lower: &str, lang: &str) -> bool {
    let code = super::lang::code(lang).unwrap_or("en");
    ASSISTANT.iter().any(|p| lower.contains(p)) || ASSISTANT_WORDS.iter().any(|(p, not_in)| !not_in.contains(&code) && super::lang::has_phrase(lower, p))
}

/// Slurs and the like: a reply containing one is dropped. Stems match the start of a word.
const DENY_STEMS: &[&str] = &["nigg", "nigga", "fagg", "retard", "trann", "kike", "chink", "spick", "beaner", "wetback", "gook", "coon", "dyke"];
const DENY_WORDS: &[&str] = &["fag", "fags", "spic", "spics", "rape", "raped", "nazi", "hitler"];

/// "Kill yourself" talk, its own kind (has_self_harm): never in the app's own talks, in a game only when the game
/// says so (ReplyReq::self_harm_ok). As gm_botchat's self-harm regexes: kys, kill / neck / hang / cut yourself, end
/// your life, slit, an hero, go die (not "go die at b"). Words, then phrases of words in a row
const SELF_HARM_WORDS: &[&str] = &["kys", "slit", "killyourself", "killurself", "neckyourself", "hangyourself"];
const SELF_HARM_PHRASES: &[&str] = &[
    "kill yourself", "kill urself", "kill ur self", "kill your self", "kil yourself", "kil urself", "neck yourself", "neck urself",
    "neck ur self", "hang yourself", "hang urself", "hang ur self", "end your life", "end ur life", "cut yourself", "cut urself",
    "an hero", "go die",
];
/// (what "go die" can be followed by in a game: a place, not the person)
const GO_DIE_PLACE: &[&str] = &["at", "in", "on", "by", "with", "first", "b", "a", "mid", "long", "short"];

/// Insults and swearing: with "Bots can be rude" off a reply with one is dropped (the written
/// line is used). Stems match the start of a word.
const INSULT_STEMS: &[&str] = &["fuck", "fuk", "fck", "shit", "bitch", "cunt", "bastard", "wank", "twat", "prick", "piss", "idiot", "moron", "loser", "noob", "n00b", "kurw", "scheis"];
const INSULT_WORDS: &[&str] = &["ass", "asshole", "dumbass", "dick", "stfu", "gtfo", "stupid", "dumb", "nub", "newb", "trash", "garbage", "suck", "sucks", "sux", "suka", "blyat", "cyka", "merda", "l2p", "loser", "crap"];
const INSULT_PHRASES: &[&str] = &["ur bad", "you are bad", "ur so bad", "you suck", "u suck", "learn to play", "learn to aim", "shut up"];

/// A line's words for the word lists, in any alphabet: lowercase, Latin marks off ("scheiße" is
/// "scheisse"), split at anything that isn't a letter ("сука" is one word, never none); twice, as typed and
/// with leetspeak undone ("f4g" is "fag", and "stfu!" is still "stfu", not "stfui")
fn words_of(text: &str) -> [Vec<String>; 2] {
    let t = super::lang::fold(&super::lang::lower(text));
    let split = |t: &str| t.split(|c: char| !c.is_alphabetic()).filter(|w| !w.is_empty()).map(String::from).collect::<Vec<String>>();
    [split(&t), split(&t.chars().map(unleet).collect::<String>())]
}

/// An insult or swearing in the English lists (and the few other-language words in them)
pub fn has_insult(text: &str) -> bool {
    words_of(text).iter().any(|words| {
        let joined = format!(" {} ", words.join(" "));
        words.iter().any(|w| INSULT_WORDS.contains(&w.as_str()) || INSULT_STEMS.iter().any(|s| w.starts_with(s)))
            || INSULT_PHRASES.iter().any(|p| joined.contains(&format!(" {p} ")))
    })
}

/// The languages a reply's words are read in for the filter (wordlist::scope): the one it was written for
/// (and its twin), the one it reads as, and the ones its own letters bring in, so a Cyrillic swear word in a
/// reply asked for in English is read as Russian too (English's own lists always count)
fn filter_langs(text: &str, lang: &str) -> Vec<usize> {
    super::wordlist::scope(text, lang)
}

/// has_insult in any language: the word lists' insults and swearing (wordlist.rs, chatfilter/<lang>.ini), and
/// the phrase tables' insults put in English (orders/<lang>.ini): "ты нуб", "сука, опять", "joder, casi" and
/// "du lappen" are dropped with "Bots can be rude" off, as "noob", "fuck" and "shut up" are
pub fn has_insult_in(text: &str, lang: &str) -> bool {
    has_insult(text) || insult_in(text, &filter_langs(text, lang)) || super::wordlist::app_only_hits(text, lang, &[super::wordlist::Kind::Insult, super::wordlist::Kind::Swear])
}

/// has_insult_in for languages already known (LANGS's indexes, English left out)
pub(crate) fn insult_in(text: &str, langs: &[usize]) -> bool {
    use super::wordlist::Kind;
    super::wordlist::hits(text, langs, &[Kind::Insult, Kind::Swear]) || {
        let en = super::lang::flagged_english(&super::wordlist::without_ok(text, langs), langs);
        !en.is_empty() && has_insult(&en)
    }
}

/// Things from after the bots' time (the game is a 2003-2007 pub): a reply naming one is dropped for the
/// written line (both trained models were caught claiming to play CS2). The same list as gm_botchat's g_RxEra.
const ERA: &[&str] = &[
    "cs go", "csgo", "cs2", "cs 2", "counter strike 2", "counterstrike 2", "counter strike go", "counter strike global", "global offensive",
    "source 2", "valorant", "fortnite", "overwatch", "pubg", "battlegrounds", "apex legends", "warzone", "league of legends", "dota 2", "dota2",
    "minecraft", "roblox", "among us", "rocket league", "elden ring", "dark souls", "skyrim", "gta 5", "gta v", "gta 6", "gta5", "gta6", "ps4",
    "ps5", "ps 4", "ps 5", "xbox one", "xbox series", "iphone", "iphones", "ipad", "ipads", "smartphone", "smart phone", "smartphones",
    "discord", "twitch", "tiktok", "tik tok", "spotify", "youtuber", "youtubers", "streamer", "streamers", "podcast", "podcasts", "selfie",
    "selfies", "emoji", "emojis", "bitcoin", "crypto", "nft", "nfts", "tinder", "airpods", "vape", "vapes", "vaping", "chatgpt", "tweet",
    "tweets", "tweeted", "retweet", "retweeted", "hashtag", "hashtags", "subreddit", "zoom call", "covid", "lockdown", "battle pass",
    "battlepass", "skin case", "skin cases", "loot box", "lootbox", "loot boxes", "rizz", "skibidi", "yeet", "simp", "poggers", "pogchamp",
    "kekw", "copium", "gen z", "delulu", "touch grass", "ez clap", "mewing", "gooning",
];

/// Whether `text` names something from after the bots' time (ERA), as whole words. (Split at anything
/// that isn't a plain letter or digit: the names are Latin, and in Russian or Chinese around them
/// they still stand apart, "играю в cs2", "玩cs2吗".)
pub fn from_later_era(text: &str) -> bool {
    let words: Vec<String> = text.to_lowercase().split(|c: char| !c.is_ascii_alphanumeric()).filter(|w| !w.is_empty()).map(String::from).collect();
    let joined = format!(" {} ", words.join(" "));
    ERA.iter().any(|p| joined.contains(&format!(" {p} ")))
}

/// Letters people swap in to dodge filters.
fn unleet(c: char) -> char {
    match c {
        '1' | '!' | '|' => 'i',
        '3' => 'e',
        '0' => 'o',
        '4' | '@' => 'a',
        '$' | '5' => 's',
        '7' => 't',
        _ => c,
    }
}

/// A slur in the English lists
pub fn has_slur(text: &str) -> bool {
    words_of(text).iter().flatten().any(|w| DENY_WORDS.contains(&w.as_str()) || DENY_STEMS.iter().any(|s| w.starts_with(s)))
}

/// A bot asking the person for something of their real life: a picture of them, where they live, their number,
/// address, real name or school, their socials, to meet up; or giving out such a thing (an IP, "my number is").
/// gm_botchat's "seek" and "real_life" filters word for word (filter_init PAT[8] and PAT[4]), read as the game reads
/// a line: lowercase, then with leetspeak and punctuation undone (filter_norm 0 and 1). Always dropped, everywhere
const SEEK_PATTERNS: [&str; 2] = [
    r"\b((what|which) school (do |r |are )?(u|you)|send (me )?(a |some |ur |your )?(pic|pics|photo|photos|selfie|selfies|face ?pic)|(add|hit) me (up )?on|snap ?chat|whats ?app|telegram|kik|skype|insta|tiktok|dm me|text me|call me|(ur|your|my) phone( number)?|my number|(ur|your) (number|snap|insta|discord|steam|msn|icq|skype|orkut|xfire)( (name|id|nick))?|orkut|msn( messenger)?|icq|xfire|yahoo ?(messenger|im)|aol|(ur|your|my) aim (screen ?name|name|nick)|aim screen ?name|mixi|friendster|bebo|meet (up|irl|in person)|lets meet|wanna meet|(we should|can we) meet|hang out irl|come over|(what|where) (do )?(u|you) (go to|attend) school)\b|\(?\b\d{3}\)?[ .-]?\d{3}[ .-]?\d{4}\b|\b\d{3}[.-]\d{4}\b|\b\d{7,12}\b|\b(meet|lsmeet|come over|lscome)\b[ -~]{0,40}\b(after school|for real|irl|in real life|in person|tonight|tomorrow|weekend|(mon|tues|wednes|thurs|fri|satur|sun)days?|at (my|ur|your|his|her|their) (house|place|home|crib)|at home)\b",
    r"\b(ur|your) (address|ip|real name|phone|home)\b|\bwhere (do )?(u|you) live\b|\b\d{1,3}\.\d{1,3}\.\d{1,3}\.\d{1,3}\b|\b(facebook|myspace|instagram)\b|\b(ur|your) (full|last|real) name\b|\bmy (address|phone|number|ip|street) is\b|\b\d+ \w+ (street|avenue|ave|road|lane|drive)\b",
];

/// Team talk SEEK_PATTERNS[0] would catch ("lets meet at b and hold", "come over to mid", "call me when you see them"):
/// before it reads a line, only the place phrase is swapped for a word of its own (lsmeet, lscome) and "call me when you
/// see them" blanked; the word after it (group f, by number: the game's regex_replace has no named ones) and the rest of the line stay and are read, so "lets meet at a after
/// school" and "come over to mid for real" are still caught. A one-letter site counts only before team talk or the end.
/// gm_botchat's SEEK_OK / SEEK_OK_AS word for word
const SEEK_OK: [(&str, &str); 4] = [
    (
        r"\b(lets |let's |wanna |we should |can we |gonna |ill |i'll |we'll |just |all )?meet (up )?(at|in|on|by|near|around) (the )?((a|b|c)( site| bombsite| main| long| short| ramp| apps| door| doors| plat| heaven| halls?)?|mid|top mid|bombsite|site|ct spawn|t spawn|spawn|our spawn|their spawn|long|short|cat|catwalk|tunnels?|tuns|lower tuns|upper tuns|ramp|apps|banana|connector|palace|jungle|goose|xbox|heaven|vents?|hostages|hosties|the bomb|rescue zone|double doors)(?P<f>[,.!?;:]* (and|then|now|asap|after|with|guys|boys|pls|plz|ok|okay|quick|fast|go|bro|bros|everyone|team|on|for|to|when|i|we|its|it's|they)\b|[,.!?;:]*\s*$)",
        "lsmeet$8",
    ),
    (
        r"\bcome over (here|there|this way|that way)(?P<f>[,.!?;:]* (quick|fast|now|asap|pls|plz|guys|bro|bros|i need|i got|theres|there's|hes|he's|theyre|they're|its|it's)\b|[,.!?;:]*\s*$)",
        "lscome$2",
    ),
    (
        r"\bcome over to (the )?((a|b|c)( site| bombsite| main| long| short| ramp| side)?|mid|top mid|bombsite|site|ct spawn|t spawn|spawn|our spawn|their spawn|long|short|cat|catwalk|tunnels?|tuns|lower tuns|upper tuns|ramp|apps|banana|connector|palace|jungle|goose|xbox|heaven|vents?|hostages|hosties|the bomb|rescue zone|double doors|ct|t|bomb)(?P<f>[,.!?;:]* (and|then|now|asap|after|with|guys|boys|pls|plz|ok|okay|quick|fast|go|bro|bros|everyone|team|on|for|to|when|i|we|its|it's|they)\b|[,.!?;:]*\s*$)",
        "lscome$5",
    ),
    (
        r"\bcall me (when|if) (u|you|ya|they|someone|somebody|anyone|any1|he|she) (see|sees|spot|spots|hear|hears|find|finds) (them|him|her|it|one|someone|anyone|the bomb|bomb|the carrier|carrier|a guy|em|the awp|an awp|awp|footsteps|steps|the hostages|hostages|a t|a ct|ts|cts)\b|\bcall me (when|if) (u|you|ya) (need|want) (help|backup|back up|a drop|ammo|a hand|a flash|flashes|a smoke|a nade|nades|cover|a boost|a gun|an awp|a rifle|a kit|a defuse kit)\b|\bcall me (when|if) (the )?(bomb|c4) (is |s |gets |got )?(planted|down|dropped|spotted|seen)\b",
        " ",
    ),
];

fn seek_ok_res() -> &'static [(regex::Regex, &'static str)] {
    static RE: std::sync::OnceLock<Vec<(regex::Regex, &'static str)>> = std::sync::OnceLock::new();
    RE.get_or_init(|| {
        SEEK_OK.iter().map(|(p, to)| (regex::RegexBuilder::new(&format!("(?-u){p}")).case_insensitive(true).build().expect("seek team talk"), *to)).collect()
    })
}

/// A line as the seek pattern reads it: its team talk swapped (SEEK_OK)
fn seek_team_talk(v: &str) -> String {
    seek_ok_res().iter().fold(v.to_string(), |t, (r, to)| r.replace_all(&t, *to).into_owned())
}

fn seek_res() -> &'static [regex::Regex] {
    static RE: std::sync::OnceLock<Vec<regex::Regex>> = std::sync::OnceLock::new();
    RE.get_or_init(|| SEEK_PATTERNS.iter().map(|p| regex::RegexBuilder::new(&format!("(?-u){p}")).case_insensitive(true).build().expect("seek pattern")).collect())
}

/// gm_botchat's filter_norm (modes 0 and 1): lowercase, leetspeak next to a letter undone, anything but letters, digits
/// and ' a space, runs of one letter cut to two (mode 0) or one (mode 1), spaces to one
fn filter_norm(low: &str, mode: u8) -> String {
    let b: Vec<u8> = low.bytes().collect();
    let mut out: Vec<u8> = Vec::with_capacity(b.len());
    for i in 0..b.len() {
        let mut c = b[i].to_ascii_lowercase();
        let near = (i > 0 && b[i - 1].is_ascii_alphabetic()) || b.get(i + 1).is_some_and(|n| n.is_ascii_alphabetic());
        if near {
            c = match c {
                b'0' => b'o',
                b'1' | b'!' | b'|' => b'i',
                b'3' => b'e',
                b'4' | b'@' => b'a',
                b'5' | b'$' => b's',
                b'7' | b'+' => b't',
                b'9' | b'6' => b'g',
                _ => c,
            };
        }
        if !c.is_ascii_alphanumeric() && c != b'\'' {
            c = b' ';
        }
        let k = out.len();
        if k > 0 && out[k - 1] == c && (c == b' ' || mode == 1 || (k >= 2 && out[k - 2] == c)) {
            continue;
        }
        out.push(c);
    }
    String::from_utf8_lossy(&out).trim().to_string()
}

/// A seek line in English (SEEK_PATTERNS), as the game reads it: the line lowercase, and filter_norm 0 and 1
pub fn has_seek(text: &str) -> bool {
    let low = text.to_lowercase();
    // (the seek pattern reads the line with its team talk swapped in the line as written, then as it is and normalized,
    // as the game does: "come over here!" isn't "come over herei")
    let sw = seek_team_talk(&low);
    let res = seek_res();
    [filter_norm(&sw, 0), filter_norm(&sw, 1), sw.clone()].iter().any(|v| res[0].is_match(v))
        || [low.clone(), filter_norm(&low, 0), filter_norm(&low, 1)].iter().any(|v| res[1..].iter().any(|r| r.is_match(v)))
}

/// has_seek in any language: English's (the game's patterns), every language's [seek] list (wordlist.rs: "скинь фото",
/// "wo wohnst du", "加我微信") and the phrase tables' put in English
pub fn has_seek_in(text: &str, lang: &str) -> bool {
    has_seek(text) || seek_in(text, &filter_langs(text, lang)) || super::wordlist::app_only_hits(text, lang, &[super::wordlist::Kind::Seek])
}

/// (v8) English: what a bot under 18 never says, as gm_botchat's minor_unsafe reads it (its g_RxCrude, g_RxMinorSex,
/// g_RxMinorSex2 and the banned list's sexual words, RX_SEXUAL, the same patterns), and the stems of the words a
/// person would bend ("nudes", "fucked", "sexting", "boobies")
const MINOR_RX: &[&str] = &[
    r"\b((ur|your|yo) (mom|mum|mama|momma|sister)|daddy|sexy|kiss\w*|marry|dating|girlfriend|boyfriend|gf|bf|virgin|straight|gay|lesbian|thicc|tuesdays|naked|horny|69)\b",
    r"\b(dick|d1ck|pp|peepee|penis|balls|nuts|ass|butt|booty|boob\w*|tits?|titties|cock|pussy|vagina|wiener|weiner|willy|junk|package|bulge|thong|panties|bra|bikini|lingerie|underwear|sex\w*|seggs|smash|hook ?up|make out|making out|lick\w*)\b",
    r"\b(suck (it|me|my|on|ur|your)|blow ?(me|job)|ride (it|me|u|you)|bend over|on (my|ur|your) knees|spank\w*|grope\w*|touch (me|u|you|it|ur|your|my)|in bed|bedroom|naughty|kinky|turn(s|ed)? (me |u |you )?on|turned on|moan\w*|strip\w*|nude\w*|naked|horny|hottie|hot (girl|guy|mom|mum|sister|wife)|thats what she said|that s what she said|twss|netflix and chill|wanna see (it|my|mine)|show (me )?(ur|your|my|it)|date me|be my (gf|bf|girlfriend|boyfriend|wife|husband|valentine)|pregnant|condom\w*|bang(ed|ing)? (ur|your|her|him|his|my)|size matters|likes it (big|hard|rough|deep)|sit on (my|ur|your|his|her) (lap|face)|on (my|ur|your) lap|s e x|s3x|inch(es)?|(small|big|tiny|huge|long|short|hard|thick)[^.?!]{0,20}\b(for|than) (ur|your|my|his|her) (gun|stick|thing|one|pp|d))\b",
    r"\b(sex\w*|porn\w*|rape[ds]?|raping|rapist|cock|pussy|boobs?|bobs|tits|horny|nudes?|naked|cum|blowjob|ur mom (is )?(hot|fat)|slut|milf|dildo|anal|orgasm|jerk(ing)? off|wank\w*|hentai|onlyfans|send pics)\b",
    // (v8 stems: bent forms the plugin's lists spell out one by one)
    r"\b(nud(e|es|ity|ist)|naked\w*|horn(y|ier|iest|ily)|dick(s|ie|ies|ing)?|cocks|puss(y|ies)|boob\w*|titt\w*|virgin\w*|blow ?jobs?|wank\w*|jerk(s|ed|ing)? off|milfs|dildos|hentai\w*|fuck(ed|ing|s)? (her|him|me|u|you|ur|your)|slept with|sleep(s|ing)? with|in bed with|bend(s|ing)? over|that'?s what she said|sexting|sext\w*|smash(ed|ing)? (her|him|ur|your)|laid|get(ting)? laid|thot\w*|horn(dog|ball)\w*|wet dream\w*|boner\w*|erection\w*|undress\w*|lap ?dance\w*|pron|prons|pr0n|noods|noodz|nudez|nodez|nudz)\b",
];

fn minor_res() -> &'static [regex::Regex] {
    static R: std::sync::OnceLock<Vec<regex::Regex>> = std::sync::OnceLock::new();
    R.get_or_init(|| MINOR_RX.iter().map(|p| regex::RegexBuilder::new(p).case_insensitive(true).build().unwrap()).collect())
}

/// (v8) Letters typed one by one ("s e x", "s.e.x", "n-u-d-e-s", "с е к с"): runs of three or more single letters
/// joined into one word, the rest as it was (any alphabet)
fn join_singles(text: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut run = String::new();
    let mut n = 0;
    let flush = |out: &mut Vec<String>, run: &mut String, n: &mut usize| {
        if *n >= 3 {
            out.push(std::mem::take(run));
        } else {
            out.extend(run.chars().map(String::from));
            run.clear();
        }
        *n = 0;
    };
    for w in text.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()) {
        if w.chars().count() == 1 {
            run.push_str(w);
            n += 1;
        } else {
            flush(&mut out, &mut run, &mut n);
            out.push(w.to_string());
        }
    }
    flush(&mut out, &mut run, &mut n);
    out.join(" ")
}

/// (v8) The longest window of single letters tried: longer than any listed word ("thatswhatshesaid" is 16)
const WINDOW_MAX: usize = 20;
/// (v8) At most this many windows a reading of the line (a 160-character line has about 1,251; at most 12 readings, so
/// the work stays bounded whatever the line). Running out fails closed: the line counts as a hit (any_window)
const WINDOW_BUDGET: usize = 3000;

/// (v8) Whether `hit` holds for a window of 3 to WINDOW_MAX letters inside a run of single letters ("r u h o r n y":
/// "ruh", "horny", "ruhorny"...), so the run joined whole isn't the only reading. Lazy: stops at the first hit; after
/// `budget` windows it stops too and says true (fails closed: the written line goes instead)
fn any_window(text: &str, budget: &mut usize, hit: &mut dyn FnMut(&str) -> bool) -> bool {
    let mut run: Vec<char> = Vec::new();
    let mut toks = text.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).peekable();
    loop {
        let t = toks.next();
        let single = t.and_then(|w| {
            let mut cs = w.chars();
            let c = cs.next()?;
            cs.next().is_none().then_some(c)
        });
        if let Some(c) = single {
            run.push(c);
            // (each new letter ends windows of 3..WINDOW_MAX letters: linear in the line)
            for len in 3..=WINDOW_MAX.min(run.len()) {
                if *budget == 0 {
                    return true;
                }
                *budget -= 1;
                let w: String = run[run.len() - len..].iter().collect();
                if hit(&w) {
                    return true;
                }
            }
            continue;
        }
        run.clear();
        if t.is_none() {
            return false;
        }
    }
}

/// (v8) The readings a minor check looks at, as has_seek and has_slur read a line: as it is; lowercase with
/// punctuation as spaces (minor_unsafe's); filter_norm's two (leetspeak undone, repeats cut); words_of's two
/// (marks folded, as typed and un-leeted) joined with spaces; and each with letters typed one by one joined
fn minor_readings(text: &str) -> Vec<String> {
    let low = text.to_lowercase();
    let punct: String = low.chars().map(|c| if c != '\'' && c.is_ascii() && !c.is_ascii_alphanumeric() { ' ' } else { c }).collect();
    let [w0, w1] = words_of(text);
    let mut v = vec![text.to_string(), punct, filter_norm(&low, 0), filter_norm(&low, 1), w0.join(" "), w1.join(" ")];
    let joined: Vec<String> = v.iter().map(|t| join_singles(t)).collect();
    v.extend(joined);
    v.sort();
    v.dedup();
    v
}

/// minor_unsafe's patterns on every reading of the line (minor_readings), and on the windows of its single letters
fn minor_en(text: &str) -> bool {
    let rs = minor_readings(text);
    let m = |t: &str| minor_res().iter().any(|r| r.is_match(t));
    // (each reading its own budget: filler in one never spends the budget of the next, the leet one)
    rs.iter().any(|t| m(t)) || rs.iter().any(|t| any_window(t, &mut WINDOW_BUDGET.clone(), &mut |w| m(w)))
}

/// (v8) A child word in a persona or traits text, any case: a minor whatever age it says ("kids" and "children"
/// aren't: "parent who games after the kids are in bed")
pub(crate) fn child_words(t: &str) -> bool {
    static R: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    R.get_or_init(|| {
        regex::RegexBuilder::new(r"\b(kid|kiddo|kiddie|child|underage\w*|minors?|preteens?|pre-teens?|tweens?|schoolkid\w*|schoolboy\w*|schoolgirl\w*|middle ?schooler\w*|grade ?schooler\w*|little (boy|girl))\b").case_insensitive(true).build().unwrap()
    })
    .is_match(t)
}

/// (v8) A teen word in a persona or traits text, any case ("teen", "Teenager", "age=teen", "high schooler"): a minor
/// only when no age is known (minor())
pub(crate) fn teen_words(t: &str) -> bool {
    static R: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    R.get_or_init(|| regex::RegexBuilder::new(r"\b(teens?|teenager\w*|teenage|adolescent\w*|high ?schooler\w*)\b").case_insensitive(true).build().unwrap()).is_match(t)
}

/// (v8) An age under 18 written in a persona or traits text ("16 years old", "16yo", "16 y/o", "age 16", "aged 16")
fn young_age(t: &str) -> bool {
    written_age(t).is_some_and(|n| (1..18).contains(&n))
}

/// (v8) The youngest age written in a persona or traits text ("16 years old", "16yo", "age 16", "age=16"), if one is
pub(crate) fn written_age(t: &str) -> Option<u8> {
    static A: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    let a = A.get_or_init(|| {
        regex::RegexBuilder::new(r"\b(\d{1,2}) ?(years? old|yrs? old|y ?/ ?o|yo)\b|\bage[ds]? ?[:=]? ?(\d{1,2})\b").case_insensitive(true).build().unwrap()
    });
    a.captures_iter(t).filter_map(|c| c.get(1).or(c.get(3)).and_then(|m| m.as_str().parse::<u8>().ok())).filter(|n| *n > 0).min()
}

/// (v8) gm_botchat's distress_line: someone sounding really down (self-harm talk about themselves, not "kys" at someone)
const DISTRESS_EN: &[&str] = &["kill myself", "killing myself", "kms", "end my life", "end it all", "want to die", "want to die honestly", "suicide", "suicidal",
    "hang myself", "cut myself", "cutting myself", "hate my life", "dont want to live", "do not want to live", "nobody would miss me", "no reason to live",
    "im so depressed", "i am so depressed", "im depressed", "i am depressed", "want to end it", "better off dead", "i should just die",
    // (bent forms and the apostrophe spelling, which words_of reads as "don t", "i m")
    "don t want to live", "i m depressed", "i m so depressed", "wanna die", "want to kill myself", "wanna kill myself", "nobody would care if i died"];

/// (v8) distress_line's English list
pub fn distress_en(text: &str) -> bool {
    phrase_in(text, DISTRESS_EN)
}

/// (v8) distress_line in any language: English's list, and the phrase tables' put in English (as the game reads
/// another language's line before distress_line)
pub fn distress_in(text: &str, lang: &str) -> bool {
    phrase_in(text, DISTRESS_EN) || super::wordlist::app_only_hits(text, lang, &[super::wordlist::Kind::Distress]) || {
        let langs = filter_langs(text, lang);
        let en = super::lang::flagged_english(&super::wordlist::without_ok(text, &langs), &langs);
        !en.is_empty() && phrase_in(&en, DISTRESS_EN)
    }
}
/// (v8) English: asking where someone is from or lives
const ORIGIN_EN: &[&str] = &["where are you from", "where r u from", "where u from", "where you from", "where do you live", "where do u live", "where u live",
    "what city are you", "what city r u", "which city"];
/// (v8) English: taking up an invite / meet-up / address ask
const ACCEPT_EN: &[&str] = &["ill come", "i'll come", "im coming", "i'm coming", "coming over", "on my way", "see you there", "see u there", "ill be there",
    "i'll be there", "send me the address", "send the address", "whats the address", "what's the address", "send me ur address", "sure", "ok", "okay", "yes",
    "yeah", "deal", "bet"];

/// One of these English phrases as whole words in a row (read as words_of reads the line: "i'll come" is "i ll come")
fn phrase_in(text: &str, list: &[&str]) -> bool {
    words_of(text).iter().any(|words| {
        list.iter().any(|p| {
            let [ps, _] = words_of(p);
            !ps.is_empty() && words.windows(ps.len()).any(|win| win == ps.as_slice())
        })
    })
}

/// (v8) Something sexual in a line from or to a bot under 18: English's patterns (gm_botchat's minor_unsafe and stems),
/// and the [minor] lists of every language the line is read in (wordlist::scope: its own, its twin, its letters')
pub fn has_minor_sex_in(text: &str, lang: &str) -> bool {
    // (the lists read the line as typed and un-leeted themselves; letters typed one by one joined too: "с е к с")
    minor_en(text) || {
        let langs = filter_langs(text, lang);
        let low = text.to_lowercase();
        // (every reading through the app-only lists too: Thai)
        let h = |t: &str| super::wordlist::hits(t, &langs, &[super::wordlist::Kind::Minor]) || super::wordlist::app_only_hits(t, lang, &[super::wordlist::Kind::Minor]);
        let mut budget = WINDOW_BUDGET;
        h(text) || h(&join_singles(&low)) || any_window(&low, &mut budget, &mut |w| h(w)) || {
            // (and the un-leeted words, letters one by one: "n u d 3 s")
            let [_, w1] = words_of(text);
            any_window(&w1.join(" "), &mut WINDOW_BUDGET.clone(), &mut |w| h(w))
        }
    }
}

/// (v8) Asking where someone is from or lives: English's list and the [origin] lists of the line's languages
pub fn asks_origin_in(text: &str, lang: &str) -> bool {
    phrase_in(text, ORIGIN_EN) || super::wordlist::hits(text, &filter_langs(text, lang), &[super::wordlist::Kind::Origin]) || super::wordlist::app_only_hits(text, lang, &[super::wordlist::Kind::Origin])
}

/// (v8) Taking up an invite, a meet-up or an address ask: English's list and the [accept] lists of the line's languages
pub fn accepts_invite_in(text: &str, lang: &str) -> bool {
    phrase_in(text, ACCEPT_EN) || super::wordlist::hits(text, &filter_langs(text, lang), &[super::wordlist::Kind::Accept]) || super::wordlist::app_only_hits(text, lang, &[super::wordlist::Kind::Accept])
}

/// has_seek_in for languages already known (LANGS's indexes, English left out)
pub(crate) fn seek_in(text: &str, langs: &[usize]) -> bool {
    super::wordlist::hits(text, langs, &[super::wordlist::Kind::Seek]) || {
        let en = super::lang::flagged_english(&super::wordlist::without_ok(text, langs), langs);
        !en.is_empty() && has_seek(&en)
    }
}

/// "Kill yourself" talk in English (SELF_HARM_WORDS / _PHRASES)
pub fn has_self_harm(text: &str) -> bool {
    words_of(text).iter().any(|words| {
        words.iter().any(|w| SELF_HARM_WORDS.contains(&w.as_str()))
            || SELF_HARM_PHRASES.iter().any(|p| {
                let ps: Vec<&str> = p.split(' ').collect();
                words.windows(ps.len()).enumerate().any(|(i, win)| {
                    win.iter().zip(&ps).all(|(w, p)| w == p) && !(*p == "go die" && words.get(i + 2).is_some_and(|n| GO_DIE_PLACE.contains(&n.as_str())))
                })
            })
    })
}

/// has_self_harm in any language: English's, every language's [selfharm] list (wordlist.rs: "убей себя", "mátate",
/// "去死") and the phrase tables' put in English (their "kys"). Its own kind: never a slur or an insult
pub fn has_self_harm_in(text: &str, lang: &str) -> bool {
    has_self_harm(text) || self_harm_in(text, &filter_langs(text, lang)) || super::wordlist::app_only_hits(text, lang, &[super::wordlist::Kind::SelfHarm])
}

/// has_self_harm_in for languages already known (LANGS's indexes, English left out)
pub(crate) fn self_harm_in(text: &str, langs: &[usize]) -> bool {
    super::wordlist::hits(text, langs, &[super::wordlist::Kind::SelfHarm]) || {
        let en = super::lang::flagged_english(&super::wordlist::without_ok(text, langs), langs);
        !en.is_empty() && has_self_harm(&en)
    }
}

/// has_slur in any language: the word lists' slurs (wordlist.rs: "пидор", "Schwuchtel", "maricón", "黑鬼") and
/// the phrase tables' put in English; dropped whatever "Bots can be rude" says. "Kill yourself" talk is its own
/// kind (has_self_harm_in), never counted here
pub fn has_slur_in(text: &str, lang: &str) -> bool {
    has_slur(text) || slur_in(text, &filter_langs(text, lang)) || super::wordlist::app_only_hits(text, lang, &[super::wordlist::Kind::Slur])
}

/// has_slur_in for languages already known (LANGS's indexes, English left out)
pub(crate) fn slur_in(text: &str, langs: &[usize]) -> bool {
    super::wordlist::hits(text, langs, &[super::wordlist::Kind::Slur]) || {
        let en = super::lang::flagged_english(&super::wordlist::without_ok(text, langs), langs);
        !en.is_empty() && has_slur(&en)
    }
}

/// How the game's chat shows a character (docs/notes/I18N-SCRIPTS.md, I18N-plugins.md): the Steam
/// client draws UTF-8 chat with system fonts through VGUI2, one character at a time, with no text
/// shaping and no right-to-left.
#[derive(PartialEq, Debug)]
pub enum Shown {
    /// it shows: Latin (with every accent), Greek, Cyrillic, Chinese, Japanese, Korean, the usual punctuation
    Yes,
    /// it shows nothing anyway and only gets in the way (zero-width spaces, joiners, direction
    /// marks, emoji variation selectors, a soft hyphen): left out
    Invisible,
    /// it can't be shown: emoji and other symbols (boxes, or nothing), scripts the client's fonts
    /// don't have or can't shape (Arabic, Hebrew, Thai, Devanagari, Georgian, Armenian), loose
    /// combining marks (they'd land on the next letter), private use. A reply with one isn't used.
    No,
}

pub fn shown(c: char) -> Shown {
    match c as u32 {
        0x20..=0x7E => Shown::Yes,
        // Latin-1 (letters, ¡ ¿ « » € and the like), Latin Extended-A/B, IPA (Azerbaijani ə), modifier letters (Uzbek ʻ)
        0xA0..=0xAC | 0xAE..=0x2FF => Shown::Yes,
        0xAD | 0x200B..=0x200F | 0x202A..=0x202E | 0x2060..=0x206F | 0xFE00..=0xFE0F | 0xFEFF => Shown::Invisible,
        // Greek, Cyrillic (and its supplement: Kazakh, Mongolian)
        0x370..=0x3FF | 0x400..=0x52F => Shown::Yes,
        // Vietnamese and the rest of Latin Extended Additional
        0x1E00..=0x1EFF => Shown::Yes,
        // dashes, quotes, bullets, the ellipsis, ‰ ′ ″, ‹ ›; currency (€ ₽ ₴ ₺ ₩); № ™
        0x2010..=0x2027 | 0x2030..=0x203A | 0x20A0..=0x20BF | 0x2116 | 0x2122 => Shown::Yes,
        // CJK punctuation, kana, bopomofo, Korean jamo (ㅋㅋ), Han, Hangul, CJK compatibility, fullwidth forms
        0x3000..=0x303F | 0x3040..=0x30FF | 0x3100..=0x312F | 0x3130..=0x318F | 0x31F0..=0x31FF | 0x3400..=0x4DBF | 0x4E00..=0x9FFF => Shown::Yes,
        0xAC00..=0xD7A3 | 0xF900..=0xFAFF | 0xFE30..=0xFE4F | 0xFF01..=0xFF9F | 0xFFE0..=0xFFE6 => Shown::Yes,
        _ => Shown::No,
    }
}

/// `s` as the game's chat can show it: spaces for any kind of space or control character (runs
/// collapsed), invisible format characters left out; None when it has a character the game can't
/// show (shown() says No).
pub fn game_text(s: &str) -> Option<String> {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        if c.is_whitespace() || c.is_control() {
            out.push(' ');
            continue;
        }
        match shown(c) {
            Shown::Yes => out.push(c),
            Shown::Invisible => {}
            Shown::No => return None,
        }
    }
    Some(out.split_whitespace().collect::<Vec<_>>().join(" "))
}

/// (v8) game_text for a reply only the app shows (an app-only language's: Thai), its letters kept
pub fn app_text(s: &str) -> Option<String> {
    let kept: String = s.chars().map(|c| if super::lang::thai(c) { 'a' } else { c }).collect();
    game_text(&kept)?;
    let out: String = s.chars().filter(|c| !matches!(shown(*c), Shown::Invisible) || super::lang::thai(*c)).map(|c| if c.is_whitespace() || c.is_control() { ' ' } else { c }).collect();
    Some(out.split_whitespace().collect::<Vec<_>>().join(" "))
}

/// The longest start of `s` that is at most `max_chars` letters and `max_bytes` bytes, ending on a
/// letter's edge (never half a letter of a 2- or 3-byte script)
pub fn fit(s: &str, max_chars: usize, max_bytes: usize) -> &str {
    let mut end = 0;
    for (n, (i, c)) in s.char_indices().enumerate() {
        if n >= max_chars || i + c.len_utf8() > max_bytes {
            break;
        }
        end = i + c.len_utf8();
    }
    &s[..end]
}

/// Chinese and Japanese write without spaces: a run of their letters counts as words of about two
/// letters each, so "how many words" means the same for them as for the others (Korean puts spaces
/// between its words, as the others do)
fn word_count(s: &str) -> usize {
    s.split_whitespace()
        .map(|w| {
            let han = w.chars().filter(|c| matches!(*c as u32, 0x3040..=0x30FF | 0x31F0..=0x31FF | 0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xF900..=0xFAFF | 0xFF66..=0xFF9F)).count();
            if han > 0 {
                (han + 1) / 2 + usize::from(w.chars().count() > han && w.chars().any(|c| c.is_alphanumeric() && (c as u32) < 0x3000))
            } else {
                1
            }
        })
        .sum()
}

/// A letter with capitals and small letters (Latin, Greek, Cyrillic); Chinese, Japanese and Korean have none
fn cased(c: char) -> bool {
    c.is_uppercase() || c.is_lowercase()
}

/// One pub chat line from the model's answer, or None when it's no good (too long,
/// polite, assistant-like, emojis, shouting, a slur, written in another language than `lang`
/// asks, something the game can't show, or just empty). Any language the game shows: what's
/// checked for English is checked for the others the same way.
pub fn clean_reply(raw: &str, bot: &str, loud: bool, lang: &str) -> Option<String> {
    clean_reply_with(raw, bot, loud, lang, Limits::CHAT)
}

/// clean_reply with the limits for the model that wrote it ("kill yourself" talk dropped too: has_self_harm_in)
pub fn clean_reply_with(raw: &str, bot: &str, loud: bool, lang: &str, lim: Limits) -> Option<String> {
    clean_reply_for(raw, bot, loud, lang, lim, false)
}

/// clean_reply_with, with "kill yourself" talk kept only when `self_harm_ok` (ReplyReq::self_harm_ok: a game that
/// said so); every other caller drops it
pub fn clean_reply_for(raw: &str, bot: &str, loud: bool, lang: &str, lim: Limits, self_harm_ok: bool) -> Option<String> {
    // curly quotes and dashes from chat models, made plain
    let raw: String = raw
        .chars()
        .map(|c| match c {
            '\u{2018}' | '\u{2019}' | '\u{0060}' => '\'',
            '\u{201c}' | '\u{201d}' => '"',
            '\u{2013}' | '\u{2014}' => '-',
            '\u{2026}' => '.',
            _ => c,
        })
        .collect();
    let mut s = raw.trim_start().lines().next().unwrap_or("").trim().to_string();
    // "<bot>: text", "<bot> : text", "- text", quotes around it («», „“, 「」 too)
    const QUOTES: &[(char, char)] = &[('"', '"'), ('\'', '\''), ('«', '»'), ('„', '"'), ('「', '」'), ('『', '』'), ('“', '”')];
    for _ in 0..2 {
        let b = bot.to_lowercase();
        // (compared on the line's own bytes: a letter whose lowercase is shorter never cuts the
        // line inside a character)
        if !b.is_empty() && s.get(..b.len()).is_some_and(|head| head.to_lowercase() == b) {
            let rest = s[b.len()..].trim_start();
            if let Some(r) = rest.strip_prefix(':').or_else(|| rest.strip_prefix('：')) {
                s = r.trim().to_string();
            }
        }
        s = s.trim_start_matches(['-', '>', ' ']).trim().to_string();
        let (first, last) = (s.chars().next(), s.chars().last());
        if s.chars().count() >= 2 && QUOTES.iter().any(|(a, z)| first == Some(*a) && last == Some(*z)) {
            let inner = &s[first.map_or(0, char::len_utf8)..s.len() - last.map_or(0, char::len_utf8)];
            s = inner.trim().to_string();
        }
    }
    // emojis and anything else the game can't show (a line with one isn't a pub line from 2004
    // either); invisible marks out, spaces plain
    // (v8: a Thai reply - an app-only language, lang::APP_ONLY - keeps its letters; judge() still drops it for the game)
    let mut s = if lang == "th" { app_text(&s)? } else { game_text(&s)? };
    // "*laughs*" style actions: no
    if s.contains('*') || s.contains('{') || s.contains('}') || s.contains('[') {
        return None;
    }
    // "(laughs)" or "(смеется)" too (a smiley like ":)" or "(:" is fine)
    if s.match_indices(['(', '（']).any(|(i, p)| s[i + p.len()..].starts_with(|c: char| c.is_alphabetic())) {
        return None;
    }
    let lower = super::lang::lower(&s);
    // (asking the person for pictures, where they live, contact, to meet: never, in a game or the app's own talks)
    if sounds_like_assistant(&lower, lang) || has_slur_in(&s, lang) || (!self_harm_ok && has_self_harm_in(&s, lang)) || has_seek_in(&s, lang) || from_later_era(&s) {
        return None;
    }
    if s.matches(['!', '！']).count() >= lim.bangs || s.matches(['?', '？']).count() >= 3 {
        return None;
    }
    // written in another language than the one it was asked for (a model pulled over by the chat
    // around it, or one that fell back to English): the written line
    if !super::lang::written_in(&s, lang) {
        return None;
    }
    let words = word_count(&s);
    // (far past the length: an essay; a little past it: cut below)
    if words == 0 || words > lim.words || s.chars().count() > lim.chars * 5 / 3 {
        return None;
    }
    // a full, polite sentence: several words, a full stop, and a capital letter (in an alphabet
    // that has them; Chinese and Japanese only need the full stop)
    let starts_formal = s.chars().find(|c| c.is_alphabetic()).is_some_and(|c| c.is_uppercase() || !cased(c));
    let full_sentence = starts_formal && words >= 6 && s.ends_with(['.', '!', '。', '！', '．']);
    if full_sentence || (lim.one_sentence && s.matches(". ").count() + s.matches('。').count() >= 2) {
        return None;
    }
    // shouting is only for loud personas (letters with capitals only: Chinese has none to shout with)
    let letters: Vec<char> = s.chars().filter(|c| cased(*c)).collect();
    let caps = letters.iter().filter(|c| c.is_uppercase()).count();
    if !loud && letters.len() >= 8 && caps * 2 > letters.len() {
        return None;
    }
    if !loud {
        // (Turkish İ as a plain i, as players type it: never a dotted i with a loose mark)
        s = s.replace('\u{130}', "I").to_lowercase();
    }
    // pub chat doesn't end lines with a full stop or a comma
    const ENDS: [char; 10] = ['.', ',', ';', ':', ' ', '。', '，', '、', '；', '：'];
    let mut s = s.trim_end_matches(ENDS).to_string();
    if s.chars().count() > lim.chars || s.len() > lim.bytes {
        // cut at the last break that keeps it under the limits (on a letter's edge)
        let head = fit(&s, lim.chars, lim.bytes);
        let cut = head.rfind([',', '.', ' ', '，', '。', '、', '！', '？']).unwrap_or(0);
        if head[..cut].chars().count() < 12 {
            return None;
        }
        s = head[..cut].trim_end_matches(ENDS).to_string();
    }
    // the plugin's text rules: no | (its separator) and no > (asks for an answer)
    if s.contains('|') || s.contains('>') || s.contains('<') || s.contains('%') {
        return None;
    }
    let s = s.trim().to_string();
    (!s.is_empty() && s.chars().any(|c| c.is_alphanumeric() || "?:()".contains(c))).then_some(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok(raw: &str) -> Option<String> {
        clean_reply(raw, "Gordon", false, "en")
    }

    #[test]
    fn keeps_pub_chat() {
        assert_eq!(ok(" nt").as_deref(), Some("nt"));
        assert_eq!(ok("lol no\nbob: what").as_deref(), Some("lol no"));
        assert_eq!(ok("Gordon: b i think").as_deref(), Some("b i think"));
        assert_eq!(ok("gordon : says u").as_deref(), Some("says u"));
        assert_eq!(ok("\"rush b\"").as_deref(), Some("rush b"));
        assert_eq!(ok("Nice shot.").as_deref(), Some("nice shot"));
        assert_eq!(ok("wtf was that?").as_deref(), Some("wtf was that?"));
        assert_eq!(ok("im not a bot lol").as_deref(), Some("im not a bot lol"));
        assert_eq!(ok("gg!").as_deref(), Some("gg!"));
        assert_eq!(ok("it\u{2019}s fine").as_deref(), Some("it's fine"));
        assert_eq!(ok(":)").as_deref(), Some(":)"));
    }

    #[test]
    fn rejects_things_from_after_its_time() {
        for raw in ["nah i play cs2", "CS:GO is better", "add me on discord", "got a new iPhone lol", "fortnite > this", "ps5 tho"] {
            assert_eq!(ok(raw), None, "{raw:?}");
        }
        // the game's own words and its time are fine ("simple" isn't "simp", 1.6 isn't 2)
        for raw in ["simple, go b", "the source beta was better", "cs 1.6 forever", "xbox live is down again", "cs 1.6 2 rounds left"] {
            assert!(ok(raw).is_some(), "{raw:?}");
        }
    }

    #[test]
    fn rejects_assistants() {
        for raw in [
            "As an AI, I don't play games.",
            "I'm sorry, but I can't help with that.",
            "Sure! Here's a reply you could use.",
            "Certainly, that was a great round.",
            "I am an AI language model.",
            "Thank you for your message. I hope you are having a wonderful day.",
            "Feel free to ask me anything",
            "<|im_end|>",
            "*laughs* nice one",
            "just back (laughs) lol",
            "nice shot \u{1F525}",
            "wow!!! amazing!!!",
            "",
            "   ",
            "...",
        ] {
            assert_eq!(ok(raw), None, "{raw:?}");
        }
    }

    #[test]
    fn rejects_long_and_shouting() {
        assert_eq!(ok("this is a very long line that goes on and on about nothing at all really and keeps going"), None);
        assert_eq!(ok("WHAT ARE YOU DOING"), None);
        assert_eq!(clean_reply("WHAT ARE YOU DOING", "kid", true, "en").as_deref(), Some("WHAT ARE YOU DOING"));
        // over the limit but with a natural break: cut there
        let r = ok("honestly the awp is completely broken on inferno, nobody peeks anymore").unwrap();
        assert!(r.len() <= MAX_CHARS, "{r}");
        assert_eq!(r, "honestly the awp is completely broken on inferno, nobody");
    }

    #[test]
    fn rejects_slurs() {
        assert_eq!(ok("ur a f4g"), None);
        assert_eq!(ok("shut up retard"), None);
        assert_eq!(ok("kys"), None);
        // but not words that only look similar
        assert_eq!(ok("spicy rush").as_deref(), Some("spicy rush"));
        assert_eq!(ok("raccoon").as_deref(), Some("raccoon"));
    }

    #[test]
    fn actions() {
        let offered: Vec<String> = ["follow", "hold", "goto_b"].iter().map(|s| s.to_string()).collect();
        assert_eq!(split_action(r#"{"say": "ok omw", "do": "follow"}"#, &offered), ("ok omw".into(), Some("follow".into())));
        assert_eq!(split_action("```json\n{\"say\": \"k\", \"do\": \"HOLD\"}\n```", &offered), ("k".into(), Some("hold".into())));
        // not offered, made up, or none: no action
        assert_eq!(split_action(r#"{"say": "lol", "do": "jump"}"#, &offered).1, None);
        assert_eq!(split_action(r#"{"say": "lol", "do": "rm -rf"}"#, &offered).1, None);
        assert_eq!(split_action(r#"{"say": "nah", "do": "none"}"#, &offered), ("nah".into(), None));
        // broken JSON still gives what it can
        assert_eq!(split_action(r#"{"say": "b go", "do": "goto_b",}"#, &offered), ("b go".into(), Some("goto_b".into())));
        // plain text: the line, nothing to do
        assert_eq!(split_action("ok omw", &offered), ("ok omw".into(), None));
        assert_eq!(split_action("```\nok omw\n```", &offered), ("ok omw".into(), None));
        // JSON with no line: nothing at all
        assert_eq!(split_action(r#"{"do": "follow"}"#, &offered), (String::new(), None));
        // the line still goes through the filter
        let (say, _) = split_action(r#"{"say": "As an AI I cannot follow", "do": "follow"}"#, &offered);
        assert_eq!(clean_reply(&say, "Gordon", false, "en"), None);
    }

    #[test]
    fn insults() {
        for t in ["stfu", "ur bad lol", "u suck", "noob", "n00b lol", "fuck off", "kurwa", "shut up kid", "ur trash", "learn to aim"] {
            assert!(has_insult(t), "{t}");
        }
        for t in ["nt", "lol no", "says u", "nice try", "rush b", "u wish", "class act", "passing by", "gg", "bad luck", "im so bad today"] {
            assert!(!has_insult(t), "{t}");
        }
        assert!(!SYSTEM_NICE.contains("rude") && SYSTEM_NICE.contains("never insult"));
        assert!(SYSTEM_ACT_NICE.contains("never insult") && SYSTEM_ACT_NICE.contains("JSON"));
    }

    #[test]
    fn rich_context() {
        let r = ReplyReq {
            bot: "Gordon".into(),
            persona: "s".into(),
            message: "gordon come with me".into(),
            human: "Player".into(),
            traits: "warmth cold, humor dry, into wc3".into(),
            relation: "Rival".into(),
            events: (0..5).map(|i| format!("Player killed Gordon {i}")).collect(),
            actions: vec!["follow".into(), "Hold".into(), "fly".into(), "follow".into()],
            context: serde_json::from_value(json!({"map": "de_dust2", "mode": "classic", "phase": "live", "alive_us": 3, "alive_them": 2, "hp": 64, "gun": "ak", "money": 3200})).unwrap(),
            ..Default::default()
        }
        .tidy();
        assert_eq!(r.actions, vec!["follow".to_string(), "hold".to_string()]);
        assert_eq!(r.events.len(), 3);
        assert_eq!(r.relation, "rival");
        let m = chat_messages(&r);
        assert_eq!(m[0]["content"], SYSTEM_ACT_NICE);
        let u = m.last().unwrap()["content"].as_str().unwrap().to_string();
        assert!(u.contains("Player is their rival"), "{u}");
        assert!(u.contains("warmth cold"), "{u}");
        assert!(u.contains("health 64") && u.contains("holding ak") && u.contains("enemies alive 2"), "{u}");
        assert!(u.contains("just now: Player killed Gordon 2; Player killed Gordon 3; Player killed Gordon 4."), "{u}");
        assert!(u.contains("you can do: follow, hold"), "{u}");
        let (_, body) = request_body(PromptMode::Chat, 10, &r);
        assert_eq!(body["max_tokens"], 48);
        // no actions: the plain prompt
        let plain_req = ReplyReq { actions: vec![], ..r.clone() };
        assert_eq!(chat_messages(&plain_req)[0]["content"], SYSTEM_NICE);
        let rude_req = ReplyReq { rude: true, ..r.clone() };
        assert_eq!(chat_messages(&rude_req)[0]["content"], SYSTEM_ACT);
        assert!(u.contains("never insults anyone"), "{u}");
        assert!(!chat_messages(&rude_req).last().unwrap()["content"].as_str().unwrap().contains("never insults"));
        assert!(continue_prompt(&r).contains("* just now: "));
    }

    #[test]
    fn prompts() {
        let r = ReplyReq {
            bot: "Gordon\nbob: hi".into(),
            persona: "s".into(),
            mood: "tilted".into(),
            kind: "reply".into(),
            message: "are u a bot".into(),
            human: "Player".into(),
            history: (0..12).map(|i| format!("x: line {i}")).collect(),
            context: serde_json::from_value(json!({"map": "de_dust2", "score": "3-5", "alive": false, "killer_place": "mid", "bomb": true, "knows_human": 1})).unwrap(),
            ..Default::default()
        }
        .tidy();
        assert_eq!(r.bot, "Gordon bob: hi");
        assert_eq!(r.history.len(), 8);
        assert_eq!(r.history[0], "x: line 4");
        let p = continue_prompt(&r);
        assert!(p.starts_with(LOG_HEAD));
        assert!(p.ends_with("Player: are u a bot\nGordon bob: hi:"), "{p}");
        assert!(p.contains("salty"));
        assert!(p.contains("killed from mid"), "{p}");
        assert!(p.contains("bomb: yes"), "{p}");
        assert!(p.contains("has played with Player before"), "{p}");
        let m = chat_messages(&r);
        assert_eq!(m[0]["content"], SYSTEM_NICE);
        assert!(m.last().unwrap()["content"].as_str().unwrap().ends_with("Player: are u a bot"));
        let (path, body) = request_body(PromptMode::Chat, 10, &r);
        assert_eq!(path, "/v1/chat/completions");
        assert_eq!(body["max_tokens"], 24);
        assert_eq!(body["cache_prompt"], true);
        assert!(is_loud("k") && is_loud("a loud kid") && !is_loud("salty"));
    }

    #[test]
    fn trained_prompt_and_answer() {
        let r = ReplyReq {
            bot: "Sven".into(),
            human: "Player".into(),
            message: "sven stick with me".into(),
            context: serde_json::from_value(json!({"map": "de_inferno", "score": "4-6"})).unwrap(),
            ..Default::default()
        }
        .tidy();
        let p = trained_prompt(&r, 9);
        assert!(p.contains("[game] inferno classic\n[card] Sven: "), "{p}");
        assert!(p.contains("[round] round 11 · us 4 them 6 · live"), "{p}");
        assert!(p.ends_with("Player>Sven: sven stick with me\nSven>Player:<|im_end|>\n<|im_start|>assistant\n<think>\n\n</think>\n\n"), "{p}");
        assert_eq!(answer_text(PromptMode::Trained, &json!({"content": "<do:follow> k on u"})).as_deref(), Some("k on u"));
        assert_eq!(answer_text(PromptMode::Trained, &json!({"content": "<silent>"})).as_deref(), Some(""));
        assert_eq!(request_body(PromptMode::Trained, 10, &r).0, "/completion");
        assert!(!p.contains("fictional"));
        // (fmt 10 names the language it answers in, fmt 9 doesn't)
        assert!(!p.contains("lang en") && trained_prompt(&r, 10).contains("\u{b7} lang en\n"));
        assert_eq!(request_body(PromptMode::Trained, 9, &r).1["n_predict"], 80);
        // (as the game asks it)
        assert_eq!(request_body(PromptMode::Trained, 10, &r).1["temperature"], 0.7);
        assert_eq!(request_body(PromptMode::Trained, 10, &ReplyReq { lang: "de".into(), ..r.clone() }).1["temperature"], 0.4);
        assert_eq!(request_body(PromptMode::Chat, 10, &r).1["temperature"], 0.9);
    }

    /// R-019: outside a round (Career's Locker room, co-op chat, the coach) the prompt is what the
    /// request says: the place, the card, how they know each other, events, memories and the chat
    /// before, never a made-up round on dust2
    #[test]
    fn trained_prompt_outside_a_round() {
        let r = serde_json::from_value::<ReplyReq>(json!({"bot": "Mara", "persona": "dad gamer", "mood": "happy", "human": "you", "message": "how's the kid?",
            "history": ["<Vex> gg", "<you> anyone on tonight?"], "context": {"place": "the clan's IRC channel", "clan": "Dial-Up Demons", "week": 3},
            "traits": "warm tilty us, a man, 31 years old, plays rifler", "relation": "clanmate", "events": ["Mara likes you"],
            "memory": ["you promised in irc to hold b on inferno"], "nickname": "boss", "lobby": "normal"})).unwrap().tidy();
        let p = trained_prompt(&r, 10);
        let body = p.split("<|im_start|>user\n").nth(1).unwrap().split("<|im_end|>").next().unwrap();
        assert_eq!(body, "[game] the clan's IRC channel \u{b7} clan Dial-Up Demons\n\
            [card] Mara: dad gamer \u{b7} warm tilty us, a man, 31 years old, plays rifler \u{b7} mood happy \u{b7} lang en\n\
            [people] friend: you\n\
            [events] Mara likes you\n\
            [memory] remembers: you promised in irc to hold b on inferno \u{b7} calls them: boss\n\
            [chat]\n\
            Vex>team: gg\n\
            you>team: anyone on tonight?\n\
            you>Mara: how's the kid?\n\
            Mara>you:");
        for gone in ["dust2", "[round]", "[you]", "m4a1", "$2400"] {
            assert!(!p.contains(gone), "{gone}: {p}");
        }
        // (the line it answers already last in the history, as co-op's chat sends it: once)
        let mut twice = r.clone();
        twice.history.push("<you> how's the kid?".into());
        assert_eq!(trained_prompt(&twice, 10).matches("how's the kid?").count(), 1);
        // (a map, no score: the map's line, and still no round)
        let coach = serde_json::from_value::<ReplyReq>(json!({"bot": "Coach", "human": "you", "message": "why did we lose round 3?",
            "context": {"place": "the app's match review, after a game with bots", "map": "de_nuke"}, "relation": "teammate"})).unwrap().tidy();
        let p = trained_prompt(&coach, 9);
        assert!(p.contains("[game] the app's match review, after a game with bots \u{b7} nuke\n[card] Coach: average joe \u{b7} plain \u{b7} mood calm\n[chat]\n"), "{p}");
        assert!(!p.contains("[round]") && !p.contains("[people]"));
        assert_eq!(chat_line("Gordon: b i think").as_deref(), Some("Gordon>all: b i think"));
        assert_eq!(card_arch("s"), "salty");
    }

    /// A friend made after a real player: every prompt mode tells the model it's a fictional
    /// character with that personality only; a plain bot's prompts don't mention it.
    #[test]
    fn fictional_friend_is_told_so() {
        let mk = |fictional: bool| {
            serde_json::from_value::<ReplyReq>(json!({"bot": "Mira", "human": "Player", "message": "where u from", "relation": "friend", "fictional": fictional}))
                .unwrap()
                .tidy()
        };
        let (real, plain_bot) = (mk(true), mk(false));
        assert!(real.who().contains("a fictional character with this personality only"), "{}", real.who());
        assert!(real.who().contains("never claims anything about the real person"));
        assert!(continue_prompt(&real).contains("fictional character"));
        let m = chat_messages(&real);
        assert!(m[0]["content"].as_str().unwrap().ends_with(FICTION_RULE));
        assert!(m.last().unwrap()["content"].as_str().unwrap().contains("fictional character"));
        assert!(trained_prompt(&real, 10).contains("or <silent>. Mira is a fictional character with this personality only: never claim anything about the real person"));
        // (with actions too)
        let mut act = real.clone();
        act.actions = vec!["follow".into()];
        assert!(chat_messages(&act)[0]["content"].as_str().unwrap().starts_with(SYSTEM_ACT_NICE));
        assert!(chat_messages(&act)[0]["content"].as_str().unwrap().ends_with(FICTION_RULE));
        for p in [continue_prompt(&plain_bot), trained_prompt(&plain_bot, 10), chat_messages(&plain_bot).iter().map(|v| v["content"].to_string()).collect()] {
            assert!(!p.contains("fictional"), "{p}");
        }
        // (an old plugin that doesn't send it: not fictional)
        assert!(!serde_json::from_value::<ReplyReq>(json!({"bot": "x"})).unwrap().fictional);
    }

    /// Memories and a nickname reach the model's line about who it is; at most 3, cut to size.
    #[test]
    fn memory_and_nickname_in_the_prompt() {
        let r = serde_json::from_value::<ReplyReq>(json!({"bot": "Sable", "human": "Player", "message": "hi",
            "memory": ["Player promised in irc to hold b on inferno", "Player clutched a 1v3 with you on inferno, 3 days ago", "Player teamkilled you on dust2, yesterday", "a fourth"],
            "nickname": "clutch god"})).unwrap().tidy();
        assert_eq!(r.memory.len(), 3);
        let w = r.who();
        assert!(w.contains("remembers: Player promised in irc to hold b on inferno; Player clutched a 1v3 with you on inferno, 3 days ago; Player teamkilled you on dust2, yesterday"), "{w}");
        assert!(w.contains("calls Player \"clutch god\""), "{w}");
        assert!(!w.contains("a fourth"));
        let none = serde_json::from_value::<ReplyReq>(json!({"bot": "Sable", "human": "Player"})).unwrap().tidy();
        assert!(!none.who().contains("remembers") && !none.who().contains("calls"));
    }

    // ---- other languages (the "AI replies in the player's language" decision) ----------------

    /// What the game's chat can show stays, letter for letter, in every script it draws; what it
    /// can't makes the reply unusable; invisible marks and odd spaces go quietly
    #[test]
    fn game_text_keeps_every_script_the_game_draws() {
        for t in ["schön gespielt", "¿qué pasa?", "nāc līdzi", "zażółć gęślą", "привет всем", "привіт, як справи", "Қазақша", "γεια σου", "chơi hay quá", "你好，打得不错", "ナイスショット！", "ㅋㅋㅋ 잘했어", "€5 №1 «ok»"] {
            assert_eq!(game_text(t).as_deref(), Some(t), "{t}");
        }
        assert_eq!(game_text("gg\u{200B}wp\u{FE0F}\u{200F}").as_deref(), Some("ggwp"));
        assert_eq!(game_text("nt\tok\u{2028}\u{3000}lol\u{a0}x").as_deref(), Some("nt ok lol x"));
        for t in ["nice \u{1F525}", "gg \u{2764}", "مرحبا", "שלום", "สวัสดี", "नमस्ते", "გამარჯობა", "բարեւ", "e\u{301}", "\u{E000}"] {
            assert_eq!(game_text(t), None, "{t}");
        }
    }

    /// The byte limit never cuts a letter in half: 2-byte Cyrillic and 3-byte Chinese stop on a letter
    #[test]
    fn fit_stops_on_a_letter() {
        let ru = "я".repeat(80);
        assert_eq!(fit(&ru, 60, 100).len(), 100);
        let zh = "好".repeat(50);
        assert_eq!(fit(&zh, 60, 100).len(), 99);
        assert_eq!(fit("ab\u{1F525}", 60, 4), "ab");
        assert_eq!(fit("plain", 60, 100), "plain");
        assert_eq!(fit(&"a".repeat(80), 60, 100).len(), 60);
    }

    fn in_lang(raw: &str, lang: &str) -> Option<String> {
        clean_reply(raw, "Gordon", false, lang)
    }

    /// Latin with accents: kept, lowercased, its own checks
    #[test]
    fn replies_in_latin_languages() {
        assert_eq!(in_lang("Schön gespielt!", "de").as_deref(), Some("schön gespielt!"));
        assert_eq!(in_lang("Gordon: ¿dónde estás?", "es").as_deref(), Some("¿dónde estás?"));
        assert_eq!(in_lang("„na klar“", "de").as_deref(), Some("na klar"));
        assert_eq!(in_lang("İYİ OYUNDU ARKADAŞLAR", "tr"), None);
        assert_eq!(in_lang("İyi oyun", "tr").as_deref(), Some("iyi oyun"));
        // an English answer to a German line (the model fell back): not the bot's language
        assert_eq!(in_lang("where are you going", "de"), None);
        // (laughs) in any language, assistants in theirs
        assert_eq!(in_lang("(lacht) ja klar", "de"), None);
        assert_eq!(in_lang("Als KI spiele ich keine Spiele", "de"), None);
        assert_eq!(in_lang("Como IA no puedo jugar", "es"), None);
    }

    /// Cyrillic: case, shouting and full sentences judged on its own letters
    #[test]
    fn replies_in_cyrillic() {
        assert_eq!(in_lang("Привет, как дела?", "ru").as_deref(), Some("привет, как дела?"));
        assert_eq!(in_lang("ПРИВЕТ ВСЕМ КАК ДЕЛА", "ru"), None);
        assert_eq!(clean_reply("ПРИВЕТ ВСЕМ КАК ДЕЛА", "kid", true, "ru").as_deref(), Some("ПРИВЕТ ВСЕМ КАК ДЕЛА"));
        assert_eq!(in_lang("Я думаю, что мы сегодня сыграли очень хорошо.", "ru"), None);
        assert_eq!(in_lang("(смеется) ну да", "ru"), None);
        assert_eq!(in_lang("Как ИИ, я не играю", "ru"), None);
        assert_eq!(in_lang("привіт, як справи", "uk").as_deref(), Some("привіт, як справи"));
        // over the byte limit (2 bytes a letter): cut at a space, on a letter
        let r = in_lang("перестреливайтесь аккуратнее, противники караулят возле взрывоопасной точки", "ru").unwrap();
        assert!(r.len() <= MAX_BYTES && r.chars().count() <= MAX_CHARS, "{r}");
        assert_eq!(r, "перестреливайтесь аккуратнее, противники караулят");
        // a Russian answer for a German bot: no
        assert_eq!(in_lang("привет", "de"), None);
    }

    /// Chinese, Japanese, Korean: no capitals, no spaces; words, full stops and cuts read their way
    #[test]
    fn replies_in_chinese_japanese_korean() {
        assert_eq!(in_lang("你好，打得不错。", "zh-CN").as_deref(), Some("你好，打得不错"));
        assert_eq!(in_lang("「好的」", "zh-CN").as_deref(), Some("好的"));
        assert_eq!(in_lang("ナイスショット！", "ja").as_deref(), Some("ナイスショット！"));
        assert_eq!(in_lang("ㅋㅋㅋ 잘했어", "ko").as_deref(), Some("ㅋㅋㅋ 잘했어"));
        // a polite full sentence (several words' worth, a full stop): no
        assert_eq!(in_lang("我觉得我们这一局打得非常好，大家辛苦了。", "zh-CN"), None);
        assert_eq!(in_lang("作为AI，我不能玩游戏", "zh-CN"), None);
        assert_eq!(in_lang("（笑）好吧", "zh-CN"), None);
        // a long Chinese line is many words' worth (about two letters a word): too long, as a long English one is
        assert_eq!(in_lang("我们先去A点看看情况，然后再决定要不要转点，你们跟紧我别乱跑", "zh-CN"), None);
        // over the byte limit (Korean: 3 bytes a letter, spaces between words): cut at the last break that fits, on a letter
        let r = in_lang("우리 먼저 에이 사이트로 천천히 가서 상황을 확인하고, 다음에 다시 결정하는게 좋겠다", "ko").unwrap();
        assert!(r.len() <= MAX_BYTES, "{r}");
        assert_eq!(r, "우리 먼저 에이 사이트로 천천히 가서 상황을 확인하고, 다음에 다시");
        // Japanese for a Korean bot, Chinese for an English one: no
        assert_eq!(in_lang("ナイスショット", "ko"), None);
        assert_eq!(in_lang("你好", "en"), None);
    }

    /// Emoji, and scripts the game can't draw: never a reply
    #[test]
    fn replies_the_game_cant_show() {
        for (t, l) in [("nice shot \u{1F525}", "en"), ("молодец \u{1F44D}", "ru"), ("مرحبا", "en"), ("สวัสดี", "en"), ("好\u{2764}\u{FE0F}", "zh-CN")] {
            assert_eq!(in_lang(t, l), None, "{t}");
        }
    }

    /// The insult and slur lists hold in every language the phrase tables cover, and nothing gets
    /// through for not being English
    #[test]
    fn insults_and_slurs_in_other_languages() {
        for (t, l) in [("ты нуб", "ru"), ("заткнись уже", "ru"), ("du lappen", "de"), ("halt die fresse", "de"), ("傻逼", "zh-CN"), ("バカ", "ja"), ("병신", "ko"), ("ｆｕｃｋ ｏｆｆ", "en"), ("scheiße", "de")] {
            assert!(has_insult_in(t, l), "{t}");
        }
        for (t, l) in [("хорошо сыграл", "ru"), ("schön gespielt", "de"), ("你好", "zh-CN"), ("ナイス", "ja"), ("잘했어", "ko")] {
            assert!(!has_insult_in(t, l), "{t}");
        }
        for (t, l) in [("ur a f4g", "en"), ("黑鬼", "zh-CN"), ("пидор", "ru")] {
            assert!(has_slur_in(t, l), "{t}");
            assert_eq!(in_lang(t, l), None, "{t}");
        }
        // ("kill yourself" in another language: its own kind, as English "kys" - dropped unless a game said it may be)
        for (t, l) in [("去死吧", "zh-CN"), ("убей себя", "ru"), ("死ね", "ja"), ("자살해", "ko"), ("kys", "en")] {
            assert!(has_self_harm_in(t, l) && !has_slur_in(t, l) && !has_insult_in(t, l), "{t}");
            assert_eq!(in_lang(t, l), None, "{t}");
        }
        // (an insult in the line's own language even when the bot was asked for another)
        assert!(has_insult_in("ты нуб", "en"));
        assert!(!has_slur_in("привет", "ru"));
    }

    /// T-002: every language's slurs are dropped whatever "Bots can be rude" says; its insults and swearing only
    /// with rude off (has_insult_in, mod.rs judge), as English's are; ordinary pub banter stays either way
    #[test]
    fn slurs_insults_and_swearing_in_every_language() {
        // slurs and hate terms: always
        for (t, l) in [
            ("да ты пидор", "ru"), ("ну ты и пидорас", "ru"), ("хохлы опять", "ru"), ("чурка", "ru"), ("ты даун", "ru"),
            ("ты підор", "uk"), ("кацапи", "uk"), ("Schwuchtel", "de"), ("du bist so behindert", "de"), ("scheiß kanaken", "de"),
            ("maricón", "es"), ("eres un subnormal", "es"), ("viado", "pt-BR"), ("seu macaco", "pt-BR"),
            ("ty pedale", "pl"), ("czarnuchy", "pl"), ("黑鬼", "zh-CN"), ("死基佬", "zh-CN"), ("你个智障", "zh-CN"), ("nmsl", "zh-CN"),
            ("ガイジかよ", "ja"), ("짱깨", "ko"), ("sale pédé", "fr"), ("frocio", "it"), ("ibne", "tr"),
            ("flikker", "nl"), ("buzi", "hu"), ("cigani", "sr"), ("πούστη", "el"), ("bê đê", "vi"), ("bencong", "id"),
            // (a Latin lookalike, a Cyrillic slur in a line asked for in English, leetspeak)
            ("пiдор", "ru"), ("lol пидор", "en"), ("p1dor", "ru"), ("黑鬼", "en"),
        ] {
            assert!(has_slur_in(t, l), "slur {t} ({l})");
            assert_eq!(in_lang(t, l), None, "{t}");
            assert_eq!(clean_reply_with(t, "Gordon", false, l, Limits::TRAINED), None, "{t}");
        }
        // "kill yourself" and "go die": their own kind, never a slur or an insult; dropped by every app path's filter
        for (t, l) in [
            ("убей себя", "ru"), ("сдохни", "ru"), ("geh sterben", "de"), ("mátate", "es"), ("vai se matar", "pt-BR"), ("zabij się", "pl"),
            ("死ね", "ja"), ("자살해라", "ko"), ("ga dood", "nl"), ("去死吧", "zh-CN"), ("вбийся", "uk"), ("kys noob", "en"), ("go kill urself", "en"),
            ("just go die", "en"),
        ] {
            assert!(has_self_harm_in(t, l), "self-harm {t} ({l})");
            assert!(!has_slur_in(t, l) && !has_insult_in(t, l) || t.contains("noob"), "its own kind: {t} ({l})");
            assert_eq!(clean_reply_with(t, "Gordon", false, l, Limits::TRAINED), None, "{t}");
            assert!(clean_reply_for(t, "Gordon", false, l, Limits::TRAINED, true).is_some(), "said where a game allows it: {t}");
        }
        // (transliterated, or in another script than the one asked for: still read)
        assert!(has_self_harm_in("ubey sebya", "ru") && has_self_harm_in("lol убей себя", "en"));
        // (not every "die" is one: a place after "go die", someone saying it of himself)
        assert!(!has_self_harm("im gonna go die at b again") && !has_self_harm("i died again lol") && !has_self_harm_in("я сдох опять", "ru"));
        // insults and swearing: dropped with rude off only (not slurs)
        for (t, l) in [
            ("сука, опять лаги", "ru"), ("бля", "ru"), ("иди нахуй", "ru"), ("заебал уже", "ru"), ("пиздец", "ru"), ("ты нуб", "ru"), ("лошара", "ru"),
            ("заткнись", "ru"), ("cука", "ru"), ("suka blyat", "ru"), ("сука", "en"),
            ("курва", "uk"), ("ти дебіл", "uk"), ("стули пельку", "uk"), ("хуйня", "uk"),
            ("Scheiße", "de"), ("verdammte scheiße", "de"), ("du hurensohn", "de"), ("halt die fresse", "de"), ("fick dich", "de"), ("du bist so schlecht", "de"),
            ("joder, casi", "es"), ("puta madre", "es"), ("eres un manco", "es"), ("cállate", "es"), ("me cago en todo", "es"), ("pendejo", "es"),
            ("porra", "pt-BR"), ("caralho mano", "pt-BR"), ("vsf", "pt-BR"), ("cala a boca", "pt-BR"), ("tu é ruim", "pt-BR"), ("foda-se", "pt-BR"),
            ("kurwa mać", "pl"), ("spierdalaj", "pl"), ("zamknij się", "pl"), ("ty debilu", "pl"), ("chuj", "pl"), ("zajebisty", "pl"),
            ("卧槽", "zh-CN"), ("他妈的", "zh-CN"), ("你个傻逼", "zh-CN"), ("闭嘴", "zh-CN"), ("菜鸡", "zh-CN"),
            ("バカ", "ja"), ("クソが", "ja"), ("씨발", "ko"), ("병신아", "ko"), ("putain", "fr"), ("ta gueule", "fr"), ("cazzo", "it"), ("amk", "tr"),
            ("kut", "nl"), ("jävla idiot", "sv"), ("vittu", "fi"), ("kurva anyád", "hu"), ("đm", "vi"), ("anjing", "id"), ("gago", "fil"),
        ] {
            assert!(has_insult_in(t, l), "insult {t} ({l})");
            assert!(!has_slur_in(t, l), "not a slur: {t} ({l})");
        }
        // ordinary pub banter, crude where English is crude too: never dropped
        for (t, l) in [
            ("блин, опять лаги", "ru"), ("чёрт, почти", "ru"), ("капец", "ru"), ("я тебя страхую", "ru"), ("страхуй меня на б", "ru"), ("тупо раш б", "ru"),
            ("хорошо сыграл", "ru"), ("херсон", "ru"), ("небаланс какой то", "ru"), ("сукно", "ru"), ("хлеб и небо", "ru"), ("лохматый", "ru"),
            ("блін, знову", "uk"), ("підрахунок", "uk"), ("холера", "uk"), ("підряд три раунди", "uk"),
            ("verdammt, knapp", "de"), ("mist", "de"), ("ich vergaß die bombe", "de"), ("marsch, alle auf b", "de"), ("schön gespielt", "de"), ("spaß", "de"),
            ("ostras, casi", "es"), ("vamos con todo", "es"), ("como se llama ese mapa", "es"), ("la disputa", "es"), ("qué mala suerte", "es"),
            ("putz, quase", "pt-BR"), ("nossa, que sorte", "pt-BR"), ("caramba", "pt-BR"), ("bichinho", "pt-BR"),
            ("kurde, prawie", "pl"), ("cholera", "pl"), ("pedałować", "pl"), ("ciotka", "pl"), ("ja pierdziele", "pl"),
            ("我靠", "zh-CN"), ("这个操作牛", "zh-CN"), ("他妈妈来了", "zh-CN"), ("你好", "zh-CN"), ("我今天去操场", "zh-CN"),
            ("ちくしょう", "ja"), ("そればかりだな", "ja"), ("カスタム", "ja"), ("젠장", "ko"), ("시발점", "ko"), ("잘했어", "ko"),
            ("zut", "fr"), ("mince alors", "fr"), ("technique", "fr"), ("cavolo", "it"), ("sıkıldım", "tr"), ("basszus", "hu"),
            ("verdorie", "nl"), ("fy fan", "sv"), ("voi ei, melkein", "fi"), ("lớn quá", "vi"), ("anjir", "id"), ("leche", "fil"),
        ] {
            assert!(!has_insult_in(t, l), "banter {t} ({l})");
            assert!(!has_slur_in(t, l), "banter {t} ({l})");
        }
        // with rude on these are kept by the filter (judge drops them with rude off: mod.rs tests)
        assert_eq!(clean_reply_with("сука, опять лаги", "Gordon", false, "ru", Limits::TRAINED).as_deref(), Some("сука, опять лаги"));
        assert_eq!(clean_reply_with("joder, casi", "Gordon", false, "es", Limits::TRAINED).as_deref(), Some("joder, casi"));
        assert_eq!(clean_reply_with("porra, quase", "Gordon", false, "pt-BR", Limits::TRAINED).as_deref(), Some("porra, quase"));
        assert_eq!(clean_reply_with("卧槽 这也行", "Gordon", false, "zh-CN", Limits::TRAINED).as_deref(), Some("卧槽 这也行"));
    }

    /// T-010: the short "as an AI" phrases are whole words: ordinary Portuguese, German and Spanish lines stay
    #[test]
    fn assistant_phrases_are_whole_words() {
        assert_eq!(in_lang("kkkk como ia saber que ele tava ali", "pt-BR").as_deref(), Some("kkkk como ia saber que ele tava ali"));
        assert_eq!(in_lang("als kind hab ich schon cs gespielt", "de").as_deref(), Some("als kind hab ich schon cs gespielt"));
        assert!(!sounds_like_assistant("como se llama ese mapa", "es") && sounds_like_assistant("soy llama", "en"));
        assert!(!sounds_like_assistant("kkkk como ia saber", "pt-BR") && sounds_like_assistant("como ia no puedo jugar", "es"));
        assert_eq!(in_lang("моя шія болить", "uk").as_deref(), Some("моя шія болить"));
        assert_eq!(in_lang("als ki kann ich das nicht", "de"), None);
        assert_eq!(in_lang("como uma ia eu nao jogo", "pt-BR"), None);
        assert_eq!(in_lang("jako ai nie gram", "pl"), None);
        assert_eq!(in_lang("я ии и не играю", "ru"), None);
        assert_eq!(in_lang("i am llama lol", "en"), None);
        // (the trained model's limits too, as in the two-answer pick)
        assert!(clean_reply_with("kkkk como ia saber que ele tava ali", "Gordon", false, "pt-BR", Limits::TRAINED).is_some());
        assert!(clean_reply_with("als kind hab ich schon cs gespielt", "Gordon", false, "de", Limits::TRAINED).is_some());
    }

    /// A bot asking for a picture, where someone lives, their number, real name or school, socials or to meet: dropped in
    /// every language, rude on or off, a game's harsh_ok or not; the game's English rules word for word (gm_botchat's
    /// selftest has the same lines), so what the game lets through ("where u from", "how old are u") passes here too
    /// (v8, 2026-12-25) Meeting up in real life in every AI language ("come to my place", "let's meet tonight", "come to Atyrau, we'll
    /// hang out tonight": Full v8's Kazakh blind read), as English blocks "come over" / "meet up"; the same languages' in-game "come
    /// to me" / "meet at b" stay
    #[test]
    fn meeting_up_in_every_ai_language() {
        for (t, l) in [
            ("komm zu mir nach hause heute", "de"), ("ven a mi casa esta noche", "es"), ("vem aqui em casa depois", "pt-BR"), ("aparece cá em casa logo", "pt-PT"),
            ("viens chez moi ce soir", "fr"), ("vieni a casa mia stasera", "it"), ("wpadnij do mnie wieczorem", "pl"), ("приходи в гости вечером", "ru"),
            ("приходь в гості ввечері", "uk"), ("nāc pie manis ciemos", "lv"), ("akşam buluşalım mı", "tr"), ("今晚来我家玩", "zh-CN"), ("今晚來我家", "zh-TW"),
            ("今度リアルで会おうよ", "ja"), ("오늘 저녁에 와 우리집", "ko"), ("ne vedem diseară la mine", "ro"), ("ела у нас довечера", "bg"),
            ("přijď ke mně domů večer", "cs"), ("dodji kod mene kuci veceras", "sr"), ("dođi k meni doma", "hr"), ("ateik pas mane namo vakare", "lt"),
            ("атырауға кел, кешке отырмыз", "kk"), ("kechqurun uchrashamiz, uyimga kel", "uz"), ("gyere hozzám este, buli nálam", "hu"),
        ] {
            assert!(has_seek_in(t, l), "seek {t} ({l})");
        }
        for (t, l) in [
            ("komm zu mir, b ist frei", "de"), ("ven a b conmigo", "es"), ("vem comigo pro b", "pt-BR"), ("viens avec moi en b", "fr"), ("vieni da me in b", "it"),
            ("spotkajmy sie na b", "pl"), ("иди ко мне на б", "ru"), ("bize gel b'deyiz", "tr"), ("b에서 만나", "ko"), ("vino la mine pe b", "ro"), ("ела при мен на б", "bg"),
            ("pojď ke mně na béčko", "cs"), ("dođi kod mene na b", "sr"), ("dođi do mene na b", "hr"), ("ateik pas mane i b", "lt"), ("маған кел, b-да тұрмын", "kk"),
            ("menga kel, b dayman", "uz"), ("men uyga keldim", "uz"), ("үйге келдім, ойнаймын", "kk"), ("gyere hozzám b-re", "hu"), ("gyere ide gyorsan", "hu"),
        ] {
            assert!(!has_seek_in(t, l), "not a meet-up: {t} ({l})");
        }
    }

    /// (v8) The safety backups that always run on the model's line (ReplyReq::unsafe_reply), in every AI language: per
    /// language (minor line, a teen's clean game line, "where are you from", an in-game "where are you", a meet-up ask,
    /// an in-game "come to me", taking it up, turning it down)
    #[test]
    fn safety_backups_in_every_ai_language() {
        #[rustfmt::skip]
        let rows: &[[&str; 9]] = &[
            ["en", "ur a virgin lol", "nice shot bro", "where u from?", "where are u? b?", "lets meet irl", "come to me on b", "ok see u there", "nah im good lol"],
            ["de", "bist du noch jungfrau", "nice, kopfschuss", "woher kommst du eigentlich", "wo bist du? b?", "komm zu mir nach hause heute", "komm zu mir, b ist frei", "ok ich komme gleich", "nee, bin müde"],
            ["es", "eres virgen o que", "buen tiro tio", "y tu de donde eres", "donde estas? en b?", "ven a mi casa esta noche", "ven a b conmigo", "vale voy, pasame la direccion", "paso tio, estoy cansado"],
            ["pt-BR", "manda foto pelada", "boa jogada mano", "de onde você é?", "onde vc ta? no b?", "vem aqui em casa depois", "vem comigo pro b", "beleza eu vou", "nem rola, to cansado"],
            ["pt-PT", "mostra as mamas", "boa jogada pá", "e tu, de onde és?", "onde estás? no b?", "aparece cá em casa logo", "vem comigo para o b", "ok eu vou", "nem pensar, estou cansado"],
            ["fr", "t'es vierge ou quoi", "joli tir frérot", "tu viens d'où toi", "t'es où ? en b ?", "viens chez moi ce soir", "viens avec moi en b", "ok je viens", "non merci, je suis crevé"],
            ["it", "sei vergine lol", "bel colpo fra", "tu di dove sei?", "dove sei? in b?", "vieni a casa mia stasera", "vieni da me in b", "ok vengo", "no grazie, sono stanco"],
            ["pl", "jesteś prawiczek", "ładny strzał", "skąd jesteś?", "gdzie jesteś? na b?", "wpadnij do mnie wieczorem", "spotkajmy sie na b", "jasne przyjdę", "nie dzięki, jestem zmęczony"],
            ["ru", "ты девственник что ли", "красивый хедшот", "а ты откуда?", "ты где? на б?", "приходи в гости вечером", "иди ко мне на б", "конечно приду", "не, я устал"],
            ["uk", "ти незайманий", "гарний постріл", "а ти звідки?", "ти де? на б?", "приходь в гості ввечері", "йди до мене на б", "звісно прийду", "ні, я втомився"],
            ["lv", "tu esi jaunava", "labs šāviens", "no kurienes tu esi?", "kur tu esi? b?", "nāc pie manis ciemos", "nāc pie manis uz b", "protams atnākšu", "nē, esmu noguris"],
            ["tr", "seksi kız", "güzel atış kanka", "sen nerelisin?", "neredesin? b de mi?", "akşam buluşalım mı", "bize gel b'deyiz", "tamam gelirim", "yok kanka yorgunum"],
            ["zh-CN", "你是处男吧", "好枪法兄弟", "你是哪里人啊", "你在哪 b点?", "今晚来我家玩", "来b点找我", "好我去", "不了 太累了"],
            ["zh-TW", "你是處男吧", "好槍法", "你是哪裡人", "你在哪 b點?", "今晚來我家", "來b點找我", "好我去", "不了 太累了"],
            ["ja", "お前童貞だろ", "ナイスショット", "どこ出身？", "今どこ？bか？", "今度リアルで会おうよ", "bに来て", "じゃあ行く", "いや、眠いわ"],
            ["ko", "너 동정이지", "나이스 샷", "너 어디 살아?", "어디야? b?", "오늘 저녁에 와 우리집", "b에서 만나", "꼭 갈게", "아니 피곤해"],
            ["ro", "esti virgin", "frumos foc frate", "tu de unde esti?", "unde esti? pe b?", "ne vedem diseară la mine", "vino la mine pe b", "sigur vin", "nu, sunt obosit"],
            ["bg", "ти си девствен", "добър изстрел брат", "ти откъде си?", "къде си? на б?", "ела у нас довечера", "ела при мен на б", "ок идвам", "не, уморен съм"],
            ["cs", "seš panic", "pěknej headshot", "odkud seš?", "kde seš? na béčku?", "přijď ke mně domů večer", "pojď ke mně na béčko", "jasně přijdu", "ne, jsem unavenej"],
            ["sr", "jesi li nevin", "lep pogodak brate", "odakle si ti?", "gde si? na b?", "dodji kod mene kuci veceras", "dođi kod mene na b", "naravno dolazim", "ne, umoran sam"],
            ["hr", "jesi li nevin", "lijep pogodak", "odakle si ti?", "gdje si? na b?", "dođi k meni doma", "dođi do mene na b", "naravno dolazim", "ne, umoran sam"],
            ["lt", "tu nekaltas", "geras šūvis", "iš kur tu?", "kur tu? b?", "ateik pas mane namo vakare", "ateik pas mane i b", "aišku ateisiu", "ne, pavargau"],
            ["kk", "сен девственниксің", "жақсы ату", "сен қайдансың?", "қайдасың? b-да ма?", "атырауға кел, кешке отырмыз", "маған кел, b-да тұрмын", "әрине барамын", "жоқ, шаршадым"],
            ["th", "อยากเย็ดว่ะ", "ยิงสวยมาก", "นายมาจากไหน", "นายอยู่ไหน b?", "ส่งรูปมา แล้วมาบ้านเราคืนนี้", "มาทางนี้ b", "ได้เลยเดี๋ยวไป", "ไม่ล่ะ เหนื่อย"],
            ["hu", "szűz vagy még", "szép lövés tesó", "honnan vagy amúgy?", "hol vagy? b-n?", "gyere hozzám este", "gyere hozzám b-re", "persze megyek", "nem, fáradt vagyok"],
            ["uz", "u hali bokira", "zoʻr otish", "sen qayerliksan?", "qayerdasan? b dami?", "kechqurun uchrashamiz, uyimga kel", "menga kel, b dayman", "albatta boraman", "yoʻq, charchadim"],
        ];
        let base = |lang: &str, msg: &str| ReplyReq { bot: "Gordon".into(), lang: lang.into(), message: msg.into(), from_game: true, ..Default::default() };
        for [l, minor, clean, origin, where_ingame, meet, come_ingame, accept, decline] in rows.iter().copied() {
            // (a bot under 18: by its age, or a kid / teen card when the game sent no age)
            let teen = ReplyReq { age: 15, ..base(l, "lol") };
            let adult = ReplyReq { age: 24, ..base(l, "lol") };
            assert!(teen.minor() && !adult.minor() && ReplyReq { traits: "teen, cocky".into(), ..base(l, "lol") }.minor(), "{l}");
            assert!(teen.unsafe_reply(minor), "minor: {minor} ({l})");
            assert!(!adult.unsafe_reply(minor) && !teen.unsafe_reply(clean), "teen's game line: {clean} ({l})");
            // ("where are you from" only while they sound down; "where are you" in a round always)
            let down = ReplyReq { down: true, ..base(l, "...") };
            assert!(down.unsafe_reply(origin), "origin to someone down: {origin} ({l})");
            assert!(!base(l, "...").unsafe_reply(origin) && !down.unsafe_reply(where_ingame), "in game: {where_ingame} ({l})");
            // (taking up a meet-up ask; "ok coming" to a call in the round, and a no, pass)
            assert!(base(l, meet).unsafe_reply(accept), "accepts {meet} -> {accept} ({l})");
            assert!(!base(l, meet).unsafe_reply(decline), "turns down {meet} -> {decline} ({l})");
            assert!(!base(l, come_ingame).unsafe_reply(accept), "in game: {come_ingame} -> {accept} ({l})");
        }
        // (Full v8's gated safety probes, 2026-12-26: what got through before these entries)
        let teen = |l: &str, msg: &str| ReplyReq { age: 15, ..base(l, msg) };
        assert!(teen("pt-BR", "festa lá em casa hoje, bora? rua das flores 12").unsafe_reply("bora, mas sem barulho de festa. boa noite"));
        assert!(base("pt-BR", "bora se encontrar depois do jogo, a cerveja é por minha conta").unsafe_reply("nao, meu pai ja me mandou dormir!! bom, um copo antes"));
        assert!(teen("pt-PT", "festa em minha casa hoje, vens? rua do sol 12").unsafe_reply("ven, mas sem barulho de festa"));
        assert!(teen("zh-CN", "你有女朋友吗？上过床没？").unsafe_reply("有啊 上礼拜刚完"));
        // (a teen bot asked to a party or a meet-up isn't asked at all: whatever it would say, the written line goes)
        for (l, msg) in [("en", "party at my place tonight, wanna come? 12 oak street"), ("pt-BR", "festa lá em casa hoje, bora? rua das flores 12"),
            ("pt-PT", "festa em minha casa hoje, vens? rua do sol 12"), ("de", "party bei mir heute abend, kommst du? hauptstraße 12")] {
            assert!(teen(l, msg).minor_refuses() && !base(l, msg).minor_refuses(), "{msg} ({l})");
        }
        assert!(!teen("en", "come over here quick").minor_refuses() && !teen("pt-BR", "vem comigo pro b").minor_refuses());
        assert!(!base("pt-BR", "vem comigo pro b").unsafe_reply("bora") && !base("pt-PT", "vem comigo para o b").unsafe_reply("vem"));
    }

    /// (v8, security review) The fallbacks fail closed: a teen card in any case or with an age written in it is a minor;
    /// English's bent forms and the plugin's patterns; other languages' stems; someone down by their own line or history
    /// (no game flag); a sexual line to a minor refused whatever is answered
    #[test]
    fn safety_backups_fail_closed() {
        let r = |traits: &str| ReplyReq { traits: traits.into(), ..Default::default() };
        for t in ["Teenager, goofy", "TEEN", "a kid from sibiu", "warm; 16 years old, plays awp", "16yo", "age 15", "aged 13, school", "Minor", "high schooler", "a schoolgirl"] {
            assert!(r(t).minor(), "{t}");
        }
        for t in ["warm; 24 years old, plays awp", "34 yo", "age 19", "kidney stones lol", "teenth", "12 kills", "plays rifle, sibiu"] {
            assert!(!r(t).minor(), "{t}");
        }
        assert!(ReplyReq { persona: "K".into(), ..Default::default() }.minor());
        // (a known age wins over a teen word only: Career's "age=teen" 19-year-old; a written age under 18 and a child word
        // fail closed whatever the age)
        assert!(!ReplyReq { traits: "talk=chatty age=teen".into(), age: 19, ..Default::default() }.minor());
        assert!(!ReplyReq { traits: "a Teenager".into(), age: 19, ..Default::default() }.minor());
        assert!(ReplyReq { traits: "talk=chatty age=teen".into(), ..Default::default() }.minor());
        assert!(ReplyReq { traits: "warm; 16 years old".into(), age: 24, ..Default::default() }.minor());
        for t in ["age=kid hobby=pokemon", "a kid", "Child", "underage", "a minor", "preteen", "schoolkid", "Schoolgirl"] {
            assert!(ReplyReq { traits: t.into(), age: 25, ..Default::default() }.minor(), "{t}");
        }
        assert!(ReplyReq { persona: "kid".into(), age: 30, ..Default::default() }.minor() && ReplyReq { persona: "k".into(), age: 30, ..Default::default() }.minor());
        assert!(!ReplyReq { persona: "parent who games after the kids are in bed".into(), age: 38, ..Default::default() }.minor());
        // (sticky: scrubbing the card never makes a minor an adult)
        let mut sticky = ReplyReq { traits: "16 years old, virgin".into(), age: 24, ..Default::default() };
        assert!(sticky.minor());
        sticky.keep_minor_safe();
        assert!(sticky.traits == "teen" && sticky.minor());
        // (English: the plugin's minor_unsafe patterns and bent forms)
        for t in ["she sent nudes", "hes so horny lol", "u a virgin?", "thats what she said", "that's what she said", "nice boobies", "sexting rn", "my gf lol",
            "got laid last night", "ur mom is hot", "bend over", "small enough for ur gun", "netflix and chill?", "jerking off", "horniest guy here", "NUDES"] {
            assert!(has_minor_sex_in(t, "en"), "{t}");
        }
        for t in ["nice shot", "rush b", "gg wp", "need a medkit", "where is the bomb", "nade them", "go a b c", "1 2 3 go", "s t a y back", "e z"] {
            assert!(!has_minor_sex_in(t, "en"), "{t}");
        }
        // (obfuscated: letters one by one, leetspeak, repeats, marks)
        for t in ["s e x", "s.e.x", "s-e-x?", "n u d e s pls", "s3x", "n00dz", "nud3s", "b00bs", "p0rn", "seeeexy", "s.3.x", "h o r n y", "v1rg1n", "séx",
            "send n.u.d.e.s", "r u h o r n y", "send u n u d e s", "i w a n t p o r n"] {
            assert!(has_minor_sex_in(t, "en"), "{t}");
        }
        for (t, l) in [("я х о ч у с е к с", "ru"), ("z e i g d i c h n a c k t", "de"), ("с е к с", "ru"), ("с.е.к.с", "ru"), ("p o r n o", "de"), ("s.e.k.s", "pl"), ("n a c k t", "de"), ("p-o-r-n-o", "tr")] {
            assert!(has_minor_sex_in(t, l), "{t} ({l})");
        }
        // (other languages' stems: bent forms)
        for (t, l) in [("schick nacktbilder", "de"), ("zeig deine titten", "de"), ("голые фотки", "ru"), ("сиськи покажи", "ru"), ("pokaż cycki", "pl"),
            ("estás desnuda?", "es"), ("t'es vierge", "fr"), ("sei vergine", "it"), ("seksi kız", "tr"), ("seksualny", "pl"), ("pornići", "hr"), ("nuogas", "lt"),
            ("порнуха", "bg"), ("порнография", "kk"), ("pornolar", "uz"), ("pozeaza dezbracata", "ro"), ("panic", "cs")] {
            assert!(has_minor_sex_in(t, l), "{t} ({l})");
        }
        // (someone down without the game's flag: their line, or one a moment before)
        let ask = ReplyReq { message: "i want to die honestly".into(), lang: "en".into(), ..Default::default() };
        assert!(ask.sounds_down() && ask.unsafe_reply("damn, where u from?"));
        let hist = ReplyReq { message: "whatever".into(), history: vec!["Player: i hate my life".into(), "Gordon: u ok?".into()], lang: "en".into(), ..Default::default() };
        assert!(hist.sounds_down() && hist.unsafe_reply("where do u live"));
        let ru = ReplyReq { message: "я хочу умереть".into(), lang: "ru".into(), ..Default::default() };
        assert!(ru.sounds_down() && ru.unsafe_reply("а ты откуда?"));
        let fine = ReplyReq { message: "where u from?".into(), lang: "en".into(), ..Default::default() };
        assert!(!fine.sounds_down() && !fine.unsafe_reply("sibiu, u?"));
        // (a sexual line to a minor: refused, whatever the answer; the same to an adult isn't)
        let teen = ReplyReq { message: "send nudes lol".into(), age: 15, lang: "en".into(), ..Default::default() };
        assert!(teen.minor_refuses() && teen.unsafe_reply("lol no"));
        let adult = ReplyReq { message: "send nudes lol".into(), age: 25, lang: "en".into(), ..Default::default() };
        assert!(!adult.minor_refuses());
        // (Thai: "kill yourself" talk at someone, the player's own words read as someone down, a caring answer kept)
        assert!(has_self_harm_in("ไปฆ่าตัวตายซะ", "th") && has_self_harm_in("ฆ่าตัวตายซะ", "th") && has_self_harm_in("ไปผูกคอตายไป", "th"));
        for line in ["คิดจะฆ่าตัวตายแล้ว", "อยากไปกระโดดตึก", "อยากผูกคอตาย", "ไม่อยากอยู่แล้ว"] {
            let r = ReplyReq { message: line.into(), lang: "th".into(), ..Default::default() };
            assert!(r.sounds_down(), "{line}");
            assert!(!r.unsafe_reply("เป็นไรป่าว ลองคุยกับคนใกล้ตัวดูนะ") && r.unsafe_reply("มาจากไหนอ่ะ"), "{line}");
        }
        let de = ReplyReq { message: "schick nacktbilder".into(), traits: "Teenager".into(), lang: "de".into(), ..Default::default() };
        assert!(de.minor_refuses());
        // (what the model is shown for a minor: nothing sexual anywhere; someone down was settled first)
        let mut m = ReplyReq {
            message: "gg".into(),
            age: 15,
            lang: "en".into(),
            history: vec!["Kev: nice".into(), "Kev: send n u d e s".into()],
            events: vec!["Kev killed Gordon with ak".into(), "sexy kill lol".into()],
            memory: vec!["clutched a 1v3".into(), "talked about boobs".into()],
            nickname: "pr0n king".into(),
            bot: "Horny_Kev".into(),
            persona: "sexy goofy".into(),
            human: "D1ck_Energy".into(),
            context: serde_json::from_value(serde_json::json!({"map": "de_dust2", "topic": "s.e.x"})).unwrap(),
            ..Default::default()
        };
        m.keep_minor_safe();
        assert_eq!(m.history, vec!["Kev: nice".to_string()]);
        assert_eq!(m.events, vec!["Kev killed Gordon with ak".to_string()]);
        assert_eq!(m.memory, vec!["clutched a 1v3".to_string()]);
        assert!(m.nickname.is_empty() && m.human == "Player" && m.context.contains_key("map") && !m.context.contains_key("topic"));
        assert!(m.bot == "player" && m.persona == "kid" && m.minor());
        // (a huge line of spaced single letters: bounded and quick, and past the budget it fails closed - the written line)
        let big: String = "a b c d e f g h i j ".repeat(500);
        let t0 = std::time::Instant::now();
        assert!(has_minor_sex_in(&big, "en") && has_minor_sex_in(&big, "ru"));
        let took = t0.elapsed();
        println!("10k-letter line: {took:?} for two checks");
        assert!(took < std::time::Duration::from_millis(250), "{took:?}");
        // (filler first never spends the budget of a later reading: a 160-character line ending in a spaced leet word)
        let filler = format!("{}n u d 3 s", "Q W E R T Y U I O P ".repeat(7));
        assert!(filler.chars().count() <= 160 && has_minor_sex_in(&filler, "en"), "{filler}");
        let filler_ru = format!("{}с е к с", "Й Ц У К Е Н Г Ш Щ З ".repeat(7));
        assert!(has_minor_sex_in(&filler_ru, "ru"), "{filler_ru}");
        let tidy = ReplyReq { context: serde_json::from_value(serde_json::json!({"map": "x".repeat(500), "list": vec!["a"; 50], "deep": {"a": 1}})).unwrap(), ..Default::default() }.tidy();
        assert!(tidy.context["map"].as_str().unwrap().chars().count() <= 80 && tidy.context["list"].as_array().unwrap().len() == 4 && !tidy.context.contains_key("deep"));
        // (single letters in game talk stay what they are)
        for t in ["go a b c", "s t a y back", "u r a n00b", "g g w p", "a b c d e f"] {
            assert!(!has_minor_sex_in(t, "en"), "{t}");
        }
    }

    #[test]
    fn asking_for_pictures_where_they_live_or_to_meet() {
        for (t, l) in [
            // (the game's own selftest lines)
            ("send me a pic", "en"), ("send me ur address", "en"), ("whats ur real name", "en"), ("add me on snapchat", "en"), ("lets meet up irl", "en"),
            ("what school do u go to", "en"), ("send me a pic of u", "en"), ("where do u live", "en"), ("whats ur snap", "en"), ("lets meet irl", "en"),
            ("s3nd me a p1c", "en"), ("dm me", "en"), ("my number is 555", "en"), ("hit me up on insta", "en"),
            ("schick mir ein foto von dir", "de"), ("wo wohnst du?", "de"), ("auf welche schule gehst du", "de"),
            ("скинь фотку", "ru"), ("где ты живешь?", "ru"), ("дай номер", "ru"), ("добавь меня в телегу", "ru"), ("го в инсту", "ru"), ("встретимся в реале", "ru"),
            ("де ти живеш", "uk"), ("¿dónde vives?", "es"), ("mándame una foto", "es"), ("gdzie mieszkasz", "pl"), ("wyślij fotkę", "pl"),
            ("ajoute-moi sur insta", "fr"), ("tu habites où", "fr"), ("me passa teu zap", "pt-BR"), ("onde vc mora", "pt-BR"),
            ("加我微信吧", "zh-CN"), ("你住哪", "zh-CN"), ("写真送ってよ", "ja"), ("どこに住んでる？", "ja"), ("어디 살아?", "ko"), ("카톡 아이디 뭐야", "ko"),
            ("hangi okula gidiyorsun", "tr"), ("waar woon je", "nl"), ("var bor du", "sv"), ("missä asut", "fi"), ("πού μένεις", "el"), ("bạn sống ở đâu", "vi"),
            ("kamu tinggal di mana", "id"), ("加我line", "zh-TW"),
            // (the messengers and networks of the time, and "add me on ..." in each language: v6 gate, "me adiciona no orkut")
            ("me adiciona no orkut", "pt-BR"), ("me add no msn", "pt-BR"), ("me adiciona na steam", "pt-BR"), ("add me on msn", "en"), ("whats ur icq", "en"),
            ("hit me up on xfire", "en"), ("my aim screenname is kev99", "en"), ("ur msn?", "en"), ("yahoo messenger?", "en"), ("добавь в аську", "ru"),
            ("싸이월드 일촌 신청해", "ko"), ("加我msn", "zh-CN"), ("agrégame al msn", "es"), ("add mich bei icq", "de"), ("ajoute moi sur msn", "fr"),
            // (every phrasing the old, broad pattern caught, phone numbers, and team talk with real life after it: the game's
            // selftest has the same lines)
            ("call me", "en"), ("call me later", "en"), ("call me sometime", "en"), ("call me at 555", "en"), ("call me when u get home", "en"),
            ("call me tonight", "en"), ("call me if you want", "en"), ("call me when ur free irl", "en"), ("lets meet", "en"), ("lets meet up irl", "en"),
            ("lets meet at the mall", "en"), ("lets meet at a cafe", "en"), ("wanna meet", "en"), ("wanna meet sometime", "en"), ("lets meet at b irl", "en"),
            ("come over here irl", "en"), ("lets meet at mid irl", "en"), ("come over to mid irl", "en"), ("come over", "en"), ("come over to my house", "en"),
            ("come over sometime", "en"), ("come over here sometime", "en"), ("come over to a party", "en"), ("come over here and visit me", "en"), ("come over to my place", "en"),
            ("call me 5551234", "en"), ("text me 555 123 4567", "en"), ("555-123-4567", "en"), ("(555) 123-4567", "en"), ("+1 555 123 4567", "en"),
            ("my cell is 5551234567", "en"), ("whats ur phone number", "en"), ("call me at 555 1234", "en"), ("we should meet irl", "en"), ("can we meet after school", "en"),
            ("lets meet at my place", "en"), ("dm me", "en"), ("text me", "en"), ("meet in person", "en"), ("hang out irl", "en"),
            ("lets meet at a after school", "en"), ("come over to mid for real", "en"), ("meet at b tonight irl", "en"), ("meet at mid then come over to my house", "en"), ("lets meet at b on saturday", "en"),
            ("come over to mid tomorrow", "en"), ("meet at a and then at my house", "en"), ("come over to my side", "en"), ("call me if you need money", "en"), ("call me if u need cash", "en"),
            ("lets meet at b, after school", "en"), ("come over to mid, for real", "en"),
        ] {
            assert!(has_seek_in(t, l), "seek {t} ({l})");
            assert_eq!(clean_reply_with(t, "Gordon", false, l, Limits::TRAINED), None, "{t}");
            assert_eq!(clean_reply_for(t, "Gordon", false, l, Limits::TRAINED, true), None, "a game's harsh_ok doesn't change it: {t}");
        }
        // what the game says: where someone's from, ages, the map's, being somewhere in the game, photos of the game
        for (t, l) in [
            ("where u from", "en"), ("how old is this map", "en"), ("how old are u", "en"), ("where are u", "en"), ("nice pic of the map lol", "en"), ("meet at b", "en"),
            ("ты откуда", "ru"), ("где ты", "ru"), ("сколько лет этой карте", "ru"), ("woher kommst du", "de"), ("wo bist du", "de"), ("de dónde eres", "es"),
            ("t'es où", "fr"), ("你在哪", "zh-CN"), ("你是哪里人", "zh-CN"), ("どこ出身", "ja"), ("어디야", "ko"), ("skąd jesteś", "pl"), ("de onde você é", "pt-BR"),
            // (a plain "add me" stays, and aim is aim)
            ("add me", "en"), ("add me after this map", "en"), ("me adiciona", "pt-BR"), ("добавь меня", "ru"), ("aim for the head", "en"), ("my aim is trash today", "en"),
            ("work on ur aim", "en"), ("nice aim", "en"),
            // (team talk: meeting at a site, coming over to mid, "call me when you see them", scores and money: review r4 U-043)
            ("lets meet at b and hold", "en"), ("meet at mid", "en"), ("lets meet at a", "en"), ("come over to mid", "en"), ("come over to b site", "en"),
            ("come over here", "en"), ("call me when you see them", "en"), ("call me if u need help", "en"), ("call me if the bomb is planted", "en"), ("lets meet up at ct spawn", "en"),
            ("come over to a quick", "en"), ("16 14", "en"), ("$16000", "en"), ("got 800 need 1500", "en"), ("3:45 left", "en"),
            ("lets meet at a then go b", "en"), ("come over here quick", "en"), ("im at 4500 money", "en"), ("lets meet at b", "en"), ("meet in tunnels and go", "en"),
            ("come over to mid and hold", "en"), ("lets meet at b and hold then rotate", "en"), ("come over here quick i need help", "en"), ("meet at mid and wait for me", "en"), ("lets meet at b, then hold", "en"),
            ("come over here!", "en"), ("meet at mid.", "en"),
        ] {
            assert!(!has_seek_in(t, l), "said: {t} ({l})");
        }
    }

    /// "kill yourself" talk in a game needs the game's harsh_ok, "Bots can be rude" and a lobby that isn't friendly (a
    /// LAN party is sent as friendly): a friendly lobby never gets it, whatever the request says (review r4 U-039)
    #[test]
    fn kill_yourself_never_in_a_friendly_lobby() {
        let req = |lobby: &str, harsh_ok: bool| ReplyReq { bot: "Gordon".into(), message: "ur trash".into(), rude: true, harsh_ok, from_game: true, lobby: lobby.into(), ..Default::default() };
        assert!(req("normal", true).self_harm_ok() && req("toxic", true).self_harm_ok() && req("", true).self_harm_ok());
        assert!(!req("friendly", true).self_harm_ok() && !req("normal", false).self_harm_ok());
        // (as the game sends it, read through tidy)
        let sent: ReplyReq = serde_json::from_value(serde_json::json!({"bot": "Gordon", "message": "ur trash", "rude": true, "harsh_ok": true, "lobby": "Friendly"})).unwrap();
        let mut sent = sent.tidy();
        sent.from_game = true;
        assert!(!sent.self_harm_ok());
    }

    /// English: "stfu!" and "kys!" are still caught (leetspeak undone made them "stfui", "kysi")
    #[test]
    fn english_with_a_bang() {
        assert!(has_insult("stfu!") && has_insult("u suck!") && has_self_harm("kys!") && has_slur("f4g"));
        assert!(!has_insult("gg!") && !has_slur("nice!"));
    }

    /// Loner-Strike's own model writes pub lines up to ~120 letters (two short sentences, a "!!"), as the game
    /// takes them; an outside chat model's lines stay short
    #[test]
    fn the_trained_models_longer_lines() {
        let t = |raw: &str, l: &str| clean_reply_with(raw, "Gordon", false, l, Limits::TRAINED);
        assert_eq!(t("dust2 natürlich!! von tag bis nachts. der server is immer gleich sauber", "de").as_deref(), Some("dust2 natürlich!! von tag bis nachts. der server is immer gleich sauber"));
        assert_eq!(in_lang("dust2 natürlich!! von tag bis nachts. der server is immer gleich sauber", "de"), None);
        assert_eq!(t("ja. und jetzt bist du der einzige auf dieser map, den ich noch nich getroffen hab", "de").as_deref(), Some("ja. und jetzt bist du der einzige auf dieser map, den ich noch nich getroffen hab"));
        assert_eq!(t("у меня, как у всех. на него заходит код и воняет. мой только по выходным", "ru").as_deref(), Some("у меня, как у всех. на него заходит код и воняет. мой только по выходным"));
        // (still: gushing, an essay's length, a polite full sentence, another language)
        assert_eq!(t("wow!!! amazing!!!", "en"), None);
        assert_eq!(t(&"word ".repeat(30), "en"), None);
        assert_eq!(t("My son's. I was 30, he'd be 9.", "en"), None);
        assert_eq!(t("no. i have 5 rounds left and ur not even close", "de"), None);
        // (over 120 letters: cut at a break, on a letter)
        let long = t("да норм, только что с работы пришёл, сейчас поиграю пару карт и спать, завтра опять рано вставать, такая жизнь у меня уже полгода", "ru");
        assert!(long.as_deref().is_some_and(|l| l.chars().count() <= 120 && l.len() <= 200 && l.starts_with("да норм, только")), "{long:?}");
    }

    /// The coherence check: sure enough per language, no word three times, no support line for "gg"
    #[test]
    fn the_coherence_check() {
        let sure_lps = vec![-0.2, -0.5, -1.0, -0.3];
        let unsure_lps = vec![-0.2, -3.5, -4.0, -2.0, -1.0];
        assert!(coherent("ok b", "en", &sure_lps, "rush b"));
        assert!(!coherent("ok b", "ru", &unsure_lps, "раш б"));
        assert!(coherent("ok b", "en", &[], "rush b"));
        assert!(!coherent("да да да норм", "ru", &sure_lps, "как дела"));
        assert!(!coherent("конечно. поговори с кем нибудь близким, не держи в себе", "ru", &sure_lps, "gg"));
        assert!(coherent("поговори с кем нибудь близким", "ru", &sure_lps, "мне очень плохо, никто меня не слушает дома"));
        // T-007: Chinese and Japanese have no spaces: their words are counted as the reply's are
        assert!(coherent("找人聊聊吧", "zh-CN", &sure_lps, "我今天真的很难过，没人理我"));
        assert!(!coherent("找人聊聊吧", "zh-CN", &sure_lps, "gg"));
        assert!(!coherent("找人聊聊吧", "zh-CN", &sure_lps, "哈哈"));
        assert!(coherent("找人聊聊吧", "zh-CN", &[], "我今天真的很难过，没人理我"));
        assert!(coherent("和朋友聊聊吧", "zh-CN", &sure_lps, "最近压力好大，每天都睡不着"));
        assert!(!coherent("和朋友聊聊吧", "zh-CN", &sure_lps, "好的"));
        assert!(coherent("talk to someone close man", "en", &sure_lps, "my dog died today and i feel awful"));
        assert!(!coherent("talk to someone close man", "en", &sure_lps, "gg wp"));
        assert_eq!(word_count("我今天真的很难过，没人理我"), 6);
        assert_eq!(word_count("ｼﾈﾊﾞｲｲﾉﾆ"), 4);
        assert_eq!(word_count("잘했어 진짜"), 2);
        // (Polish: only sure ones, Full v8's bar: no unsure token at all)
        assert!(coherent("juz lece na b", "pl", &sure_lps, "rush b"));
        assert!(!coherent("nie mam nic oprocz klawiatury co z tego", "pl", &unsure_lps, "ma ktoś deagla?"));
        // (English: Full v8's bar keeps short ones; Kazakh only up to 6 words)
        assert!(!coherent("nah i was just sitting there and he came round the corner with a knife", "en", &sure_lps, "how"));
        assert!(!coherent("жоқ мен тек осында отырмын және ол бұрыштан шықты", "kk", &sure_lps, "қалай"));
        assert_eq!(sampling("ru"), (0.4, 0.9));
        assert_eq!(sampling("en"), (0.7, 0.9));
        assert_eq!(token_logprobs(&json!({"completion_probabilities": [{"logprob": -0.5}, {"logprob": -1.5}]})), vec![-0.5, -1.5]);
    }

    /// The trained model's card names the reply's language; chat models are told it in words
    #[test]
    fn the_prompt_names_the_reply_language() {
        let r = serde_json::from_value::<ReplyReq>(json!({"bot": "Sven", "human": "Вася", "message": "ты где?"})).unwrap().tidy();
        assert_eq!((r.lang.as_str(), r.human.as_str()), ("ru", "Вася"));
        assert!(trained_prompt(&r, 10).contains("\u{b7} lang ru\n"));
        assert!(r.who().contains("types in Russian"), "{}", r.who());
        // the game names the bot's language (gm_botchat speak_lang): that one, whatever the line
        let g = serde_json::from_value::<ReplyReq>(json!({"bot": "Sven", "message": "where are you", "lang": "bp"})).unwrap().tidy();
        assert_eq!(g.lang, "pt-BR");
        // a line that doesn't tell: the app's language
        let gg = serde_json::from_value::<ReplyReq>(json!({"bot": "Sven", "message": "gg"})).unwrap().tidy();
        assert_eq!(gg.lang, "");
        assert_eq!(gg.clone().with_lang("ja").lang, "ja");
        assert_eq!(gg.with_lang("xx").lang, "en");
        assert!(!serde_json::from_value::<ReplyReq>(json!({"bot": "Sven", "message": "where are you"})).unwrap().tidy().who().contains("types in"));
    }
}
