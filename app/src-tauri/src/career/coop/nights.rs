//! Co-op nights on the app's hidden dedicated server (user, 2026-12-10): the host's app starts the
//! night there (tools/health.rs start_coop: every address, not a LAN server, a join password, real
//! time), the host's game joins it like everyone else's, and friends' apps fetch the address and
//! password over the co-op link and join. The host's game crashing doesn't end the night for
//! anyone; a friend dropping never forfeits anything (gm_scrim holds their slot, then a stand-in bot
//! with their stat points plays it).
//!
//! The night is a normal "simulating" night with how = "coop": career/mod.rs brings its result in
//! from the hidden server's folder like a Skip's.

use super::super::save::{Career, Player};
use super::link::Mate;
use super::get;
use crate::server::Shared;
use serde_json::{json, Value};
use std::sync::Mutex;

/// The co-op night running now: (career, night, match id, password, mates playing as people,
/// their SteamIDs)
struct Net {
    career: String,
    night: String,
    match_id: String,
    password: String,
    port: u16,
    mates: Vec<String>,
    steams: Vec<String>,
    /// friends who said their game crashed tonight (said once)
    crashed: Vec<String>,
}

static NET: Mutex<Option<Net>> = Mutex::new(None);

/// How long the host's game waits for the night's server to come up before joining by itself
const HOST_JOIN_WAIT: u64 = 15 * 60;

/// The co-op night of this career on the hidden server now (its night id), if one runs
pub fn running(career: &str) -> Option<String> {
    let g = NET.lock().unwrap_or_else(|e| e.into_inner());
    let n = g.as_ref().filter(|n| n.career == career)?;
    (crate::tools::health::coop_match().as_deref() == Some(n.match_id.as_str())).then(|| n.night.clone())
}

/// Whether a friend plays as a person in tonight's co-op night
pub fn tonight_has(career: &str, mate: &str) -> bool {
    NET.lock().unwrap_or_else(|e| e.into_inner()).as_ref().is_some_and(|n| n.career == career && n.mates.iter().any(|m| m == mate))
}

/// The host's own way into tonight's co-op night on this computer (port, password): his game
/// joins it by itself once the server is up, and again with Join the night after a crash
pub fn host_join(career: &str) -> Option<(u16, String)> {
    running(career)?;
    let g = NET.lock().unwrap_or_else(|e| e.into_inner());
    g.as_ref().filter(|n| n.career == career).map(|n| (n.port, n.password.clone()))
}

/// The host's game joins tonight's co-op night (`restart`: closing a game that's open outside
/// Steam first, once the person said so: servers::launch_join's need_restart_game)
pub fn rejoin(st: &Shared, career: &str, game: &str, restart: bool) -> Result<Value, String> {
    let (port, pw) = host_join(career).ok_or_else(|| crate::i18n::Msg::new("coop.noNightHost", "There's no co-op night on right now.").en())?;
    let game = if game == "czero" { "czero" } else { "cstrike" };
    crate::servers::launch_join(st, game, &format!("127.0.0.1:{port}"), Some(pw), false, restart, true, Vec::new())
}

/// Why a friend in the clan isn't one of tonight's people (people(): in the five, ready, and a
/// SteamID the night's server knows them by)
pub(super) fn not_tonight(c: &Career, m: &Mate) -> String {
    let p = super::player_of(c, &m.id);
    if p.is_none_or(|p| p.bench) {
        return crate::i18n::Msg::new("coop.notTonight", "You aren't in tonight's five. Ask the host to put you in, then answer Ready.").en();
    }
    if m.steam.is_empty() {
        return crate::i18n::Msg::new("coop.noSteamTonight", "The host's app doesn't know your SteamID, so your player is a bot tonight. Send it from the clan's page (Steam has to be running); it counts from the next night.").en();
    }
    crate::i18n::Msg::new("coop.notReadyTonight", "You didn't answer Ready for tonight, so your player is a bot tonight.").en()
}

/// A friend's app asking how to join tonight: only a friend playing tonight, only while it runs
pub fn join_info(c: &Career, m: &Mate) -> Result<Value, String> {
    if running(&c.id).is_none() {
        return Err(crate::i18n::Msg::new("coop.noNight", "There's no co-op night on right now. The host starts it after the ready check.").en());
    }
    let g = NET.lock().unwrap_or_else(|e| e.into_inner());
    let n = g.as_ref().filter(|n| n.career == c.id && n.mates.iter().any(|x| *x == m.id)).ok_or_else(|| not_tonight(c, m))?;
    let k = get(c);
    let address = (!k.game_address.is_empty()).then(|| k.game_address.clone());
    Ok(json!({"ok": true, "address": address, "port": n.port, "password": n.password, "game": c.game}))
}

