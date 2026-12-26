//! "Send my classes to…" (Class Studio): the player's own classes, with their player models,
//! sounds and sprites, go to servers of theirs as one marked block (`own:classes`) in the
//! server's classes.ini (the creatures' block format, tools/creaturepack.rs), and the custom
//! weapons they name go with them as the block `own:classes` in the server's weapons.ini
//! (weaponsend::carry_used: their files, logic and the creature types they spawn). The server's
//! own sections stay as they are; a file the server has, different, stays the server's. Servers
//! on another computer get it in their local copy, then the usual upload.
//!
//! - `GET  /api/tools/classes/servers` → {servers: [{id, name, remote, game, sameGame,
//!   classes: [{name, state: current|changed|missing|theirs|gone}]}]}
//! - `POST /api/tools/classes/send` {servers: [id], classes: [name], remove: [name], modes: also turn them on there} →
//!   {ok, message, results: [{id, name, ok, error?, types, kept, skipped, weapons, sent, removed, classes,
//!   modes: [turned on in], modesOff: [taken out of]}]}

use super::classes::{self, FILE_REL};
use super::creaturepack as cp;
use super::modelists::{self, Kind};
use super::{blocking, json_answer, Fail};
use crate::i18n::Msg;
use crate::server::Shared;
use axum::extract::{Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// The block the player's own classes go in on a server (and the weapons they carry, in its
/// weapons.ini).
pub const ID: &str = "own:classes";

/// (UTF-8 since 1.2, with Latin-1 lines from before: sys::game_text)
fn read_latin1(p: &Path) -> String {
    std::fs::read(p).map(|b| crate::sys::game_text(&b)).unwrap_or_default()
}

/// Each section's text by name (header to the next header), several of one name joined.
pub fn sections(text: &str) -> BTreeMap<String, String> {
    let mut out: BTreeMap<String, String> = BTreeMap::new();
    let mut cur: Option<String> = None;
    for line in text.split_inclusive('\n') {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix('[') {
            let n = rest.split(']').next().unwrap_or("").trim().to_ascii_lowercase();
            cur = classes::valid_name(&n).then_some(n);
        }
        if let Some(n) = &cur {
            let s = out.entry(n.clone()).or_default();
            s.push_str(line.trim_end_matches(['\r', '\n']));
            s.push('\n');
        }
    }
    out
}

/// The player's own classes on this computer (their part of classes.ini, not installed blocks).
pub fn own(local_game: &Path) -> BTreeMap<String, String> {
    sections(&cp::split_blocks(&read_latin1(&local_game.join(FILE_REL))).0)
}

/// What one server has of the player's classes: [{name, state}].
pub fn status(local_game: &Path, server_game: &Path) -> Vec<Value> {
    let mine = own(local_game);
    let (user, blocks) = cp::split_blocks(&read_latin1(&server_game.join(FILE_REL)));
    let theirs = sections(&user);
    let sent = blocks.iter().find(|b| b.id == ID).map(|b| sections(&b.body)).unwrap_or_default();
    let mut out: Vec<Value> = Vec::new();
    for (n, body) in &mine {
        let state = if theirs.contains_key(n) {
            "theirs"
        } else {
            match sent.get(n) {
                Some(b) if b == body => "current",
                Some(_) => "changed",
                None => "missing",
            }
        };
        out.push(json!({"name": n, "state": state}));
    }
    for n in sent.keys().filter(|n| !mine.contains_key(*n)) {
        out.push(json!({"name": n, "state": "gone"}));
    }
    out
}

/// Puts the classes `want` names on a server as the block `id`, in place of the one it had,
/// copied from this computer's game with the files the server doesn't have, and the custom
/// weapons they name (weapons.ini block `id`). A class the server's own part defines is the
/// server's and isn't added.
pub fn carry(local_game: &Path, server_game: &Path, id: &str, want: &BTreeSet<String>) -> Result<Value, String> {
    if !cp::valid_id(id) {
        return Err(Msg::new("tools.classes.send.badId", "That can't be named in classes.ini.").en());
    }
    let mine = own(local_game);
    let (server_user, _) = cp::split_blocks(&read_latin1(&server_game.join(FILE_REL)));
    let theirs = sections(&server_user);
    drop_used(server_game, id)?;
    let mut names: Vec<String> = Vec::new();
    let mut skipped: Vec<String> = Vec::new();
    let mut body = String::new();
    let mut files: Vec<String> = Vec::new();
    let mut used: BTreeSet<String> = BTreeSet::new();
    for n in want {
        let Some(s) = mine.get(n) else { continue };
        if theirs.contains_key(n) {
            skipped.push(n.clone());
            continue;
        }
        names.push(n.clone());
        body.push_str(s);
        for c in classes::parse(s) {
            used.extend(c.custom_weapons());
            for f in super::classkind::files_of(&c, local_game) {
                if !files.iter().any(|x| x.eq_ignore_ascii_case(&f)) {
                    files.push(f);
                }
            }
        }
    }
    // the custom weapons they name, as the same block in weapons.ini (none: that block goes)
    let weapons_v = super::weaponsend::carry_used(local_game, server_game, id, &used)?;
    if names.is_empty() {
        return Ok(json!({"types": [], "skipped": skipped, "weapons": weapons_v["types"]}));
    }
    let (wrote, kept) = copy_files(local_game, server_game, &files)?;
    add_block(server_game, id, &names, &files, &wrote, &body, &crate::i18n::Msg::new("tools.classes.history.sendYours", "Add your classes to a server").en())?;
    carry_creatures(local_game, server_game, id, &body)?;
    Ok(json!({"types": names, "kept": kept, "skipped": skipped, "weapons": weapons_v["types"], "weaponsKept": weapons_v["kept"]}))
}

/// Takes the classes block `id` off a server, with the weapons that went with it.
pub fn drop_all(server_game: &Path, id: &str) -> Result<(), String> {
    drop_used(server_game, id)?;
    super::weaponsend::drop_block(server_game, id)
}

/// Takes the classes block `id` off a server, with the creature types only they brought (the
/// weapons that went with them are their own block: weaponsend).
pub fn drop_used(server_game: &Path, id: &str) -> Result<(), String> {
    super::classkind::drop_block(server_game, id)?;
    match creature_block_id(id) {
        Some(cid) => cp::uninstall_pack(server_game, &cid).map(|_| ()),
        None => Ok(()),
    }
}

/// The creatures.ini block the creature types carried classes spawn go in.
fn creature_block_id(id: &str) -> Option<String> {
    let c = format!("classes.{id}");
    cp::valid_id(&c).then_some(c)
}

/// The creature types the classes in `body` spawn, onto a server as their own block (none: that
/// block goes). Returns the types put there.
fn carry_creatures(local_game: &Path, server_game: &Path, id: &str, body: &str) -> Result<Value, String> {
    let Some(cid) = creature_block_id(id) else { return Ok(json!([])) };
    let types: BTreeSet<String> = classes::parse(body).iter().flat_map(|c| c.creature_types()).collect();
    let game = server_game.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "cstrike".into());
    Ok(super::creaturesrv::carry_types(local_game, &game, server_game, &cid, &types, "player classes' creatures")?["types"].clone())
}

