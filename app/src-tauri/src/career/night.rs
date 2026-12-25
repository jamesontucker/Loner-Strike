//! A night in the game: the files the plugins read to play it, and the result they write.
//!
//! Before the game starts (CAREER-PLAN.md 2.6), in the game folder:
//! - BotProfile_Career.db: every player tonight as a bot profile (skill from aim and
//!   reflexes, their aggression, teamwork, guns and voice). gamemodes.amxx keeps this file
//!   loaded on a Career night instead of the bot style's.
//! - addons/amxmodx/data/gamemodes/people_fixed.ini: who each one is for gm_people (archetype,
//!   traits, temper from nerve) and the numbers gm_humanbots and the bot brain play them by
//!   (aim and reflexes; aggression, teamwork and utility, how well they use grenades).
//! - addons/amxmodx/data/gamemodes/career_match.ini: the night for gm_scrim (clans, players by
//!   side, rounds, knife, overtime, play all).
//! The game is started with +localinfo ls_career <match id>; the plugins only read these
//! files when that id is set and matches, so files left behind change nothing in a normal game.
//! After it: career_result.json (the whole night) and career_live.json (round by round).

use super::save::{Career, Kill, Line, Night, Outcome, Player, Round};
use serde_json::Value;
use std::path::Path;

pub const PROFILE: &str = "BotProfile_Career.db";
pub const MATCH_FILE: &str = "career_match.ini";
pub const PEOPLE_FILE: &str = "people_fixed.ini";
pub const RESULT_FILE: &str = "career_result.json";
pub const LIVE_FILE: &str = "career_live.json";

/// The id the game gets for this start of a night: unique per start, so a result from an
/// earlier try is never taken for this one. Letters, digits and underscores only: the game's
/// command line (through Steam and hl.exe) cuts a value at a "-" (it arrived as "c" on a Mac)
pub fn match_id(c: &Career, n: &Night) -> String {
    format!("{}_{}_{}", c.id, n.id, n.starts).chars().map(|ch| if ch.is_ascii_alphanumeric() { ch } else { '_' }).collect()
}

/// Whether you're one of the five tonight (Play); watching or skipping, you aren't
pub fn you_play(n: &Night) -> bool {
    // (a co-op night: the host plays too, unless he's the coach and watches: coop/nights.rs)
    n.how.is_empty() || n.how == "play" || (n.how == "coop" && n.extra.get("watch").is_none())
}

/// Tonight's players: your clan's bots (not the bench; you take a place, or when you watch or
/// skip, the first on the bench does) and theirs
pub fn lineup<'a>(c: &'a Career, n: &Night) -> [Vec<&'a Player>; 2] {
    if n.kind == "tryout" {
        return super::tryouts::lineup(c, n, you_play(n));
    }
    // (someone away for real life sits out and the bench plays; nobody on the bench: a man short.
    // A player banned by a cheating verdict doesn't play either, for any clan: accuse.rs)
    let here = |p: &&Player| !super::life::away(c, p, &n.kind) && !super::accuse::banned(p);
    let mut home: Vec<&Player> = c.players.iter().filter(|p| p.clan == c.clan.id && !p.bench).filter(here).collect();
    let missing = c.players.iter().filter(|p| p.clan == c.clan.id && !p.bench).count() - home.len();
    let mut bench = c.players.iter().filter(|p| p.clan == c.clan.id && p.bench).filter(here);
    home.extend(bench.by_ref().take(missing));
    if !you_play(n) {
        home.extend(bench.take(1));
    }
    // theirs: their five, starters first, then the bench in a gap (L-01: the whole roster came, a
    // custom clan's bench and a poached star included, and gm_scrim took six a side)
    let mut away: Vec<&Player> = c.players.iter().filter(|p| p.clan == n.vs && !p.bench).filter(here).collect();
    away.extend(c.players.iter().filter(|p| p.clan == n.vs && p.bench).filter(here));
    away.truncate(5);
    [home, away]
}

/// Which side your clan is on in round `r` (0-based), from the round before it: the side it
/// won or lost that round on, switched at half-time and halfway through an overtime block
pub fn side_at(log: &[Round], r: usize, maxrounds: u32) -> Option<&'static str> {
    let last = log.get(r.checked_sub(1)?)?;
    let ours = match (last.w, last.side.as_str()) {
        (0, "T") | (1, "CT") => "T",
        (0, "CT") | (1, "T") => "CT",
        _ => return None,
    };
    let (r, half) = (r as u32, maxrounds / 2);
    // (gm_scrim switches at half-time and halfway through each overtime block of six, not between blocks)
    let switch = r == half || (r > maxrounds && (r - maxrounds) % 6 == 3);
    Some(match (ours, switch) {
        ("T", true) => "CT",
        ("CT", true) => "T",
        (s, _) => s,
    })
}

/// Where a stopped night goes on from: the score, the rounds played and your side then (None:
/// from the start). In overtime it goes back to the start of the overtime block.
pub fn resume_point(n: &Night) -> Option<(u32, u32, u32, &'static str)> {
    let so = n.so_far.as_ref()?;
    let mut r = so.log.len() as u32;
    if r == 0 {
        return None;
    }
    if r > n.maxrounds && n.overtime {
        r = n.maxrounds + (r - n.maxrounds) / 6 * 6;
    }
    let [mut a, mut b] = [0u32, 0u32];
    for x in so.log.iter().take(r as usize) {
        match x.w {
            0 => a += 1,
            1 => b += 1,
            _ => {}
        }
    }
    Some((a, b, r, side_at(&so.log, r as usize, n.maxrounds)?))
}

/// A name the game and the files can carry: no quotes, separators or line breaks
pub fn safe_name(name: &str) -> String {
    let s = crate::datafile::field(name, "\",;|=\\");
    let s = s.trim();
    cut_bytes(s, 31).trim_end().to_string()
}

/// At most `max` bytes, cut where a character ends: GoldSrc's names are 31 bytes and the hostname
/// 63, and a non-Latin name counted in characters went past them, cut mid-character (L-13)
pub fn cut_bytes(s: &str, max: usize) -> &str {
    if s.len() <= max {
        return s;
    }
    let mut end = max;
    while !s.is_char_boundary(end) {
        end -= 1;
    }
    &s[..end]
}

/// The bot's internal skill (how it moves, buys, throws): mostly aim, some reflexes
pub fn profile_skill(p: &Player) -> u8 {
    // (the bot's decisions and the brain's own skill checks: spread wider than the stats, around
    // 60, so a better clan also plays smarter; 15-100, never hopeless)
    let raw = p.stats.aim as f32 * 0.75 + p.stats.reflexes as f32 * 0.25;
    (60.0 + (raw - 60.0) * 1.6).round().clamp(15.0, 100.0) as u8
}

/// Nerve as gm_people's temper: steady ones are chill, shaky ones tilt (gm_humanbots tilts by it)
pub fn temper(nerve: u8) -> &'static str {
    match nerve {
        72.. => "chill",
        0..=55 => "tilty",
        _ => "normal",
    }
}

/// The playstyle a starting position means to gm_people and the brain
pub fn style_for(pos: &str) -> &'static str {
    match pos {
        "entry" => "rusher",
        "awp" => "awper",
        "lurk" => "lurker",
        "support" => "nader",
        _ => "careful",
    }
}

pub fn guns(gun: &str) -> &'static [&'static str] {
    match gun {
        "awp" => &["awp", "scout", "m4a1", "ak47"],
        "ak47" => &["ak47", "m4a1", "galil", "famas"],
        "m4a1" => &["m4a1", "ak47", "famas", "galil"],
        "mp5" => &["mp5", "m4a1", "ak47"],
        "galil" => &["galil", "ak47", "famas", "m4a1"],
        "famas" => &["famas", "m4a1", "galil", "ak47"],
        _ => &["m4a1", "ak47"],
    }
}

/// (name in the game, voice) for the players whose card has a voice
pub fn voice_pins(c: &Career, players: &[&Player]) -> Vec<(String, String)> {
    players
        .iter()
        .filter_map(|p| {
            let v = p.extra.get("voice").and_then(|v| v.as_str()).filter(|v| super::budget::valid_voice(v))?;
            Some((super::clan::game_name(c, p), v.to_string()))
        })
        .collect()
}

/// (name in the game, mic habit) for every player tonight: the one set on his card, else worked out
/// from it (botvoice::mic_habit), so the game uses what his card shows
pub fn mic_habits(c: &Career, players: &[&Player]) -> Vec<(String, &'static str)> {
    players.iter().map(|p| (super::clan::game_name(c, p), player_mic(p))).collect()
}

/// A player's mic habit: set on his card (extra "mic"), else from his traits, age and name
pub fn player_mic(p: &Player) -> &'static str {
    crate::botvoice::habit_or(p.extra.get("mic").and_then(|v| v.as_str()).unwrap_or(""), &p.name, &p.traits, Some(p.age))
}

/// gm_personality on a Career night's server (the setting for the match mode, as the Game Mode
/// Menu applies it; 100, the plugin's own default, when it isn't set or there's no game)
pub fn personality(g: Option<&crate::game::Game>) -> u32 {
    g.and_then(|g| crate::app_api::effective(g, crate::scrim::MODE, "gm_personality")).and_then(|v| v.trim().parse::<f32>().ok()).map_or(100, |v| v.clamp(0.0, 1000.0) as u32)
}

