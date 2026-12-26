//! Earned looks (CAREER-PLAN.md additions, item 1): cosmetic only, never stats, never for money.
//!
//! Career decides what's earned; Skin Studio (tools/playerskins.rs: make_skin, delete_skin) turns
//! an unlock into a saved skin marked "Earned", usable in Skin Studio and normal Play
//! (`sync_skins`, from the Trophy cabinet: the page draws the sticker pictures, text in the app's
//! fonts, and this makes the skins; skins of looks that are gone are deleted).
//!
//! Unlock kinds: jersey_patch (jerseys bought from the fund: your logo on your five),
//! sponsor_patch (while a sponsor pays; size by division; gone when it leaves), server_pack (a
//! server upgrade: your clan's models for everyone on your server), gun_engrave (500 kills with a
//! player's main gun), clutch_decal (a 1v3 or better won in a match), mvp_trim (the season's best
//! rating: the gun's trim recolored gold, tools/skintrim.rs; a sticker on Weapon Studio guns), lan_gold / lan_silver (LAN champions / finalists), trophy (cups, rivalry milestones).
//!
//! State: career extra "looks" [{id, kind, who, args, year, season, week, gone, skin}], "jerseys",
//! "serverPack".

use super::save::Career;
use serde_json::{json, Value};

pub const JERSEYS: i32 = 20;
pub const SERVER_PACK: i32 = 25;
pub const ENGRAVE_AT: u32 = 500;

fn list(c: &Career) -> Vec<Value> {
    c.extra.get("looks").and_then(|v| v.as_array()).cloned().unwrap_or_default()
}

pub fn has(c: &Career, id: &str) -> bool {
    list(c).iter().any(|l| l["id"] == json!(id) && !l["gone"].as_bool().unwrap_or(false))
}

/// Earns an unlock once (again after it was lost: back)
pub fn earn(c: &mut Career, id: &str, kind: &str, who: &str, args: Value) -> bool {
    if has(c, id) {
        return false;
    }
    let (year, season, week) = (c.year, c.season.clone(), c.week);
    let v = c.extra.entry("looks").or_insert_with(|| json!([]));
    if !v.is_array() {
        *v = json!([]);
    }
    let a = v.as_array_mut().unwrap();
    a.retain(|l| l["id"] != json!(id));
    a.push(json!({"id": id, "kind": kind, "who": who, "args": args, "year": year, "season": season, "week": week}));
    true
}

/// Loses an unlock (a sponsor left): kept in the list, marked gone
pub fn lose(c: &mut Career, id: &str) {
    if let Some(a) = c.extra.get_mut("looks").and_then(|v| v.as_array_mut()) {
        for l in a.iter_mut().filter(|l| l["id"] == json!(id)) {
            l["gone"] = json!(true);
        }
    }
}

/// Whether your five wear the clan logo patch (jerseys bought); the per-night patch on the
/// server's models checks this (night.rs, Career UI agent)
pub fn jersey_patch(c: &Career) -> bool {
    has(c, "jerseys") || jerseys_free(c)
}

/// The rule for the logo on your players (career extra "looksRules".jerseysFree): earned by
/// buying jerseys in a normal career, free in a Custom world, unless the rule says otherwise
pub fn jerseys_free(c: &Career) -> bool {
    c.extra.get("looksRules").and_then(|r| r.get("jerseysFree")).and_then(|v| v.as_bool()).unwrap_or_else(|| super::budget::custom_world(c))
}

/// Personal awards belong to the player who earned them and leave with him (seen on his new
/// clan); everything else (cups, LANs, rivalry plaques, jerseys, sponsors) stays with the clan
pub const PERSONAL: &[&str] = &["gun_engrave", "mvp_trim", "clutch_decal"];

fn personal(l: &Value) -> bool {
    l["kind"].as_str().is_some_and(|k| PERSONAL.contains(&k))
}