/// The custom weapons the classes `used` names give, allow or spawn (yours or installed here).
pub fn weapons_of(local_game: &Path, used: &BTreeSet<String>) -> BTreeSet<String> {
    classes::every(local_game).iter().filter(|c| used.contains(&c.name)).flat_map(|c| c.custom_weapons()).collect()
}

/// Puts the classes `used` names on a server as the block `id`, in place of the one it had, for a
/// mode that went there: your own as you have them, installed ones with only the files their
/// package wrote here, and the creature types they spawn. A class the server's own part defines,
/// or another block there brings, isn't added again. (The weapons they name go with the mode's:
/// `weapons_of`.) Nothing to put: the block just goes. Returns {"types", "kept", "skipped"}.
pub fn carry_used(local_game: &Path, server_game: &Path, id: &str, used: &BTreeSet<String>) -> Result<Value, String> {
    if !cp::valid_id(id) {
        return Err(Msg::new("tools.classes.send.badId", "That can't be named in classes.ini.").en());
    }
    let (local_user, local_blocks) = cp::split_blocks(&read_latin1(&local_game.join(FILE_REL)));
    let own = sections(&local_user);
    let (server_user, server_blocks) = cp::split_blocks(&read_latin1(&server_game.join(FILE_REL)));
    let mut there: BTreeSet<String> = sections(&server_user).into_keys().collect();
    there.extend(server_blocks.iter().filter(|b| b.id != id).flat_map(|b| sections(&b.body).into_keys()));
    drop_used(server_game, id)?;
    let (mut names, mut skipped, mut files): (Vec<String>, Vec<String>, Vec<String>) = (vec![], vec![], vec![]);
    let mut body = String::new();
    for n in used.iter().map(|n| n.to_ascii_lowercase()) {
        if there.contains(&n) {
            skipped.push(n);
            continue;
        }
        let (s, wrote) = if let Some(s) = own.get(&n) {
            (s.clone(), None)
        } else if let Some(b) = local_blocks.iter().find(|b| sections(&b.body).contains_key(&n)) {
            (sections(&b.body).remove(&n).unwrap_or_default(), Some(&b.wrote))
        } else {
            // (not on this computer: the mode plays without it, as here)
            continue;
        };
        for f in classes::parse(&s).iter().flat_map(|c| super::classkind::files_of(c, local_game)) {
            let theirs = wrote.is_none_or(|w| w.iter().any(|x| x.eq_ignore_ascii_case(&f)));
            if theirs && !files.iter().any(|x| x.eq_ignore_ascii_case(&f)) {
                files.push(f);
            }
        }
        body.push_str(&s);
        names.push(n);
    }
    if names.is_empty() {
        return Ok(json!({"types": [], "skipped": skipped}));
    }
    let (wrote, kept) = copy_files(local_game, server_game, &files)?;
    add_block(server_game, id, &names, &files, &wrote, &body, &crate::i18n::Msg::new("tools.classes.history.sendPlayerClasses", "Add player classes to a server").en())?;
    let creatures = carry_creatures(local_game, server_game, id, &body)?;
    Ok(json!({"types": names, "kept": kept, "skipped": skipped, "creatures": creatures}))
}

