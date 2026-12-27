//! Career (Loner-Strike 2.0.0): you run a CS clan around 2003-2007, and its nights are real
//! CS matches with named bots (CAREER-PLAN.md). This is the first playable slice (part 8,
//! "One scrim and one night vs Rampage Gaming"): a pre-made clan, a scrim, a match night against
//! Rampage Gaming played in the game, the real result back, the Locker room reacting to it, and
//! people remembering.
//!
//! - world.rs: the pre-made clans and nights
//! - save.rs: a career on disk (folder per career, checksum, three copies, journal)
//! - night.rs: the files the game plays a night from, and the result it writes
//! - story.rs: Locker room messages, events and memories
//!
//! API (the panel's Career page):
//!   GET  /api/career                      every career on this computer
//!   POST /api/career/new                  starts one (the pre-made clan); start_year 2003-2007 and
//!                                         length normal|short (length.rs)
//!   POST /api/career/:id/length           {length: "normal"}: short seasons to normal between
//!                                         two seasons
//!   GET  /api/career/:id                  one career; brings in a finished night's result
//!   POST /api/career/:id/answer           {event, choice}: a Locker room answer
//!   POST /api/career/:id/say              {chan, to?, text, event?, labels}: your typed line, IRC
//!                                         style (irc.rs: @nick, nick:, a name anywhere; /me, /msg,
//!                                         /query, /close; an event's answer counts as its nearest
//!                                         choice); {replies} who the page asks /reply for next
//!   POST /api/career/:id/query            {do: open|close, who}: a private message window
//!   POST /api/career/:id/reply            {chan, to, text, event?, history, memories}: their
//!                                         answer, the model's (waited for while it starts) or a
//!                                         written one; {how: ai|written|none}
//!   POST /api/career/:id/play             {night, how: play|watch, resume}: starts the game for
//!                                         that night (watch: you spectate, the bench plays)
//!   POST /api/career/:id/skip             {night, resume}: bots play it on a hidden server at 3x
//!   POST /api/career/:id/stop             stops that (it can go on later from its last round)
//!   POST /api/career/:id/delete           removes it
//!   POST /api/career/:id/feel             game feel: {set, mute, quakeLeague} the settings,
//!                                         {do: hof, night, round} a Hall of Fame round,
//!                                         {do: scrapDelete, night} a night's scrapbook pictures
//!   GET  /api/career/:id/report?night=    a night's match report (the MOTD page, as HTML)
//!   GET  /api/career/:id/scrapbook/:name  a scrapbook picture
//!   GET  /career-report/:token            the MOTD page for the game (local listener only,
//!                                         no header: CS 1.6's MOTD browser can't send one)

pub mod archive; // past seasons' Locker room and stats beside career.json (soak S-02)
pub mod clan;
pub mod coach;
pub mod accuse;
pub mod budget;
pub mod calendar; // night uids unique across seasons, the scrapbook kept from past ones
pub mod cups;
pub mod more;
pub mod pickup;
pub mod transfers;
pub mod events;
pub mod feel;
pub mod gear;
pub mod life;
pub mod looks;
pub mod rep;
pub mod rest;
pub mod rivalry;
pub mod site;
pub mod scene; // the league forum's everyday threads (scrims, LF posts, results, roster news)
pub mod kick;
pub mod knows;
pub mod lockermem; // what was said in the Locker room, remembered in real matches
pub mod consequences;
pub mod coop;
pub mod crash;
pub mod curve;
pub mod custom;
pub mod era;
pub mod friends;
pub mod ladder;
pub mod league;
pub mod length;
pub mod past;
pub mod lineup;
pub mod maps;
pub mod money;
pub mod night;
pub mod pace;
pub mod alerts; // Career desktop notifications: which moments notify and how (careernotify.rs shows them)
pub mod people;
pub mod persona; // a person's own photo, model on each side and voice (Looks)
pub mod playbook;
pub mod quick;
pub mod recordings;
pub mod bundle; // the career file with everything: recordings, scrapbook pictures, the clan site (K-27)
pub mod regions; // 2.0.0 Career phase B: seven regions, regional cups, the World Cyber Gathering's field
pub mod reputation;
pub mod role;
pub mod rosters;
pub mod scouting;
pub mod season;
pub mod statsexport; // 2.0.0: Career stats as CSV / JSON files
pub mod tryouts;
pub mod worlds;
pub mod save;
pub mod story;
pub mod halftime; // the coach at half-time, in his own words, and his map
pub mod deck; // the Locker room deck as data (deck.json): events, chatter, what each choice does
pub mod takeover;
pub mod together; // calling experience and team chemistry: grown in Career, told to the bot brain
pub mod talk;
pub mod irc; // the Locker room as an IRC client: who a line is said to, who answers, queries
pub mod world;
pub mod oldworld; // the world's names before 2.0's (an old save keeps them)
pub mod live; // the live match page: the map, the kill feed, K/D (2.0 Career phase B)

use crate::panel_api::from_panel;
use crate::server::Shared;
use axum::extract::{Path as UrlPath, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use axum::{Json, Router};
use save::{Career, Clan, Night, Outcome, Player, Stats};
use serde::Deserialize;
use serde_json::{json, Value};
use std::sync::Mutex;

/// One change to a career at a time (answers, a night starting, a result coming in)
static LOCK: Mutex<()> = Mutex::new(());

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn player(seed: &world::Seed, clan: &str) -> Player {
    Player {
        id: seed.id.into(),
        name: seed.name.into(),
        clan: clan.into(),
        pos: seed.pos.into(),
        stats: Stats { aim: seed.aim, reflexes: seed.reflexes, nerve: seed.nerve, teamwork: seed.teamwork, aggression: seed.aggression, utility: seed.utility },
        gun: seed.gun.into(),
        age: seed.age,
        region: seed.region.into(),
        arch: if seed.arch == "-" { String::new() } else { seed.arch.into() },
        traits: seed.traits.into(),
        pitch: seed.pitch,
        feel: seed.feel,
        bench: clan == world::HOME.id && seed.id == world::BENCH,
        ..Default::default()
    }
}

fn clan(seed: &world::ClanSeed) -> Clan {
    let mut k = Clan { id: seed.id.into(), name: seed.name.into(), tag: seed.tag.into(), region: seed.region.into(), ..Default::default() };
    // (its written crest, world.rs LOGOS)
    if let Some(l) = world::logo_for(seed.name) {
        k.extra.insert("logo".into(), l);
    }
    k
}

/// Whether the league plays on the quick model (Match simulation Quick: no server ever runs)
fn league_quick(c: &Career) -> bool {
    c.league.as_ref().is_some_and(|s| s.level == "quick")
}

/// A pool map in the game's own version: Condition Zero has its own _cz versions of only these
/// five (maps.rs); the rest (nuke, train and the era maps) it plays from cstrike/maps. Every
/// conversion for Condition Zero goes through here (nights, fixtures, the World Cyber Gathering, scrims).
fn map_for(game: &str, map: &str) -> String {
    match (game, map) {
        ("czero", "de_dust2" | "de_inferno" | "de_aztec" | "de_cbble" | "de_dust") => format!("{map}_cz"),
        _ => map.into(),
    }
}

/// How a new career starts (length.rs): the year (spring 2003-2007) and short or normal seasons
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Start {
    pub year: u32,
    pub short: bool,
}

impl Default for Start {
    fn default() -> Self {
        Start { year: length::DEFAULT_YEAR, short: false }
    }
}

/// A new career from the pre-made world (spring 2004, normal seasons)
pub fn new_career(id: &str, game: &str, at: u64) -> Career {
    new_career_with(id, game, at, &Start::default())
}

/// A new career from the pre-made world, starting in `start`'s year with its season length (the
/// world's past before it is written by past.rs, once the world code is known)
pub fn new_career_with(id: &str, game: &str, at: u64, start: &Start) -> Career {
    let mut c = Career {
        version: save::VERSION,
        id: id.into(),
        name: world::HOME.name.into(),
        game: game.into(),
        created: at,
        played: at,
        year: start.year,
        season: "spring".into(),
        week: 1,
        consequences: "standard".into(),
        pace: "own".into(),
        fund: 60,
        clan: clan(&world::HOME),
        // the league's clans (Rampage Gaming among them), then the scrim partner
        others: world::LEAGUE.iter().map(|s| clan(s)).chain([clan(&world::SPARRING)]).collect(),
        ..Default::default()
    };
    // (2.0's names: a save from before has no mark and keeps its own, oldworld.rs)
    c.extra.insert(world::NAMES_KEY.into(), json!(world::NAMES));
    for seed in [&world::HOME].into_iter().chain(world::LEAGUE.iter().copied()).chain([&world::SPARRING]) {
        c.players.extend(seed.players.iter().map(|p| player(p, seed.id)));
    }
    // (the pre-made world is the CXL's: North America, regions.rs)
    regions::set_home(&mut c, "na");
    c.nights = world::NIGHTS
        .iter()
        .map(|n| Night { id: n.id.into(), kind: n.kind.into(), vs: n.vs.into(), map: map_for(game, n.map), maxrounds: n.maxrounds, playall: n.playall, knife: n.knife, overtime: n.overtime, state: "next".into(), ..Default::default() })
        .collect();
    // (the year and the season length, before the season: its clans, weeks, rules and maps)
    let _ = length::set(&mut c, start.year, if start.short { "short" } else { "normal" });
    // the season: the league's calendar and your nights in it (week 1: Rampage Gaming)
    season::start(&mut c, &|m| map_for(game, m));
    // (the year's rules for the written nights too: MR12 in spring 2004, era.rs)
    let rounds = era::maxrounds_now(&c);
    for n in c.nights.iter_mut().filter(|n| n.kind == "match") {
        n.maxrounds = rounds;
    }
    story::opening(&mut c);
    c
}

/// A new career with your own clan (Slice 4): nobody but you, eight candidates in #findclan, the
/// same league and calendar as the pre-made world (your clan in Ascension' place)
pub fn new_own_career(id: &str, game: &str, at: u64, clan: Clan) -> Career {
    new_own_career_with(id, game, at, clan, &Start::default())
}

pub fn new_own_career_with(id: &str, game: &str, at: u64, clan: Clan, start: &Start) -> Career {
    let mut c = new_career_with(id, game, at, start);
    c.name = clan.name.clone();
    c.clan = clan;
    // (the pre-made clan's players and Locker room go; your home country's region is where you
    // play: its Open's clans, the CXL's in North America; regions.rs)
    c.players.retain(|p| p.clan != world::HOME.id);
    regions::place(&mut c);
    c.messages.clear();
    c.events.clear();
    c.league = None;
    // (the pre-made league's nights go with it: the season below makes your region's)
    c.nights.retain(|n| world::NIGHTS.iter().any(|s| s.id == n.id));
    let cands = tryouts::candidates(&c);
    c.players.extend(cands);
    season::start(&mut c, &|m| map_for(game, m));
    tryouts::opening(&mut c);
    c
}

/// A new career's id: c-<date>-<n>, the first free one
fn fresh_id(root: &std::path::Path) -> String {
    let day = now() / 86400;
    (1..).map(|n| format!("c-{day}-{n}")).find(|id| !root.join(id).exists()).unwrap()
}

/// What the page needs besides the career itself
fn view(c: &Career, live: Option<Value>) -> Value {
    // (a change that benched the caller - a story, tryouts, a lineup - is saved with the handover,
    // save_to: the reply shows it too, the new caller and his line in #clan, not the old caller
    // until the next reload; STAB-C8)
    let mended;
    let c = if role::needs_mend(c) {
        let mut m = c.clone();
        role::mend_caller(&mut m);
        mended = m;
        &mended
    } else {
        c
    };
    let (live, sim, game, feel_live) = match live {
        Some(v) if v.get("sim").is_some() || v.get("live").is_some() => (v["live"].clone(), v["sim"].clone(), v["game"].clone(), v.get("feel").cloned()),
        other => (other.unwrap_or(Value::Null), Value::Null, Value::Null, None),
    };
    // game feel: the settings, tonight's plan and live numbers, the scrapbook
    let feel_v = {
        let mut f = feel::view(c, feel::quake().as_ref());
        // (a co-op night is "simulating" on the hidden server: its game feel is tonight's too)
        f["tonight"] = c.nights.iter().find(|n| n.state == "playing" || (n.state == "simulating" && n.how == "coop")).map(|n| feel::night_view(n, feel_live.clone())).unwrap_or(Value::Null);
        f["scrapbook"] = json!(feel::scrapbook(c));
        f
    };
    // (the night Get ready and Play are for: never a rest night, which is passed, not played)
    let next = c.next_playable().map(|n| {
        let [home, away] = night::lineup(c, n);
        json!({"id": n.id, "home": home.iter().map(|p| &p.id).collect::<Vec<_>>(), "away": away.iter().map(|p| &p.id).collect::<Vec<_>>(), "you_play": night::you_play(n)})
    });
    // the league: the table, and the match bots are playing for it now
    let table = c.league.as_ref().map(|s| league::standings(&s.clans, &s.fixtures));
    let league_sim = c.league.as_ref().and_then(|s| s.running.as_ref()).and_then(|_| crate::tools::health::career_progress());
    // what the next opponent ran before (scouting.rs)
    let scout = c.next_playable().filter(|n| n.kind == "match").map(|n| scouting::report(c, &n.vs)).filter(|r| r.t_rounds + r.ct_rounds > 0);
    // the recordings kept, and the settings (recordings.rs)
    let recs = {
        let (keep, cap) = recordings::settings(c);
        let k = recordings::kept(c, &crate::localdata::dir("tools/recordings"));
        // (the other clans' matches the hidden server recorded: Replay from the League and Week pages)
        let o = recordings::others(c, &crate::localdata::dir("tools/recordings"));
        let mb = |b: u64| (b as f64 / 1048576.0 * 10.0).round() / 10.0;
        json!({"keep": keep, "cap_mb": cap, "count": k.len(), "mb": mb(k.iter().map(|x| x.2).sum::<u64>()), "others": {"count": o.len(), "mb": mb(o.iter().map(|x| x.1).sum::<u64>())}})
    };
    let fate = consequences::view(&save::dir(&c.id), c);
    let takeover_v = takeover::taken_over(c).then(|| json!({"goal": takeover::goal(c), "judged": c.extra["takeover"]["judged"].clone()}));
    let mut clock = pace::view(c, now());
    clock["discord"] = json!(save::dir(&c.id).join(pace_hook_file()).exists());
    let c = &tryouts::masked(c);
    let tryouts = tryouts::open(c).then(|| json!({"need": tryouts::need(c), "max": tryouts::max(c), "fee": tryouts::FEE, "signed": tryouts::signed(c), "ready": tryouts::ready(c), "tag": tryouts::styled_tag(&c.clan.tag, c.clan.extra.get("tagStyle").and_then(|v| v.as_str()).unwrap_or("[tag]"))}));
    let mut out = json!({"career": c, "more": more::view(c), "consequences": fate, "clock": clock, "takeover": takeover_v, "rivals": curve::setting(c), "tryouts": tryouts, "tagStyles": tryouts::TAG_STYLES, "crests": clan::crests(&save::dir(&c.id)), "regions": tryouts::REGIONS, "waiting": story::waiting(c), "reputation": reputation::view(c), "next": next, "live": live, "sim": sim, "game": game, "you_pos": role::pos(c), "role": role::view(c), "era": {"finale": era::finale_due(c) && c.extra.get("continued").is_none(), "legacy": c.extra.get("legacy").cloned(), "rounds": era::maxrounds_now(c), "lastYear": era::FINALE_YEAR}, "seed": c.seed(), "knows": knows::view(c), "styles": knows::STYLES, "speed": SPEED, "table": table, "league_sim": league_sim, "levels": season::LEVELS, "quick_model": quick::CALIBRATED, "scout": scout, "money": {"keep": {"server": money::wants(c, "server"), "vent": money::wants(c, "vent")}, "costs": {"server": length::per_week(c, money::SERVER), "vent": length::per_week(c, money::VENT), "chipIn": length::per_week(c, money::CHIP_IN)}, "sponsor": c.league.as_ref().and_then(|_| money::sponsor_view(c)), "ledger": c.extra.get("ledger").cloned().unwrap_or(json!([]))}, "talk": crate::smartchat::ready_for_talk(), "recordings": recs, "worlds": {"qualified": worlds::qualified(c), "cost": worlds::TRAVEL + worlds::ENTRY, "pool": worlds::POOL, "lan": worlds::get(c).map(|w| json!({"w": w, "tables": [worlds::table(&w, 0), worlds::table(&w, 1)], "veto": worlds::veto_open(&w, &c.clan.id)}))}, "ladder": ladder::view(c), "length": length::view(c), "past": past::view(c)});
    // (set after the json! above: one more key there passes the macro's recursion limit; sponsorGone is money's)
    out["holds"] = json!(story::holding(c));
    out["money"]["sponsorGone"] = json!(money::gone_view(c));
    // (which names the page's text uses, {{worldLan}}: 1 in a save from before 2.0's names, world.rs)
    if !world::new_names(c) {
        out["career"][world::NAMES_KEY] = json!(1);
    }
    // (the first-week guide runs once a career, not once a season: calendar.rs)
    out["firstWeekDone"] = json!(calendar::first_week_done(c));
    // (each of yours: seasons on the clan and chemistry with the rest, for the Team card: together.rs)
    out["together"] = together::view(c);
    // (the Locker room's waiting questions: what each is about and what each answer does, deck.rs)
    out["locker"] = deck::view(c);
    out["feel"] = feel_v;
    // the regions, this season's cups and the World Cyber Gathering's field (regions.rs)
    out["world"] = regions::view(c);
    out["worlds"]["waitingField"] = json!(worlds::waiting_for_field(c));
    // (how you got in, who goes if you stay home, whether the trip is sure yet: regions.rs)
    regions::worlds_view(c, &mut out["worlds"]);
    out["worlds"]["holds"] = json!(worlds::holds_season(c));
    // (a league of your own: whether it can be changed now, custom.rs)
    out["leagueEdit"] = json!(custom::editable(c).is_ok());
    // (S-03: this season's Locker room only; the seasons before are the history route's, and an
    // older save's stats seasons are the stats page's: archive.rs)
    if let Some(o) = out["career"].as_object_mut() {
        o.remove(archive::STATS_KEY);
        o.remove(archive::INDEX);
        o.remove(archive::TAIL);
    }
    // (a night's note is one of the app's messages: its key beside it, so the page shows it
    // translated; the reply is too big for the middleware's i18n::annotate)
    // (get_mut, not [..]: indexing a null league would make one)
    for path in ["/career/nights", "/career/league/fixtures"] {
        let Some(ns) = out.pointer_mut(path).and_then(Value::as_array_mut) else { continue };
        for n in ns.iter_mut() {
            if let Some((k, a)) = n["note"].as_str().and_then(crate::i18n::key_of) {
                n["note_key"] = json!(k);
                n["note_args"] = a;
            }
        }
    }
    // (the coach's words only in the language he speaks now: halftime.rs)
    halftime::hide_other_words(&mut out["career"]);
    out["archive"] = json!(archive::index(c));
    // (#clan's last lines before this season, for the small views that show a few: archive.rs)
    out["recent"] = json!(archive::recent(c));
    // each player's mic habit as his card shows it (set, or worked out from him: night::player_mic)
    if let Some(ps) = out["career"]["players"].as_array_mut() {
        for p in ps.iter_mut() {
            if let Some(found) = p["id"].as_str().and_then(|id| c.player(id)) {
                p["micHabit"] = json!(night::player_mic(found));
                p["micSet"] = json!(found.extra.contains_key("mic"));
                p["micAuto"] = json!(crate::botvoice::mic_habit(&found.name, &found.traits, Some(found.age)));
            }
        }
    }
    out
}

fn summary(c: &Career) -> Value {
    let done: Vec<&Night> = c.nights.iter().filter(|n| n.state == "done").collect();
    // (the record beside the place: this season's table, as the League page has it; the career's
    // whole record adds the seasons before. L-11: it counted this calendar's match nights,
    // playoffs and forfeits in, and never matched the table)
    let (w, l) = c.league.as_ref().and_then(|s| league::standings(&s.clans, &s.fixtures).into_iter().find(|r| r.clan == c.clan.id)).map_or((0, 0), |r| (r.won as u64, r.lost as u64));
    let hist = ladder::history(c);
    let (cw, cl) = hist.iter().fold((w, l), |(a, b), h| (a + h["won"].as_u64().unwrap_or(0), b + h["lost"].as_u64().unwrap_or(0)));
    json!({"id": c.id, "name": c.name, "clan": c.clan.name, "tag": c.clan.tag, "game": c.game, "year": c.year, "season": c.season, "week": c.week,
        // (a night being played now, in your game or a co-op night on the hidden server: the
        // overlay window reads only that career, R-064)
        "tonight": c.nights.iter().any(|n| n.state == "playing" || (n.state == "simulating" && n.how == "coop")),
        "consequences": consequences::level(c), "pace": c.pace, "custom": budget::custom_world(c), "startYear": length::start_year(c), "length": length::length(c), "dead": consequences::dead(c).map(|d| json!({"how": d["how"], "season": d["season"], "year": d["year"]})), "moved": consequences::moved(c), "transferOnlyHere": consequences::transfer_only_here(&save::dir(&c.id), c), "transferDownloaded": consequences::transfer_downloaded(c), "badgeLost": consequences::badge_lost(c).is_some(), "played": c.played, "nights": done.len(), "wins": w, "losses": l, "careerWins": cw, "careerLosses": cl, "seasons": hist.len() + 1,
        "card": card(c, &crate::localdata::dir("tools/recordings"))})
}

/// The Careers page's card for a career (mockup v5 01-careers): the league line, your place, what's
/// up next, the Locker room's waiting answers, your role, the world code, the recordings on disk,
/// the warnings, and the season it started in
fn card(c: &Career, recs: &std::path::Path) -> Value {
    let league = c.league.as_ref().map(|s| {
        let div = if s.division.is_empty() { "open" } else { s.division.as_str() };
        // (a league of your own names its tiers: custom.rs)
        json!({"name": s.name, "division": div, "divisionName": custom::tier_label(c, div)})
    });
    let (place, clans) = c.league.as_ref().map(|s| {
        let t = league::standings(&s.clans, &s.fixtures);
        (t.iter().position(|r| r.clan == c.clan.id).map(|i| i + 1), t.len())
    }).unwrap_or((None, 0));
    // (a rest night passes with a click or by itself: Up next names the nights to play, R-012)
    let next: Vec<Value> = c.nights.iter().filter(|n| n.state != "done" && n.kind != rest::KIND).take(2).map(|n| json!({"kind": n.kind, "vs": c.clan_name(&n.vs), "map": n.map, "at": pace::at(n)})).collect();
    let caller = role::caller(c);
    let caller_name = if caller == "you" { caller.clone() } else { c.player(&caller).map(|p| p.name.clone()).unwrap_or_default() };
    let (keep, cap) = recordings::settings(c);
    let bytes: u64 = recordings::kept(c, recs).iter().map(|x| x.2).sum();
    let since = ladder::history(c).first().map(|h| json!({"season": h["season"], "year": h["year"]})).unwrap_or_else(|| json!({"season": c.season, "year": c.year}));
    json!({"league": league, "place": place, "clans": clans, "next": next, "waiting": story::waiting(c),
        "role": {"kind": role::kind(c), "pos": role::pos(c), "caller": caller_name}, "seed": c.seed(), "rivals": curve::setting(c),
        "mb": (bytes as f64 / 1048576.0 * 10.0).round() / 10.0, "keep": keep, "cap_mb": cap, "warnings": consequences::warnings(c),
        "since": since, "takeover": takeover::taken_over(c), "region": c.clan.region})
}

/// The game's gamemodes data folder and game folder for this career, if it's the game that's set up
fn game_for(st: &Shared, c: &Career) -> Result<std::sync::Arc<crate::game::Game>, String> {
    let g = st.game().ok_or_else(|| crate::i18n::Msg::new("saved.couldntFindTheGame", "Couldn't find the game.").en())?;
    if g.name != c.game {
        let want = if c.game == "czero" { "Condition Zero" } else { "Counter-Strike 1.6" };
        return Err(crate::i18n::Msg::new("career.otherGame", "This career is played in {{game}}. Switch to it at the top of the app first.").arg("game", want).en());
    }
    if g.remote.is_some() || g.dedicated {
        return Err(crate::i18n::Msg::new("career.ownGameOnly", "Career nights are played in your own game, on this computer.").en());
    }
    Ok(g)
}

/// The night's two plan files (playbook.rs), as (path in the game folder, text): `home` your clan
/// (or a league match's first clan), `away` the other. Your clan plays your own Tactics plans for
/// the map (each side that has none: a plain era book); the others their style's era playbook.
/// None when the map's nav or bomb sites aren't there (the bots then play as they always do, and
/// there's no plan trail: `plan_files_why` says why, and the Match night page and the game say so).
fn plan_files(g: &crate::game::Game, c: &Career, map: &str, home: &str, away: &str, kind: &str) -> Vec<(String, String)> {
    plan_files_why(g, c, map, home, away, kind).unwrap_or_default()
}

/// Why a night gets no plan files, so no plan trail either
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum NoPlans {
    /// the map isn't in the game
    Map,
    /// no bot nav the game reads (the bots make one the first time: plans come the next night)
    Nav,
    /// the nav and the map don't give two bomb sites and both spawns, or they can't be walked to
    Sites,
}

impl NoPlans {
    pub fn key(self) -> &'static str {
        match self {
            NoPlans::Map => "map",
            NoPlans::Nav => "nav",
            NoPlans::Sites => "sites",
        }
    }
}

/// The map's bot nav as the game finds it: the first maps/<map>.nav along the game's own folders
/// (Condition Zero's own, its downloads, then 1.6's it falls back to; 1.6 never reads Condition
/// Zero's). Condition Zero plays nuke and train from cstrike/maps with Valve's navs in czero/maps:
/// next to the map there's none.
pub(crate) fn game_nav(g: &crate::game::Game, m: &crate::tools::mapinfo::MapFile) -> Option<std::path::PathBuf> {
    let f = crate::mapcopy::Finder::default();
    let game = if g.is_czero() { "czero" } else { "cstrike" };
    crate::mapcopy::map_folders(game)
        .into_iter()
        .filter(|d| g.is_czero() || !d.starts_with("czero"))
        .find_map(|d| f.find(&g.hl.join(d), &format!("maps/{}.nav", m.name)))
        .or_else(|| m.sibling("nav"))
}

/// The map's nav graph (walkable from the spawns) and its places, or why there are none
fn plan_places(g: &crate::game::Game, map: &str) -> Result<(playbook::Graph, playbook::Places), NoPlans> {
    let m = crate::tools::mapinfo::locate(g, map).ok_or(NoPlans::Map)?;
    let nav = game_nav(g, &m).and_then(|p| std::fs::read(p).ok()).and_then(|b| crate::goldsrc::nav::Nav::parse(&b).ok()).ok_or(NoPlans::Nav)?;
    let bsp = crate::goldsrc::bsp::Bsp::open(&m.bsp, false).map_err(|_| NoPlans::Map)?;
    let marks = crate::tools::overview::find_marks(map, &bsp, &crate::goldsrc::entities::parse(&bsp.entities));
    let mut graph = playbook::Graph::new(&nav);
    // (only what's walkable from the spawns: no stop on a box top or a ledge island)
    let first = playbook::places(&graph, &nav, &marks).ok_or(NoPlans::Sites)?;
    graph.keep_reachable(&[first.t, first.ct]);
    let at = playbook::places(&graph, &nav, &marks).ok_or(NoPlans::Sites)?;
    Ok((graph, at))
}

/// Whether a night on this map gets plans (and so the plan trail), cached by the map's and nav's
/// files: the Match night page asks each time it's shown
pub(crate) fn plans_check(g: &crate::game::Game, map: &str) -> Result<(), NoPlans> {
    use std::collections::HashMap;
    static SEEN: Mutex<Option<HashMap<String, Result<(), NoPlans>>>> = Mutex::new(None);
    let stamp = |p: Option<std::path::PathBuf>| p.and_then(|p| std::fs::metadata(&p).ok().map(|m| (p, m))).map(|(p, m)| format!("{}:{}:{:?}", p.display(), m.len(), m.modified().ok())).unwrap_or_default();
    let m = crate::tools::mapinfo::locate(g, map);
    let key = format!("{}|{map}|{}|{}", g.dir.display(), stamp(m.as_ref().map(|m| m.bsp.clone())), stamp(m.as_ref().and_then(|m| game_nav(g, m))));
    if let Some(r) = SEEN.lock().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|s| s.get(&key)) {
        return *r;
    }
    let r = plan_places(g, map).map(|_| ());
    SEEN.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(HashMap::new).insert(key, r);
    r
}

/// Whether the game's bot brain (its ReGameDLL, the server code the game runs) answers gm_trail's
/// question (`ls_plan trail`, the cvar ls_plan_trail): a brain from before the trail plays the
/// plans but draws nothing, without a word. Cached by the file's size and time.
pub(crate) fn brain_has_trail(g: &crate::game::Game) -> bool {
    use std::collections::HashMap;
    static SEEN: Mutex<Option<HashMap<String, bool>>> = Mutex::new(None);
    let mp = g.dir.join(crate::gamebin::MP);
    let Ok(meta) = std::fs::metadata(&mp) else { return false };
    let key = format!("{}:{}:{:?}", mp.display(), meta.len(), meta.modified().ok());
    if let Some(b) = SEEN.lock().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|s| s.get(&key)) {
        return *b;
    }
    const NEEDLE: &[u8] = b"ls_plan_trail";
    let has = std::fs::read(&mp).is_ok_and(|d| d.windows(NEEDLE.len()).any(|w| w == NEEDLE));
    SEEN.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(HashMap::new).insert(key, has);
    has
}

/// The night's plan files, or why there are none
pub(crate) fn plan_files_why(g: &crate::game::Game, c: &Career, map: &str, home: &str, away: &str, kind: &str) -> Result<Vec<(String, String)>, NoPlans> {
    // (pro books for the top divisions and the World Cyber Gathering, simpler play below: playbook::tier_of)
    let tier = playbook::tier_of(c.league.as_ref().map(|s| s.division.as_str()).filter(|d| !d.is_empty()).unwrap_or("open"), kind);
    let (graph, mut at) = plan_places(g, map)?;
    at.ctmid = playbook::known_ctmid(map);
    let book = |clan: &str| -> crate::tools::tactics::format::Tactics {
        let extra = if clan == c.clan.id { c.clan.extra.clone() } else { c.others.iter().find(|o| o.id == clan).map(|o| o.extra.clone()).unwrap_or_default() };
        let mut era = playbook::clan_playbook(map, &graph, &at, &playbook::style_of(clan, &extra), c.year, tier);
        if clan != c.clan.id {
            // (someone you kicked told them where your T rounds go: kick.rs)
            if let Some((site, w)) = kick::knows(c, clan) {
                playbook::with_counter(&mut era, &graph, &at, site, w);
            }
            return era;
        }
        // yours: your Tactics plans, side by side; a side with none plays the plain book
        let mine = std::fs::read_to_string(crate::tools::tactics::read_path(g, map)).ok().and_then(|t| crate::tools::tactics::format::parse(&t).ok()).map(|(t, _)| t).unwrap_or_default();
        let mut out = crate::tools::tactics::format::Tactics { throws: mine.throws.clone(), ..Default::default() };
        for side in ["t", "ct"] {
            let src = if mine.plans.iter().any(|p| p.side == side) { &mine } else { &era };
            out.plans.extend(src.plans.iter().filter(|p| p.side == side).cloned());
            out.books.extend(src.books.iter().filter(|b| b.side == side).cloned());
        }
        // (a practice night's drilled plans: knows.rs set_drill)
        if let Some(d) = c.clan.extra.get("drill").and_then(|v| v.as_array()) {
            playbook::drill(&mut out, &d.iter().filter_map(|x| x.as_str().map(String::from)).collect::<Vec<_>>());
        }
        out
    };
    let (hb, ab) = (book(home), book(away));
    let (a, b) = playbook::night_files(&hb, &ab);
    // (how well each player knows each plan: knows.rs)
    let names = |t: &crate::tools::tactics::format::Tactics| t.plans.iter().map(|p| p.name.clone()).collect::<Vec<_>>();
    let knows = knows::file_text(c, &season::five(c, home), &season::five(c, away), &names(&hb), &names(&ab));
    Ok(vec![(format!("maps/{map}.{}.lsp", playbook::FILE_A), a), (format!("maps/{map}.{}.lsp", playbook::FILE_B), b), (format!("maps/{}.knows", knows::FILE), knows)])
}

/// A night played in your own game: each clan's plans into the game (not on a tryout: a 2v2 plays
/// as bots do), the plan files and plans=1 (knows=1) in the match file night::write_night wrote, so
/// gm_scrim points the brain at them and gm_trail draws the way to your part. Ok(why there are
/// none), else Ok(None).
fn plans_into_game(g: &crate::game::Game, c: &Career, n: &Night) -> Result<Option<NoPlans>, String> {
    if n.kind == "tryout" {
        return Ok(None);
    }
    let styled = knows::styled(c, n);
    let plans = match plan_files_why(g, styled.as_ref().unwrap_or(c), &n.map, &c.clan.id, &n.vs, &n.kind) {
        Ok(p) => p,
        Err(why) => return Ok(Some(why)),
    };
    let ini = g.data.join(night::MATCH_FILE);
    let knows = if plans.iter().any(|(p, _)| p.ends_with(".knows")) { "knows=1\r\n" } else { "" };
    let text = std::fs::read_to_string(&ini).unwrap_or_default() + "plans=1\r\n" + knows;
    let fail = |e: std::io::Error| crate::i18n::Msg::new("career.couldntPrepare", "Couldn't get the game ready for tonight ({{reason}}).").arg("reason", &e).en();
    crate::sys::write_atomic(&ini, text.as_bytes()).map_err(fail)?;
    for (rel, text) in plans {
        // (in the install record: a full removal takes the plans away even when a night never ended)
        crate::setup::record::note_owned(&g.dir, &rel);
        crate::sys::write_atomic(&g.dir.join(rel), text.as_bytes()).map_err(fail)?;
    }
    Ok(None)
}

/// The match file with plans=1 when there are plan files (gm_scrim then switches them)
fn with_plans(files: &mut Vec<(String, String)>, plans: Vec<(String, String)>) {
    if plans.is_empty() {
        return;
    }
    let knows = plans.iter().any(|(p, _)| p.ends_with(".knows"));
    for (path, text) in files.iter_mut() {
        if path.ends_with(night::MATCH_FILE) {
            text.push_str("plans=1\r\n");
            if knows {
                text.push_str("knows=1\r\n");
            }
        }
    }
    files.extend(plans);
}

/// How much faster than real time a skipped night runs (Slice 0: 3.00x on Windows and in
/// CrossOver with sys_timescale 3 and sys_ticrate 100)
pub const SPEED: f32 = 3.0;
/// A round's game time, roughly, for the hidden server's time limit
const ROUND_SECS: f32 = 110.0;

/// Where a skipped night's result, its night so far and the recording's name land
fn sim_dir(c: &Career, match_id: &str) -> std::path::PathBuf {
    save::dir(&c.id).join("sims").join(match_id)
}

/// Your clan's players tonight, by id ("you" when you played)
fn ours(c: &Career, n: &Night) -> Vec<String> {
    let mut v: Vec<String> = night::lineup(c, n)[0].iter().map(|p| p.id.clone()).collect();
    if night::you_play(n) {
        v.push("you".into());
    }
    v
}

/// The marker that keeps gm_simrec to Career nights (and Play games with the coach on:
/// playcoach.rs) in your own game (it records nothing else)
pub(crate) const RECORDER_MARK: &str = "simrec_career.ini";

/// gm_simrec in your game for Career nights: built once per version (as the map simulator builds
/// it in its hidden server), with the marker that keeps it to Career nights. Whether it's there.
pub(crate) fn recorder_in_game(st: &Shared) -> bool {
    let Some(g) = st.game() else { return false };
    if g.remote.is_some() || g.dedicated {
        return false;
    }
    let mark = g.data.join(RECORDER_MARK);
    if crate::sys::write_atomic(&mark, b"; Loner-Strike: gm_simrec in this game records Career nights and Play games with the coach on (and nothing else)\r\n").is_err() {
        return false;
    }
    // (built already for this version: nothing to compile, so no install needed)
    if crate::tools::health::recorder_current(&g.dir.join("addons/amxmodx")) {
        return true;
    }
    let Some(install) = crate::servers::client(st) else { return false };
    match crate::tools::health::ensure_recorder(&install, &g.dir.join("addons/amxmodx"), "your game") {
        Ok(()) => true,
        Err(e) => {
            crate::diagnostics::log_error("career: the recorder", &e);
            false
        }
    }
}

/// The night's recording files in your game: gm_simrec's since the night started
fn simrec_files(g: &crate::game::Game, n: &Night) -> Vec<std::path::PathBuf> {
    let dir = g.dir.join("addons/amxmodx/data/simrec");
    let since = std::time::UNIX_EPOCH + std::time::Duration::from_secs(n.started.saturating_sub(5));
    std::fs::read_dir(&dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x.eq_ignore_ascii_case("csv")))
        .filter(|e| e.metadata().and_then(|m| m.modified()).is_ok_and(|t| t >= since))
        .map(|e| e.path())
        .collect()
}

