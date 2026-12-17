//! The ladder and the years (CAREER-PLAN.md 2.5, 9.2, Slice 6): Open, Main, Premier, Invite.
//! Win your division's playoffs to move up; finish last in Main or above to drop. Seasons go
//! spring, summer, fall, winter, then the next year. Each division above Open has its own seven
//! clans, made for this career the first time you get there (seeded: the same clans every time).
//! The fund gets the prize money at the end of a season and pays the entry for Premier and Invite.

use super::save::{Career, Clan, Player, Stats};
use super::{league, season, world};
use serde_json::{json, Value};

pub const DIVISIONS: &[&str] = &["open", "main", "premier", "invite"];
pub const SEASONS: &[&str] = &["spring", "summer", "fall", "winter"];

/// How strong a division's clans are (their players' level, low and high)
fn level(division: &str) -> (u32, u32) {
    match division {
        "main" => (58, 70),
        "premier" => (64, 76),
        "invite" => (70, 82),
        _ => (50, 66),
    }
}

/// Prize money at a season's end, by how it ended and the division (Open's, doubled each step up)
pub fn prize(division: &str, ended: &str) -> i32 {
    let base = match ended {
        "champions" => 100,
        "final" => 50,
        "semi" => 20,
        _ => 0,
    };
    base << DIVISIONS.iter().position(|d| *d == division).unwrap_or(0)
}

/// The entry fee for a division's season (Premier and Invite)
pub fn entry(division: &str) -> i32 {
    match division {
        "premier" => 40,
        "invite" => 80,
        _ => 0,
    }
}

/// The league's name in a division of this career (a custom league's own: custom.rs)
pub fn league_name_in(c: &Career, division: &str) -> String {
    super::custom::tier_name(c, division).unwrap_or_else(|| super::regions::league_name(super::regions::home(c), division))
}

/// The Dial Tone League's name in a division (North America's; another region's: regions.rs)
pub fn league_name(division: &str) -> String {
    match division {
        "main" => "Dial Tone League Main",
        "premier" => "Dial Tone Premier",
        "invite" => "Dial Tone Invite",
        _ => world::LEAGUE_NAME,
    }
    .into()
}

fn roll(c: &Career, key: &str) -> u32 {
    roll_in(c.seed(), key)
}

/// The same roll from a seed alone (a league file's made players: custom.rs)
pub fn roll_in(seed: &str, key: &str) -> u32 {
    let mut h: u32 = 2166136261;
    for b in seed.bytes().chain(key.bytes()) {
        h = (h ^ b as u32).wrapping_mul(16777619);
    }
    (h ^ (h >> 15)).wrapping_mul(2246822519) >> 3
}

/// A made player of a clan at `clan_level`: each skill around it (the AWPer's aim a bit higher),
/// the gun by position, age 16-31; seeded by `seed` and his id
pub fn made_player(seed: &str, pid: &str, clan: &str, pos: &str, clan_level: u32, name: &str, region: &str) -> Player {
    let r = |key: &str| roll_in(seed, &format!("{pid}/{key}"));
    let around = |key: &str, bonus: u32| (clan_level + r(key) % 11 + bonus).saturating_sub(5).clamp(30, 92) as u8;
    Player {
        id: pid.into(),
        name: name.into(),
        clan: clan.into(),
        pos: pos.to_string(),
        stats: Stats { aim: around("aim", if pos == "awp" { 3 } else { 0 }), reflexes: around("ref", 0), nerve: around("ner", 0), teamwork: around("team", 0), aggression: (30 + r("agg") % 50) as u8, utility: around("util", 0) },
        gun: match pos {
            "awp" => "awp",
            "support" | "anchor" => "m4a1",
            _ => "ak47",
        }
        .into(),
        age: (16 + r("age") % 16) as u8,
        region: region.into(),
        pitch: (85 + r("pitch") % 30) as u8,
        ..Default::default()
    }
}

