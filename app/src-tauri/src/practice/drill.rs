//! Drills: one format for every practice drill, the built-in modes and the ones people build
//! (BUILD-SPEC.md section 2). A drill is JSON (`<app>/practice/drills/<id>.lsdrill`, also the
//! shared file); before a game starts the app writes it out as the plain lines gm_practice reads
//! (`addons/amxmodx/data/gamemodes/practice/drill.ini`).
//!
//! Spots and spawns reuse Game Mode Studio's map markers under the hood: a drill's own spots are
//! written into drill.ini, and a map built with the editor's Practice kit carries `ls_marker
//! kind=prac_bot / prac_spawn / prac_targetwall / prac_plant` that gm_practice reads through
//! gm_components when a drill brings none.

use rust_embed::RustEmbed;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub const SCHEMA: &str = "loner-strike/drill";
pub const KINDS: &[&str] = &["grenades", "aim", "targets", "dm", "prefire", "retake", "execute", "custom"];
pub const TOOLS: &[&str] = &["rethrow", "back", "lineups", "preview", "trail", "flashcheck", "noclip", "god", "clear", "save", "show"];
pub const MAX_SPOTS: usize = 64;
pub const MAX_SPAWNS: usize = 32;

/// The drills that ship (built-in modes and per-map routes, retakes and executes)
#[derive(RustEmbed)]
#[folder = "src/practice/builtin/"]
struct Builtin;

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Loadout {
    pub primary: String,
    pub secondary: String,
    pub flash: u8,
    pub he: u8,
    pub smoke: u8,
    pub armor: u8,
    pub helmet: bool,
    pub money: u32,
    pub infammo: bool,
    pub infnades: bool,
    pub knife: bool,
}

/// A missing key is its Default below: `bots` and `fight` are -1 ("the drill's own count", "the
/// spot's own"), never 0, which would mean no bots and bots that never shoot.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Rules {
    /// seconds (0 none)
    pub timer: u32,
    /// none | kills | time | headshots | landed | reaction | rounds | habits
    pub score: String,
    pub goal: u32,
    /// key | death | clear | timer
    pub reset: String,
    /// all | one | random
    pub order: String,
    /// random: how many of the spots each run (0 all)
    pub pick: u32,
    /// seconds before a bot is back (aim)
    pub respawn: f32,
    pub rounds: u32,
    pub hs_only: bool,
    pub bot_armor: u8,
    pub bot_helmet: bool,
    pub bot_weapon: String,
    /// 0..1 (bot_difficulty 0..3)
    pub bot_skill: f32,
    pub react_ms: u32,
    /// retakes: swap sides every N rounds (0 never)
    pub swap: u32,
    pub pistol_every: u32,
    /// -1: the drill's own count
    pub bots: i32,
    /// "t" or "ct"
    pub humans: String,
    /// warmup: seconds on targets, then seconds of deathmatch
    pub phase_aim: u32,
    pub phase_dm: u32,
    pub skip_after: u32,
    /// retakes: people + bots on each side
    pub ct: u32,
    pub t: u32,
    pub dmg_bots: u32,
    pub dmg_you: u32,
    pub refill: bool,
    pub challenge: u32,
    /// aim: every bot's move style (hold, strafe, rush, peek; "" the spot's own)
    #[serde(rename = "move")]
    pub moves: String,
    pub speed: u32,
    /// -1 the spot's own, 0 never shoot, 1 shoot back
    pub fight: i32,
    pub noreload: bool,
    /// aim maps: only one row of the map's bots
    pub row: String,
    /// executes: a dry run (the other side stands still, as Career's dry run)
    pub dryrun: bool,
}

