//! Custom players and shareable rosters (CAREER-PLAN.md 5, Slice 8): players and clans are just
//! files, so people can make them, share them and bring them into a career.
//!
//! - `.lsplayer` (JSON): a name, country, age, position, gun, traits, a bio, a voice pitch and
//!   stats from a **point budget** (`BUDGET` over aim, reflexes, nerve, teamwork and utility, each
//!   20-95), so a shared player is never a superman. Aggression is a style, not a skill: free.
//! - `.lsroster`: a clan (name, tag, home region, crest colors) and 5-7 players.
//! - Into a career: a roster as your starting clan, as a rival clan (it takes a league place from
//!   next season), or its players (and single players) as tryout candidates.
//! - Nothing real ships: no real players' names in what the app makes; people may make their own.

use super::save::{Career, Clan, Player, Stats};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// What a player's five skills may add up to (an average of 68)
pub const BUDGET: u32 = 340;
pub const MIN_STAT: u8 = 20;
pub const MAX_STAT: u8 = 95;
pub const POSITIONS: &[&str] = &["entry", "awp", "support", "lurk", "anchor"];
pub const GUNS: &[&str] = &["ak47", "m4a1", "awp", "mp5", "galil", "famas", "deagle"];

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct PlayerFile {
    pub format: String,
    pub version: u32,
    pub name: String,
    pub country: String,
    pub age: u8,
    pub pos: String,
    pub gun: String,
    pub traits: String,
    pub bio: String,
    pub pitch: u8,
    pub stats: Stats,
    /// "f" or "m" ("" : the career's Men <-> Women slider decides)
    pub gender: String,
    /// gm_people's archetype (a bot friend's frozen person; "" : rolled from the name)
    #[serde(skip_serializing_if = "String::is_empty")]
    pub arch: String,
    /// a voice pack name when the voice pack is installed ("" none; budget::valid_voice)
    pub voice: String,
    /// the person's real name, besides the handle (league files: custom.rs; "" none)
    #[serde(skip_serializing_if = "String::is_empty")]
    pub real: String,
    /// his key in a league file (custom.rs: an edit keeps his history by it; "" none)
    #[serde(skip_serializing_if = "String::is_empty")]
    pub key: String,
    /// the mic habit set on the card: "loves", "sometimes" or "rarely" ("" worked out from who he is:
    /// botvoice::mic_habit)
    #[serde(skip_serializing_if = "String::is_empty")]
    pub mic: String,
    /// mic spam set on the card: "never", "music" or "sound" ("" by personality: gm_botvoice's traits)
    #[serde(skip_serializing_if = "String::is_empty")]
    pub micspam: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct ClanFile {
    pub name: String,
    pub tag: String,
    pub region: String,
    pub colors: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct RosterFile {
    pub format: String,
    pub version: u32,
    pub clan: ClanFile,
    pub players: Vec<PlayerFile>,
}

fn clean_text(s: &str, max: usize) -> String {
    super::night::safe_name(s).trim().chars().filter(|c| !c.is_control()).take(max).collect()
}

/// A player from a file, made fair: the name cleaned, the stats in range and within the budget
/// (over it, every skill is cut by the same share), the rest kept to what the game knows
pub fn player_from(f: &PlayerFile, id: &str, clan: &str) -> Result<Player, String> {
    player_from_as(f, id, clan, true)
}

/// The same, with the points budget (`capped`) or without it (a Custom world's league files keep
/// their numbers: custom.rs)
/// (v8) The ages an age= trait stands for (gm_people's kid, teen, adult, old), youngest first: (band, lowest, highest,
/// the usual one)
const AGE_TRAITS: [(&str, u8, u8, u8); 4] = [("kid", 13, 14, 14), ("teen", 15, 19, 16), ("adult", 20, 34, 25), ("old", 35, 60, 38)];

fn band(name: &str) -> &'static (&'static str, u8, u8, u8) {
    AGE_TRAITS.iter().find(|(k, ..)| *k == name).unwrap_or(&AGE_TRAITS[1])
}

/// (v8) What a card's traits say of its age, read as the AI's safety backups read a card (reply.rs written_age,
/// child_words, teen_words), on the raw traits, anything unclear going toward the younger: the youngest band named
/// and the youngest age written. Every age= token, any case: a number (1-14 a kid, 15-17 a teen, and that age), a band,
/// a child or teen word; one it doesn't understand counts as a teen
fn age_band(traits: &str) -> (Option<&'static str>, Option<u8>) {
    use crate::smartchat::reply::{child_words, teen_words, written_age};
    let mut bands: Vec<&'static str> = Vec::new();
    let mut num = written_age(traits).filter(|n| *n < 18);
    for t in traits.split_whitespace() {
        let Some((k, v)) = t.split_once('=') else { continue };
        if !k.eq_ignore_ascii_case("age") {
            continue;
        }
        let v: String = v.chars().filter(|c| c.is_alphanumeric()).collect::<String>().to_lowercase();
        if let Ok(n) = v.parse::<u8>() {
            if (1..18).contains(&n) {
                num = Some(num.map_or(n, |m| m.min(n)));
            } else if n >= 18 {
                bands.push(if n >= 35 { "old" } else if n >= 20 { "adult" } else { "teen" });
            } else {
                bands.push("teen");
            }
        } else if let Some((b, ..)) = AGE_TRAITS.iter().find(|(b, ..)| *b == v) {
            bands.push(b);
        } else if child_words(&v) {
            bands.push("kid");
        } else {
            // (a teen word, or a word it doesn't know: a teen, failing closed)
            bands.push("teen");
        }
    }
    if child_words(traits) {
        bands.push("kid");
    }
    if teen_words(traits) {
        bands.push("teen");
    }
    if let Some(n) = num {
        bands.push(if n < 15 { "kid" } else { "teen" });
    }
    let rank = |b: &str| AGE_TRAITS.iter().position(|(k, ..)| *k == b).unwrap_or(1);
    (bands.into_iter().min_by_key(|b| rank(b)), num)
}

/// (v8) The age a card's traits say (an age written, else the youngest band's usual age), if they say one
pub fn age_of_trait(traits: &str) -> Option<u8> {
    match age_band(traits) {
        (_, Some(n)) => Some(n.max(13)),
        (Some(b), None) => Some(band(b).3),
        _ => None,
    }
}

/// (v8) A card's age and traits, read once and agreeing, anything unclear going toward the younger. The traits the
/// people plugin knows (key=value words), every age= token replaced by one. The age: the youngest of the card's and
/// any written in its traits; none at all takes the band's usual age, or 20 with no band (an unknown age isn't a
/// child's); an adult age with a kid or teen band takes that band's usual age; never raised for someone under 18.
/// The band: for an age under 18 always one (15-17 a teen, else a kid, or a younger one named); else the one named,
/// or the age's own when that is younger.
/// Ages stay 13 to 60
pub fn reconcile_age(age: u8, traits: &str) -> (u8, String) {
    let (named, num) = age_band(traits);
    // (the age= word stays where the first one was: the people plugin and the card keep their order)
    let is_age = |t: &str| t.split('=').next().is_some_and(|k| k.eq_ignore_ascii_case("age"));
    let mut kept: Vec<String> = Vec::new();
    let mut at = None;
    for t in traits.split_whitespace() {
        if is_age(t) {
            at.get_or_insert(kept.len());
        } else if kept.len() < 7 && t.contains('=') && t.len() < 24 && t.chars().all(|c| c.is_ascii_alphanumeric() || c == '=' || c == '_') {
            kept.push(t.to_string());
        }
    }
    let mut a = age;
    if let Some(n) = num {
        if a == 0 || n < a {
            a = n;
        }
    }
    if a == 0 {
        a = named.map_or(20, |b| band(b).3);
    } else if a >= 18 {
        if let Some(b) = named.filter(|b| *b == "kid" || *b == "teen") {
            if a > band(b).2 {
                a = band(b).3;
            }
        }
    }
    let a = a.clamp(13, 60);
    let rank = |b: &str| AGE_TRAITS.iter().position(|(k, ..)| *k == b).unwrap_or(1);
    let out = if a < 18 {
        let by_age = if a >= 15 { "teen" } else { "kid" };
        Some(match named {
            Some(b) if rank(b) < rank(by_age) => b,
            _ => by_age,
        })
    } else {
        // (an adult's band agreeing with the age, the younger of the two when they don't)
        let by_age = if a >= 35 { "old" } else if a >= 20 { "adult" } else { "teen" };
        named.map(|b| if rank(b) < rank(by_age) { b } else { by_age })
    };
    if let Some(b) = out {
        kept.insert(at.unwrap_or(kept.len()).min(kept.len()), format!("age={b}"));
    }
    (a, kept.join(" "))
}

pub fn player_from_as(f: &PlayerFile, id: &str, clan: &str, capped: bool) -> Result<Player, String> {
    let name = clean_text(&f.name, 24);
    if name.chars().count() < 2 {
        return Err(crate::i18n::Msg::new("career.playerName", "A player needs a name (two letters at least).").en());
    }
    let mut s = f.stats.clone();
    for v in [&mut s.aim, &mut s.reflexes, &mut s.nerve, &mut s.teamwork, &mut s.utility] {
        *v = (*v).clamp(MIN_STAT, MAX_STAT);
    }
    s.aggression = s.aggression.clamp(0, 100);
    let total = s.aim as u32 + s.reflexes as u32 + s.nerve as u32 + s.teamwork as u32 + s.utility as u32;
    if capped && total > BUDGET {
        let k = BUDGET as f32 / total as f32;
        for v in [&mut s.aim, &mut s.reflexes, &mut s.nerve, &mut s.teamwork, &mut s.utility] {
            *v = ((*v as f32 * k).floor() as u8).max(MIN_STAT);
        }
    }
    let pos = if POSITIONS.contains(&f.pos.as_str()) { f.pos.clone() } else { "support".into() };
    let gun = if GUNS.contains(&f.gun.as_str()) { f.gun.clone() } else if pos == "awp" { "awp".into() } else { "ak47".into() };
    let (age, traits) = reconcile_age(f.age, &f.traits);
    let mut p = Player {
        id: id.into(),
        name,
        clan: clan.into(),
        pos,
        stats: s,
        gun,
        // (v8: read once with the traits, agreeing with its age= trait: reconcile_age)
        age,
        region: clean_text(&f.country, 4).to_lowercase(),
        // (only the traits the people plugin knows: key=value words; one age= token, agreeing with the age)
        traits,
        pitch: if f.pitch == 0 { 100 } else { f.pitch.clamp(70, 130) },
        arch: clean_arch(&f.arch),
        ..Default::default()
    };
    if !f.bio.trim().is_empty() {
        p.extra.insert("bio".into(), json!(f.bio.chars().filter(|c| !c.is_control()).take(240).collect::<String>()));
    }
    if f.gender == "f" || f.gender == "m" {
        p.extra.insert("g".into(), json!(f.gender));
        // (set by the file's maker: a new career's slider never re-rolls it, R-033)
        p.extra.insert(super::people::GENDER_FROM_FILE.into(), json!(true));
    }
    if super::budget::valid_voice(&f.voice) {
        p.extra.insert("voice".into(), json!(f.voice));
    }
    if crate::botvoice::HABITS.contains(&f.mic.as_str()) {
        p.extra.insert("mic".into(), json!(f.mic));
    }
    if crate::tools::people::MICSPAM.contains(&f.micspam.as_str()) {
        p.extra.insert("micspam".into(), json!(f.micspam));
    }
    p.extra.insert("custom".into(), json!(true));
    Ok(p)
}

/// The file for a player (for sharing)
pub fn player_file(p: &Player) -> PlayerFile {
    PlayerFile {
        format: "lsplayer".into(),
        version: 1,
        name: p.name.clone(),
        country: p.region.clone(),
        age: p.age,
        pos: p.pos.clone(),
        gun: p.gun.clone(),
        traits: p.traits.clone(),
        bio: p.extra.get("bio").and_then(|v| v.as_str()).unwrap_or("").into(),
        pitch: p.pitch,
        stats: p.stats.clone(),
        gender: super::people::gender(p).into(),
        arch: p.arch.clone(),
        voice: p.extra.get("voice").and_then(|v| v.as_str()).unwrap_or("").into(),
        real: String::new(),
        key: String::new(),
        mic: p.extra.get("mic").and_then(|v| v.as_str()).unwrap_or("").into(),
        micspam: super::persona::micspam_of(p).into(),
    }
}

/// An archetype name as gm_people writes them (letters, digits, _; "-" or anything else: none)
pub fn clean_arch(a: &str) -> String {
    let a = a.trim();
    if a.is_empty() || a.len() > 32 || !a.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return String::new();
    }
    a.to_lowercase()
}