pub const ADJ: &[&str] = &["Midnight", "Static", "Broken", "Lucky", "Silent", "Rusty", "Neon", "Cold", "Paper", "Iron", "Velvet", "Crooked", "Lazy", "Atomic", "Plastic", "Hollow", "Second", "Quiet", "Loud", "Spare"];
pub const NOUN: &[&str] = &["Fridges", "Ravens", "Bandits", "Monks", "Pixels", "Toasters", "Wolves", "Sockets", "Kings", "Ghosts", "Cowboys", "Sharks", "Owls", "Pilots", "Hammers", "Comets", "Couches", "Mice", "Antennas", "Lanterns"];
pub const HANDLES: &[&str] = &[
    "z4p", "M0rtar", "f1zz", "Br33ze", "k3ttle", "R0ck", "dvst", "V0rtex", "t0ad", "Qu1ll", "snipz", "Br1ck", "j0lt", "Emb3r", "n4cho", "C1pher", "w1sp", "G4uge", "P3bble", "R00k",
    "fuz3", "Bl1nk", "m4rble", "St4tic", "h3x", "Pyl0n", "crumbz", "R1vet", "gvst", "T3mpo", "l0af", "M4ntis", "dr1ft", "S0cket", "b0lt", "L4rch", "p1p", "H4zard", "1nk", "F4ble",
];
pub const POS: &[&str] = &["entry", "awp", "support", "lurk", "anchor"];

/// A division's other clans (seven, or five in a short season: length.rs): the ones made before,
/// else new ones (with their players)
pub fn clans_for(c: &mut Career, division: &str) -> Vec<String> {
    // (a custom league: its tier's clans as the player made them, custom.rs)
    if let Some(ids) = super::custom::tier_clans(c, division) {
        return ids;
    }
    let need = super::length::division_size(c) - 1;
    if division == "open" {
        // (another region's Open: its own clans, its rival always in; regions.rs)
        if super::regions::home(c) != "na" {
            let mut all = super::regions::open_ids(c);
            // (a clan you took over is you: the region's newcomer plays in its place, takeover.rs)
            if let Some(i) = all.iter().position(|id| *id == c.clan.id) {
                all[i] = super::regions::newcomer(c);
            }
            let rival = super::regions::open_rival(c);
            return fit(all, need, &[rival.as_str()]);
        }
        // (a clan you took over is you: Basement Heroes plays in its place, takeover.rs)
        let all: Vec<String> = world::LEAGUE.iter().map(|s| if s.id == c.clan.id { world::HOME.id.to_string() } else { s.id.to_string() }).collect();
        // (a short season: the rival and Basement Heroes always in, the rest in the league's order)
        return fit(all, need, &[world::RIVAL.id, world::HOME.id]);
    }
    let have: Vec<String> = c.others.iter().filter(|o| o.extra.get("division").and_then(|v| v.as_str()) == Some(division)).map(|o| o.id.clone()).collect();
    if have.len() >= need {
        return have.into_iter().take(need).collect();
    }
    let (lo, hi) = super::curve::level(c, division, level(division));
    let taken_names: Vec<String> = c.others.iter().map(|o| o.name.clone()).collect();
    // (the names, no word used twice in a division, none taken; a division made for short seasons
    // and grown to eight later keeps its five and adds names after them)
    let mut names: Vec<String> = have.iter().map(|id| c.clan_name(id)).collect();
    let made_before = names.len();
    let (ka, kn) = (roll(c, &format!("{division}/adj")) as usize, roll(c, &format!("{division}/noun")) as usize);
    let mut i = 0usize;
    while names.len() < need && i < 400 {
        let adj = ADJ[(ka + i * 7) % ADJ.len()];
        let noun = NOUN[(kn + i * 3) % NOUN.len()];
        let n = format!("{adj} {noun}");
        let used = names.iter().any(|x| x.starts_with(&format!("{adj} ")) || x.ends_with(&format!(" {noun}")));
        if !used && !taken_names.contains(&n) && n != c.clan.name {
            names.push(n);
        }
        i += 1;
    }
    let styles = ["rush", "awp", "slow", "fakes", "plain"];
    // (the handles nobody has, in turn from a seeded start; one taken by then, or every one taken
    // after a few divisions, gets a number: never two players with one name, never "anon")
    let mut taken: Vec<String> = c.players.iter().map(|p| p.name.to_lowercase()).collect();
    let free: Vec<&str> = HANDLES.iter().copied().filter(|h| !taken.contains(&h.to_lowercase())).collect();
    let pool: Vec<&str> = if free.is_empty() { HANDLES.to_vec() } else { free };
    let mut hx = roll(c, division) as usize % HANDLES.len();
    let mut ids = have;
    // (its clans and people from your region's countries: your own country when it's one of them)
    let home = super::regions::home(c);
    let home_country = c.clan.region.clone();
    for (i, name) in names.iter().enumerate().skip(made_before) {
        let id = format!("{}{}", &division[..1], i + 1);
        let tag: String = name.split(' ').filter_map(|w| w.chars().next()).collect();
        let clan_level = lo + roll(c, &format!("{id}/level")) % (hi - lo + 1);
        let country = if super::regions::of_country(&home_country) == home { home_country.clone() } else { super::regions::country_for(c, home, &id) };
        let mut clan = Clan { id: id.clone(), name: name.clone(), tag, region: country.clone(), ..Default::default() };
        clan.extra.insert("division".into(), json!(division));
        clan.extra.insert("style".into(), json!(styles[roll(c, &format!("{id}/style")) as usize % styles.len()]));
        for (j, pos) in POS.iter().enumerate() {
            let pid = format!("{id}p{}", j + 1);
            let handle = pool[hx % pool.len()];
            hx += 1;
            let mut name = handle.to_string();
            let mut n = 2;
            while taken.contains(&name.to_lowercase()) {
                name = format!("{handle}{n}");
                n += 1;
            }
            taken.push(name.to_lowercase());
            let p = made_player(c.seed(), &pid, &id, pos, clan_level, &name, &country);
            c.players.push(p);
        }
        c.others.push(clan);
        ids.push(id);
    }
    ids
}