/// Whether gm_simrec has closed a recording: its last line is the close (the Career match over,
/// gm_scrim asks) or the map's end
fn simrec_closed(p: &std::path::Path) -> bool {
    use std::io::{Read, Seek, SeekFrom};
    let Ok(mut f) = std::fs::File::open(p) else { return false };
    let len = f.metadata().map(|m| m.len()).unwrap_or(0);
    let _ = f.seek(SeekFrom::Start(len.saturating_sub(200)));
    let mut tail = String::new();
    let _ = f.take(200).read_to_string(&mut tail);
    tail.trim_end().lines().last().is_some_and(|l| l.starts_with("E,") && (l.contains(",close,") || l.contains(",mapend,")))
}

/// The night's recording in your game (gm_simrec's biggest file since the night started) into the
/// recordings folder for Replay, the game's copies of it removed; its name. `wait`: only once it's
/// whole (closed by gm_simrec, or the game gone), else None for now (N-05: the copy was taken while
/// gm_simrec still wrote, its last seconds missing). An original Windows won't let go of yet is
/// listed in simrecLeft and removed later (leftovers).
fn take_recording(g: &crate::game::Game, n: &Night, match_id: &str, wait: bool) -> Option<String> {
    let mine = simrec_files(g, n);
    let biggest = mine.iter().max_by_key(|p| std::fs::metadata(p).map(|m| m.len()).unwrap_or(0))?.clone();
    if wait && !simrec_closed(&biggest) && crate::sys::game_running() {
        return None;
    }
    let out = crate::localdata::dir("tools/recordings");
    let name = format!("career-{match_id}_{}", biggest.file_name()?.to_string_lossy());
    std::fs::create_dir_all(&out).ok()?;
    std::fs::copy(&biggest, out.join(&name)).ok()?;
    let left: Vec<String> = mine.iter().filter(|p| std::fs::remove_file(p).is_err()).map(|p| p.display().to_string()).collect();
    if !left.is_empty() {
        crate::setup::record::note_owned(&g.dir, "addons/amxmodx/data/simrec");
        let _ = std::fs::write(g.dir.join("addons/amxmodx/data/simrec/.left"), left.join("\n"));
    }
    Some(name)
}

/// The game's copies of recordings already kept that couldn't be removed then (the game still had
/// them open): removed now (N-05)
fn leftovers(g: &crate::game::Game) {
    let list = g.dir.join("addons/amxmodx/data/simrec/.left");
    let Ok(t) = std::fs::read_to_string(&list) else { return };
    let dir = g.dir.join("addons/amxmodx/data/simrec");
    let still: Vec<&str> = t.lines().filter(|l| {
        let p = std::path::Path::new(l);
        // (only a file of that folder: the list is ours, but never a path anywhere else)
        p.parent() == Some(dir.as_path()) && p.exists() && std::fs::remove_file(p).is_err()
    }).collect();
    if still.is_empty() {
        let _ = std::fs::remove_file(&list);
    } else {
        let _ = std::fs::write(&list, still.join("\n"));
    }
}

/// The rounds that ended in a recording, at their starts (game time)
fn ended_rounds(name: &str) -> Option<Vec<f32>> {
    // (only a plain name of ours, really in the recordings folder: a name can come from a career file; STAB-C6)
    let f = std::fs::File::open(recordings::file_in(&crate::localdata::dir("tools/recordings"), name)?).ok()?;
    let r = crate::tools::replay::parse_recording(std::io::BufReader::new(f)).ok()?;
    Some(r.rounds.iter().filter(|x| x.end.is_some()).map(|x| x.start).collect())
}

/// Each live round's place in the night's recordings: (recording, its start there). A night played
/// in one go is all in `recording`, its last rounds; one that stopped and went on has each earlier
/// try's in `parts` (from the round it started at) and the last try's from `resumed_at`. A part
/// whose rounds can't be matched leaves its rounds without a place. (N-03: a resumed night lost
/// Replay altogether: the recording covered only the part after the resume.)
fn round_marks(o: &save::Outcome) -> Vec<Option<(String, f32)>> {
    let n = o.log.len();
    let mut out: Vec<Option<(String, f32)>> = vec![None; n];
    let mut tries: Vec<(String, usize)> = o.parts.iter().map(|(f, from)| (f.clone(), *from as usize)).collect();
    if let Some(r) = &o.recording {
        tries.push((r.clone(), if o.parts.is_empty() { 0 } else { o.resumed_at as usize }));
    }
    for k in 0..tries.len() {
        let (name, from) = (&tries[k].0, tries[k].1.min(n));
        let to = tries.get(k + 1).map_or(n, |t| t.1.min(n));
        let Some(ended) = ended_rounds(name) else { continue };
        let want = to.saturating_sub(from);
        // (its last `want` rounds that ended: a restart before going live leaves earlier ones)
        if ended.len() < want {
            continue;
        }
        for (j, s) in ended[ended.len() - want..].iter().enumerate() {
            out[from + j] = Some((name.clone(), *s));
        }
    }
    out
}

/// The map's nav with the usual callouts of a well-known map (as the callout editor suggests
/// them), for the coach's place names (Career's nights, Play's match reviews: playcoach.rs)
pub(crate) fn coach_nav(g: &crate::game::Game, map: &str) -> Option<crate::goldsrc::nav::Nav> {
    let mf = crate::tools::mapinfo::locate(g, map)?;
    let file = crate::tools::health::nav_files(&g.hl, &mf).0?;
    let bytes = crate::caps::read_file(&file, "nav", crate::goldsrc::nav::MAX_NAV).ok()?;
    let mut nav = crate::goldsrc::nav::Nav::parse(&bytes).ok()?;
    let usual = crate::tools::callouts::usual_callouts(map, &nav);
    let _ = crate::tools::callouts::apply_changes(&mut nav, &usual);
    Some(nav)
}

/// The coach's notes for a night: place names from the map's nav (with the usual callouts of a
/// well-known map, as the callout editor suggests them), and Replay moments when it was recorded
fn coach_for(st: &Shared, n: &Night, o: &save::Outcome, ours: &[String]) -> Vec<save::Note> {
    let nav = st.game().and_then(|g| coach_nav(&g, &o.map));
    let places = |p: [i32; 3]| crate::tools::health::place_at(nav.as_ref(), [p[0] as f32, p[1] as f32, p[2] as f32]);
    let marks = round_marks(o);
    let _ = n;
    coach::notes(o, ours, &places, marks.iter().any(|m| m.is_some()).then_some(marks.as_slice()))
}

/// A night that was started (in your game, or on the hidden server): its result when it was
/// written (then it's done, the coach has a look and the Locker room hears about it); else where
/// it is; and a night that stopped before the end is kept to go on from (the crash rule)
/// Seconds a started night's game may take to come up before it counts as never started
const NEVER_UP: u64 = 300;

/// A night in your game that never went live: the game was up and is gone, or never came up in
/// NEVER_UP, and nothing of it was played (L-06)
fn never_live(n: &Night, live: bool, running: bool, now: u64) -> bool {
    n.state == "playing" && n.how != "coop" && !live && !running && n.so_far.is_none() && (n.seen || now.saturating_sub(n.started) > NEVER_UP)
}

/// The hidden server's run, when it's this match's own (`mid`; a run from before match ids were
/// kept counts as its own): another career's run is never read for this one's fixture (L-16)
fn own_run<'a>(progress: Option<&'a Value>, mid: &str) -> Option<&'a Value> {
    progress.filter(|p| p["run"]["careerMatch"].as_str().is_none_or(|m| m == mid))
}

fn bring_in(st: &Shared, c: &mut Career) -> Option<Value> {
    let n = c.nights.iter().find(|n| n.state == "playing" || n.state == "simulating")?.clone();
    let id = night::match_id(c, &n);
    let read = |p: std::path::PathBuf| std::fs::read_to_string(p).ok();
    let (result, live, recording) = if n.state == "simulating" {
        let out = sim_dir(c, &id);
        (read(out.join(night::RESULT_FILE)), read(out.join(night::LIVE_FILE)), read(out.join("recording.txt")).map(|s| s.trim().to_string()).filter(|s| !s.is_empty()))
    } else {
        let g = game_for(st, c).ok()?;
        leftovers(&g);
        let result = read(g.data.join(night::RESULT_FILE));
        let parsed = result.as_deref().and_then(|t| night::parse_result(t, &id, c, &n)).is_some();
        // (the recording, once the night is over in your game and gm_simrec has closed it; a result
        // in while it hasn't waits for the next bring-in, at most a minute: N-05)
        let recording = if parsed { take_recording(&g, &n, &id, true) } else { None };
        let waited = std::fs::metadata(g.data.join(night::RESULT_FILE)).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|e| e.as_secs() > 60);
        if parsed && recording.is_none() && !simrec_files(&g, &n).is_empty() && !waited {
            return Some(json!({"live": null, "sim": null, "game": {"running": true, "seen": true, "since": now().saturating_sub(n.started), "missed": false, "finishing": true}}));
        }
        let recording = if parsed && recording.is_none() { take_recording(&g, &n, &id, false) } else { recording };
        (result, read(g.data.join(night::LIVE_FILE)), recording)
    };
    if let Some(mut o) = result.as_deref().and_then(|t| night::parse_result(t, &id, c, &n)) {
        // (the night's plan files in your game go: the next game plays the map's own plans)
        if let Ok(g) = game_for(st, c) {
            for f in [playbook::FILE_A, playbook::FILE_B] {
                let _ = std::fs::remove_file(g.dir.join(format!("maps/{}.{f}.lsp", n.map)));
            }
            let _ = std::fs::remove_file(g.dir.join(format!("maps/{}.knows", knows::FILE)));
        }
        let this_try = o.clone();
        if o.resumed_at > 0 {
            if let Some(before) = &n.so_far {
                o = night::merge(before, &o, o.resumed_at);
            }
        }
        // (a night whose clans got mixed across the sides isn't taken as played: it stops at the
        // last good round and goes on from there, never a result built on the wrong teams; N-01)
        if let Some(cut) = o.log.iter().position(|r| r.mixed) {
            let mut kept = night::cut_mixed(n.so_far.as_ref().filter(|_| this_try.resumed_at > 0), &this_try, &o, cut);
            // (this try's recording kept with what's kept of it, as a stop's is: N-03)
            if let Some(r) = recording.filter(|_| cut as u32 > o.resumed_at) {
                kept.parts.push((r, o.resumed_at));
            }
            let nn = c.night_mut(&n.id)?;
            nn.state = if kept.log.is_empty() { "next".into() } else { "stopped".into() };
            nn.so_far = (!kept.log.is_empty()).then_some(kept);
            nn.note = crate::i18n::Msg::new("career.mixedTeams", "The clans got mixed across the sides in round {{round}}, so the night isn't taken from there: it goes on from round {{round}}.").arg("round", cut + 1).en();
            crash::mark_end(&save::dir(&c.id));
            let _ = std::fs::remove_file(if n.state == "simulating" { sim_dir(c, &id).join(night::RESULT_FILE) } else { game_for(st, c).ok()?.data.join(night::RESULT_FILE) });
            save::journal(&save::dir(&c.id), json!({"at": now(), "what": "mixed", "night": n.id, "match": id, "round": cut + 1}));
            return Some(json!({"live": null, "sim": null, "game": {"running": false, "seen": true, "since": now().saturating_sub(n.started), "missed": false}}));
        }
        o.how = if n.how.is_empty() { "play".into() } else { n.how.clone() };
        o.recording = recording;
        o.coach = coach_for(st, &n, &o, &ours(c, &n));
        // co-op: each person's calls and drops from the result (coop/mod.rs)
        if let Some(text) = result.as_deref() {
            coop::from_result(c, &n, text, &id);
        }
        save::journal(&save::dir(&c.id), json!({"at": now(), "what": "result", "night": n.id, "match": id, "how": o.how, "score": o.score, "rounds": o.rounds}));
        crash::mark_end(&save::dir(&c.id));
        consequences::keep_before(&save::dir(&c.id), c, &n.id);
        let looks_before = feel::look_ids(c);
        let marks = round_marks(&o);
        let starts = marks.iter().any(|m| m.is_some()).then_some(marks);
        // (what gm_botchat saw of the Locker room's promises tonight: lockermem.rs)
        let talk = if n.state == "simulating" { read(sim_dir(c, &id).join(lockermem::RESULT)) } else { game_for(st, c).ok().and_then(|g| read(g.data.join(lockermem::RESULT))) };
        if let (Some(t), Some(nn)) = (talk, c.night_mut(&n.id)) {
            nn.extra.insert("talkResult".into(), json!(t));
        }
        finish_night(c, &n, o);
        // (game feel: what gm_careerfeel saw, the scrapbook, highlights, rewards; its files go)
        let g = (n.state == "playing" || n.how == "coop").then(|| game_for(st, c).ok()).flatten();
        if n.how == "coop" {
            // (co-op: gm_careerfeel ran on the hidden server, its files came back with the result; the
            // host's own F5 shots are in his game folder)
            let out = sim_dir(c, &id);
            let shots = g.as_ref().map(|g| g.dir.clone()).unwrap_or_else(|| out.clone());
            feel::after_result(c, &n.id, Some((shots.as_path(), out.as_path())), &id, &looks_before, starts.as_deref());
            coop::after_feel(c, &n.id);
        } else {
            feel::after_result(c, &n.id, g.as_ref().map(|g| (g.dir.as_path(), g.data.as_path())), &id, &looks_before, starts.as_deref());
        }
        return None;
    }
    let live_now = live.as_deref().and_then(|t| night::parse_live(t, &id));
    let sim = (n.state == "simulating").then(crate::tools::health::career_progress).flatten();
    // the game itself (hl.exe: under CrossOver the launcher exits at once while the game boots)
    let running = n.state == "playing" && crate::sys::game_running();
    if running && !n.seen {
        if let Some(nn) = c.night_mut(&n.id) {
            nn.seen = true;
        }
    }
    // (how the game ends is watched: the app may have started again mid-night, or missed the start)
    if running {
        if let Ok(g) = game_for(st, c) {
            crash::watch(&save::dir(&c.id), &g.hl, &id);
        }
    }
    // never live: your game was up and closed before the match went live, or it never came up in
    // five minutes; nothing of it was played, so the night is the next one again, nothing counted
    // (L-06: it stayed "playing" for good, the league and the lineup held by it)
    if never_live(&n, live_now.is_some(), running, now()) {
        if let Some(nn) = c.night_mut(&n.id) {
            nn.state = "next".into();
            nn.note = crate::i18n::Msg::new("career.neverLive", "The game closed before the match went live. Nothing of it counted: play it again from the warmup.").en();
        }
        crash::mark_end(&save::dir(&c.id));
        save::journal(&save::dir(&c.id), json!({"at": now(), "what": "neverLive", "night": n.id, "match": id, "seen": n.seen}));
        return Some(json!({"live": null, "sim": null, "game": {"running": false, "seen": n.seen, "since": now().saturating_sub(n.started), "missed": false, "neverLive": true}}));
    }
    // stopped: the hidden server's run ended without a result (stopped, failed, the game
    // started, the app closed), or your game closed after the night went live
    let stopped = match n.state.as_str() {
        "simulating" => !sim.as_ref().is_some_and(|p| p["active"].as_bool().unwrap_or(false)),
        _ => live_now.is_some() && !running,
    };
    if !stopped {
        // (the page says the game is starting, being played, or closed without a result)
        // (the game has been up two minutes and the night never told us it's on: it didn't take)
        let since = now().saturating_sub(n.started);
        let missed = n.state == "playing" && running && live_now.is_none() && since > 120;
        let game = json!({"running": running, "seen": n.seen || running, "since": since, "missed": missed});
        // (the coach's half-time notes, once the first half is in: halftime.rs)
        if let Some(t) = live.as_deref() {
            halftime::take(st, c, &n, t, &id);
        }
        let feel_now = if n.how == "coop" { feel::live(&sim_dir(c, &id), &id) } else { (n.state == "playing").then(|| game_for(st, c).ok()).flatten().and_then(|g| feel::live(&g.data, &id)) };
        return Some(json!({"live": live_now, "sim": sim, "game": game, "feel": feel_now}));
    }
    // the night so far (with the part before it, when this try went on from a stop)
    // (this try's recording kept as a part of the night: the game is closed, the file whole; N-03)
    let try_rec = if n.state == "simulating" {
        read(sim_dir(c, &id).join("recording.txt")).map(|s| s.trim().to_string()).filter(|s| recordings::plain_name(s))
    } else {
        game_for(st, c).ok().and_then(|g| take_recording(&g, &n, &id, false))
    };
    let this_try = live.as_deref().and_then(|t| night::parse_so_far(t, &id, c, &n));
    let so_far = this_try.clone().filter(|o| !o.log.is_empty()).map(|o| {
        let from = o.resumed_at;
        let mut o = match (&n.so_far, from) {
            (Some(before), r) if r > 0 => night::merge(before, &o, r),
            _ => o,
        };
        if let Some(r) = &try_rec {
            o.parts.push((r.clone(), from));
        }
        o
    });
    let why = sim.as_ref().and_then(|p| p["run"]["error"].as_str().map(String::from)).unwrap_or_default();
    let nn = c.night_mut(&n.id)?;
    nn.state = if so_far.is_some() || nn.so_far.is_some() { "stopped".into() } else { "next".into() };
    if so_far.is_some() {
        nn.so_far = so_far;
    } else if let (Some(t), Some(before)) = (&this_try, nn.so_far.as_mut()) {
        // (a try that stopped before its first round was over: winfix r65b's "1 suggestion, 0 taken")
        night::keep_calls(before, t);
    }
    nn.note = why;
    let rounds = nn.so_far.as_ref().map(|o| o.log.len());
    save::journal(&save::dir(&c.id), json!({"at": now(), "what": "stopped", "night": n.id, "match": id, "rounds": rounds}));
    // why it stopped (crash.rs): a crash, leaving, or not known (let go once a night); a crash never
    // counts as leaving, and on Hardcore leaving the same played night twice is a forfeit
    let folder = save::dir(&c.id);
    let evidence = if n.state == "simulating" {
        crash::gather_server(&folder, sim.as_ref().map(|p| &p["run"]), &id)
    } else {
        let g = game_for(st, c).ok();
        crash::gather(&folder, g.as_ref().map(|g| g.hl.as_path()), g.as_ref().map(|g| g.dir.as_path()), live.as_deref(), &id, n.started)
    };
    crash::mark_end(&folder);
    if crash::judge(c, &n.id, evidence).is_some_and(|s| s.forfeit) {
        let n = c.night(&n.id)?.clone();
        let o = consequences::forfeit(&n);
        save::journal(&save::dir(&c.id), json!({"at": now(), "what": "forfeit", "night": n.id, "score": o.score}));
        finish_night(c, &n, o);
    }
    None
}

/// The league's real matches (season.rs): the one on the hidden server brought in when it's done
/// (or back in line when it stopped: the game started, the app closed; three failures leave it
/// waiting with a note), and the next one started when nothing else runs and you aren't playing.
/// Whether anything changed.
fn tick_season(st: &Shared, c: &mut Career) -> bool {
    let Some(s) = c.league.clone() else { return false };
    let progress = crate::tools::health::career_progress();
    let active = progress.as_ref().is_some_and(|p| p["active"].as_bool().unwrap_or(false));
    if let Some((i, mid)) = s.running.clone() {
        let out = sim_dir(c, &mid);
        if let Some(mut o) = std::fs::read_to_string(out.join(night::RESULT_FILE)).ok().and_then(|t| season::parse_fixture_score(&t, &mid)) {
            // (its recording for Replay, from the run: the live match page's "Replay later" keeps it)
            o.recording = std::fs::read_to_string(out.join("recording.txt")).ok().map(|s| s.trim().to_string()).filter(|s| recordings::plain_name(s));
            season::real_done(c, i, &o);
            save::journal(&save::dir(&c.id), json!({"at": now(), "what": "league", "fixture": i, "match": mid, "score": o.score}));
            return true;
        }
        if active {
            return false;
        }
        // it stopped without a result: it goes on from its last good round next time. How it went is
        // read from its own run only (another career's run may have started since; L-16)
        let mine = own_run(progress.as_ref(), &mid);
        let failed = mine.is_some_and(|p| p["run"]["phase"] == "failed");
        let why = mine.and_then(|p| p["run"]["error"].as_str().map(String::from)).unwrap_or_default();
        keep_fixture_rounds(c, i, &mid);
        let sm = c.league.as_mut().expect("the season");
        sm.running = None;
        if failed {
            regions::edit(c, i, |f| {
                f.tries += 1;
                f.note = why.clone();
                if f.tries == 3 {
                    // (three failures going on from a stop: the whole match again, once)
                    f.so_far.clear();
                }
            });
            if regions::fixture(c, i).is_some_and(|f| f.tries >= season::MAX_TRIES) {
                // (the hidden server can't play it: the league report settles it, so the season
                // never waits for good on a match nobody will play; the fixture keeps its tries)
                season::settle_quick(c, i);
                save::journal(&save::dir(&c.id), json!({"at": now(), "what": "league", "fixture": i, "match": mid, "settled": "quick", "why": why}));
                if let Some(sm) = c.league.as_mut() {
                    sm.extra.remove(SIM_PROBLEM);
                }
                season::advance(c);
            } else if !why.is_empty() {
                // (shown on the Week page with a way on, as a start that failed: start_failed)
                let tries = regions::fixture(c, i).map_or(0, |f| f.tries);
                if let Some(sm) = c.league.as_mut() {
                    sm.extra.insert(SIM_PROBLEM.into(), json!({"fixture": i, "error": why, "at": now(), "tries": tries, "max": season::MAX_TRIES}));
                }
            }
        }
        return true;
    }
    // (a save from before that: a fixture dropped after its failed tries is settled the same way)
    let stuck = season::orphans(c, true);
    if !stuck.is_empty() {
        for i in &stuck {
            season::settle_quick(c, *i);
        }
        save::journal(&save::dir(&c.id), json!({"at": now(), "what": "league", "settled": "quick", "fixtures": stuck}));
        season::advance(c);
        return true;
    }
    if s.queue.is_empty() || active || c.nights.iter().any(|n| n.state == "playing" || n.state == "simulating") || crate::sys::game_running() {
        return false;
    }
    // (the hidden server plays the game the app is set to: a career in the other one waits, no try
    // counted, until the app is back on its game; L-04: CZ fixtures failed four tries and were
    // settled by the report, or were played in CS 1.6)
    if !st.local_game().is_some_and(|g| g.name == c.game) {
        return false;
    }
    let Some(i) = season::next_real(c) else { return false };
    // (a league fixture, or a regional cup's or the World Cyber Gathering's game: regions.rs; one that's gone
    // from under the queue leaves it)
    let Some(mut f) = regions::fixture(c, i) else {
        if let Some(sm) = c.league.as_mut() {
            sm.queue.retain(|&q| q != i);
        }
        return true;
    };
    // (never on a map that isn't there: it downloads first; one that can't be had (offline,
    // neither GameBanana nor the backup copy can send it) is played on the stock map closest to
    // it, and the fixture says so)
    if let Some(g) = st.game().filter(|g| g.name == c.game && g.remote.is_none() && !g.dedicated) {
        if let maps::Need::Missing(m) = maps::check(&g, &f.map) {
            let gave_up = m.is_none_or(|m| maps::prefetch(&g, &[f.map.clone()]).contains(&f.map) && g.store.job_list().iter().any(|j| j.mod_id == m.mod_id && j.state == "error"));
            if !gave_up {
                return false;
            }
            let instead = maps::instead(&c.game, &f.map);
            regions::edit(c, i, |fx| {
                fx.note = crate::i18n::Msg::new("career.mapInsteadNote", "Played on {{instead}}: {{map}} couldn't be downloaded.").arg("instead", &instead).arg("map", &fx.map).en();
                fx.map = instead.clone();
            });
            f.map = instead;
        }
    }
    let mid = season::fixture_match_id(c, i, f.tries + 1);
    let Some(mut files) = season::fixture_files(c, i, &mid, night::personality(st.game().as_deref())) else {
        // (its night files can't be made (a clan without players): never a silent wait)
        let why = crate::i18n::Msg::new("career.simNoFiles", "The match's lineups couldn't be put together.").en();
        return start_failed(c, i, &why, now());
    };
    if let Some(g) = st.game().filter(|g| g.name == c.game && g.remote.is_none() && !g.dedicated) {
        with_plans(&mut files, plan_files(&g, c, &f.map, &f.a, &f.b, "match"));
    }
    let out = sim_dir(c, &mid);
    let _ = std::fs::remove_dir_all(&out);
    let minutes = (36.0 * ROUND_SECS / SPEED / 60.0).ceil() as u32 + 10;
    let run = crate::tools::health::CareerRun { match_id: mid.clone(), files, timescale: SPEED, out };
    match crate::tools::health::start_career(st, &f.map, minutes, run) {
        Ok(_) => {
            let rounds = regions::rounds_for(c, i);
            regions::edit(c, i, |fx| {
                fx.from = season::fixture_resume(fx, rounds).map_or(0, |r| r.2);
            });
            if let Some(sm) = c.league.as_mut() {
                sm.running = Some((i, mid));
                sm.extra.remove(SIM_PROBLEM);
            }
            true
        }
        Err(e) => start_failed(c, i, &e, now()),
    }
}

/// The league's match that couldn't start on the hidden server, for the Week page (season extra):
/// {fixture, error, at, tries, max}
pub(crate) const SIM_PROBLEM: &str = "simProblem";

/// A league match the hidden server couldn't start (start_career's error: no game set up, no nav
/// for the map, Loner-Strike's files missing; or its files couldn't be made). Never a silent wait:
/// the fixture's note says why, the league's problem shows it on the Week page with a way on
/// (settle it now, or Match simulation Quick), and each try counts (at most one a minute: the
/// page asks often). After `season::MAX_TRIES` the league report settles it, as with a run that
/// failed, so the season never waits on a match nobody will play. Whether anything changed.
pub(crate) fn start_failed(c: &mut Career, i: usize, why: &str, at: u64) -> bool {
    let Some(s) = c.league.as_ref() else { return false };
    let before = s.extra.get(SIM_PROBLEM).cloned();
    let same = before.as_ref().is_some_and(|p| p["fixture"].as_u64() == Some(i as u64) && p["error"].as_str() == Some(why));
    if same && before.as_ref().and_then(|p| p["at"].as_u64()).is_some_and(|t| at < t + 60) {
        return false;
    }
    regions::edit(c, i, |f| {
        f.tries += 1;
        f.note = why.to_string();
    });
    let tries = regions::fixture(c, i).map_or(0, |f| f.tries);
    if tries >= season::MAX_TRIES {
        season::settle_quick(c, i);
        if let Some(sm) = c.league.as_mut() {
            sm.extra.remove(SIM_PROBLEM);
        }
        save::journal(&save::dir(&c.id), json!({"at": at, "what": "league", "fixture": i, "settled": "quick", "why": why}));
        season::advance(c);
        return true;
    }
    if let Some(sm) = c.league.as_mut() {
        sm.extra.insert(SIM_PROBLEM.into(), json!({"fixture": i, "error": why, "at": at, "tries": tries, "max": season::MAX_TRIES}));
    }
    save::journal(&save::dir(&c.id), json!({"at": at, "what": "league", "fixture": i, "couldntStart": why, "tries": tries}));
    true
}

/// The league's match that couldn't start, settled now by the league report (the Week page's
/// "Settle it now"). Whether there was one.
pub(crate) fn settle_problem(c: &mut Career) -> bool {
    let Some(i) = c.league.as_ref().and_then(|s| s.extra.get(SIM_PROBLEM)).and_then(|p| p["fixture"].as_u64()).map(|i| i as usize) else { return false };
    if c.league.as_ref().is_some_and(|s| s.running.as_ref().is_some_and(|r| r.0 == i)) {
        return false;
    }
    season::settle_quick(c, i);
    if let Some(sm) = c.league.as_mut() {
        sm.extra.remove(SIM_PROBLEM);
    }
    season::advance(c);
    true
}

/// Real time (pace.rs): times for new match nights, a scrim falling through, a no-show, a night
/// the bots were asked to play started at its time. Whether anything changed.
fn clock_tick(st: &Shared, c: &mut Career) -> bool {
    if !pace::realtime(c) {
        return false;
    }
    let mut changed = pace::schedule(c, now(), &pace::offset);
    let before = c.nights.iter().filter(|n| n.state == "done").count();
    for _ in 0..c.nights.len() {
        match pace::due(c, now()) {
            Some(d) if d.starts_with("noshow:") => {
                let Some(n) = c.night(&d["noshow:".len()..]).cloned() else { break };
                save::journal(&save::dir(&c.id), json!({"at": now(), "what": "noShow", "night": n.id}));
                finish_night(c, &n, pace::no_show(&n));
                pace::after_no_show(c, &n);
                changed = true;
            }
            Some(id) => {
                // (the bots play it: not while the game runs or another night is on; tried again
                // next minute, and never a no-show while it waits)
                let mut t = c.clone();
                if !crate::sys::game_running() && skip_now(st, &mut t, &id, false).is_ok() {
                    *c = t;
                    save::journal(&save::dir(&c.id), json!({"at": now(), "what": "autoStart", "night": id}));
                    changed = true;
                }
                break;
            }
            None => break,
        }
    }
    changed || c.nights.iter().filter(|n| n.state == "done").count() != before
}

/// Real time's reminders: a desktop notification (and the career's Discord webhook, when it has
/// one) 30 minutes before a night and at its time
fn remind(st: &Shared, c: &mut Career) -> bool {
    let Some((night, mins)) = pace::reminder(c, now()) else { return false };
    let Some(n) = c.night(&night) else { return false };
    let vs = c.clan_name(&n.vs);
    let text = if mins == pace::REMIND_BLOCKED {
        crate::i18n::Msg::new("career.remindBlocked", "{{clan}}: the night vs {{vs}} stopped and comes first. Go on with it; the next match night gets a new time.").arg("clan", &c.clan.name).arg("vs", &vs).en()
    } else if mins > 0 {
        crate::i18n::Msg::new("career.remindSoon", "{{clan}}: the match night vs {{vs}} starts in 30 minutes.").arg("clan", &c.clan.name).arg("vs", &vs).en()
    } else {
        crate::i18n::Msg::new("career.remindNow", "{{clan}}: the match night vs {{vs}} is on now. Start it within 15 minutes, or it's a forfeit.").arg("clan", &c.clan.name).arg("vs", &vs).en()
    };
    // (the desktop notification follows Settings › Notifications: held in the game and in quiet
    // hours, not shown with the app in front; careernotify.rs)
    if st.app.get().is_some() {
        if let Some(m) = alerts::reminder(c, &night, mins, now()) {
            crate::careernotify::push(m, events::preset(c));
        }
    }
    if let Some(hook) = std::fs::read_to_string(save::dir(&c.id).join(pace_hook_file())).ok().map(|h| h.trim().to_string()).filter(|h| !h.is_empty()) {
        let body = json!({"content": text, "allowed_mentions": {"parse": []}, "username": "Loner-Strike"});
        // (never log the webhook's address: it carries its token)
        std::thread::spawn(move || {
            if crate::sys::http().post(&hook).timeout(std::time::Duration::from_secs(10)).json(&body).send().is_err() {
                crate::diagnostics::log_error("career reminder", "couldn't reach Discord");
            }
        });
    }
    true
}

/// The career's Discord webhook for reminders: beside the career, never in its file
fn pace_hook_file() -> &'static str {
    "discord-hook.txt"
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct LengthReq {
    /// "normal": short seasons to normal ones, between two seasons (never back; length.rs)
    length: String,
}

/// The season length: short to normal between two seasons (length.rs)
async fn api_length(UrlPath(id): UrlPath<String>, headers: HeaderMap, Json(req): Json<LengthReq>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    blocking(move || {
        let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut c = match load_open(&id) {
            Ok(c) => c,
            Err(e) => return err(e),
        };
        if req.length != "normal" {
            return err(crate::i18n::Msg::new("career.lengthOnlyNormal", "Seasons can only go from short to normal, between two seasons.").en());
        }
        if let Err(e) = length::to_normal(&mut c) {
            return err(e);
        }
        save::journal(&save::dir(&c.id), json!({"at": now(), "what": "length", "to": "normal"}));
        match save::save_to(&save::dir(&c.id), &c) {
            Ok(()) => ok(view(&c, None)),
            Err(e) => err(e),
        }
    })
    .await
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct PaceReq {
    /// "own" (to your own pace, for good), "auto" {night, on}, "reschedule" {night, at},
    /// "vacation" {from, to}, "discord" {url: "" to remove}
    what: String,
    night: String,
    on: bool,
    at: u64,
    from: u64,
    to: u64,
    url: String,
}

/// Real time's controls (pace.rs)
async fn api_pace(UrlPath(id): UrlPath<String>, headers: HeaderMap, Json(req): Json<PaceReq>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    blocking(move || {
        let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut c = match load_open(&id) {
            Ok(c) => c,
            Err(e) => return err(e),
        };
        let mut extra = json!({});
        let done = match req.what.as_str() {
            "own" => pace::to_own(&mut c),
            "auto" => pace::set_auto(&mut c, &req.night, req.on),
            "reschedule" => pace::reschedule(&mut c, &req.night, req.at, now()).map(|yes| extra = json!({"agreed": yes})),
            "vacation" => pace::vacation(&mut c, req.from, req.to, now(), &pace::offset),
            "discord" => {
                let file = save::dir(&c.id).join(pace_hook_file());
                if req.url.trim().is_empty() {
                    let _ = std::fs::remove_file(&file);
                    Ok(())
                } else {
                    crate::webstatus::clean_hook(&req.url).and_then(|h| crate::sys::write_atomic(&file, h.as_bytes()).map_err(|e| e.to_string()))
                }
            }
            _ => Err(crate::i18n::Msg::new("career.badPaceAction", "That isn't something Real time does.").en()),
        };
        if let Err(e) = done {
            return err(e);
        }
        save::journal(&save::dir(&c.id), json!({"at": now(), "what": format!("pace.{}", req.what), "night": req.night}));
        match save::save_to(&save::dir(&c.id), &c) {
            Ok(()) => {
                let mut v = view(&c, None);
                if let (Some(o), Some(x)) = (v.as_object_mut(), extra.as_object()) {
                    for (k, val) in x {
                        o.insert(k.clone(), val.clone());
                    }
                }
                ok(v)
            }
            Err(e) => err(e),
        }
    })
    .await
}

/// Your night comes first: a league match on the hidden server is stopped (it starts again from the
/// beginning later, with the same match id) and the night can have the server
fn yield_league(c: &mut Career) {
    let Some(s) = c.league.as_mut() else { return };
    let Some((i, mid)) = s.running.take() else { return };
    #[cfg(test)]
    YIELDED.with(|y| y.set(y.get() + 1));
    crate::tools::health::stop_career();
    for _ in 0..30 {
        if !crate::tools::health::career_progress().is_some_and(|p| p["active"].as_bool().unwrap_or(false)) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(500));
    }
    // (the rounds it got to: it goes on from there later)
    keep_fixture_rounds(c, i, &mid);
}