/// Copies files to a server where it has none: (the ones copied, the ones it has different).
/// R-058: weaponsend::copy_new's way, so a link at the destination (even one pointing nowhere) is
/// never written through, and a copy that fails takes back what this one wrote.
fn copy_files(local_game: &Path, server_game: &Path, files: &[String]) -> Result<(Vec<String>, Vec<String>), String> {
    super::weaponsend::copy_new(local_game, server_game, files, None)
}

/// Adds a block of classes to a server's classes.ini.
fn add_block(server_game: &Path, id: &str, names: &[String], files: &[String], wrote: &[String], body: &str, why: &str) -> Result<(), String> {
    let p = server_game.join(FILE_REL);
    let (user, mut blocks) = cp::split_blocks(&read_latin1(&p));
    let b = format!(
        "; >>> from {id}\n; types: {}\n{}{}{}; <<< end {id}\n",
        names.join(" "),
        if files.is_empty() { String::new() } else { format!("; files: {}\n", files.join(" ")) },
        if wrote.is_empty() { String::new() } else { format!("; wrote: {}\n", wrote.join(" ")) },
        body
    );
    let (_, mut new) = cp::split_blocks(&b);
    new.iter_mut().for_each(|b| b.note_sums(server_game, wrote));
    blocks.append(&mut new);
    super::classkind::write_ini(&p, &cp::join_blocks(&user, &blocks), why)
}

