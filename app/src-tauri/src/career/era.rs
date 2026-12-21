//! The years (CAREER-PLAN.md 9.2): the calendar moves on from spring 2004, and the game with it.
//!
//! - **Rules by year**: MR12 (24 rounds, first to 13) until winter 2004, MR15 (30, first to 16) from
//!   then on, the way the leagues moved [era].
//! - **The map pool by year**: the pools the 1.6 research found (`pool`): the CPL maps early,
//!   CEVO's russka and forge, tuscan from 2006, mirage only 2010-12.
//! - **Each new year**: veterans may retire (from 30, more likely with age: a farewell line in your
//!   channel; your clan opens tryouts; another clan signs new talent in their place), and the news
//!   says what changed.
//! - **2007, the era's finale**: that year's World Cyber Gathering is "the last Dallas". When 2007's last
//!   season ends, the career's legacy is written up and goes into the Hall of Fame (all careers on
//!   this computer, careers/hall.json), and there are two ways on: **continue** (endless years after
//!   2007) or **a new career with carry-overs** (a world code, a veteran from your clan, a little
//!   money, rivals who remember you).
//! - **World codes**: a career's generated people and clans come from its seed; a new career can
//!   start from another's code to play the same world.

use super::save::{Career, Player};
use serde_json::{json, Value};
use std::path::Path;

pub const FINALE_YEAR: u32 = 2007;
const HALL: &str = "hall.json";

fn season_index(season: &str) -> usize {
    super::ladder::SEASONS.iter().position(|s| *s == season).unwrap_or(0)
}

/// A match's rounds that season: MR12 before winter 2004, MR15 from then
pub fn maxrounds(year: u32, season: &str) -> u32 {
    if year < 2004 || (year == 2004 && season_index(season) < 3) {
        24
    } else {
        30
    }
}

pub fn maxrounds_now(c: &Career) -> u32 {
    maxrounds(c.year, &c.season)
}

/// The weeks' maps that year (eight, one a week and the final's), from the pools the 1.6 research
/// found (tactics-research COVERAGE.md pool rows): nuke and train were in every pool from 2003;
/// the CPL years had cpl_mill, cbble, aztec and cpl_fire (2003-05), cpl_strike and clan1_mill
/// (2005); CEVO played russka from 2005 and forge from 2006; tuscan from late 2005 and in the
/// core 2008-11; WEM 2008 brought the old maps back; mirage only 2010-12 (listed for ESWC 2008
/// but never played, first games at DreamHack Winter 2010)
pub fn pool(year: u32) -> &'static [&'static str] {
    match year {
        ..=2004 => &["de_dust2", "de_inferno", "de_nuke", "de_train", "de_cpl_mill", "de_cbble", "de_aztec", "de_cpl_fire"],
        2005 => &["de_dust2", "de_inferno", "de_nuke", "de_train", "de_cpl_mill", "de_cbble", "de_cpl_strike", "de_russka"],
        2006 => &["de_dust2", "de_inferno", "de_nuke", "de_train", "de_tuscan", "de_cbble", "de_cpl_strike", "de_forge"],
        2007 => &["de_dust2", "de_inferno", "de_nuke", "de_train", "de_tuscan", "de_aztec", "de_forge", "de_dust2"],
        2008 => &["de_dust2", "de_inferno", "de_nuke", "de_train", "de_tuscan", "de_clan1_mill", "de_cpl_fire", "de_cpl_strike"],
        2009 => &["de_dust2", "de_inferno", "de_nuke", "de_train", "de_tuscan", "de_dust2", "de_inferno", "de_nuke"],
        2010..=2012 => &["de_dust2", "de_inferno", "de_nuke", "de_train", "de_tuscan", "de_mirage", "de_dust2", "de_inferno"],
        _ => &["de_dust2", "de_inferno", "de_nuke", "de_train", "de_tuscan", "de_dust2", "de_inferno", "de_nuke"],
    }
}

/// The season's maps for a career: a custom league's own pool (custom.rs), else the year's
pub fn pool_of(c: &Career) -> Vec<String> {
    super::custom::maps(c).unwrap_or_else(|| pool(c.year).iter().map(|m| m.to_string()).collect())
}

