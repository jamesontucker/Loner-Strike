//! Career "game feel" (the thirteen in-game moments, v7 mockups; docs/notes/CareerFeel.md is
//! the contract with gm_careerfeel): the settings, what is on for a night, career_feel.ini, and
//! what comes back after the night.
//!
//! - **Settings** (moment 13): every extra follows the Living world preset (events.rs: Focused /
//!   Standard / Full) and has its own switch ("Custom" when one differs). Stored with the Living
//!   world settings: career extra `living.feel` {set: {feature: off|light|on}, mute, quakeLeague}.
//!   A new preset clears the switches (the preset sets every row). Nothing changes mid-match: the
//!   file is written when a night starts.
//! - **Tonight**: `resolve` turns the settings and the night's kind (league, playoff, final, lan,
//!   scrim, cup, tryout, pub) into off / light / on per feature; `write` writes career_feel.ini
//!   (from night::write_files) with the trophy lines, the sprites (art.rs), HLTV numbers
//!   (rep.rs), the coach's contracts (coach notes), milestones (the career's real counts), what
//!   each bot types (lines.rs) and the match report's local link (report.rs).
//! - **After** (moments 1, 9, 12): `after_result` keeps career_feel_result.json with the night,
//!   draws the scrapbook card, picks up the person's F5 screenshots, marks the highlights for
//!   Replay, applies the contracts' rewards once, and lists Hall of Fame candidates.
//! - **No bleed**: `clear` deletes career_feel.ini, career_feel_*.json and the night's sprites:
//!   when the result is taken, and before any start that isn't a Career night (app_api launch).

pub mod art;
pub mod lines;
pub mod report;

use super::save::{Career, Night, Outcome, Player};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Mutex;

pub const INI: &str = "career_feel.ini";
pub const LIVE: &str = "career_feel_live.json";
pub const RESULT: &str = "career_feel_result.json";
pub const PLUGIN: &str = "gm_careerfeel.amxx";
pub const LEVELS: &[&str] = &["off", "light", "on"];
/// What the Full preset adds on top of "on" (career_feel.ini says "full" for these): the clutch
/// tension tick, LAN trophy fireworks and confetti, full banter in the leave lines, small
/// milestone marks
pub const FULL_EXTRAS: &[&str] = &["clutch", "trophy", "leave", "milestones"];

/// A row of the settings: its id, its value under Focused / Standard / Full, whether it has a
/// "light" step, whether career_feel.ini carries it (the rest are the app's own, after the night)
pub struct Feat {
    pub id: &'static str,
    pub preset: [&'static str; 3],
    pub light: bool,
    pub ini: bool,
}

const fn f(id: &'static str, preset: [&'static str; 3], light: bool, ini: bool) -> Feat {
    Feat { id, preset, light, ini }
}

/// The table of the mockup (v7 build.py FEAT), in its order
pub const FEATS: &[Feat] = &[
    f("matchinfo", ["on", "on", "on"], false, true),
    f("report", ["light", "on", "on"], true, true),
    f("highlights", ["on", "on", "on"], false, false),
    f("milestones", ["light", "on", "on"], true, true),
    f("trophy", ["light", "on", "on"], true, true),
    f("ritual", ["off", "on", "on"], false, true),
    f("leave", ["light", "on", "on"], true, true),
    f("clutch", ["light", "on", "on"], true, true),
    f("contracts", ["off", "light", "on"], true, true),
    f("hltv", ["off", "light", "on"], true, true),
    f("share", ["off", "on", "on"], false, false),
    f("lan", ["off", "light", "on"], true, true),
    f("quake", ["off", "light", "light"], true, true),
    f("salty", ["off", "light", "on"], true, true),
];

/// A feature's key in career_feel.ini: its id, but "goodbye" for the bots leaving (`leave=` is
/// each bot's goodbye line)
pub fn ini_key(id: &str) -> &str {
    if id == "leave" {
        "goodbye"
    } else {
        id
    }
}

pub fn feat(id: &str) -> Option<&'static Feat> {
    FEATS.iter().find(|f| f.id == id)
}

fn st(c: &Career) -> Value {
    c.extra.get("living").and_then(|l| l.get("feel")).cloned().unwrap_or_else(|| json!({}))
}

fn st_mut(c: &mut Career) -> &mut Value {
    let l = c.extra.entry("living").or_insert_with(|| json!({}));
    if !l.is_object() {
        *l = json!({});
    }
    let v = l.as_object_mut().unwrap().entry("feel").or_insert_with(|| json!({}));
    if !v.is_object() {
        *v = json!({});
    }
    v
}

fn preset_idx(c: &Career) -> usize {
    match super::events::preset(c) {
        "focused" => 0,
        "full" => 2,
        _ => 1,
    }
}

/// A feature's level for this career: its own switch, else the preset's
pub fn level(c: &Career, id: &str) -> &'static str {
    let Some(ft) = feat(id) else { return "off" };
    // (match information is always on)
    if id == "matchinfo" {
        return "on";
    }
    let base = ft.preset[preset_idx(c)];
    match st(c)["set"].get(id).and_then(|v| v.as_str()) {
        Some(v) => LEVELS.iter().copied().find(|l| *l == v).unwrap_or(base),
        None => base,
    }
}

/// Whether a switch differs from the preset ("Custom")
pub fn custom(c: &Career) -> bool {
    FEATS.iter().any(|ft| level(c, ft.id) != ft.preset[preset_idx(c)]) || quake_league(c)
}

pub fn mute(c: &Career) -> bool {
    st(c)["mute"].as_bool().unwrap_or(false)
}

/// Quake sounds in league matches (scrims follow it): off unless turned on
pub fn quake_league(c: &Career) -> bool {
    st(c)["quakeLeague"].as_bool().unwrap_or(false)
}

/// The settings route: `set` {feature: off|light|on|null (back to the preset)}, `mute`,
/// `quakeLeague`. Unknown features and match information (always on) are refused.
pub fn set(c: &mut Career, req: &Value) -> Result<(), String> {
    let bad = || crate::i18n::Msg::new("career.feel.bad", "That isn't one of the game feel settings.").en();
    let mut changes: Vec<(String, Option<&'static str>)> = Vec::new();
    if let Some(m) = req.get("set").and_then(|v| v.as_object()) {
        for (k, v) in m {
            let ft = feat(k).filter(|f| f.id != "matchinfo").ok_or_else(bad)?;
            let lv = match v.as_str() {
                None if v.is_null() => None,
                Some(s) => Some(LEVELS.iter().copied().find(|l| *l == s).ok_or_else(bad)?),
                None => return Err(bad()),
            };
            // (a feature without a light step: light is on)
            let lv = lv.map(|l| if l == "light" && !ft.light { "on" } else { l });
            changes.push((k.clone(), lv));
        }
    }
    let p = preset_idx(c);
    let s = st_mut(c);
    if !s["set"].is_object() {
        s["set"] = json!({});
    }
    for (k, lv) in changes {
        let base = feat(&k).map(|f| f.preset[p]).unwrap_or("off");
        match lv {
            Some(l) if l != base => s["set"][&k] = json!(l),
            _ => {
                s["set"].as_object_mut().unwrap().remove(&k);
            }
        }
    }
    if let Some(m) = req.get("mute").and_then(|v| v.as_bool()) {
        s["mute"] = json!(m);
    }
    if let Some(q) = req.get("quakeLeague").and_then(|v| v.as_bool()) {
        s["quakeLeague"] = json!(q);
    }
    Ok(())
}

/// A new Living world preset sets every row: the switches go (mute stays, it's not a row)
pub fn preset_changed(c: &mut Career) {
    let s = st_mut(c);
    s["set"] = json!({});
    s["quakeLeague"] = json!(false);
}

/// The settings for the page: the rows with each preset's value and yours, Custom, mute, Quake
pub fn view(c: &Career, quake: Option<&Value>) -> Value {
    let rows: Vec<Value> = FEATS.iter().map(|ft| json!({"id": ft.id, "presets": ft.preset, "light": ft.light, "value": level(c, ft.id), "locked": ft.id == "matchinfo", "own": st(c)["set"].get(ft.id).is_some()})).collect();
    json!({"preset": super::events::preset(c), "custom": custom(c), "rows": rows, "mute": mute(c), "quakeLeague": quake_league(c), "quake": quake.cloned().unwrap_or(Value::Null), "hof": hof_prompts(c)})
}

// ---- a night ------------------------------------------------------------------------------------

/// The night as the plugin knows it: league, playoff, final, lan, scrim, cup, tryout, pub
pub fn night_kind(n: &Night) -> &'static str {
    match n.kind.as_str() {
        "match" => match n.id.as_str() {
            "semi" => "playoff",
            "final" => "final",
            _ => "league",
        },
        "lan" => "lan",
        "cup" => "cup",
        "tryout" => "tryout",
        "pub" | "pickup" => "pub",
        _ => "scrim",
    }
}