/// The clan a personal award's owner plays for now ("" when he's gone from the career)
fn owner_clan(c: &Career, l: &Value) -> String {
    l["who"].as_str().and_then(|w| c.player(w)).map(|p| p.clan.clone()).unwrap_or_default()
}

/// Your clan's looks: the clan's own, and personal awards of players still with you
pub fn mine(c: &Career) -> Vec<Value> {
    list(c).into_iter().filter(|l| !personal(l) || owner_clan(c, l) == c.clan.id || l["who"] == json!("you")).collect()
}

/// The trophy cabinet's "former members" shelf: personal awards that left with their players
pub fn former(c: &Career) -> Vec<Value> {
    list(c)
        .into_iter()
        .filter(|l| personal(l) && l["who"] != json!("you") && owner_clan(c, l) != c.clan.id)
        .map(|mut l| {
            let clan = owner_clan(c, &l);
            l["nowAt"] = json!(clan);
            l["nowAtName"] = json!(if clan.is_empty() { String::new() } else { c.clan_name(&clan) });
            l
        })
        .collect()
}

/// Buys jerseys or the server pack from the fund
pub fn buy(c: &mut Career, what: &str) -> Result<(), String> {
    let (cost, id, kind) = match what {
        "jerseys" => (JERSEYS, "jerseys", "jersey_patch"),
        "serverPack" => (SERVER_PACK, "serverPack", "server_pack"),
        _ => return Err(crate::i18n::Msg::new("career.noSuchGear", "That isn't in the shop.").en()),
    };
    if has(c, id) {
        return Err(crate::i18n::Msg::new("career.hasLook", "Your clan already has that.").en());
    }
    if c.fund < cost {
        return Err(crate::i18n::Msg::new("career.fundShort", "The clan fund doesn't have that much.").en());
    }
    c.fund -= cost;
    super::money::ledger(c, json!({"key": "more.money.looks", "item": what, "amount": -cost}));
    earn(c, id, kind, "", json!({}));
    let who = super::story::voice(c, "leek", "joker");
    super::story::say(c, "#clan", &who, &format!("more.irc.bought.{what}"), json!({}), "");
    Ok(())
}

/// The sponsor patch follows the sponsor: on while one pays (size by division), gone when not
pub fn sync_sponsor(c: &mut Career) {
    let div = c.league.as_ref().map(|s| s.division.clone()).filter(|d| !d.is_empty()).unwrap_or_else(|| "open".into());
    // (the division's sponsor while it pays: one that pulled out takes its patch with it, money.rs)
    let who = super::money::current_sponsor(c).map(|(w, _)| w.to_string()).or_else(|| super::money::comeback(c).map(|(w, _)| w)).or_else(|| super::rep::local_sponsor(c));
    for l in list(c).iter().filter(|l| l["kind"] == json!("sponsor_patch") && !l["gone"].as_bool().unwrap_or(false)) {
        if Some(l["args"]["who"].as_str().unwrap_or("")) != who.as_deref() || l["args"]["div"] != json!(div) {
            lose(c, l["id"].as_str().unwrap_or(""));
        }
    }
    if let Some(w) = who {
        let size = match div.as_str() {
            "invite" => "large",
            "premier" | "main" => "medium",
            _ => "small",
        };
        // (a regional name has spaces and any script: its id by a hash, rep.rs local_names)
        let slug = if w.bytes().all(|b| b.is_ascii_alphanumeric()) { w.clone() } else { format!("l{:08x}", w.bytes().fold(2166136261u32, |h, b| (h ^ b as u32).wrapping_mul(16777619))) };
        earn(c, &format!("sponsor_{slug}_{div}"), "sponsor_patch", "", json!({"who": w, "div": div, "size": size}));
    }
}