/// `need` of the clans in order, the ones in `keep` always among them (a short season's Open)
pub fn fit(all: Vec<String>, need: usize, keep: &[&str]) -> Vec<String> {
    if all.len() <= need {
        return all;
    }
    let kept = all.iter().filter(|id| keep.contains(&id.as_str())).count().min(need);
    let mut room = need - kept;
    let mut out = Vec::new();
    for id in all {
        if keep.contains(&id.as_str()) && out.len() < need {
            out.push(id);
        } else if room > 0 {
            room -= 1;
            out.push(id);
        }
    }
    out
}

/// Where a season leaves you: up one, down one, or the same
pub fn next_division(c: &Career) -> String {
    let Some(s) = &c.league else { return "open".into() };
    let div = if s.division.is_empty() { "open" } else { s.division.as_str() };
    let i = DIVISIONS.iter().position(|d| *d == div).unwrap_or(0);
    // (a custom league has its own count of tiers: custom.rs)
    let top = super::custom::tier_count(c).unwrap_or(DIVISIONS.len()).min(DIVISIONS.len());
    if i >= top {
        return DIVISIONS[top - 1].into();
    }
    if s.ended == "champions" && i + 1 < top {
        return DIVISIONS[i + 1].into();
    }
    let table = league::standings(&s.clans, &s.fixtures);
    let last = table.last().is_some_and(|r| r.clan == c.clan.id);
    if last && i > 0 {
        return DIVISIONS[i - 1].into();
    }
    div.into()
}

