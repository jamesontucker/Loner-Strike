//! A night in the game: the files the plugins read to play it, and the result they write.
//!
//! Before the game starts (CAREER-PLAN.md 2.6), in the game folder:
//! - BotProfile_Career.db: every player tonight as a bot profile (skill from aim and
//!   reflexes, their aggression, teamwork, guns and voice). gamemodes.amxx keeps this file
//!   loaded on a Career night instead of the bot style's.
//! - addons/amxmodx/data/gamemodes/people_fixed.ini: who each one is for gm_people (archetype,
//!   traits, temper from nerve) and the numbers gm_humanbots and the bot brain play them by.
//! - addons/amxmodx/data/gamemodes/career_match.ini: the night for gm_scrim (clans, players by
//!   side, rounds, knife, overtime, play all).
//! The game is started with +localinfo ls_career <match id>; the plugins only read these
//! files when that id is set and matches, so files left behind change nothing in a normal game.
//! After it: career_result.json (the whole night) and career_live.json (round by round).

use super::save::{Career, Line, Night, Outcome, Player, Round};
use serde_json::Value;
use std::path::Path;

pub const PROFILE: &str = "BotProfile_Career.db";
pub const MATCH_FILE: &str = "career_match.ini";
pub const PEOPLE_FILE: &str = "people_fixed.ini";
pub const RESULT_FILE: &str = "career_result.json";
pub const LIVE_FILE: &str = "career_live.json";

/// The id the game gets for this start of a night: unique per start, so a result from an
/// earlier try is never taken for this one
pub fn match_id(c: &Career, n: &Night) -> String {
    format!("{}-{}-{}", c.id, n.id, n.starts)
}

/// Tonight's players: your clan's bots (not the bench; you take a place) and theirs
pub fn lineup<'a>(c: &'a Career, n: &Night) -> [Vec<&'a Player>; 2] {
    [
        c.players.iter().filter(|p| p.clan == c.clan.id && !p.bench).collect(),
        c.players.iter().filter(|p| p.clan == n.vs).collect(),
    ]
}

/// A name the game and the files can carry: no quotes, separators or line breaks
pub fn safe_name(name: &str) -> String {
    let s: String = name.chars().filter(|c| !matches!(c, '"' | ',' | ';' | '|' | '\r' | '\n' | '=' | '\\') && !c.is_control()).collect();
    let s = s.trim();
    s.chars().take(31).collect()
}