#[cfg(test)]
thread_local! {
    /// (tests: how many times a running league match was stopped for something of yours)
    static YIELDED: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// A league match that stopped: the rounds it got to (when more than it had), to go on from
fn keep_fixture_rounds(c: &mut Career, i: usize, mid: &str) {
    let out = sim_dir(c, mid);
    let rounds = std::fs::read_to_string(out.join(night::LIVE_FILE)).map(|t| season::parse_fixture_so_far(&t, mid)).unwrap_or_default();
    // (a league fixture, or a regional cup's or the World Cyber Gathering's game: regions.rs)
    regions::edit(c, i, |f| {
        // (this try started from `from`: its rounds come after those)
        let mut all: Vec<save::Round> = f.so_far.iter().take(f.from as usize).cloned().collect();
        all.extend(rounds);
        if all.len() > f.so_far.len() {
            f.so_far = all;
        }
    });
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct LeagueReq {
    paused: Option<bool>,
    /// the league's match that couldn't start on the hidden server: settled now by the league report
    #[serde(default)]
    settle: bool,
    /// Rival skill from now on (curve.rs)
    rivals: Option<String>,
    /// Men to women from now on (people.rs): the share of women among the players made after this;
    /// everyone already in the career keeps who they are
    women: Option<u8>,
}

/// Pause or resume the league's real matches (a match running stops and goes on from its last
/// good round when resumed)
async fn api_league(UrlPath(id): UrlPath<String>, headers: HeaderMap, Json(req): Json<LeagueReq>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    blocking(move || {
        let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut c = match load_open(&id) {
            Ok(c) => c,
            Err(e) => return err(e),
        };
        // (a career without a season can still change it)
        if let Some(w) = req.women {
            people::set_women_share(&mut c, w);
            save::journal(&save::dir(&c.id), json!({"at": now(), "what": "women", "to": people::women_share(&c)}));
        }
        if c.league.is_none() && (req.rivals.is_some() || req.paused.is_some() || req.settle) {
            return err(crate::i18n::Msg::new("career.noSeason", "This career has no season.").en());
        }
        if let Some(r) = &req.rivals {
            if let Err(e) = curve::set(&mut c, r) {
                return err(e);
            }
            save::journal(&save::dir(&c.id), json!({"at": now(), "what": "rivals", "to": r}));
        }
        if let Some(paused) = req.paused {
            if paused {
                yield_league(&mut c);
            }
            if let Some(s) = c.league.as_mut() {
                s.paused = paused;
            }
            save::journal(&save::dir(&c.id), json!({"at": now(), "what": if paused { "leaguePaused" } else { "leagueResumed" }}));
        }
        if req.settle {
            if !settle_problem(&mut c) {
                return err(crate::i18n::Msg::new("career.noSimProblem", "No league match is stuck right now.").en());
            }
            save::journal(&save::dir(&c.id), json!({"at": now(), "what": "league", "settled": "quick", "by": "you"}));
        }
        match save::save_to(&save::dir(&c.id), &c) {
            Ok(()) => ok(view(&c, None)),
            Err(e) => err(e),
        }
    })
    .await
}

/// Plays the league's real matches in the background (once a minute, while the app runs): every
/// career with some waiting
fn ticker(st: Shared) {
    static STARTED: std::sync::OnceLock<()> = std::sync::OnceLock::new();
    if STARTED.set(()).is_err() {
        return;
    }
    // co-op: the clans this app joined as a friend (ready checks, reminders)
    coop::friend::start_poller(&st);
    std::thread::spawn(move || loop {
        std::thread::sleep(std::time::Duration::from_secs(60));
        for c in save::list_in(&save::root()) {
            if c.league.as_ref().is_none_or(|s| s.queue.is_empty() && s.running.is_none()) && !pace::realtime(&c) {
                continue;
            }
            let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
            let Ok(mut c) = load(&c.id) else { continue };
            let open = consequences::check_open(&c).is_ok();
            // (a career moved to another computer or a dead Hardcore clan plays nothing here: its
            // match on the hidden server stops, its rounds kept, and nothing more starts; L-05)
            if !open {
                if stop_closed(&mut c) {
                    let _ = save::save_to(&save::dir(&c.id), &c);
                }
                continue;
            }
            let clocked = open && clock_tick(&st, &mut c);
            let reminded = open && remind(&st, &mut c);
            if tick_season(&st, &mut c) || clocked || reminded {
                let _ = save::save_to(&save::dir(&c.id), &c);
            }
        }
    });
}

/// A closed career (moved away, a dead Hardcore clan): its match on the hidden server stops, its
/// rounds kept; whether there was one (L-05)
fn stop_closed(c: &mut Career) -> bool {
    if consequences::check_open(c).is_ok() || !c.league.as_ref().is_some_and(|s| s.running.is_some()) {
        return false;
    }
    yield_league(c);
    true
}

/// A career that can change (not moved to another computer, not a dead Hardcore clan)
fn load_open(id: &str) -> Result<Career, String> {
    let c = load(id)?;
    consequences::check_open(&c)?;
    Ok(c)
}

fn load(id: &str) -> Result<Career, String> {
    if !save::valid_id(id) {
        return Err(crate::i18n::Msg::new("career.notFound", "That career isn't on this computer.").en());
    }
    save::load_from(&save::dir(id)).map(|(c, _)| c).ok_or_else(|| crate::i18n::Msg::new("career.notFound", "That career isn't on this computer.").en())
}

type Reply = (StatusCode, Json<Value>);

fn ok(v: Value) -> Reply {
    (StatusCode::OK, Json(v))
}

fn err(e: impl Into<String>) -> Reply {
    (StatusCode::OK, Json(json!({"ok": false, "error": e.into()})))
}

fn forbidden() -> Reply {
    (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"})))
}

async fn blocking<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
    tokio::task::spawn_blocking(f).await.expect("career task")
}

/// The Hall of Fame: legacies and fallen Hardcore clans of every career on this computer
async fn api_hall() -> Reply {
    let (all, rounds, coop) = blocking(|| {
        let root = save::root();
        let (all, coop) = coop::hall_split(era::hall(&root), &root);
        (all, feel::hall_rounds(&root), coop)
    })
    .await;
    // (co-op is its own category: a clan of people is never ranked against a solo career)
    ok(json!({"hall": all, "rounds": rounds, "coop": coop}))
}

/// Game feel (feel.rs): the settings, a Hall of Fame round, a night's scrapbook pictures removed
async fn api_feel(UrlPath(id): UrlPath<String>, headers: HeaderMap, Json(req): Json<Value>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    blocking(move || {
        let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut c = match load_open(&id) {
            Ok(c) => c,
            Err(e) => return err(e),
        };
        let night = req["night"].as_str().unwrap_or("").to_string();
        let did = match req["do"].as_str() {
            Some("hof") => feel::add_hall_round(&save::root(), &c, &night, req["round"].as_u64().unwrap_or(0) as u32),
            Some("scrapDelete") => feel::scrapbook_delete(&mut c, &night).map(|_| json!({})),
            None => feel::set(&mut c, &req).map(|_| json!({})),
            Some(_) => Err(crate::i18n::Msg::new("career.feel.bad", "That isn't one of the game feel settings.").en()),
        };
        let did = match did {
            Ok(d) => d,
            Err(e) => return err(e),
        };
        save::journal(&save::dir(&c.id), json!({"at": now(), "what": "feel", "do": req["do"]}));
        match save::save_to(&save::dir(&c.id), &c) {
            Ok(()) => {
                let mut v = view(&c, None);
                v["did"] = did;
                ok(v)
            }
            Err(e) => err(e),
        }
    })
    .await
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct ReportQuery {
    night: String,
}

fn html_reply(code: StatusCode, page: String) -> axum::response::Response {
    use axum::response::IntoResponse;
    (code, [(axum::http::header::CONTENT_TYPE, "text/html; charset=utf-8"), (axum::http::header::CACHE_CONTROL, "no-store")], page).into_response()
}

const NO_REPORT: &str = "<html><body bgcolor=\"#0b1220\" style=\"color:#c9d3e0;font-family:Verdana,Arial,sans-serif;font-size:12px\">No match report for that night.</body></html>";

/// A night's match report as the game shows it (the app's own Match report button, agents)
async fn api_report(UrlPath(id): UrlPath<String>, axum::extract::Query(q): axum::extract::Query<ReportQuery>) -> axum::response::Response {
    let page = blocking(move || load(&id).ok().and_then(|c| {
        let night = if q.night.is_empty() { c.nights.iter().filter(|n| n.state == "done" && n.result.is_some()).last()?.id.clone() } else { q.night.clone() };
        feel::report_html(&c, &night, None, "", None)
    }))
    .await;
    match page {
        Some(p) => html_reply(StatusCode::OK, p),
        None => html_reply(StatusCode::NOT_FOUND, NO_REPORT.into()),
    }
}

/// The match report for the game's MOTD window, by the night's token (career_feel.ini
/// report_url): GET only, on the app's local listener only, no header needed. Built from the
/// save once the night is in, else from the files the plugins just wrote.
async fn api_report_page(State(st): State<Shared>, UrlPath(token): UrlPath<String>) -> axum::response::Response {
    let page = blocking(move || {
        let r = feel::report_for(&save::root(), &token)?;
        let c = load(r["career"].as_str()?).ok()?;
        let night = r["night"].as_str()?.to_string();
        let mid = r["match"].as_str().unwrap_or("").to_string();
        let before = serde_json::from_value::<[u32; 2]>(r["ladder"].clone()).ok();
        let files = st.game().filter(|g| !g.dedicated && g.remote.is_none()).and_then(|g| {
            let text = std::fs::read_to_string(g.data.join(night::RESULT_FILE)).ok()?;
            Some((text, feel::result(&g.data, &mid)))
        });
        feel::report_html(&c, &night, files, &mid, before)
    })
    .await;
    match page {
        Some(p) => html_reply(StatusCode::OK, p),
        None => html_reply(StatusCode::NOT_FOUND, NO_REPORT.into()),
    }
}

/// A scrapbook picture of a career (the card and the person's F5 shots, as PNGs)
async fn api_scrapbook_file(UrlPath((id, name)): UrlPath<(String, String)>) -> axum::response::Response {
    use axum::response::IntoResponse;
    let not_found = || (StatusCode::NOT_FOUND, "not found").into_response();
    if !save::valid_id(&id) || !feel::art::scrap_name_ok(&name) {
        return not_found();
    }
    let path = feel::art::scrapbook_dir(&save::dir(&id)).join(&name);
    match tokio::task::spawn_blocking(move || crate::caps::read_file(&path, "scrapbook picture", 16 << 20)).await {
        Ok(Ok(d)) => ([(axum::http::header::CONTENT_TYPE, "image/png"), (axum::http::header::CACHE_CONTROL, "no-store")], d).into_response(),
        _ => not_found(),
    }
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct FinaleReq {
    /// "continue" (the years go on) or "new" (a new career with carry-overs)
    what: String,
}

/// The era's finale (era.rs): the legacy written, then on, or a new career with carry-overs
async fn api_finale(State(st): State<Shared>, UrlPath(id): UrlPath<String>, headers: HeaderMap, Json(req): Json<FinaleReq>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    let game = st.game().map(|g| g.name.clone());
    blocking(move || {
        let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut c = match load_open(&id) {
            Ok(c) => c,
            Err(e) => return err(e),
        };
        if !era::finale_due(&c) && c.extra.get("legacy").is_none() {
            return err(crate::i18n::Msg::new("career.noFinale", "The era isn't over yet.").en());
        }
        if c.extra.get("legacy").is_none() {
            era::write_legacy(&save::root(), &mut c, now());
            save::journal(&save::dir(&c.id), json!({"at": now(), "what": "legacy"}));
        }
        match req.what.as_str() {
            "continue" => {
                // (a Hardcore clan that has earned its end ends here too, never carried past it; HC-2)
                match season_end_death(&mut c) {
                    Ok(true) => {
                        return match save::save_to(&save::dir(&c.id), &c) {
                            Ok(()) => ok(view(&c, None)),
                            Err(e) => err(e),
                        }
                    }
                    Ok(false) => {}
                    Err(e) => return err(e),
                }
                era::go_on_after(&mut c);
                if let Err(e) = turn_season(&mut c) {
                    return err(e);
                }
                match save::save_to(&save::dir(&c.id), &c) {
                    Ok(()) => ok(view(&c, None)),
                    Err(e) => err(e),
                }
            }
            "new" => {
                if let Err(e) = save::save_to(&save::dir(&c.id), &c) {
                    return err(e);
                }
                let root = save::root();
                let nid = fresh_id(&root);
                let g = game.unwrap_or_else(|| c.game.clone());
                // (the same season length; a new career with carry-overs starts in spring 2004)
                let mut n = new_career_with(&nid, &g, now(), &Start { year: length::DEFAULT_YEAR, short: length::short(&c) });
                n.extra.insert("women".into(), json!(people::women_share(&c)));
                let _ = curve::set(&mut n, curve::setting(&c));
                era::carry_over(&mut n, &c);
                // (the veteran's photo comes with him: STAB-C1)
                persona::carry_photos(&mut n, &save::dir(&c.id), &save::dir(&nid));
                past::write(&mut n);
                for p in n.players.iter_mut().filter(|p| p.extra.get("veteran").is_none()) {
                    p.extra.remove("g");
                }
                people::assign_genders(&mut n);
                curve::at_start(&mut n);
                match save::save_to(&save::dir(&nid), &n) {
                    Ok(()) => {
                        save::journal(&save::dir(&nid), json!({"at": now(), "what": "new", "game": g, "carriedFrom": c.id}));
                        ok(view(&n, None))
                    }
                    Err(e) => err(e),
                }
            }
            _ => err(crate::i18n::Msg::new("career.badFinale", "That isn't a way on.").en()),
        }
    })
    .await
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct WorldQuery {
    /// the region whose Open the clans to take over are from (regions.rs; empty: North America)
    region: String,
    /// the world's seed the career will start with (New career sends the same one: C-023)
    seed: String,
}

/// A world code as a career keeps it (letters, digits and dashes, 40 at most)
fn world_code(raw: &str) -> String {
    raw.trim().chars().filter(|ch| ch.is_ascii_alphanumeric() || *ch == '-').take(40).collect()
}

/// The clans a new career could take over (a fresh world's league, the strongest first; ?region=
/// another region's Open)
async fn api_world(State(st): State<Shared>, axum::extract::Query(q): axum::extract::Query<WorldQuery>) -> Reply {
    let game = st.game().map(|g| g.name.clone()).unwrap_or_else(|| "cstrike".into());
    let mut fresh = new_career("c-world", &game, now());
    let code = world_code(&q.seed);
    if !code.is_empty() {
        fresh.extra.insert("seed".into(), json!(code));
    }
    if !q.region.is_empty() {
        let g2 = game.clone();
        if let Err(e) = regions::region_world(&mut fresh, &q.region, &|m| map_for(&g2, m)) {
            return err(e);
        }
    }
    // (the regions a home country puts a new clan in: regions.rs)
    let regions_v: Vec<Value> = regions::REGIONS.iter().map(|r| json!({"id": r.id, "league": r.league, "countries": r.countries})).collect();
    ok(json!({"clans": takeover::options(&fresh), "length": length::choices(), "regions": regions_v, "region": regions::home(&fresh), "league": regions::full_league(&fresh)}))
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct TemplateQuery {
    /// "dialtone" (the pre-made world's four tiers) or "small" (one tier of made-up clans)
    kind: String,
}

/// A league to start the editor from (custom.rs): invented clans and people only
async fn api_league_template(State(st): State<Shared>, axum::extract::Query(q): axum::extract::Query<TemplateQuery>) -> Reply {
    let game = st.game().map(|g| g.name.clone()).unwrap_or_else(|| "cstrike".into());
    blocking(move || {
        let seed = format!("lt-{}", now() / 60);
        let f = if q.kind == "small" { custom::template_small(&seed) } else { custom::template_dialtone(&seed, &game) };
        let options = custom::options(&f);
        ok(json!({"league": f, "choices": custom::choices(), "options": options}))
    })
    .await
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct LeagueCheckReq {
    /// the .lsleague file's text, or the editor's object
    league: Value,
    /// clans of fewer than five filled up to five at their strength
    fill: bool,
    /// a clan's players moved to its strength: the clan's key and the strength
    strength: Option<(String, u8)>,
}

/// A league file checked (custom.rs check): the file made fair, notes on what was fixed, the clans
/// a new career could take over; refused with why. Nothing is saved.
async fn api_league_check(Json(req): Json<LeagueCheckReq>) -> Reply {
    blocking(move || {
        let f = match custom::from_request(&req.league).and_then(|f| custom::check(&f)) {
            Ok((f, notes)) => (f, notes),
            Err(e) => return err(e),
        };
        let (mut f, notes) = f;
        if let Some((key, s)) = &req.strength {
            if let Some(e) = f.clans.iter_mut().chain(f.sparring.iter_mut()).find(|e| &e.key == key) {
                custom::set_strength(e, *s);
            }
        }
        if req.fill {
            custom::fill(&mut f, &format!("lf-{}", now() / 60));
        }
        let options = custom::options(&f);
        ok(json!({"league": f, "notes": notes, "options": options}))
    })
    .await
}

/// A career's league as a file (custom.rs export): to share, or to change between seasons
async fn api_league_file(UrlPath(id): UrlPath<String>) -> Reply {
    blocking(move || {
        let c = match load(&id) {
            Ok(c) => c,
            Err(e) => return err(e),
        };
        let editable = custom::editable(&c);
        ok(json!({"league": custom::export(&c), "custom": custom::on(&c), "editable": editable.is_ok(), "why": editable.err(), "myKey": custom::my_key(&c), "choices": custom::choices()}))
    })
    .await
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct LeagueEditReq {
    /// the league as the editor left it (custom.rs LeagueFile), or a file's text
    league: Value,
}

/// The league changed between seasons (custom.rs apply_edit; a Custom world only)
async fn api_league_edit(UrlPath(id): UrlPath<String>, headers: HeaderMap, Json(req): Json<LeagueEditReq>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    blocking(move || {
        let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut c = match load_open(&id) {
            Ok(c) => c,
            Err(e) => return err(e),
        };
        let f = match custom::from_request(&req.league) {
            Ok(f) => f,
            Err(e) => return err(e),
        };
        let g = c.game.clone();
        let notes = match custom::apply_edit(&mut c, &f, &|m| map_for(&g, m)) {
            Ok(n) => n,
            Err(e) => return err(e),
        };
        save::journal(&save::dir(&c.id), json!({"at": now(), "what": "league", "name": custom::tier_name(&c, "open"), "tiers": custom::tiers(&c).len(), "clans": custom::tiers(&c).iter().map(|t| t.1.len()).sum::<usize>()}));
        match save::save_to(&save::dir(&c.id), &c) {
            Ok(()) => {
                let mut v = view(&c, None);
                v["notes"] = json!(notes);
                ok(v)
            }
            Err(e) => err(e),
        }
    })
    .await
}

async fn api_list() -> Reply {
    let list = blocking(|| save::list_in(&save::root())).await;
    ok(json!({"careers": list.iter().map(summary).collect::<Vec<_>>()}))
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct NewReq {
    /// "own" for your own clan (then the rest), else the pre-made Ascension
    kind: String,
    name: String,
    tag: String,
    style: String,
    region: String,
    colors: Vec<String>,
    /// kind "roster": a .lsroster file's text, your starting clan
    roster: String,
    /// kind "takeover": the league clan you take over (takeover.rs)
    clan: String,
    /// kind "takeover": the region whose Open it's in (regions.rs; empty: North America's)
    #[serde(default)]
    takeover_region: String,
    /// the Men <-> Women slider: the share of women among the players the world makes (0-100)
    women: Option<u8>,
    /// Rival skill: "gentle", "normal" (empty) or "steep" (curve.rs)
    rivals: String,
    /// a world code (another career's seed: the same generated world; era.rs)
    seed: String,
    /// Relaxed / Standard / Hardcore (plan 9.4; empty: Standard)
    consequences: String,
    /// "own" or "realtime" (plan 9.4b), and Real time's nights (0 Sunday .. 6 Saturday) and time
    /// (minute of the day)
    pace: String,
    nights: Vec<u8>,
    minute: Option<u32>,
    /// a Custom world (budget.rs): no limits, marked Custom, out of the Hall of Fame, never Hardcore
    #[serde(default)]
    custom_world: bool,
    /// a league of your own (custom.rs; a Custom world only): the .lsleague file's text or the
    /// editor's object. With kind "takeover", `clan` is one of its clans' keys.
    #[serde(default)]
    league: Value,
    /// the Living world preset to start with (events.rs; empty: Standard, shown as Lively)
    #[serde(default)]
    world: String,
    /// the Match simulation level to start with (season.rs LEVELS; empty: the season's default)
    #[serde(default)]
    level: String,
    /// the year it starts in, spring 2003-2007 (length.rs; empty: 2004)
    start_year: Option<u32>,
    /// "normal" (8 league weeks, 8 clans) or "short" (6 weeks, 6 clans) (length.rs; empty: normal)
    length: String,
    /// You in the clan (role.rs): "player" or "coach", the starting position, and who calls ("you",
    /// or "bot": the best caller in your clan); empty: the defaults
    role: String,
    pos: String,
    caller: String,
}

/// The new career's role from the creation form ("bot" calls: the one of your five with the most
/// teamwork and nerve - the bench doesn't play, so it doesn't call; with nobody starting yet, you call
/// until you pick one)
fn start_role(c: &mut Career, kind: &str, pos: &str, caller: &str) -> Result<(), String> {
    let who = match caller {
        "bot" => Some(role::best_caller(c).unwrap_or_else(|| "you".to_string())),
        "you" => Some("you".to_string()),
        _ => None,
    };
    role::set(c, Some(kind).filter(|k| !k.is_empty()), Some(pos).filter(|p| !p.is_empty()), who.as_deref())
}

async fn api_new(State(st): State<Shared>, headers: HeaderMap, Json(req): Json<NewReq>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    // (B-W3 on the c13 Windows bench: "Couldn't find the game." left a new player with no next step)
    let Some(g) = st.game() else { return err(crate::i18n::Msg::new("career.needsGame", "Career is played in your own Counter-Strike 1.6 or Condition Zero on this computer, and Loner-Strike couldn't find either. Get the game on Steam, then click Look again on the Career page.").en()) };
    let game = g.name.clone();
    let level = if req.consequences.is_empty() { "standard".to_string() } else { req.consequences.clone() };
    if !consequences::valid(&level) {
        return err(crate::i18n::Msg::new("career.badConsequences", "That isn't one of the levels.").en());
    }
    if req.custom_world && level == "hardcore" {
        return err(crate::i18n::Msg::new("more.customHardcore", "A Custom world career can't be Hardcore.").en());
    }
    // (when it starts and how long its seasons are: checked before anything's made)
    let start = Start { year: req.start_year.unwrap_or(length::DEFAULT_YEAR), short: req.length == "short" };
    if let Err(e) = length::set(&mut Career::default(), start.year, if req.length.is_empty() { "normal" } else { &req.length }) {
        return err(e);
    }
    // (a league of your own: checked before anything's made; never with the pre-made story clan)
    let league = if req.league.is_null() {
        None
    } else {
        if !req.custom_world {
            return err(crate::i18n::Msg::new("career.league.customOnly", "A league of your own is for a Custom world career.").en());
        }
        if !matches!(req.kind.as_str(), "own" | "roster" | "takeover") {
            return err(crate::i18n::Msg::new("career.league.pickClan", "With a league of your own, build your clan, bring a roster or take over one of its clans.").en());
        }
        match custom::from_request(&req.league).and_then(|f| custom::check(&f)) {
            Ok((f, _)) => Some(f),
            Err(e) => return err(e),
        }
    };
    let own = if req.kind == "own" {
        match tryouts::own_clan(&req.name, &req.tag, &req.style, &req.region, &req.colors) {
            Ok(c) => Some((c, vec![])),
            Err(e) => return err(e),
        }
    } else if req.kind == "roster" {
        match rosters::parse(&req.roster).and_then(|r| rosters::as_start(&r)) {
            Ok(v) => Some(v),
            Err(e) => return err(e),
        }
    } else {
        None
    };
    blocking(move || {
        let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let root = save::root();
        let id = fresh_id(&root);
        let c = match own {
            Some((clan, players)) => {
                let mut c = new_own_career_with(&id, &game, now(), clan, &start);
                // (a roster's players are signed from the start; the candidates stay in #findclan)
                for mut p in players {
                    if c.players.iter().any(|q| q.name.eq_ignore_ascii_case(&p.name)) {
                        p.name = format!("{}2", p.name);
                    }
                    c.players.push(p);
                }
                c
            }
            None => new_career_with(&id, &game, now(), &start),
        };
        let mut c = c;
        let code = world_code(&req.seed);
        if req.kind == "takeover" && league.is_none() {
            // (another region's clans are made from the world's seed: the one the preview used)
            if !code.is_empty() {
                c.extra.insert("seed".into(), json!(code));
            }
            let g2 = game.clone();
            // (another region's Open first: its clans to take over, regions.rs)
            if !req.takeover_region.is_empty() {
                if let Err(e) = regions::region_world(&mut c, &req.takeover_region, &|m| map_for(&g2, m)) {
                    return err(e);
                }
            }
            if let Err(e) = takeover::take_over(&mut c, &req.clan, &|m| map_for(&g2, m)) {
                return err(e);
            }
        }
        let mut c = c;
        c.consequences = level.clone();
        // (the slider first: a league file's people get theirs as the league comes in)
        c.extra.insert("women".into(), json!(req.women.unwrap_or(people::DEFAULT_WOMEN).min(100)));
        if req.custom_world {
            c.extra.insert("customWorld".into(), json!(true));
        }
        if let Some(f) = &league {
            let g2 = game.clone();
            let take = (req.kind == "takeover").then_some(req.clan.as_str());
            if let Err(e) = custom::apply_new(&mut c, f, take, &|m| map_for(&g2, m)) {
                return err(e);
            }
            // (a league of your own is your clan's region's: the world's cups and the World Cyber Gathering
            // around it; regions.rs)
            let home = regions::of_country(&c.clan.region);
            regions::set_home(&mut c, home);
        }
        if !req.world.is_empty() {
            if let Err(e) = events::set_world(&mut c, &req.world, &serde_json::Map::new()) {
                return err(e);
            }
        }
        // (careerux: New career's More options picks Match simulation too)
        if !req.level.is_empty() {
            if !season::LEVELS.contains(&req.level.as_str()) {
                return err(crate::i18n::Msg::new("career.badLevel", "That isn't a Match simulation level.").en());
            }
            if let Some(s) = c.league.as_mut() {
                s.level = req.level.clone();
            }
        }
        // (a starting roster's players: fitted to the cap, they grow into their numbers)
        if req.kind == "roster" {
            let me = c.clan.id.clone();
            for i in 0..c.players.len() {
                if c.players[i].clan == me {
                    let mut p = c.players[i].clone();
                    budget::bring_in(&c, &mut p);
                    c.players[i] = p;
                }
            }
        }
        if !code.is_empty() {
            c.extra.insert("seed".into(), json!(code));
            // (your own clan's candidates come from the world too)
            if c.clan.id == tryouts::OWN {
                c.players.retain(|p| p.clan != tryouts::TRIAL);
                let cands = tryouts::candidates(&c);
                c.players.extend(cands);
                c.messages.clear();
                tryouts::opening(&mut c);
            }
        }
        // (the world's past before the start year, by the world code: past.rs)
        past::write(&mut c);
        // (the pre-made world's people got none yet: given now, by the slider; one a roster or
        // league file set stays)
        people::genders_for_new(&mut c);
        if let Err(e) = curve::set(&mut c, if req.rivals.is_empty() { "normal" } else { &req.rivals }) {
            return err(e);
        }
        curve::at_start(&mut c);
        if let Err(e) = pace::set_up(&mut c, &req.pace, &req.nights, req.minute.unwrap_or(pace::DEFAULT_MINUTE)) {
            return err(e);
        }
        pace::schedule(&mut c, now(), &pace::offset);
        if let Err(e) = start_role(&mut c, &req.role, &req.pos, &req.caller) {
            return err(e);
        }
        match save::save_to(&save::dir(&id), &c) {
            Ok(()) => {
                save::journal(&save::dir(&id), json!({"at": now(), "what": "new", "game": game, "consequences": level, "startYear": start.year, "length": length::length(&c)}));
                ok(view(&c, None))
            }
            Err(e) => err(e),
        }
    })
    .await
}

async fn api_get(State(st): State<Shared>, UrlPath(id): UrlPath<String>, headers: HeaderMap) -> Reply {
    // (opening a career moves its clock on, saves it and fetches maps: only for the app's own
    // pages, never an <img> on a web page, 2.0 security review)
    if !from_panel(&headers) {
        return forbidden();
    }
    ticker(st.clone());
    blocking(move || {
        if let Some(g) = st.game().filter(|g| !g.dedicated && g.remote.is_none()) {
            feel::set_quake(Some(crate::sounds::quake_info(&g)));
        }
        let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut c = match load(&id) {
            Ok(c) => c,
            Err(e) => return err(e),
        };
        // (a map name an older version made up for Condition Zero, like de_cpl_fire_cz, put right)
        let renamed = maps::repair_names(&mut c);
        // (the maps the coming nights and this year's pool need, downloading ahead when missing)
        if let Some(g) = st.game().filter(|g| g.name == c.game && g.remote.is_none() && !g.dedicated) {
            maps::prefetch(&g, &maps::wanted(&c));
        }
        let before: Vec<(String, bool, bool)> = c.nights.iter().map(|n| (n.state.clone(), n.seen, n.extra.contains_key(halftime::KEY))).collect();
        let clocked = consequences::check_open(&c).is_ok() && clock_tick(&st, &mut c);
        let live = bring_in(&st, &mut c);
        let league = tick_season(&st, &mut c);
        if renamed || league || clocked || c.nights.iter().map(|n| (n.state.clone(), n.seen, n.extra.contains_key(halftime::KEY))).collect::<Vec<_>>() != before {
            if let Err(e) = save::save_to(&save::dir(&c.id), &c) {
                return err(e);
            }
        }
        ok(view(&c, live))
    })
    .await
}

#[derive(Deserialize)]
struct AnswerReq {
    event: usize,
    choice: usize,
}

async fn api_answer(UrlPath(id): UrlPath<String>, headers: HeaderMap, Json(req): Json<AnswerReq>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    blocking(move || {
        let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut c = match load_open(&id) {
            Ok(c) => c,
            Err(e) => return err(e),
        };
        if let Err(e) = story::answer(&mut c, req.event, req.choice) {
            return err(e);
        }
        let ev = &c.events[req.event];
        save::journal(&save::dir(&c.id), json!({"at": now(), "what": "answer", "event": ev.id, "who": ev.who, "choice": req.choice}));
        c.played = now();
        match save::save_to(&save::dir(&c.id), &c) {
            Ok(()) => ok(view(&c, None)),
            Err(e) => err(e),
        }
    })
    .await
}

#[derive(Deserialize)]
struct PlayReq {
    night: String,
    /// "play" (one of the five) or "watch" (spectating: the bench plays)
    #[serde(default)]
    how: Option<String>,
    /// a stopped night: go on from where it stopped (else from the start)
    #[serde(default)]
    resume: bool,
    /// the panel's language for the game's text (as Play sends it)
    #[serde(default)]
    lang: Option<String>,
}

async fn api_play(State(st): State<Shared>, UrlPath(id): UrlPath<String>, headers: HeaderMap, on: Option<axum::Extension<crate::server::OnComputer>>, Json(req): Json<PlayReq>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    // (never on a map that isn't there: the panel downloads it first, or plays it on another)
    let (st1, id1, night1) = (st.clone(), id.clone(), req.night.clone());
    if let Some(r) = blocking(move || missing_map(&st1, &id1, &night1, "play")).await {
        return r;
    }
    let st2 = st.clone();
    // (the match report's link in the game: this app's own local address)
    feel::set_host(st.hosts.read().unwrap_or_else(|e| e.into_inner()).iter().find(|h| h.starts_with("127.0.0.1:")).cloned());
    // the files for tonight, and the night marked as started
    let prepared = blocking(move || -> Result<(Career, String, String, bool, Night), String> {
        let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut c = load_open(&id)?;
        let g = game_for(&st2, &c)?;
        if crate::sys::game_running() {
            return Err(crate::i18n::Msg::new("career.closeGameFirst", "Counter-Strike is open. Close it, then start tonight from here.").en());
        }
        let how = match req.how.as_deref() {
            None | Some("play") => "play",
            Some("watch") => "watch",
            Some(_) => return Err(crate::i18n::Msg::new("career.badHow", "That isn't a way to play a night.").en()),
        };
        // (the Coach doesn't play: watch it from the side, or skip it)
        if how == "play" && role::coach(&c) && c.night(&req.night).is_some_and(|n| n.kind != "tryout") {
            return Err(crate::i18n::Msg::new("career.coachWatches", "You're the coach: watch the night or skip it. Your five play it.").en());
        }
        // (the night as it was: a launch that fails puts it back; L-06)
        let before = c.night(&req.night).cloned().ok_or_else(|| crate::i18n::Msg::new("career.noSuchNight", "That night isn't in the career.").en())?;
        let n = ready_to_start(&mut c, &req.night, how, req.resume)?;
        n.state = "playing".into();
        let n = n.clone();
        let (match_id, feel_plan) = night::write_night(Some(&*g), &g.dir, &g.data, &c, &n)?;
        // (a crash, a quit or the app going down mid-night is told apart from here: crash.rs)
        crash::mark_start(&save::dir(&c.id), &n.id, &match_id, how, Some(&g.hl), Some(&g.dir));
        crash::watch(&save::dir(&c.id), &g.hl, &match_id);
        // (game feel: gm_careerfeel for this start only, when it's in the game and has something to do)
        let feel_on = feel_plan.is_some() && g.dir.join("addons/amxmodx/plugins").join(feel::PLUGIN).is_file();
        if let Some(nn) = c.night_mut(&n.id) {
            match feel_plan {
                Some(p) => {
                    nn.extra.insert("feel".into(), p);
                }
                None => {
                    nn.extra.remove("feel");
                }
            }
            nn.extra.remove("feelApplied");
        }
        // each clan's plans (not on a tryout: a 2v2 plays as bots do). None: no plan trail tonight;
        // the Match night page said so, the game says so (gm_trail), and the journal keeps why
        if let Some(why) = plans_into_game(&g, &c, &n)? {
            save::journal(&save::dir(&c.id), json!({"at": now(), "what": "noplans", "night": n.id, "map": n.map, "why": why.key()}));
        }
        c.played = now();
        save::save_to(&save::dir(&c.id), &c)?;
        save::journal(&save::dir(&c.id), json!({"at": now(), "what": "start", "night": n.id, "match": match_id}));
        Ok((c, match_id, n.map.clone(), feel_on, before))
    })
    .await;
    let (c, match_id, map, feel_on, before) = match prepared {
        Ok(v) => v,
        Err(e) => return err(e),
    };
    // the recorder, for the coach's Replay moments (a night plays on without it if it can't be built)
    let st3 = st.clone();
    let recorder = blocking(move || recorder_in_game(&st3)).await;
    let req = crate::app_api::LaunchReq { restart: false, map: Some(map), menu: false, bots: None, mode: Some(crate::scrim::MODE.into()), settings: Default::default(), lang: req.lang };
    let mut plugins = if recorder { vec!["gm_simrec.amxx".to_string()] } else { vec![] };
    if feel_on {
        plugins.push(feel::PLUGIN.to_string());
    }
    let extra = crate::app_api::StartExtra { profile: Some(night::PROFILE.into()), args: vec!["+localinfo".into(), "ls_career".into(), match_id], plugins };
    let r = crate::app_api::launch(&st, on.is_some(), req, extra).await;
    if let Some(e) = r.get("error").and_then(|e| e.as_str()) {
        // (the game never started: the night as it was, not "playing" for good; L-06)
        let (id, e2) = (c.id.clone(), e.to_string());
        blocking(move || put_back(&id, before, &e2)).await;
        return err(e.to_string());
    }
    ok(view(&c, None))
}

/// A night whose game never started (the launch failed): back as it was before Play, so the league,
/// the lineup and Real time's clock aren't held by a night nobody is playing (L-06)
fn put_back(id: &str, before: Night, why: &str) {
    let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let Ok(mut c) = load(id) else { return };
    let Some(n) = c.night_mut(&before.id) else { return };
    if n.state != "playing" {
        return;
    }
    *n = before;
    crash::mark_end(&save::dir(&c.id));
    save::journal(&save::dir(&c.id), json!({"at": now(), "what": "launchFailed", "night": c.nights.iter().find(|x| x.state != "done").map(|x| x.id.clone()), "why": why}));
    let _ = save::save_to(&save::dir(&c.id), &c);
}

/// A night's map that isn't on this computer, as the panel's answer to Play or Skip: what it
/// is, whether it can be downloaded (an era map: maps.rs) and the stock map it would be played
/// on instead. None when the map is there, or there's nothing to check (Match simulation Quick
/// plays no map; a career in the other game or a missing night gets its own error further on).
fn missing_map(st: &Shared, id: &str, night: &str, how: &str) -> Option<Reply> {
    let c = load(id).ok()?;
    if how == "skip" && c.league.as_ref().is_some_and(|s| s.level == "quick") {
        return None;
    }
    let g = game_for(st, &c).ok()?;
    // (a rest night has no map: it's passed, never played, and Play's own check says so)
    let n = c.night(night).filter(|n| n.kind != rest::KIND && !n.map.is_empty())?;
    let map = n.map.clone();
    let maps::Need::Missing(m) = maps::check(&g, &map) else { return None };
    let instead = maps::instead(&c.game, &map);
    let error = match m {
        Some(_) => crate::i18n::Msg::new("career.mapMissing", "Tonight is on {{map}}, which isn't on this computer yet. Get it first, or play tonight on {{instead}}.").arg("map", &map).arg("instead", &instead).en(),
        // (the game's own map gone: Mods repairs it; anything else (a custom league's map) only you can add: K-19)
        None if crate::tools::doctor::stock_map(&map, &c.game) || crate::maps::ships_with_app(&map) => crate::i18n::Msg::new("career.mapGone", "Tonight is on {{map}}, which isn't on this computer. Repair the game in Mods, or play tonight on {{instead}}.").arg("map", &map).arg("instead", &instead).en(),
        None => crate::i18n::Msg::new("career.mapNoSource", "Tonight is on {{map}}, which isn't on this computer, and Loner-Strike can't download it. Put it in the game's maps folder, or play tonight on {{instead}}.").arg("map", &map).arg("instead", &instead).en(),
    };
    Some(ok(json!({"ok": false, "error": error, "missingMap": {"map": map, "night": night, "fetch": m.is_some(), "size": m.map(|m| m.bsp), "instead": instead}})))
}

#[derive(Deserialize)]
struct MapReq {
    night: String,
}

/// Downloads a night's era map (the map store's job; its progress at /api/gb/jobs)
async fn api_get_map(State(st): State<Shared>, UrlPath(id): UrlPath<String>, headers: HeaderMap, Json(req): Json<MapReq>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    blocking(move || {
        let c = match load(&id) {
            Ok(c) => c,
            Err(e) => return err(e),
        };
        let g = match game_for(&st, &c) {
            Ok(g) => g,
            Err(e) => return err(e),
        };
        let Some(map) = c.night(&req.night).map(|n| n.map.clone()) else { return err(crate::i18n::Msg::new("career.noSuchNight", "That night isn't in the career.").en()) };
        let Some(m) = maps::era(&map) else { return err(crate::i18n::Msg::new("career.mapNotFetchable", "{{map}} isn't one Loner-Strike downloads. Repair the game in Mods.").arg("map", &map).en()) };
        if maps::find(&g, &map).is_some() {
            return ok(json!({"ok": true, "job": "", "map": map, "size": m.bsp}));
        }
        match maps::fetch(&g, m) {
            job if job.is_empty() => err(crate::i18n::Msg::new("career.mapNotStarted", "Couldn't start downloading {{map}}. Try again in a moment.").arg("map", &map).en()),
            job => ok(json!({"ok": true, "job": job, "map": map, "size": m.bsp})),
        }
    })
    .await
}

/// Plays a night whose map can't be had on the stock map closest to it (maps.rs `instead`); the
/// night keeps the map it was on (map_was) so its pages say so
async fn api_map_instead(State(st): State<Shared>, UrlPath(id): UrlPath<String>, headers: HeaderMap, Json(req): Json<MapReq>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    blocking(move || {
        let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut c = match load_open(&id) {
            Ok(c) => c,
            Err(e) => return err(e),
        };
        let g = match game_for(&st, &c) {
            Ok(g) => g,
            Err(e) => return err(e),
        };
        let game = c.game.clone();
        let Some(n) = c.night_mut(&req.night).filter(|n| n.state == "next" || n.state == "stopped") else {
            return err(crate::i18n::Msg::new("career.noSuchNight", "That night isn't in the career.").en());
        };
        if maps::find(&g, &n.map).is_some() {
            return err(crate::i18n::Msg::new("career.mapThere", "{{map}} is on this computer now: play tonight on it.").arg("map", &n.map).en());
        }
        let instead = maps::instead(&game, &n.map);
        let was = std::mem::replace(&mut n.map, instead);
        n.extra.insert("map_was".into(), json!(was));
        let (night, map) = (n.id.clone(), n.map.clone());
        save::journal(&save::dir(&c.id), json!({"at": now(), "what": "map_instead", "night": night, "was": was, "map": map}));
        c.played = now();
        match save::save_to(&save::dir(&c.id), &c) {
            Ok(()) => ok(view(&c, None)),
            Err(e) => err(e),
        }
    })
    .await
}

/// The next night, checked and set up for a start: the Locker room answered, nothing else
/// being played, and how it's played; a stopped night goes on (resume) or starts over
/// One of your nights from the quick model (Match simulation Quick): your five with the bench in
/// your place against theirs, seeded by the career and the night
fn quick_night(c: &Career, n: &Night) -> Outcome {
    // (you aren't in it: the bench takes your place)
    let n = &Night { how: "quick".into(), ..n.clone() };
    let [home, away] = night::lineup(c, n);
    let (home, away) = (kick::fired_up(c, n, &home), kick::fired_up(c, n, &away));
    let (home, away): (Vec<&Player>, Vec<&Player>) = (home.iter().collect(), away.iter().collect());
    let seed = format!("{}/{}/{}", c.id, n.id, n.starts).bytes().fold(1469598103934665603u64, |h, b| (h ^ b as u64).wrapping_mul(1099511628211));
    let mut o = match (n.so_far.as_ref(), night::resume_point(n)) {
        // a stopped night goes on from where it stopped
        (Some(before), Some((_, _, r, side))) => {
            let rest = quick::go_on(&home, &away, n.maxrounds, n.overtime, n.playall, seed, &before.log[..r as usize], side);
            night::merge(before, &rest, r)
        }
        _ if n.playall => quick::play_all(&home, &away, n.maxrounds, seed),
        _ => quick::play(&home, &away, n.maxrounds, n.overtime, seed),
    };
    o.map = n.map.clone();
    o.how = "quick".into();
    o
}

#[derive(Deserialize)]
struct RecordingsReq {
    keep: u32,
    cap_mb: u64,
    /// only say how many recordings these settings would delete now ({mine, league}), nothing changed
    #[serde(default)]
    dry: bool,
}

/// How much of the career's recordings are kept (recordings.rs); trims at once (`dry`: only counts
/// what would go, for the page to ask first: K-17)
async fn api_recordings(UrlPath(id): UrlPath<String>, headers: HeaderMap, Json(req): Json<RecordingsReq>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    blocking(move || {
        let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut c = match load_open(&id) {
            Ok(c) => c,
            Err(e) => return err(e),
        };
        if req.dry {
            let (mine, league) = recordings::would_trim(&c, &crate::localdata::dir("tools/recordings"), req.keep, req.cap_mb);
            return ok(json!({"ok": true, "mine": mine, "league": league}));
        }
        recordings::set(&mut c, req.keep, req.cap_mb);
        let gone = recordings::trim(&mut c, &crate::localdata::dir("tools/recordings"));
        save::journal(&save::dir(&c.id), json!({"at": now(), "what": "recordings", "keep": req.keep, "cap_mb": req.cap_mb, "trimmed": gone.len()}));
        match save::save_to(&save::dir(&c.id), &c) {
            Ok(()) => ok(view(&c, None)),
            Err(e) => err(e),
        }
    })
    .await
}

#[derive(Deserialize)]
struct MoneyReq {
    /// "server" or "vent"
    what: String,
    on: bool,
}

/// Keep or drop the clan's server or Vent (money.rs)
async fn api_money(UrlPath(id): UrlPath<String>, headers: HeaderMap, Json(req): Json<MoneyReq>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    if req.what != "server" && req.what != "vent" {
        return err(crate::i18n::Msg::new("career.badMoney", "That isn't something the fund pays for.").en());
    }
    blocking(move || {
        let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut c = match load_open(&id) {
            Ok(c) => c,
            Err(e) => return err(e),
        };
        money::set_wants(&mut c, &req.what, req.on);
        save::journal(&save::dir(&c.id), json!({"at": now(), "what": "money", "item": req.what, "on": req.on}));
        match save::save_to(&save::dir(&c.id), &c) {
            Ok(()) => ok(view(&c, None)),
            Err(e) => err(e),
        }
    })
    .await
}

#[derive(Deserialize)]
struct WorldsReq {
    /// "go", "stay" (home) or "strike" (a map in your series' veto)
    what: String,
    #[serde(default)]
    map: String,
}

/// The World Cyber Gathering (worlds.rs): go (the fund pays the trip) or stay home, and the map veto
async fn api_worlds(UrlPath(id): UrlPath<String>, headers: HeaderMap, Json(req): Json<WorldsReq>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    blocking(move || {
        let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut c = match load_open(&id) {
            Ok(c) => c,
            Err(e) => return err(e),
        };
        let game = c.game.clone();
        let r = match req.what.as_str() {
            "go" => worlds::go(&mut c, &|m| map_for(&game, m)),
            // (since regions: the next of your region goes in your place, and the LAN is played without you)
            "stay" if worlds::qualified(&c) && regions::get(&c).is_some() => regions::stay_home(&mut c),
            "stay" if worlds::qualified(&c) => {
                c.extra.insert("worlds".into(), json!({"stayed": true}));
                Ok(())
            }
            "strike" => worlds::strike(&mut c, &req.map, &|m| map_for(&game, m)),
            _ => Err(crate::i18n::Msg::new("career.badWorlds", "That isn't something the LAN can do.").en()),
        };
        if let Err(e) = r {
            return err(e);
        }
        save::journal(&save::dir(&c.id), json!({"at": now(), "what": "worlds", "do": req.what, "map": req.map}));
        match save::save_to(&save::dir(&c.id), &c) {
            Ok(()) => ok(view(&c, None)),
            Err(e) => err(e),
        }
    })
    .await
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct RegionsReq {
    /// "settle": every regional cup and World Cyber Gathering game still waiting played by the quick model
    /// now ("Don't wait"); your own games are never settled
    #[serde(rename = "do")]
    what: String,
}

/// The regions (regions.rs): every region's league and the clans of it you know, this season's
/// cups, the World Cyber Gathering's field and games, the world's history
async fn api_regions(UrlPath(id): UrlPath<String>, headers: HeaderMap) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    blocking(move || match load(&id) {
        Ok(c) => ok(regions::view(&c)),
        Err(e) => err(e),
    })
    .await
}

/// "Don't wait": the world's games still waiting (the hidden server's queue among them) settled
/// from the report, so the World Cyber Gathering's field is set now
async fn api_regions_do(UrlPath(id): UrlPath<String>, headers: HeaderMap, Json(req): Json<RegionsReq>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    if req.what != "settle" {
        return err(crate::i18n::Msg::new("career.badRegions", "That isn't something the regions do.").en());
    }
    blocking(move || {
        let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut c = match load_open(&id) {
            Ok(c) => c,
            Err(e) => return err(e),
        };
        // (the one on the hidden server now stops first: it's settled with the rest)
        if c.league.as_ref().and_then(|s| s.running.as_ref()).is_some_and(|r| !matches!(regions::at(r.0), regions::At::League(_))) {
            yield_league(&mut c);
        }
        let n = regions::settle_all(&mut c);
        season::advance(&mut c);
        save::journal(&save::dir(&c.id), json!({"at": now(), "what": "worldSettled", "games": n}));
        match save::save_to(&save::dir(&c.id), &c) {
            Ok(()) => ok(view(&c, None)),
            Err(e) => err(e),
        }
    })
    .await
}

/// The whole career as one file (save.rs export)
async fn api_export(UrlPath(id): UrlPath<String>, headers: HeaderMap) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    blocking(move || match load(&id) {
        Ok(c) if consequences::hardcore(&c) && consequences::dead(&c).is_none() => err(crate::i18n::Msg::new("career.noHardcoreExport", "A Hardcore career has no copies. Move it to another computer with a transfer file instead.").en()),
        Ok(c) => ok(save::export(&save::dir(&c.id), &c)),
        Err(e) => err(e),
    })
    .await
}

/// The recordings folder (recordings.rs): the career file's recordings come from and go to it
fn recs_dir() -> std::path::PathBuf {
    crate::localdata::dir("tools/recordings")
}

/// The career file's name for a career: its tag, season and year
fn bundle_name(c: &Career) -> String {
    let tag: String = c.clan.tag.chars().filter(|ch| ch.is_ascii_alphanumeric() || *ch == '_' || *ch == '-').collect();
    format!("{}-{}{}.lscareer", if tag.is_empty() { "career" } else { &tag }, c.season, c.year)
}

/// A career that may be exported (a living Hardcore one moves only with its transfer file)
fn exportable(id: &str) -> Result<Career, String> {
    let c = load(id)?;
    if consequences::hardcore(&c) && consequences::dead(&c).is_none() {
        return Err(crate::i18n::Msg::new("career.noHardcoreExport", "A Hardcore career has no copies. Move it to another computer with a transfer file instead.").en());
    }
    Ok(c)
}

/// How big the career file is, before it's made: the career and its recordings, scrapbook
/// pictures and the clan site's files (bundle.rs summary). A Hardcore career's too: its transfer
/// file is the same file.
async fn api_export_size(UrlPath(id): UrlPath<String>, headers: HeaderMap) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    blocking(move || match load(&id) {
        Ok(c) => {
            let dir = save::dir(&c.id);
            let len = serde_json::to_vec(&save::export(&dir, &c)).map(|v| v.len() as u64).unwrap_or(0);
            let mut v = bundle::summary(len, &bundle::parts(&c, &dir, &recs_dir()));
            v["ok"] = json!(true);
            ok(v)
        }
        Err(e) => err(e),
    })
    .await
}

/// POST: the career file, with everything, saved where the person picks through a file dialog on
/// the computer's screen (the app window only)
async fn api_export_save(State(st): State<Shared>, UrlPath(id): UrlPath<String>, headers: HeaderMap, on: Option<axum::Extension<crate::server::OnComputer>>) -> Reply {
    use tauri_plugin_dialog::DialogExt;
    if !from_panel(&headers) || on.is_none() {
        return forbidden();
    }
    let Some(app) = st.app.get().cloned() else { return err("The app window isn't ready.") };
    blocking(move || {
        let c = match exportable(&id) {
            Ok(c) => c,
            Err(e) => return err(e),
        };
        let Some(path) = app.dialog().file().set_title("Save the career").set_file_name(bundle_name(&c)).add_filter("Loner-Strike career", &["lscareer"]).blocking_save_file() else { return ok(json!({"cancelled": true})) };
        let path = match path.into_path() {
            Ok(p) => p,
            Err(e) => return err(e.to_string()),
        };
        let dir = save::dir(&c.id);
        match bundle::write(&path, &save::export(&dir, &c), &bundle::parts(&c, &dir, &recs_dir())) {
            Ok(size) => ok(json!({"ok": true, "file": path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(), "size": size})),
            Err(e) => err(e),
        }
    })
    .await
}

/// The career file the phone page downloads in parts, made in the career's folder
fn phone_export(dir: &std::path::Path) -> std::path::PathBuf {
    dir.join("export.lscareer")
}

/// POST: makes the career file for a phone or tablet to download (GET /export/part/:n), in the
/// career's folder until its last part has gone
async fn api_export_make(UrlPath(id): UrlPath<String>, headers: HeaderMap) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    blocking(move || {
        let c = match exportable(&id) {
            Ok(c) => c,
            Err(e) => return err(e),
        };
        let dir = save::dir(&c.id);
        match bundle::write(&phone_export(&dir), &save::export(&dir, &c), &bundle::parts(&c, &dir, &recs_dir())) {
            Ok(size) => ok(json!({"ok": true, "name": bundle_name(&c), "size": size, "part": bundle::PART})),
            Err(e) => err(e),
        }
    })
    .await
}

/// One part of a big file as bytes, its whole size in X-Total-Size
fn part_reply(path: std::path::PathBuf, n: u64, last_removes: bool) -> axum::response::Response {
    use axum::response::IntoResponse;
    match bundle::part_of(&path, n) {
        Ok((data, size)) => {
            if last_removes && (n + 1).saturating_mul(bundle::PART) >= size {
                let _ = std::fs::remove_file(&path);
            }
            (StatusCode::OK, [(axum::http::header::CONTENT_TYPE, "application/octet-stream".to_string()), (axum::http::header::CACHE_CONTROL, "no-store".to_string()), (axum::http::HeaderName::from_static("x-total-size"), size.to_string())], data).into_response()
        }
        Err(_) => (StatusCode::NOT_FOUND, "not found").into_response(),
    }
}

/// GET: part n of the career file /export/make made (the last one takes it away)
async fn api_export_part(UrlPath((id, n)): UrlPath<(String, u64)>, headers: HeaderMap) -> axum::response::Response {
    use axum::response::IntoResponse;
    if !from_panel(&headers) || !save::valid_id(&id) {
        return (StatusCode::FORBIDDEN, "forbidden").into_response();
    }
    blocking(move || part_reply(phone_export(&save::dir(&id)), n, true)).await
}

/// GET: part n of a moved career's transfer file (the phone page's download)
async fn api_transfer_part(UrlPath((id, n)): UrlPath<(String, u64)>, headers: HeaderMap) -> axum::response::Response {
    use axum::response::IntoResponse;
    if !from_panel(&headers) {
        return (StatusCode::FORBIDDEN, "forbidden").into_response();
    }
    blocking(move || match kept_transfer(&id) {
        Ok((path, _)) => part_reply(path, n, false),
        Err(_) => (StatusCode::NOT_FOUND, "not found").into_response(),
    })
    .await
}

/// POST: a career file into this app, its bytes as the body (the page's file picker): the career
/// with everything that came with it (bundle.rs), or a file from before (JSON text). Taken in to a
/// file as it comes, never more than bundle::BUNDLE_MAX.
async fn api_import_file(headers: HeaderMap, body: axum::body::Body) -> Reply {
    use axum::body::HttpBody;
    use std::io::Write;
    if !from_panel(&headers) {
        return forbidden();
    }
    let root = save::root();
    let _ = std::fs::create_dir_all(&root);
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let tmp = root.join(format!(".import-{stamp}.part"));
    let mut f = match std::fs::File::create(&tmp) {
        Ok(f) => f,
        Err(e) => return err(e.to_string()),
    };
    let mut body = body;
    let mut got: u64 = 0;
    loop {
        let Some(frame) = std::future::poll_fn(|cx| std::pin::Pin::new(&mut body).poll_frame(cx)).await else { break };
        let Ok(frame) = frame else {
            let _ = std::fs::remove_file(&tmp);
            return err(crate::i18n::Msg::new("career.importCut", "The career file didn't arrive whole. Try again.").en());
        };
        if let Ok(data) = frame.into_data() {
            got += data.len() as u64;
            if got > bundle::BUNDLE_MAX || f.write_all(&data).is_err() {
                drop(f);
                let _ = std::fs::remove_file(&tmp);
                return err(if got > bundle::BUNDLE_MAX { save::too_big() } else { crate::i18n::Msg::new("career.importDisk", "Couldn't take the career file in: is the disk full?").en() });
            }
        }
    }
    drop(f);
    blocking(move || {
        let r = import_bundle(&save::root(), &tmp, &recs_dir());
        let _ = std::fs::remove_file(&tmp);
        match r {
            Ok(c) => ok(view(&c, None)),
            Err(e) => err(e),
        }
    })
    .await
}

/// A career file (bundle.rs, or the JSON text of one from before) into `root` under a new id:
/// its files first, a Hardcore transfer accepted last, so a file that fails to unpack never uses
/// up its transfer; anything that fails leaves nothing behind
fn import_bundle(root: &std::path::Path, path: &std::path::Path, recs: &std::path::Path) -> Result<Career, String> {
    let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let text = bundle::read_career(path)?;
    let id = fresh_id(root);
    let (mut c, journal) = save::import(&text, &id)?;
    let file: Value = serde_json::from_str(text.trim_start_matches('\u{feff}')).unwrap_or_default();
    let dir = root.join(&id);
    let mut written = if bundle::is_zip(path) { bundle::unpack(path, &c, &dir, recs)? } else { vec![] };
    // (the people's photos the file carries, each made again from its bytes: a zip career file, the
    // plain JSON text of one from before, and a Hardcore transfer all come in here; STAB-C1)
    written.extend(persona::import_photos(&dir, &mut c, &file["photos"]));
    let undo = |w: &[std::path::PathBuf]| {
        for f in w {
            let _ = std::fs::remove_file(f);
        }
        let _ = std::fs::remove_dir_all(&dir);
    };
    let tid = match consequences::accept_import(root, &mut c, &file) {
        Ok(t) => t,
        Err(e) => {
            undo(&written);
            return Err(e);
        }
    };
    if let Err(e) = save::save_to(&dir, &c) {
        undo(&written);
        return Err(e);
    }
    // (the transfer file used only once the career is safely here: STAB-C7)
    if let Err(e) = consequences::import_done(root, tid.as_deref()) {
        undo(&written);
        return Err(e);
    }
    for j in journal {
        save::journal(&dir, j);
    }
    save::journal(&dir, json!({"at": now(), "what": "imported", "files": written.len()}));
    Ok(c)
}

/// The import route's body limit: a career file up to save::IMPORT_MAX as a JSON string (its
/// quotes and backslashes escaped), well past axum's 2 MB default (R-003)
const IMPORT_BODY: usize = save::IMPORT_MAX * 5 / 2;

#[derive(Deserialize)]
struct ImportCareerReq {
    text: String,
}

/// A career file into this app, under a new id (its game must be the one you're playing to play it)
async fn api_import_career(headers: HeaderMap, Json(req): Json<ImportCareerReq>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    blocking(move || {
        let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let id = fresh_id(&save::root());
        let (mut c, journal) = match save::import(&req.text, &id) {
            Ok(v) => v,
            Err(e) => return err(e),
        };
        // (Hardcore: only from its transfer file, once on this computer)
        let file: Value = serde_json::from_str(req.text.trim_start_matches('\u{feff}')).unwrap_or_default();
        let tid = match consequences::accept_import(&save::root(), &mut c, &file) {
            Ok(t) => t,
            Err(e) => return err(e),
        };
        let dir = save::dir(&id);
        // (the people's photos the file carries: each made again from its bytes)
        persona::import_photos(&dir, &mut c, &file["photos"]);
        if let Err(e) = save::save_to(&dir, &c) {
            let _ = std::fs::remove_dir_all(&dir);
            return err(e);
        }
        // (the transfer file used only once the career is safely here: STAB-C7)
        if let Err(e) = consequences::import_done(&save::root(), tid.as_deref()) {
            let _ = std::fs::remove_dir_all(&dir);
            return err(e);
        }
        for j in journal {
            save::journal(&dir, j);
        }
        save::journal(&dir, json!({"at": now(), "what": "imported"}));
        ok(view(&c, None))
    })
    .await
}

/// The career's stats (statsexport.rs): every table as JSON, with what each column is
async fn api_stats(UrlPath(id): UrlPath<String>, headers: HeaderMap) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    blocking(move || match load(&id) {
        Ok(mut c) => {
            // (the past seasons' matches: stats.json, archive.rs)
            archive::with_stats(&save::dir(&id), &mut c);
            let t = statsexport::tables(&c);
            ok(statsexport::json_all(&c, &t))
        }
        Err(e) => err(e),
    })
    .await
}

#[derive(Deserialize)]
struct StatsExportReq {
    /// "csv" (a folder of spreadsheet files) or "json" (one file)
    format: String,
}

/// Saves the stats where the person picks: CSV files in a new folder inside the folder picked,
/// or one JSON file. The dialog opens on the computer's screen, so only the app window asks for
/// it, like every other dialog: never a signed-in phone (F7-02).
async fn api_stats_export(State(st): State<Shared>, UrlPath(id): UrlPath<String>, headers: HeaderMap, on: Option<axum::Extension<crate::server::OnComputer>>, Json(req): Json<StatsExportReq>) -> Reply {
    use tauri_plugin_dialog::DialogExt;
    if !from_panel(&headers) || on.is_none() {
        return forbidden();
    }
    let Some(app) = st.app.get().cloned() else { return err("The app window isn't ready.") };
    blocking(move || {
        let mut c = match load(&id) {
            Ok(c) => c,
            Err(e) => return err(e),
        };
        archive::with_stats(&save::dir(&id), &mut c);
        let stem = statsexport::file_stem(&c);
        match req.format.as_str() {
            "csv" => {
                let Some(dir) = app.dialog().file().set_title("Pick a folder for the stats files").blocking_pick_folder() else { return ok(json!({"cancelled": true})) };
                let dir = match dir.into_path() {
                    Ok(d) => d,
                    Err(e) => return err(e.to_string()),
                };
                match statsexport::write_csv_folder(&dir, &c) {
                    Ok(made) => ok(json!({"ok": true, "folder": made.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(), "path": made.display().to_string()})),
                    Err(e) => err(e),
                }
            }
            "json" => {
                let Some(path) = app.dialog().file().set_title("Save the stats").set_file_name(format!("{stem} - Career stats.json")).add_filter("JSON", &["json"]).blocking_save_file() else { return ok(json!({"cancelled": true})) };
                let path = match path.into_path() {
                    Ok(p) => p,
                    Err(e) => return err(e.to_string()),
                };
                let t = statsexport::tables(&c);
                let text = serde_json::to_string_pretty(&statsexport::json_all(&c, &t)).unwrap_or_default();
                match crate::sys::write_atomic(&path, text.as_bytes()) {
                    Ok(()) => ok(json!({"ok": true, "file": path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(), "path": path.display().to_string()})),
                    Err(e) => err(format!("Couldn't save the file: {e}")),
                }
            }
            f => err(format!("format is csv or json, not {f:?}.")),
        }
    })
    .await
}

/// Your clan as a .lsroster file (rosters.rs)
async fn api_roster(UrlPath(id): UrlPath<String>, headers: HeaderMap) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    blocking(move || match load(&id) {
        Ok(c) => ok(serde_json::to_value(rosters::roster_of(&c)).unwrap_or_default()),
        Err(e) => err(e),
    })
    .await
}

/// The plan trail tonight (Match night page): whether the night gets plans, and so the trail on
/// the ground to your part of them, with your clan's plans for each side; else why not ("tryout": a
/// 2v2 plays as bots do; "game": not this computer's game; or `NoPlans`'s). ?night= (default: the
/// next one).
async fn api_trail(State(st): State<Shared>, UrlPath(id): UrlPath<String>, headers: HeaderMap, axum::extract::Query(q): axum::extract::Query<ReportQuery>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    blocking(move || {
        let c = match load(&id) {
            Ok(c) => c,
            Err(e) => return err(e),
        };
        let n = if q.night.is_empty() { c.next_night().cloned() } else { c.night(&q.night).cloned() };
        let Some(n) = n else { return ok(json!({"ok": false, "why": "night"})) };
        ok(trail_tonight(game_for(&st, &c).ok().as_deref(), &c, &n))
    })
    .await
}

/// What the Match night page says of the plan trail for a night (api_trail)
fn trail_tonight(g: Option<&crate::game::Game>, c: &Career, n: &Night) -> Value {
    let no = |why: &str| json!({"ok": false, "why": why, "map": n.map});
    if n.kind == "tryout" {
        return no("tryout");
    }
    let Some(g) = g else { return no("game") };
    // (a game whose bot brain can't answer the trail: setup's brain from before it)
    if !brain_has_trail(g) {
        return no("brain");
    }
    if let Err(why) = plans_check(g, &n.map) {
        return no(why.key());
    }
    let styled = knows::styled(c, n);
    let files = match plan_files_why(g, styled.as_ref().unwrap_or(c), &n.map, &c.clan.id, &n.vs, &n.kind) {
        Ok(f) => f,
        Err(why) => return no(why.key()),
    };
    // (yours: the T plans of the first file, where your clan is on T; the CT plans of the second)
    let names = |file: &str, side: &str| -> Vec<String> {
        let text = files.iter().find(|(p, _)| p.ends_with(&format!(".{file}.lsp"))).map(|(_, t)| t.as_str()).unwrap_or("");
        let mut v: Vec<String> = Vec::new();
        for p in crate::tools::tactics::format::parse(text).map(|(t, _)| t.plans).unwrap_or_default() {
            if p.side == side && !v.contains(&p.name) {
                v.push(p.name);
            }
        }
        v
    };
    json!({"ok": true, "map": n.map, "t": names(playbook::FILE_A, "t"), "ct": names(playbook::FILE_B, "ct")})
}

#[derive(Deserialize)]
struct ImportReq {
    /// "candidates" or "rival"
    #[serde(rename = "as")]
    into: String,
    text: String,
}

/// A .lsplayer or .lsroster file into this career: as tryout candidates, or as a rival clan that
/// joins the league next season
async fn api_import(UrlPath(id): UrlPath<String>, headers: HeaderMap, Json(req): Json<ImportReq>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    blocking(move || {
        let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut c = match load_open(&id) {
            Ok(c) => c,
            Err(e) => return err(e),
        };
        let r = match rosters::parse(&req.text) {
            Ok(r) => r,
            Err(e) => return err(e),
        };
        let done = match req.into.as_str() {
            "candidates" => rosters::as_candidates(&mut c, &r).map(|n| json!({"candidates": n})),
            "rival" => rosters::as_rival(&mut c, &r).map(|id| json!({"rival": id})),
            _ => Err(crate::i18n::Msg::new("career.badImport", "That isn't a way to bring a roster in.").en()),
        };
        let done = match done {
            Ok(d) => d,
            Err(e) => return err(e),
        };
        people::assign_genders(&mut c);
        save::journal(&save::dir(&c.id), json!({"at": now(), "what": "import", "as": req.into, "done": done}));
        match save::save_to(&save::dir(&c.id), &c) {
            Ok(()) => {
                let mut v = view(&c, None);
                v["imported"] = done;
                ok(v)
            }
            Err(e) => err(e),
        }
    })
    .await
}

#[derive(Deserialize)]
struct SayReq {
    /// the channel ("#clan", "#find-a-scrim"...), or a person's id: a private message (a query)
    chan: String,
    /// who it's said to, for a caller that doesn't write it in the line (irc.rs: in a channel it's
    /// written into the line as "Nick: ...", so who it goes to is always in the line); the page
    /// leaves it empty. A query is its person's; an event's answer goes to the event's person
    #[serde(default)]
    to: String,
    /// as typed: IRC addressing ("@nick", "nick: ...", a name anywhere) and /me, /msg nick text,
    /// /query nick [text], /close
    text: String,
    /// an event you're answering (its index), with its choices as the page showed them
    event: Option<usize>,
    #[serde(default)]
    labels: Vec<String>,
    /// the last lines here and what they remember, as the page shows them (for the prompt)
    #[serde(default)]
    history: Vec<String>,
    #[serde(default)]
    memories: Vec<String>,
}

/// Typing in the Locker room (talk.rs, irc.rs): your line, at once; an event's answer counts as its
/// nearest written choice (whose written reply comes with it), unless the line is said to someone
/// else. Who answers is in `replies` (irc.rs repliers: the ones the line names, else whoever fits
/// it; a query's person): the page asks /reply for each in turn, showing them typing; the model may
/// need a while, and the career isn't held meanwhile. `chan`: where the line went (/msg, /query
/// open a query); `unknown` / `absent`: an @nick nobody goes by, someone not in the channel.
async fn api_say(UrlPath(id): UrlPath<String>, headers: HeaderMap, Json(req): Json<SayReq>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    if req.text.trim().is_empty() {
        return err(crate::i18n::Msg::new("career.typeSomething", "Type something first.").en());
    }
    blocking(move || {
        let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut c = match load_open(&id) {
            Ok(c) => c,
            Err(e) => return err(e),
        };
        // the IRC commands: /me, /msg, /query, /close (the page's own /help and /whois never come here)
        let mut chan = req.chan.clone();
        let mut me = false;
        let mut text = match irc::command(&req.text) {
            irc::Cmd::Say(t) => t,
            irc::Cmd::Me(t) => {
                me = true;
                t
            }
            irc::Cmd::Msg(nick, t) | irc::Cmd::Query(nick, t) => {
                if nick.is_empty() {
                    return err(crate::i18n::Msg::new("career.ircParams", "{{cmd}}: not enough parameters").arg("cmd", req.text.split_whitespace().next().unwrap_or("/msg")).en());
                }
                let Some(who) = irc::nick_of(&c, &nick) else {
                    return err(crate::i18n::Msg::new("career.noSuchNick", "{{nick}}: No such nick/channel").arg("nick", &nick).en());
                };
                irc::open_query(&mut c, &who);
                chan = who;
                if let Some(a) = t.strip_prefix("/me ") {
                    me = true;
                    a.to_string()
                } else {
                    t
                }
            }
            irc::Cmd::Close => {
                if !irc::is_query(&chan) {
                    return err(crate::i18n::Msg::new("career.cantClose", "{{chan}} stays open: only a private message window closes.").arg("chan", &chan).en());
                }
                irc::close_query(&mut c, &chan);
                save::journal(&save::dir(&c.id), json!({"at": now(), "what": "close", "chan": chan}));
                return match save::save_to(&save::dir(&c.id), &c) {
                    Ok(()) => {
                        let mut v = view(&c, None);
                        v["chan"] = json!("#clan");
                        v["replies"] = json!([]);
                        ok(v)
                    }
                    Err(e) => err(e),
                };
            }
            irc::Cmd::Unknown(cmd) => return err(crate::i18n::Msg::new("career.unknownCommand", "{{cmd}} Unknown command").arg("cmd", cmd.to_uppercase()).en()),
        };
        // (/query nick with no text: the window opens, nothing is said)
        if text.trim().is_empty() {
            if chan == req.chan {
                return err(crate::i18n::Msg::new("career.typeSomething", "Type something first.").en());
            }
            return match save::save_to(&save::dir(&c.id), &c) {
                Ok(()) => {
                    let mut v = view(&c, None);
                    v["chan"] = json!(chan);
                    v["replies"] = json!([]);
                    ok(v)
                }
                Err(e) => err(e),
            };
        }
        // a query stays open while you talk in it (and opens again if it was closed)
        if irc::is_query(&chan) {
            if c.player(&chan).is_none() {
                return err(crate::i18n::Msg::new("career.noSuchPerson", "They aren't in this career anymore.").en());
            }
            irc::open_query(&mut c, &chan);
        }
        // a caller's `to` in a channel goes into the line, IRC style, when the line doesn't name them
        let ev_who = c.events.get(req.event.unwrap_or(usize::MAX)).map(|e| e.who.clone());
        if !irc::is_query(&chan) && !req.to.is_empty() && ev_who.as_deref() != Some(req.to.as_str()) && !me {
            if let Some(p) = c.player(&req.to) {
                if !irc::read(&c, &chan, &talk::line_text(&text)).all().contains(&p.id) {
                    text = format!("{}: {text}", p.name);
                }
            }
        }
        let line = talk::line_text(&text);
        let said = irc::read(&c, &chan, &line);
        // an event's answer, unless the line is said to someone else ("@Vex lol" while Mara waits)
        let event = req.event.filter(|_| chan == req.chan && !me).filter(|_| said.to.is_empty() || ev_who.as_ref().is_some_and(|w| said.to.contains(w)));
        let night = c.events.get(event.unwrap_or(usize::MAX)).map(|e| e.night.clone()).unwrap_or_default();
        // (a line that came out empty, only control characters, isn't said and gets no reply)
        if !talk::say_with(&mut c, &chan, "you", &line, &night, me, irc::args_of(&said)) {
            return err(crate::i18n::Msg::new("career.typeSomething", "Type something first.").en());
        }
        let mut counted = None;
        if let Some(i) = event {
            let Some(e) = c.events.get(i).cloned() else { return err(crate::i18n::Msg::new("career.noSuchEvent", "That message isn't there anymore.").en()) };
            let (labels, feels) = talk::choices_of(&e.id, &req.labels);
            let choice = talk::classify(&line, &labels, &feels);
            if let Err(x) = story::answer(&mut c, i, choice) {
                return err(x);
            }
            counted = Some(choice);
        }
        // who answers (talk always gets an answer; an event's answer has its written reply, and the
        // model's words after it when AI Conversation is on; others it names answer too)
        let replies: Vec<String> = match (event, ev_who.as_ref()) {
            (Some(_), Some(w)) => {
                let mut v: Vec<String> = if crate::smartchat::ready_for_talk() { vec![w.clone()] } else { vec![] };
                v.extend(said.all().into_iter().filter(|x| x != w && c.player(x).is_some_and(|p| !coop::is_human(p))));
                v.truncate(irc::MAX_REPLIES);
                v
            }
            _ => irc::repliers(&c, &chan, &line, &said),
        };
        // (a promise, a plan, an ask, an argument...: each one it's said to remembers it in the game,
        // lockermem.rs; the local model reads a line the rules can't place, when it's up. Their reply
        // comes from /reply: that one settles an ask they turn down and a joke they laugh at, after_reply)
        let up = crate::smartchat::ready_for_talk();
        let ask = |p: &str| crate::smartchat::complete_now(p, 16);
        let model: Option<&dyn Fn(&str) -> Option<String>> = if up { Some(&ask) } else { None };
        // (who it's said to: the query's person, the event's, the ones it names; a line to nobody in
        // #clan, whoever answers it first. A post in another channel isn't said to anyone's face)
        let mut about: Vec<String> = said.all();
        if irc::is_query(&chan) {
            about = vec![chan.clone()];
        } else if let (Some(_), Some(w)) = (event, ev_who.as_ref()) {
            if !about.contains(w) {
                about.insert(0, w.clone());
            }
        } else if about.is_empty() && chan == "#clan" {
            about = replies.iter().take(1).cloned().collect();
        }
        let spoken = irc::spoken(&if me { format!("/me {line}") } else { line.clone() });
        let about: Vec<String> = about.into_iter().filter(|w| c.player(w).is_some_and(|p| !coop::is_human(p))).take(irc::MAX_REPLIES).collect();
        let mut remembered = 0;
        let mut remembered_by: Vec<String> = Vec::new();
        for who in &about {
            let n = lockermem::from_typed(&mut c, who, "you", &spoken, None, model).len();
            if n > 0 {
                remembered += n;
                remembered_by.push(who.clone());
            }
        }
        save::journal(&save::dir(&c.id), json!({"at": now(), "what": "say", "chan": chan, "event": event, "counted": counted, "to": said.all(), "replies": replies, "remembered": remembered}));
        match save::save_to(&save::dir(&c.id), &c) {
            Ok(()) => {
                let mut v = view(&c, None);
                v["counted"] = json!(counted);
                v["reply"] = json!(!replies.is_empty());
                v["replies"] = json!(replies);
                v["chan"] = json!(chan);
                v["unknown"] = json!(said.unknown);
                v["absent"] = json!(said.absent);
                v["remembered"] = json!(remembered);
                v["rememberedBy"] = json!(remembered_by);
                ok(v)
            }
            Err(e) => err(e),
        }
    })
    .await
}

#[derive(Deserialize)]
struct QueryReq {
    /// open | close
    #[serde(rename = "do")]
    what: String,
    /// the person's id
    who: String,
}

/// A query window (irc.rs): open one with someone (double-click their nick, "Query", /query), or
/// close it (×, /close; a new line from them opens it again). Kept in the career
async fn api_query(UrlPath(id): UrlPath<String>, headers: HeaderMap, Json(req): Json<QueryReq>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    blocking(move || {
        let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut c = match load_open(&id) {
            Ok(c) => c,
            Err(e) => return err(e),
        };
        if c.player(&req.who).is_none() {
            return err(crate::i18n::Msg::new("career.noSuchPerson", "They aren't in this career anymore.").en());
        }
        match req.what.as_str() {
            "open" => irc::open_query(&mut c, &req.who),
            "close" => irc::close_query(&mut c, &req.who),
            _ => return err(crate::i18n::Msg::new("career.badQuery", "Open or close.").en()),
        }
        save::journal(&save::dir(&c.id), json!({"at": now(), "what": "query", "do": req.what, "who": req.who}));
        match save::save_to(&save::dir(&c.id), &c) {
            Ok(()) => {
                let mut v = view(&c, None);
                v["queries"] = json!(irc::queries(&c));
                ok(v)
            }
            Err(e) => err(e),
        }
    })
    .await
}

/// How long a Locker room reply waits for the model to finish starting (it's started on opening
/// the Locker room; loading takes a few seconds, longer on a busy or slow computer)
const TALK_WAIT: std::time::Duration = std::time::Duration::from_secs(40);

#[derive(Deserialize)]
struct TalkReplyReq {
    chan: String,
    to: String,
    /// what you said
    text: String,
    /// the event you answered (its written reply is in already: no written one more)
    #[serde(default)]
    event: Option<usize>,
    #[serde(default)]
    history: Vec<String>,
    #[serde(default)]
    memories: Vec<String>,
}

/// Their reply to what you said (after /say): the model's own words when AI Conversation is on
/// (waited for while it starts: the page shows them typing), else, or when it can't answer, a
/// written line in character (talk.rs `written`; why the model didn't goes in the app's log).
/// {how: "ai" | "written" | "none"} ("none": an event's answer, whose written reply is there)
async fn api_talk_reply(UrlPath(id): UrlPath<String>, headers: HeaderMap, Json(req): Json<TalkReplyReq>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    blocking(move || {
        // what to ask, from the career as it is now (not held while the model writes)
        let (ask, night, support) = {
            let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
            let c = match load_open(&id) {
                Ok(c) => c,
                Err(e) => return err(e),
            };
            if c.player(&req.to).is_none() {
                return err(crate::i18n::Msg::new("career.noSuchPerson", "They aren't in this career anymore.").en());
            }
            let night = c.events.get(req.event.unwrap_or(usize::MAX)).map(|e| e.night.clone()).unwrap_or_default();
            // (v8b: a line that sounds really down gets the written support line, AI Conversation on or off; the model isn't asked)
            let support = crate::smartchat::support_for(&irc::spoken(&req.text), &req.history, false, &crate::smartchat::reply::app_lang(), c.messages.len());
            let ask = (support.is_none() && crate::smartchat::ready_for_talk()).then(|| talk::request_in(&c, &req.to, "you", &req.chan, &req.text, &req.history, &req.memories, talk::rude_now())).flatten();
            (ask, night, support)
        };
        let ai = match (&support, &ask) {
            (Some(t), _) => Ok(t.clone()),
            (None, Some(r)) => crate::smartchat::talk_reply(r, TALK_WAIT),
            (None, None) => Err(String::new()),
        };
        // (a line written on purpose - a bot under 18, someone down - isn't an error; nothing about why goes in the log)
        if let (Err(why), true) = (&ai, ask.is_some()) {
            if !crate::smartchat::refused_on_purpose(why) {
                crate::diagnostics::log_error("career locker room", &format!("AI Conversation gave no reply, so a written one was used: {why}"));
            }
        }
        let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut c = match load_open(&id) {
            Ok(c) => c,
            Err(e) => return err(e),
        };
        // (a reply to your line that named them is to you: the nick highlight, irc.rs; in a query
        // every line is)
        let mut to_you = serde_json::Map::new();
        if !irc::is_query(&req.chan) && irc::named_by_you(&c, &req.chan, &req.to) {
            to_you.insert("to".into(), json!(["you"]));
        }
        let how = match ai {
            Ok(text) if support.is_some() => {
                let _ = talk::say_with(&mut c, &req.chan, &req.to, &text, &night, false, to_you);
                "support"
            }
            Ok(text) => {
                let text = talk::own_words(&c, &req.to, &text);
                let _ = talk::say_with(&mut c, &req.chan, &req.to, &text, &night, false, to_you);
                lockermem::after_reply(&mut c, &req.to, "you", &irc::spoken(&req.text), &text);
                "ai"
            }
            Err(_) if req.event.is_some_and(|i| c.events.get(i).is_some_and(|e| e.who == req.to)) => "none",
            Err(_) => {
                talk::written_with(&mut c, &req.chan, &req.to, &req.text, &night, serde_json::Value::Object(to_you));
                "written"
            }
        };
        // (the journal can be exported: a support line is journaled as any written one)
        save::journal(&save::dir(&c.id), json!({"at": now(), "what": "reply", "chan": req.chan, "how": if how == "support" { "written" } else { how }}));
        match save::save_to(&save::dir(&c.id), &c) {
            Ok(()) => {
                let mut v = view(&c, None);
                v["how"] = json!(how);
                ok(v)
            }
            Err(e) => err(e),
        }
    })
    .await
}

/// GET: a past season's Locker room (archive.rs): its messages and the questions answered in it,
/// for the pages that show the history (the Locker room, #pickup, #find-a-scrim)
async fn api_archive(UrlPath((id, season)): UrlPath<(String, String)>, headers: HeaderMap) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    blocking(move || {
        let c = match load(&id) {
            Ok(c) => c,
            Err(e) => return err(e),
        };
        match archive::read(&save::dir(&id), &c, &season) {
            Some(p) => ok(json!({"key": season, "season": p.season, "year": p.year, "earlier": p.earlier, "messages": p.messages, "events": p.events})),
            None => err(crate::i18n::Msg::new("career.noArchive", "That season's Locker room isn't on this computer.").en()),
        }
    })
    .await
}

/// The next season (ladder.rs): once this one's over
async fn api_next_season(State(st): State<Shared>, UrlPath(id): UrlPath<String>, headers: HeaderMap) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    blocking(move || {
        let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut c = match load_open(&id) {
            Ok(c) => c,
            Err(e) => return err(e),
        };
        let _ = &st;
        // 2007's end: the era's finale first (legacy, then continue or a new career)
        if era::finale_due(&c) && c.extra.get("continued").is_none() {
            return err(crate::i18n::Msg::new("career.finaleFirst", "That was the era's last season. See its finale in League first.").en());
        }
        // Hardcore: the clan may die here (last in Open twice, 5 unpaid match weeks and still broke, the roster walking out)
        match season_end_death(&mut c) {
            Ok(true) => {
                return match save::save_to(&save::dir(&c.id), &c) {
                    Ok(()) => ok(view(&c, None)),
                    Err(e) => err(e),
                }
            }
            Ok(false) => {}
            Err(e) => return err(e),
        }
        if let Err(e) = turn_season(&mut c) {
            return err(e);
        }
        match save::save_to(&save::dir(&c.id), &c) {
            Ok(()) => ok(view(&c, None)),
            Err(e) => err(e),
        }
    })
    .await
}

/// Hardcore, as the season turns: the clan dies here when it has earned it (last in Open twice, 5
/// unpaid match weeks of the season and still broke, the roster walking out), into the Hall of Fame. Whether it died (the caller saves it);
/// an error when the season can't turn yet. Both ways on: Next season and the era finale's Continue (HC-2)
fn season_end_death(c: &mut Career) -> Result<bool, String> {
    let Some(how) = consequences::death(c, &people::wants_out(c)) else { return Ok(false) };
    if let Some(s) = c.league.as_ref() {
        if !s.ended.is_empty() {
            if let Some(why) = worlds::holds_season(c) {
                return Err(why);
            }
        }
    }
    if c.league.as_ref().is_some_and(|s| s.ended.is_empty()) {
        return Err(crate::i18n::Msg::new("career.seasonOn", "The season isn't over yet.").en());
    }
    // (its match on the hidden server, a regional cup's or the LAN's, stops with it; L-05)
    yield_league(c);
    consequences::die(c, how, now());
    // (and into the Hall of Fame with the legacies)
    if let Some(mut d) = consequences::dead(c) {
        d["clan"] = json!(c.clan.name);
        d["tag"] = json!(c.clan.tag);
        d["career"] = json!(c.id);
        d["custom"] = json!(budget::custom_world(c));
        era::add_to_hall(&save::root(), &d);
    }
    save::journal(&save::dir(&c.id), json!({"at": now(), "what": "died", "how": how, "season": c.season, "year": c.year}));
    Ok(true)
}

/// The season turns: the ladder, then the off-season (those who want out leave; tryouts open when
/// the clan is short)
fn turn_season(c: &mut Career) -> Result<(), String> {
    let game = c.game.clone();
    // (a regional cup's or the World Cyber Gathering's game on the hidden server when the season can turn:
    // stopped, then settled from the report with the rest of the world's season, regions.rs
    // close_season)
    let world_running = c.league.as_ref().is_some_and(|s| !s.ended.is_empty() && s.running.as_ref().is_some_and(|r| !matches!(regions::at(r.0), regions::At::League(_))));
    if world_running && worlds::holds_season(c).is_none() {
        yield_league(c);
    }
    // (a clan you took over judges the season against what it expected: takeover.rs)
    let before = c.clone();
    takeover::judge(c);
    // (who wants out, judged on the season that ended: the new league's table is 0-0, and Hardcore's
    // "keeps losing" would no longer count, HC-1; api_next_season's death check reads the same)
    let going = people::wants_out(c);
    if let Err(e) = ladder::next_season(c, &|m| map_for(&game, m)) {
        *c = before;
        return Err(e);
    }
    takeover::set_goal(c);
    // (chemistry and calling experience: a season on, together.rs)
    together::season_turn(c);
    // (a new year: older, some retire, the maps change: era.rs)
    let retired = if c.season == "spring" { era::new_year(c) } else { vec![] };
    people::assign_genders(c);
    let gone = people::leave(c, &going);
    // (a clan that took in players you kicked lets its extras go: an older save's too, S-04)
    let others: Vec<String> = c.others.iter().map(|o| o.id.clone()).collect();
    for o in others {
        kick::trim(c, &o, "", "");
    }
    if !gone.is_empty() || tryouts::signed(c) < tryouts::need(c) {
        tryouts::reopen(c);
    }
    save::journal(&save::dir(&c.id), json!({"at": now(), "what": "nextSeason", "season": c.season, "year": c.year, "division": c.league.as_ref().map(|s| s.division.clone()), "left": gone, "retired": retired}));
    Ok(())
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct PracticeReq {
    /// "dryrun" or "spar"
    what: String,
    style: String,
    /// the plans to drill (knows.rs set_drill); none: the whole book
    #[serde(default)]
    drill: Vec<String>,
}

/// A practice night (knows.rs): a dry run, or a practice match against a style
async fn api_practice(UrlPath(id): UrlPath<String>, headers: HeaderMap, Json(req): Json<PracticeReq>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    blocking(move || {
        let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut c = match load_open(&id) {
            Ok(c) => c,
            Err(e) => return err(e),
        };
        let night = match knows::practice_night(&mut c, &req.what, &req.style) {
            Ok(n) => n,
            Err(e) => return err(e),
        };
        knows::set_drill(&mut c, &night, &req.drill);
        save::journal(&save::dir(&c.id), json!({"at": now(), "what": "practice", "night": night, "kind": req.what, "style": req.style, "drill": req.drill}));
        match save::save_to(&save::dir(&c.id), &c) {
            Ok(()) => ok(view(&c, None)),
            Err(e) => err(e),
        }
    })
    .await
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct WhyReq {
    night: String,
    /// 0 the night's first
    round: usize,
}

/// "Why did we lose round 14?" (coach.rs why): the reasons from what happened, and with AI
/// Conversation on, the coach saying it in his own words
async fn api_why(UrlPath(id): UrlPath<String>, headers: HeaderMap, Json(req): Json<WhyReq>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    blocking(move || {
        let c = match load(&id) {
            Ok(c) => c,
            Err(e) => return err(e),
        };
        let Some(n) = c.night(&req.night).cloned() else { return err(crate::i18n::Msg::new("career.noSuchNight", "That night isn't in the career.").en()) };
        let Some(o) = n.result.as_ref() else { return err(crate::i18n::Msg::new("career.noSuchNight", "That night isn't in the career.").en()) };
        let reasons = coach::why(o, req.round, &ours(&c, &n));
        if reasons.is_empty() {
            return err(crate::i18n::Msg::new("career.noSuchRound", "That round isn't in the night.").en());
        }
        let won = o.log.get(req.round).is_some_and(|r| r.w == 0);
        // (the coach's own words, when the model's up and writes the app's language: from the same
        // facts, nothing more; else just the written reasons, which the page shows in its language)
        let said = crate::smartchat::coach_talks()
            .map(|lang| {
                let r = crate::smartchat::reply::ReplyReq {
                    bot: "Coach".into(),
                    persona: "f".into(),
                    mood: "normal".into(),
                    kind: "reply".into(),
                    message: format!("why did we {} round {}?", if won { "win" } else { "lose" }, req.round + 1),
                    human: "you".into(),
                    context: json!({"place": "the clan's IRC channel, after a match", "clan": c.clan.name}).as_object().cloned().unwrap_or_default(),
                    traits: "the clan's coach: plain, short, only what happened".into(),
                    relation: "clanmate".into(),
                    events: reasons.iter().map(|x| crate::smartchat::reply::plain(&x.2, 120)).collect(),
                    rude: false,
                    lobby: "normal".into(),
                    // (the question is the app's, in English; the coach answers in the app's language)
                    lang,
                    ..Default::default()
                }
                .tidy();
                crate::smartchat::reply_now(&r)
            })
            .flatten();
        ok(json!({"ok": true, "round": req.round, "won": won, "reasons": reasons.iter().map(|x| json!({"key": x.0, "args": x.1})).collect::<Vec<_>>(), "said": said}))
    })
    .await
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct CallReq {
    /// "suggest" or "call"
    how: String,
    plan: String,
}

/// Whether a call from the phone or the overlay reaches a night in your game: one you play, or one
/// you watch from the side (the Coach calls from the bench: gm_tactics hears the host's calls for
/// his clan while he spectates it, and gm_scrim gives him his clan's timeout)
fn calls_in_game(c: &Career) -> bool {
    c.nights.iter().any(|n| n.state == "playing" && (n.how == "play" || n.how == "watch"))
}

/// A plan call from the phone or the overlay during your night (role.rs call_line)
async fn api_call(State(st): State<Shared>, UrlPath(id): UrlPath<String>, headers: HeaderMap, Json(req): Json<CallReq>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    blocking(move || {
        let c = match load_open(&id) {
            Ok(c) => c,
            Err(e) => return err(e),
        };
        // (co-op: the night is on the hidden server, and the host is one of its players: coop/nights.rs)
        let coop_night = c.nights.iter().any(|n| n.state == "simulating" && n.how == "coop") && coop::nights::running(&c.id).is_some();
        if !coop_night && !calls_in_game(&c) {
            return err(crate::i18n::Msg::new("career.callInGame", "Calls go to your night while you're playing it.").en());
        }
        let line = match role::call_line(&req.how, &req.plan) {
            Ok(l) => l,
            Err(e) => return err(e),
        };
        if coop_night {
            return match coop::nights::call(&c, &line) {
                Ok(()) => ok(json!({"ok": true})),
                Err(e) => err(e),
            };
        }
        let Ok(g) = game_for(&st, &c) else { return err(crate::i18n::Msg::new("saved.couldntFindTheGame", "Couldn't find the game.").en()) };
        let dir = g.data.join("lsvoice");
        let _ = std::fs::create_dir_all(&dir);
        let name = format!("call{}", now() % 100000);
        let tmp = dir.join(format!("{name}.tmp"));
        match std::fs::write(&tmp, format!("{line}\n")).and_then(|_| std::fs::rename(&tmp, dir.join(format!("{name}.cmd")))) {
            Ok(()) => ok(json!({"ok": true})),
            Err(e) => err(crate::i18n::Msg::new("career.couldntCall", "Couldn't send the call ({{reason}}).").arg("reason", &e).en()),
        }
    })
    .await
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct RoleReq {
    kind: Option<String>,
    pos: Option<String>,
    caller: Option<String>,
}

/// Your role, starting position and who calls (role.rs)
async fn api_role(UrlPath(id): UrlPath<String>, headers: HeaderMap, Json(req): Json<RoleReq>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    blocking(move || {
        let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut c = match load_open(&id) {
            Ok(c) => c,
            Err(e) => return err(e),
        };
        if c.nights.iter().any(|n| n.state == "playing" || n.state == "simulating") {
            return err(crate::i18n::Msg::new("career.nightOn", "A night is on right now. Wait for it to end.").en());
        }
        if let Err(e) = role::set(&mut c, req.kind.as_deref(), req.pos.as_deref(), req.caller.as_deref()) {
            return err(e);
        }
        save::journal(&save::dir(&c.id), json!({"at": now(), "what": "role", "role": role::view(&c)}));
        match save::save_to(&save::dir(&c.id), &c) {
            Ok(()) => ok(view(&c, None)),
            Err(e) => err(e),
        }
    })
    .await
}

/// The Career additions' actions (more.rs `act`): rest, gear and looks, the Living world and
/// events settings, the clan site, claims, cups, transfers, #pickup
async fn api_more(State(st): State<Shared>, UrlPath(id): UrlPath<String>, headers: HeaderMap, Json(req): Json<Value>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    blocking(move || {
        let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut c = match load_open(&id) {
            Ok(c) => c,
            Err(e) => return err(e),
        };
        // (the earned looks as Skin Studio skins: needs the game, so not in more::act)
        let r = if req["do"] == "skins" {
            game_for(&st, &c).map(|g| looks::sync_skins(&g, &mut c, req["made"].as_array().map(Vec::as_slice).unwrap_or(&[])))
        } else {
            more::act(&mut c, &req, now())
        };
        let r = match r {
            Ok(r) => r,
            Err(e) => return err(e),
        };
        save::journal(&save::dir(&c.id), json!({"at": now(), "what": "more", "do": req["do"]}));
        match save::save_to(&save::dir(&c.id), &c) {
            Ok(()) => {
                let mut v = view(&c, None);
                // (what it did can carry messages, a look that couldn't be made: translated, as the
                // whole reply is too big for the middleware)
                let mut r = r;
                crate::i18n::annotate(&mut r);
                v["did"] = r;
                ok(v)
            }
            Err(e) => err(e),
        }
    })
    .await
}

/// Your own site files (the MP3 player's music, the banner picture), with byte ranges for audio
async fn api_site_file(UrlPath((id, name)): UrlPath<(String, String)>, headers: HeaderMap) -> axum::response::Response {
    use axum::response::IntoResponse;
    let not_found = || (StatusCode::NOT_FOUND, "not found").into_response();
    if save::dir(&id).file_name().and_then(|f| f.to_str()) != Some(id.as_str()) {
        return not_found();
    }
    let Some((path, ctype)) = site::file_path(&save::dir(&id), &name) else { return not_found() };
    let data = match tokio::task::spawn_blocking(move || crate::caps::read_file(&path, "site file", site::MAX_MP3)).await {
        Ok(Ok(d)) => d,
        _ => return not_found(),
    };
    let len = data.len();
    let range = headers.get(axum::http::header::RANGE).and_then(|v| v.to_str().ok()).and_then(|r| crate::sounds::parse_range(r, len));
    let base = axum::response::Response::builder()
        .header(axum::http::header::CONTENT_TYPE, ctype)
        .header(axum::http::header::ACCEPT_RANGES, "bytes")
        .header(axum::http::header::CACHE_CONTROL, "no-store")
        .header("X-Content-Type-Options", "nosniff");
    match range {
        Some((a, b)) => base
            .status(StatusCode::PARTIAL_CONTENT)
            .header(axum::http::header::CONTENT_RANGE, format!("bytes {a}-{b}/{len}"))
            .body(axum::body::Body::from(data[a..=b].to_vec()))
            .unwrap_or_else(|_| not_found()),
        None => base.body(axum::body::Body::from(data)).unwrap_or_else(|_| not_found()),
    }
}

/// The Clan tab's save (clan.rs set): logo, name, tag, tagStyle, logoOnPlayers
async fn api_clan(UrlPath(id): UrlPath<String>, headers: HeaderMap, Json(req): Json<Value>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    blocking(move || {
        let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut c = match load_open(&id) {
            Ok(c) => c,
            Err(e) => return err(e),
        };
        // (the names in the game wear the tag: not while a night is on)
        let names = ["name", "tag", "tagStyle"].iter().any(|k| req.get(*k).is_some_and(|v| !v.is_null()));
        if names && c.nights.iter().any(|n| n.state == "playing" || n.state == "simulating") {
            return err(crate::i18n::Msg::new("career.nightOn", "A night is on right now. Wait for it to end.").en());
        }
        if let Err(e) = clan::set(&mut c, &req) {
            return err(e);
        }
        save::journal(&save::dir(&c.id), json!({"at": now(), "what": "clan", "name": c.clan.name, "tag": c.clan.tag}));
        match save::save_to(&save::dir(&c.id), &c) {
            Ok(()) => ok(view(&c, None)),
            Err(e) => err(e),
        }
    })
    .await
}

#[derive(Deserialize)]
struct CrestReq {
    clan: String,
    /// the PNG, base64 (art.tsx crestPng)
    png: String,
}

/// A clan's crest picture (clan.rs save_crest): yours on every save, another clan's the first
/// time the page shows it
async fn api_crest(UrlPath(id): UrlPath<String>, headers: HeaderMap, Json(req): Json<CrestReq>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    blocking(move || {
        use base64::Engine;
        let c = match load(&id) {
            Ok(c) => c,
            Err(e) => return err(e),
        };
        let b64 = req.png.split_once("base64,").map_or(req.png.as_str(), |(_, b)| b);
        let Ok(png) = base64::engine::general_purpose::STANDARD.decode(b64.trim()) else {
            return err(crate::i18n::Msg::new("career.crestBad", "The crest picture isn't a 512 x 512 PNG.").en());
        };
        match clan::save_crest(&c, &save::dir(&c.id), &req.clan, &png) {
            Ok(_) => ok(json!({"ok": true, "crests": clan::crests(&save::dir(&c.id))})),
            Err(e) => err(e),
        }
    })
    .await
}

#[derive(Deserialize)]
struct KickReq {
    player: String,
    /// tell him first (else he finds out from the topic)
    #[serde(default)]
    told: bool,
}

/// What the bots remember from the Locker room (lockermem.rs), each in plain words: who, about
/// whom ("you" or a co-op friend's player id), the kind, how it went, until which week
async fn api_talked(UrlPath(id): UrlPath<String>, headers: HeaderMap) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    blocking(move || match load(&id) {
        Ok(c) => {
            let list: Vec<Value> = lockermem::list(&c)
                .iter()
                .filter(|t| t.until >= c.week)
                .map(|t| {
                    let name = |p: &str| if p == "you" { "you".to_string() } else { c.player(p).map(|x| x.name.clone()).unwrap_or_default() };
                    json!({"id": t.id, "who": t.who, "whoName": name(&t.who), "person": t.person, "personName": name(&t.person), "kind": t.kind, "act": t.act, "what": t.what, "map": t.map, "state": t.state, "week": t.week, "until": t.until, "src": t.src, "text": lockermem::talk_text(t, &name(&t.person))})
                })
                .collect();
            ok(json!({"ok": true, "week": c.week, "talked": list}))
        }
        Err(e) => err(e),
    })
    .await
}

#[derive(Deserialize)]
struct TalkedForgetReq {
    /// one moment (its id); else `who`: everything one bot remembers from the Locker room; neither:
    /// everything every bot does
    #[serde(default)]
    id: Option<u32>,
    #[serde(default)]
    who: Option<String>,
}

/// Forgets what the bots remember from the Locker room (lockermem.rs): one moment, one bot's, or
/// everything. Works on any career on this computer (privacy isn't a move in the game)
async fn api_talked_forget(UrlPath(id): UrlPath<String>, headers: HeaderMap, Json(req): Json<TalkedForgetReq>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    blocking(move || {
        let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut c = match load(&id) {
            Ok(c) => c,
            Err(e) => return err(e),
        };
        let who = req.who.as_deref().filter(|w| !w.trim().is_empty());
        if let Some(w) = who {
            if c.player(w).is_none() {
                return err(crate::i18n::Msg::new("career.noSuchPlayer", "That player isn't in this career.").en());
            }
        }
        let gone = lockermem::forget(&mut c, req.id, who, None);
        save::journal(&save::dir(&c.id), json!({"at": now(), "what": "talkedForget", "one": req.id.is_some(), "who": who, "gone": gone}));
        match save::save_to(&save::dir(&c.id), &c) {
            Ok(()) => {
                let mut v = view(&c, None);
                v["forgot"] = json!(gone);
                ok(v)
            }
            Err(e) => err(e),
        }
    })
    .await
}

/// Kicks a clan member (kick.rs): gone, or back for revenge in a league clan
async fn api_kick(UrlPath(id): UrlPath<String>, headers: HeaderMap, Json(req): Json<KickReq>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    blocking(move || {
        let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut c = match load_open(&id) {
            Ok(c) => c,
            Err(e) => return err(e),
        };
        // (co-op: kicking a friend's player takes the friend out too: coop/mod.rs)
        let person = c.player(&req.player).and_then(coop::human_of).map(String::from);
        let fate = match kick::kick(&mut c, &req.player, req.told) {
            Ok(f) => f,
            Err(e) => return err(e),
        };
        if let Some(mate) = person {
            coop::kicked(&mut c, &mate);
        }
        c.played = now();
        save::journal(&save::dir(&c.id), json!({"at": now(), "what": "kick", "player": req.player, "told": req.told, "fate": fate}));
        match save::save_to(&save::dir(&c.id), &c) {
            Ok(()) => {
                let mut v = view(&c, None);
                v["kicked"] = json!({"player": req.player, "fate": fate});
                ok(v)
            }
            Err(e) => err(e),
        }
    })
    .await
}

#[derive(Deserialize)]
struct KickPreviewReq {
    player: String,
}

/// What kicking him would do, both ways, without doing it (kick.rs preview)
async fn api_kick_preview(UrlPath(id): UrlPath<String>, headers: HeaderMap, Json(req): Json<KickPreviewReq>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    blocking(move || {
        let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let c = match load_open(&id) {
            Ok(c) => c,
            Err(e) => return err(e),
        };
        match kick::preview(&c, &req.player) {
            Ok(v) => ok(v),
            Err(e) => err(e),
        }
    })
    .await
}

#[derive(Deserialize)]
struct LineupReq {
    a: String,
    b: String,
}

/// The Team tab's swap: a starter and the bench, two starters' positions, or yours and one of the five (lineup.rs)
async fn api_lineup(UrlPath(id): UrlPath<String>, headers: HeaderMap, Json(req): Json<LineupReq>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    blocking(move || {
        let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut c = match load_open(&id) {
            Ok(c) => c,
            Err(e) => return err(e),
        };
        if let Err(e) = lineup::swap(&mut c, &req.a, &req.b) {
            return err(e);
        }
        save::journal(&save::dir(&c.id), json!({"at": now(), "what": "lineup", "a": req.a, "b": req.b}));
        match save::save_to(&save::dir(&c.id), &c) {
            Ok(()) => ok(view(&c, None)),
            Err(e) => err(e),
        }
    })
    .await
}

#[derive(Deserialize)]
struct ConsequencesReq {
    level: String,
}

/// Consequences mid-career: easier only (consequences.rs)
async fn api_consequences(UrlPath(id): UrlPath<String>, headers: HeaderMap, Json(req): Json<ConsequencesReq>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    blocking(move || {
        let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut c = match load_open(&id) {
            Ok(c) => c,
            Err(e) => return err(e),
        };
        let from = consequences::level(&c).to_string();
        match consequences::change(&mut c, &req.level) {
            Ok(false) => return ok(view(&c, None)),
            Ok(true) => {}
            Err(e) => return err(e),
        }
        // (Relaxed's copy is only for Relaxed)
        if !consequences::may_start_over(&c) {
            let _ = std::fs::remove_file(save::dir(&c.id).join(consequences::BEFORE));
        }
        save::journal(&save::dir(&c.id), json!({"at": now(), "what": "consequences", "from": from, "to": req.level}));
        match save::save_to(&save::dir(&c.id), &c) {
            Ok(()) => ok(view(&c, None)),
            Err(e) => err(e),
        }
    })
    .await
}

#[derive(Deserialize)]
struct ReplayReq {
    night: String,
}

/// Relaxed: the last night played, when it wasn't won, back to before it was played
async fn api_replay(UrlPath(id): UrlPath<String>, headers: HeaderMap, Json(req): Json<ReplayReq>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    blocking(move || {
        let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut c = match load_open(&id) {
            Ok(c) => c,
            Err(e) => return err(e),
        };
        let dir = save::dir(&c.id);
        let back = match replay_night(&dir, &crate::localdata::dir("tools/recordings"), &mut c, &req.night) {
            Ok(b) => b,
            Err(e) => return err(e),
        };
        match save::save_to(&dir, &back) {
            Ok(()) => ok(view(&back, None)),
            Err(e) => err(e),
        }
    })
    .await
}

/// A Relaxed career's last lost night taken back (api_replay, under LOCK): the career as it was
/// before that night, to be saved. `recs` is the recordings folder.
fn replay_night(dir: &std::path::Path, recs: &std::path::Path, c: &mut Career, night: &str) -> Result<Career, String> {
    if consequences::replayable(dir, c).as_deref() != Some(night) {
        return Err(crate::i18n::Msg::new("career.cantReplay", "That night can't be replayed: only the last night played, when it wasn't won.").en());
    }
    // (a league match bots are playing since goes: it's played again after)
    yield_league(c);
    let back = consequences::replay(dir, c, night)?;
    // (the replaced night's recording isn't this career's now; a copy of this career imported on
    // this computer may still name it, and then it stays: S-013)
    if let Some(r) = c.night(night).and_then(|n| n.result.as_ref()).and_then(|o| o.recording.clone()) {
        recordings::release(c, recs, &r);
    }
    save::journal(dir, json!({"at": now(), "what": "replay", "night": night}));
    Ok(back)
}

/// Hardcore: the one-way transfer file; the career here stops. The file is written into the
/// career's own folder (and checked to fit an import) before anything is locked, so a lost reply
/// or a blocked download never loses the career: /transfer-file gives it again (R-003, R-006).
async fn api_transfer(UrlPath(id): UrlPath<String>, headers: HeaderMap) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    blocking(move || {
        let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut c = match load_open(&id) {
            Ok(c) => c,
            Err(e) => return err(e),
        };
        match make_transfer(&save::root(), &mut c, now()) {
            Ok((file, path)) => ok(json!({"ok": true, "file": file, "name": path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(), "path": path.display().to_string()})),
            Err(e) => err(e),
        }
    })
    .await
}

/// The transfer itself (api_transfer, under LOCK): the file made and checked, written to the
/// career's folder, its id remembered, then the career locked as moved and saved. Any step that
/// fails before the lock leaves the career playable here.
fn make_transfer(root: &std::path::Path, c: &mut Career, at: u64) -> Result<(Value, std::path::PathBuf), String> {
    consequences::check_open(c)?;
    // (the league's match on the hidden server stops first, its rounds kept for the file: L-05)
    yield_league(c);
    let tid = consequences::begin_transfer(c)?;
    let dir = root.join(&c.id);
    // (the journal line goes in the file now, and into the folder's journal only once it moved)
    let line = json!({"at": at, "what": "transfer"});
    let mut file = save::export(&dir, c);
    if let Some(j) = file["journal"].as_array_mut() {
        j.push(line.clone());
    }
    file["transfer"] = json!(tid);
    // (everything goes with it: recordings, scrapbook pictures, the clan site's files; K-27)
    let path = consequences::transfer_path(&dir, &tid);
    let parts = bundle::parts(c, &dir, &recs_dir());
    bundle::write(&path, &file, &parts).map_err(|e| crate::i18n::Msg::new("career.transferWrite", "Couldn't write the transfer file ({{reason}}). The career stays on this computer.").arg("reason", &e).en())?;
    consequences::commit_transfer(root, &tid)?;
    save::journal(&dir, line);
    consequences::lock_moved(c, &tid, at);
    if let Err(e) = save::save_to(&dir, c) {
        // (not locked on disk, so it's still played here: its file mustn't be used elsewhere too)
        let _ = std::fs::remove_file(&path);
        return Err(e);
    }
    Ok((file, path))
}

/// A moved Hardcore career's transfer file again: the one kept in its folder (api_transfer)
fn kept_transfer(id: &str) -> Result<(std::path::PathBuf, String), String> {
    let c = load(id)?;
    let gone = || crate::i18n::Msg::new("career.noTransferFile", "This career's transfer file isn't on this computer.").en();
    let tid = consequences::moved_tid(&c).ok_or_else(gone)?;
    let path = consequences::transfer_path(&save::dir(&c.id), &tid);
    // (its career part: the file is a career file with everything, or the JSON text of one from before)
    let text = bundle::read_career(&path).map_err(|_| gone())?;
    Ok((path, text))
}

/// GET: the transfer file of a career that moved, as JSON (the phone saves it as a download)
async fn api_transfer_file(UrlPath(id): UrlPath<String>, headers: HeaderMap) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    blocking(move || match kept_transfer(&id) {
        Ok((_, text)) => match serde_json::from_str::<Value>(&text) {
            Ok(v) => ok(v),
            Err(e) => err(e.to_string()),
        },
        Err(e) => err(e),
    })
    .await
}

/// POST: saves the transfer file where the person picks, through a file dialog on the computer's
/// screen (the app window only, like the stats export)
async fn api_transfer_save(State(st): State<Shared>, UrlPath(id): UrlPath<String>, headers: HeaderMap, on: Option<axum::Extension<crate::server::OnComputer>>) -> Reply {
    use tauri_plugin_dialog::DialogExt;
    if !from_panel(&headers) || on.is_none() {
        return forbidden();
    }
    let Some(app) = st.app.get().cloned() else { return err("The app window isn't ready.") };
    blocking(move || {
        let (kept, text) = match kept_transfer(&id) {
            Ok(v) => v,
            Err(e) => return err(e),
        };
        let tag = load(&id).map(|c| c.clan.tag.chars().filter(|ch| ch.is_ascii_alphanumeric() || *ch == '_' || *ch == '-').collect::<String>()).unwrap_or_default();
        let name = format!("{}-transfer.lscareer", if tag.is_empty() { "career" } else { &tag });
        let Some(path) = app.dialog().file().set_title("Save the transfer file").set_file_name(name).add_filter("Loner-Strike career", &["lscareer"]).blocking_save_file() else { return ok(json!({"cancelled": true, "kept": kept.display().to_string()})) };
        let path = match path.into_path() {
            Ok(p) => p,
            Err(e) => return err(e.to_string()),
        };
        let _ = text;
        // (the file as it is: a copy beside the chosen one first, then moved in place)
        let tmp = path.with_extension("lscareer.part");
        let copied = std::fs::copy(&kept, &tmp).and_then(|_| std::fs::rename(&tmp, &path)).map_err(|e| {
            let _ = std::fs::remove_file(&tmp);
            e
        });
        match copied {
            Ok(()) => {
                // (a copy outside the career's folder now: deleting the career doesn't lose it, S-014)
                let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
                if let Ok(mut c) = load(&id) {
                    consequences::note_transfer_saved(&mut c, now());
                    let _ = save::save_to(&save::dir(&c.id), &c);
                }
                ok(json!({"ok": true, "file": path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(), "path": path.display().to_string()}))
            }
            Err(e) => err(crate::i18n::Msg::new("career.transferSaveFailed", "Couldn't save the file ({{reason}}). The transfer file is still in the career's folder.").arg("reason", &e.to_string()).en()),
        }
    })
    .await
}

#[derive(Deserialize)]
struct DownloadedReq {
    /// the transfer id in the file the device has (its "transfer"): only a page holding this
    /// career's file can say it reached the device
    transfer: String,
    /// the app knows the file is there whole: the device's share sheet finished saving it, or the
    /// person picked the downloaded file and it read back whole. false: a download the browser was
    /// told to start, which nothing reports finishing
    #[serde(default)]
    checked: bool,
}

/// POST: a moved career's transfer file reached a phone or tablet (T-018). `checked`: it's known
/// to be there whole, so it counts as a copy like one saved through the computer's dialog (the
/// delete is an ordinary one); otherwise only the download is noted (transfer_downloaded), and a
/// delete still says the app can't tell whether it finished.
async fn api_transfer_downloaded(UrlPath(id): UrlPath<String>, headers: HeaderMap, Json(req): Json<DownloadedReq>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    blocking(move || {
        let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut c = match load(&id) {
            Ok(c) => c,
            Err(e) => return err(e),
        };
        let theirs = consequences::moved_tid(&c);
        if theirs.is_none() || theirs.as_deref() != Some(req.transfer.trim()) || kept_transfer(&id).is_err() {
            return err(crate::i18n::Msg::new("career.notThisTransfer", "That isn't this career's transfer file.").en());
        }
        if req.checked {
            consequences::note_transfer_saved(&mut c, now());
        } else {
            consequences::note_transfer_downloaded(&mut c, now());
        }
        match save::save_to(&save::dir(&c.id), &c) {
            Ok(()) => ok(json!({"ok": true, "saved": req.checked})),
            Err(e) => err(e),
        }
    })
    .await
}

/// After a Hardcore clan died: go on as Standard (the badge gone for good); the season turns
async fn api_go_on(UrlPath(id): UrlPath<String>, headers: HeaderMap) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    blocking(move || {
        let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut c = match load(&id) {
            Ok(c) => c,
            Err(e) => return err(e),
        };
        if consequences::moved(&c) {
            return err(crate::i18n::Msg::new("career.moved", "This career moved to another computer. It's played there now.").en());
        }
        let how = match consequences::go_on(&mut c) {
            Ok(h) => h,
            Err(e) => return err(e),
        };
        save::journal(&save::dir(&c.id), json!({"at": now(), "what": "wentOn", "how": how}));
        if let Err(e) = turn_season(&mut c) {
            return err(e);
        }
        story::say(&mut c, "#clan", "*", &format!("irc.wentOn.{how}"), json!({}), "");
        match save::save_to(&save::dir(&c.id), &c) {
            Ok(()) => ok(view(&c, None)),
            Err(e) => err(e),
        }
    })
    .await
}

#[derive(Deserialize)]
struct TryoutReq {
    player: String,
    /// "report", "night" (a tryout night, then played like any night) or "sign"
    what: String,
}

/// Tryouts (Slice 4): read a candidate's report, put on a tryout night for him, or sign him
async fn api_tryout(UrlPath(id): UrlPath<String>, headers: HeaderMap, Json(req): Json<TryoutReq>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    blocking(move || {
        let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut c = match load_open(&id) {
            Ok(c) => c,
            Err(e) => return err(e),
        };
        if c.nights.iter().any(|n| n.state == "playing" || n.state == "simulating") && req.what != "report" {
            return err(crate::i18n::Msg::new("career.nightOn", "A night is on right now. Wait for it to end.").en());
        }
        let r = match req.what.as_str() {
            "report" => tryouts::report(&mut c, &req.player),
            "night" => tryouts::tryout_night(&mut c, &req.player).map(|_| ()),
            "sign" => tryouts::sign(&mut c, &req.player),
            _ => Err(crate::i18n::Msg::new("career.badTryout", "That isn't something tryouts do.").en()),
        };
        if let Err(e) = r {
            return err(e);
        }
        if req.what == "sign" {
            let name = c.player(&req.player).map(|p| p.name.clone()).unwrap_or_default();
            story::say(&mut c, "#clan", "*", "tryouts.irc.joined", json!({"name": name}), "");
        }
        save::journal(&save::dir(&c.id), json!({"at": now(), "what": "tryout", "player": req.player, "do": req.what}));
        match save::save_to(&save::dir(&c.id), &c) {
            Ok(()) => ok(view(&c, None)),
            Err(e) => err(e),
        }
    })
    .await
}

#[derive(Deserialize)]
struct DeclineReq {
    night: String,
}

/// Turns a scrim down (plan 2.8b): it's done without being played; someone who wanted the practice
/// is a little less happy
async fn api_decline(UrlPath(id): UrlPath<String>, headers: HeaderMap, Json(req): Json<DeclineReq>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    blocking(move || {
        let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut c = match load_open(&id) {
            Ok(c) => c,
            Err(e) => return err(e),
        };
        if let Err(e) = decline(&mut c, &req.night) {
            return err(e);
        }
        save::journal(&save::dir(&c.id), json!({"at": now(), "what": "decline", "night": req.night}));
        match save::save_to(&save::dir(&c.id), &c) {
            Ok(()) => ok(view(&c, None)),
            Err(e) => err(e),
        }
    })
    .await
}

fn decline(c: &mut Career, night: &str) -> Result<(), String> {
    more::before_start(c, night);
    let n = c.night(night).cloned().ok_or_else(|| crate::i18n::Msg::new("career.notTonight", "That night isn't the next one.").en())?;
    // (a practice night you put on yourself: just gone, nobody minds)
    if n.extra.get("practice").is_some() && n.state == "next" {
        c.nights.retain(|x| x.id != night);
        return Ok(());
    }
    if n.kind != "scrim" || c.next_night().map(|x| x.id.as_str()) != Some(night) || n.state != "next" {
        return Err(crate::i18n::Msg::new("career.cantDecline", "Only the next scrim can be turned down.").en());
    }
    if let Some(nn) = c.night_mut(night) {
        nn.state = "done".into();
        nn.how = "declined".into();
    }
    // the starter keenest on practice (the most teamwork) is a little less happy
    let me = c.clan.id.clone();
    if let Some(p) = c.players.iter_mut().filter(|p| p.clan == me && !p.bench).max_by_key(|p| p.stats.teamwork) {
        p.morale = (p.morale - 1).clamp(-5, 5);
        let id = p.id.clone();
        let vs = c.clan_name(&n.vs);
        story::say(c, "#clan", &id, "irc.scrimDeclined", json!({"vs": vs}), night);
    }
    friends::tidy(c);
    Ok(())
}

/// A night's result is in (played, watched, skipped or from the quick model): the Locker room, the
/// night done, people's form, morale and growth, the deck, then the league
fn finish_night(c: &mut Career, n: &Night, o: Outcome) {
    let kept = o.clone();
    finish_night_core(c, n, o);
    // (the Career additions: tiredness, crowds, the site, rivalries, looks, cups, the week's extras)
    more::after_night(c, n, &kept);
    // (what was said in the Locker room: promises kept or broken, plans, asks; lockermem.rs)
    let judged = c.night(&n.id).and_then(|x| x.extra.get("talkResult")).and_then(|v| v.as_str()).map(|t| lockermem::parse_result(t, &night::match_id(c, n))).unwrap_or_default();
    lockermem::after_night(c, n, &kept, &judged);
    if let Some(nn) = c.night_mut(&n.id) {
        nn.extra.remove("talkResult");
    }
    // (a bot friend who was a ringer tonight goes home: friends.rs)
    friends::tidy(c);
    // (a night ends with a question or two, not a queue: story.rs)
    story::trim_asks(c, &n.id);
    // (your season is over: tonight's questions say "next season", not "sunday"; deck.rs)
    deck::season_over_words(c, &n.id);
}

/// The week after a match night: the next league week (a bye week before it is skipped:
/// custom.rs's odd counts); after a playoff night, the final's week when you won the semifinal,
/// else the season stays on the week it ended in (C-012: no week past your last night)
fn week_after(c: &Career, n: &Night, o: &Outcome) -> u32 {
    if let Some(w) = n.id.strip_prefix('w').and_then(|x| x.parse::<u32>().ok()) {
        return (c.week + 1).max(w + 1);
    }
    let fw = c.league.as_ref().and_then(|s| s.fixtures.iter().find(|f| season::night_id(f) == n.id && (f.a == c.clan.id || f.b == c.clan.id)).map(|f| f.week));
    let Some(fw) = fw else { return c.week + 1 };
    // (the final comes the week after the semifinals: rr + 3, season.rs)
    let plays_on = n.id == "semi" && o.score[0] > o.score[1];
    c.week.max(if plays_on { fw + 1 } else { fw })
}

fn finish_night_core(c: &mut Career, n: &Night, o: Outcome) {
    // co-op: people's measured levels, attendance and their points' drift (coop/mod.rs)
    coop::after_night(c, n, &o);
    if n.kind == "lan" || n.kind == cups::KIND {
        // a World Cyber Gathering game: the Locker room and people as after a match; the LAN goes on
        story::after_night(c, n, &o);
        if let Some(nn) = c.night_mut(&n.id) {
            nn.state = "done".into();
            nn.result = Some(o.clone());
            nn.so_far = None;
            nn.note.clear();
        }
        c.played = now();
        // (form, morale and growth only from a night played out: story::given)
        let changes = if story::given(&o) { vec![] } else { people::after_night(c, "match", &o, &[]) };
        story::grew(c, &changes, &n.id);
        // (the Locker room deck after a cup or LAN game too: deck.rs)
        story::deck(c, n, &o);
        if n.kind == "lan" {
            worlds::after_my_night(c, n, &o);
        }
        // (a regional cup's game of yours: regions.rs)
        if n.extra.contains_key("rcup") {
            regions::after_my_night(c, n, &o);
        }
        return;
    }
    if n.kind == "dryrun" {
        // a dry run: plans better known, the walk-through in #clan; no score, form or story
        knows::after_night(c, n, &o);
        knows::after_dry_run(c, n, &o);
        if let Some(nn) = c.night_mut(&n.id) {
            nn.state = "done".into();
            nn.result = Some(o);
            nn.so_far = None;
            nn.note.clear();
        }
        c.played = now();
        return;
    }
    if n.kind == "tryout" {
        tryouts::after_tryout(c, n, &o);
        if let Some(nn) = c.night_mut(&n.id) {
            nn.state = "done".into();
            nn.result = Some(o);
            nn.so_far = None;
            nn.note.clear();
        }
        c.played = now();
        return;
    }
    story::after_night(c, n, &o);
    // (your caller on how you took his calls: role.rs)
    if o.how == "play" || o.how == "coop" {
        role::after_night(c, n, &o);
    }
    // (practice: tonight's plans better known; a week's unused ones fade; a scrim partner learns yours)
    knows::after_night(c, n, &o);
    if n.kind == "match" {
        let used = knows::used_this_week(c, n);
        knows::fade(c, &used);
    }
    if n.kind == "scrim" || n.kind == "match" {
        knows::leak(c, n, &o);
    }
    let week = c.week;
    if let Some(nn) = c.night_mut(&n.id) {
        nn.state = "done".into();
        nn.result = Some(o.clone());
        nn.so_far = None;
        nn.note.clear();
        // (the week it was played in: the site's post about it comes after the week moves on; K-47)
        nn.extra.insert("playedWeek".into(), json!(week));
    }
    c.played = now();
    if n.kind == "match" {
        c.week = week_after(c, n, &o);
    }
    let asked: Vec<String> = c.players.iter().filter(|p| p.extra.get("askedToSit").is_some()).map(|p| p.id.clone()).collect();
    let changes = if story::given(&o) { vec![] } else { people::after_night(c, &n.kind, &o, &asked) };
    if n.kind == "match" {
        for p in c.players.iter_mut() {
            p.extra.remove("askedToSit");
        }
    }
    story::grew(c, &changes, &n.id);
    // the recordings kept to the career's settings (the oldest trimmed first, big nights always kept)
    recordings::trim(c, &crate::localdata::dir("tools/recordings"));
    // the week's money (a match week: chip-ins and the sponsor in, the server and Vent out)
    if n.kind == "match" {
        let lines = money::week(c, &n.id);
        // (broke: a bill you keep that the fund couldn't pay this week; K-15)
        consequences::after_week(c, lines.iter().any(|l| l["broke"].as_bool() == Some(true)));
        // (the other clans get better over the season: curve.rs)
        curve::after_week(c, &n.id);
    }
    // the league: your score in the calendar, and the week's other matches (after the night is
    // done, so the next opponent is the next one); before the deck, so its words about the next
    // match and the table see the playoff nights it draws and tonight's result (U-012)
    season::after_my_night(c, n, &o);
    story::deck(c, n, &o);
    consequences::post_warnings(c, &n.id);
    kick::taunts(c);
}

fn ready_to_start<'a>(c: &'a mut Career, night: &str, how: &str, resume: bool) -> Result<&'a mut Night, String> {
    // (the deck's and the additions' questions take their defaults and rest nights before it
    // pass: neither ever blocks; the story's own questions do, story::holding)
    if c.night(night).is_some_and(|n| n.state != "done") {
        more::before_start(c, night);
    }
    if c.night(night).is_some_and(|n| n.kind == rest::KIND) {
        return Err(crate::i18n::Msg::new("more.restNotPlayed", "A rest night isn't played: pass it with Rest, or start the next night.").en());
    }
    let next = c.next_night().map(|n| n.id.clone());
    if next.as_deref() != Some(night) {
        return Err(crate::i18n::Msg::new("career.notTonight", "That night isn't the next one.").en());
    }
    // (what's still waiting now is a question that holds the night: story::holding; it says whose)
    if let Some(&i) = story::holding(c).first() {
        let who = c.events[i].who.clone();
        if let Some(name) = c.player(&who).map(|p| p.name.clone()) {
            return Err(crate::i18n::Msg::new("career.answerFirstWho", "{{name}}'s question in the Locker room holds this night: answer it first.").arg("name", name).en());
        }
    }
    if story::waiting(c) > 0 {
        return Err(crate::i18n::Msg::new("career.answerFirst", "Someone in the Locker room is waiting for an answer first.").en());
    }
    if c.nights.iter().any(|n| n.state == "simulating") {
        return Err(crate::i18n::Msg::new("career.simBusy", "Bots are playing a night right now. Stop them first, or wait for the result.").en());
    }
    if !tryouts::ready(c) && c.night(night).is_some_and(|n| n.kind != "tryout") {
        if role::coach(c) {
            return Err(crate::i18n::Msg::new("career.needFive", "You're the coach and don't play: sign five players in Tryouts first.").en());
        }
        return Err(crate::i18n::Msg::new("career.needFour", "Sign four players in Tryouts first: a clan needs five, you and four.").en());
    }
    if let Some(n) = c.night(night) {
        pace::may_start(c, n, now())?;
    }
    let start_over = consequences::may_start_over(c);
    let n = c.night_mut(night).expect("the next night");
    if !resume && n.so_far.is_some() && !start_over {
        return Err(crate::i18n::Msg::new("career.goOnOnly", "Results stick: a stopped night goes on from where it stopped.").en());
    }
    if !resume {
        n.so_far = None;
    }
    n.how = how.into();
    n.starts += 1;
    n.note.clear();
    n.started = now();
    n.seen = false;
    Ok(n)
}

