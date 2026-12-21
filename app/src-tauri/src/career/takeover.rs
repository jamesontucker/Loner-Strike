//! Taking over a clan (CAREER-PLAN.md 9.6, mockup v5 takeOver): instead of Basement Heroes or a
//! clan of your own, you become the captain of any clan in the Dial Tone League, or in another
//! region's Open (New career's region picker, regions.rs region_world: its seven written clans; the
//! one you take is replaced by the region's newcomer, Basement Heroes staying in North America).
//!
//! - **The pick**: the league's eight clans by strength, each with what taking it over means
//!   (the top team: win the league; the bottom: don't finish last; the one above it: the regional
//!   underdog, surprise somebody; the rest: make the playoffs), its two best players and its style.
//! - **The clan**: its five become yours; you take a starting spot and its weakest starter sits on
//!   the bench. Basement Heroes takes its place in the league as one more clan. Your rival is the
//!   strongest of the rest. Its players don't know you yet: the star is wary (-1), the rest neutral.
//! - **Expectations** each season, by where the clan stands among the league on paper at the start:
//!   met, the clan's morale goes up and they remember it; missed, it goes down (a top team that
//!   doesn't win is a hard locker room). Judged when the season turns; a new goal is set then.
//!
//! State: the career's extra "takeover" {from, goal, set: season-year, judged: [..]}.

use super::save::{Career, Clan, Night};
use super::world;
use serde_json::{json, Value};

fn strength(c: &Career, clan: &str) -> f32 {
    super::quick::strength(&super::season::five(c, clan))
}

/// The goal for the clan at rank `i` (0 the strongest) of `n` clans
pub fn goal_for(i: usize, n: usize) -> &'static str {
    if i == 0 {
        "win"
    } else if i + 1 == n {
        "notLast"
    } else if i + 2 == n {
        "surprise"
    } else {
        "playoffs"
    }
}

/// The clans you could take over in a fresh world (the league's eight, the strongest first; in
/// another region its Open's seven: Basement Heroes are North America's, regions.rs)
pub fn options(fresh: &Career) -> Vec<Value> {
    let na = super::regions::home(fresh) == "na";
    let mut ids: Vec<String> = if na { vec![fresh.clan.id.clone()] } else { vec![] };
    ids.extend(super::regions::open_known(fresh));
    let mut all: Vec<(String, f32)> = ids.iter().map(|id| (id.clone(), strength(fresh, id))).collect();
    all.sort_by(|a, b| b.1.total_cmp(&a.1));
    let n = all.len();
    all.iter()
        .enumerate()
        .map(|(i, (id, s))| {
            let clan = if *id == fresh.clan.id { fresh.clan.clone() } else { fresh.others.iter().find(|o| o.id == *id).cloned().unwrap_or_default() };
            let mut five: Vec<_> = super::season::five(fresh, id).into_iter().collect();
            five.sort_by(|a, b| b.stats.aim.cmp(&a.stats.aim));
            let stars: Vec<Value> = five.iter().take(2).map(|p| json!({"id": p.id, "name": p.name, "pos": p.pos, "aim": p.stats.aim, "age": p.age})).collect();
            json!({
                "id": id, "name": clan.name, "tag": clan.tag, "region": clan.region,
                "strength": (*s * 10.0).round() / 10.0, "rank": i + 1, "goal": goal_for(i, n),
                "style": super::playbook::style_of(id, &clan.extra), "stars": stars, "premade": *id == fresh.clan.id,
                "logo": clan.extra.get("logo"),
            })
        })
        .collect()
}

