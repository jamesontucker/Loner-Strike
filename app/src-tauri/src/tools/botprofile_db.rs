//! Reading a Counter-Strike / Condition Zero BotProfile.db for Bot people's import.
//!
//! The format is the game's own (ReGameDLL bot_profile.cpp, BotProfileManager::Init): a
//! `Default` block, `Template <name>` blocks, then one block per bot, `<template>+<template> <name>`,
//! each block a list of `Attribute = value` up to `End`. `//` starts a comment. A bot starts from
//! Default, then takes from each template in order what that template set to something other
//! than Default (BotProfile::Inherit), then its own lines. The first WeaponPreference in a block
//! starts its list again; `none` empties it. `Difficulty = HARD+EXPERT` is a set.
//!
//! The game itself is strict (spaces around every `=`, every template named must exist, every
//! block ends with End, or the whole file stops loading). Files people share aren't always:
//! here `Skill=50`, `;` and `#` comment lines, a missing End, an unknown template and CS:GO's extra
//! attributes are read anyway and each one is told as a note.
//!
//! How each field becomes a named bot (Bot people's [people] line, gm_people) is `map_bot`:
//! - Skill -> aim, the inverse of Career's profile_skill (night.rs): aim = 60 + (Skill - 60) / 1.6,
//!   so Skill 100 is aim 85 (a sharp pub regular, gm_humanbots' best person) and Skill 0 is aim 23.
//! - ReactionTime -> reflexes: 0.3 s (the game's Default) is 50, every 0.1 s quicker 25 more
//!   (0.2 s is 75), every 0.1 s slower 25 less; 5 to 95.
//! - Aggression and Teamwork (0-100) as they are, when the file gives them beyond Default.
//! - The first WeaponPreference: a sniper rifle makes an AWPer, a shotgun, the M249 or the shield
//!   an odd-gun fan, the knife a knifer (their play style). Other guns: no style.
//! - Not used, and why, in `UNUSED`: Difficulty, Cost, AttackDelay, VoicePitch, Skin, Team,
//!   VoiceBank, the rest of the gun list, templates as such, CS:GO's aim-focus fields.

use super::people::{Fixed, Pair};
use serde::Serialize;

pub const MAX_TEXT: usize = 1 << 20;
const MAX_BOTS: usize = 2000;