impl Default for Rules {
    fn default() -> Self {
        Rules {
            timer: 0,
            score: String::new(),
            goal: 0,
            reset: String::new(),
            order: String::new(),
            pick: 0,
            respawn: 0.0,
            rounds: 0,
            hs_only: false,
            bot_armor: 0,
            bot_helmet: false,
            bot_weapon: String::new(),
            bot_skill: 0.0,
            react_ms: 0,
            swap: 0,
            pistol_every: 0,
            bots: -1,
            humans: String::new(),
            phase_aim: 0,
            phase_dm: 0,
            skip_after: 0,
            ct: 0,
            t: 0,
            dmg_bots: 0,
            dmg_you: 0,
            refill: false,
            challenge: 0,
            moves: String::new(),
            speed: 0,
            fight: -1,
            noreload: false,
            row: String::new(),
            dryrun: false,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Bot {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub yaw: f32,
    pub pitch: f32,
    /// stand | duck
    pub stance: String,
    /// hold | strafe | rush | peek
    #[serde(rename = "move")]
    pub moves: String,
    pub fight: bool,
    pub react_ms: u32,
    /// t | ct
    pub team: String,
    pub weapon: String,
    pub order: u32,
    pub name: String,
    /// retakes: a / b
    pub site: String,
    pub width: u32,
    /// -1 the drill's
    pub armor: i32,
    pub helmet: i32,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Spawn {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub yaw: f32,
    pub team: String,
    pub site: String,
    pub level: u32,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Plant {
    pub site: String,
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct PlanPick {
    pub name: String,
    /// t | ct
    pub side: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Drill {
    pub schema: String,
    pub version: u32,
    pub id: String,
    pub name: String,
    pub description: String,
    pub kind: String,
    /// a map name, or "*" for any map
    pub map: String,
    pub author: String,
    /// shipped with the app (read-only)
    pub builtin: bool,
    /// where its data came from: "era" (2008-09 demos), "book", "mine", "community"
    pub source: String,
    /// its permanent id once it's published (a UUID; Community's updates match by it), "" before
    #[serde(skip_serializing_if = "String::is_empty")]
    pub uid: String,
    pub tools: Vec<String>,
    pub loadout: Loadout,
    pub rules: Rules,
    pub bots: Vec<Bot>,
    pub spawns: Vec<Spawn>,
    pub plants: Vec<Plant>,
    /// retakes: "a", "b" or "" (random)
    pub site: String,
    pub plan: PlanPick,
    /// grenades: lineup ids to cycle ([] = all for the map)
    pub lineups: Vec<u32>,
}

/// Drills installed from Community are `cm-<key>` (`cm-mod-123`); the builder never makes one
pub const COMMUNITY_PREFIX: &str = "cm-";

/// The Community key (`mod-123`) of a drill installed from Community, by its id
pub fn community_key(id: &str) -> Option<&str> {
    id.strip_prefix(COMMUNITY_PREFIX).filter(|k| crate::tools::communitylib::parse_key(k).is_some())
}

pub fn drills_dir() -> PathBuf {
    crate::sys::app_dir().join("practice").join("drills")
}

/// A drill id: letters, digits, _ and -, at most 48
pub fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 48 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

pub fn valid_map(m: &str) -> bool {
    m == "*" || (!m.is_empty() && m.len() <= 31 && m.chars().all(|c| c.is_ascii_alphanumeric() || "_.-".contains(c)))
}

fn word(s: &str) -> String {
    // drill.ini values: no spaces, quotes or line breaks in single words
    s.chars().filter(|c| c.is_ascii_alphanumeric() || "_-.".contains(*c)).take(32).collect()
}

fn text(s: &str, max: usize) -> String {
    s.chars().filter(|c| !c.is_control() && *c != '"').take(max).collect()
}

impl Drill {
    /// Checks a drill and trims it to what the game can hold; Err says what's wrong.
    pub fn check(&mut self) -> Result<(), String> {
        if !valid_id(&self.id) {
            return Err(crate::i18n::Msg::new("practice.badId", "A drill's id is letters, digits, - and _ (48 at most).").en());
        }
        if !KINDS.contains(&self.kind.as_str()) {
            return Err(crate::i18n::Msg::new("practice.badKind", "That isn't a kind of drill.").en());
        }
        if self.map.is_empty() {
            self.map = "*".into();
        }
        if !valid_map(&self.map) {
            return Err(crate::i18n::Msg::new("practice.badMap", "That isn't a map name.").en());
        }
        self.name = text(&self.name, 60);
        if self.name.trim().is_empty() {
            return Err(crate::i18n::Msg::new("practice.noName", "Give the drill a name.").en());
        }
        self.description = text(&self.description, 200);
        self.author = text(&self.author, 40);
        if self.bots.len() > MAX_SPOTS {
            return Err(crate::i18n::Msg::new("practice.tooManyBots", "A drill holds {{n}} bot spots at most.").arg("n", MAX_SPOTS).en());
        }
        if self.spawns.len() > MAX_SPAWNS {
            return Err(crate::i18n::Msg::new("practice.tooManySpawns", "A drill holds {{n}} spawns at most.").arg("n", MAX_SPAWNS).en());
        }
        let ok = |v: f32| v.is_finite() && v.abs() <= 16384.0;
        if !self.bots.iter().all(|b| ok(b.x) && ok(b.y) && ok(b.z)) || !self.spawns.iter().all(|s| ok(s.x) && ok(s.y) && ok(s.z)) || !self.plants.iter().all(|p| ok(p.x) && ok(p.y) && ok(p.z)) {
            return Err(crate::i18n::Msg::new("practice.badSpot", "A spot is outside the map.").en());
        }
        if self.map == "*" && (!self.bots.is_empty() || !self.spawns.is_empty() || !self.plants.is_empty()) {
            return Err(crate::i18n::Msg::new("practice.spotsNeedMap", "Spots belong to one map: pick the map first.").en());
        }
        self.tools.retain(|t| TOOLS.contains(&t.as_str()));
        self.lineups.truncate(160);
        self.uid = self.uid.trim().to_ascii_lowercase();
        if !crate::tools::community::valid_uid(&self.uid) {
            self.uid.clear();
        }
        self.schema = SCHEMA.into();
        self.version = 1;
        Ok(())
    }

    /// The lines gm_practice reads (BUILD-SPEC.md section 2); `lineups` are the library's lines for
    /// the map (id kind how r src n name tip).
    pub fn to_ini(&self, lineups: &[super::lineups::Lineup]) -> String {
        let mut o = String::from("; written by Loner-Strike's Practice page: the drill to run (gm_practice reads it at map start and on prac_do drill)\n");
        o += "drill 1\n";
        o += &format!("id {}\n", word(&self.id));
        o += &format!("name \"{}\"\n", text(&self.name, 60));
        o += &format!("kind {}\n", word(&self.kind));
        o += &format!("map {}\n", if self.map == "*" { "*".to_string() } else { word(&self.map) });
        let tools: Vec<&str> = if self.tools.is_empty() { default_tools(&self.kind).to_vec() } else { self.tools.iter().map(|s| s.as_str()).collect() };
        o += &format!("tools {}\n", tools.join(" "));
        let l = &self.loadout;
        o += &format!(
            "loadout primary={} secondary={} flash={} he={} smoke={} armor={} helmet={} money={} infammo={} infnades={} knife={}\n",
            word(&l.primary), word(&l.secondary), l.flash.min(2), l.he.min(1), l.smoke.min(1), l.armor.min(100), l.helmet as u8, l.money.min(16000), l.infammo as u8, l.infnades as u8, l.knife as u8
        );
        let r = &self.rules;
        o += &format!(
            "rules timer={} score={} goal={} reset={} order={} pick={} respawn={:.2} rounds={} hs_only={} bot_armor={} bot_helmet={} bot_weapon={} bot_skill={:.2} react_ms={} swap={} pistol_every={} bots={} humans={} phase_aim={} phase_dm={} skip_after={} ct={} t={} dmg_bots={} dmg_you={} refill={} challenge={} speed={} fight={} noreload={} dryrun={}{}{}\n",
            r.timer, or(&word(&r.score), "none"), r.goal, or(&word(&r.reset), "key"), or(&word(&r.order), "all"), r.pick, r.respawn.clamp(0.0, 30.0), r.rounds,
            r.hs_only as u8, r.bot_armor.min(100), r.bot_helmet as u8, word(&r.bot_weapon), r.bot_skill.clamp(0.0, 1.0), r.react_ms.min(3000), r.swap, r.pistol_every, r.bots,
            or(&word(&r.humans), "t"), r.phase_aim, r.phase_dm, if r.skip_after == 0 { 3 } else { r.skip_after }, r.ct.clamp(1, 5).max(1), r.t.clamp(1, 5).max(1),
            if r.dmg_bots == 0 { 100 } else { r.dmg_bots }, if r.dmg_you == 0 { 100 } else { r.dmg_you }, r.refill as u8, r.challenge, if r.speed == 0 { 180 } else { r.speed }, r.fight, r.noreload as u8, r.dryrun as u8,
            if r.moves.is_empty() { String::new() } else { format!(" move={}", word(&r.moves)) },
            if r.row.is_empty() { String::new() } else { format!(" row={}", word(&r.row)) },
        );
        if !self.site.is_empty() {
            o += &format!("site {}\n", word(&self.site));
        }
        if !self.plan.name.is_empty() {
            o += &format!("plan {} {}\n", word(&self.plan.name), or(&word(&self.plan.side), "t"));
        }
        for p in &self.plants {
            o += &format!("plant {} {:.1} {:.1} {:.1}\n", or(&word(&p.site), "a"), p.x, p.y, p.z);
        }
        for s in &self.spawns {
            o += &format!("spawn {:.1} {:.1} {:.1} {:.1} team={}{}{}\n", s.x, s.y, s.z, s.yaw, or(&word(&s.team), "any"),
                if s.site.is_empty() { String::new() } else { format!(" site={}", word(&s.site)) },
                if s.level == 0 { String::new() } else { format!(" level={}", s.level) });
        }
        for (i, b) in self.bots.iter().enumerate() {
            o += &format!(
                "bot {:.1} {:.1} {:.1} {:.1} {:.1} stance={} move={} fight={} react_ms={} team={} order={} width={}{}{}{}{}{}\n",
                b.x, b.y, b.z, b.yaw, b.pitch.clamp(-89.0, 89.0), or(&word(&b.stance), "stand"), or(&word(&b.moves), "hold"), b.fight as u8, b.react_ms.min(3000),
                or(&word(&b.team), "ct"), if b.order == 0 { i as u32 + 1 } else { b.order }, if b.width == 0 { 96 } else { b.width.min(512) },
                if b.weapon.is_empty() { String::new() } else { format!(" weapon={}", word(&b.weapon)) },
                if b.site.is_empty() { String::new() } else { format!(" site={}", word(&b.site)) },
                if b.armor < 0 { String::new() } else { format!(" armor={}", b.armor.min(100)) },
                if b.helmet < 0 { String::new() } else { format!(" helmet={}", b.helmet.min(1)) },
                if b.name.is_empty() { String::new() } else { format!(" name=\"{}\"", text(&b.name, 30)) },
            );
        }
        let want: Vec<&super::lineups::Lineup> = if self.lineups.is_empty() { lineups.iter().collect() } else { lineups.iter().filter(|l| self.lineups.contains(&l.id)).collect() };
        if self.kind == "grenades" {
            // the breakables the map's lineups need broken (gm_practice breaks them at drill start,
            // every round start and after a reset), whichever lineups this drill cycles
            for b in super::lineups::break_targets(lineups).iter().filter(|b| super::lineups::valid_break(b)).take(16) {
                o += &format!("break {b}\n");
            }
            // doors, per lineup, for the lineups it cycles: gm_practice opens or shuts them as you
            // go to that lineup (nuke's lobby door is open for some, shut for others)
            for line in super::lineups::door_lines(&want[..want.len().min(160)]).into_iter().take(64) {
                o += &line;
                o.push('\n');
            }
        }
        for l in want.iter().take(160) {
            o += &format!(
                "lineup {} {} {} r={} src={} n={} tip=\"{}\" name=\"{}\"\n",
                l.id, word(&l.kind), or(&word(&l.how), "stand"), l.r, word(&l.source), l.n, text(&l.tip, 70), text(&l.name, 46)
            );
        }
        o
    }
}

fn or(s: &str, d: &str) -> String {
    if s.is_empty() { d.to_string() } else { s.to_string() }
}

pub fn default_tools(kind: &str) -> &'static [&'static str] {
    match kind {
        "grenades" | "custom" => &["rethrow", "back", "lineups", "preview", "trail", "noclip", "god", "clear", "save", "show"],
        "retake" | "execute" => &["trail", "clear"],
        _ => &["noclip", "god"],
    }
}

/// Every built-in drill (they can't be changed; "copy" makes one of your own)
pub fn builtins() -> Vec<Drill> {
    let mut v: Vec<Drill> = Builtin::iter()
        .filter(|f| f.ends_with(".json"))
        .filter_map(|f| Builtin::get(&f).and_then(|d| serde_json::from_slice::<Drill>(&d.data).ok()))
        .map(|mut d| {
            d.builtin = true;
            d
        })
        .collect();
    v.sort_by(|a, b| order_of(&a.kind).cmp(&order_of(&b.kind)).then(a.map.cmp(&b.map)).then(a.name.cmp(&b.name)));
    v
}

fn order_of(kind: &str) -> usize {
    KINDS.iter().position(|k| *k == kind).unwrap_or(99)
}

/// Yours (made in the builder, copied, or installed from Community)
pub fn yours() -> Vec<Drill> {
    let mut v = vec![];
    if let Ok(rd) = std::fs::read_dir(drills_dir()) {
        for e in rd.flatten() {
            let p = e.path();
            if p.extension().and_then(|x| x.to_str()) != Some("lsdrill") {
                continue;
            }
            if let Some(mut d) = std::fs::read(&p).ok().and_then(|b| serde_json::from_slice::<Drill>(&b).ok()) {
                d.builtin = false;
                if d.check().is_ok() && p.file_stem().and_then(|s| s.to_str()) == Some(d.id.as_str()) {
                    v.push(d);
                }
            }
        }
    }
    v.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    v
}

/// The name of the person's own drill saved under `id`, when there is one (saving a drill with
/// that id replaces it: what agents are asked about, R-039). A file there that can't be read as a
/// drill still counts, by its id.
pub fn yours_named(id: &str) -> Option<String> {
    if !valid_id(id) || std::fs::symlink_metadata(drills_dir().join(format!("{id}.lsdrill"))).is_err() {
        return None;
    }
    Some(yours().into_iter().find(|d| d.id == id).map(|d| d.name).unwrap_or_else(|| id.to_string()))
}

pub fn all() -> Vec<Drill> {
    let mut v = builtins();
    v.extend(yours());
    v
}

pub fn find(id: &str) -> Option<Drill> {
    all().into_iter().find(|d| d.id == id)
}

/// Saves one of yours (the builder, routes, agents): never over a drill from Community
pub fn save(d: Drill) -> Result<Drill, String> {
    if d.id.starts_with(COMMUNITY_PREFIX) {
        return Err(crate::i18n::Msg::new("practice.communityId", "Drills from Community keep their own id: save yours under another one.").en());
    }
    write(d)
}

/// Saves a drill installed from Community (tools/drillkind.rs) under its `cm-<key>` id
pub fn save_shared(d: Drill) -> Result<Drill, String> {
    if community_key(&d.id).is_none() {
        return Err(crate::i18n::Msg::new("practice.badId", "A drill's id is letters, digits, - and _ (48 at most).").en());
    }
    write(d)
}

fn write(mut d: Drill) -> Result<Drill, String> {
    d.builtin = false;
    d.check()?;
    if builtins().iter().any(|b| b.id == d.id) {
        return Err(crate::i18n::Msg::new("practice.builtinId", "That id belongs to a built-in drill: pick another.").en());
    }
    let dir = drills_dir();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let bytes = serde_json::to_vec_pretty(&d).map_err(|e| e.to_string())?;
    crate::sys::write_atomic(&dir.join(format!("{}.lsdrill", d.id)), &bytes).map_err(|e| e.to_string())?;
    Ok(d)
}

pub fn delete(id: &str) -> Result<(), String> {
    if !valid_id(id) || builtins().iter().any(|b| b.id == id) {
        return Err(crate::i18n::Msg::new("practice.cantDelete", "Built-in drills can't be deleted.").en());
    }
    let p = drills_dir().join(format!("{id}.lsdrill"));
    if !p.is_file() {
        return Err(crate::i18n::Msg::new("practice.noDrill", "There's no drill with that id.").en());
    }
    std::fs::remove_file(p).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_drill_without_bots_or_fight_keeps_its_own() {
        let d: Drill = serde_json::from_str(r#"{"id":"x","name":"x","kind":"retake","map":"de_dust2","rules":{"timer":0}}"#).unwrap();
        assert_eq!((d.rules.bots, d.rules.fight), (-1, -1));
        assert_eq!((Rules::default().bots, Rules::default().fight), (-1, -1));
        let d: Drill = serde_json::from_str(r#"{"id":"x","name":"x","kind":"retake","map":"de_dust2"}"#).unwrap();
        assert_eq!((d.rules.bots, d.rules.fight), (-1, -1));
    }

    #[test]
    fn builtins_are_valid_and_unique() {
        let b = builtins();
        assert!(b.iter().any(|d| d.kind == "grenades" && d.map == "*"), "a grenades drill for any map ships");
        assert!(b.iter().any(|d| d.kind == "aim" && d.map == "*"), "an aim drill for any map ships");
        let mut ids: Vec<&str> = b.iter().map(|d| d.id.as_str()).collect();
        ids.sort();
        let n = ids.len();
        ids.dedup();
        assert_eq!(n, ids.len(), "built-in ids are unique");
        for d in b {
            let mut c = d.clone();
            c.check().unwrap_or_else(|e| panic!("{}: {e}", d.id));
        }
    }

    #[test]
    fn ini_has_what_gm_practice_reads() {
        let mut d = Drill { id: "t1".into(), name: "Long A \"x\"".into(), kind: "prefire".into(), map: "de_dust2".into(), ..Default::default() };
        d.bots.push(Bot { x: 1.0, y: 2.0, z: 3.0, yaw: 90.0, stance: "duck".into(), name: "pit".into(), ..Default::default() });
        d.spawns.push(Spawn { x: 5.0, y: 6.0, z: 7.0, team: "t".into(), ..Default::default() });
        d.check().unwrap();
        let ini = d.to_ini(&[]);
        assert!(ini.contains("kind prefire\n"));
        assert!(ini.contains("name \"Long A x\"\n"), "quotes can't break a line: {ini}");
        assert!(ini.contains("bot 1.0 2.0 3.0 90.0 0.0 stance=duck move=hold fight=0"));
        assert!(ini.contains(" name=\"pit\"\n"));
        assert!(ini.contains("spawn 5.0 6.0 7.0 0.0 team=t\n"));
    }

    #[test]
    fn grenades_ini_breaks_what_the_lineups_need() {
        let lu = |id: u32, breaks: &[&str]| super::super::lineups::Lineup { id, kind: "smoke".into(), how: "run".into(), breaks: breaks.iter().map(|s| s.to_string()).collect(), ..Default::default() };
        let lineups = [lu(5001, &["*12"]), lu(5002, &[]), lu(5003, &["*12", "apt_window"])];
        let mut d = Drill { id: "g".into(), name: "g".into(), kind: "grenades".into(), map: "de_nuke".into(), lineups: vec![5002], ..Default::default() };
        d.check().unwrap();
        let ini = d.to_ini(&lineups);
        assert_eq!(ini.matches("\nbreak ").count(), 2, "{ini}");
        assert!(ini.contains("\nbreak *12\nbreak apt_window\n"), "{ini}");
        d.kind = "prefire".into();
        assert!(!d.to_ini(&lineups).contains("\nbreak "), "only grenades drills break things");
        assert!(!Drill { kind: "grenades".into(), ..d.clone() }.to_ini(&[lu(1, &[])]).contains("\nbreak "));
    }

    #[test]
    fn grenades_ini_sets_doors_per_lineup() {
        use super::super::lineups::{Door, Lineup};
        let door = |what: &str, state: &str, side: &str| Door { what: what.into(), state: state.into(), side: side.into() };
        let lu = |id: u32, doors: Vec<Door>| Lineup { id, kind: "smoke".into(), how: "run".into(), doors, ..Default::default() };
        let lineups = [lu(5000, vec![door("*60", "open", "t")]), lu(5001, vec![door("*60", "open", "ct")]), lu(5002, vec![door("*60", "shut", "")]), lu(5003, vec![])];
        let mut d = Drill { id: "g".into(), name: "g".into(), kind: "grenades".into(), map: "de_nuke".into(), ..Default::default() };
        d.check().unwrap();
        // every lineup cycled: a line each for the ones with a door, no global open
        let ini = d.to_ini(&lineups);
        assert!(ini.contains("\ndoor 5000 open *60 t\ndoor 5001 open *60 ct\ndoor 5002 shut *60\n"), "{ini}");
        assert_eq!(ini.matches("\ndoor ").count(), 3, "{ini}");
        assert!(!ini.contains("\nopen "), "no global open lines: {ini}");
        // only the lineups the drill cycles
        d.lineups = vec![5001, 5003];
        let ini = d.to_ini(&lineups);
        assert_eq!(ini.matches("\ndoor ").count(), 1, "{ini}");
        assert!(ini.contains("\ndoor 5001 open *60 ct\n") && !ini.contains("door 5000") && !ini.contains("door 5002"), "{ini}");
        // not a grenades drill: no doors
        d.kind = "prefire".into();
        assert!(!d.to_ini(&lineups).contains("\ndoor "));
    }

    #[test]
    fn spots_need_a_map_and_ids_are_plain() {
        let mut d = Drill { id: "x y".into(), name: "a".into(), kind: "aim".into(), ..Default::default() };
        assert!(d.check().is_err());
        d.id = "ok".into();
        d.bots.push(Bot::default());
        assert!(d.check().is_err(), "spots on map * are refused");
        d.map = "de_dust2".into();
        assert!(d.check().is_ok());
        d.bots[0].x = f32::NAN;
        assert!(d.check().is_err());
    }
}