/// Kills a player made with a gun over the whole career (your clan's results)
pub fn kills_with(c: &Career, who: &str, gun: &str) -> u32 {
    let Some(name) = c.player(who).map(|p| p.name.clone()) else { return 0 };
    c.nights.iter().filter_map(|n| n.result.as_ref()).map(|o| o.kills.iter().filter(|k| k.by == name && k.gun == gun).count() as u32).sum()
}

/// After a night: engravings, clutch decals, the season MVP's trim
pub fn after_night(c: &mut Career, n: &super::save::Night, o: &super::save::Outcome) {
    let me = c.clan.id.clone();
    let ours: Vec<(String, String, String)> = c.players.iter().filter(|p| p.clan == me).map(|p| (p.id.clone(), p.gun.clone(), p.name.clone())).collect();
    for (id, gun, name) in &ours {
        if !has(c, &format!("engrave_{id}_{gun}")) && kills_with(c, id, gun) >= ENGRAVE_AT {
            earn(c, &format!("engrave_{id}_{gun}"), "gun_engrave", id, json!({"gun": gun, "name": name, "kills": ENGRAVE_AT}));
            super::story::say(c, "#clan", id, "more.irc.engraved", json!({"gun": gun}), &n.id);
        }
    }
    if n.kind == "match" || n.kind == "lan" || n.kind == "cup" {
        for r in o.log.iter().filter(|r| r.w == 0 && r.vs >= 3 && !r.clutch.is_empty()) {
            if let Some((id, gun, _)) = ours.iter().find(|x| x.2 == r.clutch) {
                if earn(c, &format!("clutch_{id}"), "clutch_decal", id, json!({"gun": gun, "vs": r.vs})) {
                    super::story::say(c, "#clan", id, "more.irc.clutchDecal", json!({"vs": r.vs}), &n.id);
                }
            }
        }
    }
    // the season's MVP, once its league is over
    if let Some(s) = c.league.as_ref().filter(|s| !s.ended.is_empty()) {
        let key = format!("mvp_{}_{}", s.name, c.year);
        if !list(c).iter().any(|l| l["args"]["season"] == json!(key)) {
            let mut best: Option<(String, f32)> = None;
            for (id, _, _) in &ours {
                let lines: Vec<&super::save::Line> = c.nights.iter().filter(|x| x.kind == "match").filter_map(|x| x.result.as_ref()).flat_map(|o| o.teams[0].iter().filter(|l| &l.id == id)).collect();
                if lines.len() >= 3 {
                    let r = lines.iter().map(|l| super::people::rating(l)).sum::<f32>() / lines.len() as f32;
                    if best.as_ref().is_none_or(|b| r > b.1) {
                        best = Some((id.clone(), r));
                    }
                }
            }
            if let Some((id, _)) = best {
                earn(c, &format!("mvp_{id}_{key}"), "mvp_trim", &id, json!({"season": key}));
            }
        }
    }
}