/// The next season: the old one into the history, prize money, the season and year on, the
/// division by the ladder (with its clans), a fresh calendar with a preseason scrim, the entry fee
pub fn next_season(c: &mut Career, map_for: &dyn Fn(&str) -> String) -> Result<(), String> {
    let Some(s) = c.league.clone() else { return Err(crate::i18n::Msg::new("career.noSeason", "This career has no season.").en()) };
    if s.ended.is_empty() {
        return Err(crate::i18n::Msg::new("career.seasonOn", "The season isn't over yet.").en());
    }
    // (the World Finals first, when you're there or deciding; a year's LAN goes into the history)
    if let Some(why) = super::worlds::holds_season(c) {
        return Err(why);
    }
    // (the world's season played out: what's left settled, the champions into its history; regions.rs)
    super::regions::close_season(c);
    let lan = super::worlds::get(c).and_then(|w| if w.extra.get("stayed").is_some() { Some("stayed".to_string()) } else if w.extra.get("away").is_some() { None } else { Some(w.ended) });
    let div = if s.division.is_empty() { "open".to_string() } else { s.division.clone() };
    let next = next_division(c);
    let table = league::standings(&s.clans, &s.fixtures);
    let place = table.iter().position(|r| r.clan == c.clan.id).map_or(0, |p| p + 1);
    let me = table.iter().find(|r| r.clan == c.clan.id).cloned().unwrap_or_default();
    let won = prize(&div, &s.ended);
    // the history
    // (the calendar's number written down before the history grows: an older save counts it from
    // there; the season's scrapbook kept under this season and year, calendar.rs)
    super::calendar::pin(c);
    super::calendar::archive(c);
    let moments = super::consequences::moments(c);
    let entry_line = json!({"season": c.season, "year": c.year, "division": div, "league": s.name, "place": place, "clans": table.len(), "won": me.won, "lost": me.lost, "ended": s.ended, "prize": won, "worlds": lan, "moments": moments});
    c.extra.remove("worlds");
    // (the champion into the league's history: past.rs)
    super::past::record(c, &s);
    let hist = c.extra.entry("history").or_insert_with(|| json!([]));
    if let Some(a) = hist.as_array_mut() {
        a.push(entry_line);
    }
    c.fund += won;
    // the season and year on
    let si = SEASONS.iter().position(|x| *x == c.season).unwrap_or(0);
    if si + 1 >= SEASONS.len() {
        c.year += 1;
        c.season = SEASONS[0].into();
    } else {
        c.season = SEASONS[si + 1].into();
    }
    c.week = 1;
    super::consequences::new_season(c);
    // co-op: the rival curve counts people, set between seasons only (coop/mod.rs)
    let (lo, hi) = level(&div);
    super::coop::season_shift(c, (lo + hi) as f32 / 2.0);
    // the division and its clans; a clan brought in from a roster takes the weakest one's place
    let mut others = clans_for(c, &next);
    let joining: Vec<String> = c.extra.get("joining").and_then(|v| serde_json::from_value(v.clone()).ok()).unwrap_or_default();
    for id in joining {
        if others.contains(&id) || !c.others.iter().any(|o| o.id == id) {
            continue;
        }
        if let Some(weakest) = others.iter().min_by_key(|o| (super::quick::strength(&season::five(c, o)) * 10.0) as i64).cloned() {
            others.retain(|o| *o != weakest);
            others.push(id.clone());
            // (a custom league keeps it: the tier lists it from now on, custom.rs)
            super::custom::join_tier(c, &next, &id, &weakest);
        }
    }
    c.extra.remove("joining");
    let open_rival = super::regions::open_rival(c);
    let rival = if next == "open" && open_rival != c.clan.id && !super::custom::on(c) && others.contains(&open_rival) {
        open_rival
    } else {
        // (the strongest of them)
        others.iter().max_by_key(|id| (super::quick::strength(&season::five(c, id)) * 10.0) as i64).cloned().unwrap_or_default()
    };
    // a fresh calendar: the preseason scrim, then the season's weeks (the season's matches kept
    // for the stats export first)
    super::statsexport::keep_season(c);
    super::calendar::fresh(c);
    let scrim = &world::NIGHTS[0];
    let scrim_map = super::custom::maps(c).map(|m| m[0].clone()).unwrap_or_else(|| scrim.map.to_string());
    c.nights.push(super::save::Night { id: scrim.id.into(), kind: scrim.kind.into(), vs: scrim.vs.into(), map: map_for(&scrim_map), maxrounds: scrim.maxrounds, playall: scrim.playall, state: "next".into(), ..Default::default() });
    let next_name = league_name_in(c, &next);
    season::start_with(c, others, &next_name, &next, &rival, map_for);
    c.fund -= entry(&next);
    let key = match DIVISIONS.iter().position(|d| *d == next).cmp(&DIVISIONS.iter().position(|d| *d == div.as_str())) {
        std::cmp::Ordering::Greater => "news.promoted",
        std::cmp::Ordering::Less => "news.relegated",
        _ => "news.stayed",
    };
    let name = c.clan.name.clone();
    if let Some(s) = c.league.as_mut() {
        s.news.push(super::season::News { week: 0, key: key.into(), args: json!({"clan": name, "league": next_name, "prize": won, "entry": entry(&next)}).as_object().cloned().unwrap_or_default() });
    }
    Ok(())
}