#[derive(Deserialize)]
struct SkipReq {
    night: String,
    #[serde(default)]
    resume: bool,
}

/// Skip: the night's bots (the bench in your place) play it on a hidden server, a few times
/// faster than real time, one night at a time and never while you play
async fn api_skip(State(st): State<Shared>, UrlPath(id): UrlPath<String>, headers: HeaderMap, Json(req): Json<SkipReq>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    blocking(move || {
        if let Some(r) = missing_map(&st, &id, &req.night, "skip") {
            return r;
        }
        let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut c = match load_open(&id) {
            Ok(c) => c,
            Err(e) => return err(e),
        };
        if let Err(e) = skip_now(&st, &mut c, &req.night, req.resume) {
            return err(e);
        }
        match save::save_to(&save::dir(&c.id), &c) {
            Ok(()) => ok(view(&c, None)),
            Err(e) => err(e),
        }
    })
    .await
}

/// Skip, the work: the quick model on Quick, else the night's bots on the hidden server (a few
/// times faster than real time). The career is changed only as far as it went; the caller saves.
fn skip_now(st: &Shared, c: &mut Career, night: &str, resume: bool) -> Result<(), String> {
    // Match simulation Quick: no server ever runs; the night from the quick model, at once
    if c.league.as_ref().is_some_and(|s| s.level == "quick") {
        if c.night(night).is_some_and(|n| n.kind == "dryrun") {
            return Err(crate::i18n::Msg::new("career.dryRunNeedsServer", "A dry run is walked in the game or on the hidden server: Match simulation Quick doesn't run one. Play it or watch it.").en());
        }
        let n = ready_to_start(c, night, "quick", resume)?.clone();
        let o = quick_night(c, &n);
        save::journal(&save::dir(&c.id), json!({"at": now(), "what": "quick", "night": n.id, "score": o.score}));
        consequences::keep_before(&save::dir(&c.id), c, &n.id);
        finish_night(c, &n, o);
        return Ok(());
    }
    let g = game_for(st, c)?;
    let n = ready_to_start(c, night, "skip", resume)?.clone();
    let match_id = night::match_id(c, &n);
    let [home, away] = night::lineup(c, &n);
    let fired = kick::fired_up(c, &n, &home.iter().chain(away.iter()).copied().collect::<Vec<_>>());
    let all: Vec<&Player> = fired.iter().collect();
    let data = "addons/amxmodx/data/gamemodes";
    let mut files = vec![
        (night::PROFILE.to_string(), night::profile_db(c, &all, night::personality(Some(&*g)))),
        (format!("{data}/{}", night::PEOPLE_FILE), night::people_ini_for(c, Some(&n), &all)),
        (format!("{data}/{}", night::MATCH_FILE), night::match_ini(c, &n, &match_id)),
    ];
    if n.kind != "tryout" {
        if let Ok(g) = game_for(st, c) {
            // (a practice match: the sparring clan plays the style asked for)
            let styled = knows::styled(c, &n);
            let cc = styled.as_ref().unwrap_or(c);
            with_plans(&mut files, plan_files(&g, cc, &n.map, &c.clan.id.clone(), &n.vs, &n.kind));
        }
    }
    let out = sim_dir(c, &match_id);
    let _ = std::fs::remove_dir_all(&out);
    // (the time limit: every round played, at the speed, and a margin to start and finish)
    let rounds = n.maxrounds as f32 + if n.overtime { 6.0 } else { 0.0 };
    let minutes = (rounds * ROUND_SECS / SPEED / 60.0).ceil() as u32 + 10;
    let run = crate::tools::health::CareerRun { match_id: match_id.clone(), files, timescale: SPEED, out };
    yield_league(c);
    crate::tools::health::start_your_night(st, &n.map, minutes, run)?;
    crash::mark_start(&save::dir(&c.id), &n.id, &match_id, "skip", None, None);
    if let Some(nn) = c.night_mut(&n.id) {
        nn.state = "simulating".into();
        nn.how = "skip".into();
        nn.starts = n.starts;
        nn.so_far = n.so_far.clone();
    }
    c.played = now();
    save::journal(&save::dir(&c.id), json!({"at": now(), "what": "skip", "night": n.id, "match": match_id, "resume": resume}));
    Ok(())
}