/// A fresh career taken over: `clan` becomes yours (Basement Heroes, when it's them, is the
/// pre-made start as it is)
pub fn take_over(c: &mut Career, clan: &str, map_for: &dyn Fn(&str) -> String) -> Result<(), String> {
    if clan == c.clan.id {
        return Ok(());
    }
    // (your region's Open: the Dial Tone League's, or another region's, regions.rs)
    let known = super::regions::open_known(c);
    let target = c.others.iter().find(|o| o.id == clan && known.iter().any(|k| k == clan)).cloned().ok_or_else(|| crate::i18n::Msg::new("career.noSuchClan", "That clan isn't in the league.").en())?;
    let na = super::regions::home(c) == "na";
    let old: Clan = c.clan.clone();
    c.others.retain(|o| o.id != clan);
    if na {
        c.others.push(old.clone());
    } else {
        // (another region: Basement Heroes go home with their people)
        c.players.retain(|p| p.clan != old.id);
    }
    c.name = target.name.clone();
    c.clan = target.clone();
    // the clan in the eighth place: Basement Heroes, or another region's newcomer
    let filler = if na { old.id.clone() } else { super::regions::newcomer(c) };
    // you take a starting spot: their weakest starter sits
    let weakest = c.players.iter().filter(|p| p.clan == clan && !p.bench).min_by_key(|p| (p.stats.aim as u32 * 2 + p.stats.reflexes as u32, p.id.clone())).map(|p| p.id.clone());
    if let Some(w) = weakest {
        if let Some(p) = c.player_mut(&w) {
            p.bench = true;
        }
    }
    // they don't know you yet: the star is wary
    let star = super::season::five(c, clan).iter().max_by_key(|p| p.stats.aim).map(|p| p.id.clone());
    for p in c.players.iter_mut().filter(|p| p.clan == clan) {
        p.feel = if Some(&p.id) == star.as_ref() { -1 } else { 0 };
        p.morale = 0;
        p.memories.clear();
    }
    // a fresh calendar: the preseason scrim, then the season with Basement Heroes (or the newcomer) in their place
    let others: Vec<String> = known.iter().cloned().filter(|id| id != clan).chain([filler.clone()]).collect();
    let rival = others.iter().max_by(|a, b| strength(c, a).total_cmp(&strength(c, b))).cloned().unwrap_or_default();
    // (a short season: five of them, the rival and Basement Heroes among them, length.rs)
    let others = super::ladder::fit(others, super::length::division_size(c) - 1, &[rival.as_str(), filler.as_str()]);
    super::calendar::fresh(c);
    let scrim = &world::NIGHTS[0];
    c.nights.push(Night { id: scrim.id.into(), kind: scrim.kind.into(), vs: scrim.vs.into(), map: map_for(scrim.map), maxrounds: scrim.maxrounds, playall: scrim.playall, knife: scrim.knife, overtime: scrim.overtime, state: "next".into(), ..Default::default() });
    c.league = None;
    let name = super::ladder::league_name_in(c, "open");
    super::season::start_with(c, others, &name, "open", &rival, map_for);
    c.messages.clear();
    c.events.clear();
    c.extra.insert("takeover".into(), json!({"from": clan}));
    set_goal(c);
    opening(c, star.as_deref());
    Ok(())
}

pub fn taken_over(c: &Career) -> bool {
    c.extra.get("takeover").is_some_and(|t| t.is_object())
}

/// This season's goal, by the clan's rank on paper among the league's clans
pub fn set_goal(c: &mut Career) {
    if !taken_over(c) {
        return;
    }
    let Some(s) = c.league.as_ref() else { return };
    let mut ranks: Vec<(String, f32)> = s.clans.iter().map(|id| (id.clone(), strength(c, id))).collect();
    ranks.sort_by(|a, b| b.1.total_cmp(&a.1));
    let i = ranks.iter().position(|(id, _)| *id == c.clan.id).unwrap_or(0);
    let goal = goal_for(i, ranks.len());
    let stamp = format!("{}-{}", c.season, c.year);
    let t = c.extra.get_mut("takeover").expect("taken over");
    t["goal"] = json!(goal);
    t["set"] = json!(stamp);
}

pub fn goal(c: &Career) -> Option<String> {
    c.extra.get("takeover")?.get("goal")?.as_str().map(String::from)
}