/// A final: the league's, the World Cyber Gathering's (its final series) or a cup's last round
pub fn is_final(n: &Night) -> bool {
    match n.kind.as_str() {
        "match" => n.id == "final",
        "lan" => n.id.starts_with("lan_final"),
        "cup" => n.extra.get("round").and_then(|v| v.as_u64()).unwrap_or(1) >= 3,
        _ => n.extra.get("final").and_then(|v| v.as_bool()).unwrap_or(false),
    }
}

/// A big match: a derby or grudge match, playoffs, a final, the LAN
pub fn big(c: &Career, n: &Night) -> bool {
    is_final(n) || matches!(night_kind(n), "playoff" | "final" | "lan") || !super::rivalry::label(c, &n.vs).is_empty()
}

/// Each feature tonight: off, light or on. `quake_ready`: the Quake sounds add-on is set up.
pub fn resolve(c: &Career, n: &Night, quake_ready: bool) -> BTreeMap<&'static str, &'static str> {
    let kind = night_kind(n);
    let official = !matches!(kind, "scrim" | "tryout" | "pub");
    let mut out = BTreeMap::new();
    for ft in FEATS {
        let v = level(c, ft.id);
        let own = st(c)["set"].get(ft.id).is_some();
        let r = match ft.id {
            "matchinfo" => "on",
            // (Standard: league matches and finals; Full or your own switch: every match)
            "ritual" if v != "off" && !official && preset_idx(c) < 2 && !own => "off",
            "trophy" if !is_final(n) => "off",
            "hltv" if !matches!(n.kind.as_str(), "match" | "cup" | "lan") => "off",
            "contracts" if kind == "tryout" => "off",
            "lan" if kind != "lan" => "off",
            "quake" => {
                if !quake_ready {
                    "off"
                } else if kind == "pub" {
                    if v == "off" { "off" } else { "on" }
                } else if quake_league(c) {
                    "on"
                } else {
                    "off"
                }
            }
            _ => v,
        };
        // (Full's extras: only from the preset, not from a switch of yours set to on)
        let r = if r == "on" && preset_idx(c) == 2 && !own && FULL_EXTRAS.contains(&ft.id) { "full" } else { r };
        out.insert(ft.id, r);
    }
    out
}

/// Whether gm_careerfeel has anything to do tonight (match information is gm_scrim's)
pub fn wants_plugin(res: &BTreeMap<&'static str, &'static str>) -> bool {
    FEATS.iter().any(|ft| ft.ini && ft.id != "matchinfo" && res.get(ft.id).is_some_and(|v| *v != "off"))
}

// ---- contracts ----------------------------------------------------------------------------------

/// The kinds the plugin can see for sure (docs/notes/CareerFeel.md)
pub const CONTRACT_KINDS: &[&str] = &["opening", "pistol", "trade", "flashkill", "plant", "defuse", "clutch", "hs", "multi", "siteheld"];

/// A goal for tonight, with the coach's reason (for the overlay and the phone) and its reward
#[derive(Clone, Debug, PartialEq)]
pub struct Contract {
    pub kind: &'static str,
    pub target: u32,
    /// a player's id ("" anyone; "A"/"B" for siteheld)
    pub who: String,
    /// the name in the game (career_feel.ini)
    pub who_name: String,
    pub text: String,
    pub done: String,
    /// "morale" (the player, or your five), "trust" (your caller), "site" (a line on your site)
    pub reward: &'static str,
    pub reward_text: String,
    /// the coach's note it comes from (its key) and why, in words
    pub from: String,
    pub why: String,
    /// the night whose notes set it ("" for the standing goals): the result page says "set after
    /// the scrim vs …", as `why` is about that night, not tonight
    pub after: String,
    /// text, done, rewardText and why as messages ({"key", "args"} each), so the panel shows them
    /// translated (the plan's "i18n"; the game's file keeps the English)
    pub words: Value,
}

/// A message's key and values, for the panel ({"key", "args"})
fn words_of(m: &crate::i18n::Msg) -> Value {
    let j = m.error_json();
    json!({"key": j["error_key"], "args": j["error_args"]})
}

/// Your clan's last played night with coach notes (the recording that explains losses)
fn last_notes<'a>(c: &'a Career, before: &Night) -> Option<&'a Night> {
    c.nights.iter().filter(|x| x.id != before.id && x.state == "done").filter(|x| x.result.as_ref().is_some_and(|o| !o.coach.is_empty())).last()
}

/// "1 trade", "3 trades" (C-025: "Done: 1 trades")
#[allow(dead_code)]
fn plural(count: u32, one: &str, many: &str) -> String {
    format!("{count} {}", if count == 1 { one } else { many })
}

/// "Kev opens 3 rounds" (a coach's goal, or a co-op friend's)
fn opens_rounds(name: String, t: u32) -> crate::i18n::Msg {
    crate::i18n::Msg::plural("career.feel.goal.opensRounds", "{{name}} opens {{count}} round", "{{name}} opens {{count}} rounds").arg("name", name).count(t)
}

/// "Kev opened 3 rounds"
fn opened_rounds(name: String, t: u32) -> crate::i18n::Msg {
    crate::i18n::Msg::plural("career.feel.goal.openedRounds", "{{name}} opened {{count}} round", "{{name}} opened {{count}} rounds").arg("name", name).count(t)
}