/// Puts `add` on a server and takes `remove` off, keeping (and bringing up to date) the rest of
/// what was sent before.
pub fn send(local_game: &Path, server_game: &Path, add: &[String], remove: &[String]) -> Result<Value, String> {
    let mine = own(local_game);
    for n in add {
        if !mine.contains_key(&n.to_ascii_lowercase()) {
            return Err(Msg::new("tools.classes.send.notYours", "{{name}} isn't one of your classes.").arg("name", n).en());
        }
    }
    let (_, blocks) = cp::split_blocks(&read_latin1(&server_game.join(FILE_REL)));
    let before: BTreeSet<String> = blocks.iter().find(|b| b.id == ID).map(|b| sections(&b.body).into_keys().collect()).unwrap_or_default();
    let drop: BTreeSet<String> = remove.iter().map(|n| n.to_ascii_lowercase()).collect();
    let mut want: BTreeSet<String> = before.into_iter().filter(|n| mine.contains_key(n)).collect();
    want.extend(add.iter().map(|n| n.to_ascii_lowercase()));
    want.retain(|n| !drop.contains(n));
    let mut v = if want.is_empty() {
        drop_all(server_game, ID)?;
        json!({"types": []})
    } else {
        carry(local_game, server_game, ID, &want)?
    };
    if let Value::Object(o) = &mut v {
        o.insert("sent".into(), json!(want.iter().filter(|n| add.iter().any(|a| a.eq_ignore_ascii_case(n))).collect::<Vec<_>>()));
        o.insert("removed".into(), json!(drop.iter().collect::<Vec<_>>()));
    }
    Ok(v)
}

/// What a send turns on and takes out in the server's mode lists: the ones sent that get there (not
/// one the server has its own of), and the ones that aren't on it any more after it.
fn listed(local_game: &Path, server_game: &Path, add: &[String], remove: &[String]) -> (Vec<String>, Vec<String>) {
    let mine = own(local_game);
    let (user, blocks) = cp::split_blocks(&read_latin1(&server_game.join(FILE_REL)));
    let theirs = sections(&user);
    let low = |l: &[String]| -> BTreeSet<String> { l.iter().map(|n| n.to_ascii_lowercase()).collect() };
    let (add, drop) = (low(add), low(remove));
    let (mut before, mut others): (BTreeSet<String>, BTreeSet<String>) = (BTreeSet::new(), theirs.keys().cloned().collect());
    for b in &blocks {
        let set = if b.id == ID { &mut before } else { &mut others };
        set.extend(sections(&b.body).into_keys());
    }
    let stays = |n: &String| mine.contains_key(n) && !theirs.contains_key(n) && !drop.contains(n);
    let on = add.iter().filter(|n| stays(*n)).cloned().collect();
    let off = before.union(&drop).filter(|n| !others.contains(*n) && !((before.contains(*n) || add.contains(*n)) && stays(*n))).cloned().collect();
    (on, off)
}

/// `send`, and the server's mode lists after it: with `modes`, what's sent is turned on there in the
/// modes it's on in here; what isn't there any more comes out of them. `planned`: what the question
/// said it would do to them (modelists::plan); when that isn't so any more, nothing is sent.
pub fn send_listed(local_game: &Path, server_game: &Path, add: &[String], remove: &[String], modes: bool, planned: Option<&str>) -> Result<Value, String> {
    let (on, off) = listed(local_game, server_game, add, remove);
    let on = if modes { on } else { vec![] };
    let (now, _) = modelists::plan(local_game, server_game, Kind::Classes, &on, &off);
    if planned.is_some_and(|p| p != now) {
        return Err(modelists::moved_on());
    }
    let mut v = send(local_game, server_game, add, remove)?;
    modelists::finish(&mut v, local_game, server_game, Kind::Classes, &on, &off, &now);
    Ok(v)
}

// ---- routes -----------------------------------------------------------------------------------