/// What Skin Studio should make for each unlock (tools/playerskins.rs `make_skin`): the target, the sticker's place and size, what the sticker shows (the clan
/// crest, a text the UI renders with `textSticker()`, or a trophy mark) and the `earned` label.
/// Unlocks without a skin yet (`skin` empty) and not gone are the ones still to make; gone ones
/// with a skin are to delete. Jersey patches on the server's models are the per-night clan patch
/// (`write_clan_model`), not a saved skin.
pub fn skin_plan(c: &Career) -> Vec<Value> {
    let tag = c.clan.tag.clone();
    let mut out = Vec::new();
    for l in mine(c) {
        let id = l["id"].as_str().unwrap_or("").to_string();
        let who = l["who"].as_str().unwrap_or("").to_string();
        let name = c.player(&who).map(|p| p.name.clone()).unwrap_or_default();
        let gun = l["args"]["gun"].as_str().unwrap_or("ak47").to_string();
        let (target, spot, size, show) = match l["kind"].as_str().unwrap_or("") {
            "gun_engrave" => (gun.clone(), "side", 1.0, json!({"text": name, "style": "engrave"})),
            "clutch_decal" => (gun.clone(), "other-side", 0.8, json!({"text": format!("1v{}", l["args"]["vs"].as_u64().unwrap_or(3)), "style": "decal"})),
            // the gun's trim in gold (tools/skintrim.rs) when Loner-Strike knows its trim; else (a
            // Weapon Studio weapon, a model it doesn't know) an MVP sticker, the picture the page draws
            "mvp_trim" => (gun.clone(), "side", 1.0, json!({"text": "MVP", "style": "gold", "trim": crate::tools::skintrim::has_trim(&gun)})),
            "sponsor_patch" => ("player:clan".to_string(), "arm", if c.league.as_ref().is_some_and(|s| s.division != "open") { 1.0 } else { 0.7 }, json!({"text": super::rep::local_display(l["args"]["who"].as_str().unwrap_or("")), "style": "sponsor"})),
            "lan_gold" | "lan_silver" => ("player:clan".to_string(), "back", 0.6, json!({"crest": true, "star": l["kind"] == json!("lan_gold") , "style": "star"})),
            _ => continue,
        };
        let label = match l["kind"].as_str().unwrap_or("") {
            "gun_engrave" => format!("{name}'s engraved {gun}"),
            "clutch_decal" => format!("{name}'s clutch decal"),
            "mvp_trim" => format!("{name}, season MVP"),
            "sponsor_patch" => format!("[{tag}] sponsor patch"),
            _ => format!("[{tag}] LAN star"),
        };
        // (a clan patch: one skin per stock model the clan can wear; make_skin takes real models)
        let targets: Vec<String> = if target == "player:clan" { player_models(c).iter().map(|m| format!("player:{m}")).collect() } else { vec![target] };
        for t in targets {
            out.push(json!({"unlock": id, "target": &t, "spot": spot, "size": size, "opacity": 1.0, "show": show, "skin": skin_of(&l, &t), "gone": l["gone"].clone(),
                "earned": {"source": "career", "unlock": id, "label": label, "career": c.id}}));
        }
    }
    out
}

/// The stock player models of the career's game (Condition Zero adds spetsnaz and militia)
pub fn player_models(c: &Career) -> Vec<&'static str> {
    let cz = c.game == "czero";
    ["urban", "gsg9", "sas", "gign", "spetsnaz", "terror", "leet", "arctic", "guerilla", "militia"].into_iter().filter(|m| cz || !matches!(*m, "spetsnaz" | "militia")).collect()
}

/// The saved skin made for an unlock on a target ("" when none yet). A clan patch has one per
/// stock model ("skins": {target: id}); "skin" is the older single one.
fn skin_of(l: &Value, target: &str) -> Value {
    l["skins"].get(target).filter(|v| v.as_str().is_some_and(|s| !s.is_empty())).cloned().unwrap_or_else(|| l["skin"].clone())
}

/// Skin Studio made the skin for an unlock on a target: its id kept, so it's made once ("" clears it)
pub fn set_skin(c: &mut Career, unlock: &str, target: &str, skin: &str) {
    if let Some(a) = c.extra.get_mut("looks").and_then(|v| v.as_array_mut()) {
        for l in a.iter_mut().filter(|l| l["id"] == json!(unlock)) {
            if !l["skins"].is_object() {
                l["skins"] = json!({});
            }
            if skin.is_empty() {
                l["skins"].as_object_mut().map(|m| m.remove(target));
                if l["skin"].is_string() {
                    l["skin"] = json!("");
                }
            } else {
                l["skins"][target] = json!(skin);
            }
        }
    }
}