/// Your clan as a roster file (you're not in it: you're the person)
pub fn roster_of(c: &Career) -> RosterFile {
    RosterFile {
        format: "lsroster".into(),
        version: 1,
        clan: ClanFile {
            name: c.clan.name.clone(),
            tag: c.clan.tag.clone(),
            region: c.clan.region.clone(),
            colors: c.clan.extra.get("colors").and_then(|v| serde_json::from_value(v.clone()).ok()).unwrap_or_default(),
        },
        players: c.players.iter().filter(|p| p.clan == c.clan.id).map(player_file).collect(),
    }
}

/// A file's text as a roster: a .lsroster, or a single .lsplayer as a one-player roster
pub fn parse(text: &str) -> Result<RosterFile, String> {
    let bad = || crate::i18n::Msg::new("career.badRosterFile", "That isn't a Loner-Strike player or roster file.").en();
    if text.len() > 256 * 1024 {
        return Err(bad());
    }
    let v: Value = serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|_| bad())?;
    match v["format"].as_str() {
        Some("lsroster") => {
            let r: RosterFile = serde_json::from_value(v).map_err(|_| bad())?;
            if r.players.is_empty() || r.players.len() > 7 {
                return Err(crate::i18n::Msg::new("career.rosterSize", "A roster has 1 to 7 players.").en());
            }
            Ok(r)
        }
        Some("lsplayer") => {
            let p: PlayerFile = serde_json::from_value(v).map_err(|_| bad())?;
            Ok(RosterFile { format: "lsroster".into(), version: 1, players: vec![p], ..Default::default() })
        }
        _ => Err(bad()),
    }
}

