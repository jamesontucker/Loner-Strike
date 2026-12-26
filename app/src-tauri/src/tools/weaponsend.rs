//! "Send my weapons to…" (Weapon Studio): the player's own custom weapons, with their models,
//! sounds, sprites and HUD entries, go to servers of theirs as one marked block (`own:weapons`)
//! in the server's weapons.ini (the creatures' block format, tools/creaturepack.rs). The server's
//! own sections stay as they are; a file the server has, different, stays the server's. Servers
//! on another computer get it in their local copy, then the usual upload.
//!
//! - `GET  /api/tools/weapons/servers`: the servers, and for each which of the player's weapons
//!   are there (up to date or changed), which are the server's own, which were sent but aren't on
//!   this computer any more.
//! - `POST /api/tools/weapons/send` {servers, weapons, remove, modes}: `modes`, also turn them on there

use super::creaturepack as cp;
use super::modelists::{self, Kind};
use super::weapons::{self, Weapon, FILE_REL};
use super::{blocking, json_answer, Fail};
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

/// The block the player's own weapons go in on a server.
pub const ID: &str = "own:weapons";
const TOOL: &str = "Weapon Studio";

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
            cur = weapons::valid_name(&n).then_some(n);
        }
        // (a note that reads like a block's own (; wrote:, ; sum:, ; <<< end ...) stays out: in a server's
        // block it would say what the block wrote, or end it early)
        if cur.is_some() && is_block_note(t) {
            continue;
        }
        if let Some(n) = &cur {
            let s = out.entry(n.clone()).or_default();
            s.push_str(line.trim_end_matches(['\r', '\n']));
            s.push('\n');
        }
    }
    out
}

/// A comment line in the words a shared block's own notes use (creaturepack::Block).
fn is_block_note(t: &str) -> bool {
    let Some(rest) = t.strip_prefix(';') else { return false };
    let rest = rest.trim_start();
    [">>>", "<<<", "owner:", "types:", "files:", "npc:", "picked:", "wrote:", "sum:", "format:"].iter().any(|k| rest.starts_with(k))
}

/// The player's own weapons on this computer (their part of weapons.ini, not installed blocks).
pub fn own(local_game: &Path) -> BTreeMap<String, String> {
    sections(&cp::split_blocks(&read_latin1(&local_game.join(FILE_REL))).0)
}