#[derive(Deserialize)]
struct LevelReq {
    level: String,
}

/// The Match simulation level (season.rs): how the league's other matches are played from now on
/// Match simulation's level (api_level). Lower (quick, light): the match the hidden server is
/// playing now stops first, or it would play on unseen at 3x, with Home's Stop gone and your own
/// "Let bots play" refused (K-02); then what's waiting is played by the quick model.
fn set_level(c: &mut Career, level: &str) -> Result<(), String> {
    if c.league.is_none() {
        return Err(crate::i18n::Msg::new("career.noSeason", "This career has no season.").en());
    }
    let lower = level == "quick" || level == "light";
    if lower {
        yield_league(c);
    }
    let s = c.league.as_mut().expect("the season");
    s.level = level.to_string();
    if lower {
        // (no more real matches: nothing waits on the hidden server)
        s.extra.remove(SIM_PROBLEM);
        // (what's waiting is played by the quick model now; matches already played stay as they were)
        // (and any fixture of a week already played that nothing would play: R-004)
        let mut waiting: Vec<usize> = s.queue.clone();
        waiting.extend(season::orphans(c, false));
        for i in waiting {
            season::settle_quick(c, i);
        }
        season::advance(c);
    }
    Ok(())
}

async fn api_level(UrlPath(id): UrlPath<String>, headers: HeaderMap, Json(req): Json<LevelReq>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    if !season::LEVELS.contains(&req.level.as_str()) {
        return err(crate::i18n::Msg::new("career.badLevel", "That isn't a Match simulation level.").en());
    }
    blocking(move || {
        let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut c = match load_open(&id) {
            Ok(c) => c,
            Err(e) => return err(e),
        };
        if let Err(e) = set_level(&mut c, &req.level) {
            return err(e);
        }
        save::journal(&save::dir(&c.id), json!({"at": now(), "what": "level", "level": req.level}));
        match save::save_to(&save::dir(&c.id), &c) {
            Ok(()) => ok(view(&c, None)),
            Err(e) => err(e),
        }
    })
    .await
}