/// A name nobody in the career has (a clash gets a number)
fn free_name(c: &Career, name: &str) -> String {
    let taken = |n: &str| c.players.iter().any(|p| p.name.eq_ignore_ascii_case(n));
    if !taken(name) {
        return name.into();
    }
    (2..).map(|i| format!("{name}{i}")).find(|n| !taken(n)).unwrap()
}

/// A roster's players as tryout candidates (unknown until a report or a tryout night, like any)
pub fn as_candidates(c: &mut Career, r: &RosterFile) -> Result<usize, String> {
    let mut n = 0;
    for f in &r.players {
        // (the first id nobody has: a count of x ids can land on a player signed before, R-005)
        let id = super::friends::fresh_id(c, "x");
        let mut p = player_from(f, &id, super::tryouts::TRIAL)?;
        p.name = free_name(c, &p.name);
        // (scaled to the career's cap; those numbers are his potential, he starts lower)
        super::budget::bring_in(c, &mut p);
        p.extra.insert("line".into(), json!(n as u32 % 8));
        p.extra.insert("cond".into(), json!(""));
        c.players.push(p);
        n += 1;
    }
    Ok(n)
}

/// A roster as a rival clan: it's in the career now and takes a place in the league from next
/// season (the weakest clan of your division makes room)
pub fn as_rival(c: &mut Career, r: &RosterFile) -> Result<String, String> {
    if r.players.len() < 5 {
        return Err(crate::i18n::Msg::new("career.rosterFive", "A clan needs five players.").en());
    }
    // (the first clan id nobody has, and no player ids of its own taken either)
    let free = |id: &str| id != c.clan.id && !c.others.iter().any(|o| o.id == id) && !c.players.iter().any(|p| p.clan == id || p.id.starts_with(&format!("{id}p")));
    let n = (1..).find(|n| free(&format!("imp{n}"))).unwrap();
    let id = format!("imp{n}");
    let name = clean_text(&r.clan.name, 24);
    let name = if name.chars().count() < 2 { format!("Imported {n}") } else { name };
    let tag: String = clean_text(&r.clan.tag, 5).chars().filter(|ch| !ch.is_whitespace()).collect();
    let mut clan = Clan { id: id.clone(), name, tag: if tag.is_empty() { format!("I{n}") } else { tag }, region: clean_text(&r.clan.region, 4).to_lowercase(), ..Default::default() };
    clan.extra.insert("imported".into(), json!(true));
    if super::custom::on(c) {
        clan.extra.insert("key".into(), json!(id));
    }
    for (j, f) in r.players.iter().take(7).enumerate() {
        // (a Custom world keeps the file's numbers: no points budget)
        let mut p = player_from_as(f, &format!("{id}p{}", j + 1), &id, !super::budget::custom_world(c))?;
        p.name = free_name(c, &p.name);
        // (a rival's players fit the cap too; no potential to grow into)
        super::budget::fit(c, &mut p);
        c.players.push(p);
    }
    super::clan::sanitize(&mut clan);
    c.others.push(clan);
    let q = c.extra.entry("joining").or_insert_with(|| json!([]));
    if let Some(a) = q.as_array_mut() {
        a.push(json!(id));
    }
    Ok(id)
}