/// The maps that came in and went out at the turn into `year`
pub fn pool_change(year: u32) -> (Vec<&'static str>, Vec<&'static str>) {
    let (old, new) = (pool(year.saturating_sub(1)), pool(year));
    let came: Vec<&str> = new.iter().copied().filter(|m| !old.contains(m)).collect::<std::collections::BTreeSet<_>>().into_iter().collect();
    let went: Vec<&str> = old.iter().copied().filter(|m| !new.contains(m)).collect::<std::collections::BTreeSet<_>>().into_iter().collect();
    (came, went)
}

fn roll(c: &Career, key: &str) -> u32 {
    let mut h: u32 = 2166136261;
    for b in c.seed().bytes().chain(key.bytes()) {
        h = (h ^ b as u32).wrapping_mul(16777619);
    }
    (h ^ (h >> 15)).wrapping_mul(2246822519)
}

/// The chance (percent) a player that age retires at a new year
pub fn retire_chance(age: u8) -> u32 {
    match age {
        0..=29 => 0,
        30..=31 => 12,
        32..=34 => 25,
        _ => 45,
    }
}

/// A new year (after the season turned into spring): everyone a year older, veterans retiring
/// (yours with a farewell; other clans sign new talent), the news. Returns who retired.
pub fn new_year(c: &mut Career) -> Vec<String> {
    let year = c.year;
    for p in c.players.iter_mut() {
        p.age = p.age.saturating_add(1);
    }
    let me = c.clan.id.clone();
    let league: Vec<String> = c.league.as_ref().map(|s| s.clans.clone()).unwrap_or_default();
    let mut gone = Vec::new();
    let cands: Vec<(String, String, u8)> = c.players.iter().filter(|p| p.clan == me || league.contains(&p.clan)).map(|p| (p.id.clone(), p.clan.clone(), p.age)).collect();
    for (id, clan, age) in cands {
        if roll(c, &format!("retire/{year}/{id}")) % 100 >= retire_chance(age) {
            continue;
        }
        let name = c.player(&id).map(|p| p.name.clone()).unwrap_or_default();
        if let Some(p) = c.player_mut(&id) {
            p.clan = super::people::LEFT.into();
            p.bench = false;
            p.extra.insert("left".into(), json!({"season": "spring", "year": year, "why": "retired"}));
        }
        if clan == me {
            super::story::say(c, "#clan", &id, "era.irc.farewell", json!({"name": name}), "");
        } else {
            new_talent(c, &clan, &id);
        }
        gone.push(id);
    }
    // (a clan left short opens Tryouts once, in the season's turn after the leavers too:
    // mod.rs turn_season. L-07: this opened them, then the turn opened them again, the first
    // batch's #findclan posts left pointing at people deleted with it)
    super::tryouts::fill_starters(c);
    // the news: the rules and the maps
    let (came, went) = if super::custom::maps(c).is_some() { (vec![], vec![]) } else { pool_change(year) };
    let mut items = Vec::new();
    if year == 2005 && !came.is_empty() {
        items.push(("news.mapsChanged", json!({"came": came.join(", "), "went": went.join(", "), "year": year})));
    } else if !came.is_empty() || !went.is_empty() {
        items.push(("news.mapsChanged", json!({"came": came.join(", "), "went": went.join(", "), "year": year})));
    }
    if year == FINALE_YEAR {
        items.push(("news.lastYear", json!({"year": year})));
    }
    if let Some(s) = c.league.as_mut() {
        for (key, args) in items {
            s.news.push(super::season::News { week: 0, key: key.into(), args: args.as_object().cloned().unwrap_or_default() });
        }
    }
    gone
}