/// What one server has of the player's weapons: [{name, state}] (see creaturesend::status).
pub fn status(local_game: &Path, server_game: &Path) -> Vec<Value> {
    let mine = own(local_game);
    let (user, blocks) = cp::split_blocks(&read_latin1(&server_game.join(FILE_REL)));
    let theirs = sections(&user);
    let block = blocks.iter().find(|b| b.id == ID);
    let sent = block.map(|b| sections(&b.body)).unwrap_or_default();
    // (a file the app put there whose copy here changed since: a model replaced under its name)
    let files_changed = |body: &str| {
        let Some(b) = block else { return false };
        weapons::parse(body).iter().flat_map(|w| files_in(w, local_game)).any(|f| {
            b.sums.iter().find(|(k, _)| k.eq_ignore_ascii_case(&f)).is_some_and(|(_, sum)| local_file(local_game, &f).and_then(|p| cp::file_sum(&p)).is_some_and(|here| &here != sum))
        })
    };
    let mut out: Vec<Value> = Vec::new();
    for (n, body) in &mine {
        let state = if theirs.contains_key(n) {
            "theirs"
        } else {
            match sent.get(n) {
                Some(b) if b == body && !files_changed(body) => "current",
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

/// A block's own files as its weapons name them, whole; and the words of any name with a space in
/// it (an old list of files reads those as files of their own: they're someone else's).
pub fn named_files(list: &[Weapon]) -> (Vec<String>, Vec<String>) {
    let named = list.iter().flat_map(files_of).collect();
    let mut pieces: Vec<String> = Vec::new();
    for w in list {
        let one = [&w.model_v, &w.model_p, &w.model_w, &w.proj_model, &w.hud].into_iter().cloned().chain(super::weaponlayer::files(&w.more));
        for f in one.filter(|f| f.trim().contains(char::is_whitespace)) {
            pieces.extend(f.split_whitespace().map(String::from));
        }
    }
    (named, pieces)
}

/// Removes the files a block going (`gone`) wrote: each only when the block's own sections name
/// exactly that file (`named`; never one of `pieces`) or it was noted as it was written, it's still what was written there, it's in
/// its maker's own folder (a block from Community), and no other block (`rest`) needs it. The
/// safety net keeps each first.
pub fn remove_written(dir: &Path, gone: &cp::Block, rest: &[cp::Block], named: &[String], pieces: &[String], tool: &str, why: &str) {
    let has = |list: &[String], f: &str| list.iter().any(|x| x.eq_ignore_ascii_case(f));
    for f in &gone.wrote {
        // (a file whose content was noted was noted whole, one to a line)
        let summed = gone.sums.keys().any(|k| k.eq_ignore_ascii_case(f));
        let whole = (has(named, f) && !has(pieces, f)) || summed;
        if !whole || rest.iter().any(|b| has(&b.files, f)) || (!gone.owner.is_empty() && !super::weaponkind::at_home(f, &gone.owner)) {
            continue;
        }
        // (never a stock file, whatever a block says it wrote; and a block with no maker's folder to
        // keep to (your own, a mode's, a map's) only takes what it noted the content of)
        if crate::fastdl::valves(f) || (gone.owner.is_empty() && !summed) {
            continue;
        }
        // (only a safe path inside the folder)
        let Some(p) = weapons::inside(dir, f) else { continue };
        if p.is_file() && gone.unchanged(f, &p) {
            crate::safety::before(tool, why, &p);
            // (a read-only file too: the block that named it is going)
            crate::sys::make_writable(&p);
            let _ = std::fs::remove_file(&p);
        }
    }
}

/// The files block `gone` wrote that another block of the same maker still needs (it lists them):
/// they become that block's to take away, so the last package using one removes it (they stayed
/// behind for good once the one that wrote them went first). Only what `remove_written` would
/// take, and only while it's still as `gone` wrote it.
pub fn hand_over(dir: &Path, gone: &cp::Block, rest: &mut [cp::Block], named: &[String], pieces: &[String]) {
    let has = |list: &[String], f: &str| list.iter().any(|x| x.eq_ignore_ascii_case(f));
    if gone.owner.is_empty() {
        return;
    }
    for f in &gone.wrote {
        let summed = gone.sums.keys().any(|k| k.eq_ignore_ascii_case(f));
        let whole = (has(named, f) && !has(pieces, f)) || summed;
        if !whole || !super::weaponkind::at_home(f, &gone.owner) || crate::fastdl::valves(f) {
            continue;
        }
        if !weapons::inside(dir, f).is_some_and(|p| p.is_file() && gone.unchanged(f, &p)) {
            continue;
        }
        if let Some(b) = rest.iter_mut().find(|b| b.owner.eq_ignore_ascii_case(&gone.owner) && has(&b.files, f)) {
            if !has(&b.wrote, f) {
                b.wrote.push(f.clone());
                if let Some((k, v)) = gone.sums.iter().find(|(k, _)| k.eq_ignore_ascii_case(f)) {
                    b.sums.insert(k.clone(), v.clone());
                }
            }
        }
    }
}

/// The game files a weapon needs on a server: its models, sounds, sprites and HUD entry.
pub fn files_of(w: &Weapon) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for m in [&w.model_v, &w.model_p, &w.model_w, &w.proj_model, &w.hud] {
        if !m.is_empty() {
            out.push(m.to_string());
        }
    }
    for s in w.snd_fire.split_whitespace().chain(w.snd_reload.split_whitespace()) {
        out.push(format!("sound/{s}"));
    }
    out.extend(super::weaponlayer::files(&w.more));
    if !w.is_item() && !w.is_part() {
        out.push(format!("sprites/weapon_lsw_{}.txt", w.name));
    }
    out.retain(|f| weapons::safe_rel(f));
    out.dedup();
    out
}

/// The files a model `rel` needs beside it in `dir`: its textures file (`<name>T.mdl`) and sequence
/// files (`<name>01.mdl`...), as the game finds them next to it (the asset import brings them).
pub fn companions(dir: &Path, rel: &str) -> Vec<String> {
    if !rel.to_ascii_lowercase().ends_with(".mdl") {
        return vec![];
    }
    let Some(p) = weapons::inside(dir, rel) else { return vec![] };
    let folder = rel.rsplit_once('/').map(|(d, _)| d).unwrap_or("");
    super::editor::importexport::with_companions(&p)
        .into_iter()
        .skip(1)
        .filter_map(|c| c.file_name().map(|n| format!("{folder}/{}", n.to_string_lossy())))
        .filter(|c| weapons::safe_rel(c))
        .collect()
}

/// `files_of`, with each model's companions that `dir` has (they travel with it); a model this
/// computer has only in the downloads folder (a server sent it) takes the texture and sequence files
/// its header names from there.
pub fn files_in(w: &Weapon, dir: &Path) -> Vec<String> {
    let mut out = files_of(w);
    for m in out.clone() {
        let mut with: Vec<String> = companions(dir, &m);
        if !weapons::inside(dir, &m).is_some_and(|p| p.is_file()) {
            if let Some(src) = downloaded(dir, &m) {
                let folder = m.rsplit_once('/').map(|(d, _)| d).unwrap_or("");
                with.extend(super::assetimport::model_companions(&src).into_iter().filter_map(|c| c.file_name().map(|n| format!("{folder}/{}", n.to_string_lossy()))).filter(|c| weapons::safe_rel(c)));
            }
        }
        for c in with {
            if !out.iter().any(|x| x.eq_ignore_ascii_case(&c)) {
                out.push(c);
            }
        }
    }
    out
}

/// A file this computer has only in a downloads folder beside the game (`<game>_downloads`, or
/// cstrike_downloads for Condition Zero): a model a server sent when the player joined it, which
/// the picker lists. Only for a real game folder (one with valve/ beside it), never a stock file.
pub fn downloaded(game_dir: &Path, rel: &str) -> Option<std::path::PathBuf> {
    let hl = game_dir.parent()?;
    if !hl.join("valve").is_dir() || crate::fastdl::valves(rel) {
        return None;
    }
    let game = game_dir.file_name()?.to_string_lossy().to_string();
    let mut dirs = vec![format!("{game}_downloads")];
    if game != "cstrike" {
        dirs.push("cstrike_downloads".into());
    }
    dirs.into_iter().find_map(|d| {
        let base = hl.join(d);
        weapons::inside(&base, rel).filter(|p| std::fs::symlink_metadata(p).is_ok_and(|m| m.is_file())).or_else(|| crate::mapcopy::Finder::default().find(&base, rel).filter(|p| std::fs::symlink_metadata(p).is_ok_and(|m| m.is_file()) && p.starts_with(&base)))
    })
}

/// Where a file a weapon names is on this computer: the game's folder, else a downloads folder.
fn local_file(dir: &Path, rel: &str) -> Option<std::path::PathBuf> {
    weapons::inside(dir, rel).filter(|p| p.is_file()).or_else(|| downloaded(dir, rel))
}

/// Packed files (game path → where they go): each model's companions in `dir` go with it, named for
/// where it goes (`v_gun.mdl` → `lsw/gb7/v_gun.mdl` takes `v_gunT.mdl` → `lsw/gb7/v_gunT.mdl`).
pub fn with_companion_pairs(dir: &Path, files: &mut Vec<(String, String)>) {
    let stem = |p: &str| p.to_ascii_lowercase().ends_with(".mdl").then(|| p[..p.len() - 4].to_string());
    for (from, to) in files.clone() {
        let (Some(fstem), Some(tstem)) = (stem(&from), stem(&to)) else { continue };
        for c in companions(dir, &from) {
            let Some(cstem) = stem(&c) else { continue };
            // (xT.mdl, x01.mdl: the model's own name with T or two digits after it)
            let (Some(head), Some(tail)) = (cstem.get(..fstem.len()), cstem.get(fstem.len()..)) else { continue };
            if tail.is_empty() || !head.eq_ignore_ascii_case(&fstem) {
                continue;
            }
            let dest = format!("{tstem}{tail}.mdl");
            if weapons::safe_rel(&dest) && !files.iter().any(|(_, t)| t.eq_ignore_ascii_case(&dest)) {
                files.push((c, dest));
            }
        }
    }
}

/// Copies `files` from `from` to `to` where `to` has none (a different file there is kept, never
/// written over; only files inside both folders, and only what's really a file). (wrote, kept).
/// All or nothing: a copy that fails takes back what this call wrote before it says why.
/// `only`: copy just these (a package's own folders).
pub fn copy_new(from: &Path, to: &Path, files: &[String], only: Option<&dyn Fn(&str) -> bool>) -> Result<(Vec<String>, Vec<String>), String> {
    let mut wrote: Vec<String> = Vec::new();
    let mut kept: Vec<String> = Vec::new();
    let undo = |wrote: &[String]| {
        for rel in wrote {
            if let Some(p) = weapons::inside(to, rel) {
                let _ = std::fs::remove_file(p);
            }
        }
    };
    for rel in files {
        if only.is_some_and(|f| !f(rel)) {
            continue;
        }
        // (from a game folder: a model the player has only in its downloads folder too)
        let (Some(src), Some(dest)) = (weapons::inside(from, rel).filter(|p| p.is_file()).or_else(|| downloaded(from, rel)), weapons::inside(to, rel)) else { continue };
        if !src.is_file() || std::fs::symlink_metadata(&src).map(|m| !m.is_file()).unwrap_or(true) {
            continue;
        }
        // (a link there, even one pointing nowhere, is something there: never written through)
        if std::fs::symlink_metadata(&dest).is_ok() {
            if !crate::archive::same_file(&src, &dest) {
                kept.push(rel.clone());
            }
            continue;
        }
        let done = dest.parent().map_or(Ok(()), |d| std::fs::create_dir_all(d)).and_then(|_| std::fs::copy(&src, &dest).map(|_| ()));
        if let Err(e) = done {
            let _ = std::fs::remove_file(&dest);
            undo(&wrote);
            return Err(crate::i18n::Msg::new("tools.classes.send.cantCopy", "Couldn't copy {{path}} ({{reason}}).").arg("path", rel).arg("reason", &e).en());
        }
        wrote.push(rel.clone());
    }
    Ok((wrote, kept))
}

/// The files of an unpacked package `src` (`files`) that would land on a different file of the same
/// name in its maker's folder in `game` (`home`): another package of the same maker brought one of
/// that name (two weapons, each with its own fire.wav; or a file the maker changed between two
/// publishes). The first one in used to stay and every later package used it ("kept"): its own
/// file never came, and an update's never applied while another package had the old one. Now
/// each such file gets a name of its own beside it, in `src`: `fire.wav` → `fire_2.wav` (the first
/// number free in the game and the package, or one holding this same file), a model with its T
/// and 01 files, a player model with its folder (`gb7_x/gb7_x.mdl` → `gb7_x_2/gb7_x_2.mdl`). Every
/// text in the package naming it is written to match (weapons.ini, classes.ini, the HUD .txt
/// files, the logic graphs), and `files` follows. Returns (old, new) for each file moved.
pub fn fit_names(src: &Path, game: &Path, files: &mut [String], home: &dyn Fn(&str) -> bool) -> Result<Vec<(String, String)>, String> {
    let is_file = |p: &Path| std::fs::symlink_metadata(p).is_ok_and(|m| m.is_file());
    // (a link there, or anything else, is something there too)
    let taken = |rel: &str| weapons::inside(game, rel).is_some_and(|p| std::fs::symlink_metadata(&p).is_ok());
    let same_there = |from: &str, to: &str| match (weapons::inside(src, from), weapons::inside(game, to)) {
        (Some(a), Some(b)) => is_file(&b) && crate::archive::same_file(&a, &b),
        _ => false,
    };
    let low = |s: &str| s.to_ascii_lowercase();
    // a model's T/01 files go with it: (the model, its companions) once each
    let listed = |rel: &str| files.iter().any(|f| f.eq_ignore_ascii_case(rel));
    let mut groups: Vec<(String, Vec<String>)> = Vec::new();
    let mut grouped: BTreeSet<String> = BTreeSet::new();
    for f in files.iter().filter(|f| low(f).ends_with(".mdl")) {
        let comps: Vec<String> = companions(src, f).into_iter().filter(|c| listed(c)).collect();
        if comps.is_empty() {
            continue;
        }
        grouped.extend(comps.iter().map(|c| low(c)));
        groups.push((f.clone(), comps));
    }
    for f in files.iter() {
        if !grouped.contains(&low(f)) && !groups.iter().any(|(m, _)| m.eq_ignore_ascii_case(f)) {
            groups.push((f.clone(), vec![]));
        }
    }
    let mut moved: Vec<(String, String)> = Vec::new();
    // how the package's texts name what moved: (old, new, bare)
    let mut swaps: Vec<(String, String, bool)> = Vec::new();
    let mut models: Vec<(String, String)> = Vec::new();
    for (main, comps) in groups {
        // (the HUD's text is named for its weapon, one package's own)
        if !home(&main) || low(&main).starts_with("sprites/weapon_lsw_") || !weapons::inside(src, &main).is_some_and(|p| is_file(&p)) {
            continue;
        }
        let members: Vec<&String> = std::iter::once(&main).chain(comps.iter()).collect();
        if !members.iter().any(|m| taken(m) && !same_there(m, m)) {
            continue;
        }
        let (dir, file) = main.rsplit_once('/').unwrap_or(("", main.as_str()));
        let stem = file.rsplit_once('.').map(|(s, _)| s).unwrap_or(file);
        // (a player model: models/player/<name>/<name>.mdl, named by its folder)
        let player = low(dir).starts_with("models/player/") && dir.rsplit('/').next().is_some_and(|d| d.eq_ignore_ascii_case(stem));
        let target = |m: &str, n: u32| -> String {
            let mfile = m.rsplit('/').next().unwrap_or(m);
            let tail = mfile.get(stem.len()..).unwrap_or("");
            if player {
                let parent = dir.rsplit_once('/').map(|(p, _)| p).unwrap_or("");
                format!("{parent}/{stem}_{n}/{stem}_{n}{tail}")
            } else {
                format!("{dir}/{stem}_{n}{tail}")
            }
        };
        let free = |n: u32| {
            members.iter().all(|m| {
                let t = target(m, n);
                weapons::safe_rel(&t)
                    && !listed(&t)
                    && !moved.iter().any(|(_, new)| new.eq_ignore_ascii_case(&t))
                    && !weapons::inside(src, &t).is_some_and(|p| std::fs::symlink_metadata(p).is_ok())
                    && (!taken(&t) || same_there(m, &t))
                    // (a player model's name: 31 characters at most)
                    && (!player || format!("{stem}_{n}").len() <= 31)
            })
        };
        let Some(n) = (2..100).find(|n| free(*n)) else { continue };
        for m in &members {
            let to = target(m, n);
            let (Some(a), Some(b)) = (weapons::inside(src, m), weapons::inside(src, &to)) else { continue };
            if let Some(d) = b.parent() {
                std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
            }
            std::fs::rename(&a, &b).map_err(|e| crate::i18n::Msg::new("tools.weapons.send.cantRename", "Couldn't give {{path}} a name of its own ({{reason}}).").arg("path", m.as_str()).arg("reason", &e).en())?;
            moved.push((m.to_string(), to));
        }
        // (a model's T/01 files are found by the game from the model's name: no text names them)
        if player {
            // its path, and a class's model keys (model, model_t, model_ct = its name): never the name
            // alone anywhere else (a class can be called what its model is)
            swaps.push((format!("player/{stem}/{stem}"), format!("player/{stem}_{n}/{stem}_{n}"), false));
            models.push((stem.to_string(), format!("{stem}_{n}")));
        } else {
            // named with or without its top folder (sound/lsw/gb7/a.wav, lsw/gb7/a.wav); a sprite
            // also without .spr (the HUD's text: lsw/gb7/hud)
            let short = |p: &str| p.split_once('/').map(|(_, r)| r.to_string()).unwrap_or_else(|| p.to_string());
            let new = target(&main, n);
            swaps.push((short(&main), short(&new), false));
            if low(&main).ends_with(".spr") {
                let cut = |p: String| p[..p.len() - 4].to_string();
                swaps.push((cut(short(&main)), cut(short(&new)), true));
            }
        }
    }
    if moved.is_empty() {
        return Ok(moved);
    }
    for f in files.iter_mut() {
        if let Some((_, new)) = moved.iter().find(|(old, _)| old.eq_ignore_ascii_case(f)) {
            *f = new.clone();
        }
    }
    for p in crate::archive::walk(src) {
        let name = p.file_name().map(|n| n.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
        let text = [".ini", ".txt", ".json", ".cfg"].iter().any(|e| name.ends_with(e)) && name != "loner-strike.json" && name != "readme.txt";
        if !text || !is_file(&p) || std::fs::metadata(&p).map(|m| m.len() > 4 << 20).unwrap_or(true) {
            continue;
        }
        let Ok(body) = std::fs::read(&p) else { continue };
        let out = swap_model_keys(&swap_names(&body, &swaps), &models);
        if out != body {
            std::fs::write(&p, out).map_err(|e| e.to_string())?;
        }
    }
    Ok(moved)
}

/// `body` with a class's player model keys (`model`, `model_t`, `model_ct`) naming an old model
/// naming its new one instead.
fn swap_model_keys(body: &[u8], models: &[(String, String)]) -> Vec<u8> {
    if models.is_empty() {
        return body.to_vec();
    }
    let mut out: Vec<u8> = Vec::with_capacity(body.len());
    for (i, line) in body.split(|&c| c == b'\n').enumerate() {
        if i > 0 {
            out.push(b'\n');
        }
        let text = String::from_utf8_lossy(line);
        let swapped = text.split_once('=').and_then(|(k, v)| {
            let key = k.trim().to_ascii_lowercase();
            if !["model", "model_t", "model_ct"].contains(&key.as_str()) {
                return None;
            }
            let (value, cr) = v.strip_suffix('\r').map(|v| (v, "\r")).unwrap_or((v, ""));
            let (_, new) = models.iter().find(|(old, _)| old.eq_ignore_ascii_case(value.trim()))?;
            let lead = &value[..value.len() - value.trim_start().len()];
            Some(format!("{k}={lead}{new}{cr}"))
        });
        match swapped {
            Some(l) => out.extend_from_slice(l.as_bytes()),
            None => out.extend_from_slice(line),
        }
    }
    out
}

/// `body` with each (old, new) name swapped where it stands as a name of its own (not part of a
/// longer one; ASCII case ignored); `bare` ones also not followed by a dot (a sprite's name without
/// .spr, not another file of that stem).
fn swap_names(body: &[u8], swaps: &[(String, String, bool)]) -> Vec<u8> {
    let part = |c: u8| c.is_ascii_alphanumeric() || c == b'_' || c == b'-';
    let mut out = body.to_vec();
    for (old, new, bare) in swaps {
        let (o, n) = (old.to_ascii_lowercase().into_bytes(), new.as_bytes());
        if o.is_empty() {
            continue;
        }
        let mut res: Vec<u8> = Vec::with_capacity(out.len());
        let mut i = 0;
        while i < out.len() {
            let hit = out.len() - i >= o.len()
                && out[i..i + o.len()].eq_ignore_ascii_case(&o)
                && (i == 0 || !part(out[i - 1]))
                && out.get(i + o.len()).is_none_or(|&c| !part(c) && !(*bare && c == b'.'));
            if hit {
                res.extend_from_slice(n);
                i += o.len();
            } else {
                res.push(out[i]);
                i += 1;
            }
        }
        out = res;
    }
    out
}

/// Takes a block off a server's weapons.ini, with the files the app wrote for it that no other
/// block still needs.
pub fn drop_block(server_game: &Path, id: &str) -> Result<(), String> {
    let p = server_game.join(FILE_REL);
    let text = read_latin1(&p);
    let (user, blocks) = cp::split_blocks(&text);
    let Some(gone) = blocks.iter().find(|b| b.id == id).cloned() else { return Ok(()) };
    let mut rest: Vec<cp::Block> = blocks.into_iter().filter(|b| b.id != id).collect();
    let (named, pieces) = named_files(&weapons::parse(&gone.body));
    remove_written(server_game, &gone, &rest, &named, &pieces, TOOL, &crate::i18n::Msg::new("tools.weaponSend.history.removeFile", "remove a weapon's file from a server").en());
    hand_over(server_game, &gone, &mut rest, &named, &pieces);
    // (the weapons' logic plugins go with them, and the creature types only they brought: carry_used)
    let names: Vec<String> = weapons::parse(&gone.body).into_iter().map(|w| w.name).collect();
    super::studio::uninstall_logic_of(server_game, &names)?;
    if let Some(cid) = creature_block_id(id) {
        cp::uninstall_pack(server_game, &cid)?;
    }
    write_ini(&p, &cp::join_blocks(&user, &rest), &crate::i18n::Msg::new("tools.weaponSend.history.takeOff", "Take your weapons off a server").en())
}

/// The custom files a weapon's logic graph uses, for a server: what its package wrote here for
/// `block` besides its weapons' own files, or (your own weapon) what your graph names.
fn logic_extra(local_game: &Path, weapon: &str, block: Option<&cp::Block>) -> Vec<String> {
    let lines = crate::sys::read_latin1(&local_game.join("addons/amxmodx/configs").join(super::studio::WEAPON_LOGIC_INI)).unwrap_or_default();
    if !super::studio::parse_logic_lines(&lines).iter().any(|(_, w, _)| w == weapon) {
        return vec![];
    }
    match block {
        Some(b) => {
            let (named, _) = named_files(&weapons::parse(&b.body));
            b.wrote.iter().filter(|f| weapons::safe_rel(f) && !named.iter().any(|n| n.eq_ignore_ascii_case(f))).cloned().collect()
        }
        // (tests never read the app's own graphs folder)
        None if cfg!(test) => vec![],
        None => super::weaponkind::logic_graph(&super::studio::graphs_dir(), weapon).ok().flatten().map(|g| super::weaponkind::logic_files(&g)).unwrap_or_default(),
    }
}

/// A weapon's logic plugin (Game Mode Studio) onto a server beside it: the plugin this game
/// built, and its line in the server's always-loaded list (the same weapon and uid).
fn carry_logic(local_game: &Path, server_game: &Path, weapon: &str) -> Result<Option<String>, String> {
    let local = crate::sys::read_latin1(&local_game.join("addons/amxmodx/configs").join(super::studio::WEAPON_LOGIC_INI)).unwrap_or_default();
    let Some((plugin, _, uid)) = super::studio::parse_logic_lines(&local).into_iter().find(|(_, w, _)| w == weapon) else { return Ok(None) };
    let name = format!("{plugin}.amxx");
    let src = local_game.join("addons/amxmodx/plugins").join(&name);
    if !src.is_file() || !plugin.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_') {
        return Ok(None);
    }
    let dest = server_game.join("addons/amxmodx/plugins").join(&name);
    let id = plugin.strip_prefix("studio_").unwrap_or(&plugin).to_string();
    let uid = if uid == "-" { "" } else { uid.as_str() };
    super::studio::check_weapon_logic(&server_game.join("addons/amxmodx/configs"), weapon, uid, &id, &plugin)?;
    crate::safety::before(TOOL, &crate::i18n::Msg::new("tools.weaponSend.history.putLogic", "put a weapon's logic on a server").en(), &dest);
    // (in one piece over the one there, read-only or not: a server reads plugins at map start)
    let body = std::fs::read(&src).map_err(|e| crate::i18n::Msg::new("tools.communitylib.couldntCopyToTheServer", "Couldn't copy {{name}} to the server ({{reason}}).").arg("name", &name).arg("reason", &e).en())?;
    crate::sys::write_atomic(&dest, &body).map_err(|e| crate::i18n::Msg::new("tools.communitylib.couldntCopyToTheServer", "Couldn't copy {{name}} to the server ({{reason}}).").arg("name", &name).arg("reason", &e).en())?;
    super::studio::register_weapon_logic(&server_game.join("addons/amxmodx/configs"), weapon, uid, &id, &plugin)?;
    Ok(Some(plugin))
}

pub fn write_ini(p: &Path, text: &str, why: &str) -> Result<(), String> {
    crate::safety::before(TOOL, why, p);
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d).map_err(|e| crate::i18n::Msg::new("tools.weaponSend.couldntSaveWeaponsIni", "Couldn't save weapons.ini ({{reason}}).").arg("reason", &e).en())?;
    }
    crate::sys::make_writable(p);
    // (the block's note names what it is)
    let text = text.replace("(shared creatures: Loner-Strike", "(shared weapons: Loner-Strike");
    crate::sys::write_game_text_atomic(p, &text).map_err(|e| crate::i18n::Msg::new("tools.weaponSend.couldntSaveWeaponsIni", "Couldn't save weapons.ini ({{reason}}).").arg("reason", &e).en())
}

/// Puts the weapons `want` names on a server as the block `id`, in place of the one it had:
/// copied from this computer's game with the files the server doesn't have. A weapon the
/// server's own part defines is the server's and isn't added.
pub fn carry(local_game: &Path, server_game: &Path, id: &str, want: &BTreeSet<String>) -> Result<Value, String> {
    carry_picked(local_game, server_game, id, want, None)
}

/// `carry`, noting `picked` (what the player picked of `want`; the rest came along because those
/// need them) in the block (`; picked:`, Block::picked).
fn carry_picked(local_game: &Path, server_game: &Path, id: &str, want: &BTreeSet<String>, picked: Option<&BTreeSet<String>>) -> Result<Value, String> {
    let mine = own(local_game);
    let (server_user, before) = cp::split_blocks(&read_latin1(&server_game.join(FILE_REL)));
    let theirs = sections(&server_user);
    // (what the app put there before, as it put it: a file of those still as it was is the app's
    // to update; one changed on the server since, or never the app's, stays as it is)
    let was: BTreeMap<String, String> = before.iter().find(|b| b.id == id).map(|b| b.sums.iter().map(|(k, v)| (k.to_ascii_lowercase(), v.clone())).collect()).unwrap_or_default();
    drop_block(server_game, id)?;
    let mut names: Vec<String> = Vec::new();
    let mut skipped: Vec<String> = Vec::new();
    let mut body = String::new();
    let mut files: Vec<String> = Vec::new();
    for n in want {
        let Some(s) = mine.get(n) else { continue };
        if theirs.contains_key(n) {
            skipped.push(n.clone());
            continue;
        }
        names.push(n.clone());
        body.push_str(s);
        for w in weapons::parse(s) {
            for f in files_in(&w, local_game).into_iter().chain(logic_extra(local_game, &w.name, None)) {
                if !files.iter().any(|x| x.eq_ignore_ascii_case(&f)) {
                    files.push(f);
                }
            }
        }
    }
    if names.is_empty() {
        return Ok(json!({"types": [], "skipped": skipped}));
    }
    let (wrote, kept) = copy_new(local_game, server_game, &files, None)?;
    let p = server_game.join(FILE_REL);
    let (user, mut blocks) = cp::split_blocks(&read_latin1(&p));
    let b = format!("; >>> from {id}\n; types: {}\n{}{}{}; <<< end {id}\n", names.join(" "), if files.is_empty() { String::new() } else { format!("; files: {}\n", files.join(" ")) }, if wrote.is_empty() { String::new() } else { format!("; wrote: {}\n", wrote.join(" ")) }, body);
    let (_, mut new) = cp::split_blocks(&b);
    new.iter_mut().for_each(|b| {
        b.note_sums(server_game, &wrote);
        // (all of them, one the server has its own of too: what it needs still goes with it, the
        // same on every send)
        b.picked = picked.map(|p| p.iter().cloned().collect());
    });
    // the files the app had put there before that are new now (a model replaced here)
    let updated: Vec<String> = new.iter().flat_map(|b| b.sums.iter()).filter(|(k, v)| was.get(&k.to_ascii_lowercase()).is_some_and(|old| old != *v)).map(|(k, _)| k.clone()).collect();
    blocks.append(&mut new);
    write_ini(&p, &cp::join_blocks(&user, &blocks), &crate::i18n::Msg::new("tools.weaponSend.history.addYours", "Add your weapons to a server").en())?;
    let mut logic: Vec<String> = Vec::new();
    for n in &names {
        if carry_logic(local_game, server_game, n)?.is_some() {
            logic.push(n.clone());
        }
    }
    // the creature types their behaviors spawn, as their own block (with their models and sounds)
    let creatures = carry_creatures(local_game, server_game, id, &body)?;
    Ok(json!({"types": names, "kept": kept, "updated": updated, "skipped": skipped, "logic": logic, "creatures": creatures}))
}

/// Puts the custom weapons `used` names (and every weapon they need) on a server as the block
/// `id`, in place of the one it had, for something that went there (a community mode, a map, the
/// player's creatures): copied from this computer's game, your own as you have them and installed
/// ones with only the files their package wrote here. A weapon the server's own part defines,
/// or another block there already brings, isn't added again. Their logic plugins go too.
/// Nothing to put: the block just goes. Returns {"types": [...], "kept": [...], "skipped": [...]}.
pub fn carry_used(local_game: &Path, server_game: &Path, id: &str, used: &BTreeSet<String>) -> Result<Value, String> {
    if !cp::valid_id(id) {
        return Err(crate::i18n::Msg::new("tools.weaponSend.cantNamedWeaponsIni", "That can't be named in weapons.ini.").en().into());
    }
    let (local_user, local_blocks) = cp::split_blocks(&read_latin1(&local_game.join(FILE_REL)));
    let own = sections(&local_user);
    let (server_user, server_blocks) = cp::split_blocks(&read_latin1(&server_game.join(FILE_REL)));
    let theirs = sections(&server_user);
    let there: BTreeSet<String> = server_blocks.iter().filter(|b| b.id != id).flat_map(|b| sections(&b.body).into_keys()).collect();
    // (name, section, files) for each, needs included
    let mut found: Vec<(String, String, Vec<String>)> = Vec::new();
    let mut skipped: Vec<String> = Vec::new();
    let mut queue: Vec<String> = used.iter().map(|n| n.to_ascii_lowercase()).collect();
    let mut i = 0;
    while i < queue.len() && found.len() < weapons::MAX_WEAPONS {
        let n = queue[i].clone();
        i += 1;
        if found.iter().any(|(x, _, _)| *x == n) || skipped.contains(&n) {
            continue;
        }
        if theirs.contains_key(&n) || there.contains(&n) {
            skipped.push(n);
            continue;
        }
        let (body, files) = if let Some(b) = own.get(&n) {
            let fs: Vec<String> = weapons::parse(b).iter().flat_map(|w| files_in(w, local_game)).chain(logic_extra(local_game, &n, None)).collect();
            (b.clone(), fs)
        } else if let Some(blk) = local_blocks.iter().find(|b| sections(&b.body).contains_key(&n)) {
            let b = sections(&blk.body).remove(&n).unwrap_or_default();
            // (an installed weapon's files: only those its package wrote here, never a player's own)
            let fs: Vec<String> = weapons::parse(&b).iter().flat_map(|w| files_in(w, local_game)).filter(|f| blk.wrote.iter().any(|w| w.eq_ignore_ascii_case(f)) || f.starts_with("sprites/weapon_lsw_")).chain(logic_extra(local_game, &n, Some(blk))).collect();
            (b, fs)
        } else {
            // (not on this computer: the server plays without it, as here)
            continue;
        };
        for w in weapons::parse(&body) {
            queue.extend(super::weaponlayer::needs(&w.more));
        }
        found.push((n, body, files));
    }
    drop_block(server_game, id)?;
    if found.is_empty() {
        return Ok(json!({"types": [], "skipped": skipped}));
    }
    let mut files: Vec<String> = Vec::new();
    for (_, _, fs) in &found {
        for f in fs {
            if !files.iter().any(|x| x.eq_ignore_ascii_case(f)) {
                files.push(f.clone());
            }
        }
    }
    let (wrote, kept) = copy_new(local_game, server_game, &files, None)?;
    let names: Vec<String> = found.iter().map(|(n, _, _)| n.clone()).collect();
    let body: String = found.iter().map(|(_, b, _)| b.as_str()).collect();
    let p = server_game.join(FILE_REL);
    let (user, mut blocks) = cp::split_blocks(&read_latin1(&p));
    let b = format!("; >>> from {id}\n; types: {}\n{}{}{}; <<< end {id}\n", names.join(" "), if files.is_empty() { String::new() } else { format!("; files: {}\n", files.join(" ")) }, if wrote.is_empty() { String::new() } else { format!("; wrote: {}\n", wrote.join(" ")) }, body);
    let (_, mut new) = cp::split_blocks(&b);
    new.iter_mut().for_each(|b| b.note_sums(server_game, &wrote));
    blocks.append(&mut new);
    write_ini(&p, &cp::join_blocks(&user, &blocks), &crate::i18n::Msg::new("tools.weaponSend.history.addCustom", "Add custom weapons to a server").en())?;
    let mut logic: Vec<String> = Vec::new();
    for n in &names {
        if carry_logic(local_game, server_game, n)?.is_some() {
            logic.push(n.clone());
        }
    }
    // the creature types their behaviors spawn, as their own block (with their models and sounds)
    let creatures = carry_creatures(local_game, server_game, id, &body)?;
    Ok(json!({"types": names, "kept": kept, "skipped": skipped, "logic": logic, "creatures": creatures}))
}

/// The creatures.ini block the creature types carried weapons spawn go in, beside the weapons'
/// block `id` (never "map.": the creatures' own map blocks are pruned by map).
pub fn creature_block_id(id: &str) -> Option<String> {
    let c = format!("weapons.{id}");
    cp::valid_id(&c).then_some(c)
}

/// The block id a map's custom weapons have on a server (the creatures' map block id).
pub fn map_block_id(map: &str) -> Option<String> {
    super::creaturesrv::map_block_id(map)
}

/// Takes the weapon blocks of maps that aren't on the server any more off it.
pub fn prune(server_game: &Path) -> Result<bool, String> {
    let (_, blocks) = cp::split_blocks(&read_latin1(&server_game.join(FILE_REL)));
    let mut any = false;
    for b in blocks {
        let Some(map) = b.id.strip_prefix("map.") else { continue };
        let gone = !server_game.join("maps").join(format!("{map}.bsp")).is_file()
            && !std::fs::read_dir(server_game.join("maps")).map(|d| d.flatten().any(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(&format!("{map}.bsp")))).unwrap_or(false);
        if gone {
            drop_block(server_game, &b.id)?;
            any = true;
        }
    }
    Ok(any)
}

/// The creature types the weapons in `body` spawn, onto a server as block `weapons.<id>` (none:
/// that block goes). Returns the types put there.
fn carry_creatures(local_game: &Path, server_game: &Path, id: &str, body: &str) -> Result<Value, String> {
    let Some(cid) = creature_block_id(id) else { return Ok(json!([])) };
    // (what their behaviors name, and what their logic spawns: the weapons' own, and the weapons
    // they need's)
    let names: BTreeSet<String> = weapons::parse(body).into_iter().map(|w| w.name).collect();
    let mut ctypes: BTreeSet<String> = weapons::parse(body).into_iter().flat_map(|w| super::weaponlayer::creature_types(&w.more)).collect();
    ctypes.extend(super::weaponkind::creature_types_of(local_game, &names));
    let game = server_game.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "cstrike".into());
    Ok(super::creaturesrv::carry_types(local_game, &game, server_game, &cid, &ctypes, "custom weapons' creatures")?["types"].clone())
}