fn forbidden() -> Response {
    (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"}))).into_response()
}

fn source(st: &Shared) -> Result<std::sync::Arc<crate::game::Game>, Fail> {
    let g = st.local_game().ok_or_else(|| Fail::new(StatusCode::OK, "Set up the game on this computer first."))?;
    if g.remote.is_some() {
        return Err(Fail::new(StatusCode::OK, Msg::new("tools.classes.send.pickOwn", "Pick your own game or a server on this computer in Class Studio first.").en()));
    }
    Ok(g)
}

fn targets(g: &crate::game::Game) -> Vec<crate::servers::Entry> {
    crate::servers::load().into_iter().filter(|e| e.ready && !crate::steam::same_dir(&e.dir.join(&e.game), &g.dir)).collect()
}

async fn api_servers(State(st): State<Shared>) -> Response {
    json_answer(
        blocking(move || {
            let g = source(&st)?;
            let list: Vec<Value> = targets(&g)
                .iter()
                .map(|e| {
                    let game_dir = e.dir.join(&e.game);
                    json!({"id": e.id, "name": e.name, "remote": e.remote.is_some(), "game": e.game, "sameGame": e.game == g.name, "classes": status(&g.dir, &game_dir)})
                })
                .collect();
            Ok(json!({"servers": list}))
        })
        .await,
    )
}

#[derive(Deserialize)]
struct SendReq {
    servers: Vec<String>,
    #[serde(default)]
    classes: Vec<String>,
    #[serde(default)]
    remove: Vec<String>,
    /// turn them on there in the modes they're on in here (a class is off in a mode until its list
    /// names it, and a server on another computer has no Class Studio of its own)
    #[serde(default)]
    modes: bool,
    /// each server's plan, as the question had it (modelists.rs)
    #[serde(default)]
    plans: BTreeMap<String, String>,
}

async fn api_send_preview(State(st): State<Shared>, Query(a): Query<modelists::Ask>) -> Response {
    json_answer(
        blocking(move || {
            let r: modelists::LookReq = serde_json::from_str(&a.q).map_err(|_| Fail::new(StatusCode::BAD_REQUEST, crate::i18n::Msg::new("tools.studioSend.notASend", "That isn't a send.").en()))?;
            let g = source(&st)?;
            let list: Vec<Value> = targets(&g)
                .iter()
                .filter(|e| r.servers.contains(&e.id))
                .map(|e| {
                    let game_dir = e.dir.join(&e.game);
                    let (on, off) = listed(&g.dir, &game_dir, &r.add, &r.remove);
                    modelists::look(&e.id, &e.name, &g.dir, &game_dir, Kind::Classes, if r.modes { &on[..] } else { &[] }, &off)
                })
                .collect();
            Ok(json!({"servers": list}))
        })
        .await,
    )
}

async fn api_send(State(st): State<Shared>, h: HeaderMap, Json(r): Json<SendReq>) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    json_answer(
        blocking(move || {
            let g = source(&st)?;
            if r.servers.is_empty() || (r.classes.is_empty() && r.remove.is_empty()) {
                return Err(Fail::new(StatusCode::OK, Msg::new("tools.classes.send.pick", "Pick a server and a class.").en()));
            }
            let all = targets(&g);
            let mut results: Vec<Value> = Vec::new();
            for id in &r.servers {
                let Some(e) = all.iter().find(|e| e.id == *id) else {
                    results.push(json!({"id": id, "ok": false, "error": Msg::new("tools.classes.send.gone", "That server isn't in your list any more.").en()}));
                    continue;
                };
                let game_dir = e.dir.join(&e.game);
                let mut one = match send_listed(&g.dir, &game_dir, &r.classes, &r.remove, r.modes, r.plans.get(&e.id).map(String::as_str)) {
                    Ok(v) => v,
                    Err(err) => {
                        results.push(json!({"id": e.id, "name": e.name, "ok": false, "error": err}));
                        continue;
                    }
                };
                crate::servers::mark_changed(&e.id);
                let uploaded = if e.remote.is_some() { Some(crate::servers::sync(e, false).map(|_| ())) } else { None };
                if let Value::Object(o) = &mut one {
                    o.insert("id".into(), json!(e.id));
                    o.insert("name".into(), json!(e.name));
                    let list_error = o.get("listError").cloned();
                    o.insert("ok".into(), json!(!matches!(uploaded, Some(Err(_))) && list_error.is_none()));
                    if let Some(err) = list_error {
                        o.insert("error".into(), err);
                    }
                    if let Some(Err(err)) = &uploaded {
                        o.insert("error".into(), json!(Msg::new("tools.classes.send.uploadFailed", "Saved in its copy here, but the upload failed ({{reason}}). It goes up with the next upload.").arg("reason", err).en()));
                    }
                    o.insert("classes".into(), json!(status(&g.dir, &game_dir)));
                }
                results.push(one);
            }
            let good = results.iter().filter(|x| x["ok"] == true).count();
            let removing = r.classes.is_empty();
            let message = match (good, results.len()) {
                (0, _) => if removing { crate::i18n::Msg::new("tools.studioSend.nothingRemoved", "Nothing was removed.") } else { crate::i18n::Msg::new("tools.studioSend.nothingSent", "Nothing was sent.") }.en(),
                (n, t) if n == t && removing => crate::i18n::Msg::plural("tools.studioSend.removedAll", "Removed from {{count}} server. It's gone from the server's next map on.", "Removed from {{count}} servers. It's gone from each server's next map on.").count(n).en(),
                (n, t) if n == t => crate::i18n::Msg::plural("tools.studioSend.sentAll", "Sent to {{count}} server. The server loads it from its next map.", "Sent to {{count}} servers. They load it from their next map.").count(n).en(),
                (n, t) => if removing { crate::i18n::Msg::new("tools.studioSend.removedSome", "Removed from {{done}} of {{total}} servers.") } else { crate::i18n::Msg::new("tools.studioSend.sentSome", "Sent to {{done}} of {{total}} servers.") }.arg("done", n).arg("total", t).en(),
            };
            Ok(json!({"ok": good > 0, "message": message, "results": results}))
        })
        .await,
    )
}