/// The saved skins to delete: (unlock, target, skin id) of looks that are gone, or personal
/// awards that left with their player
pub fn skins_to_delete(c: &Career) -> Vec<(String, String, String)> {
    let ours: Vec<String> = mine(c).iter().filter(|l| !l["gone"].as_bool().unwrap_or(false)).filter_map(|l| l["id"].as_str().map(String::from)).collect();
    let mut out = Vec::new();
    for l in list(c) {
        let id = l["id"].as_str().unwrap_or("").to_string();
        if ours.contains(&id) {
            continue;
        }
        let mut each: Vec<(String, String)> = l["skins"].as_object().map(|m| m.iter().filter_map(|(t, v)| v.as_str().filter(|s| !s.is_empty()).map(|s| (t.clone(), s.to_string()))).collect()).unwrap_or_default();
        if let Some(s) = l["skin"].as_str().filter(|s| !s.is_empty()) {
            each.push((String::new(), s.to_string()));
        }
        out.extend(each.into_iter().map(|(t, s)| (id.clone(), t, s)));
    }
    out
}

/// Whether a saved skin (its .lsskin JSON) is the one this career made for this unlock: Career's
/// mark, this career's id and the unlock's
pub fn made_by(saved: &Value, career: &str, unlock: &str) -> bool {
    let e = &saved["earned"];
    e["source"] == json!("career") && e["career"] == json!(career) && e["unlock"] == json!(unlock) && !career.is_empty() && !unlock.is_empty()
}

/// Forgets an unlock's skin id on a target ("" target: the older single "skin")
fn clear_skin(c: &mut Career, unlock: &str, target: &str) {
    if target.is_empty() {
        if let Some(a) = c.extra.get_mut("looks").and_then(|v| v.as_array_mut()) {
            for l in a.iter_mut().filter(|l| l["id"] == json!(unlock)) {
                l["skin"] = json!("");
            }
        }
    } else {
        set_skin(c, unlock, target, "");
    }
}

/// Skin ids are this computer's own: a career file brought in carries none (save::import)
pub fn strip_skin_ids(c: &mut Career) {
    if let Some(a) = c.extra.get_mut("looks").and_then(|v| v.as_array_mut()) {
        for l in a.iter_mut().filter_map(|l| l.as_object_mut()) {
            l.remove("skin");
            l.remove("skins");
        }
    }
}