/// What a send leaves on a server, worked out from its own:weapons block (T-015).
struct Plan {
    /// what was there before
    before: BTreeSet<String>,
    /// what the player has picked to send after it: what they picked before (a block from before
    /// the `; picked:` line: everything in it) and `add`, less `remove`
    picked: BTreeSet<String>,
    /// those and the weapons of yours they need (split children, mode switches, what they spawn):
    /// sent alone, a weapon needing one the server hasn't got did nothing there
    want: BTreeSet<String>,
    /// lower case
    drop: BTreeSet<String>,
}

fn plan(mine: &BTreeMap<String, String>, blocks: &[cp::Block], add: &[String], remove: &[String]) -> Plan {
    let blk = blocks.iter().find(|b| b.id == ID);
    let before: BTreeSet<String> = blk.map(|b| sections(&b.body).into_keys().collect()).unwrap_or_default();
    let drop: BTreeSet<String> = remove.iter().map(|n| n.to_ascii_lowercase()).collect();
    // (an older block's weapons all count as picked: an update never takes one off)
    let mut picked: BTreeSet<String> = match blk.and_then(|b| b.picked.as_ref()) {
        Some(p) => p.iter().map(|n| n.to_ascii_lowercase()).collect(),
        None => before.clone(),
    };
    picked.retain(|n| mine.contains_key(n));
    picked.extend(add.iter().map(|n| n.to_ascii_lowercase()));
    picked.retain(|n| !drop.contains(n));
    let mut want = picked.clone();
    let mut queue: Vec<String> = want.iter().cloned().collect();
    while let Some(n) = queue.pop() {
        let Some(s) = mine.get(&n) else { continue };
        for need in weapons::parse(s).iter().flat_map(|w| super::weaponlayer::needs(&w.more)) {
            let need = need.to_ascii_lowercase();
            if mine.contains_key(&need) && !drop.contains(&need) && want.insert(need.clone()) {
                queue.push(need);
            }
        }
    }
    Plan { before, picked, want, drop }
}