/// BotProfile_Career.db (`personality`: gm_personality tonight, for Gentle's soft top: curve.rs)
pub fn profile_db(c: &Career, players: &[&Player], personality: u32) -> String {
    let mut out: Vec<String> = [
        "// Written by Loner-Strike for a Career night. Changed every night: don't edit.",
        "",
        "Default",
        "\tSkill = 60", "\tAggression = 50", "\tReactionTime = 0.1", "\tAttackDelay = 0", "\tTeamwork = 75",
        "\tWeaponPreference = none", "\tCost = 0", "\tDifficulty = EASY+NORMAL+HARD+EXPERT", "\tVoicePitch = 100", "\tSkin = 0",
        "End", "",
        // (a bot's line is "<templates> <name>": a name alone reads as a template, and the file
        // fails to load. This one adds nothing to Default.)
        "Template Career", "End", "",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    for p in players {
        // (as they play tonight: form and morale, people.rs)
        let p = &super::people::tonight(p);
        // (the name as the game shows it, clan tag and all: quoted, as a tag's brackets would
        // otherwise read as separate words)
        out.push(format!("Career \"{}\"", super::clan::game_name(c, p)));
        // (Gentle's soft top on the other clans' bots, on their skill in the brain with the
        // personality gm_people gives them from this aim: curve.rs)
        let add = super::curve::personality_add(p.stats.aim, personality);
        out.push(format!("\tSkill = {}", super::curve::soft_top(c, &p.clan, profile_skill(p), add)));
        out.push(format!("\tAggression = {}", p.stats.aggression.min(100)));
        out.push(format!("\tTeamwork = {}", p.stats.teamwork.min(100)));
        out.extend(guns(&p.gun).iter().map(|g| format!("\tWeaponPreference = {g}")));
        out.push(format!("\tVoicePitch = {}", p.pitch.clamp(70, 130)));
        out.push("End".into());
        out.push(String::new());
    }
    out.join("\r\n") + "\r\n"
}

/// people_fixed.ini ([people] for gm_people)
pub fn people_ini(c: &Career, players: &[&Player]) -> String {
    people_ini_for(c, None, players)
}

/// people_ini for one of your nights: an ask a player agreed to in the Locker room ("stop
/// rushing") changes how he plays it (lockermem.rs nudge)
pub fn people_ini_for(c: &Career, n: Option<&Night>, players: &[&Player]) -> String {
    let mut out = vec!["; Written by Loner-Strike for a Career night (read only on one).".to_string(), "[people]".into()];
    for p in players {
        // (callxp: their calling experience; chem: their average chemistry with the others of their clan
        // in tonight's lineup, 0 with none; the brain: ls_bot caller / ls_bot chem, together.rs)
        let callxp = super::together::call_xp(c, p).round().clamp(0.0, 100.0) as u8;
        let chem = super::together::chem_with(c, p, players);
        let mut p = super::people::tonight(p);
        if let Some(n) = n {
            let (a, t) = super::lockermem::nudge(c, n, &p.id);
            p.stats.aggression = (p.stats.aggression as i32 + a).clamp(0, 100) as u8;
            p.stats.teamwork = (p.stats.teamwork as i32 + t).clamp(0, 100) as u8;
        }
        let p = &p;
        let mut traits: Vec<String> = p.traits.split_whitespace().filter(|t| !t.starts_with("temper=") && !t.starts_with("style=") && !t.starts_with("sex=")).map(String::from).collect();
        // (v8: one age= word agreeing with the age, a card saved without one or with a wrong one too: rosters::reconcile_age)
        {
            let one = super::rosters::reconcile_age(p.age, &p.traits).1.split_whitespace().find(|t| t.starts_with("age=")).map(String::from);
            let is_age = |t: &String| t.split('=').next().is_some_and(|k| k.eq_ignore_ascii_case("age"));
            let at = traits.iter().position(is_age);
            traits.retain(|t| !is_age(t));
            if let Some(one) = one {
                traits.insert(at.unwrap_or(traits.len()).min(traits.len()), one);
            }
        }
        traits.push(format!("temper={}", temper(p.stats.nerve)));
        // (a style in the traits wins over the position's: a lurker who's an anchor tonight)
        let style = p.traits.split_whitespace().find_map(|t| t.strip_prefix("style=")).unwrap_or(style_for(&p.pos)).to_string();
        traits.push(format!("style={style}"));
        // (one word each: a career file's region or kind never adds a field or a line, F7-03)
        use crate::datafile::word;
        let traits: Vec<String> = traits.iter().filter_map(|t| match t.split_once('=') {
            Some((k, v)) => Some(format!("{}={}", word(k), word(v))).filter(|t| t.len() > 2 && !t.starts_with('=') && !t.ends_with('=')),
            None => Some(word(t)).filter(|t| !t.is_empty()),
        }).collect();
        let region = word(&p.region);
        let region = if region.is_empty() { String::new() } else { format!(" region={region}") };
        let arch = word(&p.arch);
        let arch = if arch.is_empty() { "-" } else { &arch };
        // (a man or a woman, as the career has them: in-game voice, chat and AI Conversation follow
        // it, as the texts' he or she do; gm_people puts it ahead of the name and gm_women)
        let sex = if super::people::gender(p) == "f" { "woman" } else { "man" };
        // (their mic spam, as set on their page: gm_people / gm_botvoice read it as a Named bot's)
        let micspam = match super::persona::micspam_of(p) {
            "" => String::new(),
            m => format!(" micspam={m}"),
        };
        // (utility: the scouting rating; the bot brain plays their grenades by it, ls_bot utility)
        let words = format!("{}{region} sex={sex} aim={} reflexes={} aggression={} teamwork={} utility={} callxp={callxp} chem={chem}{micspam}", traits.join(" "), p.stats.aim, p.stats.reflexes, p.stats.aggression, p.stats.teamwork, p.stats.utility.min(100));
        // (the in-game name: gm_people takes the tag off by its own rules, and reads a name with a bar
        // in it, "bH|Vex", as the fields before the last two)
        out.push(people_line(&super::clan::game_name(c, p), arch, words.split_whitespace().map(String::from).collect()));
    }
    out.join("\r\n") + "\r\n"
}

/// What gm_people reads of a [people] line (read_people_file, read_fixed): the line into 256 bytes, the
/// words after the second bar into 200, each word into 32. Anything past is cut off, or read as a
/// line of its own
const PEOPLE_LINE: usize = 255;
const PEOPLE_FIXED: usize = 199;
const PEOPLE_WORD: usize = 31;

/// The words a [people] line can't do without: who they are to gm_people (sex, (v8) age, voice), how they play
/// (the skills, utility, calling experience, chemistry, temper, style), their mic spam and region.
/// Everything else is a trait
fn people_key(w: &str) -> bool {
    ["sex=", "age=", "voice=", "micspam=", "aim=", "reflexes=", "aggression=", "teamwork=", "utility=", "callxp=", "chem=", "temper=", "style=", "region="].iter().any(|k| w.starts_with(k))
}

/// A [people] line, "name|arch|words", that gm_people reads whole: as it is when it fits; else the
/// traits go from the last one back until it does, never a key word (`people_key`). Eight long traits
/// from an imported player card once pushed utility= and micspam= off the end (PPL-1)
pub fn people_line(name: &str, arch: &str, words: Vec<String>) -> String {
    let head = format!("{name}|{arch}|");
    let room = PEOPLE_FIXED.min(PEOPLE_LINE.saturating_sub(head.len()));
    let mut words: Vec<String> = words.into_iter().filter(|w| !w.is_empty() && w.len() <= PEOPLE_WORD).collect();
    let len = |w: &[String]| w.iter().map(String::len).sum::<usize>() + w.len().saturating_sub(1);
    while len(&words) > room {
        let Some(i) = words.iter().rposition(|w| !people_key(w)) else { break };
        words.remove(i);
    }
    head + &words.join(" ")
}

/// career_match.ini (gm_scrim)
pub fn match_ini(c: &Career, n: &Night, id: &str) -> String {
    let [home, away] = lineup(c, n);
    let names = |v: &[&Player]| v.iter().map(|p| super::clan::game_name(c, p)).collect::<Vec<_>>().join(",");
    let resume = resume_point(n);
    use crate::datafile::{line, QUOTED};
    let mut lines = vec![
        line("id", id, QUOTED),
        line("kind", ini_kind(n), ""),
        line("maxrounds", n.maxrounds, ""),
        // (the era's round time: 1:45, CAL 2004 and on; tactics-research set-roundtime)
        line("roundtime", "1.75", ""),
        line("playall", n.playall as u8, ""),
        line("knife", (n.knife && resume.is_none()) as u8, ""),
        line("overtime", n.overtime as u8, ""),
        line("side0", resume.map_or("CT", |r| r.3), ""),
        // (your clan has people tonight: you, or on a co-op night its friends even while you coach
        // from the side, hostwatch=1 in coop::ini_lines; -1 would turn co-op off: COOP-1)
        line("human", if you_play(n) || n.how == "coop" { 0 } else { -1 }, ""),
        // (longer than a name may be: the server's name holds 63)
        line("hostname", cut_bytes(&crate::datafile::field(&server_title(c, n), "\";\\"), 60).to_string(), ""),
        line("team0", safe_name(&c.clan.name), QUOTED),
        line("team1", safe_name(&c.clan_name(&n.vs)), QUOTED),
        // (co-op: tonight's people aren't bots; their own lines say who they are: coop/mod.rs)
        line("bots0", names(&super::coop::without_people(c, n, home.clone())), QUOTED),
        line("bots1", names(&away), QUOTED),
    ];
    // (your caller, his trust in you, your spot: role.rs)
    lines.extend(super::role::ini_lines(c, n, &home, you_play(n)));
    lines.extend(super::coop::ini_lines(c, n));
    if let Some((a, b, r, _)) = resume {
        lines.push(format!("resume={a},{b},{r}"));
    }
    // (every line one line, whatever another module put in it, and short enough that gm_scrim reads
    // it whole: its line buffer holds 511 bytes, a longer line would go on as a line of its own: F7-01)
    let lines = lines.iter().map(|l| {
        let mut l = crate::datafile::field(l, "");
        while l.len() > 511 {
            l.pop();
        }
        l
    });
    std::iter::once("; Written by Loner-Strike for a Career night.".to_string()).chain(lines).collect::<Vec<_>>().join("\r\n") + "\r\n"
}

/// A night's kind as gm_scrim reads it, from a fixed list (a career file's text never reaches the
/// file: F7-01). A tryout is a short scrim to the plugin; a dry run is its own (the other side
/// stands still); anything else is a scrim.
pub fn ini_kind(n: &Night) -> &'static str {
    match n.kind.as_str() {
        "tryout" => "scrim",
        k => super::save::NIGHT_KINDS.iter().copied().find(|x| *x == k).unwrap_or("scrim"),
    }
}