/// Whether the season met the goal: the place, or (the underdog's) a win over a clan stronger on paper
pub fn met(c: &Career) -> Option<bool> {
    let g = goal(c)?;
    let s = c.league.as_ref()?;
    let table = super::league::standings(&s.clans, &s.fixtures);
    let place = table.iter().position(|r| r.clan == c.clan.id)? + 1;
    Some(match g.as_str() {
        "win" => s.ended == "champions",
        "playoffs" => s.fixtures.iter().any(|f| f.stage == "semi" && (f.a == c.clan.id || f.b == c.clan.id)) || place <= 4,
        "notLast" => place < table.len(),
        _ => {
            let mine = strength(c, &c.clan.id);
            s.fixtures.iter().filter(|f| f.a == c.clan.id || f.b == c.clan.id).any(|f| {
                let Some(sc) = f.score else { return false };
                let (us, them, other) = if f.a == c.clan.id { (sc[0], sc[1], &f.b) } else { (sc[1], sc[0], &f.a) };
                us > them && strength(c, other) > mine
            })
        }
    })
}

/// When the season ends, before it turns: the clan's verdict on the goal (morale, a memory, the
/// channel), then (after the turn) a new goal
pub fn judge(c: &mut Career) {
    if !taken_over(c) {
        return;
    }
    let Some(ok) = met(c) else { return };
    let g = goal(c).unwrap_or_default();
    let d: i8 = if ok { 1 } else if g == "win" { -2 } else { -1 };
    let me = c.clan.id.clone();
    let ids: Vec<String> = c.players.iter().filter(|p| p.clan == me).map(|p| p.id.clone()).collect();
    for id in &ids {
        if let Some(p) = c.player_mut(id) {
            p.morale = (p.morale + d).clamp(-5, 5);
        }
        super::story::remember(c, id, if ok { "memories.goalMet" } else { "memories.goalMissed" }, json!({"goal": g}), d, "");
    }
    let lead = super::story::voice(c, "", "lead");
    super::story::say(c, "#clan", &lead, &format!("takeover.irc.{}.{g}", if ok { "met" } else { "missed" }), json!({}), "");
    let stamp = format!("{}-{}", c.season, c.year);
    let t = c.extra.get_mut("takeover").expect("taken over");
    let mut j = t["judged"].as_array().cloned().unwrap_or_default();
    j.push(json!({"season": stamp, "goal": g, "met": ok}));
    t["judged"] = json!(j);
}