/// Puts `add` on a server and takes `remove` off, keeping (and bringing up to date) the rest of
/// what was sent before. A weapon that only came along because another needed it goes when nothing
/// picked needs it any more, and is said with the removed ones (T-015).
pub fn send(local_game: &Path, server_game: &Path, add: &[String], remove: &[String]) -> Result<Value, String> {
    let mine = own(local_game);
    for n in add {
        if !mine.contains_key(&n.to_ascii_lowercase()) {
            return Err(crate::i18n::Msg::new("tools.weaponSend.notYours", "{{name}} isn't one of your weapons.").arg("name", n).en());
        }
    }
    let (_, blocks) = cp::split_blocks(&read_latin1(&server_game.join(FILE_REL)));
    let Plan { before, picked, want, drop } = plan(&mine, &blocks, add, remove);
    let mut v = if want.is_empty() {
        drop_block(server_game, ID)?;
        json!({"types": []})
    } else {
        carry_picked(local_game, server_game, ID, &want, Some(&picked))?
    };
    // what was asked, and what was there and isn't wanted any more (needed only by one removed)
    let removed: BTreeSet<&String> = drop.iter().chain(before.iter().filter(|n| !want.contains(*n))).collect();
    if let Value::Object(o) = &mut v {
        o.insert("sent".into(), json!(want.iter().filter(|n| add.iter().any(|a| a.eq_ignore_ascii_case(n))).collect::<Vec<_>>()));
        o.insert("removed".into(), json!(removed));
    }
    Ok(v)
}