/// One or two goals (0 off, 1 light, 2 on), from the coach's notes of the last night
pub fn contracts(c: &Career, n: &Night, count: usize) -> Vec<Contract> {
    if count == 0 {
        return vec![];
    }
    let rounds = n.maxrounds.max(10);
    let scale = |full: u32| ((full * rounds) / 30).max(1);
    let name_of = |id: &str| c.player(id).map(|p| super::clan::game_name(c, p)).unwrap_or_default();
    let short = |id: &str| c.player(id).map(|p| p.name.clone()).unwrap_or_else(|| id.to_string());
    let mut out: Vec<Contract> = Vec::new();
    let mut push = |k: Contract| {
        if !out.iter().any(|x| x.kind == k.kind) {
            out.push(k);
        }
    };
    let prev = last_notes(c, n);
    let after = prev.map(|p| p.id.clone()).unwrap_or_default();
    use crate::i18n::Msg;
    let mk = |kind: &'static str, target: u32, who: &str, who_name: String, text: Msg, done: Msg, reward: &'static str, reward_text: Msg, from: &str, why: Msg| Contract {
        kind,
        target,
        who: who.into(),
        who_name,
        text: text.en(),
        done: done.en(),
        reward,
        reward_text: reward_text.en(),
        after: if from.is_empty() { String::new() } else { after.clone() },
        from: from.into(),
        why: why.en(),
        words: json!({"text": words_of(&text), "done": words_of(&done), "rewardText": words_of(&reward_text), "why": words_of(&why)}),
    };
    // (the goals' words, the same English as before: "win 3 opening duels", "3 opening duels won")
    let trade_deaths = |t: u32| Msg::plural("career.feel.goal.tradeDeaths", "trade {{count}} death", "trade {{count}} deaths").count(t);
    let trades = |t: u32| Msg::plural("career.feel.goal.trades", "{{count}} trade", "{{count}} trades").count(t);
    let caller_trust = || Msg::new("career.feel.reward.callerTrust", "your caller trusts you more");
    let five_morale = || Msg::new("career.feel.reward.fiveMorale", "your five +morale");
    let player_morale = |name: String| Msg::new("career.feel.reward.playerMorale", "{{name}} +morale").arg("name", name);
    let anchor = || Msg::new("career.feel.reward.anchor", "\"Anchor of the week\" on your clan site");
    let hold_site = |site: &str, t: u32| Msg::plural("career.feel.goal.holdSite", "hold {{site}} {{count}} time", "hold {{site}} {{count}} times").arg("site", site).count(t);
    let site_held = |site: &str, t: u32| Msg::plural("career.feel.goal.siteHeld", "{{site}} held {{count}} time", "{{site}} held {{count}} times").arg("site", site).count(t);
    let both_pistols = || Msg::new("career.feel.goal.bothPistols", "win both pistol rounds");
    let both_pistols_won = || Msg::new("career.feel.goal.bothPistolsWon", "both pistol rounds won");
    if let Some(prev) = prev {
        let o = prev.result.as_ref().unwrap();
        for note in &o.coach {
            let a = &note.args;
            let s = |k: &str| a.get(k).map(|v| v.as_str().map(String::from).unwrap_or_else(|| v.to_string())).unwrap_or_default();
            // (a count from the note, for a plural message)
            let num = |k: &str| a.get(k).and_then(|v| v.as_i64().or_else(|| v.as_str().and_then(|x| x.parse().ok()))).unwrap_or(0);
            match note.key.as_str() {
                "coach.costOpenings" => {
                    let t = scale(8);
                    push(mk("opening", t, "", String::new(), Msg::plural("career.feel.goal.winOpenings", "win {{count}} opening duel", "win {{count}} opening duels").count(t), Msg::plural("career.feel.goal.wonOpenings", "{{count}} opening duel won", "{{count}} opening duels won").count(t), "morale", five_morale(), &note.key, Msg::new("career.feel.why.lostOpenings", "Last time you lost {{lost}} of {{of}} opening duels.").arg("lost", s("lost")).arg("of", s("of"))));
                }
                "coach.keepOpenings" => {
                    let id = s("id");
                    let t = scale(5);
                    push(mk("opening", t, &id, name_of(&id), opens_rounds(short(&id), t), opened_rounds(short(&id), t), "morale", player_morale(short(&id)), &note.key, Msg::new("career.feel.why.wonOpenings", "{{name}} won {{won}} opening duels last time: keep it.").arg("name", short(&id)).arg("won", s("won"))));
                }
                "coach.costPlace" | "coach.costPlaceAlone" => {
                    let t = scale(5);
                    push(mk("trade", t, "", String::new(), trade_deaths(t), trades(t), "trust", caller_trust(), &note.key, Msg::plural("career.feel.why.diedAt", "{{count}} of you died at {{place}} without a trade.", "{{count}} of you died at {{place}} without a trade.").arg("place", s("place")).count(num("count"))));
                }
                "coach.tryTiming" => {
                    let site = if s("place").contains('A') { "A" } else { "B" };
                    let t = scale(3);
                    push(mk("siteheld", t, site, site.into(), hold_site(site, t), site_held(site, t), "site", anchor(), &note.key, Msg::new("career.feel.why.firstKill", "Their first kill came at {{place}} between {{from}} and {{to}}.").arg("place", s("place")).arg("from", s("from")).arg("to", s("to"))));
                }
                // (the coach's newer notes: deaths nobody traded, a site they kept hitting, the pistol rounds)
                "coach.tryTrades" => {
                    let t = scale(5);
                    push(mk("trade", t, "", String::new(), trade_deaths(t), trades(t), "trust", caller_trust(), &note.key, Msg::plural("career.feel.why.untraded", "{{count}} of your deaths weren't traded last time.", "{{count}} of your deaths weren't traded last time.").count(num("count"))));
                }
                "coach.trySite" => {
                    let site = if s("site").contains('A') { "A" } else { "B" };
                    let t = scale(3);
                    push(mk("siteheld", t, site, site.into(), hold_site(site, t), site_held(site, t), "site", anchor(), &note.key, Msg::new("career.feel.why.siteHit", "They hit {{site}} in {{hit}} of {{of}} T rounds last time.").arg("site", site).arg("hit", s("count")).arg("of", s("of"))));
                }
                "coach.costPistol" => {
                    push(mk("pistol", 2, "", String::new(), both_pistols(), both_pistols_won(), "morale", five_morale(), &note.key, Msg::new("career.feel.why.lostPistol", "You lost a pistol round and the two after it last time.")));
                }
                "coach.tryForce" => {
                    push(mk("pistol", 2, "", String::new(), both_pistols(), both_pistols_won(), "morale", five_morale(), &note.key, Msg::plural("career.feel.why.forceBuys", "{{count}} force buy didn't pay last time.", "{{count}} force buys didn't pay last time.").count(num("count"))));
                }
                "coach.keepSide" => {
                    if s("side").contains("CT") {
                        push(mk("defuse", 1, "", String::new(), Msg::new("career.feel.goal.defuseOnce", "defuse the bomb once"), Msg::new("career.feel.goal.aDefuse", "a defuse"), "site", Msg::new("career.feel.reward.defuseScrapbook", "a defuse in your Scoreboards"), &note.key, Msg::new("career.feel.why.wonCt", "You won {{won}} of {{of}} CT rounds last time: close them out.").arg("won", s("won")).arg("of", s("of"))));
                    } else {
                        let t = scale(6);
                        push(mk("plant", t, "", String::new(), Msg::plural("career.feel.goal.plantBombs", "plant {{count}} bomb", "plant {{count}} bombs").count(t), Msg::plural("career.feel.goal.plants", "{{count}} plant", "{{count}} plants").count(t), "trust", caller_trust(), &note.key, Msg::new("career.feel.why.wonT", "You won {{won}} of {{of}} T rounds last time: get the bomb down.").arg("won", s("won")).arg("of", s("of"))));
                    }
                }
                "coach.keepBest" => {
                    let id = s("id");
                    let t = scale(8);
                    push(mk("hs", t, &id, name_of(&id), Msg::plural("career.feel.goal.hitsHeadshots", "{{name}} hits {{count}} headshot", "{{name}} hits {{count}} headshots").arg("name", short(&id)).count(t), Msg::plural("career.feel.goal.hitHeadshots", "{{name}} hit {{count}} headshot", "{{name}} hit {{count}} headshots").arg("name", short(&id)).count(t), "morale", player_morale(short(&id)), &note.key, Msg::new("career.feel.why.wentKd", "{{name}} went {{k}}-{{d}} last time.").arg("name", short(&id)).arg("k", s("k")).arg("d", s("d"))));
                }
                _ => {}
            }
        }
    }
    // (no notes yet, or not enough: the coach's standing goals)
    let t = scale(4);
    push(mk("trade", t, "", String::new(), trade_deaths(t), trades(t), "trust", caller_trust(), "", Msg::new("career.feel.why.nobodyAlone", "Nobody dies alone tonight.")));
    push(mk("flashkill", 2, "", String::new(), Msg::new("career.feel.goal.flashKills2", "kill 2 flashed enemies"), Msg::new("career.feel.goal.flashKills2Done", "2 kills on flashed enemies"), "site", Msg::new("career.feel.reward.siteLine", "a line on your clan site"), "", Msg::new("career.feel.why.flashFirst", "Flash before you peek.")));
    out.truncate(count.min(2));
    out
}

// ---- milestones ---------------------------------------------------------------------------------

/// The marks per kind: big ones (always), normal (Standard), small (Full)
fn marks(kind: &str) -> (&'static [u32], &'static [u32], &'static [u32]) {
    match kind {
        "kills" => (&[1000, 2500, 5000], &[100, 500], &[50, 250, 750]),
        "hs" => (&[1000], &[100, 500], &[50, 250]),
        "ace" => (&[1, 10], &[5], &[]),
        "clutch" => (&[50], &[1, 10, 25], &[5]),
        "knife" => (&[], &[1, 10], &[5]),
        _ => (&[super::looks::ENGRAVE_AT], &[100, 1000], &[50, 250]),
    }
}

/// How far a count can move in one night (a mark further away isn't sent)
fn reach(kind: &str) -> u32 {
    match kind {
        "kills" => 45,
        "hs" | "w" => 30,
        "ace" | "knife" => 2,
        _ => 4,
    }
}