/// Stops the night the bots are playing on the hidden server: it's kept from its last round
async fn api_stop(UrlPath(id): UrlPath<String>, headers: HeaderMap) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    if !crate::tools::health::stop_career() {
        return err(crate::i18n::Msg::new("career.nothingToStop", "No night is being played by bots right now.").en());
    }
    let _ = id;
    ok(json!({"ok": true}))
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct DeleteReq {
    /// A moved career whose transfer file is only kept here: the person agreed to lose that file
    /// too (S-014)
    lose_transfer: bool,
}

/// What a delete that would lose the only transfer file is told (code "transferOnlyHere")
fn transfer_only_here_reply() -> Reply {
    let e = crate::i18n::Msg::new("career.transferOnlyHere", "This career's transfer file is only saved here. Deleting the career deletes it too, and the career can't be moved anywhere again. Save the transfer file first, or confirm that it goes too.").en();
    ok(json!({"ok": false, "error": e, "code": "transferOnlyHere"}))
}

async fn api_delete(UrlPath(id): UrlPath<String>, headers: HeaderMap, req: Option<Json<DeleteReq>>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    let lose_transfer = req.is_some_and(|r| r.0.lose_transfer);
    blocking(move || {
        let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let Ok(c) = load(&id) else {
            return err(crate::i18n::Msg::new("career.notFound", "That career isn't on this computer.").en());
        };
        // (the only copy of a moved career's transfer file goes only when the person says so)
        if !lose_transfer && consequences::transfer_only_here(&save::dir(&c.id), &c) {
            return transfer_only_here_reply();
        }
        // (its recordings go with it, L-14)
        recordings::release_career(&c, &crate::localdata::dir("tools/recordings"), &save::root());
        match std::fs::remove_dir_all(save::dir(&id)) {
            Ok(()) => {
                // nobody keeps co-op access to a career that's gone
                coop::link::forget_career(&id);
                ok(json!({"ok": true}))
            }
            Err(e) => err(crate::i18n::Msg::new("career.couldntDelete", "Couldn't delete the career ({{reason}}).").arg("reason", &e).en()),
        }
    })
    .await
}

/// The app window's listener only (127.0.0.1): the match report page the game's MOTD opens
pub fn local_routes() -> Router<Shared> {
    Router::new().route("/career-report/:token", get(api_report_page))
}

pub fn routes() -> Router<Shared> {
    Router::new()
        .route("/api/career/:id/feel", post(api_feel))
        .route("/api/career/:id/report", get(api_report))
        .route("/api/career/:id/trail", get(api_trail))
        .route("/api/career/:id/scrapbook/:name", get(api_scrapbook_file))
        .route("/api/career", get(api_list))
        .route("/api/career/new", post(api_new).layer(axum::extract::DefaultBodyLimit::max(4 << 20)))
        .route("/api/career/league-template", get(api_league_template))
        .route("/api/career/league-check", post(api_league_check).layer(axum::extract::DefaultBodyLimit::max(4 << 20)))
        .route("/api/career/:id/league-file", get(api_league_file).post(api_league_edit).layer(axum::extract::DefaultBodyLimit::max(4 << 20)))
        .route("/api/career/world", get(api_world))
        .route("/api/career/hall", get(api_hall))
        .route("/api/career/:id", get(api_get))
        .route("/api/career/:id/answer", post(api_answer))
        .route("/api/career/:id/play", post(api_play))
        .route("/api/career/:id/skip", post(api_skip))
        .route("/api/career/:id/get-map", post(api_get_map))
        .route("/api/career/:id/map-instead", post(api_map_instead))
        .route("/api/career/:id/stop", post(api_stop))
        .route("/api/career/:id/level", post(api_level))
        .route("/api/career/:id/decline", post(api_decline))
        .route("/api/career/:id/tryout", post(api_tryout))
        .route("/api/career/:id/next-season", post(api_next_season))
        .route("/api/career/:id/archive/:season", get(api_archive))
        .route("/api/career/:id/money", post(api_money))
        .route("/api/career/:id/recordings", post(api_recordings))
        .route("/api/career/:id/worlds", post(api_worlds))
        .route("/api/career/:id/regions", get(api_regions).post(api_regions_do))
        .route("/api/career/:id/say", post(api_say))
        .route("/api/career/:id/reply", post(api_talk_reply))
        .route("/api/career/:id/query", post(api_query))
        .route("/api/career/:id/roster", get(api_roster))
        .route("/api/career/:id/export", get(api_export))
        .route("/api/career/:id/export/size", get(api_export_size))
        .route("/api/career/:id/export/save", post(api_export_save))
        .route("/api/career/:id/export/make", post(api_export_make))
        .route("/api/career/:id/export/part/:n", get(api_export_part))
        .route("/api/career/import-file", post(api_import_file).layer(axum::extract::DefaultBodyLimit::disable()))
        .route("/api/career/:id/transfer-file/part/:n", get(api_transfer_part))
        .route("/api/career/:id/stats", get(api_stats))
        .route("/api/career/:id/stats/export", post(api_stats_export))
        .route("/api/career/import", post(api_import_career).layer(axum::extract::DefaultBodyLimit::max(IMPORT_BODY)))
        .route("/api/career/:id/import", post(api_import))
        .route("/api/career/:id/delete", post(api_delete))
        .route("/api/career/:id/consequences", post(api_consequences))
        .route("/api/career/:id/replay", post(api_replay))
        .route("/api/career/:id/transfer", post(api_transfer))
        .route("/api/career/:id/transfer-file", get(api_transfer_file))
        .route("/api/career/:id/transfer-file/save", post(api_transfer_save))
        .route("/api/career/:id/transfer-file/downloaded", post(api_transfer_downloaded))
        .route("/api/career/:id/go-on", post(api_go_on))
        .route("/api/career/:id/pace", post(api_pace))
        .route("/api/career/:id/length", post(api_length))
        .route("/api/career/:id/kick", post(api_kick))
        .route("/api/career/:id/more", post(api_more).layer(axum::extract::DefaultBodyLimit::max(24 << 20)))
        .route("/api/career/:id/site-file/:name", get(api_site_file))
        .route("/api/career/:id/kick-preview", post(api_kick_preview))
        .route("/api/career/:id/lineup", post(api_lineup))
        .route("/api/career/:id/league", post(api_league))
        .route("/api/career/:id/role", post(api_role))
        .route("/api/career/:id/practice", post(api_practice))
        .route("/api/career/:id/finale", post(api_finale))
        .route("/api/career/:id/call", post(api_call))
        .route("/api/career/:id/why", post(api_why))
        .route("/api/career/:id/coach-say", post(halftime::api_say))
        .route("/api/career/:id/coach-map/:night", get(halftime::api_map))
        .route("/api/career/:id/clan", post(api_clan))
        .route("/api/career/:id/crest", post(api_crest))
        .route("/api/career/:id/friends", post(api_friends))
        .route("/api/career/:id/talked", get(api_talked))
        .route("/api/career/:id/talked/forget", post(api_talked_forget))
        // co-op Career: the host's panel and the friend's own side (coop/)
        .merge(coop::routes())
        // the live match page (live.rs)
        .merge(live::routes())
        // a person's own looks: photo, model, voice (persona.rs)
        .merge(persona::routes())
}

#[derive(Deserialize)]
struct FriendsReq {
    /// "recruit" (to tryouts), "ringer" (for the next night) or "unring" (send the ringer home)
    what: String,
    /// the friend's id in your bot friends (botfriends.rs)
    #[serde(default)]
    friend: String,
    /// with "ringer": your starter who sits the night out (not needed when you're short)
    #[serde(default)]
    sitout: Option<String>,
}

/// Your bot friends in this career (friends.rs): first recruits and ringers
async fn api_friends(UrlPath(id): UrlPath<String>, headers: HeaderMap, Json(req): Json<FriendsReq>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    blocking(move || {
        let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut c = match load_open(&id) {
            Ok(c) => c,
            Err(e) => return err(e),
        };
        let card = || {
            let s = crate::botfriends::load(&crate::botfriends::store_path());
            s.friends.iter().find(|f| f.id == req.friend).map(|f| f.card.clone()).ok_or_else(|| crate::i18n::Msg::new("botfriends.gone", "That friend isn't in your list anymore.").en())
        };
        let done = match req.what.as_str() {
            "recruit" => card().and_then(|k| friends::recruit(&mut c, &req.friend, &k)),
            "ringer" => card().and_then(|k| friends::ringer(&mut c, &req.friend, &k, req.sitout.as_deref())),
            "unring" => Ok(friends::unring(&mut c).to_string()),
            _ => Err(crate::i18n::Msg::new("career.badFriends", "That isn't something a friend can do here.").en()),
        };
        let done = match done {
            Ok(d) => d,
            Err(e) => return err(e),
        };
        people::assign_genders(&mut c);
        save::journal(&save::dir(&c.id), json!({"at": now(), "what": "friends", "how": req.what, "friend": req.friend, "done": done}));
        match save::save_to(&save::dir(&c.id), &c) {
            Ok(()) => ok(view(&c, None)),
            Err(e) => err(e),
        }
    })
    .await
}

// Career nights in your own game for real: a server copy as the game, a stand-in person (ignored)
#[cfg(test)]
mod localrun;

#[cfg(test)]
mod logic_tests;
#[cfg(test)]
mod nights_tests;
// The Career stability review's findings (STAB-career.md), each as a regression test
#[cfg(test)]
mod stab_tests;
#[cfg(test)]
mod tests {
    use super::*;

    /// A night given away (a Real time no-show, or a forfeit on Hardcore) isn't judged as played:
    /// the Locker room says what it was and that the team took a small knock, nothing else (no
    /// star, worst, blame, taunt, deck question or memory of the 0:13 line), nobody's form or
    /// growth moves (the knock itself: a_no_show_or_forfeit_is_a_small_knock), the clan site says it
    #[test]
    fn a_no_show_or_forfeit_is_not_judged_as_played() {
        for how in ["noshow", "forfeit"] {
            let mut c = new_career(&format!("c-given-{how}"), "cstrike", 1);
            let me = c.clan.id.clone();
            let n = c.night("w1").unwrap().clone();
            let o = if how == "noshow" {
                pace::no_show(&n)
            } else {
                // (left twice after a few rounds: the lines so far are a rout, and must not count)
                let line = |p: &save::Player, k: u32, d: u32| save::Line { id: p.id.clone(), name: p.name.clone(), bot: 1, k, d, od: d / 2, ..Default::default() };
                let ours: Vec<save::Line> = c.players.iter().filter(|p| p.clan == me && !p.bench).take(5).enumerate().map(|(i, p)| line(p, i as u32, 9 + i as u32)).collect();
                let theirs: Vec<save::Line> = c.players.iter().filter(|p| p.clan == n.vs).take(5).map(|p| line(p, 14, 1)).collect();
                let mut nn = n.clone();
                nn.so_far = Some(Outcome { score: [0, 9], rounds: 9, map: n.map.clone(), teams: [ours, theirs], ..Default::default() });
                consequences::forfeit(&nn)
            };
            assert_eq!(o.how, how);
            let forms: Vec<(String, Option<Value>)> = c.players.iter().map(|p| (p.id.clone(), p.extra.get("form").cloned())).collect();
            finish_night(&mut c, &n, o.clone());
            let said: Vec<&str> = c.messages.iter().filter(|m| m.night == n.id && m.chan == "#clan").map(|m| m.key.as_str()).collect();
            assert!(said.contains(&if how == "noshow" { "irc.noShow" } else { "irc.forfeited" }), "{how}: {said:?}");
            assert_eq!(said.len(), 2, "{how}: what it was and the knock, nothing else: {said:?}");
            assert_eq!(said[1], "irc.smallKnock", "{how}: {said:?}");
            for k in ["irc.matchLost", "irc.matchLostBig", "irc.matchWon", "irc.youRough", "irc.youFine", "irc.youCarried", "irc.clutched"] {
                assert!(!said.contains(&k), "{how}: {k} in {said:?}");
            }
            let asked: Vec<&str> = c.events.iter().filter(|e| e.night == n.id).map(|e| e.id.as_str()).collect();
            for k in ["scrimStar", "scrimWorst", "afterWin", "afterLoss", "rivalTaunt", "rivalSalty"] {
                assert!(!asked.contains(&k), "{how}: {k} asked: {asked:?}");
            }
            assert!(deck::run(&mut c.clone(), &n, &o).is_empty(), "{how}: no deck question");
            for (id, form) in &forms {
                let p = c.player(id).unwrap();
                assert_eq!(&p.extra.get("form").cloned(), form, "{how}: {id}'s form");
                assert!(!p.memories.iter().any(|m| m.night == n.id), "{how}: {id} remembers the night: {:?}", p.memories);
            }
            // (the night is done, the league has the score; the site says what it was)
            assert_eq!(c.night(&n.id).unwrap().state, "done");
            let extra = serde_json::to_string(&c.extra).unwrap_or_default();
            assert!(!extra.contains("more.site.post.lost"), "{how}: the site calls it a loss");
        }
    }

    /// A night given away costs a small knock (story::knock, the owner's call): the starters -1
    /// morale (a lost match's), the bench as it was, reputation -2; skill, form, growth, the crowd
    /// and the rivalry don't move. A win after it puts the five's morale back.
    #[test]
    fn a_no_show_or_forfeit_is_a_small_knock() {
        for how in ["noshow", "forfeit"] {
            let mut c = new_career(&format!("c-knock-{how}"), "cstrike", 1);
            let me = c.clan.id.clone();
            // (someone already at the floor stays there; a bench player isn't touched)
            let low = c.players.iter().find(|p| p.clan == me && !p.bench).unwrap().id.clone();
            c.player_mut(&low).unwrap().morale = -5;
            let sub = c.players.iter().find(|p| p.clan == me && p.id != low).unwrap().id.clone();
            c.player_mut(&sub).unwrap().bench = true;
            let n = c.night("w1").unwrap().clone();
            let o = if how == "noshow" { pace::no_show(&n) } else { consequences::forfeit(&n) };
            assert_eq!(o.how, how);
            let before = c.clone();
            let rep = rep::rep(&c);
            finish_night(&mut c, &n, o);
            for p in before.players.iter().filter(|p| p.clan == me) {
                let now = c.player(&p.id).unwrap();
                let knock = if p.bench { 0 } else { story::GIVEN_MORALE };
                assert_eq!(now.morale, (p.morale - knock).clamp(-5, 5), "{how}: {}'s morale", p.id);
                assert_eq!(now.stats, p.stats, "{how}: {}'s skill", p.id);
                assert_eq!(now.extra.get("form"), p.extra.get("form"), "{how}: {}'s form", p.id);
                assert_eq!(now.extra.get("rounds"), p.extra.get("rounds"), "{how}: {}'s growth", p.id);
            }
            assert_eq!(c.player(&low).unwrap().morale, -5);
            assert_eq!(c.player(&sub).unwrap().morale, before.player(&sub).unwrap().morale, "{how}: the bench");
            assert_eq!(rep::rep(&c), rep - story::GIVEN_REP, "{how}: reputation");
            assert!(c.night(&n.id).unwrap().extra.get("viewers").is_none(), "{how}: no crowd");
            assert_eq!(c.extra.get("rivals"), before.extra.get("rivals"), "{how}: rivalry heat");
            // (the other clan's players aren't touched)
            for p in before.players.iter().filter(|p| p.clan != me) {
                assert_eq!(c.player(&p.id).unwrap().morale, p.morale, "{how}: {}", p.id);
            }
            // a win the week after puts the five back where they were (people.rs: +1 a won match)
            let mut after = c.clone();
            let five: Vec<String> = after.players.iter().filter(|p| p.clan == me && !p.bench && p.id != low).map(|p| p.id.clone()).collect();
            let lines: Vec<save::Line> = five.iter().map(|id| save::Line { id: id.clone(), ..Default::default() }).collect();
            let _ = people::after_night(&mut after, "match", &Outcome { score: [13, 5], teams: [lines, vec![]], ..Default::default() }, &[]);
            for id in &five {
                assert_eq!(after.player(id).unwrap().morale, before.player(id).unwrap().morale, "{how}: {id} back after a win");
            }
        }
    }