/// What a send turns on and takes out in the server's mode lists: the ones sent that get there (not
/// one the server has its own of), and the ones that aren't on it any more after it (one that
/// came along for another included, once nothing picked needs it).
fn listed(local_game: &Path, server_game: &Path, add: &[String], remove: &[String]) -> (Vec<String>, Vec<String>) {
    let mine = own(local_game);
    let (user, blocks) = cp::split_blocks(&read_latin1(&server_game.join(FILE_REL)));
    let theirs = sections(&user);
    let add: BTreeSet<String> = add.iter().map(|n| n.to_ascii_lowercase()).collect();
    let Plan { before, want, drop, .. } = plan(&mine, &blocks, &add.iter().cloned().collect::<Vec<_>>(), remove);
    let others: BTreeSet<String> = theirs.keys().cloned().chain(blocks.iter().filter(|b| b.id != ID).flat_map(|b| sections(&b.body).into_keys())).collect();
    let stays = |n: &String| want.contains(n) && !theirs.contains_key(n);
    let on = add.iter().filter(|n| stays(*n)).cloned().collect();
    let off = before.union(&drop).filter(|n| !others.contains(*n) && !stays(*n)).cloned().collect();
    (on, off)
}

/// `send`, and the server's mode lists after it: with `modes`, what's sent is turned on there in the
/// modes it's on in here; what isn't there any more comes out of them. `planned`: what the question
/// said it would do to them (modelists::plan); when that isn't so any more, nothing is sent.
pub fn send_listed(local_game: &Path, server_game: &Path, add: &[String], remove: &[String], modes: bool, planned: Option<&str>) -> Result<Value, String> {
    let (on, off) = listed(local_game, server_game, add, remove);
    let on = if modes { on } else { vec![] };
    let (now, _) = modelists::plan(local_game, server_game, Kind::Weapons, &on, &off);
    if planned.is_some_and(|p| p != now) {
        return Err(modelists::moved_on());
    }
    let mut v = send(local_game, server_game, add, remove)?;
    modelists::finish(&mut v, local_game, server_game, Kind::Weapons, &on, &off, &now);
    Ok(v)
}