/// The Skin Studio adapter (the Trophy cabinet's "Make the skins"): each skin_plan entry with no
/// skin yet gets one made from the sticker picture the page drew for it (`made`: [{unlock,
/// target, png}], png base64 or a data URL), and skins of looks that are gone are deleted.
/// Errors are per skin (a weapon not in the game): reported, the rest goes on.
pub fn sync_skins(g: &crate::game::Game, c: &mut Career, made: &[Value]) -> Value {
    use base64::Engine;
    use crate::tools::playerskins::{delete_skin, make_skin, Spot, StickerSpec};
    let (mut done, mut deleted, mut failed) = (0, 0, Vec::new());
    let read = |id: &str| crate::tools::weaponskins::skin_path(g, id).ok().and_then(|p| crate::tools::weaponskins::read_skin(&p).ok());
    for (unlock, target, skin) in skins_to_delete(c) {
        // (only a skin this career made for this unlock: never one of the player's own, or another
        // career's, whatever ids a career file carries)
        let Some(saved) = read(&skin) else {
            // (already gone from Skin Studio, deleted there by hand: the id is forgotten)
            clear_skin(c, &unlock, &target);
            continue;
        };
        if !made_by(&saved, &c.id, &unlock) {
            clear_skin(c, &unlock, &target);
            continue;
        }
        match delete_skin(g, &skin) {
            Ok(()) => deleted += 1,
            Err(e) if crate::tools::weaponskins::skin_path(g, &skin).map(|p| p.exists()).unwrap_or(false) => {
                failed.push(json!({"unlock": unlock, "target": target, "error": e}));
                continue;
            }
            Err(_) => {}
        }
        clear_skin(c, &unlock, &target);
    }
    let plan = skin_plan(c);
    for m in made.iter().take(64) {
        let (unlock, target) = (m["unlock"].as_str().unwrap_or(""), m["target"].as_str().unwrap_or(""));
        let Some(p) = plan.iter().find(|p| p["unlock"] == json!(unlock) && p["target"] == json!(target)) else { continue };
        if p["gone"].as_bool().unwrap_or(false) || p["skin"].as_str().is_some_and(|s| !s.is_empty()) {
            continue;
        }
        let fail = |e: String| json!({"unlock": unlock, "target": target, "error": e});
        let name = p["earned"]["label"].as_str().unwrap_or("Earned look").to_string();
        // MVP: the gun's trim recolored gold; the sticker only when that can't be done here
        if p["show"]["trim"] == json!(true) {
            if let Ok(id) = crate::tools::skintrim::make_trim_skin(g, target, &name, crate::tools::skintrim::MVP_GOLD, Some(p["earned"].clone())) {
                set_skin(c, unlock, target, &id);
                done += 1;
                continue;
            }
        }
        let b64 = m["png"].as_str().unwrap_or("");
        let b64 = b64.find(",").filter(|_| b64.starts_with("data:")).map_or(b64, |i| &b64[i + 1..]);
        let Ok(png) = base64::engine::general_purpose::STANDARD.decode(b64.as_bytes()) else {
            failed.push(fail(crate::i18n::Msg::new("career.looks.stickerNotPng", "That sticker picture isn't a PNG.").en()));
            continue;
        };
        let Some(spot) = p["spot"].as_str().and_then(Spot::parse) else { continue };
        let sticker = StickerSpec { png, spot, size: p["size"].as_f64().unwrap_or(1.0) as f32, opacity: p["opacity"].as_f64().unwrap_or(1.0) as f32 };
        match make_skin(g, target, &name, &[sticker], Some(p["earned"].clone())) {
            Ok(id) => {
                set_skin(c, unlock, target, &id);
                done += 1;
            }
            Err(e) => failed.push(fail(e)),
        }
    }
    json!({"made": done, "deleted": deleted, "failed": failed})
}

/// What a rival clan shows (generated, no state): a jersey patch from Main up or when seeded, its
/// division's sponsor, trophies it won with you watching (rivalry moments aside)
pub fn rival(c: &Career, clan: &str) -> Value {
    let div = c.league.as_ref().map(|s| s.division.clone()).unwrap_or_default();
    let seeded = clan.bytes().fold(5u32, |h, b| h.wrapping_mul(31) ^ b as u32) % 2 == 0;
    let sponsor = super::money::sponsor(&div).map(|(w, _)| w);
    // (personal awards earned with you, on players who play for them now)
    let personal: Vec<Value> = list(c).into_iter().filter(|l| personal(l) && owner_clan(c, l) == clan).collect();
    json!({"jersey": seeded || div != "open", "sponsor": sponsor, "champion": c.league.as_ref().and_then(|s| s.extra.get("champion")).and_then(|v| v.as_str()) == Some(clan), "personal": personal})
}