    /// C-012: a played semifinal stays in its week when you're out; a won one moves to the final's
    #[test]
    fn the_week_never_moves_past_your_last_night() {
        let mut c = new_career("c-weekafter", "cstrike", 1);
        let me = c.clan.id.clone();
        let w3 = c.night("w3").unwrap().clone();
        c.week = 3;
        assert_eq!(week_after(&c, &w3, &Outcome::default()), 4);
        let s = c.league.as_mut().unwrap();
        s.fixtures.push(league::Fixture { week: 9, stage: "semi".into(), a: me.clone(), b: "x".into(), score: Some([8, 13]), ..Default::default() });
        let semi = Night { id: "semi".into(), kind: "match".into(), ..c.night("w3").unwrap().clone() };
        c.week = 9;
        assert_eq!(week_after(&c, &semi, &Outcome { score: [8, 13], ..Default::default() }), 9, "out: the season ends on the semifinal's week");
        assert_eq!(week_after(&c, &semi, &Outcome { score: [13, 8], ..Default::default() }), 10, "through: the final's week");
        c.league.as_mut().unwrap().fixtures.push(league::Fixture { week: 10, stage: "final".into(), a: me, b: "y".into(), score: Some([13, 10]), ..Default::default() });
        c.week = 10;
        let fin = Night { id: "final".into(), ..semi };
        assert_eq!(week_after(&c, &fin, &Outcome { score: [13, 10], ..Default::default() }), 10);
    }

    /// A story question waiting for you holds the next night, and the refusal says whose; a deck
    /// question takes its default when the night starts and never holds it (review item 1)
    #[test]
    fn a_story_question_holds_the_night_and_says_whose() {
        let mut c = new_career("c-holds", "cstrike", 1);
        c.events.clear();
        let next = c.next_night().unwrap().id.clone();
        let who = c.players.iter().find(|p| p.clan == c.clan.id).unwrap().clone();
        // a deck question: it takes its default, the night starts
        c.events.push(save::Event { id: "music".into(), who: who.id.clone(), chan: "#clan".into(), night: next.clone(), ..Default::default() });
        assert!(story::holding(&c).is_empty(), "the deck's never hold");
        // the story's own: it holds, and the refusal names him
        c.events.push(save::Event { id: "afterLoss".into(), who: who.id.clone(), chan: "#clan".into(), night: next.clone(), ..Default::default() });
        assert_eq!(story::holding(&c), vec![1]);
        assert_eq!(view(&c, None)["holds"], json!([1]));
        let e = ready_to_start(&mut c, &next, "skip", false).unwrap_err();
        assert!(e.contains(&who.name) && e.contains("holds this night"), "{e}");
        assert!(c.events[0].answer.is_some(), "the deck's took its default");
        story::answer(&mut c, 1, 0).unwrap();
        assert!(story::holding(&c).is_empty());
        assert!(ready_to_start(&mut c, &next, "skip", false).is_ok());
    }

    /// The Locker room never leaves you talking to nobody: with AI Conversation off (a test build's
    /// settings), talk outside an event gets reply: true from /say and a written line from /reply
    #[tokio::test(flavor = "multi_thread")]
    async fn talk_always_gets_an_answer() {
        let c = new_career("c-talkreply", "cstrike", 1);
        save::save_to(&save::dir(&c.id), &c).unwrap();
        let who = c.players.iter().find(|p| p.clan == c.clan.id).unwrap().id.clone();
        let mut h = HeaderMap::new();
        h.insert("x-panel", "1".parse().unwrap());
        let say = SayReq { chan: "#clan".into(), to: who.clone(), text: "anyone on tonight?".into(), event: None, labels: vec![], history: vec![], memories: vec![] };
        let (_, Json(v)) = api_say(UrlPath(c.id.clone()), h.clone(), Json(say)).await;
        assert_eq!(v["reply"], true, "{v}");
        let ask = TalkReplyReq { chan: "#clan".into(), to: who.clone(), text: "anyone on tonight?".into(), event: None, history: vec![], memories: vec![] };
        let (_, Json(v)) = api_talk_reply(UrlPath(c.id.clone()), h.clone(), Json(ask)).await;
        assert_eq!(v["how"], "written", "{v}");
        let m = v["career"]["messages"].as_array().unwrap();
        let last = m.last().unwrap();
        assert_eq!((last["who"].as_str(), last["chan"].as_str()), (Some(who.as_str()), Some("#clan")));
        assert!(last["key"].as_str().unwrap().starts_with("talk.w."), "{last}");
        // (v8b) someone who sounds really down: the written support line, AI Conversation off or on
        let ask = TalkReplyReq { chan: "#clan".into(), to: who.clone(), text: "honestly i want to die".into(), event: None, history: vec![], memories: vec![] };
        let (_, Json(v)) = api_talk_reply(UrlPath(c.id.clone()), h.clone(), Json(ask)).await;
        assert_eq!(v["how"], "support", "{v}");
        let last = v["career"]["messages"].as_array().unwrap().last().unwrap().clone();
        assert_eq!(last["who"].as_str(), Some(who.as_str()), "{last}");
        let said = last.to_string();
        assert!((0..9).any(|i| said.contains(&crate::smartchat::support::support_line("en", i))), "{last}");
        // someone not in the career: said, nothing written
        let ask = TalkReplyReq { chan: "#clan".into(), to: "nobody".into(), text: "hi".into(), event: None, history: vec![], memories: vec![] };
        let (_, Json(v)) = api_talk_reply(UrlPath(c.id.clone()), h, Json(ask)).await;
        assert!(v["error"].is_string(), "{v}");
        let _ = std::fs::remove_dir_all(save::dir(&c.id));
    }

    #[test]
    fn the_creation_forms_role() {
        let mut c = new_career("c-role", "cstrike", 1);
        start_role(&mut c, "", "", "").unwrap();
        assert_eq!(role::kind(&c), "player");
        start_role(&mut c, "coach", "awp", "bot").unwrap();
        assert_eq!(role::kind(&c), "coach");
        assert_eq!(role::pos(&c), "awp");
        let caller = role::caller(&c);
        assert_ne!(caller, "you", "a bot of yours calls");
        assert_eq!(c.player(&caller).unwrap().clan, c.clan.id);
        assert!(start_role(&mut c, "boss", "", "").is_err());
        // your own clan: nobody signed, so you call
        let mut own = new_own_career("c-own", "cstrike", 1, tryouts::own_clan("Midnight Mice", "MM", "[tag]", "us", &[]).unwrap());
        start_role(&mut own, "player", "entry", "bot").unwrap();
        assert_eq!(role::caller(&own), "you");
    }

    #[test]
    fn new_career_bot_caller_is_one_of_the_five_even_when_the_sixth_man_calls_best() {
        // (caudit4: start_role took the best of the whole clan, role::set refused the bench, New career failed)
        let mut c = new_career("c-role6", "cstrike", 1);
        let me = c.clan.id.clone();
        let sixth = c.players.iter().find(|p| p.clan == me && p.bench).map(|p| p.id.clone()).expect("a sixth man");
        let p = c.player_mut(&sixth).unwrap();
        p.stats.teamwork = 99;
        p.stats.nerve = 99;
        start_role(&mut c, "player", "", "bot").expect("New career with a bot caller starts");
        let caller = role::caller(&c);
        assert_ne!(caller, sixth, "not the bench");
        let q = c.player(&caller).unwrap();
        assert!(q.clan == me && !q.bench, "one of the five");
        assert_eq!(Some(caller.clone()), role::best_caller(&c), "the best caller of the five");
        // nobody starting: you call
        for p in c.players.iter_mut().filter(|p| p.clan == me) {
            p.bench = true;
        }
        start_role(&mut c, "player", "", "bot").unwrap();
        assert_eq!(role::caller(&c), "you");
    }

    #[test]
    fn the_careers_page_card() {
        let c = new_career("c-card", "cstrike", 1);
        let v = summary(&c);
        let k = &v["card"];
        assert_eq!(k["league"]["division"], "open");
        assert!(k["clans"].as_u64().unwrap() > 1);
        assert!(k["place"].as_u64().is_some());
        assert_eq!(k["next"].as_array().unwrap().len(), 2);
        assert_eq!(v["tonight"], false);
        let mut on = c.clone();
        on.nights[0].state = "playing".into();
        assert_eq!(summary(&on)["tonight"], true, "R-064: the overlay finds tonight's career by it");
        // (R-012: a rest night is never in Up next)
        let mut later = c.clone();
        assert!(later.nights.iter().any(|n| n.kind == rest::KIND));
        for n in later.nights.iter_mut().take_while(|n| n.kind != rest::KIND) {
            n.state = "done".into();
        }
        let up = summary(&later)["card"]["next"].clone();
        assert!(up.as_array().unwrap().len() == 2 && up.as_array().unwrap().iter().all(|n| n["kind"] != rest::KIND), "{up}");
        assert_eq!(k["waiting"], json!(story::waiting(&c)));
        assert_eq!(k["role"]["kind"], "player");
        assert_eq!(k["role"]["caller"], "you");
        assert_eq!(k["seed"], "c-card");
        assert_eq!(k["mb"], json!(0.0));
        assert_eq!(k["since"]["year"], json!(c.year));
    }

    #[test]
    fn a_new_career_from_the_premade_world() {
        let c = new_career("c-1", "cstrike", 7);
        assert_eq!((c.clan.name.as_str(), c.clan.tag.as_str(), c.fund, c.week), ("Ascension", "aSc", 60, 1));
        assert_eq!(c.others.len(), 8, "seven league clans and the scrim partner");
        assert!(c.others.iter().any(|o| o.name == "Rampage Gaming") && c.others.last().unwrap().name == "Hiisi");
        assert_eq!(c.players.len(), 45);
        assert!(c.player("ethan").unwrap().bench && !c.player("leek").unwrap().bench);
        assert_eq!(c.nights.iter().take(2).map(|n| (n.id.as_str(), n.state.as_str(), n.vs.as_str())).collect::<Vec<_>>(), [("scrim1", "next", "sr"), ("w1", "next", "ns")]);
        assert_eq!(c.nights.len(), 20, "the preseason scrim, the seven round-robin weeks, a scrim and a rest night before weeks 2-7");
        assert_eq!(c.next_night().unwrap().id, "scrim1");
        assert!(c.messages.iter().any(|m| m.key == "irc.start.0"));
        assert_eq!(new_career("c-2", "czero", 7).nights[0].map, "de_dust2_cz", "CZ's own dust2");
        assert_eq!(c.nights[1].map, "de_dust2");
        // it saves and loads as it is
        let back = save::from_text(&save::to_text(&c).unwrap()).unwrap();
        assert_eq!(back, c);
        let v = view(&c, None);
        assert_eq!(v["next"]["home"], json!(["leek", "nap", "celery", "squishy"]));
        assert_eq!(v["waiting"], 0);
        let s = summary(&c);
        assert_eq!((s["nights"].as_u64(), s["wins"].as_u64()), (Some(0), Some(0)));
    }

    /// A night's files for a bench run of the real game (the plugins read them):
    /// LS_CAREER_OUT=<dir> cargo test career_bench_files -- --ignored
    #[test]
    #[ignore]
    fn career_bench_files() {
        let out = std::path::PathBuf::from(std::env::var("LS_CAREER_OUT").expect("LS_CAREER_OUT"));
        let mut c = new_career("c-bench", "cstrike", 1);
        for id in ["scrim1", "w1"] {
            let n = c.night_mut(id).unwrap();
            n.starts = 1;
            let n = n.clone();
            let d = out.join(id);
            println!("{id}: {}", night::write_files(None, &d, &d.join("data"), &c, &n).unwrap());
            // skipped: the bench in your place, nobody playing
            let mut n = n.clone();
            n.how = "skip".into();
            n.starts = 3;
            let d = out.join(format!("{id}-skip"));
            println!("{id}-skip: {}", night::write_files(None, &d, &d.join("data"), &c, &n).unwrap());
        }
    }

    /// The Career page's test fixtures (app/ui/tests/fixtures/career), from real results the
    /// plugin wrote on the bench: LS_CAREER_RESULTS=<dir with scrim1.json and match1.json>
    /// cargo test career_ui_fixtures -- --ignored
    /// A match night with both clans' plans, for the bench: `LS_CAREER_OUT=<dir> LS_SIM_HL=<a Half-Life
    /// folder with the map and its nav> cargo test career_plan_files -- --ignored` writes
    /// <dir>/w1plans (as a skipped night, with maps/de_dust2.career_a.lsp and _b)
    /// A Condition Zero night for the bench: `LS_CAREER_OUT=<dir> LS_SIM_HL=<a CZ server folder>
    /// cargo test career_cz_files -- --ignored` writes <dir>/czscrim (the preseason scrim as a
    /// skipped night, on de_dust2_cz, with both clans' plans when the map's nav is there)
    /// A test game with the repo's ls_outpost as `map` (it has no bomb zones), its nav given the
    /// names of two bomb sites at its two far ends when `named` (as a nav names them)
    fn trail_game(root: &std::path::Path, map: &str, nav: Option<bool>) -> crate::game::Game {
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../plugins/game/maps");
        let maps = root.join("hl/cstrike/maps");
        std::fs::create_dir_all(&maps).unwrap();
        std::fs::write(root.join("hl/cstrike/liblist.gam"), "game \"Counter-Strike\"\n").unwrap();
        std::fs::copy(src.join("ls_outpost.bsp"), maps.join(format!("{map}.bsp"))).unwrap();
        if let Some(named) = nav {
            let mut n = crate::goldsrc::nav::Nav::parse(&std::fs::read(src.join("ls_outpost.nav")).unwrap()).unwrap();
            if named {
                // (the areas at the west and east ends: A and B)
                let xs: Vec<f32> = n.areas.iter().map(|a| (a.lo[0] + a.hi[0]) / 2.0).collect();
                let (lo, hi) = (xs.iter().cloned().fold(f32::MAX, f32::min), xs.iter().cloned().fold(f32::MIN, f32::max));
                let span = hi - lo;
                n.places = vec!["BombsiteA".into(), "BombsiteB".into()];
                for (a, x) in n.areas.iter_mut().zip(xs) {
                    a.place = if x < lo + span * 0.12 { 1 } else if x > hi - span * 0.12 { 2 } else { 0 };
                }
                n.version = n.version.max(5);
            }
            std::fs::write(maps.join(format!("{map}.nav")), n.write()).unwrap();
        }
        // (a brain that answers the trail: its cvar's name in the server code)
        let mp = root.join("hl/cstrike").join(crate::gamebin::MP);
        std::fs::create_dir_all(mp.parent().unwrap()).unwrap();
        std::fs::write(&mp, b"MZ...bot_ls_plans...ls_plan_trail...").unwrap();
        crate::game::Game::with_app_dir(&root.join("hl"), "cstrike", &root.join("app"))
    }