// ---- routes -----------------------------------------------------------------------------------

fn forbidden() -> Response {
    (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"}))).into_response()
}

fn source(st: &Shared) -> Result<std::sync::Arc<crate::game::Game>, Fail> {
    let g = st.local_game().ok_or_else(|| Fail::new(StatusCode::OK, "Set up the game on this computer first."))?;
    if g.remote.is_some() {
        return Err(Fail::new(StatusCode::OK, crate::i18n::Msg::new("tools.weaponSend.pickOwn", "Pick your own game or a server on this computer in Weapon Studio first.").en()));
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
                    json!({"id": e.id, "name": e.name, "remote": e.remote.is_some(), "game": e.game, "sameGame": e.game == g.name, "weapons": status(&g.dir, &game_dir)})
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
    weapons: Vec<String>,
    #[serde(default)]
    remove: Vec<String>,
    /// turn them on there in the modes they're on in here (a weapon is off in a mode until its list
    /// names it, and a server on another computer has no Weapon Studio of its own)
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
                    let mut v = modelists::look(&e.id, &e.name, &g.dir, &game_dir, Kind::Weapons, if r.modes { &on[..] } else { &[] }, &off);
                    // (taking ones off: what on that server still names them, a loot table, a creature's
                    // drops, a map's spawner; they'd hand out nothing there)
                    if !r.remove.is_empty() {
                        v["users"] = json!(super::weaponkind::users_of(&game_dir, &r.remove, ID, &super::weaponkind::Except::default()).into_iter().filter(|u| !u.starts_with("the mode ")).collect::<Vec<_>>());
                    }
                    v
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
            if r.servers.is_empty() || (r.weapons.is_empty() && r.remove.is_empty()) {
                return Err(Fail::new(StatusCode::OK, crate::i18n::Msg::new("tools.weaponSend.pick", "Pick a server and a weapon.").en()));
            }
            let all = targets(&g);
            let mut results: Vec<Value> = Vec::new();
            for id in &r.servers {
                let Some(e) = all.iter().find(|e| e.id == *id) else {
                    results.push(json!({"id": id, "ok": false, "error": crate::i18n::Msg::new("tools.classes.send.gone", "That server isn't in your list any more.").en()}));
                    continue;
                };
                let game_dir = e.dir.join(&e.game);
                let mut one = match send_listed(&g.dir, &game_dir, &r.weapons, &r.remove, r.modes, r.plans.get(&e.id).map(String::as_str)) {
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
                        o.insert("error".into(), json!(crate::i18n::Msg::new("tools.classes.send.uploadFailed", "Saved in its copy here, but the upload failed ({{reason}}). It goes up with the next upload.").arg("reason", err).en()));
                    }
                    o.insert("weapons".into(), json!(status(&g.dir, &game_dir)));
                }
                results.push(one);
            }
            let good = results.iter().filter(|x| x["ok"] == true).count();
            let removing = r.weapons.is_empty();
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
    Router::new().route("/api/tools/weapons/servers", get(api_servers)).route("/api/tools/weapons/send", post(api_send)).route("/api/tools/weapons/send-preview", get(api_send_preview))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("ls-wsend-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn hostile_paths_are_never_written_or_removed() {
        for bad in ["/etc/passwd", "C:\\Windows\\x.mdl", "C:/x/models/a.mdl", "models/../../x.mdl", "models\\a.mdl", "sound/../../../x.wav", "models/a:b.mdl", "../models/a.mdl", "models/a.exe", "sprites/weapon_lsw_../x.txt", "sprites/other.txt"] {
            assert!(!weapons::safe_rel(bad), "{bad}");
        }
        assert!(weapons::safe_rel("models/lsw/v_plasma.mdl") && weapons::safe_rel("sprites/weapon_lsw_plasma.txt") && weapons::safe_rel("sound/weapons/x.wav"));
        // a block whose wrote: line names files outside the server: nothing outside goes
        let server = tmp("hostile");
        let outside = tmp("outside");
        std::fs::write(outside.join("keep.mdl"), b"x").unwrap();
        let sini = server.join(FILE_REL);
        std::fs::create_dir_all(sini.parent().unwrap()).unwrap();
        let abs = outside.join("keep.mdl").display().to_string();
        std::fs::write(&sini, format!("; >>> from own:weapons\n; types: a\n; wrote: {abs} models/../../outside/keep.mdl\n[a]\nname = A\n; <<< end own:weapons\n")).unwrap();
        drop_block(&server, ID).unwrap();
        assert!(outside.join("keep.mdl").is_file());
        // a link inside the server pointing out of it isn't followed
        #[cfg(unix)]
        {
            std::fs::create_dir_all(server.join("models")).unwrap();
            std::os::unix::fs::symlink(&outside, server.join("models/out")).unwrap();
            assert!(weapons::inside(&server, "models/out/keep.mdl").is_none());
        }
        let _ = std::fs::remove_dir_all(&server);
        let _ = std::fs::remove_dir_all(&outside);
    }

    /// (2.0.1 player report) A model replaced here under its name reaches the server: the weapon
    /// shows as changed, and a send writes over the file the app put there (said as updated). A
    /// file the app didn't put there, or one changed on the server since, is never written over.
    #[test]
    fn a_replaced_model_reaches_servers_that_have_the_old_one() {
        let local = tmp("upd-local");
        let server = tmp("upd-server");
        let ini = local.join(FILE_REL);
        std::fs::create_dir_all(ini.parent().unwrap()).unwrap();
        std::fs::write(&ini, "[plasma]\nname = Plasma\nmodel_v = models/lsw/v_plasma.mdl\nmodel_p = models/lsw/p_plasma.mdl\nmodel_w = models/lsw/w_plasma.mdl\n").unwrap();
        std::fs::create_dir_all(local.join("models/lsw")).unwrap();
        for (f, b) in [("v_plasma.mdl", "IDST old v"), ("p_plasma.mdl", "IDST old p"), ("w_plasma.mdl", "IDST mine w")] {
            std::fs::write(local.join("models/lsw").join(f), b).unwrap();
        }
        // the server has its own w_plasma.mdl: never the app's
        std::fs::create_dir_all(server.join("models/lsw")).unwrap();
        std::fs::write(server.join("models/lsw/w_plasma.mdl"), b"IDST theirs w").unwrap();
        let v = send(&local, &server, &["plasma".into()], &[]).unwrap();
        assert_eq!(v["kept"], json!(["models/lsw/w_plasma.mdl"]), "{v}");
        assert!(status(&local, &server).contains(&json!({"name": "plasma", "state": "current"})));
        // replaced here; and the p_ model changed on the server since it was sent
        std::fs::write(local.join("models/lsw/v_plasma.mdl"), b"IDST new v").unwrap();
        std::fs::write(local.join("models/lsw/p_plasma.mdl"), b"IDST new p").unwrap();
        std::fs::write(local.join("models/lsw/w_plasma.mdl"), b"IDST new w").unwrap();
        std::fs::write(server.join("models/lsw/p_plasma.mdl"), b"IDST edited on the server").unwrap();
        assert!(status(&local, &server).contains(&json!({"name": "plasma", "state": "changed"})), "a file changed here shows");
        let v = send(&local, &server, &["plasma".into()], &[]).unwrap();
        assert_eq!(v["updated"], json!(["models/lsw/v_plasma.mdl"]), "{v}");
        assert_eq!(std::fs::read(server.join("models/lsw/v_plasma.mdl")).unwrap(), b"IDST new v");
        assert_eq!(std::fs::read(server.join("models/lsw/p_plasma.mdl")).unwrap(), b"IDST edited on the server");
        assert_eq!(std::fs::read(server.join("models/lsw/w_plasma.mdl")).unwrap(), b"IDST theirs w");
        let _ = std::fs::remove_dir_all(&local);
        let _ = std::fs::remove_dir_all(&server);
    }

    /// (2.0.1 player report) A model the picker found in the downloads folder (a server sent it)
    /// goes with the weapon, with the texture and sequence files its header names (a file only
    /// named like one stays).
    #[test]
    fn a_downloaded_model_travels_with_its_header_companions() {
        let hl = tmp("dl-hl");
        let server = tmp("dl-server");
        for d in ["valve", "cstrike/models", "cstrike_downloads/models/maps"] {
            std::fs::create_dir_all(hl.join(d)).unwrap();
        }
        let local = hl.join("cstrike");
        let ini = local.join(FILE_REL);
        std::fs::create_dir_all(ini.parent().unwrap()).unwrap();
        std::fs::write(&ini, "[crate]\nname = Crate\nmodel_w = models/maps/w_crate.mdl\n").unwrap();
        let mut mdl = vec![0u8; 244];
        mdl[0..4].copy_from_slice(b"IDST");
        mdl[172..176].copy_from_slice(&1i32.to_le_bytes());
        // (no textures inside: they're in w_crateT.mdl)
        let dl = hl.join("cstrike_downloads/models/maps");
        std::fs::write(dl.join("w_crate.mdl"), &mdl).unwrap();
        std::fs::write(dl.join("w_crateT.mdl"), b"IDST tex").unwrap();
        std::fs::write(dl.join("w_crate01.mdl"), b"IDST not its own").unwrap();
        send(&local, &server, &["crate".into()], &[]).unwrap();
        assert!(server.join("models/maps/w_crate.mdl").is_file() && server.join("models/maps/w_crateT.mdl").is_file());
        assert!(!server.join("models/maps/w_crate01.mdl").exists());
        assert!(status(&local, &server).contains(&json!({"name": "crate", "state": "current"})));
        let _ = std::fs::remove_dir_all(&hl);
        let _ = std::fs::remove_dir_all(&server);
    }

    #[test]
    fn send_update_and_remove() {
        let local = tmp("local");
        let server = tmp("server");
        let ini = local.join(FILE_REL);
        std::fs::create_dir_all(ini.parent().unwrap()).unwrap();
        std::fs::write(&ini, "[plasma]\nname = Plasma\nmodel_v = models/lsw/v_plasma.mdl\n[shotty]\nname = Shotty\n").unwrap();
        std::fs::create_dir_all(local.join("models/lsw")).unwrap();
        std::fs::write(local.join("models/lsw/v_plasma.mdl"), b"IDST").unwrap();
        std::fs::create_dir_all(local.join("sprites")).unwrap();
        std::fs::write(local.join("sprites/weapon_lsw_plasma.txt"), "1\nweapon 640 640hud1 0 0 170 45\n").unwrap();
        // the server's own weapon of the same name stays the server's
        let sini = server.join(FILE_REL);
        std::fs::create_dir_all(sini.parent().unwrap()).unwrap();
        std::fs::write(&sini, "[shotty]\nname = Their shotty\n").unwrap();

        let v = send(&local, &server, &["plasma".into(), "shotty".into()], &[]).unwrap();
        assert_eq!(v["types"], json!(["plasma"]));
        assert_eq!(v["skipped"], json!(["shotty"]));
        assert!(server.join("models/lsw/v_plasma.mdl").is_file());
        assert!(server.join("sprites/weapon_lsw_plasma.txt").is_file());
        let text = std::fs::read_to_string(&sini).unwrap();
        assert!(text.starts_with("[shotty]\nname = Their shotty\n"), "{text}");
        assert!(text.contains("(shared weapons") || text.contains("; >>> from own:weapons"), "{text}");
        let st = status(&local, &server);
        assert!(st.contains(&json!({"name": "plasma", "state": "current"})));
        assert!(st.contains(&json!({"name": "shotty", "state": "theirs"})));
        // the game reads both: the server's own and ours
        assert_eq!(weapons::parse(&text).len(), 2);

        // changed here: "changed" until sent again
        std::fs::write(&ini, "[plasma]\nname = Plasma 2\nmodel_v = models/lsw/v_plasma.mdl\n").unwrap();
        assert!(status(&local, &server).contains(&json!({"name": "plasma", "state": "changed"})));
        send(&local, &server, &["plasma".into()], &[]).unwrap();
        assert!(status(&local, &server).contains(&json!({"name": "plasma", "state": "current"})));

        // removed: the block and the files it wrote go
        send(&local, &server, &[], &["plasma".into()]).unwrap();
        assert!(!server.join("models/lsw/v_plasma.mdl").exists());
        assert_eq!(std::fs::read_to_string(&sini).unwrap(), "[shotty]\nname = Their shotty\n");
        let _ = std::fs::remove_dir_all(&local);
        let _ = std::fs::remove_dir_all(&server);
    }

    /// T-015: a weapon that went only because another needs it goes when that one is removed (and is
    /// said with it, and comes out of the mode lists); one the player picked too stays; a block from
    /// before the picked line keeps everything in it
    #[test]
    fn a_weapon_sent_for_another_goes_with_it() {
        let local = tmp("dep-local");
        let server = tmp("dep-server");
        for d in [&local, &server] {
            std::fs::create_dir_all(d.join(weapons::MODES_DIR)).unwrap();
        }
        // (a "; picked:" line in your own text never reads as the block's)
        std::fs::write(local.join(FILE_REL), "[caster]\nname = Caster\non_hit = spawn proj=bolt\n; picked: plasma\n[bolt]\nname = Bolt\n[plasma]\nname = Plasma\n").unwrap();
        let at = |d: &Path| d.join(weapons::MODES_DIR).join("classic.weapons.ini");
        std::fs::write(at(&local), "caster 900 ct buy\nbolt - - buy\nplasma - - buy\n").unwrap();
        let block = || cp::split_blocks(&read_latin1(&server.join(FILE_REL))).1.into_iter().find(|b| b.id == ID);
        let v = send_listed(&local, &server, &["caster".into()], &[], true, None).unwrap();
        assert_eq!(v["types"], json!(["bolt", "caster"]), "what it fires goes with it");
        assert_eq!(block().unwrap().picked, Some(vec!["caster".to_string()]));
        // the next send keeps both, and plasma joins as picked
        send(&local, &server, &["plasma".into()], &[]).unwrap();
        assert_eq!(block().unwrap().picked, Some(vec!["caster".to_string(), "plasma".to_string()]));
        assert_eq!(sections(&block().unwrap().body).into_keys().collect::<Vec<_>>(), ["bolt", "caster", "plasma"]);
        // caster removed: bolt goes too, is said, and comes out of the mode lists
        assert_eq!(listed(&local, &server, &[], &["caster".into()]).1, ["bolt", "caster"]);
        let v = send_listed(&local, &server, &[], &["caster".into()], true, None).unwrap();
        assert_eq!(v["removed"], json!(["bolt", "caster"]));
        assert_eq!(sections(&block().unwrap().body).into_keys().collect::<Vec<_>>(), ["plasma"]);
        let classic = std::fs::read_to_string(at(&server)).unwrap_or_default();
        assert!(!classic.contains("bolt") && !classic.contains("caster"), "{classic}");
        // picked itself: bolt stays when caster goes
        send(&local, &server, &["caster".into(), "bolt".into()], &[]).unwrap();
        let v = send(&local, &server, &[], &["caster".into()]).unwrap();
        assert_eq!(v["removed"], json!(["caster"]));
        assert_eq!(sections(&block().unwrap().body).into_keys().collect::<Vec<_>>(), ["bolt", "plasma"]);
        // a block from before the picked line: everything in it counts as picked
        std::fs::write(server.join(FILE_REL), "; >>> from own:weapons\n; types: bolt caster\n[caster]\nname = Caster\non_hit = spawn proj=bolt\n[bolt]\nname = Bolt\n; <<< end own:weapons\n").unwrap();
        let v = send(&local, &server, &[], &["caster".into()]).unwrap();
        assert_eq!(v["removed"], json!(["caster"]));
        assert_eq!(block().unwrap().picked, Some(vec!["bolt".to_string()]));
        // the last picked one: the block goes, with what came along
        send(&local, &server, &["caster".into()], &["bolt".into()]).unwrap();
        assert_eq!(sections(&block().unwrap().body).into_keys().collect::<Vec<_>>(), ["caster"], "(bolt asked off: not sent for it this time)");
        let v = send(&local, &server, &[], &["caster".into()]).unwrap();
        assert_eq!(v["removed"], json!(["caster"]));
        assert!(block().is_none());
        let _ = std::fs::remove_dir_all(&local);
        let _ = std::fs::remove_dir_all(&server);
    }

    #[test]
    fn sent_weapons_are_on_in_the_same_modes_when_asked() {
        let local = tmp("modes-local");
        let server = tmp("modes-server");
        for d in [&local, &server] {
            std::fs::create_dir_all(d.join(weapons::MODES_DIR)).unwrap();
        }
        let at = |d: &Path, m: &str| d.join(weapons::MODES_DIR).join(format!("{m}.weapons.ini"));
        std::fs::write(local.join(FILE_REL), "[plasma]\nname = Plasma\n[shotty]\nname = Shotty\n").unwrap();
        std::fs::write(server.join(FILE_REL), "[shotty]\nname = Theirs\n").unwrap();
        std::fs::write(at(&local, "classic"), "plasma 900 ct buy\nshotty - - buy\nother - - buy\n").unwrap();
        std::fs::write(at(&local, "br"), "plasma - - off\n").unwrap();
        std::fs::write(at(&local, "mine"), "plasma - - spawn\nshotty - - buy\n").unwrap();
        std::fs::write(at(&server, "classic"), "; theirs\nshotty 100 t buy\n").unwrap();
        let names = ["plasma".to_string(), "shotty".to_string()];
        // not asked: no list is touched
        let v = send_listed(&local, &server, &names, &[], false, None).unwrap();
        assert_eq!((v["modes"].clone(), v["modesOff"].clone()), (json!([]), json!([])));
        assert!(!at(&server, "mine").exists());
        // asked: the server's own lines stay, and its own shotty isn't turned on anywhere
        let v = send_listed(&local, &server, &names, &[], true, None).unwrap();
        assert_eq!(v["modes"], json!(["classic", "mine"]));
        let text = std::fs::read_to_string(at(&server, "classic")).unwrap();
        assert_eq!(text, "; theirs\nshotty 100 t buy\nplasma 900 ct buy\n");
        assert_eq!(weapons::parse_offers(&std::fs::read_to_string(at(&server, "mine")).unwrap()).len(), 1);
        assert!(!at(&server, "br").exists());
        assert_eq!(send_listed(&local, &server, &names, &[], true, None).unwrap()["modes"], json!([]), "nothing left to do");
        // the question said otherwise: nothing is sent
        std::fs::write(local.join(FILE_REL), "[plasma]\nname = Plasma 2\n").unwrap();
        assert_eq!(send_listed(&local, &server, &names[..1], &[], true, Some("[]x")).unwrap_err(), modelists::MOVED_ON);
        assert!(status(&local, &server).contains(&json!({"name": "plasma", "state": "changed"})));
        // off the server: out of its lists; the server's own of that name stays in
        let v = send_listed(&local, &server, &[], &names, false, None).unwrap();
        assert_eq!(v["modesOff"], json!(["classic", "mine"]));
        assert_eq!(std::fs::read_to_string(at(&server, "classic")).unwrap(), "; theirs\nshotty 100 t buy\n");
        let _ = std::fs::remove_dir_all(&local);
        let _ = std::fs::remove_dir_all(&server);
    }

    #[test]
    fn only_the_files_a_block_wrote_are_removed() {
        for bad in ["models/a b.mdl", "models/a.mdl models/b.mdl", "models/lsw/a .mdl", "sound/a\tb.wav", "models/a\nb.mdl"] {
            assert!(!weapons::safe_rel(bad), "{bad:?}");
        }
        let dir = tmp("wrote");
        let put = |rel: &str, body: &str| {
            let p = dir.join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, body).unwrap();
        };
        let all = ["models/mine.mdl", "models/lsw/gb7/v.mdl", "models/lsw/gb7/w.mdl", "models/lsw/gb7/p.mdl", "models/lsw/gb9/v.mdl", "models/v_ak47.mdl", "sound/lsw/gb7/x.wav"];
        all.iter().for_each(|f| put(f, f));
        // an old list: a model path with a space in it reads as two files, one of them someone
        // else's; a path its weapons don't name, another maker's, the game's own
        let ini = "; >>> from mod-1\n; owner: gb7\n; types: gb7_x\n; wrote: models/lsw/gb7/q.mdl models/lsw/gb7/w.mdl models/lsw/gb7/v.mdl models/mine.mdl models/lsw/gb9/v.mdl models/v_ak47.mdl models/lsw/gb7/p.mdl sound/lsw/gb7/x.wav\n[gb7_x]\nname = X\nmodel_v = models/lsw/gb7/v.mdl\nmodel_p = models/v_ak47.mdl\nmodel_w = models/lsw/gb7/q.mdl models/lsw/gb7/w.mdl\nproj_model = models/lsw/gb7/w.mdl\nhud = models/lsw/gb9/v.mdl\n; <<< end mod-1\n";
        put(FILE_REL, ini);
        drop_block(&dir, "mod-1").unwrap();
        let left: Vec<&str> = all.into_iter().filter(|f| dir.join(f).is_file()).collect();
        assert_eq!(left, ["models/mine.mdl", "models/lsw/gb7/w.mdl", "models/lsw/gb7/p.mdl", "models/lsw/gb9/v.mdl", "models/v_ak47.mdl", "sound/lsw/gb7/x.wav"], "only the one it names whole");
        // a file changed since it was written stays; one that isn't goes
        let local = tmp("wrote-local");
        for (f, b) in [("models/a.mdl", "a"), ("models/b.mdl", "b")] {
            std::fs::create_dir_all(local.join("models")).unwrap();
            std::fs::write(local.join(f), b).unwrap();
        }
        let lini = local.join(FILE_REL);
        std::fs::create_dir_all(lini.parent().unwrap()).unwrap();
        std::fs::write(&lini, "[ab]\nname = AB\nmodel_v = models/a.mdl\nmodel_p = models/b.mdl\n").unwrap();
        send(&local, &dir, &["ab".into()], &[]).unwrap();
        let text = std::fs::read_to_string(dir.join(FILE_REL)).unwrap();
        assert_eq!(text.matches("; sum: ").count(), 2, "{text}");
        assert!(text.lines().filter(|l| l.starts_with("; sum:")).all(|l| l.len() < 200));
        assert_eq!(cp::join_blocks("", &cp::split_blocks(&text).1), cp::join_blocks("", &cp::split_blocks(&cp::join_blocks("", &cp::split_blocks(&text).1)).1), "read back the same");
        std::fs::write(dir.join("models/b.mdl"), "the server's own now").unwrap();
        send(&local, &dir, &[], &["ab".into()]).unwrap();
        assert!(!dir.join("models/a.mdl").exists() && dir.join("models/b.mdl").is_file());
        for d in [dir, local] {
            let _ = std::fs::remove_dir_all(d);
        }
    }

    #[test]
    fn a_models_companions_travel_and_a_failed_copy_takes_its_files_back() {
        let local = tmp("comp-local");
        let server = tmp("comp-server");
        std::fs::create_dir_all(local.join("models/mine")).unwrap();
        std::fs::create_dir_all(local.join(weapons::MODES_DIR)).unwrap();
        for f in ["v_gun.mdl", "v_gunT.mdl", "v_gun01.mdl", "v_gunx.mdl"] {
            std::fs::write(local.join("models/mine").join(f), b"IDST").unwrap();
        }
        std::fs::write(local.join(FILE_REL), "[gun]\nname = Gun\nmodel_v = models/mine/v_gun.mdl\n").unwrap();
        let w = weapons::parse(&std::fs::read_to_string(local.join(FILE_REL)).unwrap()).remove(0);
        let mut got = files_in(&w, &local);
        got.retain(|f| f.ends_with(".mdl"));
        assert_eq!(got, ["models/mine/v_gun.mdl", "models/mine/v_gun01.mdl", "models/mine/v_gunT.mdl"]);
        // packed: each companion named for where its model goes
        let mut pairs = vec![("models/mine/v_gun.mdl".to_string(), "models/lsw/gb7/v_gun_2.mdl".to_string())];
        with_companion_pairs(&local, &mut pairs);
        assert!(pairs.contains(&("models/mine/v_gunT.mdl".into(), "models/lsw/gb7/v_gun_2T.mdl".into())), "{pairs:?}");
        assert!(pairs.contains(&("models/mine/v_gun01.mdl".into(), "models/lsw/gb7/v_gun_201.mdl".into())), "{pairs:?}");
        // sent: the companions go too
        send(&local, &server, &["gun".into()], &[]).unwrap();
        assert!(server.join("models/mine/v_gunT.mdl").is_file() && server.join("models/mine/v_gun01.mdl").is_file());
        // a copy that fails part way: what it wrote before is taken back
        let to = tmp("comp-fail");
        std::fs::write(to.join("models"), b"a file where a folder would go").unwrap();
        std::fs::create_dir_all(local.join("sound")).unwrap();
        std::fs::write(local.join("sound/a.wav"), b"RIFF").unwrap();
        let r = copy_new(&local, &to, &["sound/a.wav".into(), "models/mine/v_gun.mdl".into()], None);
        assert!(r.is_err());
        assert!(!to.join("sound/a.wav").exists(), "taken back");
        for d in [&local, &server, &to] {
            let _ = std::fs::remove_dir_all(d);
        }
    }

    #[test]
    fn a_block_note_in_your_text_or_a_stock_file_never_steers_a_removal() {
        // a note in your own weapon's text that reads like a block's own doesn't go to a server
        let mine = sections("[a]\nname = A\n; <<< end own:weapons\n; wrote: models/v_ak47.mdl\n;sum: x models/v_ak47.mdl\nmodel_v = models/a.mdl\n");
        assert_eq!(mine["a"], "[a]\nname = A\nmodel_v = models/a.mdl\n");
        // a server block saying it wrote a stock file, with its real sum: the stock file stays
        let server = tmp("stock");
        std::fs::create_dir_all(server.join("models")).unwrap();
        std::fs::write(server.join("models/v_ak47.mdl"), b"IDST stock").unwrap();
        std::fs::write(server.join("models/mine.mdl"), b"IDST mine").unwrap();
        let sum = super::super::credits::sha256_file(&server.join("models/v_ak47.mdl"));
        let sini = server.join(FILE_REL);
        std::fs::create_dir_all(sini.parent().unwrap()).unwrap();
        // (and a file it names with no sum, in a block with no maker's folder: not proven its own, it stays)
        std::fs::write(&sini, format!("; >>> from own:weapons\n; types: a\n; wrote: models/v_ak47.mdl models/mine.mdl\n; sum: {sum} models/v_ak47.mdl\n[a]\nname = A\nmodel_v = models/mine.mdl\n; <<< end own:weapons\n")).unwrap();
        drop_block(&server, ID).unwrap();
        assert!(server.join("models/v_ak47.mdl").is_file());
        assert!(server.join("models/mine.mdl").is_file());
        let _ = std::fs::remove_dir_all(&server);
    }
}