/// A clan's new signing in a retiree's place: a young player around the clan's level
pub(super) fn new_talent(c: &mut Career, clan: &str, old: &str) {
    let Some(was) = c.player(old).cloned() else { return };
    let year = c.year;
    let r = |k: &str| roll(c, &format!("talent/{year}/{old}/{k}"));
    let taken: Vec<String> = c.players.iter().map(|p| p.name.to_lowercase()).collect();
    const HANDLES: &[&str] = &["n1ghtfall", "R0ckit", "sl1ce", "Pr1sm", "v0ltage", "Echo", "kn1fe", "Fl1ck", "drift", "Gh0stpepper", "z3n", "Tw1tch"];
    let start = r("name") as usize % HANDLES.len();
    let name = (0..HANDLES.len()).map(|i| HANDLES[(start + i) % HANDLES.len()]).find(|h| !taken.contains(&h.to_lowercase())).map(String::from).unwrap_or_else(|| format!("rookie{}", r("n") % 100));
    let bump = |v: u8, k: &str| ((v as i32 - 4 + (r(k) % 7) as i32).clamp(30, 92)) as u8;
    // (an id nobody has: the same player can be replaced twice in a year, a retiree and an approach)
    let base = format!("{old}_y{year}");
    let id = (1..).map(|k| if k == 1 { base.clone() } else { format!("{base}_{k}") }).find(|id| c.player(id).is_none()).unwrap_or(base);
    let p = Player {
        id,
        name,
        clan: clan.into(),
        pos: was.pos.clone(),
        stats: super::save::Stats { aim: bump(was.stats.aim, "aim"), reflexes: bump(was.stats.reflexes.saturating_add(4), "ref"), nerve: bump(was.stats.nerve, "ner"), teamwork: bump(was.stats.teamwork, "team"), aggression: was.stats.aggression, utility: bump(was.stats.utility, "util") },
        gun: was.gun.clone(),
        age: 17 + (r("age") % 4) as u8,
        region: was.region.clone(),
        pitch: was.pitch,
        bench: was.bench,
        ..Default::default()
    };
    c.players.push(p);
    super::people::assign_genders(c);
}

/// The era's finale is on: 2007's last season ended (and the World Cyber Gathering, if you went)
pub fn finale_due(c: &Career) -> bool {
    c.year == FINALE_YEAR && c.season == "winter" && c.league.as_ref().is_some_and(|s| !s.ended.is_empty()) && c.extra.get("legacy").is_none()
        // (your LAN over or not yours, the trip decided: worlds.rs; a World Cyber Gathering played without you never waits)
        && super::worlds::holds_season(c).is_none()
}

/// The legacy written up (the memorial's record, as a finale) and kept in the career and the Hall of Fame
pub fn write_legacy(root: &Path, c: &mut Career, at: u64) -> Value {
    let mut l = super::consequences::memorial(c, "finale", at);
    l["clan"] = json!(c.clan.name);
    l["tag"] = json!(c.clan.tag);
    l["career"] = json!(c.id);
    l["seed"] = json!(c.seed());
    l["custom"] = json!(super::budget::custom_world(c));
    c.extra.insert("legacy".into(), l.clone());
    add_to_hall(root, &l);
    l
}

