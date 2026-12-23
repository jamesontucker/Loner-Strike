//! Your bot friends in Career (docs/notes/BotFriends.md, botfriends.rs):
//!
//! - **First recruits**: while tryouts are open, a friend can come to tryouts as a candidate.
//!   You know a friend, so their numbers show (known "seen"); they keep their person (archetype
//!   and traits) and play at their own card's level.
//! - **Ringers**: a friend stands in for one night (the next scrim or match, before it starts).
//!   Short of four starters, the ringer fills the gap; otherwise one of your starters sits that
//!   night out. One ringer a night; after the night (or turned down) the ringer goes home and
//!   whoever sat out is back.

use super::rosters::PlayerFile;
use super::save::Career;
use super::tryouts::{self, TRIAL};
use serde_json::json;


fn friend_of(p: &super::save::Player) -> Option<&str> {
    p.extra.get("friend").and_then(|v| v.as_str())
}

fn ringer_night(p: &super::save::Player) -> Option<&str> {
    p.extra.get("ringer").and_then(|v| v.as_str())
}

/// A name nobody in the career has (a clash gets a number)
fn free_name(c: &Career, name: &str) -> String {
    let taken = |n: &str| c.players.iter().any(|p| p.name.eq_ignore_ascii_case(n));
    if !taken(name) {
        return name.into();
    }
    (2..).map(|i| format!("{name}{i}")).find(|n| !taken(n)).unwrap()
}

pub(super) fn fresh_id(c: &Career, prefix: &str) -> String {
    (1..).map(|i| format!("{prefix}{i}")).find(|id| !c.players.iter().any(|p| &p.id == id)).unwrap()
}

/// A friend to tryouts (as a candidate you already know)
pub fn recruit(c: &mut Career, friend: &str, card: &PlayerFile) -> Result<String, String> {
    if !tryouts::open(c) {
        return Err(crate::i18n::Msg::new("career.friendNoTryouts", "Tryouts aren't open now.").en());
    }
    if c.players.iter().any(|p| friend_of(p) == Some(friend) && ringer_night(p).is_none()) {
        return Err(crate::i18n::Msg::new("career.friendThere", "That friend is in this career already.").en());
    }
    let id = fresh_id(c, "fr");
    let mut p = crate::botfriends::player_of(card, &id, TRIAL)?;
    p.name = free_name(c, &p.name);
    p.feel = 2;
    p.extra.insert("line".into(), json!(c.players.iter().filter(|p| p.clan == TRIAL).count() as u32 % 8));
    p.extra.insert("cond".into(), json!(""));
    p.extra.insert("known".into(), json!("seen"));
    p.extra.insert("friend".into(), json!(friend));
    c.players.push(p);
    Ok(id)
}

/// The night a ringer can be brought to: the next one, a scrim or a match, not started
fn ringer_slot(c: &Career) -> Result<String, String> {
    let n = c.next_night().ok_or_else(|| crate::i18n::Msg::new("career.noRingerNight", "A ringer is for the next scrim or match, before it starts.").en())?;
    if !["scrim", "match"].contains(&n.kind.as_str()) || n.state != "next" {
        return Err(crate::i18n::Msg::new("career.noRingerNight", "A ringer is for the next scrim or match, before it starts.").en());
    }
    Ok(n.id.clone())
}

/// Your starters (besides you), not counting a ringer
pub fn starters(c: &Career) -> usize {
    c.players.iter().filter(|p| p.clan == c.clan.id && !p.bench && ringer_night(p).is_none()).count()
}

/// A friend stands in for the next night; `sitout` is the starter who sits it out (needed
/// unless you're short of four starters)
pub fn ringer(c: &mut Career, friend: &str, card: &PlayerFile, sitout: Option<&str>) -> Result<String, String> {
    let night = ringer_slot(c)?;
    if c.players.iter().any(|p| ringer_night(p).is_some()) {
        return Err(crate::i18n::Msg::new("career.oneRinger", "One ringer a night: send the other one home first.").en());
    }
    if c.players.iter().any(|p| friend_of(p) == Some(friend) && p.clan == c.clan.id) {
        return Err(crate::i18n::Msg::new("career.friendSigned", "That friend plays for your clan already.").en());
    }
    let short = starters(c) < tryouts::NEED;
    let me = c.clan.id.clone();
    let out = match sitout.filter(|s| !s.is_empty()) {
        Some(who) => {
            let p = c.players.iter_mut().find(|p| p.id == who && p.clan == me && !p.bench).ok_or_else(|| crate::i18n::Msg::new("career.notAStarter", "That player isn't one of your starters.").en())?;
            p.bench = true;
            Some(who.to_string())
        }
        None if short => None,
        None => return Err(crate::i18n::Msg::new("career.whoSitsOut", "Pick who sits this night out.").en()),
    };
    let id = fresh_id(c, "ring");
    let mut p = crate::botfriends::player_of(card, &id, &me)?;
    p.name = free_name(c, &p.name);
    p.feel = 2;
    p.extra.insert("friend".into(), json!(friend));
    p.extra.insert("ringer".into(), json!(night));
    if let Some(o) = &out {
        p.extra.insert("satOut".into(), json!(o));
    }
    c.players.push(p);
    Ok(id)
}