pub fn view(c: &Career) -> Value {
    let me = &c.clan.id;
    let near: Vec<Value> = c.players.iter().filter(|p| &p.clan == me && !has(c, &format!("engrave_{}_{}", p.id, p.gun))).map(|p| json!({"who": p.id, "gun": p.gun, "kills": kills_with(c, &p.id, &p.gun), "need": ENGRAVE_AT})).collect();
    json!({"unlocks": mine(c), "former": former(c), "skins": skin_plan(c), "jerseysFree": jerseys_free(c), "jerseys": JERSEYS, "serverPack": SERVER_PACK, "progress": near, "rivals": c.others.iter().map(|o| json!({"clan": o.id, "looks": rival(c, &o.id)})).collect::<Vec<_>>()})
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::career::save::{Kill, Night, Outcome, Round};

    #[test]
    fn skins_per_target_made_once_and_deleted_when_gone() {
        let mut c = crate::career::new_career("looks-skins", "cstrike", 1);
        // a LAN star: one skin per stock model of the game (no Condition Zero ones in 1.6)
        earn(&mut c, "lan1", "lan_gold", "", json!({}));
        let plan = skin_plan(&c);
        assert_eq!(plan.len(), 8, "{plan:?}");
        assert!(plan.iter().all(|p| p["unlock"] == "lan1" && p["skin"].is_null() && p["spot"] == "back" && p["earned"]["source"] == "career"));
        assert!(!plan.iter().any(|p| p["target"] == "player:spetsnaz"));
        set_skin(&mut c, "lan1", "player:gign", "s1");
        let plan = skin_plan(&c);
        assert_eq!(plan.iter().filter(|p| p["skin"] == "s1").count(), 1, "each model its own");
        assert_eq!(plan.iter().find(|p| p["target"] == "player:gign").unwrap()["skin"], "s1");
        assert!(skins_to_delete(&c).is_empty(), "still earned");
        // a sponsor patch that left: its skin is to delete, then cleared
        earn(&mut c, "sp1", "sponsor_patch", "", json!({"who": "x"}));
        set_skin(&mut c, "sp1", "player:sas", "s2");
        lose(&mut c, "sp1");
        assert_eq!(skins_to_delete(&c), [("sp1".to_string(), "player:sas".to_string(), "s2".to_string())]);
        set_skin(&mut c, "sp1", "player:sas", "");
        assert!(skins_to_delete(&c).is_empty());
        // an older single "skin" still counts
        if let Some(a) = c.extra.get_mut("looks").and_then(|v| v.as_array_mut()) {
            a.iter_mut().find(|l| l["id"] == "sp1").unwrap()["skin"] = json!("old");
        }
        assert_eq!(skins_to_delete(&c), [("sp1".to_string(), String::new(), "old".to_string())]);
    }

    #[test]
    fn a_career_file_never_deletes_skins_it_didnt_make() {
        // a hostile career file: a gone look pointing at the player's own skin and another career's
        let mut c = crate::career::new_career("looks-hostile", "cstrike", 1);
        earn(&mut c, "sp1", "sponsor_patch", "", json!({"who": "x"}));
        set_skin(&mut c, "sp1", "player:sas", "my-own-skin");
        set_skin(&mut c, "sp1", "player:gign", "other-career-skin");
        set_skin(&mut c, "sp1", "player:gsg9", "ours");
        lose(&mut c, "sp1");
        let own = json!({"name": "Mine", "weapon": "player:sas"});
        let other = json!({"earned": {"source": "career", "career": "someone-else", "unlock": "sp1"}});
        let ours = json!({"earned": {"source": "career", "career": c.id, "unlock": "sp1"}});
        assert!(!made_by(&own, &c.id, "sp1") && !made_by(&other, &c.id, "sp1"));
        assert!(made_by(&ours, &c.id, "sp1") && !made_by(&ours, &c.id, "sp2"));
        let deletable: Vec<String> = skins_to_delete(&c).into_iter().filter(|(u, _, s)| made_by(match s.as_str() { "my-own-skin" => &own, "other-career-skin" => &other, _ => &ours }, &c.id, u)).map(|(_, _, s)| s).collect();
        assert_eq!(deletable, ["ours"], "only the one this career made");
        // brought in through a career file: no skin ids at all
        let text = serde_json::to_string(&json!({"format": "lscareer", "version": 1, "career": c})).unwrap();
        let (got, _) = crate::career::save::import(&text, "imported1").unwrap();
        assert!(list(&got).iter().all(|l| l.get("skin").is_none() && l.get("skins").is_none()), "{:?}", list(&got));
        assert!(skins_to_delete(&got).is_empty());
    }

    #[test]
    fn unlocks_from_fund_play_and_sponsors() {
        let mut c = crate::career::new_career("looks1", "cstrike", 1);
        c.fund = 50;
        assert!(!jersey_patch(&c));
        buy(&mut c, "jerseys").unwrap();
        assert!(jersey_patch(&c) && c.fund == 30);
        assert!(buy(&mut c, "jerseys").is_err());
        assert!(buy(&mut c, "serverPack").is_ok());
        assert!(buy(&mut c, "nonsense").is_err());
        // 500 kills with his gun: engraved
        let me = c.clan.id.clone();
        let p = c.players.iter().find(|p| p.clan == me).unwrap().clone();
        let kills: Vec<Kill> = (0..ENGRAVE_AT).map(|_| Kill { by: p.name.clone(), gun: p.gun.clone(), ..Default::default() }).collect();
        let o = Outcome { kills, log: vec![Round { w: 0, vs: 3, clutch: p.name.clone(), ..Default::default() }], ..Default::default() };
        let n = Night { id: "w1".into(), kind: "match".into(), state: "done".into(), result: Some(o.clone()), ..Default::default() };
        c.nights.push(n.clone());
        after_night(&mut c, &n, &o);
        assert!(has(&c, &format!("engrave_{}_{}", p.id, p.gun)));
        assert!(has(&c, &format!("clutch_{}", p.id)));
        // a sponsor patch comes and goes with the sponsor
        if let Some(s) = c.league.as_mut() {
            s.division = "main".into();
        }
        sync_sponsor(&mut c);
        assert!(list(&c).iter().any(|l| l["kind"] == json!("sponsor_patch") && l["gone"].is_null()));
        if let Some(s) = c.league.as_mut() {
            s.division = "open".into();
        }
        sync_sponsor(&mut c);
        assert!(list(&c).iter().filter(|l| l["kind"] == json!("sponsor_patch")).all(|l| l["gone"] == json!(true)));
        // he leaves: his engraving and decal go with him (the former members' shelf, and on his
        // new clan); the jerseys stay
        let other = c.others[0].id.clone();
        c.player_mut(&p.id).unwrap().clan = other.clone();
        assert!(!mine(&c).iter().any(|l| l["who"] == json!(p.id)));
        assert_eq!(former(&c).len(), 2);
        assert_eq!(rival(&c, &other)["personal"].as_array().unwrap().len(), 2);
        assert!(mine(&c).iter().any(|l| l["id"] == json!("jerseys")));
    }

    #[test]
    fn the_mvp_reward_is_a_gold_trim_on_stock_guns() {
        let mut c = crate::career::new_career("looks-mvp", "cstrike", 1);
        let me = c.clan.id.clone();
        let p = c.players.iter().find(|p| p.clan == me).unwrap().id.clone();
        earn(&mut c, "mvp_a", "mvp_trim", &p, json!({"season": "2004", "gun": "awp"}));
        earn(&mut c, "mvp_b", "mvp_trim", &p, json!({"season": "2005", "gun": "custom:gb7_disc"}));
        let plan = skin_plan(&c);
        let of = |u: &str| plan.iter().find(|x| x["unlock"] == u).unwrap().clone();
        // a stock gun: its trim recolored gold (still with the MVP sticker as the fallback picture)
        assert_eq!((of("mvp_a")["target"].as_str(), of("mvp_a")["show"]["trim"].as_bool()), (Some("awp"), Some(true)));
        // a Weapon Studio gun: the sticker, as before
        assert_eq!(of("mvp_b")["show"]["trim"], json!(false));
        assert_eq!(of("mvp_b")["show"]["text"], "MVP");
    }

    #[test]
    fn jerseys_free_only_in_a_custom_world_by_default() {
        let mut c = crate::career::new_career("looks2", "cstrike", 1);
        assert!(!jersey_patch(&c));
        c.extra.insert("customWorld".into(), json!(true));
        assert!(jersey_patch(&c));
        c.extra.insert("looksRules".into(), json!({"jerseysFree": false}));
        assert!(!jersey_patch(&c));
    }
}