/// Someone removed (or leaving) mid-night: off the night's list, banned from the night's server and
/// out of the game, and the night's password changes (friends still in tonight fetch the new one
/// over the link when they rejoin; the removed one can't any more)
pub fn revoke(career: &str, steam: &str) {
    let mut g = NET.lock().unwrap_or_else(|e| e.into_inner());
    let Some(n) = g.as_mut().filter(|n| n.career == career) else { return };
    // (never the host himself, whatever SteamID a friend's app claimed)
    let host = crate::steam::own_steamid(None).map(|s| super::link::clean_steam(&s)).unwrap_or_default();
    if steam.is_empty() || crate::control::common::same_steamid(steam, &host) {
        return;
    }
    n.steams.retain(|s| s != steam);
    let pw = password();
    n.password = pw.clone();
    drop(g);
    let steam = steam.to_string();
    std::thread::spawn(move || {
        let _ = crate::tools::health::career_cmd(&format!("sv_password \"{pw}\""));
        if crate::control::common::valid_steamid(&steam) {
            let _ = crate::tools::health::career_cmd(&format!("banid 0 {steam}"));
        }
        let Ok(status) = crate::tools::health::career_cmd("status") else { return };
        for line in status.lines() {
            // #  2 "Name" 7 STEAM_0:1:123 ...
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.iter().any(|p| crate::control::common::same_steamid(p, &steam)) {
                if let Some(uid) = line.split('"').nth(2).and_then(|r| r.split_whitespace().next()).and_then(|u| u.parse::<u32>().ok()) {
                    let _ = crate::tools::health::career_cmd(&crate::control::common::kick_line(uid, "Removed from the clan"));
                }
            }
        }
    });
}

/// A friend's app says their game crashed: never a stop for anyone (the night goes on; their slot
/// is held, then played by a stand-in). Noted in the night's journal, once per friend a night.
/// Whether it's news (false: no co-op night on, or already said).
pub fn crashed(career: &str, mate: &str) -> bool {
    let night = {
        let mut g = NET.lock().unwrap_or_else(|e| e.into_inner());
        let Some(n) = g.as_mut().filter(|n| n.career == career && n.mates.iter().any(|m| m == mate)) else { return false };
        if n.crashed.iter().any(|m| m == mate) {
            return false;
        }
        n.crashed.push(mate.to_string());
        n.night.clone()
    };
    super::super::save::journal(&super::super::save::dir(career), json!({"at": crate::sys::now() as u64, "what": "coop-crash", "night": night, "mate": mate}));
    true
}

/// The host's userid on tonight's server, from its `status`: by his SteamID, else (no tunnel here)
/// the one player joined from this computer (127.0.0.1, the address the host's game joins by; not
/// any 127.x, so a test's friend from 127.0.0.2 isn't taken for the host, as gm_scrim does)
pub fn host_userid(status: &str, host_steam: &str, local_ok: bool) -> Option<u32> {
    let mut local = None;
    for line in status.lines().filter(|l| l.trim_start().starts_with('#')) {
        // #  2 "Name" 7 STEAM_0:1:123 0 05:00 30 0 127.0.0.1:27005
        let Some(rest) = line.rsplit('"').next() else { continue };
        let f: Vec<&str> = rest.split_whitespace().collect();
        let (Some(uid), Some(id)) = (f.first().and_then(|u| u.parse::<u32>().ok()), f.get(1)) else { continue };
        if !host_steam.is_empty() && crate::control::common::same_steamid(id, host_steam) {
            return Some(uid);
        }
        if local_ok && f.last().is_some_and(|a| a.starts_with("127.0.0.1:") || a == &"127.0.0.1" || a.starts_with("loopback")) {
            local = local.or(Some(uid));
        }
    }
    local
}