/// The bot's internal skill (how it moves, buys, throws): mostly aim, some reflexes
pub fn profile_skill(p: &Player) -> u8 {
    ((p.stats.aim as f32 * 0.75 + p.stats.reflexes as f32 * 0.25).round() as u32).min(100) as u8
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

fn guns(gun: &str) -> &'static [&'static str] {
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

/// BotProfile_Career.db
pub fn profile_db(players: &[&Player]) -> String {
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
        out.push(format!("Career {}", safe_name(&p.name)));
        out.push(format!("\tSkill = {}", profile_skill(p)));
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
pub fn people_ini(players: &[&Player]) -> String {
    let mut out = vec!["; Written by Loner-Strike for a Career night (read only on one).".to_string(), "[people]".into()];
    for p in players {
        let mut traits: Vec<String> = p.traits.split_whitespace().filter(|t| !t.starts_with("temper=") && !t.starts_with("style=")).map(String::from).collect();
        traits.push(format!("temper={}", temper(p.stats.nerve)));
        // (a style in the traits wins over the position's: a lurker who's an anchor tonight)
        let style = p.traits.split_whitespace().find_map(|t| t.strip_prefix("style=")).unwrap_or(style_for(&p.pos)).to_string();
        traits.push(format!("style={style}"));
        let region = if p.region.is_empty() { String::new() } else { format!(" region={}", p.region) };
        let arch = if p.arch.is_empty() { "-" } else { &p.arch };
        out.push(format!(
            "{}|{}|{}{} aim={} reflexes={} aggression={} teamwork={}",
            safe_name(&p.name),
            arch,
            traits.join(" "),
            region,
            p.stats.aim,
            p.stats.reflexes,
            p.stats.aggression,
            p.stats.teamwork
        ));
    }
    out.join("\r\n") + "\r\n"
}

/// career_match.ini (gm_scrim)
pub fn match_ini(c: &Career, n: &Night, id: &str) -> String {
    let [home, away] = lineup(c, n);
    let names = |v: &[&Player]| v.iter().map(|p| safe_name(&p.name)).collect::<Vec<_>>().join(",");
    [
        "; Written by Loner-Strike for a Career night.".to_string(),
        format!("id={id}"),
        format!("kind={}", n.kind),
        format!("maxrounds={}", n.maxrounds),
        format!("playall={}", n.playall as u8),
        format!("knife={}", n.knife as u8),
        format!("overtime={}", n.overtime as u8),
        "side0=CT".into(),
        "human=0".into(),
        format!("team0={}", safe_name(&c.clan.name)),
        format!("team1={}", safe_name(&c.clan_name(&n.vs))),
        format!("bots0={}", names(&home)),
        format!("bots1={}", names(&away)),
    ]
    .join("\r\n")
        + "\r\n"
}

/// Writes tonight's files into the game (`dir` the game folder, `data` its gamemodes data folder)
/// and clears the last night's result. Returns the match id.
pub fn write_files(dir: &Path, data: &Path, c: &Career, n: &Night) -> Result<String, String> {
    let id = match_id(c, n);
    let [home, away] = lineup(c, n);
    let all: Vec<&Player> = home.iter().chain(away.iter()).copied().collect();
    let fail = |e: std::io::Error| crate::i18n::Msg::new("career.couldntPrepare", "Couldn't get the game ready for tonight ({{reason}}).").arg("reason", &e).en();
    std::fs::create_dir_all(data).map_err(fail)?;
    for f in [RESULT_FILE, LIVE_FILE] {
        match std::fs::remove_file(data.join(f)) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(fail(e)),
            _ => {}
        }
    }
    crate::sys::write_atomic(&dir.join(PROFILE), profile_db(&all).as_bytes()).map_err(fail)?;
    crate::sys::write_atomic(&data.join(PEOPLE_FILE), people_ini(&all).as_bytes()).map_err(fail)?;
    crate::sys::write_atomic(&data.join(MATCH_FILE), match_ini(c, n, &id).as_bytes()).map_err(fail)?;
    Ok(id)
}

/// The night's result from career_result.json's text, when it's this night's and complete.
/// Names become the players' ids (the person, whoever they played as, is "you").
pub fn parse_result(text: &str, id: &str, c: &Career, n: &Night) -> Option<Outcome> {
    let v: Value = serde_json::from_str(text.trim()).ok()?;
    if v["id"].as_str()? != id || v["complete"].as_i64() != Some(1) {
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
        map: v["map"].as_str().unwrap_or(&n.map).chars().take(32).collect(),
        date: v["date"].as_str().unwrap_or("").chars().take(20).collect(),
        ..Default::default()
    };
    for (t, team) in teams.iter().enumerate() {
        let known = if t == 0 { &home } else { &away };
        for p in team["players"].as_array().into_iter().flatten() {
            let name: String = p["name"].as_str().unwrap_or("").chars().take(32).collect();
            let bot = num(p, "bot") as u8;
            let id = known.iter().find(|k| safe_name(&k.name) == name).map(|k| k.id.clone()).unwrap_or_else(|| if t == 0 && bot == 0 { "you".into() } else { String::new() });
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
        });
    }
    Some(out)
}

/// career_live.json's text, when it's for this start of the night
pub fn parse_live(text: &str, id: &str) -> Option<Value> {
    let v: Value = serde_json::from_str(text.trim()).ok()?;
    (v["id"].as_str()? == id).then_some(v)
}

#[cfg(test)]
mod tests {
    use super::super::{new_career, world};
    use super::*;

    fn career() -> Career {
        new_career("c-test", "cstrike", 1)
    }