/// A roster as your own starting clan: its name and tag, its players signed (the first four
/// start, the rest on the bench)
pub fn as_start(r: &RosterFile) -> Result<(Clan, Vec<Player>), String> {
    if r.players.len() < 4 {
        return Err(crate::i18n::Msg::new("career.rosterFour", "Your clan needs four players besides you.").en());
    }
    let clan = super::tryouts::own_clan(&r.clan.name, &r.clan.tag, "[tag]", &r.clan.region, &r.clan.colors)?;
    let mut out = Vec::new();
    for (j, f) in r.players.iter().take(super::tryouts::MAX).enumerate() {
        let mut p = player_from(f, &format!("m{}", j + 1), super::tryouts::OWN)?;
        p.bench = j >= 4;
        p.feel = 2;
        out.push(p);
    }
    Ok((clan, out))
}

#[cfg(test)]
mod tests {

    /// (v8) A card's age agrees with its age= trait: outside the trait's range it takes the trait's usual age
    #[test]
    fn age_agrees_with_the_age_trait() {
        let r = |a: u8, t: &str| reconcile_age(a, t);
        assert_eq!(r(30, "age=kid hobby=pokemon"), (14, "age=kid hobby=pokemon".into()));
        assert_eq!(r(15, "age=kid"), (15, "age=kid".into()));
        assert_eq!(r(19, "age=teen").0, 19);
        assert_eq!(r(25, "age=teen").0, 16);
        // (a minor's age is never raised: the adult band is what gives way)
        assert_eq!(r(16, "age=adult"), (16, "age=teen".into()));
        assert_eq!(r(13, "age=old talk=quiet"), (13, "age=kid talk=quiet".into()));
        assert_eq!(r(0, "age=old"), (38, "age=old".into()));
        assert_eq!(r(30, "humor=dry"), (30, "humor=dry".into()));
        // (an unknown age isn't a child's: 20 and no band, the AI's fallbacks reading the card)
        assert_eq!(r(0, ""), (20, "".into()));
        // (every form the AI's safety backups read: a number, a child or teen word, one it doesn't know)
        assert_eq!(r(25, "age=16"), (16, "age=teen".into()));
        assert_eq!(r(25, "age=child"), (14, "age=kid".into()));
        assert_eq!(r(25, "age=preteen"), (14, "age=kid".into()));
        assert_eq!(r(25, "age=12"), (13, "age=kid".into()));
        assert_eq!(r(30, "age=zzz"), (16, "age=teen".into()));
        assert_eq!(r(30, "age=40"), (30, "age=adult".into()));
        // (always a band under 18)
        assert_eq!(r(14, "talk=chatty"), (14, "talk=chatty age=kid".into()));
        assert_eq!(r(16, "talk=chatty"), (16, "talk=chatty age=teen".into()));
        // (every age= token, any case, the youngest band winning; one token kept)
        assert_eq!(r(30, "age=x! age=teen"), (16, "age=teen".into()));
        assert_eq!(r(30, "age=Teen"), (16, "age=teen".into()));
        assert_eq!(r(30, "age=adult age=kid"), (14, "age=kid".into()));
        assert_eq!(r(40, "AGE=adult"), (40, "age=adult".into()));
        assert_eq!(age_of_trait("talk=quiet age=teen"), Some(16));
        assert_eq!(age_of_trait("age=Kid"), Some(14));
        assert_eq!(age_of_trait("talk=quiet"), None);
        let f = PlayerFile { format: "lsplayer".into(), version: 1, name: "Milo".into(), age: 30, traits: "age=kid hobby=pokemon".into(), ..Default::default() };
        let p = super::player_from_as(&f, "m", "c", true).unwrap();
        assert_eq!((p.age, p.traits.as_str()), (14, "age=kid hobby=pokemon"));
        let f = PlayerFile { format: "lsplayer".into(), version: 1, name: "Zed".into(), age: 16, traits: "age=adult humor=dry".into(), ..Default::default() };
        let p = super::player_from_as(&f, "z", "c", true).unwrap();
        assert_eq!((p.age, p.traits.as_str()), (16, "age=teen humor=dry"));
    }