/// A player's career count of a kind (your clan's results only)
pub fn count(c: &Career, p: &Player, kind: &str) -> u32 {
    let lines = || c.nights.iter().filter_map(|n| n.result.as_ref()).flat_map(|o| o.teams[0].iter().filter(|l| l.id == p.id));
    let kills_with = |gun: &str| c.nights.iter().filter_map(|n| n.result.as_ref()).map(|o| o.kills.iter().filter(|k| (k.by == p.id || k.by == p.name) && k.gun == gun).count() as u32).sum::<u32>();
    match kind {
        "kills" => lines().map(|l| l.k).sum(),
        "hs" => lines().map(|l| l.hs).sum(),
        "ace" => lines().map(|l| l.k5).sum(),
        "clutch" => lines().map(|l| l.clutch).sum(),
        "knife" => kills_with("knife"),
        k => k.strip_prefix("w:").map(kills_with).unwrap_or(0),
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Milestone {
    pub who: String,
    pub who_name: String,
    pub kind: String,
    pub before: u32,
    pub mark: u32,
    pub title: String,
    pub sub: String,
}

fn ordinal(n: u32) -> String {
    let s = match (n % 10, n % 100) {
        (1, x) if x != 11 => "st",
        (2, x) if x != 12 => "nd",
        (3, x) if x != 13 => "rd",
        _ => "th",
    };
    format!("{n}{s}")
}

fn gun_word(g: &str) -> String {
    match g {
        "awp" => "AWP".into(),
        "ak47" => "AK".into(),
        "m4a1" => "M4".into(),
        "deagle" => "Deagle".into(),
        "usp" => "USP".into(),
        "glock18" => "Glock".into(),
        "scout" => "Scout".into(),
        g => g.to_uppercase(),
    }
}

/// The milestones within reach tonight for your five (and you): the next mark of each kind,
/// by level ("light" big ones only, "on" plus the normal marks, "full" plus the small ones)
pub fn milestones(c: &Career, n: &Night, level: &str) -> Vec<Milestone> {
    if level == "off" {
        return vec![];
    }
    let [home, _] = super::night::lineup(c, n);
    let mut out = Vec::new();
    for p in home {
        let kinds = ["kills".to_string(), format!("w:{}", p.gun), "hs".into(), "ace".into(), "clutch".into(), "knife".into()];
        for kind in kinds {
            let base = kind.split(':').next().unwrap_or("");
            let (b, nrm, small) = marks(&kind);
            let mut all: Vec<u32> = b.to_vec();
            if level == "on" || level == "full" {
                all.extend_from_slice(nrm);
            }
            if level == "full" {
                all.extend_from_slice(small);
            }
            all.sort_unstable();
            let before = count(c, p, &kind);
            let Some(mark) = all.into_iter().find(|m| *m > before) else { continue };
            if mark - before > reach(if base == "w" { "w" } else { base }) {
                continue;
            }
            let (title, sub) = match base {
                "kills" => (format!("{} career kill", ordinal(mark)), p.name.clone()),
                "hs" => (format!("{} career headshot", ordinal(mark)), p.name.clone()),
                "ace" if mark == 1 => ("First ace".into(), p.name.clone()),
                "ace" => (format!("{} career ace", ordinal(mark)), p.name.clone()),
                "clutch" if mark == 1 => ("First clutch".into(), p.name.clone()),
                "clutch" => (format!("{} career clutch", ordinal(mark)), p.name.clone()),
                "knife" if mark == 1 => ("First knife kill".into(), p.name.clone()),
                "knife" => (format!("{} knife kill", ordinal(mark)), p.name.clone()),
                _ => {
                    let g = gun_word(&p.gun);
                    let sub = if mark == super::looks::ENGRAVE_AT { format!("{} · name engraved on the {g}", p.name) } else { p.name.clone() };
                    (format!("{} career {g} kill", ordinal(mark)), sub)
                }
            };
            out.push(Milestone { who: p.id.clone(), who_name: super::clan::game_name(c, p), kind, before, mark, title, sub });
        }
    }
    out.truncate(16);
    out
}

// ---- the night's file --------------------------------------------------------------------------

/// The app's local address for the report links (set when a night starts from the app)
static HOST: Mutex<Option<String>> = Mutex::new(None);

pub fn set_host(host: Option<String>) {
    *HOST.lock().unwrap_or_else(|e| e.into_inner()) = host.and_then(|h| loopback(&h));
}

/// Only this computer's loopback address goes in a link the game opens
pub fn loopback(h: &str) -> Option<String> {
    let port = h.strip_prefix("127.0.0.1:")?;
    (!port.is_empty() && port.len() <= 5 && port.bytes().all(|b| b.is_ascii_digit())).then(|| h.to_string())
}

fn host() -> Option<String> {
    HOST.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

/// The Quake sounds add-on of the player's game (sounds.rs quake_info), for the settings row
static QUAKE: Mutex<Option<Value>> = Mutex::new(None);

pub fn set_quake(v: Option<Value>) {
    *QUAKE.lock().unwrap_or_else(|e| e.into_inner()) = v;
}

pub fn quake() -> Option<Value> {
    QUAKE.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

/// The report links handed out: token -> the night (newest last, the last 40 kept), in the
/// careers folder so a link still opens after the app restarts
const REPORTS: &str = "feel-reports.json";

fn reports(root: &Path) -> Vec<Value> {
    std::fs::read_to_string(root.join(REPORTS)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

fn new_token() -> String {
    use rand::Rng;
    const C: &[u8] = b"abcdefghijkmnpqrstuvwxyz23456789";
    let mut r = rand::thread_rng();
    (0..32).map(|_| C[r.gen_range(0..C.len())] as char).collect()
}

/// A token's night: (career id, night id, match id, ladder before)
pub fn report_for(root: &Path, token: &str) -> Option<Value> {
    if token.len() != 32 || !token.bytes().all(|b| b.is_ascii_alphanumeric()) {
        return None;
    }
    reports(root).into_iter().find(|r| r["token"].as_str() == Some(token))
}

fn register(root: &Path, entry: Value) {
    let mut all = reports(root);
    all.retain(|r| r["match"] != entry["match"]);
    all.push(entry);
    let n = all.len();
    if n > 40 {
        all.drain(..n - 40);
    }
    let _ = std::fs::create_dir_all(root);
    let _ = crate::sys::write_atomic(&root.join(REPORTS), serde_json::to_string(&all).unwrap_or_default().as_bytes());
}

/// Your place and theirs in the league table now (1-based; 0 none)
pub fn ladder(c: &Career, them: &str) -> [u32; 2] {
    let Some(s) = c.league.as_ref() else { return [0, 0] };
    let t = super::league::standings(&s.clans, &s.fixtures);
    let at = |id: &str| t.iter().position(|r| r.clan == id).map(|i| i as u32 + 1).unwrap_or(0);
    [at(&c.clan.id), at(them)]
}

/// Tonight's viewer numbers: the model's base for tonight and the record (invented numbers)
pub fn hltv(c: &Career, n: &Night) -> (u32, u32) {
    let base = super::rep::viewers(c, n, None).0;
    let record = c.nights.iter().filter_map(|x| x.extra.get("viewers").and_then(|v| v.as_u64())).max().unwrap_or(0) as u32;
    (base, record.max(base))
}

fn season_label(c: &Career) -> String {
    let mut s = c.season.clone();
    if let Some(f) = s.get_mut(0..1) {
        f.make_ascii_uppercase();
    }
    format!("{s} {}", c.year)
}

fn tag_line(c: &Career, n: &Night) -> String {
    match n.kind.as_str() {
        "lan" => super::world::lan_name(c).into(),
        "cup" => n.extra.get("cupName").and_then(|v| v.as_str()).unwrap_or("Cup").to_string(),
        "match" => c.league.as_ref().map(|s| s.name.clone()).unwrap_or_default(),
        _ => c.clan.tag.clone(),
    }
}

/// The people in the game tonight, by their in-game names (their Steam name with the clan tag): the
/// host first, then on a co-op night each friend playing as themselves (career::coop, up to 5 in all)
fn people(c: &Career, n: &Night) -> Vec<String> {
    let p = Player { name: crate::steam::player_name().unwrap_or_else(|| "Player".into()), clan: c.clan.id.clone(), ..Default::default() };
    let mut out = vec![super::clan::game_name(c, &p)];
    out.extend(super::coop::people(c, n).into_iter().map(|(_, name, _, _)| name));
    out.truncate(5);
    out
}

/// Co-op: one contract per friend playing tonight (two on Full), by their position, each of a kind no
/// one else has tonight (the plugin and apply_contracts tell them apart by kind)
fn person_contracts(c: &Career, n: &Night, per: usize, out: &mut Vec<Contract>) {
    if per == 0 {
        return;
    }
    let rounds = n.maxrounds.max(10);
    let scale = |full: u32| ((full * rounds) / 30).max(1);
    for (id, name, _, pos) in super::coop::people(c, n) {
        let short = c.player(&id).map(|p| p.name.clone()).unwrap_or_default();
        let prefs: &[&'static str] = match pos.as_str() {
            "entry" => &["opening", "multi", "hs"],
            "awp" => &["opening", "hs", "multi"],
            "support" => &["trade", "flashkill", "plant"],
            "lurk" => &["multi", "hs", "trade"],
            _ => &["trade", "defuse", "hs"],
        };
        let mut given = 0;
        for kind in prefs.iter().copied() {
            if given >= per || out.iter().any(|k| k.kind == kind) {
                continue;
            }
            use crate::i18n::Msg;
            let p = |key: &'static str, one: &'static str, other: &'static str, t: u32| Msg::plural(key, one, other).arg("name", &short).count(t);
            let (t, text, done) = match kind {
                "opening" => (scale(5), opens_rounds(short.clone(), scale(5)), opened_rounds(short.clone(), scale(5))),
                "multi" => (scale(3), p("career.feel.goal.bigRoundsTodo", "{{name}} gets 3+ kills in {{count}} round", "{{name}} gets 3+ kills in {{count}} rounds", scale(3)), p("career.feel.goal.bigRounds", "{{name}} had {{count}} big round", "{{name}} had {{count}} big rounds", scale(3))),
                "hs" => (scale(10), p("career.feel.goal.landsHeadshots", "{{name}} lands {{count}} headshot kill", "{{name}} lands {{count}} headshot kills", scale(10)), p("career.feel.goal.landedHeadshots", "{{name}} landed {{count}} headshot", "{{name}} landed {{count}} headshots", scale(10))),
                "trade" => (scale(4), p("career.feel.goal.tradesDeaths", "{{name}} trades {{count}} death", "{{name}} trades {{count}} deaths", scale(4)), p("career.feel.goal.tradedDeaths", "{{name}} traded {{count}} death", "{{name}} traded {{count}} deaths", scale(4))),
                "flashkill" => (scale(3), p("career.feel.goal.setsUpFlashKills", "{{name}} sets up {{count}} kill on flashed enemies", "{{name}} sets up {{count}} kills on flashed enemies", scale(3)), Msg::plural("career.feel.goal.flashKills", "{{count}} kill on flashed enemies", "{{count}} kills on flashed enemies").count(scale(3))),
                "plant" => (scale(4), p("career.feel.goal.plantsBombs", "{{name}} plants {{count}} bomb", "{{name}} plants {{count}} bombs", scale(4)), p("career.feel.goal.plantedBombs", "{{name}} planted {{count}} bomb", "{{name}} planted {{count}} bombs", scale(4))),
                _ => (scale(2), p("career.feel.goal.defusesBombs", "{{name}} defuses {{count}} bomb", "{{name}} defuses {{count}} bombs", scale(2)), p("career.feel.goal.defusedBombs", "{{name}} defused {{count}} bomb", "{{name}} defused {{count}} bombs", scale(2))),
            };
            let reward = Msg::new("career.feel.reward.playerMorale", "{{name}} +morale").arg("name", &short);
            let why = Msg::new("career.feel.why.friendContract", "Tonight's contract for a friend in your starting five.");
            let words = json!({"text": words_of(&text), "done": words_of(&done), "rewardText": words_of(&reward), "why": words_of(&why)});
            out.push(Contract { kind, target: t, who: id.clone(), who_name: name.clone(), text: text.en(), done: done.en(), reward: "morale", reward_text: reward.en(), from: "coop".into(), why: why.en(), after: String::new(), words });
            given += 1;
        }
    }
}

/// Everything the app decides for tonight, written into career_feel.ini and kept with the night
/// (`plan`, for the overlay, the phone and the result page)
pub struct Tonight {
    pub features: BTreeMap<&'static str, &'static str>,
    pub contracts: Vec<Contract>,
    pub milestones: Vec<Milestone>,
    pub hltv: (u32, u32),
    pub report_url: String,
    pub token: String,
    pub ladder: [u32; 2],
    /// the map's bomb site centers (for the siteheld contract): letter, x y z
    pub sites: Vec<(String, [f32; 3])>,
}

/// The night's file (CRLF, `;` comments; docs/notes/CareerFeel.md)
pub fn ini(c: &Career, n: &Night, id: &str, t: &Tonight, sprites: &art::Sprites) -> String {
    let cl = lines::clean;
    let ft = |k: &str| t.features.get(k).copied().unwrap_or("off");
    let mut out = vec![
        "; Written by Loner-Strike for a Career night (game feel). Read by gm_careerfeel.".to_string(),
        format!("id={id}"),
        format!("night={}", night_kind(n)),
        format!("final={}", is_final(n) as u8),
        format!("big={}", big(c, n) as u8),
        format!("tag={}", cl(&tag_line(c, n))),
        format!("season={}", cl(&season_label(c))),
    ];
    for p in people(c, n).iter().take(5) {
        out.push(format!("you={}", cl(p)));
    }
    for f in FEATS.iter().filter(|f| f.ini) {
        out.push(format!("{}={}", ini_key(f.id), ft(f.id)));
    }
    out.push(format!("mute={}", mute(c) as u8));
    out.push(format!("report_url={}", if ft("report") == "off" { "" } else { &t.report_url }));
    if ft("trophy") != "off" {
        let them = c.clan_name(&n.vs);
        let what = match n.kind.as_str() {
            "lan" => format!("THE {}", super::world::lan_name(c).to_uppercase()),
            "cup" => n.extra.get("cupName").and_then(|v| v.as_str()).unwrap_or("THE CUP").to_uppercase(),
            _ => format!("THE {} FINAL", c.league.as_ref().map(|s| s.name.to_uppercase()).unwrap_or_default()),
        };
        out.push(format!("trophy_title={}", cl(&format!("{} WIN {what}", c.clan.name.to_uppercase()))));
        out.push(format!("trophy_sub={}", cl(&format!("vs {them} · {}", season_label(c)))));
    }
    if let Some(l) = &sprites.logo {
        out.push(format!("logo={l}"));
    }
    if ft("lan") != "off" {
        for b in &sprites.banners {
            out.push(format!("banner={b}"));
        }
        if ft("lan") == "on" {
            if let Some(s) = &sprites.spray {
                out.push(format!("spray={s}"));
            }
        }
    }
    if ft("hltv") != "off" {
        out.push(format!("viewers={},{}", t.hltv.0, t.hltv.1));
    }
    for (letter, p) in &t.sites {
        out.push(format!("site={}|{:.0}|{:.0}|{:.0}", cl(letter), p[0], p[1], p[2]));
    }
    for k in &t.contracts {
        out.push(format!("contract={}|{}|{}|{}|{}|{}", k.kind, k.target, cl(&k.who_name), cl(&k.text), cl(&k.done), cl(&k.reward_text)));
    }
    for m in &t.milestones {
        out.push(format!("milestone={}|{}|{}|{}|{}|{}", cl(&m.who_name), cl(&m.kind), m.before, m.mark, cl(&m.title), cl(&m.sub)));
    }
    // what the bots type: the losers leave first, then the winners; dead chat for everyone
    let salt = lines::salt(ft("salty"));
    let [home, away] = super::night::lineup(c, n);
    let rival = !super::rivalry::label(c, &n.vs).is_empty();
    // leave: light the gg and the disconnect only; on kind and a little salty; full the whole
    // banter with rival callbacks. The lines are picked before the result is known: `leave=` is
    // the line for a bot whose clan won, `leave_lost=` (same bot) for one whose clan lost.
    let lv = ft("leave");
    if lv != "off" {
        let s = match (lv, salt) {
            ("light", _) => lines::Salt::Off,
            ("on", lines::Salt::On) => lines::Salt::Light,
            (_, x) => x,
        };
        for p in away.iter().chain(home.iter()) {
            let m = lines::mood(p);
            let name = super::clan::game_name(c, p);
            let seed = format!("{id}/{name}");
            let quit = lines::quit(m, s, &seed);
            let (sw, sl) = if lv == "light" { (String::new(), String::new()) } else { (lines::second(m, true, rival && lv == "full", s, &seed), lines::second(m, false, rival && lv == "full", s, &seed)) };
            out.push(format!("leave={}|{}|{}|{}", cl(&name), cl(&lines::gg(m, true, s, &seed)), cl(&sw), cl(&quit)));
            out.push(format!("leave_lost={}|{}|{}|{}", cl(&name), cl(&lines::gg(m, false, s, &seed)), cl(&sl), cl(&quit)));
        }
    }
    if matches!(ft("clutch"), "on" | "full") {
        for p in home.iter().chain(away.iter()) {
            {
                let m = lines::mood(p);
                let name = super::clan::game_name(c, p);
                // ("{n}" stays: the plugin puts the clutcher's name in)
                let (d, w, l) = lines::dead(m, "{n}", salt, &format!("{id}/{name}/dead"));
                out.push(format!("dead={}|{}|{}|{}", cl(&name), cl(&d), cl(&w), cl(&l)));
            }
        }
    }
    // (every line one line, whatever a career file held: F7-03)
    out.iter().map(|l| crate::datafile::field(l, "")).collect::<Vec<_>>().join("\r\n") + "\r\n"
}

/// Works out tonight (pure: the same career and night give the same answer, but the token)
pub fn tonight(c: &Career, n: &Night, quake_ready: bool, host: Option<&str>) -> Tonight {
    let features = resolve(c, n, quake_ready);
    let ft = |k: &str| features.get(k).copied().unwrap_or("off");
    let per = match ft("contracts") {
        "on" => 2,
        "light" => 1,
        _ => 0,
    };
    let mut contracts = contracts(c, n, per);
    // (co-op: one per friend too, two on Full)
    person_contracts(c, n, per, &mut contracts);
    let milestones = milestones(c, n, ft("milestones"));
    let token = new_token();
    let report_url = match host.and_then(loopback) {
        Some(h) if ft("report") != "off" => format!("http://{h}/career-report/{token}"),
        _ => String::new(),
    };
    Tonight { hltv: hltv(c, n), ladder: ladder(c, &n.vs), features, contracts, milestones, report_url, token, sites: vec![] }
}

/// The plan kept with the night (night extra "feel") for the overlay, the phone, the result page
pub fn plan(t: &Tonight, id: &str) -> Value {
    json!({
        "match": id,
        "features": t.features,
        "contracts": t.contracts.iter().map(|k| json!({"kind": k.kind, "target": k.target, "who": k.who, "text": k.text, "done": k.done, "reward": k.reward, "rewardText": k.reward_text, "from": k.from, "why": k.why, "after": k.after, "i18n": k.words})).collect::<Vec<_>>(),
        "milestones": t.milestones.iter().map(|m| json!({"who": m.who, "kind": m.kind, "before": m.before, "mark": m.mark, "title": m.title, "sub": m.sub})).collect::<Vec<_>>(),
        "hltv": {"base": t.hltv.0, "record": t.hltv.1},
        "ladder": t.ladder,
        "report": !t.report_url.is_empty(),
    })
}

/// Tonight's file into the game (from night::write_files): career_feel.ini and the sprites. With
/// every extra off, no file (and the plugin isn't loaded). Returns the plan for the night.
pub fn write(g: Option<&crate::game::Game>, dir: &Path, data: &Path, c: &Career, n: &Night, id: &str) -> Result<Option<Value>, String> {
    clear(dir, data);
    let quake_ready = g.is_some_and(crate::sounds::quake_ready);
    let mut t = tonight(c, n, quake_ready, host().as_deref());
    if !wants_plugin(&t.features) {
        return Ok(None);
    }
    if t.contracts.iter().any(|k| k.kind == "siteheld") {
        t.sites = g.map(|g| bomb_sites(g, &n.map)).unwrap_or_default();
    }
    let ft = |k: &str| t.features.get(k).copied().unwrap_or("off");
    let crest = super::clan::crest_file(&super::save::dir(&c.id), &c.clan.id);
    let sponsors = sponsor_names(c);
    let lan = (ft("lan") != "off").then(|| ("Lonernet LAN Arena", sponsors.as_slice()));
    let sprites = if ft("trophy") != "off" || lan.is_some() { art::make_sprites(dir, id, crest.as_deref(), lan) } else { art::Sprites::default() };
    let text = ini(c, n, id, &t, &sprites);
    crate::sys::write_atomic(&data.join(INI), text.as_bytes()).map_err(|e| crate::i18n::Msg::new("career.couldntPrepare", "Couldn't get the game ready for tonight ({{reason}}).").arg("reason", &e).en())?;
    if !t.report_url.is_empty() {
        register(&super::save::root(), json!({"token": t.token, "career": c.id, "night": n.id, "match": id, "ladder": t.ladder, "at": super::now()}));
    }
    Ok(Some(plan(&t, id)))
}

/// A map's bomb sites (A, B in the game's order) and their centers, from the map file
pub fn bomb_sites(g: &crate::game::Game, map: &str) -> Vec<(String, [f32; 3])> {
    use crate::goldsrc::{bsp::Bsp, entities};
    let Some(mf) = crate::tools::mapinfo::locate(g, map) else { return vec![] };
    let Ok(bsp) = Bsp::open(&mf.bsp, false) else { return vec![] };
    let ents = entities::parse(&bsp.entities);
    crate::tools::overview::find_marks(map, &bsp, &ents)
        .into_iter()
        .filter(|m| m.kind == "bomb")
        .filter_map(|m| Some((m.label?, [(m.lo[0] + m.hi[0]) / 2.0, (m.lo[1] + m.hi[1]) / 2.0, (m.lo[2] + m.hi[2]) / 2.0])))
        .collect()
}

/// The career's sponsors as banner names (invented ones: the sponsor list's words)
pub fn sponsor_names(c: &Career) -> Vec<String> {
    let mut out = Vec::new();
    if let Some((who, _)) = super::money::current_sponsor(c) {
        out.push(match who {
            "lanCafe" => "Frag Shack LAN Cafe",
            "headsets" => "Pingless Headsets",
            "hardware" => "Overclock Hardware",
            _ => who,
        }
        .to_string());
    }
    if let Some(l) = super::rep::local_sponsor(c) {
        // (an older save's key by its English name; a regional one in Latin letters for the
        // banner's fonts, rep.rs local_names)
        out.push(super::rep::banner_name(&l));
    }
    if out.is_empty() {
        out.push("Lonernet".into());
    }
    out
}

/// Removes every game feel file from a game: career_feel.ini, career_feel_*.json and the
/// sprites the app made (`dir` the game folder, `data` its gamemodes data folder). Returns how
/// many files went.
pub fn clear(dir: &Path, data: &Path) -> usize {
    let mut n = 0;
    if std::fs::remove_file(data.join(INI)).is_ok() {
        n += 1;
    }
    for e in std::fs::read_dir(data).into_iter().flatten().flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        if name.starts_with("career_feel_") && name.ends_with(".json") && std::fs::remove_file(e.path()).is_ok() {
            n += 1;
        }
    }
    n + art::remove_sprites(dir)
}

/// Before any start that isn't a Career night (Quick play, any mode, a server from Play): the
/// last Career night's game feel files go, so nothing of it shows up there
pub fn clear_game(g: &crate::game::Game) {
    if !g.dedicated && g.remote.is_none() {
        clear_for_other_start(&g.dir, &g.data);
    }
}

/// `clear`, and career_match.ini too: `+localinfo ls_career` lives as long as the game does, so a
/// game kept open after an unfinished night must not find the night's file when Quick play or
/// another mode starts in it (gamemodes treats a game as Career only while that file names it)
pub fn clear_for_other_start(dir: &Path, data: &Path) -> usize {
    let n = clear(dir, data);
    n + std::fs::remove_file(data.join(super::night::MATCH_FILE)).is_ok() as usize
}

/// career_feel_live.json for a night (overlay and phone): the round, viewers, the contracts' counts
pub fn live(data: &Path, id: &str) -> Option<Value> {
    let t = std::fs::read_to_string(data.join(LIVE)).ok()?;
    let v: Value = serde_json::from_str(&t).ok()?;
    (v["id"].as_str() == Some(id)).then_some(v)
}

/// career_feel_result.json for a night, when it's this night's
pub fn result(data: &Path, id: &str) -> Option<Value> {
    let t = std::fs::read_to_string(data.join(RESULT)).ok()?;
    let v: Value = serde_json::from_str(&t).ok()?;
    (v["id"].as_str() == Some(id)).then_some(v)
}

// ---- after the night ----------------------------------------------------------------------------

/// The look ids before a night's result goes in (to tell which were unlocked tonight)
pub fn look_ids(c: &Career) -> Vec<String> {
    c.extra.get("looks").and_then(|v| v.as_array()).map(|a| a.iter().filter_map(|l| l["id"].as_str().map(String::from)).collect()).unwrap_or_default()
}

/// Rounds where something worth watching happened: multi-kills (3+), clutches won (1vN, N >= 2),
/// entries that won the round, defuses; each with its time in the recording when there is one, and
/// which recording (`rec`: a night that stopped and went on has one per try, N-03)
pub fn highlights(o: &Outcome, ours: &[String], starts: Option<&[Option<(String, f32)>]>) -> Vec<Value> {
    let our_names: Vec<&str> = o.teams[0].iter().map(|l| l.name.as_str()).collect();
    let mine = |who: &str| ours.iter().any(|x| x == who) || our_names.contains(&who);
    let name_of = |who: &str| o.teams[0].iter().find(|l| l.id == who || l.name == who).map(|l| if l.id == "you" { "you".to_string() } else { l.name.clone() }).unwrap_or_else(|| who.to_string());
    let mark = |round: usize| starts.and_then(|s| s.get(round)).and_then(|m| m.as_ref());
    let at = |round: usize, t: f32| mark(round).map(|(_, s)| (s + t - 3.0).max(0.0));
    let rec = |round: usize| mark(round).map(|(f, _)| f.clone());
    let mut out: Vec<(usize, Value)> = Vec::new();
    for (i, r) in o.log.iter().enumerate() {
        let ks: Vec<&super::save::Kill> = o.kills.iter().filter(|k| k.round as usize == i).collect();
        // multi-kills
        let mut by: BTreeMap<&str, Vec<f32>> = BTreeMap::new();
        for k in ks.iter().filter(|k| mine(&k.by) && !mine(&k.of)) {
            by.entry(k.by.as_str()).or_default().push(k.t);
        }
        for (who, ts) in &by {
            if ts.len() >= 3 {
                let first = ts.iter().cloned().fold(f32::MAX, f32::min);
                out.push((i, json!({"round": i + 1, "kind": if ts.len() >= 5 { "ace" } else { "multi" }, "who": name_of(who), "n": ts.len(), "at": at(i, first), "rec": rec(i)})));
            }
        }
        // a clutch won
        if r.w == 0 && r.vs >= 2 && !r.clutch.is_empty() && mine(&r.clutch) {
            let last = ks.iter().map(|k| k.t).fold(0.0, f32::max);
            out.push((i, json!({"round": i + 1, "kind": "clutch", "who": name_of(&r.clutch), "n": r.vs, "at": at(i, (last - 20.0).max(0.0)), "rec": rec(i)})));
        }
        // the entry kill of a round you won
        if let Some(first) = ks.iter().min_by(|a, b| a.t.total_cmp(&b.t)) {
            if r.w == 0 && mine(&first.by) && !mine(&first.of) && !out.iter().any(|(x, _)| *x == i) {
                out.push((i, json!({"round": i + 1, "kind": "entry", "who": name_of(&first.by), "n": 1, "at": at(i, first.t), "rec": rec(i)})));
            }
        }
        if r.w == 0 && r.why.starts_with("defus") {
            let last = ks.iter().map(|k| k.t).fold(0.0, f32::max);
            out.push((i, json!({"round": i + 1, "kind": "defuse", "who": "", "n": 1, "at": at(i, last), "rec": rec(i)})));
        }
    }
    // the best of them: aces and clutches first, then multis, defuses, a few entries
    let rank = |v: &Value| match v["kind"].as_str() {
        Some("ace") => 0,
        Some("clutch") => 1,
        Some("multi") => 2,
        Some("defuse") => 3,
        _ => 4,
    };
    let mut entries = 0;
    let mut keep: Vec<(usize, Value)> = Vec::new();
    let mut sorted = out.clone();
    sorted.sort_by_key(|(i, v)| (rank(v), *i));
    for (i, v) in sorted {
        if v["kind"] == "entry" {
            entries += 1;
            if entries > 3 {
                continue;
            }
        }
        if keep.len() < 10 {
            keep.push((i, v));
        }
    }
    keep.sort_by_key(|(i, _)| *i);
    keep.into_iter().map(|(_, v)| v).collect()
}

/// Rounds for the Hall of Fame: an ace, a 1v3 or more won, the last round of a won final
pub fn hof_candidates(o: &Outcome, hl: &[Value], final_night: bool) -> Vec<Value> {
    let won = o.score[0] > o.score[1];
    let mut out: Vec<Value> = hl.iter().filter(|h| h["kind"] == "ace" || (h["kind"] == "clutch" && h["n"].as_u64().unwrap_or(0) >= 3)).cloned().collect();
    if final_night && won {
        if let Some(h) = hl.iter().rev().find(|h| h["round"].as_u64() == Some(o.log.len() as u64)) {
            if !out.contains(h) {
                out.push(h.clone());
            }
        }
    }
    out
}

/// Whether this career gets Hall of Fame prompts (Full, never a Custom world)
pub fn hof_prompts(c: &Career) -> bool {
    preset_idx(c) == 2 && !super::budget::custom_world(c)
}

/// The great rounds of the Hall of Fame (every career on this computer): `<careers>/hall-rounds.json`
pub const HALL_ROUNDS: &str = "hall-rounds.json";

pub fn hall_rounds(root: &Path) -> Vec<Value> {
    std::fs::read_to_string(root.join(HALL_ROUNDS)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

/// Adds a night's round to the Hall of Fame (a candidate of that night; custom worlds never)
pub fn add_hall_round(root: &Path, c: &Career, night: &str, round: u32) -> Result<Value, String> {
    let nope = || crate::i18n::Msg::new("career.feel.noHof", "That round can't go in the Hall of Fame.").en();
    if super::budget::custom_world(c) {
        return Err(nope());
    }
    let n = c.night(night).ok_or_else(nope)?;
    let o = n.result.as_ref().ok_or_else(nope)?;
    let cands: Vec<Value> = n.extra.get("hof").and_then(|v| v.as_array()).cloned().unwrap_or_default();
    let h = cands.iter().find(|h| h["round"].as_u64() == Some(round as u64)).ok_or_else(nope)?;
    let entry = json!({
        "career": c.id, "night": night, "round": round, "kind": h["kind"], "who": h["who"], "n": h["n"],
        "clan": c.clan.name, "tag": c.clan.tag, "vs": c.clan_name(&n.vs), "score": o.score, "map": o.map,
        "season": c.season, "year": c.year, "at": h["at"], "recording": o.recording,
    });
    let mut all = hall_rounds(root);
    all.retain(|e| !(e["career"] == json!(c.id) && e["night"] == json!(night) && e["round"] == json!(round)));
    all.push(entry.clone());
    let n = all.len();
    if n > 200 {
        all.drain(..n - 200);
    }
    let _ = std::fs::create_dir_all(root);
    crate::sys::write_atomic(&root.join(HALL_ROUNDS), serde_json::to_string_pretty(&all).unwrap_or_default().as_bytes()).map_err(|e| e.to_string())?;
    Ok(entry)
}

/// The contracts' rewards, once per night (the night remembers it): morale, your caller's trust,
/// a line on your clan site. Never stats, never money. Returns the rewards given.
pub fn apply_contracts(c: &mut Career, night: &str) -> Vec<Value> {
    let Some(n) = c.night(night) else { return vec![] };
    if n.extra.get("feelApplied").and_then(|v| v.as_bool()) == Some(true) {
        return vec![];
    }
    let plan: Vec<Value> = n.extra.get("feel").and_then(|f| f["contracts"].as_array()).cloned().unwrap_or_default();
    let got: Vec<Value> = n.extra.get("feelResult").and_then(|f| f["contracts"].as_array()).cloned().unwrap_or_default();
    let me = c.clan.id.clone();
    let mut given = Vec::new();
    for k in &plan {
        let done = got.iter().any(|g| g["kind"] == k["kind"] && g["done"].as_i64() == Some(1) && (k["who"].as_str().unwrap_or("").is_empty() || g["who"].as_str().is_some_and(|w| !w.is_empty())));
        if !done {
            continue;
        }
        let who = k["who"].as_str().unwrap_or("").to_string();
        match k["reward"].as_str() {
            Some("morale") => {
                let ids: Vec<String> = if c.player(&who).is_some() { vec![who.clone()] } else { c.players.iter().filter(|p| p.clan == me && !p.bench).map(|p| p.id.clone()).collect() };
                for id in ids {
                    if let Some(p) = c.player_mut(&id) {
                        p.morale = (p.morale + 1).clamp(-5, 5);
                    }
                }
            }
            Some("trust") => {
                let caller = super::role::caller(c);
                if let Some(p) = c.player_mut(&caller) {
                    p.feel = (p.feel + 1).clamp(-5, 5);
                }
            }
            _ => super::site::post(c, "coach", "feel.site.contract", json!({"text": k["done"]})),
        }
        given.push(json!({"kind": k["kind"], "done": k["done"], "reward": k["reward"], "rewardText": k["rewardText"], "i18n": k["i18n"]}));
    }
    if let Some(n) = c.night_mut(night) {
        n.extra.insert("feelApplied".into(), json!(true));
        n.extra.insert("feelRewards".into(), json!(given));
    }
    given
}

/// After a night's result is in (mod.rs bring_in): what gm_careerfeel saw kept with the night,
/// the looks unlocked tonight, highlights for Replay, Hall of Fame candidates, the scrapbook card
/// (with any F5 screenshot), the contracts' rewards. `game`: (game folder, data folder) when the
/// night was played in your game; `starts`: the live rounds' starts in its recording.
pub fn after_result(c: &mut Career, night: &str, game: Option<(&Path, &Path)>, match_id: &str, looks_before: &[String], starts: Option<&[Option<(String, f32)>]>) {
    let Some(n) = c.night(night).cloned() else { return };
    let Some(o) = n.result.clone() else { return };
    let plan = n.extra.get("feel").cloned();
    let feats = plan.as_ref().map(|p| p["features"].clone()).unwrap_or(Value::Null);
    let on = |k: &str| feats.get(k).and_then(|v| v.as_str()).is_some_and(|v| v != "off");
    let fr = game.and_then(|(_, data)| result(data, match_id));
    let new_looks: Vec<Value> = c.extra.get("looks").and_then(|v| v.as_array()).map(|a| a.iter().filter(|l| l["id"].as_str().is_some_and(|id| !looks_before.iter().any(|b| b == id))).cloned().collect()).unwrap_or_default();
    let ours: Vec<String> = {
        let mut v: Vec<String> = super::night::lineup(c, &n)[0].iter().map(|p| p.id.clone()).collect();
        v.push("you".into());
        v
    };
    let hl = if plan.is_none() || on("highlights") { highlights(&o, &ours, starts) } else { vec![] };
    let hof = if hof_prompts(c) { hof_candidates(&o, &hl, is_final(&n)) } else { vec![] };
    // the scrapbook: the card from the final scoreboard, on the person's own F5 shot if there is one
    let mut scraps: Vec<String> = Vec::new();
    if plan.is_some() && on("ritual") {
        let dir = super::save::dir(&c.id);
        let shots = game.map(|(gdir, _)| art::take_screenshots(gdir, &o.map, n.started.saturating_sub(60), super::now() + 60, &art::scrapbook_dir(&dir), &super::calendar::uid(c, &n))).unwrap_or_default();
        let title = format!("{} :: {} :: {} vs {}", tag_line(c, &n), match n.id.strip_prefix('w') { Some(w) => format!("Week {w}"), None => super::night::server_title(c, &n).rsplit(" - ").next().unwrap_or("").to_string() }, c.clan.tag, c.others.iter().find(|x| x.id == n.vs).map(|x| x.tag.clone()).unwrap_or_default());
        let bg = shots.first().map(|s| art::scrapbook_dir(&dir).join(s));
        match art::write_scrapbook(&dir, c, &n, &o, &title, bg.as_deref()) {
            Ok(name) => scraps.push(name),
            Err(e) => crate::diagnostics::log_error("career: the scrapbook card", &e),
        }
        scraps.extend(shots);
    }
    if let Some(x) = c.night_mut(night) {
        if let Some(f) = fr {
            x.extra.insert("feelResult".into(), f);
        }
        x.extra.insert("feelLooks".into(), json!(new_looks));
        if !hl.is_empty() {
            x.extra.insert("highlights".into(), json!(hl));
        }
        if !hof.is_empty() {
            x.extra.insert("hof".into(), json!(hof));
        }
        if !scraps.is_empty() {
            x.extra.insert("scrapbook".into(), json!(scraps));
        }
    }
    apply_contracts(c, night);
    if let Some((gdir, data)) = game {
        clear(gdir, data);
    }
}

/// The scrapbook: every night's pictures, newest first: this season's, then the past seasons'
/// (calendar.rs keeps them at "Next season"). `night` is the night's uid (unique across seasons),
/// `id` its id in its season; a past one says its season and year
pub fn scrapbook(c: &Career) -> Vec<Value> {
    let now: Vec<Value> = c
        .nights
        .iter()
        .rev()
        .filter_map(|n| {
            let pics = n.extra.get("scrapbook")?.as_array()?.clone();
            let o = n.result.as_ref()?;
            Some(json!({"night": super::calendar::uid(c, n), "id": n.id, "kind": n.kind, "vs": n.vs, "score": o.score, "map": o.map, "pictures": pics, "lines": n.extra.get("feelRewards").cloned().unwrap_or(json!([]))}))
        })
        .collect();
    let past = super::calendar::past(c).into_iter().rev().map(|e| {
        json!({"night": e["night"], "id": e["id"], "kind": e["kind"], "vs": e["vs"], "vsName": e["vsName"], "score": e["score"], "map": e["map"], "pictures": e["pictures"], "lines": e["lines"], "past": true, "season": e["season"], "year": e["year"]})
    });
    now.into_iter().chain(past).collect()
}

/// Removes a night's scrapbook pictures (the files and the list), by the night's uid as the
/// scrapbook lists it (this season's or a past one's: a plain id like "w3" names the first
/// season's)
pub fn scrapbook_delete(c: &mut Career, night: &str) -> Result<(), String> {
    let dir = art::scrapbook_dir(&super::save::dir(&c.id));
    let Some(n) = super::calendar::by_uid_mut(c, night) else {
        return if super::calendar::delete_past(c, night, &dir) { Ok(()) } else { Err(crate::i18n::Msg::new("career.feel.noNight", "That night isn't in this career.").en()) };
    };
    if let Some(pics) = n.extra.remove("scrapbook").and_then(|v| v.as_array().cloned()) {
        for p in pics.iter().filter_map(|p| p.as_str()).filter(|p| art::scrap_name_ok(p)) {
            let _ = std::fs::remove_file(dir.join(p));
        }
    }
    Ok(())
}

/// The night's result with the names as the game showed them (the clan tags on): your players by
/// their id, you by your in-game name; the others' lines keep the name they came with
pub fn tagged(c: &Career, n: &Night, o: &Outcome) -> Outcome {
    let mut o = o.clone();
    let you = people(c, n).into_iter().next().unwrap_or_default();
    for l in o.teams.iter_mut().flatten() {
        if l.id == "you" {
            l.name = you.clone();
        } else if let Some(p) = c.player(&l.id) {
            l.name = super::clan::game_name(c, p);
        }
    }
    for r in o.log.iter_mut() {
        if let Some(p) = c.players.iter().find(|p| p.name == r.clutch || p.id == r.clutch) {
            r.clutch = super::clan::game_name(c, p);
        }
    }
    o
}

/// The match report for a night (the MOTD page and the app's own "Match report"): from the save
/// when the night is done; `files`: (career_result.json text, career_feel_result.json) from the
/// game while the night is still being taken in
pub fn report_html(c: &Career, night: &str, files: Option<(String, Option<Value>)>, match_id: &str, ladder_before: Option<[u32; 2]>) -> Option<String> {
    let n = c.night(night)?;
    let (o, feel) = match (&n.result, files) {
        (Some(o), _) => (o.clone(), n.extra.get("feelResult").cloned()),
        (None, Some((text, f))) => (super::night::parse_result(&text, match_id, c, n)?, f),
        _ => return None,
    };
    let feats = n.extra.get("feel").map(|f| f["features"].clone()).unwrap_or(Value::Null);
    let level = feats.get("report").and_then(|v| v.as_str()).unwrap_or_else(|| level(c, "report")).to_string();
    let quotes = match (level.as_str(), preset_idx(c)) {
        ("light", _) | ("off", _) => 0,
        (_, 2) => 2,
        _ => 1,
    };
    let before = ladder_before.or_else(|| n.extra.get("feel").and_then(|f| serde_json::from_value::<[u32; 2]>(f["ladder"].clone()).ok()));
    let now = ladder(c, &n.vs);
    let looks: Vec<(String, String)> = n
        .extra
        .get("feelLooks")
        .and_then(|v| v.as_array())
        .map(|a| a.iter().map(|l| (look_word(l["kind"].as_str().unwrap_or("")), c.player(l["who"].as_str().unwrap_or("")).map(|p| p.name.clone()).unwrap_or_else(|| c.clan.name.clone()))).collect())
        .unwrap_or_default();
    let x = report::Extra {
        level: if level == "off" { "light".into() } else { level },
        quotes,
        ladder: before.map(|b| ([b[0], now[0]], [b[1], now[1]])),
        looks,
        feel,
        title: tag_line(c, n),
        when: format!("{} week {}", season_label(c), c.week),
    };
    Some(report::html(c, n, &tagged(c, n, &o), &x))
}

fn look_word(kind: &str) -> String {
    match kind {
        "gun_engrave" => "Engraved gun",
        "clutch_decal" => "Clutch decal",
        "mvp_trim" => "MVP trim",
        "lan_gold" => "LAN champions' star",
        "lan_silver" => "LAN finalists' star",
        "trophy" => "Trophy",
        "jerseys" => "Clan jerseys",
        _ => "New look",
    }
    .to_string()
}

/// The night's game feel in the career view: the plan, what came back, live numbers
pub fn night_view(n: &Night, live_now: Option<Value>) -> Value {
    json!({
        "plan": n.extra.get("feel").cloned().unwrap_or(Value::Null),
        "result": n.extra.get("feelResult").cloned().unwrap_or(Value::Null),
        "live": live_now.unwrap_or(Value::Null),
    })
}

#[cfg(test)]
mod tests;