/// The seasons played (newest last)
pub fn history(c: &Career) -> Vec<Value> {
    c.extra.get("history").and_then(|h| h.as_array()).cloned().unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn finish(c: &mut Career, us: u32, them: u32) {
        // every match of yours at that score, the rest by the quick model, until the season ends
        for _ in 0..12 {
            let Some(n) = c.nights.iter().find(|n| n.state != "done" && n.kind == "match").cloned() else { break };
            let o = super::super::save::Outcome { score: [us, them], how: "play".into(), ..Default::default() };
            c.night_mut(&n.id).unwrap().state = "done".into();
            season::after_my_night(c, &n, &o);
        }
    }

    #[test]
    fn champions_go_up_with_the_prize_and_new_clans() {
        let mut c = super::super::new_career("c-ladder", "cstrike", 1);
        c.league.as_mut().unwrap().level = "quick".into();
        finish(&mut c, 16, 5);
        assert_eq!(c.league.as_ref().unwrap().ended, "champions");
        assert_eq!(next_division(&c), "main");
        let fund = c.fund;
        next_season(&mut c, &|m| m.to_string()).unwrap();
        let s = c.league.as_ref().unwrap();
        assert_eq!((s.division.as_str(), s.name.as_str()), ("main", "Dial Tone League Main"));
        assert_eq!((c.season.as_str(), c.year, c.week), ("summer", 2004, 1));
        assert_eq!(c.fund, fund + 100, "Open's champions: $100, no entry for Main");
        // seven new clans with five players each, stronger than Open's on average
        assert_eq!(s.clans.len(), 8);
        let made: Vec<&Clan> = c.others.iter().filter(|o| o.extra.get("division").and_then(|v| v.as_str()) == Some("main")).collect();
        assert_eq!(made.len(), 7);
        for o in &made {
            assert_eq!(season::five(&c, &o.id).len(), 5, "{}", o.name);
        }
        let avg = |ids: Vec<String>| ids.iter().map(|id| super::super::quick::strength(&season::five(&c, id))).sum::<f32>() / ids.len() as f32;
        assert!(avg(made.iter().map(|o| o.id.clone()).collect()) > avg(world::LEAGUE.iter().map(|s| s.id.to_string()).collect()));
        // a fresh calendar: the preseason scrim first; the history kept
        assert_eq!(c.nights[0].id, "scrim1");
        assert_eq!(c.nights.iter().filter(|n| n.kind == "match").count(), 7);
        assert_eq!(history(&c).len(), 1);
        assert_eq!(history(&c)[0]["ended"], "champions");
        assert!(s.news.iter().any(|n| n.key == "news.promoted"));
        // no word twice among a division's names
        let words: Vec<&str> = made.iter().flat_map(|o| o.name.split(' ')).collect();
        let mut w2 = words.clone();
        w2.sort();
        w2.dedup();
        assert_eq!(w2.len(), words.len(), "{words:?}");
        // the same clans again if you come back to Main (made once)
        let made_ids: Vec<String> = made.iter().map(|o| o.id.clone()).collect();
        assert_eq!(clans_for(&mut c, "main"), made_ids);
        // a clan brought in from a roster joins the next season in the weakest one's place
        let r = super::super::rosters::roster_of(&c);
        let imp = super::super::rosters::as_rival(&mut c, &r).unwrap();
        c.league.as_mut().unwrap().ended = "missed".into();
        next_season(&mut c, &|m| m.to_string()).unwrap();
        assert!(c.league.as_ref().unwrap().clans.contains(&imp));
        assert_eq!(c.league.as_ref().unwrap().clans.len(), 8);
        // names never clash
        let mut names: Vec<String> = c.players.iter().map(|p| p.name.to_lowercase()).collect();
        names.sort();
        let n = names.len();
        names.dedup();
        assert_eq!(names.len(), n);
    }

    #[test]
    fn last_drops_a_division_and_winter_turns_the_year() {
        let mut c = super::super::new_career("c-drop", "cstrike", 1);
        c.league.as_mut().unwrap().level = "quick".into();
        finish(&mut c, 16, 5);
        next_season(&mut c, &|m| m.to_string()).unwrap();
        c.league.as_mut().unwrap().level = "quick".into();
        // lose everything in Main: last, back to Open
        finish(&mut c, 0, 16);
        {
            let s = c.league.as_ref().unwrap();
            let open: Vec<String> = s.fixtures.iter().filter(|f| f.score.is_none()).map(|f| format!("{}{} {}-{}", f.stage, f.week, f.a, f.b)).collect();
            let mine: Vec<String> = c.nights.iter().map(|n| format!("{}:{}", n.id, n.state)).collect();
            assert!(!s.ended.is_empty(), "open {open:?} queue {:?} nights {mine:?}", s.queue);
        }
        assert_eq!(next_division(&c), "open");
        c.season = "winter".into();
        next_season(&mut c, &|m| m.to_string()).unwrap();
        assert_eq!((c.season.as_str(), c.year), ("spring", 2005));
        assert_eq!(c.league.as_ref().unwrap().division, "open");
        assert!(c.league.as_ref().unwrap().clans.contains(&"ns".to_string()));
        // not before the season's over
        assert!(next_season(&mut c, &|m| m.to_string()).is_err());
        assert_eq!((prize("invite", "champions"), entry("invite"), prize("open", "missed")), (800, 80, 0));
    }
}