    use super::*;

    fn pf(name: &str, aim: u8) -> PlayerFile {
        PlayerFile { format: "lsplayer".into(), version: 1, name: name.into(), country: "se".into(), age: 20, pos: "awp".into(), gun: "awp".into(), traits: "humor=dry <script>".into(), bio: "the Swede with the deagle".into(), pitch: 0, stats: Stats { aim, reflexes: 80, nerve: 70, teamwork: 60, aggression: 50, utility: 60 }, gender: String::new(), voice: String::new(), arch: String::new(), ..Default::default() }
    }

    #[test]
    fn a_player_file_is_made_fair() {
        // 95+80+70+60+60 = 365 over 340: every skill cut by the same share; nothing over 95
        let p = player_from(&pf("Deagle;Swede", 99), "x1", "trial").unwrap();
        let s = &p.stats;
        assert!(s.aim as u32 + s.reflexes as u32 + s.nerve as u32 + s.teamwork as u32 + s.utility as u32 <= BUDGET);
        assert!(s.aim <= MAX_STAT && s.aim > s.reflexes);
        assert_eq!(p.name, "DeagleSwede");
        assert_eq!(p.traits, "humor=dry", "only traits the plugin knows");
        assert_eq!(p.pitch, 100);
        assert!(player_from(&pf("x", 60), "x1", "trial").is_err());
        // a file and back
        let back = player_file(&p);
        assert_eq!((back.format.as_str(), back.name.as_str(), back.stats.aim), ("lsplayer", "DeagleSwede", s.aim));
    }