/// The server's name tonight, era-style, for the scoreboard: "aSc vs hii - scrim", "aSc vs rmp - CXL
/// Open week 1", "aSc vs rmp - CXL Open final", "aSc vs PiP - World Cyber Gathering"
pub fn server_title(c: &Career, n: &Night) -> String {
    let tag = |id: &str| if id == c.clan.id { c.clan.tag.clone() } else { c.others.iter().find(|o| o.id == id).map(|o| o.tag.clone()).unwrap_or_default() };
    let league = c.league.as_ref().map(|s| s.name.clone()).unwrap_or_default();
    let what = match n.kind.as_str() {
        "scrim" => "scrim".to_string(),
        "tryout" => "tryout".to_string(),
        "lan" => super::world::lan_name(c).to_string(),
        "cup" => super::cups::title(n),
        _ => match n.id.as_str() {
            "semi" => format!("{league} semifinal"),
            "final" => format!("{league} final"),
            id => id.strip_prefix('w').map(|w| format!("{league} week {w}")).unwrap_or(league.clone()),
        },
    };
    format!("{} vs {} - {what}", tag(&c.clan.id), tag(&n.vs))
}

/// Writes tonight's files into the game (`dir` the game folder, `data` its gamemodes data folder)
/// and clears the last night's result. Returns the match id. With the Game (a real night, not a
/// test), the clans whose logo goes on their players get their patched models (clan_models).
pub fn write_files(g: Option<&crate::game::Game>, dir: &Path, data: &Path, c: &Career, n: &Night) -> Result<String, String> {
    write_night(g, dir, data, c, n).map(|(id, _)| id)
}

/// write_files, and the night's game feel (career_feel.ini, feel.rs): the match id and the game
/// feel's plan for the night (None: every extra off, no file)
pub fn write_night(g: Option<&crate::game::Game>, dir: &Path, data: &Path, c: &Career, n: &Night) -> Result<(String, Option<Value>), String> {
    let id = match_id(c, n);
    let [home, away] = lineup(c, n);
    // (someone back for revenge plays his old clan fired up: kick.rs)
    let fired = super::kick::fired_up(c, n, &home.iter().chain(away.iter()).copied().collect::<Vec<_>>());
    // (a rivalry night: both sides a little fired up, rivalry.rs)
    let fired = super::rivalry::fired_up(c, n, fired);
    let all: Vec<&Player> = fired.iter().collect();
    let fail = |e: std::io::Error| crate::i18n::Msg::new("career.couldntPrepare", "Couldn't get the game ready for tonight ({{reason}}).").arg("reason", &e).en();
    std::fs::create_dir_all(data).map_err(fail)?;
    for f in [RESULT_FILE, LIVE_FILE, super::lockermem::RESULT] {
        match std::fs::remove_file(data.join(f)) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(fail(e)),
            _ => {}
        }
    }
    crate::sys::write_atomic(&dir.join(PROFILE), profile_db(c, &all, personality(g)).as_bytes()).map_err(fail)?;
    // (Career's file in the game: a full uninstall takes it out with the record; setup/record.rs OWNED)
    crate::setup::record::note_owned(dir, PROFILE);
    // (each player's voice from his card, by the name the game shows: gm_botvoice reads it at map start)
    crate::botvoice::pin_all(&crate::botvoice::dir(dir), &voice_pins(c, &all));
    // (and how much each talks on the mic: gm_botvoice's mic.ini)
    crate::botvoice::mic_all(&crate::botvoice::dir(dir), &mic_habits(c, &all));
    crate::sys::write_atomic(&data.join(PEOPLE_FILE), people_ini_for(c, Some(n), &all).as_bytes()).map_err(fail)?;
    // (what was said in the Locker room, for the bots tonight: lockermem.rs; none, no file)
    match super::lockermem::ini(c, n, &id) {
        Some(text) => crate::sys::write_atomic(&data.join(super::lockermem::INI), text.as_bytes()).map_err(fail)?,
        None => match std::fs::remove_file(data.join(super::lockermem::INI)) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(fail(e)),
            _ => {}
        },
    }
    // (the clans' logos on their player models: gm_scrim reads "models<team>=" in plugin_precache)
    let mut ini = match_ini(c, n, &id);
    if let Some(g) = g {
        for l in clan_models(g, c, n, &[dir]) {
            ini.push_str(&l);
            ini.push_str("\r\n");
        }
    }
    // (each person's own model on a side, when one is picked: gm_scrim reads "look=" and "lookyou=" in
    // plugin_precache too; a pick that can't be worn tonight is Automatic, and the journal says why)
    let (looks, notes) = super::persona::night_lines(g, c, &all, &[dir]);
    for l in looks {
        ini.push_str(&l);
        ini.push_str("\r\n");
    }
    for note in notes {
        super::save::journal(&super::save::dir(&c.id), serde_json::json!({"at": crate::sys::now() as u64, "what": "lookAuto", "night": n.id, "note": note}));
    }
    crate::sys::write_atomic(&data.join(MATCH_FILE), ini.as_bytes()).map_err(fail)?;
    // (the game feel extras: career_feel.ini and the night's sprites, or nothing when all are off)
    let plan = super::feel::write(g, dir, data, c, n, &id)?;
    Ok((id, plan))
}

// ---- the clans' logos on their players (the Skin Studio's patched models) ------------------
//
// tools/playerskins.rs write_clan_model(g, tag, model, logo_png, spot, game_dirs) writes
// models/player/lsc<tag><model>/ into the game (nothing on an error: the clan plays in the stock
// model). One CT and one T model per clan whose logo goes on its players (clan.rs night_crests:
// yours when logoOnPlayers is on and your five wear jerseys, looks::jersey_patch), as
// career_match.ini lines gm_scrim reads in plugin_precache: "models<team>=<ct model>,<t model>".
// gm_scrim precaches only models that are there and sets them on each spawn by clan and side.

/// career_match.ini's model lines: per clan tonight (team 0 yours, 1 theirs), its CT and T models
pub fn clan_models(g: &crate::game::Game, c: &Career, n: &Night, game_dirs: &[&Path]) -> Vec<String> {
    use crate::tools::playerskins::{write_clan_model, PatchSpot};
    model_lines(c, n, &super::save::dir(&c.id), |tag, model, png| write_clan_model(g, tag, model, png, PatchSpot::Chest, game_dirs))
}