/// What one block sets (None: not set here)
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Attrs {
    pub skill: Option<f32>,
    pub aggression: Option<f32>,
    pub reaction: Option<f32>,
    pub attack_delay: Option<f32>,
    pub teamwork: Option<f32>,
    /// None: not set; Some(empty): `none`
    pub weapons: Option<Vec<String>>,
    pub cost: Option<i32>,
    pub difficulty: Option<Vec<String>>,
    pub pitch: Option<i32>,
    pub skin: Option<String>,
    pub team: Option<String>,
    pub voicebank: Option<String>,
    /// attributes the game doesn't know (CS:GO's AimFocusInitial, Rank...)
    pub unknown: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Block {
    pub name: String,
    pub templates: Vec<String>,
    pub line: usize,
    pub attrs: Attrs,
}

/// A note about the file: `line` 0 is the whole file. `strict`: the game itself would stop
/// reading the file there (Loner-Strike reads on).
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Note {
    pub line: usize,
    pub text: String,
    pub strict: bool,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct File {
    pub default: Attrs,
    pub templates: Vec<Block>,
    pub bots: Vec<Block>,
    pub notes: Vec<Note>,
    pub voicebanks: Vec<String>,
    pub skins: Vec<String>,
}

/// A bot as the game would have it: every field worked out (Default, templates, its own).
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Resolved {
    pub skill: f32,
    pub aggression: f32,
    pub reaction: f32,
    pub attack_delay: f32,
    pub teamwork: f32,
    pub weapons: Vec<String>,
    pub cost: i32,
    pub difficulty: Vec<String>,
    pub pitch: i32,
    pub skin: String,
    pub team: String,
    /// which of aggression / teamwork the file gives this bot beyond Default
    pub aggression_given: bool,
    pub teamwork_given: bool,
    pub unknown: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
struct Tok {
    text: String,
    line: usize,
    quoted: bool,
}

const ATTRS: [&str; 14] = ["Skill", "Aggression", "ReactionTime", "AttackDelay", "Teamwork", "WeaponPreference", "Cost", "Difficulty", "VoicePitch", "VoiceBank", "Skin", "Team", "Rank", "Model"];
/// CS:GO's bot profile fields: read past, not used (and said so once)
const CSGO: [&str; 14] = ["AimFocusInitial", "AimFocusDecay", "AimFocusOffsetScale", "AimfocusInterval", "AimFocusInterval", "LookAngleMaxAccelNormal", "LookAngleStiffnessNormal", "LookAngleDampingNormal", "LookAngleMaxAccelAttacking", "LookAngleStiffnessAttacking", "LookAngleDampingAttacking", "Rank", "LookAngleMaxAccel", "LookAngleStiffness"];
pub const DIFFICULTIES: [&str; 4] = ["EASY", "NORMAL", "HARD", "EXPERT"];

fn is_attr(t: &str) -> bool {
    ATTRS.iter().chain(CSGO.iter()).any(|a| a.eq_ignore_ascii_case(t)) || t.starts_with("AimFocus") || t.starts_with("LookAngle")
}

/// Words, the way the game's SharedParse splits them (whitespace; "quoted" names; // comments),
/// plus what shared files do: `a=b` split at the `=`, `;`/`#` comment lines.
fn tokens(text: &str, notes: &mut Vec<Note>) -> Vec<Tok> {
    let mut out = Vec::new();
    let mut said_eq = false;
    let mut said_semi = false;
    for (i, raw) in text.trim_start_matches('\u{feff}').lines().enumerate() {
        let line = i + 1;
        let t = raw.trim_start();
        if (t.starts_with(';') || t.starts_with('#')) && !t.starts_with("//") {
            if !said_semi {
                notes.push(Note { line, text: crate::i18n::Msg::new("tools.botprofile.comments", "Lines starting with ; or # are read as notes here; the game would read them as words.").en(), strict: true });
                said_semi = true;
            }
            continue;
        }
        let b = raw.as_bytes();
        let mut k = 0;
        while k < b.len() {
            let c = b[k];
            if c <= b' ' {
                k += 1;
                continue;
            }
            if c == b'/' && b.get(k + 1) == Some(&b'/') {
                break;
            }
            if c == b'"' {
                let start = k + 1;
                let end = raw[start..].find('"').map(|e| start + e).unwrap_or(b.len());
                out.push(Tok { text: raw[start..end].to_string(), line, quoted: true });
                k = end + 1;
                continue;
            }
            let start = k;
            while k < b.len() && b[k] > b' ' && !(b[k] == b'/' && b.get(k + 1) == Some(&b'/')) {
                k += 1;
            }
            let word = &raw[start..k];
            // Skill=50, Skill= 50, Skill =50
            if word.len() > 1 && word.contains('=') {
                if !said_eq {
                    notes.push(Note { line, text: crate::i18n::Msg::new("tools.botprofile.equalsSpaces", "\"{{word}}\" has no spaces around the =; read anyway (the game needs \"a = b\").").arg("word", &word).en(), strict: true });
                    said_eq = true;
                }
                let (a, v) = word.split_once('=').unwrap_or((word, ""));
                if !a.is_empty() {
                    out.push(Tok { text: a.into(), line, quoted: false });
                }
                out.push(Tok { text: "=".into(), line, quoted: false });
                if !v.is_empty() {
                    out.push(Tok { text: v.into(), line, quoted: false });
                }
            } else {
                out.push(Tok { text: word.into(), line, quoted: false });
            }
        }
    }
    out
}

fn num(s: &str) -> Option<f32> {
    // (atof: a number at the start, the rest ignored: "0.25s" is 0.25)
    let t = s.trim();
    let end = t.char_indices().find(|&(i, c)| !(c.is_ascii_digit() || c == '.' || ((c == '-' || c == '+') && i == 0))).map(|(i, _)| i).unwrap_or(t.len());
    t[..end].parse::<f32>().ok()
}

fn set(a: &mut Attrs, key: &str, val: &str, first_weapon: &mut bool, line: usize, notes: &mut Vec<Note>) {
    let k = key.to_ascii_lowercase();
    let bad = |notes: &mut Vec<Note>| notes.push(Note { line, text: crate::i18n::Msg::new("tools.botprofile.notNumber", "{{key}} = {{value}} isn't a number; left as it was.").arg("key", &key).arg("value", &val).en(), strict: false });
    match k.as_str() {
        "skill" | "aggression" | "reactiontime" | "attackdelay" | "teamwork" => {
            let Some(v) = num(val) else { return bad(notes) };
            match k.as_str() {
                "skill" => a.skill = Some(v),
                "aggression" => a.aggression = Some(v),
                "reactiontime" => a.reaction = Some(v),
                "attackdelay" => a.attack_delay = Some(v),
                _ => a.teamwork = Some(v),
            }
        }
        "cost" | "voicepitch" => {
            let Some(v) = num(val) else { return bad(notes) };
            if k == "cost" {
                a.cost = Some(v as i32);
            } else {
                a.pitch = Some(v as i32);
            }
        }
        "weaponpreference" => {
            let list = a.weapons.get_or_insert_with(Vec::new);
            if *first_weapon {
                list.clear();
                *first_weapon = false;
            }
            if val.eq_ignore_ascii_case("none") {
                list.clear();
            } else if list.len() < 16 {
                list.push(val.to_ascii_lowercase());
            }
        }
        "difficulty" => {
            let mut set = Vec::new();
            for d in val.split('+') {
                match DIFFICULTIES.iter().find(|x| x.eq_ignore_ascii_case(d.trim())) {
                    Some(x) => {
                        if !set.contains(&x.to_string()) {
                            set.push(x.to_string())
                        }
                    }
                    None => notes.push(Note { line, text: crate::i18n::Msg::new("tools.botprofile.badDifficulty", "\"{{value}}\" isn't a difficulty (EASY, NORMAL, HARD or EXPERT).").arg("value", &d).en(), strict: false }),
                }
            }
            a.difficulty = Some(set);
        }
        "skin" => a.skin = Some(val.to_string()),
        "team" => a.team = Some(val.to_ascii_uppercase()),
        "voicebank" => a.voicebank = Some(val.to_string()),
        _ => {
            if !a.unknown.iter().any(|u| u.eq_ignore_ascii_case(key)) {
                a.unknown.push(key.to_string());
            }
        }
    }
}

/// Reads a BotProfile.db. Never fails: what it couldn't read is in the notes.
pub fn parse(text: &str) -> File {
    let mut f = File::default();
    let mut notes = Vec::new();
    if text.len() > MAX_TEXT {
        f.notes.push(Note { line: 0, text: crate::i18n::Msg::new("tools.botprofile.tooBig", "The file is over 1 MB: that's not a bot profile.").en(), strict: false });
        return f;
    }
    let toks = tokens(text, &mut notes);
    let mut i = 0;
    let mut unknown_said = false;
    let mut said_csgo = false;
    while i < toks.len() {
        let t = &toks[i];
        let line = t.line;
        let word = t.text.clone();
        i += 1;
        if word.eq_ignore_ascii_case("VoiceBank") {
            if let Some(v) = toks.get(i) {
                f.voicebanks.push(v.text.clone());
                i += 1;
            }
            continue;
        }
        // a custom skin: Skin <name> Model = <model> End
        if word.eq_ignore_ascii_case("Skin") && !t.quoted {
            if let Some(n) = toks.get(i) {
                f.skins.push(n.text.clone());
            }
            while i < toks.len() && !toks[i].text.eq_ignore_ascii_case("End") {
                i += 1;
            }
            i += 1;
            continue;
        }
        let is_default = word.eq_ignore_ascii_case("Default") && !t.quoted;
        let is_template = word.eq_ignore_ascii_case("Template") && !t.quoted;
        let (name, templates) = if is_default {
            (String::new(), vec![])
        } else if is_template {
            let Some(n) = toks.get(i) else {
                notes.push(Note { line, text: crate::i18n::Msg::new("tools.botprofile.templateNoName", "The file ends after \"Template\" with no name.").en(), strict: true });
                break;
            };
            i += 1;
            (n.text.clone(), vec![])
        } else {
            // "<templates> <name>"; a bot with only a name ("Bob" then attributes) is read as such
            let next_is_attr = toks.get(i).is_some_and(|n| is_attr(&n.text)) && toks.get(i + 1).is_some_and(|n| n.text == "=");
            if next_is_attr || toks.get(i).is_none() {
                notes.push(Note { line, text: crate::i18n::Msg::new("tools.botprofile.noTemplate", "{{word}} has no template in front of the name; the game would read {{word}} as a template and stop.").arg("word", &word).en(), strict: true });
                (word.clone(), vec![])
            } else {
                let n = toks[i].text.clone();
                i += 1;
                (n, word.split('+').filter(|s| !s.is_empty()).map(String::from).collect())
            }
        };
        let mut attrs = Attrs::default();
        let mut first_weapon = true;
        let mut ended = false;
        while i < toks.len() {
            let k = &toks[i];
            if k.text.eq_ignore_ascii_case("End") && !k.quoted {
                i += 1;
                ended = true;
                break;
            }
            // the next block started with no End before it
            if toks.get(i + 1).is_none_or(|n| n.text != "=") {
                notes.push(Note { line: k.line, text: crate::i18n::Msg::new("tools.botprofile.noEndBefore", "{{name}} has no End before line {{line}}; read up to there.").arg("name", if name.is_empty() { "Default" } else { &name }).arg("line", k.line).en(), strict: true });
                break;
            }
            let key = k.text.clone();
            let val = toks.get(i + 2).map(|v| v.text.clone()).unwrap_or_default();
            if CSGO.iter().any(|c| c.eq_ignore_ascii_case(&key)) || key.starts_with("AimFocus") || key.starts_with("LookAngle") {
                if !said_csgo {
                    notes.push(Note { line: k.line, text: crate::i18n::Msg::new("tools.botprofile.csgoFields", "{{key}} and the other aim-focus and look-angle fields come from Counter-Strike: Global Offensive's bot profile; CS 1.6 and Condition Zero bots don't have them, so they aren't used.").arg("key", &key).en(), strict: true });
                    said_csgo = true;
                }
            } else {
                let before = attrs.unknown.len();
                set(&mut attrs, &key, &val, &mut first_weapon, k.line, &mut notes);
                if attrs.unknown.len() > before && !unknown_said {
                    notes.push(Note { line: k.line, text: crate::i18n::Msg::new("tools.botprofile.unknownField", "\"{{key}}\" isn't a bot profile field; it's left out.").arg("key", &key).en(), strict: false });
                    unknown_said = true;
                }
            }
            i += 3;
        }
        if !ended && i >= toks.len() {
            notes.push(Note { line, text: crate::i18n::Msg::new("tools.botprofile.noEnd", "{{name}} has no End at the end of the file.").arg("name", if name.is_empty() { "Default" } else { &name }).en(), strict: true });
        }
        if is_default {
            f.default = attrs;
        } else if is_template {
            f.templates.push(Block { name, templates, line, attrs });
        } else if f.bots.len() < MAX_BOTS {
            for tp in &templates {
                if !f.templates.iter().any(|x| x.name.eq_ignore_ascii_case(tp)) {
                    notes.push(Note { line, text: crate::i18n::Msg::new("tools.botprofile.missingTemplate", "{{name}} uses the template {{template}}, which isn't in the file (or comes after it); the game would stop reading here. Its own lines are used.").arg("name", &name).arg("template", &tp).en(), strict: true });
                }
            }
            if f.bots.iter().any(|b| b.name.eq_ignore_ascii_case(&name)) {
                notes.push(Note { line, text: crate::i18n::Msg::new("tools.botprofile.twice", "{{name}} is in the file twice; the first one is used.").arg("name", &name).en(), strict: false });
                continue;
            }
            f.bots.push(Block { name, templates, line, attrs });
        }
    }
    if f.bots.is_empty() {
        notes.push(Note { line: 0, text: crate::i18n::Msg::new("tools.botprofile.noBots", "There are no bots in this file (only a Default block and templates, or nothing the game reads). Is it a BotProfile.db?").en(), strict: false });
    }
    // (a file of junk would say the same thing thousands of times)
    if notes.len() > 40 {
        let more = notes.len() - 40;
        notes.truncate(40);
        notes.push(Note { line: 0, text: crate::i18n::Msg::plural("tools.botprofile.more", "And {{count}} more note like these.", "And {{count}} more notes like these.").count(more).en(), strict: false });
    }
    f.notes = notes;
    f
}

/// The game's Default when the file has no Default block (ReGameDLL's BotProfile constructor
/// values, and the stock file's Default)
fn base() -> Resolved {
    Resolved { skill: 50.0, aggression: 50.0, reaction: 0.3, attack_delay: 0.0, teamwork: 75.0, weapons: vec![], cost: 0, difficulty: vec!["NORMAL".into()], pitch: 100, skin: "0".into(), team: "ANY".into(), aggression_given: false, teamwork_given: false, unknown: vec![] }
}

fn apply(r: &mut Resolved, a: &Attrs) {
    if let Some(v) = a.skill {
        r.skill = v;
    }
    if let Some(v) = a.aggression {
        r.aggression = v;
    }
    if let Some(v) = a.reaction {
        r.reaction = v;
    }
    if let Some(v) = a.attack_delay {
        r.attack_delay = v;
    }
    if let Some(v) = a.teamwork {
        r.teamwork = v;
    }
    if let Some(v) = &a.weapons {
        r.weapons = v.clone();
    }
    if let Some(v) = a.cost {
        r.cost = v;
    }
    if let Some(v) = &a.difficulty {
        r.difficulty = v.clone();
    }
    if let Some(v) = a.pitch {
        r.pitch = v;
    }
    if let Some(v) = &a.skin {
        r.skin = v.clone();
    }
    if let Some(v) = &a.team {
        r.team = v.clone();
    }
    for u in &a.unknown {
        if !r.unknown.contains(u) {
            r.unknown.push(u.clone());
        }
    }
}

/// A bot as the game works it out (Default, then each template's non-Default values, then its own)
pub fn resolve(f: &File, b: &Block) -> Resolved {
    let mut d = base();
    apply(&mut d, &f.default);
    let mut r = d.clone();
    for tp in &b.templates {
        let Some(t) = f.templates.iter().find(|x| x.name.eq_ignore_ascii_case(tp)) else { continue };
        // the template as the game holds it (Default + its lines), then Inherit: only what differs
        let mut tr = d.clone();
        apply(&mut tr, &t.attrs);
        if tr.skill != d.skill {
            r.skill = tr.skill;
        }
        if tr.aggression != d.aggression {
            r.aggression = tr.aggression;
            r.aggression_given = true;
        }
        if tr.teamwork != d.teamwork {
            r.teamwork = tr.teamwork;
            r.teamwork_given = true;
        }
        if tr.weapons.len() != d.weapons.len() {
            r.weapons = tr.weapons.clone();
        }
        if tr.cost != d.cost {
            r.cost = tr.cost;
        }
        if tr.skin != d.skin {
            r.skin = tr.skin.clone();
        }
        if tr.difficulty != d.difficulty {
            r.difficulty = tr.difficulty.clone();
        }
        if tr.pitch != d.pitch {
            r.pitch = tr.pitch;
        }
        if tr.reaction != d.reaction {
            r.reaction = tr.reaction;
        }
        if tr.attack_delay != d.attack_delay {
            r.attack_delay = tr.attack_delay;
        }
        if tr.team != d.team {
            r.team = tr.team.clone();
        }
        for u in tr.unknown {
            if !r.unknown.contains(&u) {
                r.unknown.push(u);
            }
        }
    }
    r.aggression_given |= b.attrs.aggression.is_some();
    r.teamwork_given |= b.attrs.teamwork.is_some();
    apply(&mut r, &b.attrs);
    r
}

/// Skill (0-100) as aim: the inverse of Career's profile_skill (60 + (aim - 60) * 1.6)
pub fn aim_for(skill: f32) -> u8 {
    (60.0 + (skill.clamp(0.0, 100.0) - 60.0) / 1.6).round().clamp(0.0, 100.0) as u8
}

/// ReactionTime (seconds) as reflexes: 0.3 s is 50, 25 per 0.1 s
pub fn reflexes_for(reaction: f32) -> u8 {
    (50.0 + (0.3 - reaction) * 250.0).round().clamp(5.0, 95.0) as u8
}

/// The play style the first gun on the list means ("" none)
pub fn style_for(weapons: &[String]) -> &'static str {
    match weapons.first().map(String::as_str) {
        Some("awp" | "scout" | "sg550" | "g3sg1") => "awper",
        Some("m3" | "xm1014" | "m249" | "shield") => "weirdgun",
        Some("knife") => "knifer",
        _ => "",
    }
}

/// The named bot a profile becomes
pub fn map_bot(name: &str, r: &Resolved) -> Fixed {
    let style = style_for(&r.weapons);
    Fixed {
        name: name.trim().to_string(),
        arch: "-".into(),
        traits: if style.is_empty() { vec![] } else { vec![Pair { key: "style".into(), value: style.into() }] },
        aim: Some(aim_for(r.skill)),
        reflexes: Some(reflexes_for(r.reaction)),
        aggression: r.aggression_given.then(|| r.aggression.round().clamp(0.0, 100.0) as u8),
        teamwork: r.teamwork_given.then(|| r.teamwork.round().clamp(0.0, 100.0) as u8),
        sex: String::new(),
        voice: String::new(),
        micspam: String::new(),
        other: vec![],
    }
}

/// How people know a bot by its aim (gm_people align_skill)
pub fn level(aim: u8) -> &'static str {
    match aim {
        0..=49 => "newbie",
        50..=64 => "average",
        65..=77 => "good",
        _ => "pro",
    }
}

/// What a BotProfile.db has that named bots don't take, and why (shown with every import)
pub const UNUSED: [(&str, &str); 9] = [
    ("Difficulty", "Which bot_difficulty a bot joins at. Loner-Strike picks bots by the bot style (Pub, Veterans, Newbie...), so it isn't used: their Skill already says how good they are."),
    ("Cost", "How much a bot likes to spend. Buying follows the bot style and the round's money."),
    ("AttackDelay", "A pause before a bot's first shot. How quickly a named bot shoots comes from its reflexes (from ReactionTime)."),
    ("WeaponPreference", "Only the first gun carries over, as a play style: a sniper rifle makes an AWPer, a shotgun, the M249 or the shield an odd-gun fan, the knife a knifer. Which other guns they buy follows the bot style's profile."),
    ("VoicePitch", "Every Loner-Strike bot has its own voice, picked from who it is, so the pitch isn't used."),
    ("Skin", "Player models come from Skins & models, not the bot profile."),
    ("Team", "Bots join whichever side needs a player."),
    ("VoiceBank", "Condition Zero's radio voices; Loner-Strike's bots talk in their own voices."),
    ("Templates", "Building blocks the file's bots share (skill tiers, gun lists). Each bot gets its templates' values already folded in, so templates don't become kinds of people: kinds are about how someone talks and behaves, which a bot profile doesn't describe. That part is worked out from the name, as for any regular."),
];

/// UNUSED's reasons as messages (the same English): the import's "why" gets its key
#[allow(dead_code)]
const UNUSED_TEXTS: [crate::i18n::Msg; 9] = [
    crate::i18n::Msg::new("tools.botprofile.unused.difficulty", "Which bot_difficulty a bot joins at. Loner-Strike picks bots by the bot style (Pub, Veterans, Newbie...), so it isn't used: their Skill already says how good they are."),
    crate::i18n::Msg::new("tools.botprofile.unused.cost", "How much a bot likes to spend. Buying follows the bot style and the round's money."),
    crate::i18n::Msg::new("tools.botprofile.unused.attackDelay", "A pause before a bot's first shot. How quickly a named bot shoots comes from its reflexes (from ReactionTime)."),
    crate::i18n::Msg::new("tools.botprofile.unused.weaponPreference", "Only the first gun carries over, as a play style: a sniper rifle makes an AWPer, a shotgun, the M249 or the shield an odd-gun fan, the knife a knifer. Which other guns they buy follows the bot style's profile."),
    crate::i18n::Msg::new("tools.botprofile.unused.voicePitch", "Every Loner-Strike bot has its own voice, picked from who it is, so the pitch isn't used."),
    crate::i18n::Msg::new("tools.botprofile.unused.skin", "Player models come from Skins & models, not the bot profile."),
    crate::i18n::Msg::new("tools.botprofile.unused.team", "Bots join whichever side needs a player."),
    crate::i18n::Msg::new("tools.botprofile.unused.voiceBank", "Condition Zero's radio voices; Loner-Strike's bots talk in their own voices."),
    crate::i18n::Msg::new("tools.botprofile.unused.templates", "Building blocks the file's bots share (skill tiers, gun lists). Each bot gets its templates' values already folded in, so templates don't become kinds of people: kinds are about how someone talks and behaves, which a bot profile doesn't describe. That part is worked out from the name, as for any regular."),
];

#[cfg(test)]
mod tests {
    use super::*;

    /// Written for these tests in the shape of the stock Condition Zero file (Default, gun and
    /// skill templates, "Tier+Guns Name" bots) with what shared files do to it (also the UI's
    /// fixture: a BOM, CRLF, tabs and spaces, Skill=99, a ; note, a quoted name, CS:GO fields)
    const SHAPED: &str = include_str!("../../../ui/tests/fixtures/people/shared-BotProfile.db");

    #[test]
    fn the_stock_shape_and_what_shared_files_do() {
        let f = parse(SHAPED);
        assert_eq!(f.templates.iter().map(|t| t.name.as_str()).collect::<Vec<_>>(), ["Rifle", "Sniper", "Elite", "Easy"]);
        assert_eq!(f.bots.iter().map(|b| b.name.as_str()).collect::<Vec<_>>(), ["Cliffe", "Yogi", "[Clan] Ace", "Ghost", "Bob", "Last"]);
        let r = |n: &str| resolve(&f, f.bots.iter().find(|b| b.name == n).unwrap());
        // Elite+Rifle: the template's skill, the guns from Rifle, its own pitch
        let c = r("Cliffe");
        assert_eq!((c.skill, c.aggression, c.reaction, c.cost, c.pitch), (100.0, 100.0, 0.2, 4, 95));
        assert_eq!(c.weapons, ["m4a1", "ak47"]);
        assert_eq!(c.difficulty, ["EXPERT"]);
        assert!(c.aggression_given && !c.teamwork_given);
        let m = map_bot("Cliffe", &c);
        assert_eq!((m.aim, m.reflexes, m.aggression, m.teamwork), (Some(85), Some(75), Some(100), None));
        assert!(m.traits.is_empty());
        assert_eq!(level(85), "pro");
        // odd spacing and Skill=99 without spaces; the Sniper template makes an AWPer
        let y = map_bot("Yogi", &r("Yogi"));
        assert_eq!((y.aim, y.reflexes, y.aggression), (Some(23), Some(5), Some(20)));
        assert_eq!(y.traits, vec![Pair { key: "style".into(), value: "awper".into() }]);
        assert_eq!(r("Yogi").pitch, 99);
        // a quoted name with a tag; its own first gun starts the list again; Teamwork given
        let a = r("[Clan] Ace");
        assert_eq!(a.weapons, ["m3"]);
        let am = map_bot("[Clan] Ace", &a);
        assert_eq!((am.teamwork, am.traits[0].value.as_str()), (Some(40), "weirdgun"));
        // an unknown template is skipped, CS:GO fields read past
        assert_eq!(r("Ghost").skill, 70.0);
        assert_eq!(r("Ghost").weapons, ["m4a1", "ak47"]);
        // a bot with no template; a twice-named bot keeps the first; a missing End at the end
        assert_eq!(r("Bob").skill, 30.0);
        assert_eq!(r("Last").skill, 10.0);
        let said = |w: &str| f.notes.iter().any(|n| n.text.contains(w));
        assert!(said("no spaces around"), "{:?}", f.notes);
        assert!(said("Lines starting with ;"));
        assert!(said("Nope"));
        assert!(said("Global Offensive"));
        assert!(said("Bob has no template"));
        assert!(said("Cliffe is in the file twice"));
        assert!(said("Last has no End"));
    }

    #[test]
    fn numbers_map_as_documented() {
        // Career's profile_skill(aim) = 60 + (aim - 60) * 1.6 comes back to the same Skill
        for aim in [40u8, 55, 60, 72, 85] {
            let skill = 60.0 + (aim as f32 - 60.0) * 1.6;
            assert_eq!(aim_for(skill), aim);
        }
        assert_eq!((reflexes_for(0.3), reflexes_for(0.2), reflexes_for(0.4), reflexes_for(0.05), reflexes_for(2.0)), (50, 75, 25, 95, 5));
        assert_eq!(style_for(&["scout".into()]), "awper");
        assert_eq!(style_for(&["p90".into()]), "");
        assert_eq!(style_for(&[]), "");
    }

    #[test]
    fn loner_strikes_own_profile_and_a_career_night_read() {
        // the CS 1.6 BotProfile.db Loner-Strike writes, and a style file made from it
        let own = crate::setup::botprofile::generate();
        let f = parse(&own);
        assert!(f.bots.len() > 100, "{}", f.bots.len());
        assert!(f.notes.is_empty(), "{:?}", f.notes);
        let first = resolve(&f, &f.bots[0]);
        assert!(first.skill >= 25.0 && !first.weapons.is_empty());
        let style = crate::setup::botprofile::builtin_styles().into_iter().find(|s| s.name == "Veterans").unwrap();
        let shaped = crate::setup::botprofile::reshape(&own, &style, crate::setup::botprofile::Flavour::ALL[0], 27015);
        let g = parse(&shaped);
        assert_eq!(g.bots.len(), f.bots.len());
        assert!(g.notes.iter().all(|n| !n.strict), "{:?}", g.notes);
    }

    #[test]
    fn junk_is_told_not_crashed_on() {
        for t in ["", "End End End", "Template", "Default\nSkill = = =\n", "x+y", "\"unterminated", "Skill = 50", &"a ".repeat(5000)] {
            let f = parse(t);
            assert!(f.bots.len() <= MAX_BOTS);
            let _ = f.bots.iter().map(|b| resolve(&f, b)).count();
        }
        assert!(parse("Default\nEnd\n").notes.iter().any(|n| n.text.contains("no bots")));
        assert!(parse(&"x".repeat(MAX_TEXT + 1)).notes[0].text.contains("1 MB"));
    }

    /// Real files from the wild, when they're on this computer (LS_BOTPROFILE_SAMPLES: a folder of
    /// .db files: the stock Condition Zero BotProfile.db and BotCampaignProfile.db, shared
    /// community ones). Not in the repository: they're Valve's or other people's.
    #[test]
    #[ignore]
    fn real_files_from_the_wild() {
        let Ok(dir) = std::env::var("LS_BOTPROFILE_SAMPLES") else { return };
        let mut seen = 0;
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            let p = e.path();
            if p.extension().and_then(|x| x.to_str()).is_none_or(|x| !x.eq_ignore_ascii_case("db")) {
                continue;
            }
            let text = crate::sys::read_latin1(&p).unwrap();
            let f = parse(&text);
            let bots: Vec<_> = f.bots.iter().map(|b| (b.name.clone(), resolve(&f, b))).collect();
            println!("{}: {} templates, {} bots, {} notes", p.display(), f.templates.len(), bots.len(), f.notes.len());
            for n in &f.notes {
                println!("  line {}: {}{}", n.line, n.text, if n.strict { " (the game: stops)" } else { "" });
            }
            for (n, r) in bots.iter().take(3) {
                let m = map_bot(n, r);
                println!("  {n}: skill {} rt {} -> aim {:?} reflexes {:?} aggression {:?} style {:?}", r.skill, r.reaction, m.aim, m.reflexes, m.aggression, m.traits);
            }
            assert!(!bots.is_empty(), "{}", p.display());
            seen += 1;
        }
        assert!(seen > 0);
    }
}