    #[test]
    fn rosters_in_and_out_of_a_career() {
        let mut c = super::super::new_career("c-rost", "cstrike", 1);
        // your clan out as a roster, and parsed back
        let r = roster_of(&c);
        assert_eq!((r.clan.name.as_str(), r.players.len()), ("Ascension", 5));
        let text = serde_json::to_string(&r).unwrap();
        let back = parse(&text).unwrap();
        assert_eq!(back, r);
        // a single player file reads as a one-player roster; junk doesn't
        assert_eq!(parse(&serde_json::to_string(&pf("Swede", 80)).unwrap()).unwrap().players.len(), 1);
        assert!(parse("{\"format\":\"x\"}").is_err() && parse("nope").is_err());
        // as candidates: names that clash get a number
        let n = as_candidates(&mut c, &back).unwrap();
        assert_eq!(n, 5);
        assert!(c.players.iter().any(|p| p.clan == "trial" && p.name == "Vex2"));
        // as a rival: in the career, joining the league next season
        let id = as_rival(&mut c, &back).unwrap();
        assert_eq!(c.players.iter().filter(|p| p.clan == id).count(), 5);
        assert_eq!(c.extra["joining"], json!([id]));
        // as a starting clan
        let (clan, players) = as_start(&back).unwrap();
        assert_eq!((clan.id.as_str(), players.len(), players.iter().filter(|p| p.bench).count()), ("own", 5, 1));
        assert!(as_start(&RosterFile { players: vec![pf("a1", 50), pf("b1", 50)], ..Default::default() }).is_err());
    }