/// The Hall of Fame: every career's legacy and fallen Hardcore clan on this computer
pub fn hall(root: &Path) -> Vec<Value> {
    std::fs::read_to_string(root.join(HALL)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

pub fn add_to_hall(root: &Path, entry: &Value) {
    // (a Custom world career stays out of the Hall of Fame)
    if entry["custom"].as_bool() == Some(true) {
        return;
    }
    let mut all = hall(root);
    let id = entry["career"].as_str().unwrap_or("").to_string();
    let how = entry["how"].as_str().unwrap_or("").to_string();
    all.retain(|e| !(e["career"] == json!(id) && e["how"] == json!(how)));
    all.push(entry.clone());
    let _ = std::fs::create_dir_all(root);
    let _ = crate::sys::write_atomic(&root.join(HALL), serde_json::to_string_pretty(&all).unwrap_or_default().as_bytes());
}

/// Continue after the finale: the years go on
pub fn go_on_after(c: &mut Career) {
    c.extra.insert("continued".into(), json!(true));
}

/// A new career's carry-overs from an old one: the old world's code, its best player still in the
/// clan as a veteran (re-made in the new world), $40, and the old rivals remembering you
pub fn carry_over(new: &mut Career, old: &Career) {
    new.extra.insert("seed".into(), json!(old.seed()));
    new.extra.insert("carried".into(), json!({"from": old.id, "clan": old.clan.name}));
    new.fund += 40;
    if let Some(vet) = old.players.iter().filter(|p| p.clan == old.clan.id).max_by_key(|p| p.stats.aim as u32 + p.stats.nerve as u32) {
        let mut p = vet.clone();
        p.id = format!("vet_{}", vet.id);
        p.clan = new.clan.id.clone();
        p.bench = super::tryouts::signed(new) >= super::tryouts::NEED;
        p.memories.clear();
        p.feel = 3;
        p.extra.insert("veteran".into(), json!(old.clan.name));
        // (the same person already in this world: they're the veteran; else they come along)
        let me = new.clan.id.clone();
        match new.players.iter_mut().find(|q| q.name.eq_ignore_ascii_case(&p.name)) {
            Some(q) => {
                q.extra.insert("veteran".into(), json!(old.clan.name));
                if q.clan == me {
                    q.feel = 3;
                }
            }
            None => new.players.push(p),
        }
    }
    // (the clans that beat you or that you beat in the old career remember)
    let old_rivals: Vec<String> = old.league.as_ref().map(|s| s.rivals.clone()).unwrap_or_default();
    for r in old_rivals {
        let name = old.clan_name(&r);
        let ids: Vec<String> = new.players.iter().filter(|p| new.others.iter().any(|o| o.id == r && o.name == name) && p.clan == r).map(|p| p.id.clone()).take(2).collect();
        for id in ids {
            super::story::remember(new, &id, "memories.oldRival", json!({"clan": old.clan.name}), -1, "");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mr12_then_mr15() {
        assert_eq!(maxrounds(2004, "spring"), 24);
        assert_eq!(maxrounds(2004, "fall"), 24);
        assert_eq!(maxrounds(2004, "winter"), 30);
        assert_eq!(maxrounds(2006, "spring"), 30);
    }

    #[test]
    fn the_pool_changes_with_the_years() {
        for y in 2003..2016 {
            assert_eq!(pool(y).len(), 8, "{y}");
            // the four maps every pool had
            for m in ["de_dust2", "de_inferno", "de_nuke", "de_train"] {
                assert!(pool(y).contains(&m), "{y} {m}");
            }
            assert_eq!(pool(y).contains(&"de_mirage"), (2010..=2012).contains(&y), "{y}: mirage only 2010-12");
        }
        let (came, went) = pool_change(2005);
        assert!(came.contains(&"de_cpl_strike") && came.contains(&"de_russka"));
        assert!(went.contains(&"de_aztec") && went.contains(&"de_cpl_fire"));
        let (came, went) = pool_change(2006);
        assert!(came.contains(&"de_tuscan") && came.contains(&"de_forge") && went.contains(&"de_cpl_mill"));
        assert!(!pool(2004).contains(&"de_tuscan"));
    }

    #[test]
    fn veterans_retire_and_clans_sign_talent() {
        let mut c = super::super::new_career("c-1", "cstrike", 1);
        // everyone in the league old
        for p in c.players.iter_mut() {
            p.age = 40;
        }
        c.year = 2005;
        let before = c.players.len();
        let gone = new_year(&mut c);
        assert!(!gone.is_empty());
        assert!(gone.iter().all(|id| c.player(id).unwrap().clan == super::super::people::LEFT));
        // each other clan's retiree got a replacement; yours left a farewell
        let others_gone = gone.iter().filter(|id| !c.messages.iter().any(|m| m.key == "era.irc.farewell" && m.who == **id)).count();
        assert_eq!(c.players.len(), before + others_gone + c.players.iter().filter(|p| p.clan == super::super::tryouts::TRIAL).count());
        assert!(c.league.as_ref().unwrap().news.iter().any(|n| n.key == "news.mapsChanged"));
        // young players don't retire
        let mut y = super::super::new_career("c-2", "cstrike", 1);
        for p in y.players.iter_mut() {
            p.age = 20;
        }
        assert!(new_year(&mut y).is_empty());
    }

    #[test]
    fn the_finale_the_hall_and_carry_overs() {
        let root = std::env::temp_dir().join(format!("ls-era-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let mut c = super::super::new_career("c-1", "cstrike", 1);
        assert!(!finale_due(&c));
        c.year = FINALE_YEAR;
        c.season = "winter".into();
        c.league.as_mut().unwrap().ended = "semi".into();
        assert!(finale_due(&c));
        let l = write_legacy(&root, &mut c, 7);
        assert_eq!(l["how"], "finale");
        assert!(!finale_due(&c), "once");
        assert_eq!(hall(&root).len(), 1);
        write_legacy(&root, &mut c.clone(), 8);
        assert_eq!(hall(&root).len(), 1, "a career once");
        let mut fresh = super::super::new_career("c-2", "cstrike", 1);
        let fund = fresh.fund;
        carry_over(&mut fresh, &c);
        assert_eq!(fresh.seed(), "c-1", "the same world");
        assert_eq!(fresh.fund, fund + 40);
        assert!(fresh.players.iter().any(|p| p.extra.get("veteran").is_some()));
    }
}