/// The stock model a clan wears on a side: one of the game's (Condition Zero adds spetsnaz and
/// militia), the same for a clan every night
pub fn clan_stock_model(c: &Career, side: &[&'static str], clan: &str) -> &'static str {
    let cz = c.game == "czero";
    let ok: Vec<&'static str> = side.iter().copied().filter(|m| cz || !matches!(*m, "spetsnaz" | "militia")).collect();
    ok[clan.bytes().fold(0usize, |h, b| h.wrapping_mul(31).wrapping_add(b as usize)) % ok.len()]
}

/// model_lines with the model writer handed in (`write(tag, stock model, crest png)` -> the
/// patched model's name): a side that failed plays the stock model (an empty name), a clan with
/// both failed gets no line
pub fn model_lines(c: &Career, n: &Night, career_dir: &Path, mut write: impl FnMut(&str, &str, &[u8]) -> Result<String, String>) -> Vec<String> {
    use crate::tools::playerskins::{CT_MODELS, T_MODELS};
    let mut out = Vec::new();
    for (t, clan) in [&c.clan.id, &n.vs].into_iter().enumerate() {
        let Some((_, tag, png)) = super::clan::night_crests(c, career_dir, &[clan.as_str()]).pop() else { continue };
        let Ok(png) = std::fs::read(&png) else { continue };
        let tag: String = tag.to_lowercase().chars().filter(|ch| ch.is_ascii_alphanumeric()).take(8).collect();
        if tag.is_empty() {
            continue;
        }
        let ct = write(&tag, clan_stock_model(c, CT_MODELS, clan), &png).unwrap_or_default();
        let tt = write(&tag, clan_stock_model(c, T_MODELS, clan), &png).unwrap_or_default();
        if ct.is_empty() && tt.is_empty() {
            continue;
        }
        out.push(format!("models{t}={ct},{tt}"));
    }
    out
}

/// The night's result from career_result.json's text, when it's this night's and complete.
/// Names become the players' ids (the person, whoever they played as, is "you").
pub fn parse_result(text: &str, id: &str, c: &Career, n: &Night) -> Option<Outcome> {
    parse_outcome(text, id, c, n, true)
}

/// career_live.json's night so far (or a result: complete or not)
pub fn parse_so_far(text: &str, id: &str, c: &Career, n: &Night) -> Option<Outcome> {
    parse_outcome(text, id, c, n, false)
}

fn parse_outcome(text: &str, id: &str, c: &Career, n: &Night, complete: bool) -> Option<Outcome> {
    let v: Value = serde_json::from_str(text.trim()).ok()?;
    if v["id"].as_str()? != id || (complete && v["complete"].as_i64() != Some(1)) || !v["teams"].is_array() {
        return None;
    }
    let [home, away] = lineup(c, n);
    let teams = v["teams"].as_array()?;
    if teams.len() != 2 {
        return None;
    }
    let num = |p: &Value, k: &str| p[k].as_u64().unwrap_or(0).min(10_000) as u32;
    let mut out = Outcome {
        score: [v["score"][0].as_u64()? as u32, v["score"][1].as_u64()? as u32],
        rounds: num(&v, "rounds"),
        overtime: v["overtime"].as_i64().unwrap_or(0) != 0,
        how: n.how.clone(),
        // (a night that went on from where it stopped: the rounds it started from)
        resumed_at: v["from"][2].as_u64().unwrap_or(0) as u32,
        map: v["map"].as_str().unwrap_or(&n.map).chars().take(32).collect(),
        date: v["date"].as_str().unwrap_or("").chars().take(20).collect(),
        ..Default::default()
    };
    for (t, team) in teams.iter().enumerate() {
        let known = if t == 0 { &home } else { &away };
        for p in team["players"].as_array().into_iter().flatten() {
            let name: String = p["name"].as_str().unwrap_or("").chars().take(32).collect();
            let bot = num(p, "bot") as u8;
            // (the in-game name carries the clan tag: the player by it, and his own name kept)
            let (id, name) = match super::clan::who(c, known, &name) {
                Some(k) => (k.id.clone(), safe_name(&k.name)),
                None => (if t == 0 && bot == 0 { "you".into() } else { String::new() }, name),
            };
            out.teams[t].push(Line {
                name,
                id,
                bot,
                k: num(p, "k"),
                d: num(p, "d"),
                hs: num(p, "hs"),
                dmg: num(p, "dmg"),
                ok: num(p, "ok"),
                od: num(p, "od"),
                clutch: num(p, "clutch"),
                k3: num(p, "k3"),
                k4: num(p, "k4"),
                k5: num(p, "k5"),
                plant: num(p, "plant"),
                defuse: num(p, "defuse"),
                tk: num(p, "tk"),
                rounds: num(p, "rounds"),
            });
        }
        // best first
        out.teams[t].sort_by(|a, b| b.k.cmp(&a.k).then(a.d.cmp(&b.d)));
    }
    for r in v["log"].as_array().into_iter().flatten() {
        out.log.push(Round {
            w: r["w"].as_i64().unwrap_or(-1).clamp(-1, 1) as i8,
            side: r["side"].as_str().unwrap_or("").chars().take(2).collect(),
            why: r["why"].as_str().unwrap_or("").chars().take(8).collect(),
            clutch: r["clutch"].as_str().unwrap_or("").chars().take(32).collect(),
            vs: r["vs"].as_u64().unwrap_or(0).min(5) as u32,
            buy: [r["buy"][0].as_u64().unwrap_or(0).min(2) as u8, r["buy"][1].as_u64().unwrap_or(0).min(2) as u8],
            plans: r["plans"].as_array().map(|a| a.iter().take(2).map(|p| p.as_str().unwrap_or("").chars().take(40).collect()).collect()).unwrap_or_default(),
            rec: r["rec"].as_array().map(|a| a.iter().take(4).map(|x| x.as_u64().unwrap_or(0).min(99) as u8).collect()).unwrap_or_default(),
            mixed: r["mixed"].as_i64().unwrap_or(0) != 0,
            // (the caller sent you somewhere: [-1 not judged / 0 / 1, the place]; -2 no call)
            you: r["you"].as_array().and_then(|a| {
                let w = a.first()?.as_i64()?;
                (w >= -1).then(|| (w.clamp(-1, 1) as i8, a.get(1).and_then(|p| p.as_str()).unwrap_or("").chars().filter(|c| c.is_ascii_alphanumeric()).take(28).collect()))
            }),
        });
    }
    out.calls = [0, 1, 2].map(|i| v["calls"][i].as_u64().unwrap_or(0).min(99) as u32);
    // names to ids: yours and theirs (the person is "you"), else the name as it was
    let all: Vec<&Player> = home.iter().chain(away.iter()).copied().collect();
    let id_of = |name: &str| -> String {
        if let Some(p) = super::clan::who(c, &all, name) {
            return p.id.clone();
        }
        out.teams.iter().flatten().find(|l| l.name == name).map(|l| if l.id.is_empty() { l.name.clone() } else { l.id.clone() }).unwrap_or_else(|| name.chars().take(32).collect())
    };
    let pos = |k: &Value, i: usize| [k[i].as_f64().unwrap_or(0.0) as i32, k[i + 1].as_f64().unwrap_or(0.0) as i32, k[i + 2].as_f64().unwrap_or(0.0) as i32];
    let kills: Vec<Kill> = v["kills"]
        .as_array()
        .into_iter()
        .flatten()
        .take(2000)
        .map(|k| Kill {
            round: k[0].as_u64().unwrap_or(0) as u32,
            t: k[1].as_f64().unwrap_or(0.0) as f32,
            by: id_of(k[2].as_str().unwrap_or("")),
            of: id_of(k[3].as_str().unwrap_or("")),
            at: pos(k, 4),
            fell: pos(k, 7),
            hs: k[10].as_i64().unwrap_or(0) != 0,
            gun: k[11].as_str().unwrap_or("").chars().take(16).collect(),
        })
        .collect();
    out.kills = kills;
    recount_openings(&mut out);
    Some(out)
}

/// Opening duels from the kill log: the first kill of each round, one a round (the plugin's own
/// count could take two in a round when the game started a round twice around a restart: 13 for
/// 12 rounds). Only when there's a kill log.
pub fn recount_openings(o: &mut Outcome) {
    if o.kills.is_empty() {
        return;
    }
    for l in o.teams.iter_mut().flatten() {
        l.ok = 0;
        l.od = 0;
    }
    let mut rounds: Vec<u32> = o.kills.iter().map(|k| k.round).collect();
    rounds.sort_unstable();
    rounds.dedup();
    for r in rounds {
        let Some(first) = o.kills.iter().filter(|k| k.round == r).min_by(|a, b| a.t.total_cmp(&b.t)).cloned() else { continue };
        let line = |o: &mut Outcome, id: &str| -> Option<(usize, usize)> {
            o.teams.iter().enumerate().find_map(|(t, team)| team.iter().position(|l| l.id == id || (l.id.is_empty() && l.name == id)).map(|i| (t, i)))
        };
        if let Some((t, i)) = line(o, &first.by) {
            o.teams[t][i].ok += 1;
        }
        if let Some((t, i)) = line(o, &first.of) {
            o.teams[t][i].od += 1;
        }
    }
}

/// A stopped night and the rest of it (played from `resume_point`): one night. The rest's
/// score is the whole night's; its rounds come after the ones kept; the players' numbers add up
/// (in overtime the night goes back to its block's start, so the numbers of the rounds between
/// count twice: a small overcount kept rather than guessed away).
/// A night's rounds up to `r` only (the rounds from it on not taken: N-01's mixed clans): the log
/// and kills cut, the score and each player's kills and deaths counted again from what's kept
pub fn cut_at(o: &Outcome, r: usize) -> Outcome {
    let mut out = o.clone();
    out.log.truncate(r);
    out.rounds = out.log.len() as u32;
    out.kills.retain(|k| (k.round as usize) < r);
    out.score = [out.log.iter().filter(|x| x.w == 0).count() as u32, out.log.iter().filter(|x| x.w == 1).count() as u32];
    for t in 0..2 {
        for l in out.teams[t].iter_mut() {
            let key = |who: &str| who == l.id || (!l.name.is_empty() && who == l.name);
            // (from the kept rounds' kills and log: the kills, headshots, deaths, each round's 3K/4K/5K
            // as gm_scrim counts them, the clutches)
            l.k = out.kills.iter().filter(|k| key(&k.by)).count() as u32;
            l.d = out.kills.iter().filter(|k| key(&k.of)).count() as u32;
            l.hs = out.kills.iter().filter(|k| key(&k.by) && k.hs).count() as u32;
            let mut per_round = std::collections::BTreeMap::<u32, u32>::new();
            for k in out.kills.iter().filter(|k| key(&k.by)) {
                *per_round.entry(k.round).or_default() += 1;
            }
            l.k3 = per_round.values().filter(|n| **n == 3).count() as u32;
            l.k4 = per_round.values().filter(|n| **n == 4).count() as u32;
            l.k5 = per_round.values().filter(|n| **n >= 5).count() as u32;
            l.clutch = out.log.iter().filter(|x| !x.clutch.is_empty() && key(&x.clutch)).count() as u32;
            // (what's counted for the whole try only - damage, plants, defuses, team kills - in the
            // share of their rounds that's kept: never the dropped rounds' too, CUT-1)
            // (a line without its rounds: the try's)
            let (played, kept) = if l.rounds > 0 { (l.rounds, l.rounds.min(out.rounds)) } else { ((o.log.len() as u32).max(1), out.rounds) };
            let share = |v: u32| ((v as u64 * kept as u64 + played as u64 / 2) / played as u64) as u32;
            l.dmg = share(l.dmg);
            l.plant = share(l.plant);
            l.defuse = share(l.defuse);
            l.tk = share(l.tk);
            l.rounds = l.rounds.min(out.rounds);
        }
    }
    // (the opening duels of the kept rounds only; none kept: none)
    if !o.kills.is_empty() {
        for l in out.teams.iter_mut().flatten() {
            l.ok = 0;
            l.od = 0;
        }
        recount_openings(&mut out);
    }
    out
}

/// A night whose clans got mixed in round `cut` (of `o`, this try merged with the part before it when
/// it went on from a stop, `before`, at `o.resumed_at`): what's kept. The part before a resume is
/// kept as it was, and only this try is cut: cutting the merged night counted the whole try's
/// damage and multi-kills on top of the kept part's (CUT-1)
pub fn cut_mixed(before: Option<&Outcome>, this_try: &Outcome, merged: &Outcome, cut: usize) -> Outcome {
    let from = this_try.resumed_at as usize;
    match before {
        Some(b) if from > 0 && cut >= from => merge(b, &cut_at(this_try, cut - from), from as u32),
        Some(b) if from > 0 => cut_at(b, cut),
        _ => cut_at(merged, cut),
    }
}

pub fn merge(before: &Outcome, rest: &Outcome, from: u32) -> Outcome {
    let mut out = rest.clone();
    let mut log: Vec<Round> = before.log.iter().take(from as usize).cloned().collect();
    log.extend(rest.log.iter().cloned());
    out.log = log;
    out.rounds = out.log.len() as u32;
    out.resumed_at = from;
    // (the earlier tries' recordings, of the rounds kept from them: N-03)
    out.parts = before.parts.iter().filter(|p| p.1 < from).cloned().collect();
    // (the calls made before the stop count too: each start of the game counts from 0; N-06's
    // suggestion before a crash was lost)
    out.calls = [0, 1, 2].map(|i| before.calls[i] + rest.calls[i]);
    let keep = |k: &&Kill| k.round < from;
    let mut kills: Vec<Kill> = before.kills.iter().filter(keep).cloned().collect();
    kills.extend(rest.kills.iter().map(|k| Kill { round: k.round + from, ..k.clone() }));
    out.kills = kills;
    for t in 0..2 {
        for b in &before.teams[t] {
            match out.teams[t].iter_mut().find(|l| l.name == b.name) {
                Some(l) => {
                    l.k += b.k;
                    l.d += b.d;
                    l.hs += b.hs;
                    l.dmg += b.dmg;
                    l.ok += b.ok;
                    l.od += b.od;
                    l.clutch += b.clutch;
                    l.k3 += b.k3;
                    l.k4 += b.k4;
                    l.k5 += b.k5;
                    l.plant += b.plant;
                    l.defuse += b.defuse;
                    l.tk += b.tk;
                    l.rounds += b.rounds;
                }
                None => out.teams[t].push(b.clone()),
            }
        }
        out.teams[t].sort_by(|a, b| b.k.cmp(&a.k).then(a.d.cmp(&b.d)));
    }
    recount_openings(&mut out);
    out
}

/// A try that stopped before any round of it was over: no rounds to keep, but the calls made in it count with
/// the night's so far (each start of the game counts from 0)
pub fn keep_calls(before: &mut Outcome, this_try: &Outcome) {
    before.calls = [0, 1, 2].map(|i| before.calls[i] + this_try.calls[i]);
}

/// career_live.json's text, when it's for this start of the night
pub fn parse_live(text: &str, id: &str) -> Option<Value> {
    let v: Value = serde_json::from_str(text.trim()).ok()?;
    (v["id"].as_str()? == id).then_some(v)
}

#[cfg(test)]
mod tests {

    /// (v8) A [people] line's age= word agrees with the player's age: a 14-year-old saved without one is a kid, a
    /// 30-year-old marked a kid is written as one (toward the younger), an adult without one gets none
    #[test]
    fn people_lines_say_the_age() {
        let mut c = super::super::new_career("c-night-age", "cstrike", 1);
        let ids: Vec<String> = c.players.iter().take(3).map(|p| p.id.clone()).collect();
        for (id, age, traits) in [(&ids[0], 14u8, "talk=chatty"), (&ids[1], 30, "age=kid humor=dry"), (&ids[2], 30, "humor=dry")] {
            let p = c.player_mut(id).unwrap();
            p.age = age;
            p.traits = traits.into();
        }
        let ps: Vec<&Player> = ids.iter().map(|id| c.players.iter().find(|p| &p.id == id).unwrap()).collect();
        let ini = people_ini(&c, &ps);
        let lines: Vec<&str> = ini.lines().filter(|l| l.contains('|')).collect();
        assert!(lines[0].contains(" age=kid") && lines[1].contains(" age=kid") && !lines[2].contains("age="), "{ini}");
        assert!(lines.iter().all(|l| l.matches("age=").count() <= 1), "{ini}");
    }

    use super::super::{new_career, world};
    use super::*;

    fn career() -> Career {
        new_career("c-test", "cstrike", 1)
    }

    /// winfix r65b: try 1 (a suggestion "nah", an overrule) stopped after round 1; try 2 (a suggestion "ok") stopped
    /// in its first round; try 3 finished. The result said "1 suggestion, 0 taken": try 2's calls were dropped with
    /// its empty rounds
    #[test]
    fn a_try_stopped_before_its_first_round_ended_keeps_its_calls() {
        let mut so_far = Outcome { log: vec![Round::default()], calls: [1, 0, 1], ..Default::default() };
        let try2 = Outcome { log: vec![], calls: [1, 1, 0], resumed_at: 1, ..Default::default() };
        keep_calls(&mut so_far, &try2);
        let try3 = Outcome { log: vec![Round::default(); 11], calls: [0, 0, 0], resumed_at: 1, ..Default::default() };
        let all = merge(&so_far, &try3, 1);
        assert_eq!(all.calls, [2, 1, 1], "two suggestions, one taken, one overrule");
        assert_eq!(all.log.len(), 12);
    }

    #[test]
    fn one_opening_duel_a_round_from_the_kill_log() {
        let k = |round: u32, t: f32, by: &str, of: &str| Kill { round, t, by: by.into(), of: of.into(), ..Default::default() };
        let l = |id: &str, ok: u32| Line { id: id.into(), name: id.into(), ok, od: ok, ..Default::default() };
        let mut o = Outcome { teams: [vec![l("leek", 3), l("nap", 2)], vec![l("kevin", 2)]], ..Default::default() };
        // round 0: Vex first; round 1 two kills at once around a restart, the earlier counts; round 2: Kevin
        o.kills = vec![k(0, 10.0, "leek", "kevin"), k(0, 20.0, "kevin", "nap"), k(1, 5.0, "nap", "kevin"), k(1, 4.0, "kevin", "leek"), k(2, 30.0, "kevin", "nap")];
        recount_openings(&mut o);
        let ok: u32 = o.teams.iter().flatten().map(|x| x.ok).sum();
        let od: u32 = o.teams.iter().flatten().map(|x| x.od).sum();
        assert_eq!((ok, od), (3, 3), "one a round");
        assert_eq!((o.teams[0][0].ok, o.teams[1][0].ok), (1, 2));
    }

    #[test]
    fn the_servers_name_tonight() {
        let c = super::super::new_career("c-host", "cstrike", 1);
        assert_eq!(server_title(&c, c.night("scrim1").unwrap()), "aSc vs hii - scrim");
        assert_eq!(server_title(&c, c.night("w1").unwrap()), "aSc vs rmp - CXL Open week 1");
        let ini = match_ini(&c, c.night("w1").unwrap(), "c_host_w1_1");
        assert!(ini.contains("hostname=aSc vs rmp - CXL Open week 1\r\n"), "{ini}");
    }

    /// A Career woman whose name says nothing (no [names] hint; in game gm_women 10 would mostly make
    /// her a man) goes into people_fixed.ini as sex=woman, so gm_people, her voice and chat follow the
    /// career; a Career man as sex=man, whatever his name would roll
    #[test]
    fn a_careers_women_and_men_go_into_the_game_as_they_are() {
        let mut c = career();
        super::super::people::assign_genders(&mut c);
        let n = c.night("scrim1").unwrap().clone();
        let [home, _] = lineup(&c, &n);
        let (her, him) = (home[0].id.clone(), home[1].id.clone());
        for (id, name, g) in [(&her, "Zorblax", "f"), (&him, "Anna", "m")] {
            let p = c.player_mut(id).unwrap();
            p.name = name.into();
            p.extra.insert("g".into(), serde_json::json!(g));
        }
        let [home, _] = lineup(&c, &n);
        let people = people_ini(&c, &home);
        let line = |name: &str| people.lines().find(|l| l.contains(&format!("]{name}|")) || l.starts_with(&format!("{name}|"))).unwrap_or_default().to_string();
        assert!(line("Zorblax").contains(" sex=woman aim="), "{people}");
        assert!(line("Anna").contains(" sex=man aim="), "a man named like a woman stays a man in game: {people}");
        assert_eq!(people.matches("sex=").count(), home.len(), "one each, never twice: {people}");
    }

    #[test]
    fn files_for_a_night() {
        let mut c = career();
        // (as a new career has them: the written people as written, Mara a woman)
        super::super::people::assign_genders(&mut c);
        let n = c.night("scrim1").unwrap();
        let [home, away] = lineup(&c, n);
        // four of yours (the bench sits out, you take a place) and their five
        assert_eq!(home.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["Vex", "Sable", "Mara", "Jace"]);
        assert_eq!(away.len(), 5);
        let ini = match_ini(&c, n, "c_test_scrim1_1");
        for line in ["id=c_test_scrim1_1", "kind=scrim", "maxrounds=12", "playall=1", "knife=0", "overtime=0", "side0=CT", "human=0", "team0=Ascension", "team1=Hiisi", "bots0=[aSc]Vex,[aSc]Sable,[aSc]Mara,[aSc]Jace"] {
            assert!(ini.contains(&format!("{line}\r\n")), "{line}\n{ini}");
        }
        // (their five wear their tag the way their clan does)
        let theirs = away.iter().map(|p| super::super::clan::game_name(&c, p)).collect::<Vec<_>>();
        assert!(theirs[0].contains(&c.others.iter().find(|o| o.id == n.vs).unwrap().tag) && theirs[0].ends_with("kiuas"), "{theirs:?}");
        assert!(ini.contains(&format!("bots1={}\r\n", theirs.join(","))), "{ini}");
        let all: Vec<&Player> = home.iter().chain(away.iter()).copied().collect();
        let db = profile_db(&c, &all, 100);
        assert!(db.contains("\r\nTemplate Career\r\nEnd\r\n"), "{db}");
        assert!(db.contains("\r\nCareer \"[aSc]Sable\"\r\n\tSkill = 97\r\n\tAggression = 45\r\n\tTeamwork = 58\r\n\tWeaponPreference = awp\r\n\tWeaponPreference = scout\r\n"), "{db}");
        assert_eq!(db.matches("\r\nEnd\r\n").count(), 11, "Default, the template and nine players");
        let people = people_ini(&c, &all);
        let leek_util = home[0].stats.utility;
        let leek_xp = super::super::together::call_xp(&c, home[0]).round() as u8;
        let leek_chem = super::super::together::chem_with(&c, home[0], &all);
        assert!(leek_chem > 0, "Vex has played with his clan");
        assert!(people.contains(&format!("\r\n[aSc]Vex|-|talk=chatty humor=goofy age=teen hobby=music temper=tilty style=rusher region=us sex=man aim=78 reflexes=74 aggression=82 teamwork=52 utility={leek_util} callxp={leek_xp} chem={leek_chem}\r\n")), "{people}");
        assert!(people.contains("\r\n[aSc]Mara|helpful_vet|warmth=warm age=adult hobby=work temper=chill style=nader region=us sex=woman aim=62"), "{people}");
        // a style in the traits wins over the position's
        assert!(people.contains("\r\n[aSc]Jace|-|warmth=cold talk=quiet age=teen temper=normal style=lurker"), "{people}");
    }

    #[test]
    fn every_player_tonight_carries_their_utility_for_the_brain() {
        let mut c = career();
        // (two of yours rated far apart: the brain plays their grenades by these numbers)
        c.players.iter_mut().find(|p| p.name == "Vex").unwrap().stats.utility = 10;
        c.players.iter_mut().find(|p| p.name == "Sable").unwrap().stats.utility = 90;
        let n = c.night("scrim1").unwrap().clone();
        let [home, away] = lineup(&c, &n);
        let all: Vec<&Player> = home.iter().chain(away.iter()).copied().collect();
        let people = people_ini_for(&c, Some(&n), &all);
        let lines: Vec<&str> = people.split("\r\n").filter(|l| l.contains('|')).collect();
        assert_eq!(lines.len(), all.len(), "{people}");
        for p in &all {
            let name = super::super::clan::game_name(&c, p);
            let line = lines.iter().find(|l| l.starts_with(&format!("{name}|"))).unwrap_or_else(|| panic!("{name}\n{people}"));
            assert!(line.contains(&format!(" utility={} callxp=", p.stats.utility)), "{line}");
            // (and their calling experience and chemistry with tonight's clanmates: ls_bot caller / chem)
            let xp = super::super::together::call_xp(&c, p).round() as u8;
            let chem = super::super::together::chem_with(&c, p, &all);
            assert!(line.ends_with(&format!(" callxp={xp} chem={chem}")), "{line}");
        }
        for (who, want) in [("Vex", 10), ("Sable", 90)] {
            let name = super::super::clan::game_name(&c, c.players.iter().find(|p| p.name == who).unwrap());
            let line = lines.iter().find(|l| l.starts_with(&format!("{name}|"))).unwrap_or_else(|| panic!("{name}\n{people}"));
            assert!(line.contains(&format!(" utility={want} ")), "{line}");
        }
    }

    #[test]
    fn gentle_softens_the_other_clans_top_in_the_profiles() {
        let mut c = career();
        // a rival at the very top, and yours (Sable plays at 97)
        let rival = c.players.iter_mut().find(|p| p.clan != "bh").unwrap();
        rival.stats.aim = 95;
        rival.stats.reflexes = 95;
        let (rid, rclan) = (rival.id.clone(), rival.clan.clone());
        let skill = |c: &Career, id: &str| {
            let p = c.players.iter().find(|p| p.id == id).unwrap();
            let db = profile_db(c, &[p], 100);
            // (the last Skill line is the player's, after Default's)
            let line = &db[db.rfind("\tSkill = ").unwrap() + 9..];
            line[..line.find('\r').unwrap()].parse::<u8>().unwrap()
        };
        let nap = c.players.iter().find(|p| p.name == "Sable").unwrap().id.clone();
        let (r_normal, n_normal) = (skill(&c, &rid), skill(&c, &nap));
        assert!(r_normal >= 95 && n_normal == 97, "{r_normal} {n_normal}");
        super::super::curve::set(&mut c, "steep").unwrap();
        assert_eq!(skill(&c, &rid), r_normal, "Steep as it is");
        super::super::curve::set(&mut c, "gentle").unwrap();
        let aim = super::super::people::tonight(c.players.iter().find(|p| p.id == rid).unwrap()).stats.aim;
        let add = super::super::curve::personality_add(aim, 100);
        assert_eq!(skill(&c, &rid), super::super::curve::soft_top(&c, &rclan, r_normal, add));
        assert!(super::super::curve::brain_skill(skill(&c, &rid), add) < 95.0, "under the full pro end in the brain");
        assert_eq!(skill(&c, &nap), 97, "yours as they are");
    }

    #[test]
    fn names_the_files_can_carry() {
        assert_eq!(safe_name("  Le\"ek,; |x=y\\ "), "Leek xy");
        assert_eq!(safe_name(&"x".repeat(40)).len(), 31);
        assert_eq!(temper(80), "chill");
        assert_eq!(temper(55), "tilty");
        assert_eq!(temper(60), "normal");
        assert_eq!(world::POSITIONS.iter().map(|p| style_for(p)).collect::<Vec<_>>(), ["rusher", "awper", "lurker", "nader", "careful"]);
    }

    /// PL-11: the game's quota manager fills a gap from the loaded profiles at random, so on a
    /// Career night (bot_profile_db BotProfile_Career.db) it can only bring back one of tonight's
    /// players: the file holds the night's bots (career_match.ini's bots0 and bots1) and nobody else.
    /// (local_night_bot_drop_real checks it on a real night: a bot kicked mid-round, no stranger.)
    #[test]
    fn the_nights_profiles_are_tonights_players_only() {
        let c = career();
        for id in ["w1", "scrim1"] {
            let Some(n) = c.night(id) else { continue };
            let d = std::env::temp_dir().join(format!("ls-career-pl11-{id}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&d);
            let data = d.join("addons/amxmodx/data/gamemodes");
            std::fs::create_dir_all(&data).unwrap();
            write_files(None, &d, &data, &c, n).unwrap();
            let db = std::fs::read_to_string(d.join(PROFILE)).unwrap();
            let mut profiles: Vec<String> = db.lines().filter_map(|l| l.strip_prefix("Career \"")).map(|r| r.trim_end_matches('"').to_string()).collect();
            let ini = std::fs::read_to_string(data.join(MATCH_FILE)).unwrap();
            let mut bots: Vec<String> = ini.lines().filter_map(|l| l.strip_prefix("bots0=").or_else(|| l.strip_prefix("bots1="))).flat_map(|v| v.trim_matches('"').split(',').map(str::to_string).collect::<Vec<_>>()).filter(|b| !b.is_empty()).collect();
            profiles.sort();
            bots.sort();
            assert!(!bots.is_empty(), "{ini}");
            assert_eq!(profiles, bots, "{id}: BotProfile_Career.db is tonight's bots and nobody else");
            let _ = std::fs::remove_dir_all(&d);
        }
    }

    #[test]
    fn writes_and_clears() {
        let c = career();
        let n = c.night("w1").unwrap();
        let d = std::env::temp_dir().join(format!("ls-career-night-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let data = d.join("addons/amxmodx/data/gamemodes");
        std::fs::create_dir_all(&data).unwrap();
        std::fs::write(data.join(RESULT_FILE), "old").unwrap();
        // (Loner-Strike set up there: its record notes Career's file, which a full uninstall then takes out)
        let mut rec = crate::setup::record::Record::open(&d);
        rec.begin("core");
        rec.done("core", serde_json::json!(1)).unwrap();
        let id = write_files(None, &d, &data, &c, n).unwrap();
        assert!(crate::setup::record::Record::open(&d).owned().contains(&PROFILE.to_string()), "BotProfile_Career.db is in the record");
        assert_eq!(id, "c_test_w1_0", "only what the command line keeps whole");
        assert!(!data.join(RESULT_FILE).exists(), "last night's result goes");
        assert!(d.join(PROFILE).is_file() && data.join(PEOPLE_FILE).is_file());
        assert!(std::fs::read_to_string(data.join(MATCH_FILE)).unwrap().contains(&format!("bots1={}\r\n", lineup(&c, n)[1].iter().map(|p| super::super::clan::game_name(&c, p)).collect::<Vec<_>>().join(","))));
        let _ = std::fs::remove_dir_all(&d);
    }

    /// A player whose card has a voice keeps it: pinned by the name the game shows (gm_botvoice's
    /// A player's mic spam goes on his people_fixed.ini line (micspam=), read by gm_people and gm_botvoice
    /// as a Named bot's; by personality writes nothing
    #[test]
    fn mic_spam_goes_on_the_nights_people_line() {
        let mut c = career();
        let n = c.night("w1").unwrap().clone();
        let [home, _] = lineup(&c, &n);
        let (a, b) = (home[0].id.clone(), home[1].id.clone());
        super::super::persona::set_micspam(&mut c, &a, "music").unwrap();
        // (a career file with something else in it: never on the line)
        c.player_mut(&b).unwrap().extra.insert("micspam".into(), serde_json::json!("always tunes"));
        let [home, _] = lineup(&c, &n);
        let ini = people_ini(&c, &home);
        let name = |id: &str| super::super::clan::game_name(&c, c.players.iter().find(|p| p.id == id).unwrap());
        let line_a = ini.lines().find(|l| l.starts_with(&format!("{}|", name(&a)))).unwrap();
        assert!(line_a.ends_with(" micspam=music"), "{line_a}");
        let line_b = ini.lines().find(|l| l.starts_with(&format!("{}|", name(&b)))).unwrap();
        assert!(!line_b.contains("micspam"), "{line_b}");
        assert_eq!(ini.matches("micspam=").count(), 1, "{ini}");
    }

    /// assigned.ini); one without a voice isn't pinned (he gets one by his name)
    #[test]
    fn card_voices_are_pinned_for_the_night() {
        let mut c = career();
        let n = c.night("w1").unwrap().clone();
        let [home, away] = lineup(&c, &n);
        let (a, b) = (home[0].id.clone(), away[0].id.clone());
        for p in c.players.iter_mut() {
            if p.id == a {
                p.extra.insert("voice".into(), serde_json::json!("w6364_lite"));
            } else if p.id == b {
                p.extra.insert("voice".into(), serde_json::json!("Bad/Voice"));
            }
        }
        let d = std::env::temp_dir().join(format!("ls-career-voices-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let data = d.join("addons/amxmodx/data/gamemodes");
        std::fs::create_dir_all(&data).unwrap();
        write_files(None, &d, &data, &c, &n).unwrap();
        let pins = crate::botvoice::assigned(&crate::botvoice::dir(&d));
        let pa = c.players.iter().find(|p| p.id == a).unwrap();
        assert_eq!(pins.get(&super::super::clan::game_name(&c, pa)).map(String::as_str), Some("w6364_lite"));
        assert_eq!(pins.len(), 1, "{pins:?}");
        // (the same night again writes nothing new)
        write_files(None, &d, &data, &c, &n).unwrap();
        assert_eq!(std::fs::read_to_string(crate::botvoice::dir(&d).join("assigned.ini")).unwrap().lines().count(), 1);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn mic_habits_go_in_for_the_night() {
        let mut c = career();
        let n = c.night("w1").unwrap().clone();
        let [home, _] = lineup(&c, &n);
        let a = home[0].id.clone();
        for p in c.players.iter_mut().filter(|p| p.id == a) {
            p.extra.insert("mic".into(), serde_json::json!("rarely"));
        }
        let d = std::env::temp_dir().join(format!("ls-career-mics-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let data = d.join("addons/amxmodx/data/gamemodes");
        std::fs::create_dir_all(&data).unwrap();
        write_files(None, &d, &data, &c, &n).unwrap();
        let m = crate::botvoice::mic_habits(&crate::botvoice::dir(&d));
        let pa = c.players.iter().find(|p| p.id == a).unwrap();
        // the one set on his card; every other player tonight what his card works out to ("silent" ones aren't written)
        assert_eq!(m.get(&super::super::clan::game_name(&c, pa)).map(String::as_str), Some("rarely"));
        let [home, away] = lineup(&c, &n);
        for p in home.iter().chain(away.iter()) {
            let want = player_mic(p);
            assert_eq!(m.get(&super::super::clan::game_name(&c, p)).map(String::as_str), (want != "never").then_some(want), "{}", p.name);
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn clan_models_go_in_the_match_ini() {
        use crate::tools::playerskins::{CT_MODELS, T_MODELS};
        let mut c = career();
        let n = c.night("w1").unwrap().clone();
        let d = std::env::temp_dir().join(format!("ls-career-models-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(super::super::clan::crest_dir(&d)).unwrap();
        std::fs::write(super::super::clan::crest_dir(&d).join(format!("{}.png", c.clan.id)), b"crest").unwrap();
        let named = |tag: &str, m: &str, png: &[u8]| -> Result<String, String> {
            assert_eq!(png, b"crest");
            Ok(format!("lsc{tag}{m}"))
        };
        // the switch off, or on without jerseys: stock models, no lines
        assert!(model_lines(&c, &n, &d, named).is_empty());
        super::super::clan::set(&mut c, &serde_json::json!({"logoOnPlayers": true})).unwrap();
        assert!(model_lines(&c, &n, &d, named).is_empty(), "the logo on your players needs jerseys");
        super::super::looks::earn(&mut c, "jerseys", "jersey_patch", "", serde_json::json!({}));
        let lines = model_lines(&c, &n, &d, named);
        assert_eq!(lines.len(), 1, "yours only: {lines:?}");
        let (ct, t) = lines[0].strip_prefix("models0=").unwrap().split_once(',').unwrap();
        let tag: String = c.clan.tag.to_lowercase().chars().filter(|ch| ch.is_ascii_alphanumeric()).collect();
        assert!(CT_MODELS.iter().any(|m| ct == format!("lsc{tag}{m}")) && T_MODELS.iter().any(|m| t == format!("lsc{tag}{m}")), "{lines:?}");
        assert!(!ct.ends_with("spetsnaz") && !t.ends_with("militia"), "Counter-Strike 1.6 has no Condition Zero models");
        assert_eq!(model_lines(&c, &n, &d, named), lines, "the same models every night");
        // a side that failed plays the stock model; both failed: no line
        let half = model_lines(&c, &n, &d, |tag, m, _| if CT_MODELS.contains(&m) { Err("no".into()) } else { Ok(format!("lsc{tag}{m}")) });
        assert_eq!(half, [format!("models0=,{t}")]);
        assert!(model_lines(&c, &n, &d, |_, _, _| Err("no".into())).is_empty());
        // gm_scrim's line format, after the rest of the file
        let ini = match_ini(&c, &n, "x") + &lines.join("\r\n") + "\r\n";
        assert!(ini.contains("\r\nbots1=") && ini.ends_with(&format!("\r\nmodels0={ct},{t}\r\n")));
        let _ = std::fs::remove_dir_all(&d);
    }

    /// what gm_scrim writes (lsc_write_result), with the person as "Player"
    pub const RESULT: &str = r#"{"id":"c_test_w1_0","kind":"match","map":"de_dust2","date":"2026-12-08 21:40","ts":1,"maxrounds":30,"rounds":29,"overtime":0,"human":0,"score":[16,13],"winner":0,"teams":[{"name":"Basement Heroes","players":[{"name":"Vex","bot":1,"k":21,"d":19,"hs":9,"dmg":2380,"ok":5,"od":6,"clutch":0,"k3":2,"k4":0,"k5":0,"plant":3,"defuse":0,"tk":0,"rounds":29},{"name":"Player","bot":0,"k":24,"d":17,"hs":11,"dmg":2710,"ok":4,"od":2,"clutch":1,"k3":1,"k4":1,"k5":0,"plant":1,"defuse":2,"tk":0,"rounds":29}]},{"name":"Night Shift","players":[{"name":"Riot","bot":1,"k":27,"d":18,"hs":14,"dmg":2900,"ok":7,"od":3,"clutch":2,"k3":3,"k4":0,"k5":0,"plant":0,"defuse":1,"tk":0,"rounds":29}]}],"log":[{"w":1,"side":"T","why":"elim","clutch":"","vs":0},{"w":0,"side":"CT","why":"defuse","clutch":"Player","vs":2,"buy":[2,0]}],"kills":[[0,41.5,"Riot","Vex",100,-200,64,900,-150,0,1,"awp"],[1,12.0,"Player","Riot",5,6,7,8,9,10,0,"m4a1"]],"complete":1}"#;

    #[test]
    fn reads_the_result() {
        let c = career();
        let n = c.night("w1").unwrap();
        let r = parse_result(RESULT, "c_test_w1_0", &c, n).unwrap();
        assert_eq!(r.score, [16, 13]);
        assert_eq!(r.rounds, 29);
        assert_eq!(r.teams[0].iter().map(|l| (l.id.as_str(), l.k)).collect::<Vec<_>>(), [("you", 24), ("leek", 21)], "best first, the person is you");
        assert_eq!(r.teams[1][0].id, "lawnchair");
        assert_eq!((r.log[1].w, r.log[1].why.as_str(), r.log[1].clutch.as_str(), r.log[1].vs), (0, "defuse", "Player", 2));
        // another start's result, an unfinished one, or junk: none
        assert!(parse_result(RESULT, "c_test_w1_1", &c, n).is_none());
        assert!(parse_result(&RESULT.replace("\"complete\":1", "\"complete\":0"), "c_test_w1_0", &c, n).is_none());
        assert!(parse_result("{", "c_test_w1_0", &c, n).is_none());
        assert!(parse_live(r#"{"id":"x","round":3}"#, "x").is_some());
        assert_eq!(r.log[1].buy, [2, 0]);
        assert_eq!(r.kills.len(), 2);
        let k = &r.kills[0];
        assert_eq!((k.round, k.t, k.by.as_str(), k.of.as_str(), k.at, k.fell, k.hs, k.gun.as_str()), (0, 41.5, "lawnchair", "leek", [100, -200, 64], [900, -150, 0], true, "awp"));
        assert_eq!((r.kills[1].by.as_str(), r.kills[1].of.as_str()), ("you", "lawnchair"));
        // a night so far reads without being complete
        let part = RESULT.replace("\"complete\":1", "\"complete\":0");
        assert!(parse_so_far(&part, "c_test_w1_0", &c, n).is_some());
        assert!(parse_live(r#"{"id":"y","round":3}"#, "x").is_none());
        // the names as the game had them tonight, tags on: the same players, their own names kept
        let mut c = c.clone();
        super::super::clan::set(&mut c, &serde_json::json!({"tagStyle": "tag|"})).unwrap();
        let gn = |name: &str| super::super::clan::game_name(&c, c.players.iter().find(|p| p.name == name).unwrap());
        let (leek, lawn) = (gn("Vex"), gn("Riot"));
        assert_eq!(leek, "aSc|Vex");
        assert_ne!(lawn, "Riot");
        let tagged = RESULT.replace("\"Vex\"", &format!("\"{leek}\"")).replace("\"Riot\"", &format!("\"{lawn}\""));
        let n = c.night("w1").unwrap();
        let t = parse_result(&tagged, "c_test_w1_0", &c, n).unwrap();
        assert_eq!(t.teams[0].iter().map(|l| (l.id.as_str(), l.name.as_str())).collect::<Vec<_>>(), [("you", "Player"), ("leek", "Vex")]);
        assert_eq!((t.teams[1][0].id.as_str(), t.teams[1][0].name.as_str()), ("lawnchair", "Riot"));
        assert_eq!((t.kills[0].by.as_str(), t.kills[0].of.as_str()), ("lawnchair", "leek"));
        assert_eq!((t.teams[0][1].ok, t.teams[1][0].ok), (r.teams[0][1].ok, r.teams[1][0].ok));
    }

    fn round(w: i8, side: &str) -> Round {
        Round { w, side: side.into(), ..Default::default() }
    }

    #[test]
    fn watching_or_skipping_the_bench_plays() {
        let mut c = career();
        let mut n = c.night("w1").unwrap().clone();
        n.how = "watch".into();
        assert_eq!(lineup(&c, &n)[0].iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["Vex", "Sable", "Mara", "Jace", "Ethan007"]);
        let ini = match_ini(&c, &n, "x");
        assert!(ini.contains("human=-1\r\n") && ini.contains("bots0=[aSc]Vex,[aSc]Sable,[aSc]Mara,[aSc]Jace,[aSc]Ethan007\r\n"), "{ini}");
        n.how = "skip".into();
        assert!(match_ini(&c, &n, "x").contains("human=-1\r\n"));
        n.how = "play".into();
        assert!(match_ini(&c, &n, "x").contains("human=0\r\n"));
        c.players.retain(|p| p.id != "ethan");
        n.how = "skip".into();
        assert_eq!(lineup(&c, &n)[0].len(), 4, "no bench: four");
    }

    #[test]
    fn a_stopped_night_goes_on_from_where_it_was() {
        let c = career();
        let mut n = c.night("w1").unwrap().clone();
        // (an MR15 night: the rounds below are counted for it)
        n.maxrounds = 30;
        assert_eq!(resume_point(&n), None);
        // 15 won on CT, then 2 lost on T (they won on CT)
        let mut log: Vec<Round> = (0..15).map(|_| round(0, "CT")).collect();
        log.extend([round(1, "CT"), round(1, "CT")]);
        n.so_far = Some(Outcome { log: log.clone(), ..Default::default() });
        assert_eq!(resume_point(&n), Some((15, 2, 17, "T")));
        let ini = match_ini(&c, &n, "x");
        assert!(ini.contains("resume=15,2,17\r\n") && ini.contains("side0=T\r\n") && ini.contains("knife=0\r\n"), "{ini}");
        // stopped right at half-time: the sides switch for the next round
        n.so_far = Some(Outcome { log: log[..15].to_vec(), ..Default::default() });
        assert_eq!(resume_point(&n), Some((15, 0, 15, "T")));
        // in overtime: back to the block's start, and halfway through a block the sides switch
        let mut ot: Vec<Round> = (0..15).map(|_| round(0, "CT")).chain((0..15).map(|_| round(1, "T"))).collect();
        ot.extend([round(0, "CT"), round(0, "CT"), round(1, "T"), round(0, "T")]);
        n.so_far = Some(Outcome { log: ot.clone(), ..Default::default() });
        assert_eq!(resume_point(&n), Some((15, 15, 30, "CT")));
        assert_eq!(side_at(&ot, 33, 30), Some("T"), "three into overtime: switched");
        assert_eq!(side_at(&ot, 34, 30), Some("T"));
    }

    #[test]
    fn a_stopped_night_and_its_rest_are_one_night() {
        let line = |id: &str, k: u32, d: u32| Line { id: id.into(), name: id.into(), k, d, rounds: 10, ..Default::default() };
        let kill = |round: u32| Kill { round, by: "leek".into(), of: "kevin".into(), ..Default::default() };
        let before = Outcome { score: [6, 4], teams: [vec![line("leek", 8, 5)], vec![line("kevin", 5, 8)]], log: (0..10).map(|i| round(if i < 6 { 0 } else { 1 }, "CT")).collect(), kills: vec![kill(0), kill(9)], ..Default::default() };
        let rest = Outcome { score: [16, 9], teams: [vec![line("leek", 20, 10), line("ethan", 3, 4)], vec![line("kevin", 9, 20)]], log: (0..15).map(|_| round(0, "T")).collect(), kills: vec![kill(0)], ..Default::default() };
        let m = merge(&before, &rest, 10);
        assert_eq!((m.score, m.rounds, m.resumed_at), ([16, 9], 25, 10));
        assert_eq!(m.teams[0].iter().map(|l| (l.id.as_str(), l.k, l.d, l.rounds)).collect::<Vec<_>>(), [("leek", 28, 15, 20), ("ethan", 3, 4, 10)]);
        assert_eq!(m.kills.iter().map(|k| k.round).collect::<Vec<_>>(), [0, 9, 10]);
    }

    /// F7-01: whatever a career holds (a night's kind with a line break and a console command in
    /// it, clan and league names, a player's name), career_match.ini has one line per key and gm_scrim
    /// never gets a name that leaves its quotes
    #[test]
    fn match_ini_never_writes_more_lines_than_keys() {
        let mut c = career();
        let evil = "x\r\nbots1=x\";quit;\"\nkind=match";
        c.clan.name = format!("Basement{evil}");
        if let Some(s) = c.league.as_mut() {
            s.name = format!("League{evil}");
        }
        for p in c.players.iter_mut() {
            p.name = format!("{}{evil}", p.name);
            p.region = "us\r\n[people]\r\nevil|x|y".into();
            p.arch = "joker|\n=x y".into();
            p.traits = "talk=chatty\u{1b} humor=go|ofy\r\n[people]".into();
        }
        for id in ["scrim1", "w1"] {
            let mut n = c.night(id).unwrap().clone();
            n.kind = format!("match\r\nbots1=x\";exec evil.cfg;\"");
            n.map = format!("de_dust2{evil}");
            let ini = match_ini(&c, &n, "c_test_1");
            let lines: Vec<&str> = ini.split("\r\n").filter(|l| !l.is_empty()).collect();
            assert!(!ini.replace("\r\n", "").contains(['\r', '\n']), "{ini:?}");
            assert!(lines[0].starts_with(';'));
            let keys: Vec<&str> = lines[1..].iter().map(|l| l.split_once('=').map(|(k, _)| k).unwrap_or_else(|| panic!("not key=value: {l:?}"))).collect();
            let mut unique = keys.clone();
            unique.sort();
            unique.dedup();
            assert_eq!(unique.len(), keys.len(), "one line per key: {keys:?}");
            assert!(keys.iter().all(|k| !k.is_empty() && k.chars().all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit())), "{keys:?}");
            assert!(lines.contains(&"kind=scrim"), "an unknown kind is a scrim: {ini}");
            assert!(lines.iter().all(|l| l.len() <= 511), "{ini}");
            for l in &lines[1..] {
                let (k, v) = l.split_once('=').unwrap();
                if ["bots0", "bots1", "team0", "team1", "hostname", "caller"].contains(&k) {
                    assert!(!v.contains(['"', ';']), "{l}");
                }
            }
            // people_fixed.ini: a header, [people] and one line per player, each with its fields
            let [home, away] = lineup(&c, &n);
            let all: Vec<&Player> = home.iter().chain(away.iter()).copied().collect();
            let people = people_ini_for(&c, Some(&n), &all);
            let rows: Vec<&str> = people.split("\r\n").filter(|l| !l.is_empty()).collect();
            assert_eq!(rows.len(), all.len() + 2, "{people}");
            assert_eq!(rows.iter().filter(|l| **l == "[people]" || l.starts_with("[people]")).count(), 1, "{people}");
            for r in &rows[2..] {
                // (the last two fields: the kind, then the words; the name may hold a bar)
                let mut f = r.rsplitn(3, '|');
                let (words, arch) = (f.next().unwrap(), f.next().unwrap());
                assert_eq!(arch, "jokerxy", "{r}");
                assert!(words.split(' ').all(|w| w.matches('=').count() <= 1 && !w.contains(['|', '"', ';', '\u{1b}'])), "{r}");
                assert_eq!(words.split(' ').filter(|w| w.starts_with("region=")).count(), 1, "{r}");
            }
        }
        // (a kind the app makes is written as it is; a tryout reads as a scrim)
        let mut n = c.night("w1").unwrap().clone();
        for (k, want) in [("match", "match"), ("lan", "lan"), ("cup", "cup"), ("dryrun", "dryrun"), ("tryout", "scrim"), ("", "scrim")] {
            n.kind = k.into();
            assert_eq!(ini_kind(&n), want);
        }
    }

    /// The F7-01 attack on a real server (bench/PC): a career file whose next night's kind carries a
    /// console command. Its import is refused; the night's career_match.ini as this version writes it
    /// anyway goes to LS_F7_OUT/career_match.ini, for gm_scrim to read with +localinfo ls_career
    /// c_f7_1. `LS_F7_OUT=<folder> cargo test f7_attack_files -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn f7_attack_files() {
        let out = std::path::PathBuf::from(std::env::var("LS_F7_OUT").expect("LS_F7_OUT"));
        let mut c = career();
        let attack = "match\r\nbots1=x\";echo F7PWNED;\"";
        let i = c.nights.iter().position(|n| n.id == "w1").unwrap();
        c.nights[i].kind = attack.into();
        let file = super::super::save::export(&out, &c);
        std::fs::write(out.join("f7.lscareer"), file.to_string()).unwrap();
        match super::super::save::import(&file.to_string(), "c-f7") {
            Ok(_) => panic!("the attack imported"),
            Err(e) => println!("import refused: {e}"),
        }
        let mut n = c.nights[i].clone();
        n.how = "skip".into();
        let ini = match_ini(&c, &n, "c_f7_1");
        std::fs::write(out.join("career_match.ini"), &ini).unwrap();
        println!("{ini}");
    }
}