    /// R-033: a gender set in a roster or league file stays when a new career's slider gives
    /// everyone else theirs
    #[test]
    fn a_files_gender_survives_the_new_careers_slider() {
        let mut c = super::super::new_career("c-rostg", "cstrike", 1);
        c.extra.insert("women".into(), json!(0));
        let mut her = pf("Margaret", 70);
        her.gender = "f".into();
        as_candidates(&mut c, &RosterFile { players: vec![her, pf("Plain", 70)], ..Default::default() }).unwrap();
        super::super::people::genders_for_new(&mut c);
        let g = |name: &str| super::super::people::gender(c.players.iter().find(|p| p.name == name).unwrap()).to_string();
        assert_eq!(g("Margaret"), "f", "the file's");
        assert_eq!(g("Plain"), "m", "the slider's (no women)");
    }

    /// R-005: a second roster import never gives a candidate the id of a player already signed
    /// (one of two x candidates signed, the other gone: a count of x ids landed on the signed one)
    #[test]
    fn imported_candidates_get_ids_nobody_has() {
        let mut c = super::super::new_career("c-rostids", "cstrike", 1);
        let two = RosterFile { players: vec![pf("Alpha", 70), pf("Bravo", 70)], ..Default::default() };
        as_candidates(&mut c, &two).unwrap();
        let me = c.clan.id.clone();
        c.player_mut("x2").unwrap().clan = me.clone();
        c.players.retain(|p| p.id != "x1");
        as_candidates(&mut c, &RosterFile { players: vec![pf("Charlie", 70)], ..Default::default() }).unwrap();
        let mut ids: Vec<&str> = c.players.iter().map(|p| p.id.as_str()).collect();
        let n = ids.len();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), n, "ids are unique");
        let charlie = c.players.iter().find(|p| p.name == "Charlie").unwrap();
        assert_eq!(charlie.clan, super::super::tryouts::TRIAL);
        // signing him changes him, never the player signed before
        let id = charlie.id.clone();
        c.fund = 100_000;
        let bravo = c.player_mut("x2").unwrap().clone();
        super::super::tryouts::sign(&mut c, &id).unwrap();
        assert_eq!(c.players.iter().find(|p| p.name == "Bravo").unwrap(), &bravo);
        assert_eq!(c.players.iter().find(|p| p.name == "Charlie").unwrap().clan, me);
        // a second rival import gets its own clan id
        let five = RosterFile { players: (0..5).map(|i| pf(&format!("Rival{i}"), 60)).collect(), ..Default::default() };
        let a = as_rival(&mut c, &five).unwrap();
        c.others.retain(|o| o.id != a);
        let b = as_rival(&mut c, &five).unwrap();
        assert_ne!(a, b, "a clan's players still there keep their ids");
    }
}