    #[test]
    fn files_for_a_night() {
        let c = career();
        let n = c.night("scrim1").unwrap();
        let [home, away] = lineup(&c, n);
        // four of yours (the bench sits out, you take a place) and their five
        assert_eq!(home.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["Leek", "Nap", "Celery", "Squishy"]);
        assert_eq!(away.len(), 5);
        let ini = match_ini(&c, n, "c-test-scrim1-1");
        for line in ["id=c-test-scrim1-1", "kind=scrim", "maxrounds=12", "playall=1", "knife=0", "overtime=0", "side0=CT", "human=0", "team0=Basement Heroes", "team1=Sauna Rush", "bots0=Leek,Nap,Celery,Squishy", "bots1=kiuas,loyly,sisu,vihta,tonttu"] {
            assert!(ini.contains(&format!("{line}\r\n")), "{line}\n{ini}");
        }
        let all: Vec<&Player> = home.iter().chain(away.iter()).copied().collect();
        let db = profile_db(&all);
        assert!(db.contains("\r\nTemplate Career\r\nEnd\r\n"), "{db}");
        assert!(db.contains("\r\nCareer Nap\r\n\tSkill = 83\r\n\tAggression = 45\r\n\tTeamwork = 58\r\n\tWeaponPreference = awp\r\n\tWeaponPreference = scout\r\n"), "{db}");
        assert_eq!(db.matches("\r\nEnd\r\n").count(), 11, "Default, the template and nine players");
        let people = people_ini(&all);
        assert!(people.contains("\r\nLeek|-|talk=chatty humor=goofy age=teen hobby=music temper=tilty style=rusher region=us aim=78 reflexes=74 aggression=82 teamwork=52\r\n"), "{people}");
        assert!(people.contains("\r\nCelery|helpful_vet|warmth=warm age=adult hobby=work temper=chill style=nader region=us aim=62"), "{people}");
        // a style in the traits wins over the position's
        assert!(people.contains("\r\nSquishy|-|warmth=cold talk=quiet age=teen temper=normal style=lurker"), "{people}");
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

    #[test]
    fn writes_and_clears() {
        let c = career();
        let n = c.night("match1").unwrap();
        let d = std::env::temp_dir().join(format!("ls-career-night-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let data = d.join("addons/amxmodx/data/gamemodes");
        std::fs::create_dir_all(&data).unwrap();
        std::fs::write(data.join(RESULT_FILE), "old").unwrap();
        let id = write_files(&d, &data, &c, n).unwrap();
        assert_eq!(id, "c-test-match1-0");
        assert!(!data.join(RESULT_FILE).exists(), "last night's result goes");
        assert!(d.join(PROFILE).is_file() && data.join(PEOPLE_FILE).is_file());
        assert!(std::fs::read_to_string(data.join(MATCH_FILE)).unwrap().contains("bots1=lawnchair,clamp,Kevin,radiator,soggy\r\n"));
        let _ = std::fs::remove_dir_all(&d);
    }

    /// what gm_scrim writes (lsc_write_result), with the person as "Player"
    pub const RESULT: &str = r#"{"id":"c-test-match1-0","kind":"match","map":"de_dust2","date":"2026-12-08 21:40","ts":1,"maxrounds":30,"rounds":29,"overtime":0,"human":0,"score":[16,13],"winner":0,"teams":[{"name":"Basement Heroes","players":[{"name":"Leek","bot":1,"k":21,"d":19,"hs":9,"dmg":2380,"ok":5,"od":6,"clutch":0,"k3":2,"k4":0,"k5":0,"plant":3,"defuse":0,"tk":0,"rounds":29},{"name":"Player","bot":0,"k":24,"d":17,"hs":11,"dmg":2710,"ok":4,"od":2,"clutch":1,"k3":1,"k4":1,"k5":0,"plant":1,"defuse":2,"tk":0,"rounds":29}]},{"name":"Night Shift","players":[{"name":"lawnchair","bot":1,"k":27,"d":18,"hs":14,"dmg":2900,"ok":7,"od":3,"clutch":2,"k3":3,"k4":0,"k5":0,"plant":0,"defuse":1,"tk":0,"rounds":29}]}],"log":[{"w":1,"side":"T","why":"elim","clutch":"","vs":0},{"w":0,"side":"CT","why":"defuse","clutch":"Player","vs":2}],"complete":1}"#;

    #[test]
    fn reads_the_result() {
        let c = career();
        let n = c.night("match1").unwrap();
        let r = parse_result(RESULT, "c-test-match1-0", &c, n).unwrap();
        assert_eq!(r.score, [16, 13]);
        assert_eq!(r.rounds, 29);
        assert_eq!(r.teams[0].iter().map(|l| (l.id.as_str(), l.k)).collect::<Vec<_>>(), [("you", 24), ("leek", 21)], "best first, the person is you");
        assert_eq!(r.teams[1][0].id, "lawnchair");
        assert_eq!((r.log[1].w, r.log[1].why.as_str(), r.log[1].clutch.as_str(), r.log[1].vs), (0, "defuse", "Player", 2));
        // another start's result, an unfinished one, or junk: none
        assert!(parse_result(RESULT, "c-test-match1-1", &c, n).is_none());
        assert!(parse_result(&RESULT.replace("\"complete\":1", "\"complete\":0"), "c-test-match1-0", &c, n).is_none());
        assert!(parse_result("{", "c-test-match1-0", &c, n).is_none());
        assert!(parse_live(r#"{"id":"x","round":3}"#, "x").is_some());
        assert!(parse_live(r#"{"id":"y","round":3}"#, "x").is_none());
    }
}
