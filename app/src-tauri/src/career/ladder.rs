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
    super::custom::tier_name(c, division).unwrap_or_else(|| super::regions::league_name_for(c, super::regions::home(c), division))
}

/// The CXL's name in a division (North America's: "CXL Open" ... "CXL Invite"; another region's:
/// regions.rs)
pub fn league_name(division: &str) -> String {
    super::regions::league_name("na", division)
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
        // (a clan you took over is you: Ascension plays in its place, takeover.rs)
        let all: Vec<String> = world::LEAGUE.iter().map(|s| if s.id == c.clan.id { world::HOME.id.to_string() } else { s.id.to_string() }).collect();
        // (a short season: the rival and Ascension always in, the rest in the league's order)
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
    let mut ids = have;
    // (its clans and people from your region's countries, spread over them: C-022, every one of a
    // division was your own country before)
    let home = super::regions::home(c);
    for (i, name) in names.iter().enumerate().skip(made_before) {
        let id = format!("{}{}", &division[..1], i + 1);
        let tag: String = name.split(' ').filter_map(|w| w.chars().next()).collect();
        let clan_level = lo + roll(c, &format!("{id}/level")) % (hi - lo + 1);
        let country = super::regions::country_for(c, home, &format!("{division}/{id}"));
        let mut clan = Clan { id: id.clone(), name: name.clone(), tag, region: country.clone(), ..Default::default() };
        clan.extra.insert("division".into(), json!(division));
        clan.extra.insert("style".into(), json!(styles[roll(c, &format!("{id}/style")) as usize % styles.len()]));
        for (j, pos) in POS.iter().enumerate() {
            let pid = format!("{id}p{}", j + 1);
            // (the region's handles first, then the ladder's and made ones: regions.rs handle)
            let name = super::regions::handle(c, home, &pid);
            let from = if roll(c, &format!("{pid}/away")) % 10 < 8 { country.clone() } else { super::regions::country_for(c, home, &pid) };
            let p = made_player(c.seed(), &pid, &id, pos, clan_level, &name, &from);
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
    // (champions go up, or stay at the top: never down, even last in the table, as a four-clan
    // tier's last place can win the playoffs; L-09)
    if s.ended == "champions" {
        return DIVISIONS[(i + 1).min(top - 1)].into();
    }
    let table = league::standings(&s.clans, &s.fixtures);
    let last = table.last().is_some_and(|r| r.clan == c.clan.id);
    if last && i > 0 {
        return DIVISIONS[i - 1].into();
    }
    div.into()
}

/// What the fund will have at the season's turn: what's in it now and the season's prize
pub fn fund_at_turn(c: &Career) -> i32 {
    c.fund + c.league.as_ref().map_or(0, |s| prize(if s.division.is_empty() { "open" } else { s.division.as_str() }, &s.ended))
}

/// The division you start the next season in (review item 6): where the ladder puts you, or, when
/// the fund can't pay that division's entry fee at the turn (the prize counts), the highest one
/// below it that it can (Main and Open cost nothing). Like a bill the fund can't pay, you go
/// without: the fund never goes under $0, and the league page says so before you start it.
pub fn entering(c: &Career) -> String {
    let want = next_division(c);
    let have = fund_at_turn(c);
    let mut i = DIVISIONS.iter().position(|d| *d == want).unwrap_or(0);
    while i > 0 && entry(DIVISIONS[i]) > have {
        i -= 1;
    }
    DIVISIONS[i].into()
}

/// The ladder on the league page: where you go next season and why (`next` is where you really
/// start; `wanted` where the ladder put you, when the entry fee kept you out of it)
pub fn view(c: &Career) -> Value {
    let ended = c.league.as_ref().is_some_and(|s| !s.ended.is_empty());
    let next = ended.then(|| entering(c));
    let wanted = ended.then(|| next_division(c)).filter(|w| Some(w) != next.as_ref());
    let fee = |d: &Option<String>| d.as_deref().map_or(0, entry);
    // (during the season, the fee for staying where you are: the Fund room warns when the fund is
    // short of it. Going up never is: a champion's prize is more than the next fee, $200 for
    // Premier's $40 and $400 for Invite's $80)
    let div = c.league.as_ref().map(|s| if s.division.is_empty() { "open".to_string() } else { s.division.clone() }).unwrap_or_else(|| "open".into());
    json!({"next": next, "entry": fee(&next), "wanted": wanted, "wantedEntry": fee(&wanted), "fundAtTurn": fund_at_turn(c), "stayEntry": entry(&div), "history": history(c), "divisions": DIVISIONS})
}

/// The next season: the old one into the history, prize money, the season and year on, the
/// division by the ladder (with its clans), a fresh calendar with a preseason scrim, the entry fee
pub fn next_season(c: &mut Career, map_for: &dyn Fn(&str) -> String) -> Result<(), String> {
    let Some(s) = c.league.clone() else { return Err(crate::i18n::Msg::new("career.noSeason", "This career has no season.").en()) };
    if s.ended.is_empty() {
        return Err(crate::i18n::Msg::new("career.seasonOn", "The season isn't over yet.").en());
    }
    // (the World Cyber Gathering first, when you're there or deciding; a year's LAN goes into the history)
    if let Some(why) = super::worlds::holds_season(c) {
        return Err(why);
    }
    // (the world's season played out: what's left settled, the champions into its history; regions.rs)
    super::regions::close_season(c);
    let lan = super::worlds::get(c).and_then(|w| if w.extra.get("stayed").is_some() { Some("stayed".to_string()) } else if w.extra.get("away").is_some() { None } else { Some(w.ended) });
    let div = if s.division.is_empty() { "open".to_string() } else { s.division.clone() };
    let wanted = next_division(c);
    let have = fund_at_turn(c);
    let next = entering(c);
    let table = league::standings(&s.clans, &s.fixtures);
    let place = table.iter().position(|r| r.clan == c.clan.id).map_or(0, |p| p + 1);
    let me = table.iter().find(|r| r.clan == c.clan.id).cloned().unwrap_or_default();
    let won = prize(&div, &s.ended);
    // the history
    // (the calendar's number written down before the history grows: an older save counts it from
    // there; the season's scrapbook kept under this season and year, calendar.rs)
    super::calendar::pin(c);
    super::calendar::archive(c);
    // (the season's own recordings kept under this season and year, before it moves on: K-16)
    super::recordings::keep_past(c);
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
    // (the season's matches kept for the stats export under this season and year, before they
    // move on: statsexport.rs)
    super::statsexport::keep_season(c);
    // (the season's Locker room into its own file, its messages and answered questions: archive.rs)
    super::archive::move_season(c);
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
    // (a sponsor that pulled out is gone for the season it left in: the division's signs again; money.rs)
    c.extra.remove("sponsorGone");
    c.extra.remove("comebackSponsor");
    // (a cheating verdict's ban is for the rest of the season: accuse.rs)
    super::accuse::new_season(c);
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
    // a fresh calendar: the season's weeks (drawn for this calendar: season.rs Draw), then the
    // preseason scrim before them, on the map of your first match against a partner who isn't
    // that week's opponent
    super::calendar::fresh(c);
    let next_name = league_name_in(c, &next);
    season::start_with(c, others, &next_name, &next, &rival, map_for);
    let scrim = &world::NIGHTS[0];
    let first = c.nights.iter().find(|n| n.kind == "match").map(|n| (n.map.clone(), n.vs.clone()));
    let (scrim_map, scrim_vs) = match first {
        Some((map, vs)) if !map.is_empty() => {
            let cal = super::calendar::calendar(c);
            let partner = season::scrim_partner(c, cal, &vs);
            (map, if partner.is_empty() { scrim.vs.to_string() } else { partner })
        }
        _ => (map_for(&super::custom::maps(c).map(|m| m[0].clone()).unwrap_or_else(|| scrim.map.to_string())), scrim.vs.to_string()),
    };
    c.nights.insert(0, super::save::Night { id: scrim.id.into(), kind: scrim.kind.into(), vs: scrim_vs, map: scrim_map, maxrounds: scrim.maxrounds, playall: scrim.playall, state: "next".into(), ..Default::default() });
    // (the fee only for a division the fund can pay: entering)
    c.fund -= entry(&next);
    debug_assert!(entry(&next) == 0 || c.fund >= 0, "the entry fee never takes the fund under $0");
    // (the turn's money in the ledger, both on the new season's first page: C-024 left them out; K-14)
    let next_league = c.league.as_ref().map(|s| s.name.clone()).unwrap_or_default();
    let mut lines = vec![];
    if won > 0 {
        lines.push(json!({"key": "money.seasonPrize", "amount": won, "name": s.name}));
    }
    if entry(&next) > 0 {
        lines.push(json!({"key": "money.leagueEntry", "amount": -entry(&next), "name": next_league}));
    }
    if !lines.is_empty() {
        super::money::ledger_lines(c, lines);
    }
    let key = match DIVISIONS.iter().position(|d| *d == next).cmp(&DIVISIONS.iter().position(|d| *d == div.as_str())) {
        std::cmp::Ordering::Greater => "news.promoted",
        std::cmp::Ordering::Less => "news.relegated",
        _ => "news.stayed",
    };
    let name = c.clan.name.clone();
    if let Some(s) = c.league.as_mut() {
        s.news.push(super::season::News { week: 0, key: key.into(), args: json!({"clan": name, "league": next_name, "prize": won, "entry": entry(&next)}).as_object().cloned().unwrap_or_default() });
    }
    if next != wanted {
        let league = league_name_in(c, &wanted);
        if let Some(s) = c.league.as_mut() {
            s.news.push(super::season::News { week: 0, key: "news.cantEnter".into(), args: json!({"clan": name, "league": league, "entry": entry(&wanted), "fund": have, "instead": next_name}).as_object().cloned().unwrap_or_default() });
        }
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
        assert_eq!((s.division.as_str(), s.name.as_str()), ("main", "CXL Main"));
        assert_eq!((c.season.as_str(), c.year, c.week), ("summer", 2004, 1));
        assert_eq!(c.fund, fund + 100, "Open's champions: $100, no entry for Main");
        // (K-14: the prize in the ledger, on the new season's page)
        let last = c.extra["ledger"].as_array().unwrap().last().unwrap().clone();
        assert_eq!((last["season"].as_str(), last["lines"][0]["key"].as_str(), last["lines"][0]["amount"].as_i64()), (Some("summer"), Some("money.seasonPrize"), Some(100)));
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

    /// Only the playoff champion goes up: first in the table and out in the final stays down
    /// (the glossary's "Open" and the takeover goal say so: review item 3)
    #[test]
    fn topping_the_table_is_not_promotion() {
        let mut c = super::super::new_career("c-topnotup", "cstrike", 1);
        c.league.as_mut().unwrap().level = "quick".into();
        finish(&mut c, 16, 5);
        let s = c.league.as_ref().unwrap();
        let table = league::standings(&s.clans, &s.fixtures);
        assert_eq!(table[0].clan, c.clan.id, "first in the table");
        for ended in ["final", "semi"] {
            c.league.as_mut().unwrap().ended = ended.into();
            assert_eq!(next_division(&c), "open", "{ended}: not promoted");
        }
        c.league.as_mut().unwrap().ended = "champions".into();
        assert_eq!(next_division(&c), "main");
    }

    /// Review item 6: a fund that can't pay the next division's entry fee at the turn doesn't go
    /// under $0 (before: Premier's $40 from $10 left -$30); the clan starts in the highest division
    /// it can pay, the league page says so before the turn, and the news after
    #[test]
    fn an_entry_fee_the_fund_cant_pay_keeps_you_out() {
        let mut c = super::super::new_career("c-entry", "cstrike", 1);
        for _ in 0..2 {
            c.league.as_mut().unwrap().level = "quick".into();
            finish(&mut c, 16, 5);
            next_season(&mut c, &|m| m.to_string()).unwrap();
        }
        assert_eq!(c.league.as_ref().unwrap().division, "premier");
        c.league.as_mut().unwrap().level = "quick".into();
        finish(&mut c, 16, 5);
        // a season out of the playoffs (no prize), first in the table: Premier again, $40 to enter
        c.league.as_mut().unwrap().ended = "missed".into();
        assert_eq!(next_division(&c), "premier");
        // the fund has $50: it pays
        c.fund = 50;
        assert_eq!((entering(&c).as_str(), view(&c)["wanted"].is_null()), ("premier", true));
        // $10: it can't, and the page says so before the turn
        c.fund = 10;
        assert_eq!(entering(&c), "main");
        let v = view(&c);
        assert_eq!((v["next"].as_str(), v["wanted"].as_str(), v["wantedEntry"].as_i64(), v["fundAtTurn"].as_i64()), (Some("main"), Some("premier"), Some(40), Some(10)));
        next_season(&mut c, &|m| m.to_string()).unwrap();
        assert_eq!(c.league.as_ref().unwrap().division, "main");
        assert_eq!(c.fund, 10, "no fee for Main, never under $0");
        assert!(c.league.as_ref().unwrap().news.iter().any(|n| n.key == "news.cantEnter" && n.args["entry"] == 40 && n.args["fund"] == 10));
        // the fee ahead, during the next season: Main costs nothing; a champion's prize always pays
        // the next one up
        assert_eq!(view(&c)["stayEntry"], 0);
        for (d, up) in [("main", "premier"), ("premier", "invite")] {
            assert!(prize(d, "champions") >= entry(up), "{d}");
        }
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

    /// A league week's fixtures as (week, a, b, map)
    fn weeks(c: &Career) -> Vec<(u32, String, String, String)> {
        c.league.as_ref().unwrap().fixtures.iter().filter(|f| f.stage == "league").map(|f| (f.week, f.a.clone(), f.b.clone(), f.map.clone())).collect()
    }

    /// The careerflow walkthrough: season 2 was season 1 again (the same 28 fixtures on the same
    /// maps, the same first scrim), its stats export called season 1 by season 2's name, and the
    /// first-week guide came back
    #[test]
    fn a_new_season_draws_its_own_weeks_keeps_its_stats_named_and_the_first_week_stays_behind() {
        let mut c = super::super::new_career("c-flow", "cstrike", 1);
        c.league.as_mut().unwrap().level = "quick".into();
        // the first calendar is the authored one: you first, the pool in order
        let clans = c.league.as_ref().unwrap().clans.clone();
        let mut authored = league::round_robin(&clans);
        league::balance_home(&mut authored);
        let authored: Vec<(String, String)> = authored.into_iter().flatten().collect();
        let s1 = weeks(&c);
        assert_eq!(s1.iter().map(|f| (f.1.clone(), f.2.clone())).collect::<Vec<_>>(), authored);
        // (fair at home and away from the first season on)
        for a in &clans {
            let home = s1.iter().filter(|f| &f.1 == a).count();
            assert!((3..=4).contains(&home), "season 1, {a}: {home} home weeks");
        }
        let pool = super::super::era::pool_of(&c);
        assert_eq!(s1.iter().find(|f| f.0 == 1).unwrap().3, pool[0]);
        let scrim1 = (c.nights[0].map.clone(), c.nights[0].vs.clone());
        assert!(!super::super::calendar::first_week_done(&c), "a new career: the guide's first week");
        let (season, year) = (c.season.clone(), c.year);
        // a match of the season with a result, for the stats export
        let w1 = c.nights.iter().find(|n| n.kind == "match").unwrap().id.clone();
        c.night_mut(&w1).unwrap().result = Some(super::super::save::Outcome { score: [16, 4], map: "de_dust2".into(), ..Default::default() });
        finish(&mut c, 5, 16);
        assert!(super::super::calendar::first_week_done(&c));
        next_season(&mut c, &|m| m.to_string()).unwrap();
        assert_ne!(c.season, season);
        // the first week is behind the career: a new season's calendar has nothing played, the
        // guide still doesn't come back (calendar 2, and the season in the history)
        assert!(c.nights.iter().all(|n| n.state != "done"));
        assert!(super::super::calendar::first_week_done(&c), "the first-week guide is once a career");
        // the stats export keeps the season under its own name
        let kept = &c.moved.stats;
        assert_eq!(kept.len(), 1);
        assert_eq!((kept[0]["season"].as_str().unwrap(), kept[0]["year"].as_u64().unwrap() as u32), (season.as_str(), year), "kept under the season it was");
        assert_eq!(kept[0]["matches"].as_array().unwrap().len(), 1);
        // a fresh draw: other pairings week to week, the pool's maps in another order
        let s2 = weeks(&c);
        assert_eq!(s2.len(), s1.len(), "every clan still plays every other once");
        assert_ne!(s1, s2, "season 2 isn't season 1 again");
        let by_week = |s: &[(u32, String, String, String)]| (1..=7).map(|w| s.iter().find(|f| f.0 == w).unwrap().3.clone()).collect::<Vec<_>>();
        let (m1, m2) = (by_week(&s1), by_week(&s2));
        assert_ne!(m1, m2, "the maps come in another order");
        let me = c.clan.id.clone();
        let mine = |s: &[(u32, String, String, String)]| s.iter().filter(|f| f.1 == me || f.2 == me).map(|f| if f.1 == me { f.2.clone() } else { f.1.clone() }).collect::<Vec<_>>();
        assert_ne!(mine(&s1), mine(&s2), "your opponents come in another order");
        // still a round robin, fair at home and away: everyone meets everyone once, 3 or 4 home weeks
        let s = c.league.as_ref().unwrap();
        for a in &s.clans {
            let met: std::collections::BTreeSet<&String> = s2.iter().filter(|f| &f.1 == a || &f.2 == a).map(|f| if &f.1 == a { &f.2 } else { &f.1 }).collect();
            assert_eq!(met.len(), s.clans.len() - 1, "{a} meets everyone");
            let home = s2.iter().filter(|f| &f.1 == a).count();
            assert!((3..=4).contains(&home), "{a}: {home} home weeks");
        }
        // the preseason scrim is on your first match's map, against someone who isn't its opponent
        let first = c.nights.iter().find(|n| n.kind == "match").unwrap().clone();
        assert_eq!(c.nights[0].id, "scrim1");
        assert_eq!(c.nights[0].map, first.map);
        assert_ne!(c.nights[0].vs, first.vs);
        assert_ne!((c.nights[0].map.clone(), c.nights[0].vs.clone()), scrim1, "not the same first scrim");
        // the same save draws the same season (a reload doesn't reshuffle it)
        let d1 = season::Draw::of(&c);
        let d2 = season::Draw::of(&c.clone());
        assert_eq!((d1.order(&s.clans), d1.maps(8, false), d1.flip), (d2.order(&s.clans), d2.maps(8, false), d2.flip));
        // and the next season another again
        let s2c = c.clone();
        let mut c3 = s2c;
        finish(&mut c3, 5, 16);
        next_season(&mut c3, &|m| m.to_string()).unwrap();
        assert_ne!(weeks(&c3), s2);
    }
}