    /// winfix r65: a new clan's call box listed no plans (the plans its players had run: knows.rs, none yet). The
    /// list is tonight's plays for each side (api_trail), the very names the night's plan files give the brain, so a
    /// call from the list is one it runs
    #[test]
    fn a_new_clans_call_list_is_tonights_plays() {
        let root = std::env::temp_dir().join(format!("ls-career-calllist-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let mut c = new_career("c-calllist", "cstrike", 1);
        assert_eq!(knows::view(&c)["plans"], json!([]), "a new clan's players have run no plan");
        let id = c.nights.iter().find(|n| n.kind != "tryout").unwrap().id.clone();
        c.night_mut(&id).unwrap().map = "de_trailtest".into();
        let n = c.night(&id).unwrap().clone();
        let g = trail_game(&root, "de_trailtest", Some(true));
        night::write_files(None, &g.dir, &g.data, &c, &n).unwrap();
        assert_eq!(plans_into_game(&g, &c, &n).unwrap(), None);
        let v = trail_tonight(Some(&g), &c, &n);
        for (file, side, key) in [(playbook::FILE_A, "t", "t"), (playbook::FILE_B, "ct", "ct")] {
            let text = std::fs::read_to_string(g.dir.join(format!("maps/de_trailtest.{file}.lsp"))).unwrap();
            let (t, _) = crate::tools::tactics::format::parse(&text).unwrap();
            let mut want: Vec<String> = vec![];
            for p in t.plans.iter().filter(|p| p.side == side) {
                if !want.contains(&p.name) {
                    want.push(p.name.clone());
                }
            }
            let got: Vec<String> = v[key].as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect();
            assert!(!got.is_empty(), "{key}: {v}");
            assert_eq!(got, want, "{key}: the list is the night's {side} plans");
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The plan trail's data reaches the game on a Career night played here: the two plan files
    /// and plans=1 in the match file (gm_scrim points the brain at them, gm_trail asks it the way);
    /// on a map the bots have no plans for, nothing is written and the Match night page and the
    /// journal get why ("No tactic trail on this map: bots don't know it yet.")
    #[test]
    fn a_nights_plans_reach_the_game_or_it_says_why_not() {
        let root = std::env::temp_dir().join(format!("ls-career-trail-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let mut c = new_career("c-trail", "cstrike", 1);
        let id = c.nights.iter().find(|n| n.kind != "tryout").unwrap().id.clone();
        // a map with no bomb zones whose nav names its two sites: plans from the nav's names
        c.night_mut(&id).unwrap().map = "de_trailtest".into();
        let n = c.night(&id).unwrap().clone();
        let g = trail_game(&root.join("named"), "de_trailtest", Some(true));
        let match_id = night::write_files(None, &g.dir, &g.data, &c, &n).unwrap();
        assert!(!match_id.is_empty());
        assert_eq!(plans_into_game(&g, &c, &n).unwrap(), None);
        let ini = std::fs::read_to_string(g.data.join(night::MATCH_FILE)).unwrap();
        assert!(ini.contains("plans=1\r\n"), "{ini}");
        for f in [playbook::FILE_A, playbook::FILE_B] {
            let text = std::fs::read_to_string(g.dir.join(format!("maps/de_trailtest.{f}.lsp"))).unwrap();
            let (t, _) = crate::tools::tactics::format::parse(&text).unwrap();
            assert!(t.plans.iter().any(|p| p.side == "t") && t.plans.iter().any(|p| p.side == "ct"), "{f}");
        }
        let v = trail_tonight(Some(&g), &c, &n);
        assert_eq!(v["ok"], true, "{v}");
        assert!(!v["t"].as_array().unwrap().is_empty() && !v["ct"].as_array().unwrap().is_empty(), "{v}");

        // the same map with a nav that names nothing: no bomb sites to plan for
        let g2 = trail_game(&root.join("plain"), "de_trailtest", Some(false));
        night::write_files(None, &g2.dir, &g2.data, &c, &n).unwrap();
        assert_eq!(plans_into_game(&g2, &c, &n).unwrap(), Some(NoPlans::Sites));
        assert!(!std::fs::read_to_string(g2.data.join(night::MATCH_FILE)).unwrap().contains("plans=1"));
        assert!(!g2.dir.join(format!("maps/de_trailtest.{}.lsp", playbook::FILE_A)).exists());
        assert_eq!(trail_tonight(Some(&g2), &c, &n), json!({"ok": false, "why": "sites", "map": "de_trailtest"}));

        // no nav yet (the bots make one the first time): said so
        let g3 = trail_game(&root.join("nonav"), "de_trailtest", None);
        assert_eq!(plans_into_game(&g3, &c, &n).unwrap(), Some(NoPlans::Nav));
        assert_eq!(trail_tonight(Some(&g3), &c, &n)["why"], "nav");
        // a map that isn't there; a tryout plays as bots do; no game here
        let mut gone = n.clone();
        gone.map = "de_nothere".into();
        assert_eq!(trail_tonight(Some(&g3), &c, &gone)["why"], "map");
        let mut tryout = n.clone();
        tryout.kind = "tryout".into();
        assert_eq!(plans_into_game(&g, &c, &tryout).unwrap(), None);
        assert_eq!(trail_tonight(Some(&g), &c, &tryout)["why"], "tryout");
        assert_eq!(trail_tonight(None, &c, &n)["why"], "game");
        // setup's brain from before the trail (5.30.0.814-ls30): plans, but nothing would draw
        std::fs::write(g.dir.join(crate::gamebin::MP), b"MZ...bot_ls_plans...older").unwrap();
        assert_eq!(trail_tonight(Some(&g), &c, &n)["why"], "brain");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Condition Zero's nuke and train are played from cstrike/maps with Valve's navs in
    /// czero/maps: the plans find the nav the game reads; 1.6 never reads Condition Zero's
    #[test]
    fn the_nav_is_found_where_the_game_reads_it() {
        let root = std::env::temp_dir().join(format!("ls-career-nav-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let hl = root.join("hl");
        for d in ["cstrike/maps", "czero/maps"] {
            std::fs::create_dir_all(hl.join(d)).unwrap();
        }
        std::fs::write(hl.join("cstrike/liblist.gam"), "game \"Counter-Strike\"\n").unwrap();
        std::fs::write(hl.join("czero/liblist.gam"), "game \"Condition Zero\"\n").unwrap();
        std::fs::write(hl.join("cstrike/maps/de_nuke.bsp"), b"x").unwrap();
        std::fs::write(hl.join("czero/maps/de_nuke.nav"), b"nav").unwrap();
        let cz = crate::game::Game::with_app_dir(&hl, "czero", &root.join("app"));
        let m = crate::tools::mapinfo::locate(&cz, "de_nuke").unwrap();
        assert_eq!(game_nav(&cz, &m).unwrap(), hl.join("czero/maps/de_nuke.nav"));
        let cs = crate::game::Game::with_app_dir(&hl, "cstrike", &root.join("app"));
        let m = crate::tools::mapinfo::locate(&cs, "de_nuke").unwrap();
        assert_eq!(game_nav(&cs, &m), None, "1.6 doesn't read czero/maps");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Which Career maps get plans (and so the plan trail) in a real game: `LS_SIM_HL=<a Half-Life
    /// folder> [LS_TEST_MOD=czero] cargo test career_trail_maps -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn career_trail_maps() {
        let hl = std::path::PathBuf::from(std::env::var("LS_SIM_HL").expect("LS_SIM_HL"));
        let game = std::env::var("LS_TEST_MOD").unwrap_or_else(|_| "cstrike".into());
        let g = crate::game::Game::new(&hl, &game);
        let c = new_career("c-maps", &game, 1);
        let mut all: Vec<&str> = (2003..=2013).flat_map(|y| era::pool(y).iter().copied()).chain(worlds::POOL.iter().copied()).collect();
        all.sort();
        all.dedup();
        for m in all {
            let map = map_for(&game, m);
            let f = crate::tools::mapinfo::locate(&g, &map);
            let nav = f.as_ref().and_then(|f| game_nav(&g, f).map(|p| p.display().to_string()));
            // (before: only a nav next to the map counted)
            let beside = f.as_ref().is_some_and(|f| f.sibling("nav").is_some());
            let r = plan_files_why(&g, &c, &map, "bh", "ns", "match").map(|f| f.len());
            println!("TRAILMAP {game} {map}: {:?} nav={nav:?} beside_map={beside}", r.map_err(|w| w.key()));
        }
    }

    #[test]
    #[ignore]
    fn career_cz_files() {
        let out = std::path::PathBuf::from(std::env::var("LS_CAREER_OUT").expect("LS_CAREER_OUT"));
        let hl = std::path::PathBuf::from(std::env::var("LS_SIM_HL").expect("LS_SIM_HL"));
        let g = crate::game::Game::new(&hl, "czero");
        let mut c = new_career("c-cz", "czero", 1);
        c.night_mut("scrim1").unwrap().how = "skip".into();
        c.night_mut("scrim1").unwrap().starts = 1;
        let n = c.night("scrim1").unwrap().clone();
        assert_eq!(n.map, "de_dust2_cz");
        let d = out.join("czscrim");
        let id = night::write_files(None, &d, &d.join("data"), &c, &n).unwrap();
        let plans = plan_files(&g, &c, &n.map, "bh", "sr", &n.kind);
        println!("{id} plans {}", plans.len());
        if !plans.is_empty() {
            let ini = d.join("data").join(night::MATCH_FILE);
            let text = std::fs::read_to_string(&ini).unwrap() + "plans=1\r\n";
            std::fs::write(&ini, text).unwrap();
        }
        for (rel, text) in plans {
            let p = d.join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, text).unwrap();
        }
    }

    #[test]
    #[ignore]
    fn career_plan_files() {
        let out = std::path::PathBuf::from(std::env::var("LS_CAREER_OUT").expect("LS_CAREER_OUT"));
        let hl = std::path::PathBuf::from(std::env::var("LS_SIM_HL").expect("LS_SIM_HL"));
        let g = crate::game::Game::new(&hl, "cstrike");
        let mut c = new_career("c-bench", "cstrike", 1);
        c.night_mut("w1").unwrap().how = "skip".into();
        c.night_mut("w1").unwrap().starts = 4;
        let n = c.night("w1").unwrap().clone();
        let d = out.join("w1plans");
        let id = night::write_files(None, &d, &d.join("data"), &c, &n).unwrap();
        let plans = plan_files(&g, &c, &n.map, "bh", "ns", &n.kind);
        // (both clans' plans, and what a clan knows of the other when it does: as api_play writes them)
        assert_eq!(plans.iter().filter(|(p, _)| p.ends_with(".lsp")).count(), 2, "the map's nav and sites were found");
        let knows = if plans.iter().any(|(p, _)| p.ends_with(".knows")) { "knows=1\r\n" } else { "" };
        let ini = d.join("data").join(night::MATCH_FILE);
        let text = std::fs::read_to_string(&ini).unwrap() + "plans=1\r\n" + knows;
        std::fs::write(&ini, text).unwrap();
        for (rel, text) in plans {
            let p = d.join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, text).unwrap();
        }
        println!("{id}");
    }

    #[test]
    #[ignore]
    fn career_ui_fixtures() {
        let results = std::path::PathBuf::from(std::env::var("LS_CAREER_RESULTS").expect("LS_CAREER_RESULTS"));
        let out = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../ui/tests/fixtures/career");
        std::fs::create_dir_all(&out).unwrap();
        let put = |name: &str, v: Value| std::fs::write(out.join(format!("{name}.json")), serde_json::to_string_pretty(&v).unwrap() + "\n").unwrap();
        let mut c = new_career("c-20430-1", "cstrike", 1_765_000_000);
        put("fresh", view(&c, None));
        put("list", json!({"careers": [summary(&c)]}));
        // the scrim being played, then its result (the real one, under this career's match id)
        let play = |c: &mut Career, id: &str, file: &str| {
            let n = c.night_mut(id).unwrap();
            n.starts = 1;
            n.state = "done".into();
            let n = n.clone();
            let text = std::fs::read_to_string(results.join(file)).unwrap();
            let v: Value = serde_json::from_str(text.trim()).unwrap();
            let text = text.replace(v["id"].as_str().unwrap(), &night::match_id(c, &n));
            let mut o = night::parse_result(&text, &night::match_id(c, &n), c, &n).expect("the bench result reads");
            o.how = "play".into();
            // (no nav here: the notes that need none)
            o.coach = coach::notes(&o, &ours(c, &n), &|_| String::new(), None);
            finish_night(c, &n, o);
        };
        let mut playing = c.clone();
        playing.night_mut("scrim1").unwrap().state = "playing".into();
        playing.night_mut("scrim1").unwrap().starts = 1;
        put("playing", view(&playing, Some(json!({"id": "c_20430_1_scrim1_1", "phase": "live", "round": 7, "maxrounds": 12, "half": 2, "overtime": 0, "score": [4, 3]}))));
        // skipped: bots playing it on the hidden server, then stopped after seven rounds
        let mut sim = c.clone();
        {
            let n = sim.night_mut("scrim1").unwrap();
            n.state = "simulating".into();
            n.how = "skip".into();
            n.starts = 1;
        }
        let live = json!({"id": "c_20430_1_scrim1_1", "phase": "live", "round": 4, "maxrounds": 12, "half": 1, "overtime": 0, "score": [2, 2]});
        let run = json!({"run": {"kind": "career", "phase": "playing", "detail": "Round 5 of 12: 2 - 2", "error": null}, "active": true, "elapsed": 120, "left": 160, "fraction": 0.4});
        put("simulating", view(&sim, Some(json!({"live": live, "sim": run}))));
        {
            let text = std::fs::read_to_string(results.join("scrim1.json")).unwrap();
            let v: Value = serde_json::from_str(text.trim()).unwrap();
            let n = sim.night("scrim1").unwrap().clone();
            let text = text.replace(v["id"].as_str().unwrap(), &night::match_id(&sim, &n));
            let mut so = night::parse_so_far(&text, &night::match_id(&sim, &n), &sim, &n).unwrap();
            so.log.truncate(7);
            let n = sim.night_mut("scrim1").unwrap();
            n.state = "stopped".into();
            n.so_far = Some(so);
            // (paused: the player opened the game while bots played it; crash.rs judges it so, U-062)
            let text = crash::words("quit", "busy_game", false, false, false, false, true, Some(8));
            let error = Some("Counter-Strike is open, and bots don't play on the hidden server while it is. Close it to go on.".to_string());
            let evidence = crash::Evidence { server: true, end: "stopped".into(), busy: Some("game".into()), error, ..Default::default() };
            let stop = crash::Stop { at: 1_765_000_600, kind: "quit".into(), reason: "busy_game".into(), counts: false, lenient: false, forfeit: false, from_round: Some(8), rounds: Some(7), server: true, text: text.clone(), evidence };
            n.note = text;
            n.extra.insert("stoplog".into(), json!([stop]));
        }
        put("stopped", view(&sim, None));
        play(&mut c, "scrim1", "scrim1.json");
        put("after-scrim", view(&c, None));
        // answered: Jace's move (moved), Vex's jerseys, and the rest with the first answer
        for i in 0..c.events.len() {
            story::answer(&mut c, i, 0).unwrap();
        }
        put("answered", view(&c, None));
        play(&mut c, "w1", "match1.json");
        put("after-match", view(&c, None));
        // the league three weeks on: your weeks 2 and 3 from the quick model (in place of nights
        // played), the week's others as the level has them, and one being played by bots now
        let mut lg = c.clone();
        lg.events.clear();
        for (w, seed) in [("w2", 11u64), ("w3", 12)] {
            let n = lg.night(w).unwrap().clone();
            let us = season::five(&lg, &lg.clan.id.clone()).into_iter().cloned().collect::<Vec<_>>();
            let them = season::five(&lg, &n.vs).into_iter().cloned().collect::<Vec<_>>();
            let mut o = quick::play(&us.iter().collect::<Vec<_>>(), &them.iter().collect::<Vec<_>>(), 30, true, seed);
            o.how = if w == "w2" { "skip".into() } else { "play".into() };
            let nn = lg.night_mut(w).unwrap();
            nn.state = "done".into();
            nn.result = Some(o.clone());
            lg.week += 1;
            season::after_my_night(&mut lg, &n, &o);
        }
        // (the real ones: all but the last done by bots, the last running)
        let q = lg.league.as_ref().unwrap().queue.clone();
        for (k, i) in q.iter().enumerate() {
            if k + 1 < q.len() {
                let f = lg.league.as_ref().unwrap().fixtures[*i].clone();
                let o = quick::play(&season::five(&lg, &f.a), &season::five(&lg, &f.b), 30, true, *i as u64);
                season::real_done(&mut lg, *i, &o);
            } else {
                lg.league.as_mut().unwrap().running = Some((*i, season::fixture_match_id(&lg, *i, 1)));
            }
        }
        let mut v = view(&lg, None);
        v["league_sim"] = json!({"run": {"kind": "career", "phase": "playing", "detail": "Round 12 of 30: 7 - 4", "error": null}, "active": true, "elapsed": 400, "left": 700, "fraction": 0.36});
        put("league", v);
        // your own clan: just made, then two signed and one candidate's report read
        let clan = tryouts::own_clan("Midnight Mice", "MM", "tag|", "fi", &["#3a1f5c".into(), "#1b102b".into(), "#f2c14e".into()]).unwrap();
        let mut own = new_own_career("c-20430-2", "cstrike", 1_765_000_000, clan);
        put("own-new", view(&own, None));
        tryouts::sign(&mut own, "t2").unwrap();
        tryouts::sign(&mut own, "t3").unwrap();
        tryouts::report(&mut own, "t1").unwrap();
        put("own-tryouts", view(&own, None));
                // a season to its end (every match of yours won, the rest from the quick model), then the next
        let mut end = new_career("c-20430-3", "cstrike", 1_765_000_000);
        end.league.as_mut().unwrap().level = "quick".into();
        for _ in 0..12 {
            let Some(n) = end.nights.iter().find(|n| n.state != "done" && n.kind == "match").cloned() else { break };
            let us: Vec<Player> = season::five(&end, "bh").into_iter().cloned().collect();
            let them: Vec<Player> = season::five(&end, &n.vs).into_iter().cloned().collect();
            let mut o = quick::play(&us.iter().collect::<Vec<_>>(), &them.iter().collect::<Vec<_>>(), 30, true, 99);
            if o.score[0] <= o.score[1] {
                o.score = [16, o.score[0].min(14)];
            }
            o.how = "quick".into();
            end.events.clear();
            finish_night(&mut end, &n, o);
            end.events.clear();
        }
        assert_eq!(end.league.as_ref().unwrap().ended, "champions");
        put("season-end", view(&end, None));
        ladder::next_season(&mut end, &|m| m.to_string()).unwrap();
        put("next-season", view(&end, None));
                // the World Cyber Gathering: invited (the Invite final lost), then the groups won and the semifinal's veto
        let mut lan = new_career("c-20430-4", "cstrike", 1_765_000_000);
        {
            let s = lan.league.as_mut().unwrap();
            s.division = "invite".into();
            s.ended = "final".into();
            s.fixtures.push(league::Fixture { week: 10, stage: "final".into(), a: "ns".into(), b: "bh".into(), score: Some([16, 12]), map: "de_inferno".into(), ..Default::default() });
        }
        lan.fund = 300;
        lan.events.clear();
        put("worlds-invited", view(&lan, None));
        worlds::go(&mut lan, &|m| m.to_string()).unwrap();
        for _ in 0..3 {
            let n = lan.nights.iter().find(|n| n.kind == "lan" && n.state != "done").cloned().unwrap();
            let us: Vec<Player> = season::five(&lan, "bh").into_iter().cloned().collect();
            let them: Vec<Player> = season::five(&lan, &n.vs).into_iter().cloned().collect();
            let mut o = quick::play(&us.iter().collect::<Vec<_>>(), &them.iter().collect::<Vec<_>>(), 30, true, 5);
            o.score = [16, o.score[1].min(14)];
            o.how = "quick".into();
            o.map = n.map.clone();
            finish_night(&mut lan, &n, o);
            lan.events.clear();
        }
        put("worlds-veto", view(&lan, None));
        // Consequences: a lost match on Relaxed (it can be replayed), Hardcore with warnings and a
        // night stopped once, a Hardcore clan that died (its memorial), and the list with it
        let mut relaxed = c.clone();
        relaxed.consequences = "relaxed".into();
        let mut v = view(&relaxed, None);
        assert!(relaxed.night("w1").and_then(|n| n.result.as_ref()).is_some_and(|o| o.score[0] < o.score[1]), "the bench match was lost");
        v["consequences"]["replay"] = json!("w1");
        put("relaxed-lost", v);
        let mut hard = sim.clone();
        hard.consequences = "hardcore".into();
        hard.fund = -12;
        {
            let n = hard.night_mut("scrim1").unwrap();
            n.how = "play".into();
            n.extra.insert("stops".into(), json!(1));
        }
        for _ in 0..3 {
            consequences::after_week(&mut hard, true);
        }
        let unhappy = hard.players.iter().find(|p| p.clan == hard.clan.id && !p.bench).map(|p| p.id.clone()).unwrap();
        if let Some(p) = hard.player_mut(&unhappy) {
            p.morale = -4;
            p.feel = -3;
        }
        put("hardcore-warn", view(&hard, None));
        let mut dead = end.clone();
        dead.id = "c-20430-5".into();
        dead.consequences = "hardcore".into();
        dead.extra.insert("history".into(), json!([{"season": "winter", "year": 2003, "division": "open", "place": 3, "clans": 8, "won": 4, "lost": 3, "ended": "missed", "moments": [{"key": "closeWin", "vs": "Dial-Up Demons", "us": 16, "them": 14, "map": "de_inferno"}]}]));
        consequences::die(&mut dead, "walkout", 1_765_400_000);
        put("dead", view(&dead, None));
        put("list-fallen", json!({"careers": [summary(&c), summary(&dead)]}));
        // Real time: the match night days away (closed), then minutes away (open, the bots asked to
        // play it), and a no-show
        let mut rt = new_career("c-20430-6", "cstrike", 1_765_000_000);
        pace::set_up(&mut rt, "realtime", &[0, 3], pace::DEFAULT_MINUTE).unwrap();
        story::answer(&mut rt, 0, 0).ok();
        rt.events.clear();
        let t0 = now();
        pace::schedule(&mut rt, t0 + 2 * 86400, &pace::offset);
        put("realtime", view(&rt, None));
        let mut open = rt.clone();
        open.night_mut("scrim1").unwrap().state = "done".into();
        open.night_mut("scrim1").unwrap().how = "declined".into();
        open.night_mut("scrim1").unwrap().note = "fellThrough".into();
        open.night_mut("w1").unwrap().extra.insert("at".into(), json!(t0 + 300));
        pace::set_auto(&mut open, "w1", true).unwrap();
        put("realtime-open", view(&open, None));
        let mut missed = open.clone();
        let n = missed.night("w1").unwrap().clone();
        finish_night(&mut missed, &n, pace::no_show(&n));
        pace::after_no_show(&mut missed, &n);
        put("realtime-noshow", view(&missed, None));
        // kicked: Vex (a hothead star, kicked by the topic) back for revenge in Rampage Gaming
        let mut kicked = c.clone();
        {
            let p = kicked.player_mut("leek").unwrap();
            p.stats.aggression = 95;
            p.feel = -4;
        }
        assert_eq!(kick::kick(&mut kicked, "leek", false).unwrap(), "revenge");
        put("kicked", view(&kicked, None));
        // taking over: the clans to pick from, then Rampage Gaming taken over
        put("world", json!({"clans": takeover::options(&new_career("c-world", "cstrike", 1_765_000_000))}));
        let mut taken = new_career("c-20430-7", "cstrike", 1_765_000_000);
        takeover::take_over(&mut taken, "ns", &|m| m.to_string()).unwrap();
        put("takeover", view(&taken, None));
        // your role: Mara calls, you start as the AWPer; the last match's record of his calls
        let mut called = c.clone();
        role::set(&mut called, None, Some("awp"), Some("celery")).unwrap();
        if let Some(o) = called.night_mut("w1").and_then(|n| n.result.as_mut()) {
            for (i, r) in o.log.iter_mut().enumerate() {
                r.you = Some((if i % 4 == 0 { 0 } else { 1 }, "BombsiteB".into()));
            }
            o.calls = [2, 1, 1];
        }
        put("role", view(&called, None));
        // practice: what the match taught (with a practice record on its rounds), and a practice match put on
        let mut prac = c.clone();
        if let Some(o) = prac.night_mut("w1").and_then(|n| n.result.as_mut()) {
            for (i, r) in o.log.iter_mut().enumerate() {
                r.rec = vec![1 + (i % 2) as u8, (i % 3 == 0) as u8, 2, (i % 4 == 0) as u8];
                // (the plans each side began the round with, as the brain names them)
                r.plans = vec![if i % 3 == 0 { "Split B" } else { "Execute A" }.into(), if i % 2 == 0 { "3-1-1 A" } else { "2-2-1 B" }.into()];
            }
        }
        let w1 = prac.night("w1").unwrap().clone();
        let o = w1.result.clone().unwrap();
        knows::after_night(&mut prac, &Night { kind: "scrim".into(), ..w1.clone() }, &o);
        knows::practice_night(&mut prac, "spar", "rival").unwrap();
        // (the Locker room answered: the night's buttons show)
        for i in 0..prac.events.len() {
            let _ = story::answer(&mut prac, i, 0);
        }
        put("practice", view(&prac, None));
        // the era's finale: winter 2007 over; and the Hall of Fame with its legacy and a fallen clan
        let mut fin = end.clone();
        fin.id = "c-20430-8".into();
        fin.year = era::FINALE_YEAR;
        fin.season = "winter".into();
        fin.league.as_mut().unwrap().ended = "final".into();
        put("finale", view(&fin, None));
        let mut l = consequences::memorial(&fin, "finale", 1_765_500_000);
        l["clan"] = json!(fin.clan.name);
        l["career"] = json!(fin.id);
        let mut f2 = consequences::dead(&dead).unwrap();
        f2["clan"] = json!("Midnight Mice");
        f2["career"] = json!(dead.id);
        put("hall", json!({"hall": [l, f2]}));
        // a night being played, Mara calling: the calls from the phone or the overlay
        let mut calling = playing.clone();
        role::set(&mut calling, None, None, Some("celery")).unwrap();
        calling.night_mut("scrim1").unwrap().how = "play".into();
        put("calling", view(&calling, Some(json!({"live": {"id": "c_20430_1_scrim1_1", "phase": "live", "round": 7, "maxrounds": 12, "half": 2, "overtime": 0, "score": [4, 3]}, "game": {"running": true, "seen": true, "since": 300}}))));
                // what the page posts back: the fixtures are what the app would answer
        println!("fixtures in {}", out.display());
    }

    #[test]
    fn turning_a_scrim_down_and_a_quick_night() {
        let mut c = new_career("c-dq", "cstrike", 1);
        // only the next night, and only a scrim
        assert!(decline(&mut c, "w1").is_err());
        let celery = c.player("celery").unwrap().morale;
        decline(&mut c, "scrim1").unwrap();
        assert_eq!((c.night("scrim1").unwrap().state.as_str(), c.night("scrim1").unwrap().how.as_str()), ("done", "declined"));
        // Mara (the most teamwork) wanted the practice
        assert_eq!(c.player("celery").unwrap().morale, (celery - 1).clamp(-5, 5));
        assert!(c.messages.iter().any(|m| m.key == "irc.scrimDeclined"));
        // a quick night: the bench in your place, every round, the same every time
        let n = c.night("w1").unwrap().clone();
        let o = quick_night(&c, &n);
        assert_eq!(o.how, "quick");
        assert_eq!(o.teams[0].len(), 5);
        assert!(o.teams[0].iter().any(|l| l.id == "ethan"));
        assert_eq!(quick_night(&c, &n), o);
        finish_night(&mut c, &n, o);
        assert_eq!(c.night("w1").unwrap().state, "done");
        assert_eq!(c.week, 2);
        assert!(c.league.as_ref().unwrap().fixtures[0].score.is_some());
    }

    #[test]
    fn your_own_clan_from_tryouts_to_its_first_night() {
        let clan = tryouts::own_clan("Midnight Mice", "MM", "tag|", "fi", &[]).unwrap();
        let mut c = new_own_career("c-own2", "cstrike", 1, clan);
        assert_eq!((c.clan.id.as_str(), c.name.as_str()), ("own", "Midnight Mice"));
        assert!(!c.players.iter().any(|p| p.clan == world::HOME.id));
        assert_eq!(c.players.iter().filter(|p| p.clan == tryouts::TRIAL).count(), 8);
        // your home country's region (Finland: the EuroLeague Open) with you in it, week 1 against
        // its rival (eXcellence, as Rampage Gaming is the CXL's; regions.rs)
        assert!(c.league.as_ref().unwrap().clans.contains(&"own".to_string()));
        assert_eq!((c.league.as_ref().unwrap().name.as_str(), c.night("w1").unwrap().vs.as_str()), ("EuroLeague Open", "euo7"));
        // the channel and #findclan
        assert!(c.messages.iter().any(|m| m.chan == "#findclan"));
        // no nights before four are signed; a tryout night is fine
        assert!(ready_to_start(&mut c, "scrim1", "play", false).is_err());
        let t = tryouts::tryout_night(&mut c, "t1").unwrap();
        assert!(ready_to_start(&mut c, &t, "skip", false).is_ok());
        // a tryout night from the quick model: done, and you know him now
        let n = c.night(&t).unwrap().clone();
        let o = quick_night(&c, &n);
        assert_eq!(o.teams[0].len(), 2);
        finish_night(&mut c, &n, o);
        assert_eq!(tryouts::known(c.player("t1").unwrap()), "seen");
        assert_eq!(c.week, 1, "a tryout isn't a week");
        for p in ["t1", "t2", "t3", "t5"] {
            tryouts::sign(&mut c, p).unwrap();
        }
        assert!(ready_to_start(&mut c, "scrim1", "play", false).is_ok());
        // the view: candidates' numbers hidden, yours shown
        let v = view(&c, None);
        let cand = v["career"]["players"].as_array().unwrap().iter().find(|p| p["id"] == "t4").unwrap();
        assert_eq!(cand["stats"]["aim"], 0);
        assert!(cand["range"]["aim"].is_array());
        assert_eq!(v["tryouts"]["signed"], 4);
        // the Locker room speaks with your own people
        let nn = c.night("scrim1").unwrap().clone();
        let o = quick_night(&c, &nn);
        finish_night(&mut c, &nn, o);
        let ours: Vec<String> = c.players.iter().filter(|p| p.clan == "own").map(|p| p.id.clone()).collect();
        assert!(c.messages.iter().filter(|m| m.night == "scrim1" && m.chan == "#clan").all(|m| m.who == "*" || ours.contains(&m.who)), "nobody from Basement Heroes");
    }

    #[test]
    fn lowering_match_simulation_stops_the_hidden_match_first() {
        // (K-02: settling the queue cleared `running` first, so the hidden server played on unseen)
        let mut c = new_career("c-lvl", "cstrike", 1);
        let me = c.clan.id.clone();
        let i = {
            let s = c.league.as_mut().unwrap();
            s.level = "balanced".into();
            let i = (0..s.fixtures.len()).find(|&i| s.fixtures[i].score.is_none() && s.fixtures[i].a != me && s.fixtures[i].b != me).unwrap();
            if !s.queue.contains(&i) {
                s.queue.push(i);
            }
            s.running = Some((i, "m_running".into()));
            i
        };
        let before = YIELDED.with(|y| y.get());
        set_level(&mut c, "quick").unwrap();
        assert_eq!(YIELDED.with(|y| y.get()), before + 1, "the running match was stopped");
        let s = c.league.as_ref().unwrap();
        assert!(s.running.is_none() && s.fixtures[i].score.is_some() && !s.queue.contains(&i));
        // (raising it again stops nothing)
        set_level(&mut c, "balanced").unwrap();
        assert_eq!(YIELDED.with(|y| y.get()), before + 1);
    }

    #[test]
    fn a_coach_needs_five_signed() {
        // (K-05: "sign 4", then every night four against five)
        let clan = tryouts::own_clan("Midnight Mice", "MM", "tag|", "fi", &["#3a1f5c".into(), "#1b102b".into(), "#f2c14e".into()]).unwrap();
        let mut c = new_own_career("c-coach5", "cstrike", 1, clan);
        for id in ["t1", "t2", "t3", "t4"] {
            tryouts::sign(&mut c, id).unwrap();
        }
        assert!(tryouts::ready(&c));
        role::set(&mut c, Some("coach"), None, None).unwrap();
        assert_eq!((tryouts::need(&c), tryouts::ready(&c)), (5, false));
        assert_eq!(view(&c, None)["tryouts"]["need"], 5);
        let next = c.next_playable().unwrap().id.clone();
        let mut t = c.clone();
        t.events.clear();
        let e = ready_to_start(&mut t, &next, "watch", false).unwrap_err();
        assert!(e.contains("coach"), "{e}");
        tryouts::sign(&mut c, "t5").unwrap();
        assert!(tryouts::ready(&c));
    }

    #[test]
    fn calls_reach_a_night_you_play_or_watch() {
        // (K-01: the Coach watches from the side and calls; a bots night on the hidden server isn't in your game)
        let mut c = new_career("c-call", "cstrike", 1);
        assert!(!calls_in_game(&c), "nothing on");
        for (how, yes) in [("play", true), ("watch", true), ("skip", false)] {
            let n = c.night_mut("scrim1").unwrap();
            n.state = "playing".into();
            n.how = how.into();
            assert_eq!(calls_in_game(&c), yes, "{how}");
        }
    }

    #[test]
    fn starting_a_night() {
        let mut c = new_career("c-s", "cstrike", 1);
        assert!(ready_to_start(&mut c, "w1", "play", false).is_err(), "not the next one");
        let n = ready_to_start(&mut c, "scrim1", "watch", false).unwrap();
        assert_eq!((n.how.as_str(), n.starts), ("watch", 1));
        // a stopped night: going on keeps the night so far, starting over drops it
        let so = save::Outcome { log: vec![save::Round { w: 0, side: "CT".into(), ..Default::default() }], ..Default::default() };
        c.night_mut("scrim1").unwrap().so_far = Some(so.clone());
        c.night_mut("scrim1").unwrap().note = "the hidden server closed".into();
        let n = ready_to_start(&mut c, "scrim1", "skip", true).unwrap();
        assert_eq!((n.so_far.as_ref(), n.starts, n.note.as_str()), (Some(&so), 2, ""));
        // (Standard: it only goes on; Relaxed: it can start over and the rounds go)
        assert!(ready_to_start(&mut c, "scrim1", "play", false).is_err());
        assert!(c.night("scrim1").unwrap().so_far.is_some());
        c.consequences = "relaxed".into();
        assert!(ready_to_start(&mut c, "scrim1", "play", false).unwrap().so_far.is_none());
        c.consequences = "standard".into();
        // the Locker room first, and one night with bots at a time
        c.events.push(save::Event { id: "poach".into(), ..Default::default() });
        assert!(ready_to_start(&mut c, "scrim1", "play", false).is_err());
        c.events.clear();
        c.night_mut("w1").unwrap().state = "simulating".into();
        assert!(ready_to_start(&mut c, "scrim1", "play", false).is_err());
        c.night_mut("w1").unwrap().state = "next".into();
        c.night_mut("scrim1").unwrap().state = "simulating".into();
        assert!(ready_to_start(&mut c, "scrim1", "play", false).is_err(), "not the one the bots are playing either");
    }

    /// R-006: a Hardcore transfer writes its file into the career's folder before the career is
    /// locked, the file comes in on another computer, and /transfer-file gives it again
    #[tokio::test(flavor = "multi_thread")]
    async fn a_transfer_file_is_kept_before_the_lock() {
        let mut c = new_career("c-transferkeep", "cstrike", 1);
        c.consequences = "hardcore".into();
        let dir = save::dir(&c.id);
        let _ = std::fs::remove_dir_all(&dir);
        save::save_to(&dir, &c).unwrap();
        let (file, path) = make_transfer(&save::root(), &mut c, 7).unwrap();
        assert!(path.starts_with(&dir) && path.is_file(), "{}", path.display());
        let (back, _) = save::load_from(&dir).unwrap();
        assert!(consequences::moved(&back), "locked on disk");
        assert_eq!(file["journal"].as_array().unwrap().last().unwrap()["what"], "transfer");
        // the kept file is the one sent, and it comes in on another computer
        let mut h = HeaderMap::new();
        h.insert("x-panel", "1".parse().unwrap());
        let (status, Json(again)) = api_transfer_file(UrlPath(c.id.clone()), h).await;
        assert_eq!((status, &again), (StatusCode::OK, &file));
        // (a career file with everything: K-27)
        assert!(bundle::is_zip(&path));
        let text = bundle::read_career(&path).unwrap();
        assert!(!text.contains("\n "), "written compact");
        let (mut there, _) = save::import(&text, "c-elsewhere").unwrap();
        let other = std::env::temp_dir().join(format!("ls-transfer-other-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&other);
        consequences::accept_import(&other, &mut there, &serde_json::from_str(&text).unwrap()).unwrap();
        assert!(consequences::check_open(&there).is_ok());
        // a career that didn't move has no transfer file to give
        let open = new_career("c-transfernone", "cstrike", 1);
        save::save_to(&save::dir(&open.id), &open).unwrap();
        assert!(kept_transfer(&open.id).is_err());
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_dir_all(save::dir(&open.id));
        let _ = std::fs::remove_dir_all(&other);
    }

    /// S-014: a moved career whose transfer file is only kept here isn't deleted without the
    /// person agreeing to lose that file (code transferOnlyHere); once the file was saved where
    /// they picked, or with lose_transfer, it goes like any career
    #[tokio::test(flavor = "multi_thread")]
    async fn deleting_a_moved_career_never_loses_its_only_transfer_file_silently() {
        let mut h = HeaderMap::new();
        h.insert("x-panel", "1".parse().unwrap());
        let moved = |id: &str| {
            let mut c = new_career(id, "cstrike", 1);
            c.consequences = "hardcore".into();
            let dir = save::dir(&c.id);
            let _ = std::fs::remove_dir_all(&dir);
            save::save_to(&dir, &c).unwrap();
            make_transfer(&save::root(), &mut c, 7).unwrap();
            c
        };
        let c = moved("c-deltransfer-a");
        assert!(consequences::transfer_only_here(&save::dir(&c.id), &load(&c.id).unwrap()));
        assert_eq!(summary(&load(&c.id).unwrap())["transferOnlyHere"], true);
        // no body, or lose_transfer false: refused with the code, nothing gone
        for body in [None, Some(Json(DeleteReq { lose_transfer: false }))] {
            let (_, Json(v)) = api_delete(UrlPath(c.id.clone()), h.clone(), body).await;
            assert_eq!((v["ok"].as_bool(), v["code"].as_str()), (Some(false), Some("transferOnlyHere")), "{v}");
            assert!(v["error"].as_str().unwrap().contains("can't be moved anywhere again"), "{v}");
            assert!(save::load_from(&save::dir(&c.id)).is_some(), "still there");
        }
        // agreed: it goes, transfer file and all
        let (_, Json(v)) = api_delete(UrlPath(c.id.clone()), h.clone(), Some(Json(DeleteReq { lose_transfer: true }))).await;
        assert_eq!(v["ok"], true, "{v}");
        assert!(!save::dir(&c.id).exists());
        // saved where the person picked: an ordinary delete
        let b = moved("c-deltransfer-b");
        let mut on_disk = load(&b.id).unwrap();
        consequences::note_transfer_saved(&mut on_disk, 9);
        save::save_to(&save::dir(&b.id), &on_disk).unwrap();
        assert!(!consequences::transfer_only_here(&save::dir(&b.id), &load(&b.id).unwrap()));
        let (_, Json(v)) = api_delete(UrlPath(b.id.clone()), h.clone(), None).await;
        assert_eq!(v["ok"], true, "{v}");
        // a career that never moved: an ordinary delete
        let open = new_career("c-deltransfer-open", "cstrike", 1);
        save::save_to(&save::dir(&open.id), &open).unwrap();
        assert!(!consequences::transfer_only_here(&save::dir(&open.id), &open));
        let (_, Json(v)) = api_delete(UrlPath(open.id.clone()), h, None).await;
        assert_eq!(v["ok"], true, "{v}");
    }

    /// T-018: a transfer file downloaded on a phone counts as a copy once the app knows it's there
    /// whole (checked: the share sheet saved it, or the picked download read back whole); a plain
    /// download is only noted, and the delete still asks about the file. Only this career's file.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_phone_download_counts_once_the_app_knows_it_finished() {
        let mut h = HeaderMap::new();
        h.insert("x-panel", "1".parse().unwrap());
        let mut c = new_career("c-phonetransfer", "cstrike", 1);
        c.consequences = "hardcore".into();
        let dir = save::dir(&c.id);
        let _ = std::fs::remove_dir_all(&dir);
        save::save_to(&dir, &c).unwrap();
        let (file, _) = make_transfer(&save::root(), &mut c, 7).unwrap();
        let tid = file["transfer"].as_str().unwrap().to_string();
        let post = |transfer: &str, checked: bool, h: HeaderMap| api_transfer_downloaded(UrlPath(c.id.clone()), h, Json(DownloadedReq { transfer: transfer.into(), checked }));
        // not the panel: refused
        let (status, _) = post(&tid, true, HeaderMap::new()).await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        // another file's id: refused, nothing noted
        let (_, Json(v)) = post("0123456789abcdef", true, h.clone()).await;
        assert!(v["error"].as_str().unwrap().contains("isn't this career's transfer file"), "{v}");
        assert!(consequences::transfer_only_here(&dir, &load(&c.id).unwrap()));
        // a download nothing says finished: noted, still the only copy the app knows of
        let (_, Json(v)) = post(&tid, false, h.clone()).await;
        assert_eq!((v["ok"].as_bool(), v["saved"].as_bool()), (Some(true), Some(false)), "{v}");
        let now = load(&c.id).unwrap();
        assert!(consequences::transfer_only_here(&dir, &now));
        assert!(summary(&now)["transferDownloaded"].as_u64().is_some());
        let (_, Json(v)) = api_delete(UrlPath(c.id.clone()), h.clone(), None).await;
        assert_eq!(v["code"], "transferOnlyHere", "{v}");
        // known whole on the phone: an ordinary delete
        let (_, Json(v)) = post(&tid, true, h.clone()).await;
        assert_eq!(v["saved"], true, "{v}");
        let now = load(&c.id).unwrap();
        assert!(!consequences::transfer_only_here(&dir, &now));
        assert_eq!(summary(&now)["transferOnlyHere"], false);
        let (_, Json(v)) = api_delete(UrlPath(c.id.clone()), h.clone(), None).await;
        assert_eq!(v["ok"], true, "{v}");
        // a career that never moved has no transfer file to have downloaded
        let open = new_career("c-phonetransfer-open", "cstrike", 1);
        save::save_to(&save::dir(&open.id), &open).unwrap();
        let (_, Json(v)) = api_transfer_downloaded(UrlPath(open.id.clone()), h, Json(DownloadedReq { transfer: tid, checked: true })).await;
        assert!(v["error"].is_string(), "{v}");
        let _ = std::fs::remove_dir_all(save::dir(&open.id));
    }

    /// R-003: the import route takes a career file past axum's 2 MB default body limit (a file
    /// that big is read and judged, never refused with a bare 413)
    #[tokio::test]
    async fn a_big_career_file_reaches_the_import() {
        use std::sync::{Arc, Mutex, OnceLock, RwLock};
        use tower::ServiceExt;
        let host = "127.0.0.1:8027";
        let st = Arc::new(crate::server::AppState { current: RwLock::new(None), hosts: RwLock::new(vec![host.into()]), lan_hosts: RwLock::new(vec![]), token: RwLock::new(String::new()), app: OnceLock::new(), phone: Mutex::new(crate::app_api::Phone::default()) });
        // 6 MB of a file that isn't a career: the handler's own answer comes back
        let text = format!("{{\"format\": \"nope\", \"pad\": \"{}\"}}", "x".repeat(6 << 20));
        let req = axum::http::Request::builder()
            .method("POST")
            .uri("/api/career/import")
            .header("host", host)
            .header("x-panel", "1")
            .header("content-type", "application/json")
            .body(axum::body::Body::from(json!({"text": text}).to_string()))
            .unwrap();
        let res = crate::server::router(st, crate::server::Listener::Local).oneshot(req).await.unwrap();
        assert_ne!(res.status(), StatusCode::PAYLOAD_TOO_LARGE);
        let body = axum::body::to_bytes(res.into_body(), 1 << 20).await.unwrap();
        let v: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(v["error"], "That isn't a Loner-Strike career file.", "{v}");
        // past the cap: told it's too big, in words
        assert_eq!(save::import(&"x".repeat(save::IMPORT_MAX + 1), "c-x").unwrap_err(), save::too_big());
    }

    /// K-27: a career file brings its recordings, scrapbook and site; a Hardcore transfer whose
    /// file fails to unpack isn't used up by it, and comes in whole afterwards
    #[test]
    fn a_career_file_comes_in_with_everything() {
        let base = std::env::temp_dir().join(format!("ls-bundle-import-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let (here, recs, there, recs2) = (base.join("here"), base.join("recs"), base.join("there"), base.join("recs2"));
        std::fs::create_dir_all(&recs).unwrap();
        let mut c = new_career("c-1", "cstrike", 1);
        c.consequences = "hardcore".into();
        let rec = "career-c_1_w1_1.csv";
        std::fs::write(recs.join(rec), "t,x\n0,1\n").unwrap();
        c.nights[0].state = "done".into();
        c.nights[0].result = Some(Outcome { recording: Some(rec.into()), ..Default::default() });
        let dir = here.join(&c.id);
        std::fs::create_dir_all(dir.join("site")).unwrap();
        std::fs::write(dir.join("site").join("banner.png"), b"\x89PNG\r\n\x1a\nx").unwrap();
        // (a season behind it, moved out beside career.json: its Locker room and stats come too)
        c.extra.insert("history".into(), json!([{"season": "spring", "year": 2004}]));
        archive::move_season(&mut c);
        c.moved.stats = vec![json!({"season": "spring", "year": 2004, "matches": [{"night": "w1"}]})];
        let spring = c.moved.seasons[0].clone();
        save::save_to(&dir, &c).unwrap();
        let mut c = save::load_from(&dir).unwrap().0;
        let tid = consequences::begin_transfer(&mut c).unwrap();
        let mut file = save::export(&dir, &c);
        file["transfer"] = json!(tid);
        let good = base.join("good.lscareer");
        bundle::write(&good, &file, &bundle::parts(&c, &dir, &recs)).unwrap();
        // a file with something that doesn't belong: refused, nothing left, the transfer not used
        let evil = base.join("evil.lscareer");
        {
            use std::io::Write;
            let mut z = zip::ZipWriter::new(std::fs::File::create(&evil).unwrap());
            let o = zip::write::SimpleFileOptions::default();
            z.start_file(bundle::CAREER, o).unwrap();
            z.write_all(serde_json::to_string(&file).unwrap().as_bytes()).unwrap();
            z.start_file("../../escape.txt", o).unwrap();
            z.write_all(b"x").unwrap();
            z.finish().unwrap();
        }
        assert!(import_bundle(&there, &evil, &recs2).is_err());
        assert!(!base.join("escape.txt").exists() && std::fs::read_dir(&there).map(|d| d.count()).unwrap_or(0) == 0);
        let back = import_bundle(&there, &good, &recs2).unwrap();
        assert!(consequences::check_open(&back).is_ok());
        assert!(recs2.join(rec).is_file());
        assert!(there.join(&back.id).join("site").join("banner.png").is_file());
        let moved = save::load_from(&there.join(&back.id)).unwrap().0;
        assert_eq!(archive::read(&there.join(&back.id), &moved, "2004-spring"), Some(spring), "the past season's Locker room came with it");
        assert_eq!(archive::stats(&there.join(&back.id), &moved).len(), 1, "and its stats");
        // once used, never again on this computer
        assert!(import_bundle(&there, &good, &recs2).is_err());
        let _ = std::fs::remove_dir_all(&base);
    }

    /// K-27: the file route takes a career file far past any JSON body limit, in as it comes
    #[tokio::test]
    async fn a_big_career_file_reaches_the_file_import() {
        use std::sync::{Arc, Mutex, OnceLock, RwLock};
        use tower::ServiceExt;
        let host = "127.0.0.1:8027";
        let st = Arc::new(crate::server::AppState { current: RwLock::new(None), hosts: RwLock::new(vec![host.into()]), lan_hosts: RwLock::new(vec![]), token: RwLock::new(String::new()), app: OnceLock::new(), phone: Mutex::new(crate::app_api::Phone::default()) });
        // 40 MB that isn't a career file (past the old 32 MB cap): the handler's own answer
        let req = axum::http::Request::builder()
            .method("POST")
            .uri("/api/career/import-file")
            .header("host", host)
            .header("x-panel", "1")
            .header("content-type", "application/octet-stream")
            .body(axum::body::Body::from(vec![b'P'; 40 << 20]))
            .unwrap();
        let res = crate::server::router(st, crate::server::Listener::Local).oneshot(req).await.unwrap();
        assert_ne!(res.status(), StatusCode::PAYLOAD_TOO_LARGE);
        let body = axum::body::to_bytes(res.into_body(), 1 << 20).await.unwrap();
        let v: Value = serde_json::from_slice(&body).unwrap();
        assert!(v["error"].is_string(), "{v}");
    }

    #[test]
    fn ids_are_fresh() {
        let d = std::env::temp_dir().join(format!("ls-career-ids-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let a = fresh_id(&d);
        std::fs::create_dir_all(d.join(&a)).unwrap();
        let b = fresh_id(&d);
        assert!(save::valid_id(&a) && save::valid_id(&b) && a != b);
        let _ = std::fs::remove_dir_all(&d);
    }

    /// S-013: a career exported and imported again on this computer names the same recordings;
    /// replaying the last lost night in the original keeps the file the copy still names, and
    /// once nobody names it, a replay lets it go
    #[test]
    fn replaying_a_night_keeps_the_recording_a_copy_names() {
        let recs = std::env::temp_dir().join(format!("ls-replay-recs-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&recs);
        std::fs::create_dir_all(&recs).unwrap();
        let mut a = new_career("c-replayshared-a", "cstrike", 1);
        a.consequences = "relaxed".into();
        let dir_a = save::dir(&a.id);
        let _ = std::fs::remove_dir_all(&dir_a);
        std::fs::create_dir_all(&dir_a).unwrap();
        let night = a.nights[0].id.clone();
        consequences::keep_before(&dir_a, &a, &night);
        let name = "career-c_replayshared_w1.csv".to_string();
        std::fs::write(recs.join(&name), b"x").unwrap();
        a.nights[0].state = "done".into();
        a.nights[0].result = Some(save::Outcome { score: [4, 8], rounds: 12, recording: Some(name.clone()), ..Default::default() });
        save::save_to(&dir_a, &a).unwrap();
        // the copy: exported and imported again on this computer
        let file = save::export(&dir_a, &a).to_string();
        let (b, _) = save::import(&file, "c-replayshared-b").unwrap();
        assert_eq!(b.nights[0].result.as_ref().unwrap().recording.as_deref(), Some(name.as_str()), "the copy names the same file");
        save::save_to(&save::dir(&b.id), &b).unwrap();
        let back = replay_night(&dir_a, &recs, &mut a.clone(), &night).unwrap();
        assert_eq!(back.nights[0].state, "next");
        assert!(recs.join(&name).exists(), "the copy's recording is still there");
        // with the copy gone, nobody else names it: a replay lets it go
        let _ = std::fs::remove_dir_all(save::dir(&b.id));
        consequences::keep_before(&dir_a, &back, &night);
        replay_night(&dir_a, &recs, &mut a.clone(), &night).unwrap();
        assert!(!recs.join(&name).exists(), "nobody names it now");
        let _ = std::fs::remove_dir_all(&dir_a);
        let _ = std::fs::remove_dir_all(&recs);
    }

    /// F7-02: the stats export's dialog opens on the computer's screen: a signed-in phone is refused
    /// before anything is looked up
    #[tokio::test]
    async fn the_phone_cant_open_the_stats_export_dialog() {
        use std::sync::{Arc, Mutex, OnceLock, RwLock};
        use tower::ServiceExt;
        let token = "testtoken0123456789";
        let lan = "192.168.1.5:8028";
        let st = Arc::new(crate::server::AppState { current: RwLock::new(None), hosts: RwLock::new(vec![]), lan_hosts: RwLock::new(vec![lan.into()]), token: RwLock::new(token.into()), app: OnceLock::new(), phone: Mutex::new(crate::app_api::Phone::default()) });
        for format in ["csv", "json"] {
            let req = axum::http::Request::builder()
                .method("POST")
                .uri(format!("/api/career/c-nosuch/stats/export?t={token}"))
                .header("host", lan)
                .header("x-panel", "1")
                .header("content-type", "application/json")
                .body(axum::body::Body::from(json!({"format": format}).to_string()))
                .unwrap();
            let res = crate::server::router(st.clone(), crate::server::Listener::Lan).oneshot(req).await.unwrap();
            assert_eq!(res.status(), StatusCode::FORBIDDEN, "{format}");
        }
    }

    /// careerflow: after reopening the app, Get ready's Play pointed at a rest night ("Rest night
    /// against , . First to 1 of 0 rounds") and Let bots play asked to play it on de_dust2
    #[test]
    fn a_rest_night_is_never_the_night_to_play() {
        let mut c = new_career("c-restplay", "cstrike", 1);
        c.nights.insert(0, rest::night_for(1));
        assert_eq!(c.next_night().unwrap().kind, rest::KIND, "the rest night is next in the calendar");
        assert_eq!(c.next_playable().unwrap().id, "scrim1");
        // the view's night for Get ready, the lineup and Play: the scrim, never the rest night
        let v = view(&c, None);
        assert_eq!(v["next"]["id"], "scrim1", "{}", v["next"]);
        assert!(!v["next"]["away"].as_array().unwrap().is_empty(), "a real opponent's five");
        // starting the rest night itself is refused with why; the scrim starts (the rest passes by itself)
        let e = ready_to_start(&mut c.clone(), "r1", "skip", false).unwrap_err();
        assert!(e.contains("rest night"), "{e}");
        ready_to_start(&mut c, "scrim1", "skip", false).unwrap();
        assert_eq!(c.night("r1").unwrap().state, "done");
    }

    /// careerflow: a league match the hidden server couldn't start ("Set up the game on this
    /// computer first.") was a silent `false`: it never settled and never showed
    #[test]
    fn a_league_match_that_cant_start_says_why_and_never_hangs() {
        let mut c = new_career("c-simfail", "cstrike", 1);
        let me = c.clan.id.clone();
        let i = c.league.as_ref().unwrap().fixtures.iter().position(|f| f.week == 1 && f.a != me && f.b != me).unwrap();
        c.league.as_mut().unwrap().queue.push(i);
        let why = "Set up the game on this computer first.";
        assert!(start_failed(&mut c, i, why, 1000));
        let p = c.league.as_ref().unwrap().extra[SIM_PROBLEM].clone();
        assert_eq!((p["fixture"].as_u64(), p["error"].as_str(), p["tries"].as_u64(), p["max"].as_u64()), (Some(i as u64), Some(why), Some(1), Some(season::MAX_TRIES as u64)));
        assert_eq!(c.league.as_ref().unwrap().fixtures[i].note, why, "the League page's note says why too");
        // the page asks often: a try counts once a minute
        assert!(!start_failed(&mut c, i, why, 1030));
        assert_eq!(c.league.as_ref().unwrap().fixtures[i].tries, 1);
        // the view carries it for the Week page
        assert_eq!(view(&c, None)["career"]["league"][SIM_PROBLEM]["error"], why);
        // left alone, the league report settles it after its tries: the week never waits on it
        for (k, at) in [1100u64, 1200, 1300].iter().enumerate() {
            assert!(start_failed(&mut c, i, why, *at));
            assert_eq!(c.league.as_ref().unwrap().fixtures[i].score.is_some(), k == 2);
        }
        let s = c.league.as_ref().unwrap();
        assert_eq!((s.fixtures[i].how.as_str(), s.queue.contains(&i), s.extra.contains_key(SIM_PROBLEM)), ("quick", false, false));
        // or settled at once from the Week page
        let mut c = new_career("c-simfail2", "cstrike", 1);
        c.league.as_mut().unwrap().queue.push(i);
        assert!(!settle_problem(&mut c), "nothing stuck yet");
        start_failed(&mut c, i, "Bots don't know de_x yet: it has no nav.", 5);
        assert!(settle_problem(&mut c));
        let s = c.league.as_ref().unwrap();
        assert!(s.fixtures[i].score.is_some() && !s.queue.contains(&i) && !s.extra.contains_key(SIM_PROBLEM));
    }

    /// careerflow: 3-4 Locker room questions a night, the same win story from the same player every
    /// win, and blame for "dying first 0 times" after every quick-model loss
    #[test]
    fn a_season_of_nights_asks_a_question_or_two_each_and_never_blames_on_nothing() {
        let mut c = new_career("c-locker", "cstrike", 1);
        c.league.as_mut().unwrap().level = "quick".into();
        let mut per_night: Vec<(String, Vec<String>)> = Vec::new();
        for _ in 0..40 {
            // (the Locker room answered: the first choice)
            for i in 0..c.events.len() {
                if c.events[i].answer.is_none() {
                    let _ = story::answer(&mut c, i, 0);
                }
            }
            let Some(n) = c.next_night().cloned() else { break };
            if n.kind == rest::KIND {
                rest::pass(&mut c, &n.id);
                continue;
            }
            if ready_to_start(&mut c, &n.id, "skip", false).is_err() {
                break;
            }
            let n = c.night(&n.id).unwrap().clone();
            let o = quick_night(&c, &n);
            let before = c.events.len();
            finish_night(&mut c, &n, o);
            let asked: Vec<String> = c.events[before..].iter().map(|e| e.id.clone()).collect();
            let open = c.events[before..].iter().filter(|e| e.answer.is_none()).count();
            assert!(open <= story::ASKS_PER_NIGHT, "{}: {asked:?}", n.id);
            per_night.push((n.id.clone(), asked));
            if c.league.as_ref().is_some_and(|s| !s.ended.is_empty()) {
                break;
            }
        }
        assert!(per_night.len() >= 10, "{per_night:?}");
        let all: Vec<&save::Event> = c.events.iter().collect();
        // the quick model counts no first deaths: no blame on a zero count
        assert!(all.iter().filter(|e| e.id == "afterLoss").all(|e| e.args["od"].as_u64().unwrap_or(0) >= 2), "{all:?}");
        // a win's story isn't told on two match nights running, nor by the same one twice running
        let wins: Vec<(usize, &str)> = per_night.iter().enumerate().filter(|(_, (_, a))| a.iter().any(|x| x == "afterWin")).map(|(i, (id, _))| (i, id.as_str())).collect();
        let tellers: Vec<&str> = all.iter().filter(|e| e.id == "afterWin").map(|e| e.who.as_str()).collect();
        assert!(tellers.windows(2).all(|w| w[0] != w[1]), "{tellers:?}");
        assert!(wins.windows(2).all(|w| w[1].0 > w[0].0 + 1), "{wins:?}");
        // the same question isn't asked after two nights running (the star, the worst, a taunt)
        for id in ["scrimStar", "scrimWorst", "rivalTaunt", "afterWin", "afterLoss"] {
            let nights: Vec<usize> = per_night.iter().enumerate().filter(|(_, (_, a))| a.iter().any(|x| x == id)).map(|(i, _)| i).collect();
            assert!(nights.windows(2).all(|w| w[1] > w[0] + 1), "{id} on {nights:?}");
        }
    }
}