/// A plan call from the host's overlay or phone on a co-op night: said for him to his team on the night's
/// server (gm_botchat_ask, as Play voice does), so his bots and caller take it as his
pub fn call(c: &Career, line: &str) -> Result<(), String> {
    let words = line.strip_prefix("ask host ").unwrap_or(line);
    let words: String = words.chars().filter(|ch| ch.is_alphanumeric() || matches!(ch, ' ' | '-' | ',')).take(80).collect();
    let status = crate::tools::health::career_cmd("status").map_err(|_| crate::i18n::Msg::new("coop.serverQuiet", "The night's server didn't answer. Try again in a moment.").en())?;
    let host = crate::steam::own_steamid(None).map(|s| super::link::clean_steam(&s)).unwrap_or_default();
    let uid = host_userid(&status, &host, get(c).game_address.is_empty()).ok_or_else(|| crate::i18n::Msg::new("coop.notInGame", "You aren't in tonight's game yet: join it first, then call.").en())?;
    crate::tools::health::career_cmd(&format!("gm_botchat_ask {uid} \"{words}\" team")).map(|_| ()).map_err(|_| crate::i18n::Msg::new("coop.serverQuiet", "The night's server didn't answer. Try again in a moment.").en())
}

/// Every file under the night's folder, as (path inside the game folder, bytes)
pub fn stage_files(stage: &std::path::Path) -> Vec<(String, Vec<u8>)> {
    fn walk(root: &std::path::Path, d: &std::path::Path, out: &mut Vec<(String, Vec<u8>)>) {
        for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(root, &p, out);
            } else if let (Ok(rel), Ok(bytes)) = (p.strip_prefix(root), std::fs::read(&p)) {
                out.push((rel.components().map(|c| c.as_os_str().to_string_lossy().to_string()).collect::<Vec<_>>().join("/"), bytes));
            }
        }
    }
    let mut out = Vec::new();
    walk(stage, stage, &mut out);
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

fn password() -> String {
    use rand::Rng;
    let mut rng = rand::thread_rng();
    (0..16).map(|_| rng.sample(rand::distributions::Alphanumeric) as char).collect()
}

/// The night's minutes on the server at real time: every round at a generous length, overtime,
/// pauses and a margin to start and finish
pub fn minutes_for(maxrounds: u32, overtime: bool) -> u32 {
    let rounds = maxrounds + if overtime { 6 } else { 0 };
    (rounds * 150) / 60 + 30
}