/// The ringer goes home before the night (whoever sat out is back)
pub fn unring(c: &mut Career) -> bool {
    let gone: Vec<(String, Option<String>)> = c.players.iter().filter(|p| ringer_night(p).is_some()).map(|p| (p.id.clone(), p.extra.get("satOut").and_then(|v| v.as_str()).map(String::from))).collect();
    for (id, out) in &gone {
        c.players.retain(|p| &p.id != id);
        if let Some(o) = out {
            if let Some(p) = c.players.iter_mut().find(|p| &p.id == o && !super::accuse::banned(p)) {
                p.bench = false;
            }
        }
    }
    !gone.is_empty()
}

/// After a night (or one turned down): a ringer whose night is over goes home
pub fn tidy(c: &mut Career) {
    let over = c.players.iter().filter_map(|p| ringer_night(p)).any(|n| c.night(n).is_none_or_done());
    if over {
        unring(c);
    }
}

trait Over {
    fn is_none_or_done(&self) -> bool;
}

impl Over for Option<&super::save::Night> {
    fn is_none_or_done(&self) -> bool {
        self.map_or(true, |n| n.state == "done")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::career::save::Stats;

    fn card(name: &str) -> PlayerFile {
        PlayerFile { format: "lsplayer".into(), version: 1, name: name.into(), pos: "lurk".into(), gun: "ak47".into(), traits: "humor=dry temper=chill".into(), stats: Stats { aim: 70, reflexes: 70, nerve: 70, teamwork: 70, aggression: 40, utility: 60 }, arch: "joker".into(), ..Default::default() }
    }

    fn own() -> Career {
        let clan = tryouts::own_clan("Midnight Mice", "MM", "[tag]", "us", &[]).unwrap();
        crate::career::new_own_career("c-f", "cstrike", 7, clan)
    }

    #[test]
    fn a_friend_comes_to_tryouts_known_and_as_themselves() {
        let mut c = own();
        let id = recruit(&mut c, "f1", &card("Sable")).unwrap();
        let p = c.player(&id).unwrap();
        assert_eq!((p.clan.as_str(), p.arch.as_str(), p.traits.as_str(), tryouts::known(p)), (TRIAL, "joker", "humor=dry temper=chill", "seen"));
        assert_eq!(p.extra["friend"], json!("f1"));
        assert_eq!(p.stats.aim, 70, "their own level, never more");
        assert!(recruit(&mut c, "f1", &card("Sable")).is_err(), "once");
        // a name clash gets a number
        let other = recruit(&mut c, "f2", &card("Sable")).unwrap();
        assert_eq!(c.player(&other).unwrap().name, "Sable2");
        // signed, the friend plays for you like anyone signed
        tryouts::sign(&mut c, &id).unwrap();
        assert_eq!(c.player(&id).map(|p| p.clan.clone()), Some(c.clan.id.clone()));
        // a premade career's clan isn't holding tryouts
        let mut pre = crate::career::new_career("c-p", "cstrike", 7);
        assert!(recruit(&mut pre, "f1", &card("Sable")).is_err());
    }

    #[test]
    fn a_ringer_stands_in_for_one_night() {
        let mut c = crate::career::new_career("c-r", "cstrike", 7);
        let night = c.next_night().unwrap().id.clone();
        let starters_before = starters(&c);
        assert_eq!(starters_before, 4);
        // not short: someone sits out
        assert!(ringer(&mut c, "f1", &card("Mira"), None).unwrap_err().contains("sits"));
        assert!(ringer(&mut c, "f1", &card("Mira"), Some("ethan")).is_err(), "Ethan is on the bench already");
        let id = ringer(&mut c, "f1", &card("Mira"), Some("leek")).unwrap();
        assert!(c.player("leek").unwrap().bench);
        let n = c.next_night().unwrap().clone();
        let [home, _] = crate::career::night::lineup(&c, &n);
        assert!(home.iter().any(|p| p.id == id) && !home.iter().any(|p| p.id == "leek"));
        assert_eq!(home.len(), 4);
        assert!(ringer(&mut c, "f2", &card("Other"), Some("nap")).unwrap_err().contains("One ringer"));
        // the night not over: still there; done: home, Vex back
        tidy(&mut c);
        assert!(c.player(&id).is_some());
        c.night_mut(&night).unwrap().state = "done".into();
        tidy(&mut c);
        assert!(c.player(&id).is_none() && !c.player("leek").unwrap().bench);
        // sent home before the night
        let id = ringer(&mut c, "f1", &card("Mira"), Some("nap")).unwrap();
        assert!(unring(&mut c));
        assert!(c.player(&id).is_none() && !c.player("nap").unwrap().bench);
        // short of four: no one sits out
        c.players.retain(|p| p.id != "leek");
        assert_eq!(starters(&c), 3);
        ringer(&mut c, "f1", &card("Mira"), None).unwrap();
        assert_eq!(starters(&c), 3);
    }
}