pub fn routes() -> Router<Shared> {
    Router::new().route("/api/tools/classes/servers", get(api_servers)).route("/api/tools/classes/send", post(api_send)).route("/api/tools/classes/send-preview", get(api_send_preview))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// R-058: a link left at a file's place in the server's folder, pointing out of it (even
    /// at nothing yet), is kept and never written through.
    #[test]
    fn a_link_at_the_destination_is_never_written_through() {
        let root = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "clssend-link-").unwrap();
        let (local, server, outside) = (root.join("local"), root.join("server"), root.join("outside"));
        for d in [local.join("models/player/hero"), server.join("models/player/hero"), outside.clone()] {
            std::fs::create_dir_all(d).unwrap();
        }
        std::fs::write(local.join("models/player/hero/hero.mdl"), b"IDST hero").unwrap();
        std::fs::write(local.join("models/player/hero/heroT.mdl"), b"IDST tex").unwrap();
        let link = server.join("models/player/hero/hero.mdl");
        #[cfg(unix)]
        let made = std::os::unix::fs::symlink(outside.join("planted.mdl"), &link).is_ok();
        #[cfg(windows)]
        let made = std::os::windows::fs::symlink_file(outside.join("planted.mdl"), &link).is_ok();
        if !made {
            eprintln!("no symlinks here (Windows without Developer Mode): skipped");
            let _ = std::fs::remove_dir_all(&root);
            return;
        }
        let files = vec!["models/player/hero/hero.mdl".to_string(), "models/player/hero/heroT.mdl".to_string()];
        let (wrote, _) = copy_files(&local, &server, &files).unwrap();
        assert_eq!(wrote, vec!["models/player/hero/heroT.mdl".to_string()]);
        assert!(!outside.join("planted.mdl").exists(), "nothing written outside the server's folder");
        assert!(std::fs::symlink_metadata(&link).unwrap().file_type().is_symlink());
        let _ = std::fs::remove_dir_all(&root);
    }
}