/// The host starts a co-op night: the hidden server comes up with the night's files, then the
/// host's game joins it; friends who answered Ready join from their apps.
pub fn start(st: &Shared, career: &str, night: &str) -> Result<Value, String> {
    let (c, match_id, map, port, pw, mates, steams) = {
        let _l = super::super::LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut c = super::super::load_open(career)?;
        let k = get(&c);
        if !k.on {
            return Err(crate::i18n::Msg::new("coop.offFirst", "Turn co-op on first.").en());
        }
        // (friends coming in through a tunnel here look local: the host is then known by his SteamID only)
        if !k.game_address.is_empty() && crate::steam::own_steamid(None).map(|s| super::link::clean_steam(&s)).unwrap_or_default().is_empty() {
            return Err(crate::i18n::Msg::new("coop.needHostSteam", "With a game address set, the night server knows you by your SteamID, and this computer's Steam doesn't say it. Sign in to Steam, or clear the game address.").en());
        }
        if super::super::league_quick(&c) {
            return Err(crate::i18n::Msg::new("coop.needServer", "Co-op nights are played on the hidden server: Match simulation Quick doesn't run one. Set Match simulation to another level first.").en());
        }
        let resume = c.night(night).is_some_and(|n| n.so_far.is_some());
        let coach = super::super::role::coach(&c);
        let n = super::super::ready_to_start(&mut c, night, "coop", resume)?;
        // (the Coach watches from the side; his five play it, people included)
        if coach {
            n.extra.insert("watch".into(), json!(true));
        } else {
            n.extra.remove("watch");
        }
        let n = n.clone();
        let match_id = super::super::night::match_id(&c, &n);
        let [home, away] = super::super::night::lineup(&c, &n);
        let fired = super::super::kick::fired_up(&c, &n, &home.iter().chain(away.iter()).copied().collect::<Vec<_>>());
        let all: Vec<&Player> = fired.iter().collect();
        let data = "addons/amxmodx/data/gamemodes";
        let out = super::super::sim_dir(&c, &match_id);
        let _ = std::fs::remove_dir_all(&out);
        // tonight's files as for a night in the host's own game (night::write_night: the players, the
        // match, the clans' models and the game feel's ini and sprites), made in a folder of the night's
        // own and carried to the hidden server
        let stage = out.join("stage");
        let stage_data = stage.join(data);
        let g = super::super::game_for(st, &c).ok();
        let (_, feel_plan) = super::super::night::write_night(g.as_deref(), &stage, &stage_data, &c, &n)?;
        if feel_plan.is_some() {
            // (the match report's link is the host app's own: the host gets the page, friends the text)
            let host = crate::steam::own_steamid(None).map(|s| super::link::clean_steam(&s)).unwrap_or_default();
            let ini = stage_data.join(super::super::feel::INI);
            let mut text = std::fs::read_to_string(&ini).unwrap_or_default();
            text.push_str(&format!("report_for={host}\r\nreport_local={}\r\n", k.game_address.is_empty() as u8));
            crate::sys::write_atomic(&ini, text.as_bytes()).map_err(|e| e.to_string())?;
        }
        let mut bin = stage_files(&stage);
        let _ = std::fs::remove_dir_all(&stage);
        let plugins: Vec<String> = feel_plan.as_ref().map(|_| vec![super::super::feel::PLUGIN.to_string()]).unwrap_or_default();
        let mut files: Vec<(String, String)> = Vec::new();
        if n.kind != "tryout" {
            if let Some(g) = &g {
                let styled = super::super::knows::styled(&c, &n);
                let cc = styled.as_ref().unwrap_or(&c);
                // (the night's match file is a staged one, in `bin`, written over the text files: plans=1 goes in there, else
                // gm_scrim never points the brain at the plan files and a co-op night plays without plans - the trail said
                // "noplan" every time)
                let plans = super::super::plan_files(g, cc, &n.map, &c.clan.id.clone(), &n.vs, &n.kind);
                if !plans.is_empty() {
                    let knows = plans.iter().any(|(p, _)| p.ends_with(".knows"));
                    if let Some((_, bytes)) = bin.iter_mut().find(|(rel, _)| rel.ends_with(super::super::night::MATCH_FILE)) {
                        bytes.extend_from_slice(b"plans=1\r\n");
                        if knows {
                            bytes.extend_from_slice(b"knows=1\r\n");
                        }
                    }
                }
                super::super::with_plans(&mut files, plans);
            }
        }
        let people = super::people(&c, &n);
        let mates: Vec<String> = c.players.iter().filter(|p| people.iter().any(|(id, ..)| *id == p.id)).filter_map(|p| super::human_of(p).map(String::from)).collect();
        let steams: Vec<String> = people.iter().map(|(_, _, s, _)| s.clone()).collect();
        let pw = password();
        let run = crate::tools::health::CareerRun { match_id: match_id.clone(), files, timescale: 1.0, out };
        super::super::yield_league(&mut c);
        crate::tools::health::start_coop(st, &n.map, minutes_for(n.maxrounds, n.overtime), run, k.port, pw.clone(), bin, plugins)?;
        if let Some(nn) = c.night_mut(&n.id) {
            match &feel_plan {
                Some(p) => {
                    nn.extra.insert("feel".into(), p.clone());
                }
                None => {
                    nn.extra.remove("feel");
                }
            }
            nn.extra.remove("feelApplied");
            nn.state = "simulating".into();
            nn.how = "coop".into();
            nn.starts = n.starts;
            nn.so_far = n.so_far.clone();
        }
        c.played = crate::sys::now() as u64;
        super::super::save::journal(&super::super::save::dir(&c.id), json!({"at": c.played, "what": "coop", "night": n.id, "match": match_id, "people": mates.len()}));
        super::super::save::save_to(&super::super::save::dir(&c.id), &c)?;
        (c, match_id, n.map.clone(), k.port, pw, mates, steams)
    };
    *NET.lock().unwrap_or_else(|e| e.into_inner()) = Some(Net { career: c.id.clone(), night: night.into(), match_id: match_id.clone(), password: pw.clone(), port, mates, steams, crashed: vec![] });
    // the host's game joins once the server is up (it can take a minute, or many the first time:
    // waited for while the run is preparing or starting, 15 minutes at most; Join the night on the
    // night's card is there after that, or after a crash)
    let st2 = st.clone();
    let game = c.game.clone();
    std::thread::spawn(move || {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(HOST_JOIN_WAIT);
        while std::time::Instant::now() < deadline {
            std::thread::sleep(std::time::Duration::from_secs(1));
            let p = crate::tools::health::career_progress();
            let phase = p.as_ref().map(|p| p["run"]["phase"].as_str().unwrap_or("").to_string()).unwrap_or_default();
            if phase == "playing" {
                let _ = crate::servers::launch_join(&st2, &game, &format!("127.0.0.1:{port}"), Some(pw.clone()), false, false, true, Vec::new());
                return;
            }
            if !p.as_ref().is_some_and(|p| p["active"].as_bool().unwrap_or(false)) && phase != "preparing" && phase != "starting" {
                return;
            }
        }
    });
    let _ = map;
    Ok(json!({"ok": true, "match": match_id}))
}