/// The first lines: the new captain, the wary star, the goal
pub(super) fn opening(c: &mut Career, star: Option<&str>) {
    let clan = c.clan.name.clone();
    super::story::say(c, "#clan", "*", "takeover.irc.joined", json!({"clan": clan}), "");
    if let Some(s) = star {
        super::story::say(c, "#clan", s, "takeover.irc.wary", json!({}), "");
    }
    let others: Vec<String> = c.players.iter().filter(|p| p.clan == c.clan.id && Some(p.id.as_str()) != star && !p.bench).map(|p| p.id.clone()).take(2).collect();
    for (i, id) in others.iter().enumerate() {
        super::story::say(c, "#clan", id, &format!("takeover.irc.hello.{i}"), json!({}), "");
    }
    let g = goal(c).unwrap_or_default();
    super::story::say(c, "#clan", "*", &format!("takeover.irc.goal.{g}"), json!({}), "");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fresh() -> Career {
        super::super::new_career("c-1", "cstrike", 1)
    }

    #[test]
    fn eight_clans_strongest_first_with_what_they_expect() {
        let o = options(&fresh());
        assert_eq!(o.len(), 8);
        assert!(o.windows(2).all(|w| w[0]["strength"].as_f64() >= w[1]["strength"].as_f64()));
        assert_eq!(o[0]["goal"], "win");
        assert_eq!(o[7]["goal"], "notLast");
        assert_eq!(o[6]["goal"], "surprise");
        assert_eq!(o[3]["goal"], "playoffs");
        assert!(o.iter().all(|x| x["stars"].as_array().unwrap().len() == 2));
        assert_eq!(o.iter().filter(|x| x["premade"] == true).count(), 1);
    }

    #[test]
    fn taking_over_night_shift() {
        let mut c = fresh();
        take_over(&mut c, "ns", &|m| m.to_string()).unwrap();
        assert_eq!(c.clan.id, "ns");
        assert_eq!(c.name, "Night Shift");
        assert!(c.others.iter().any(|o| o.id == "bh"));
        assert!(!c.others.iter().any(|o| o.id == "ns"));
        // four of theirs start with you, one sits
        assert_eq!(c.players.iter().filter(|p| p.clan == "ns" && !p.bench).count(), 4);
        assert_eq!(c.players.iter().filter(|p| p.clan == "ns" && p.bench).count(), 1);
        // the league: you and seven, Basement Heroes among them, no night against yourself
        let s = c.league.as_ref().unwrap();
        assert_eq!(s.clans.len(), 8);
        assert!(s.clans.contains(&"bh".to_string()));
        assert!(c.nights.iter().all(|n| n.vs != "ns"));
        assert!(c.nights.iter().any(|n| n.kind == "match"));
        assert_ne!(s.rival, "ns");
        assert!(goal(&c).is_some());
        assert!(c.messages.iter().any(|m| m.key == "takeover.irc.joined"));
        assert!(c.messages.iter().any(|m| m.key == "takeover.irc.wary"));
        assert!(c.messages.iter().all(|m| !m.key.starts_with("irc.start.")), "not Basement Heroes' channel");
        assert!(take_over(&mut fresh(), "zzz", &|m| m.to_string()).is_err());
        let mut b = fresh();
        take_over(&mut b, "bh", &|m| m.to_string()).unwrap();
        assert!(!taken_over(&b), "Basement Heroes is the pre-made start");
    }

    #[test]
    fn the_goal_is_judged_at_the_end() {
        let mut c = fresh();
        take_over(&mut c, "ns", &|m| m.to_string()).unwrap();
        c.extra.get_mut("takeover").unwrap()["goal"] = json!("notLast");
        let me = c.clan.id.clone();
        // every match of yours won
        for f in c.league.as_mut().unwrap().fixtures.iter_mut() {
            f.score = Some(if f.a == me { [16, 3] } else if f.b == me { [3, 16] } else { [16, 10] });
        }
        assert_eq!(met(&c), Some(true));
        let before: i8 = c.players.iter().filter(|p| p.clan == me).map(|p| p.morale).sum();
        judge(&mut c);
        let after: i8 = c.players.iter().filter(|p| p.clan == me).map(|p| p.morale).sum();
        assert!(after > before);
        assert!(c.messages.iter().any(|m| m.key == "takeover.irc.met.notLast"));
        // a top team that doesn't win: a hard locker room
        c.extra.get_mut("takeover").unwrap()["goal"] = json!("win");
        assert_eq!(met(&c), Some(false), "the season isn't won (no final)");
        let before: i8 = c.players.iter().filter(|p| p.clan == me).map(|p| p.morale).sum();
        judge(&mut c);
        let after: i8 = c.players.iter().filter(|p| p.clan == me).map(|p| p.morale).sum();
        assert!(after <= before - 5, "two each");
    }

    /// Another region's Open (New career's region picker): its seven to pick from, no Basement
    /// Heroes; the one taken over is yours, the region's newcomer takes its place, and it stays so
    /// season after season
    #[test]
    fn the_preview_shows_the_stars_you_get() {
        // C-023: the preview (a "c-world" career) and the new career (its own id) made from one seed
        let made = |id: &str| {
            let mut c = super::super::new_career(id, "cstrike", 1);
            c.extra.insert("seed".into(), json!("wseed1"));
            super::super::regions::region_world(&mut c, "eu", &|m| m.to_string()).unwrap();
            c
        };
        let o = options(&made("c-world"));
        let mut c = made("c-123-1");
        let top = o[0]["id"].as_str().unwrap().to_string();
        take_over(&mut c, o[6]["id"].as_str().unwrap(), &|m| m.to_string()).unwrap();
        for star in o[0]["stars"].as_array().unwrap() {
            let p = c.player(star["id"].as_str().unwrap()).expect("the star");
            assert_eq!((p.name.as_str(), p.clan.as_str()), (star["name"].as_str().unwrap(), top.as_str()));
        }
    }

    #[test]
    fn taking_over_a_clan_in_another_region() {
        let fresh_in = |r: &str| {
            let mut c = fresh();
            super::super::regions::region_world(&mut c, r, &|m| m.to_string()).unwrap();
            c
        };
        assert!(super::super::regions::region_world(&mut fresh(), "xx", &|m| m.to_string()).is_err());
        let f = fresh_in("eu");
        let o = options(&f);
        assert_eq!(o.len(), 7);
        assert!(o.iter().all(|x| x["id"].as_str().unwrap().starts_with("euo") && x["premade"] == false));
        assert_eq!(o[0]["goal"], "win");
        assert_eq!(o[6]["goal"], "notLast");
        assert!(o.iter().all(|x| x["stars"].as_array().unwrap().len() == 2));
        // North America's is the pre-made world's, unchanged
        assert_eq!(options(&fresh_in("na")).len(), 8);
        // take over the Night Bus League's weakest
        let mut c = fresh_in("eu");
        let pick = o[6]["id"].as_str().unwrap().to_string();
        take_over(&mut c, &pick, &|m| m.to_string()).unwrap();
        assert_eq!(c.clan.id, pick);
        assert_eq!(super::super::regions::home(&c), "eu");
        assert!(!c.others.iter().any(|x| x.id == "bh") && !c.players.iter().any(|p| p.clan == "bh"), "Basement Heroes stay in North America");
        let s = c.league.as_ref().unwrap();
        assert_eq!((s.name.as_str(), s.clans.len()), ("Night Bus League", 8));
        assert!(s.clans.contains(&"euo8".to_string()), "the newcomer in the eighth place: {:?}", s.clans);
        assert!(s.clans.iter().all(|id| *id == c.clan.id || id.starts_with("euo")));
        assert_eq!(c.players.iter().filter(|p| p.clan == pick && !p.bench).count(), 4);
        assert!(c.nights.iter().all(|n| n.vs != pick));
        assert_eq!(goal(&c).as_deref(), Some("notLast"));
        assert!(c.messages.iter().any(|m| m.key == "takeover.irc.joined"));
        assert!(take_over(&mut fresh_in("eu"), "ns", &|m| m.to_string()).is_err(), "not a clan of that region");
        // a season on and the next: the same eight, never a second of the clan you took over
        c.league.as_mut().unwrap().level = "quick".into();
        for _ in 0..2 {
            for _ in 0..40 {
                let Some(n) = c.nights.iter().find(|n| n.state != "done" && matches!(n.kind.as_str(), "match" | "cup")).cloned() else { break };
                super::super::finish_night(&mut c, &n, super::super::save::Outcome { score: [4, 16], how: "skip".into(), ..Default::default() });
            }
            super::super::turn_season(&mut c).unwrap();
            let s = c.league.as_ref().unwrap();
            assert_eq!(s.clans.len(), 8);
            assert_eq!(s.clans.iter().filter(|id| **id == c.clan.id).count(), 1);
            assert!(s.clans.contains(&"euo8".to_string()));
            assert_eq!(c.others.iter().filter(|x| x.id == pick).count(), 0);
            let mut ids: Vec<&str> = c.players.iter().map(|p| p.id.as_str()).collect();
            let n = ids.len();
            ids.sort();
            ids.dedup();
            assert_eq!(ids.len(), n, "no player made twice");
        }
    }
}
