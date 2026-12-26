//! The asset pickers' Import (Creature Studio's model and sound pickers, the Studio's sprite,
//! model and sound inputs, the editor's pickers for game-level things): a model, sprite or sound
//! from this computer, or from one of your map projects, copied into the game's own custom
//! folders so creatures and modes can use it at once (no Playtest needed).
//!   POST /api/tools/assets/import   {kind, name, data (base64), files?: [{name, data}], rename?, replace?}
//!                                   {kind, pick: true, rename?, replace?}  (the system file picker)
//!                                   {kind, token, rename? | replace: true}  (picked before, name taken)
//!   GET  /api/tools/assets/project-files?kind=model|sprite|sound
//!   POST /api/tools/assets/adopt    {kind, project, path, rename?, replace?}
//!   POST /api/tools/assets/remove   {kind, path}  (a file you added: yours_in_game)
//! Answers: {ok, path, files, credit?} | {cancelled} | {taken: {name, suggestion, replaceable,
//! usedBy?, token?}} | {error}. `replace: true` writes over a taken name that's a file you added
//! before (backed up); `token` sends files picked earlier again (a taken name after the dialog).
//! The checks are the Content Browser's Import (editor/importexport.rs: the real type by its
//! first bytes, size, a safe name, a model's T and sequence files following it), shared, not
//! copied. Files go to models/custom/, sprites/custom/ and sound/custom/ in the game folder (not
//! the game's own places, so the app, the doctor and sharing treat them as custom); never over a
//! game file or any file already there in any folder the game reads.

use super::editor::importexport::{cap, companion_of, free_name, import_into, place_for, real_type, stock, with_companions, Incoming};
use crate::server::Shared;
use axum::extract::{Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use base64::Engine;
use serde::Deserialize;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// At most this much in one import (a model with its T and sequence files).
const MAX_TOTAL: usize = 96 << 20;
/// At most this many files a kind listed from your map projects.
const MAX_LISTED: usize = 500;

/// The extension and custom folder for a picker's kind.
fn kind_spec(kind: &str) -> Option<(&'static str, &'static str)> {
    match kind {
        "model" => Some(("mdl", "models/custom/")),
        "sprite" => Some(("spr", "sprites/custom/")),
        "sound" => Some(("wav", "sound/custom/")),
        _ => None,
    }
}

fn kind_words(kind: &str) -> &'static str {
    match kind {
        "model" => "a model (.mdl)",
        "sprite" => "a sprite (.spr)",
        _ => "a sound (.wav)",
    }
}

/// The editor's import_into reasons (tools/editor/importexport.rs), as the sentences
/// "Couldn't add {{file}}: {{text}}" carries them (with the period import_into leaves off):
/// templates the reply middleware recognizes inside {{text}} (i18n::annotate)
#[allow(dead_code)]
const REFUSED_TEXTS: [crate::i18n::Msg; 4] = [
    crate::i18n::Msg::new("tools.assetimport.refused.tooBig", "it's empty or bigger than {{max}} MB."),
    crate::i18n::Msg::new("tools.assetimport.refused.notReally", "it isn't really a .{{ext}} file (its first bytes say otherwise)."),
    crate::i18n::Msg::new("tools.assetimport.refused.gameHasIt", "the game has its own file by that name: rename yours first."),
    crate::i18n::Msg::new("tools.assetimport.refused.notSaved", "it couldn't be saved ({{reason}})."),
];

/// Where a file of this kind goes in the game folder (`models/custom/x.mdl`...), or why it can't:
/// the Content Browser's name rules, then the kind's own folder.
pub fn game_place(kind: &str, name: &str) -> Result<(String, &'static str), String> {
    let (want_ext, dir) = kind_spec(kind).ok_or_else(|| crate::i18n::Msg::new("tools.assetimport.isntKindFilePickers", "That isn't a kind of file the pickers take.").en())?;
    let (rel, ext) = place_for(name)?;
    if ext != want_ext {
        return Err(match kind {
            "model" => crate::i18n::Msg::new("tools.assetimport.pickerTakesModel", "This picker takes a model (.mdl)."),
            "sprite" => crate::i18n::Msg::new("tools.assetimport.pickerTakesSprite", "This picker takes a sprite (.spr)."),
            _ => crate::i18n::Msg::new("tools.assetimport.pickerTakesSound", "This picker takes a sound (.wav)."),
        }
        .en());
    }
    let file = rel.rsplit('/').next().unwrap_or(&rel);
    let place = format!("{dir}{file}");
    // the engine keeps a file's game path in 64 bytes (sounds without sound/): a longer one never
    // loads, and the pickers don't list it
    let named = if kind == "sound" { &place["sound/".len()..] } else { place.as_str() };
    if named.len() >= MAX_PATH {
        return Err(crate::i18n::Msg::new("tools.assetimport.nameTooLong", "That name is too long for the game: keep it to {{max}} letters or fewer (with the extension).").arg("max", MAX_PATH - 1 - (named.len() - file.len())).en());
    }
    Ok((place, ext))
}

/// The engine's longest game path (MAX_QPATH, with its closing zero).
const MAX_PATH: usize = 64;

/// Whether a game path is taken in any folder the game reads (its own, its downloads, CS for
/// CZ, Half-Life's), in any letter case.
pub fn taken_in_game(hl: &Path, game: &str, rel: &str) -> bool {
    let f = crate::mapcopy::Finder::default();
    super::doctor::game_path(hl, game).iter().any(|d| f.find(d, rel).is_some() || d.join(rel).exists())
}

/// A file name with a new stem, for the main file and, for a model, its companions
/// (`old.mdl` → `new.mdl`, `oldT.mdl` → `newT.mdl`, `old01.mdl` → `new01.mdl`).
fn renamed(name: &str, main_stem: &str, new_stem: &str) -> String {
    let (stem, ext) = name.rsplit_once('.').unwrap_or((name, ""));
    if stem.eq_ignore_ascii_case(main_stem) {
        return format!("{new_stem}.{ext}");
    }
    if stem.len() > main_stem.len() && stem[..main_stem.len()].eq_ignore_ascii_case(main_stem) {
        return format!("{new_stem}{}.{ext}", &stem[main_stem.len()..]);
    }
    name.to_string()
}

/// The names a set of files gets in the game and where each goes: the first is the one picked, the
/// rest kept only when they're its companions by name (xT.mdl, x01.mdl); `rename` gives the set a
/// new stem (its last path part, a matching extension dropped; empty: the file's own name). What
/// an import writes and what a question about it names come from here alike.
/// (indices of the files kept, their names, their game paths)
pub fn place_set(kind: &str, given: &[String], rename: Option<&str>) -> Result<(Vec<usize>, Vec<String>, Vec<String>), String> {
    let base = |n: &str| n.rsplit(['/', '\\']).next().unwrap_or("").to_string();
    let main_name = base(given.first().map(String::as_str).unwrap_or(""));
    let (_, ext) = game_place(kind, &main_name)?;
    let main_stem = main_name[..main_name.len() - ext.len() - 1].to_string();
    // companions: only a model's own (xT.mdl, x01.mdl)
    let base_low = main_stem.to_ascii_lowercase();
    let kept: Vec<usize> = (0..given.len()).filter(|&i| i == 0 || (ext == "mdl" && base(&given[i]).to_ascii_lowercase().strip_suffix(".mdl").is_some_and(|s| companion_of(s, &base_low)))).collect();
    let mut stem = main_stem.clone();
    if let Some(r) = rename.map(str::trim).filter(|r| !r.is_empty()) {
        let r = r.rsplit(['/', '\\']).next().unwrap_or("");
        let r = r.strip_suffix(&format!(".{ext}")).or_else(|| r.strip_suffix(&format!(".{}", ext.to_ascii_uppercase()))).unwrap_or(r);
        if !r.is_empty() {
            stem = r.to_string();
        }
    }
    let names: Vec<String> = kept.iter().map(|&i| renamed(&base(&given[i]), &main_stem, &stem)).collect();
    let mut targets = Vec::new();
    for n in &names {
        targets.push(game_place(kind, n)?.0);
    }
    Ok((kept, names, targets))
}

/// The pickers' Import into the game: the first file is the one picked, the rest a model's T
/// and sequence files (kept only when they really are its companions). Nothing is written when
/// any of them is taken: the answer offers a free name for the whole set instead.
pub fn import_to_game(hl: &Path, game: &str, kind: &str, files: Vec<(String, Vec<u8>)>, rename: Option<&str>) -> Result<Value, String> {
    import_to_game_as(hl, game, kind, files, rename, false)
}

/// `import_to_game`, and with `replace` a taken name is written over when every file in the way is
/// one you added before (in the game's own custom folder): the "fixed-up model" case. Whatever
/// names it (weapons, creatures, modes) gets the new one; the old files are backed up first, and
/// an old texture or sequence file the new set doesn't have goes.
pub fn import_to_game_as(hl: &Path, game: &str, kind: &str, mut files: Vec<(String, Vec<u8>)>, rename: Option<&str>, replace: bool) -> Result<Value, String> {
    if files.is_empty() {
        return Err(crate::i18n::Msg::new("tools.assetimport.nothingToImport", "Nothing to import.").en().into());
    }
    let given: Vec<String> = files.iter().map(|(n, _)| n.clone()).collect();
    let (kept, names, targets) = place_set(kind, &given, rename)?;
    files = files.into_iter().enumerate().filter(|(i, _)| kept.contains(i)).map(|(_, f)| f).collect();
    let stem = names[0].rsplit_once('.').map(|x| x.0).unwrap_or(&names[0]).to_string();
    let ext = names[0].rsplit_once('.').map(|x| x.1).unwrap_or("").to_string();
    // every file checked before anything is written
    for ((n, (_, bytes)), rel) in names.iter().zip(&files).zip(&targets) {
        let (_, e) = game_place(kind, n)?;
        if bytes.is_empty() || bytes.len() > cap(e) {
            return Err(crate::i18n::Msg::new("tools.assetimport.emptyOrBig", "{{file}} is empty or bigger than {{max}} MB.").arg("file", n).arg("max", cap(e) >> 20).en());
        }
        if !real_type(bytes, e) {
            return Err(crate::i18n::Msg::new("tools.assetimport.notReally", "{{file}} isn't really a .{{ext}} file (its first bytes say otherwise).").arg("file", n).arg("ext", e).en());
        }
        if stock(&rel, e, game) || stock(&format!("{}/{n}", rel.split('/').next().unwrap_or("")), e, game) {
            return Err(crate::i18n::Msg::new("tools.assetimport.theGameHasItsOwn", "The game has its own file called {{file}}. Pick another name.").arg("file", &n).en());
        }
    }
    let exists = |r: &str| taken_in_game(hl, game, r);
    let replaceable = || targets.iter().filter(|t| exists(t)).all(|t| yours_in_game(hl, game, t).is_some());
    if replace && targets.iter().any(|t| exists(t)) {
        if !replaceable() {
            return Err(crate::i18n::Msg::new("tools.assetimport.cantReplace", "Only a file you added yourself can be replaced. Pick another name.").en());
        }
        let written = replace_in_game(hl, game, &names, files, &targets)?;
        let path = targets[0].clone();
        let use_as = if kind == "sound" { path.trim_start_matches("sound/").to_string() } else { path.clone() };
        let file = path.rsplit('/').next().unwrap_or(&path).to_string();
        let mut out = json!({"ok": true, "replaced": true, "path": path, "use": use_as, "files": written, "message": crate::i18n::Msg::new("tools.assetimport.replacedInGame", "Replaced {{file}} in your game. Everything using it gets the new one.").arg("file", &file).en()});
        if let Some(c) = credit_of(hl, game, &path) {
            out["credit"] = c;
        }
        return Ok(out);
    }
    if targets.iter().any(|t| exists(t)) {
        // a free name for the set: the main file's _2, _3... with its companions free too
        let main_rel = &targets[0];
        let mut suggestion = String::new();
        for i in 2..1000 {
            let s = format!("{stem}_{i}");
            if names.iter().all(|n| game_place(kind, &renamed(n, &stem, &s)).is_ok_and(|(r, _)| !exists(&r))) {
                suggestion = format!("{s}.{ext}");
                break;
            }
        }
        if suggestion.is_empty() {
            suggestion = free_name(Path::new(""), main_rel, &exists).rsplit('/').next().unwrap_or("").to_string();
        }
        return Ok(taken(hl, game, format!("{stem}.{ext}"), suggestion, &names, &targets, replaceable()));
    }
    let game_dir = hl.join(game);
    let incoming: Vec<Incoming> = names.iter().zip(files).map(|(n, (_, bytes))| Incoming { name: n.clone(), bytes, rename: false }).collect();
    let place = |n: &str| game_place(kind, n);
    let r = import_into(&game_dir, game, incoming, &place, &exists);
    if let Some(why) = r["refused"][0]["why"].as_str() {
        // one whole message, with the reason (import_into's, as a sentence) a message of its own
        // inside {{text}} (REFUSED_TEXTS), so the panel shows both translated
        let text = if why.ends_with('.') { why.to_string() } else { format!("{why}.") };
        return Err(crate::i18n::Msg::new("tools.assetimport.notAdded", "Couldn't add {{file}}: {{text}}").arg("file", r["refused"][0]["name"].as_str().unwrap_or("")).arg("text", text).en());
    }
    if r["taken"].as_array().is_some_and(|t| !t.is_empty()) {
        let suggestion = r["taken"][0]["suggest"].as_str().unwrap_or("").rsplit('/').next().unwrap_or("").to_string();
        return Ok(taken(hl, game, format!("{stem}.{ext}"), suggestion, &names, &targets, replaceable()));
    }
    let written: Vec<String> = r["imported"].as_array().into_iter().flatten().filter_map(|x| x["path"].as_str().map(String::from)).collect();
    let path = targets[0].clone();
    // (sounds are named without sound/ in creatures and modes)
    let use_as = if kind == "sound" { path.trim_start_matches("sound/").to_string() } else { path.clone() };
    let mut out = json!({"ok": true, "path": path, "use": use_as, "files": written, "message": crate::i18n::Msg::new("tools.assetimport.addedToYourGame", "Added {{next}} to your game.").arg("next", &(path.rsplit('/').next().unwrap_or(&path))).en()});
    if let Some(c) = credit_of(hl, game, &path) {
        out["credit"] = c;
    }
    Ok(out)
}

/// A taken name's answer: the name, a free one, and whether the one there can be replaced (a file
/// you added) with what that changes (`files`: every file written over or taken away) and what
/// uses it (`usedBy`: the weapons naming it keep working, with the new file).
fn taken(hl: &Path, game: &str, name: String, suggestion: String, names: &[String], targets: &[String], replaceable: bool) -> Value {
    let mut t = json!({"name": name, "suggestion": suggestion, "replaceable": replaceable});
    if replaceable {
        t["usedBy"] = json!(super::weaponassets::weapons_using(&hl.join(game), &targets[0]));
        t["files"] = json!(replace_plan(hl, game, names, targets).0);
    }
    json!({"taken": t})
}

const TOOL: &str = "Imported files";

/// A file you added in the game's own folder (its custom folders, or a model Textures & models
/// added), as it's named on disk: one that can be replaced or removed here. Never the game's own.
pub fn yours_in_game(hl: &Path, game: &str, rel: &str) -> Option<PathBuf> {
    let low = rel.replace('\\', "/").to_ascii_lowercase();
    let custom = ["models/custom/", "sprites/custom/", "sound/custom/"].iter().any(|d| low.starts_with(d));
    let registered = low.ends_with(".mdl") && super::creatures::imported_models(&crate::sys::app_dir()).contains(&format!("{game}/{low}"));
    if !(custom || registered) || super::weapons::inside(&hl.join(game), rel).is_none() || super::doctor::is_stock(&low, game) {
        return None;
    }
    crate::mapcopy::Finder::default().find(&hl.join(game), rel).filter(|p| std::fs::symlink_metadata(p).is_ok_and(|m| m.is_file()))
}

/// A model's own texture and sequence-group files, as its header says it has them (no textures
/// inside: they're in `<name>T.mdl`; n sequence groups: `<name>01.mdl` to `<name>0(n-1).mdl`), when
/// they're next to it. A file that only looks like one by its name isn't.
pub fn model_companions(main: &Path) -> Vec<PathBuf> {
    use std::io::Read;
    let mut h = [0u8; 184];
    let ok = std::fs::File::open(main).and_then(|mut f| f.read_exact(&mut h)).is_ok();
    if !ok || &h[0..4] != b"IDST" {
        return vec![];
    }
    let at = |i: usize| i32::from_le_bytes([h[i], h[i + 1], h[i + 2], h[i + 3]]);
    let (groups, textures) = (at(172), at(180));
    let stem = main.file_name().map(|n| n.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
    let Some(stem) = stem.strip_suffix(".mdl") else { return vec![] };
    let mut want: Vec<String> = Vec::new();
    if textures == 0 {
        want.push(format!("{stem}t.mdl"));
    }
    for n in 1..groups.clamp(0, 100) {
        want.push(format!("{stem}{n:02}.mdl"));
    }
    let Some(dir) = main.parent() else { return vec![] };
    let mut out: Vec<PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| want.contains(&e.file_name().to_string_lossy().to_ascii_lowercase()) && std::fs::symlink_metadata(e.path()).is_ok_and(|m| m.is_file()))
        .map(|e| e.path())
        .collect();
    out.sort();
    out
}

/// What removing a file you added takes away: the file, and for a model its header's own texture
/// and sequence files that are yours too (never the game's own): (game path, file) each, the file
/// first. None: it isn't one you added.
pub fn removal_set(hl: &Path, game: &str, rel: &str) -> Option<Vec<(String, PathBuf)>> {
    let found = yours_in_game(hl, game, rel)?;
    let game_dir = hl.join(game);
    let rel_of = |p: &Path| p.strip_prefix(&game_dir).ok().map(|r| r.to_string_lossy().replace('\\', "/"));
    let mut out = vec![(rel_of(&found)?, found.clone())];
    if rel.to_ascii_lowercase().ends_with(".mdl") {
        for c in model_companions(&found) {
            if let Some(r) = rel_of(&c).filter(|r| yours_in_game(hl, game, r).is_some()) {
                out.push((r, c));
            }
        }
    }
    Some(out)
}

/// A replace's changes: every file written over (the targets there now) and the old model's own
/// texture or sequence files (yours) the new set doesn't have, which go. (game paths, those to go)
fn replace_plan(hl: &Path, game: &str, names: &[String], targets: &[String]) -> (Vec<String>, Vec<(String, PathBuf)>) {
    let mut files: Vec<String> = targets.iter().filter(|t| yours_in_game(hl, game, t).is_some()).cloned().collect();
    let kept: Vec<String> = names.iter().map(|n| n.to_ascii_lowercase()).collect();
    let stale: Vec<(String, PathBuf)> = removal_set(hl, game, &targets[0])
        .unwrap_or_default()
        .into_iter()
        .skip(1)
        .filter(|(r, _)| !kept.contains(&r.rsplit('/').next().unwrap_or("").to_ascii_lowercase()))
        .collect();
    files.extend(stale.iter().map(|(r, _)| r.clone()));
    (files, stale)
}

/// Writes a set over the files you added before; an old texture or sequence file of the model
/// (yours, by its header) the new set doesn't have goes too. Each file is backed up first, and
/// nothing is written or taken away without that backup. The game paths written.
fn replace_in_game(hl: &Path, game: &str, names: &[String], files: Vec<(String, Vec<u8>)>, targets: &[String]) -> Result<Vec<String>, String> {
    let game_dir = hl.join(game);
    let finder = crate::mapcopy::Finder::default();
    let (_, stale) = replace_plan(hl, game, names, targets);
    let mut written = Vec::new();
    for (rel, (_, bytes)) in targets.iter().zip(files) {
        let dest = match finder.find(&game_dir, rel) {
            Some(p) => p,
            None => super::weapons::inside(&game_dir, rel).ok_or_else(|| crate::i18n::Msg::new("tools.weapons.file.notGameFile", "That isn't a game file a weapon can name (a plain path under models/, sound/ or sprites/).").en())?,
        };
        if let Some(d) = dest.parent() {
            std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
        }
        crate::safety::save(TOOL, &format!("Replaced {rel}"), &dest, &bytes).map_err(|e| crate::i18n::Msg::new("tools.assetimport.couldntReplace", "Couldn't replace {{file}} ({{reason}}).").arg("file", rel).arg("reason", &e).en())?;
        written.push(rel.clone());
    }
    for (rel, p) in stale {
        crate::safety::remove(TOOL, &format!("Removed {rel}"), &p).map_err(|e| crate::i18n::Msg::new("tools.assetimport.couldntReplace", "Couldn't replace {{file}} ({{reason}}).").arg("file", &rel).arg("reason", &e).en())?;
    }
    Ok(written)
}

/// Removes a file you added (yours_in_game) from the game, a model with its own texture and
/// sequence files (removal_set), each backed up first: nothing goes without its backup. What
/// still names it is in the answer (`usedBy`): a weapon falls back to its base's own model, so the
/// page asks before this, naming them and every file that goes.
pub fn remove_from_game(hl: &Path, game: &str, kind: &str, rel: &str) -> Result<Value, String> {
    let (ext, _) = kind_spec(kind).ok_or_else(|| crate::i18n::Msg::new("tools.assetimport.isntKindFilePickers", "That isn't a kind of file the pickers take.").en())?;
    let rel = rel.trim().replace('\\', "/");
    let rel = if kind == "sound" && !rel.to_ascii_lowercase().starts_with("sound/") { format!("sound/{rel}") } else { rel };
    if !rel.to_ascii_lowercase().ends_with(&format!(".{ext}")) || !super::weapons::safe_rel(&rel) {
        return Err(crate::i18n::Msg::new("tools.weapons.file.notGameFile", "That isn't a game file a weapon can name (a plain path under models/, sound/ or sprites/).").en());
    }
    let Some(set) = removal_set(hl, game, &rel) else {
        return Err(if taken_in_game(hl, game, &rel) {
            crate::i18n::Msg::new("tools.assetimport.notYoursToRemove", "Only files you added yourself can be removed here (the game's own and downloaded ones stay).").en()
        } else {
            crate::i18n::Msg::new("tools.assetimport.notInGame", "That file isn't in your game any more.").en()
        });
    };
    let used = super::weaponassets::weapons_using(&hl.join(game), &rel);
    let mut removed = Vec::new();
    for (r, p) in &set {
        crate::safety::remove(TOOL, &format!("Removed {r}"), p).map_err(|e| crate::i18n::Msg::new("tools.assets.couldntRemoveWhy", "Couldn't remove it: {{reason}}").arg("reason", &e).en())?;
        removed.push(r.clone());
    }
    // (Textures & models' record of what it added forgets them too)
    super::assets::forget_imported(&crate::sys::app_dir(), &removed.iter().map(|r| format!("{game}/{}", r.to_ascii_lowercase())).collect::<Vec<_>>());
    let file = rel.rsplit('/').next().unwrap_or(&rel).to_string();
    Ok(json!({"ok": true, "removed": removed, "usedBy": used, "message": crate::i18n::Msg::new("tools.assetimport.removedFromGame", "Removed {{file}} from your game.").arg("file", &file).en()}))
}

/// Whose work a file in the game is, when that's known (a GameBanana download, a Community
/// item, a note the player made): the credits check's own answer.
fn credit_of(hl: &Path, game: &str, rel: &str) -> Option<Value> {
    let p = super::doctor::game_path(hl, game).iter().find_map(|d| crate::mapcopy::Finder::default().find(d, rel))?;
    let ctx = super::credits::Ctx::load(&crate::sys::app_dir());
    let sha = super::credits::sha256_file(&p);
    let a = super::credits::resolve(rel, &sha, false, &ctx);
    if a.source.is_empty() || a.source == "unknown" {
        return None;
    }
    serde_json::to_value(&a).ok()
}

/// The models, sprites or sounds in your recent map projects' folders (models/, sprites/,
/// sound/ beside each project file), newest project first.
pub fn project_files(projects: &[PathBuf], kind: &str) -> Vec<Value> {
    let Some((ext, _)) = kind_spec(kind) else { return vec![] };
    let top = match kind {
        "model" => "models",
        "sprite" => "sprites",
        _ => "sound",
    };
    let mut out = Vec::new();
    for proj in projects {
        let Some(folder) = proj.parent() else { continue };
        let root = folder.join(top);
        if !root.is_dir() {
            continue;
        }
        let label = proj.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
        for f in crate::archive::walk(&root).into_iter().take(4000) {
            if out.len() >= MAX_LISTED {
                return out;
            }
            let Ok(meta) = std::fs::symlink_metadata(&f) else { continue };
            let name = f.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            if !meta.is_file() || !name.to_ascii_lowercase().ends_with(&format!(".{ext}")) {
                continue;
            }
            // a model's T and sequence files come with it, not as picks of their own
            if ext == "mdl" {
                let stem = name.to_ascii_lowercase().trim_end_matches(".mdl").to_string();
                let is_companion = std::fs::read_dir(f.parent().unwrap_or(&root)).into_iter().flatten().flatten().any(|e| {
                    let n = e.file_name().to_string_lossy().to_ascii_lowercase();
                    n.strip_suffix(".mdl").is_some_and(|b| b != stem && companion_of(&stem, b))
                });
                if is_companion {
                    continue;
                }
            }
            let Ok(rel) = f.strip_prefix(folder) else { continue };
            let rel = rel.to_string_lossy().replace('\\', "/");
            out.push(json!({"project": proj.to_string_lossy(), "projectName": label, "path": rel, "name": name, "size": meta.len()}));
        }
    }
    out
}

/// A project file (and a model's companions) into the game, the same checked way. The project
/// must be one of `projects` (the editor's recent list) and the file inside its folder.
pub fn adopt(hl: &Path, game: &str, projects: &[PathBuf], kind: &str, project: &str, rel: &str, rename: Option<&str>) -> Result<Value, String> {
    adopt_as(hl, game, projects, kind, project, rel, rename, false)
}

/// `adopt`, writing over a file you added before when `replace` (import_to_game_as).
#[allow(clippy::too_many_arguments)]
pub fn adopt_as(hl: &Path, game: &str, projects: &[PathBuf], kind: &str, project: &str, rel: &str, rename: Option<&str>, replace: bool) -> Result<Value, String> {
    let mut files = Vec::new();
    for f in project_set(projects, project, rel)? {
        let n = f.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        let len = std::fs::metadata(&f).map(|m| m.len() as usize).unwrap_or(usize::MAX);
        if len > MAX_TOTAL {
            return Err(crate::i18n::Msg::new("tools.assetimport.tooBigToCopy", "{{file}} is too big to copy.").arg("file", n).en());
        }
        files.push((n, std::fs::read(&f).map_err(|e| crate::i18n::Msg::new("tools.assetimport.couldntReadTheFile", "Couldn't read the file ({{reason}}).").arg("reason", &e).en())?));
    }
    import_to_game_as(hl, game, kind, files, rename, replace)
}

/// A project file and its companions (checked: a recent project, a file inside its folder).
fn project_set(projects: &[PathBuf], project: &str, rel: &str) -> Result<Vec<PathBuf>, String> {
    let proj = projects.iter().find(|p| p.to_string_lossy() == project).ok_or_else(|| crate::i18n::Msg::new("tools.assetimport.projectIsntYourRecent", "That project isn't in your recent map projects any more.").en())?;
    let folder = proj.parent().ok_or_else(|| crate::i18n::Msg::new("tools.assetimport.projectsFolderCantRead", "That project's folder can't be read.").en())?;
    let rel = rel.replace('\\', "/");
    if rel.is_empty() || rel.starts_with('/') || rel.split('/').any(|p| p == ".." || p.is_empty() || p.contains(':')) {
        return Err(crate::i18n::Msg::new("tools.assetimport.fileIsntProjectsFolder", "That file isn't in the project's folder.").en().into());
    }
    let file = folder.join(&rel);
    let (Ok(real), Ok(real_folder)) = (file.canonicalize(), folder.canonicalize()) else { return Err(crate::i18n::Msg::new("tools.assetimport.fileIsntMore", "That file isn't there any more.").en().into()) };
    if !real.starts_with(&real_folder) || !std::fs::symlink_metadata(&file).is_ok_and(|m| m.is_file()) {
        return Err(crate::i18n::Msg::new("tools.assetimport.fileIsntProjectsFolder", "That file isn't in the project's folder.").en().into());
    }
    Ok(with_companions(&file))
}

// ---- routes ----------------------------------------------------------------------------------

fn answer(r: Result<Value, String>) -> Response {
    match r {
        Ok(v) => Json(v).into_response(),
        Err(e) => Json(json!({"error": e})).into_response(),
    }
}

async fn blocking(f: impl FnOnce() -> Result<Value, String> + Send + 'static) -> Response {
    match tokio::task::spawn_blocking(f).await {
        Ok(r) => answer(r),
        Err(_) => answer(Err(crate::i18n::Msg::new("setupApi.somethingWentWrongTryAgain", "Something went wrong. Try again.").en().into())),
    }
}

fn forbidden() -> Response {
    (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"}))).into_response()
}

/// The game the pickers put files in: the selected one, on this computer, never the real game
/// in a test build.
fn target(st: &Shared) -> Result<(PathBuf, String), String> {
    let g = st.local_game().ok_or_else(|| crate::i18n::Msg::new("tools.studio.settings.setGameComputerFirst", "Set up the game on this computer first.").en())?;
    if g.remote.is_some() {
        return Err(crate::i18n::Msg::new("tools.assetimport.thisServerIsOnAnother", "This server is on another computer: add files to it there.").en().into());
    }
    super::studio::guard_real_game(&g.dir)?;
    Ok((g.hl.clone(), g.name.clone()))
}

#[derive(Deserialize)]
struct InFile {
    name: String,
    data: String,
}

#[derive(Deserialize)]
struct ImportReq {
    kind: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    data: String,
    #[serde(default)]
    files: Vec<InFile>,
    #[serde(default)]
    pick: bool,
    /// a new file name (after a "taken" answer), or true for the offered one
    #[serde(default)]
    rename: Option<Value>,
    /// a sound's conversion (WAV, MP3, Ogg or FLAC in; tools/soundconv.rs)
    #[serde(default)]
    sound: super::soundconv::SoundOpts,
    /// write over a taken name that's a file you added before (import_to_game_as)
    #[serde(default)]
    replace: bool,
    /// the files picked earlier whose name was taken (the taken answer's token): sent again with
    /// rename or replace, without opening the file picker again
    #[serde(default)]
    token: String,
}

/// Files picked with the system dialog whose name was taken, kept a while for the answer (a new
/// name, or replace): (token, when, kind, files, what the sound conversion did).
type Held = (String, std::time::Instant, String, Vec<(String, Vec<u8>)>, Option<String>);
static HELD: std::sync::Mutex<Vec<Held>> = std::sync::Mutex::new(Vec::new());
const HELD_FOR: std::time::Duration = std::time::Duration::from_secs(15 * 60);

pub(crate) fn hold(kind: &str, files: Vec<(String, Vec<u8>)>, converted: Option<String>) -> String {
    let token = format!("{:016x}", rand::random::<u64>());
    let mut h = HELD.lock().unwrap_or_else(|e| e.into_inner());
    h.retain(|x| x.1.elapsed() < HELD_FOR);
    if h.len() >= 4 {
        h.remove(0);
    }
    h.push((token.clone(), std::time::Instant::now(), kind.to_string(), files, converted));
    token
}

fn held(token: &str, kind: &str) -> Option<(Vec<(String, Vec<u8>)>, Option<String>)> {
    let h = HELD.lock().unwrap_or_else(|e| e.into_inner());
    h.iter().find(|x| x.0 == token && x.2 == kind && x.1.elapsed() < HELD_FOR).map(|x| (x.3.clone(), x.4.clone()))
}

/// The game the pickers put files in (Shared::set_game notes it): what an agent's question about
/// an import works out its changes against (mcp/routes.rs).
static GAME: std::sync::RwLock<Option<(PathBuf, String)>> = std::sync::RwLock::new(None);

pub fn note_game(hl: &Path, game: &str) {
    *GAME.write().unwrap_or_else(|e| e.into_inner()) = Some((hl.to_path_buf(), game.to_string()));
}

fn noted_game() -> Result<(PathBuf, String), String> {
    GAME.read().unwrap_or_else(|e| e.into_inner()).clone().ok_or_else(|| "There's no game set up on this computer to import into.".to_string())
}

/// The file names an import request names (its token's held files, or name + files), or why not.
fn request_names(body: &Value) -> Result<Vec<String>, String> {
    let kind = body["kind"].as_str().unwrap_or("");
    // (the file picked in the dialog isn't known before it's picked: pick without replace, then
    // send the token the taken answer gives with replace: true)
    if !body["pick"].is_null() && body["pick"] != Value::Bool(false) {
        return Err("A replace can't name a file that isn't picked yet: import with pick first (no replace), then send the token it answers with replace: true.".into());
    }
    if let Some(t) = body["token"].as_str() {
        return held(t, kind).map(|(f, _)| f.into_iter().map(|(n, _)| n).collect()).ok_or_else(|| "That import token isn't one the app is holding for that kind of file (it's kept 15 minutes after the file is picked).".to_string());
    }
    let mut names: Vec<String> = body["name"].as_str().into_iter().map(String::from).collect();
    names.extend(body["files"].as_array().into_iter().flatten().filter_map(|f| f["name"].as_str().map(String::from)));
    if names.is_empty() {
        return Err("An import names its file (name and data, or a token).".into());
    }
    Ok(names)
}

/// What an agent's question names for an import sent again by its token (mcp/routes.rs): the
/// files the app holds under it and where they go, worked out as the import does (place_set). Err:
/// no such token for that kind, or a name the import would refuse.
pub fn held_question(token: &str, kind: &str, rename: Option<&Value>) -> Result<String, String> {
    let (files, _) = held(token, kind).ok_or_else(|| "That import token isn't one the app is holding for that kind of file (it's kept 15 minutes after the file is picked).".to_string())?;
    let given: Vec<String> = files.into_iter().map(|(n, _)| n).collect();
    let base: Vec<String> = given.iter().map(|n| n.rsplit(['/', '\\']).next().unwrap_or("").to_string()).collect();
    let picked = crate::mcp::prompt::listed(base.iter().map(String::as_str));
    if matches!(rename, Some(Value::Bool(true))) {
        let (_, _, targets) = place_set(kind, &given, None)?;
        return Ok(format!("the file(s) {picked} picked a moment ago, under a free name beside {}", crate::mcp::prompt::quoted(&targets[0])));
    }
    let r = match rename {
        Some(Value::String(r)) => Some(r.as_str()),
        None | Some(Value::Null) => None,
        Some(_) => return Err("rename is a file name, or true for a free one.".into()),
    };
    let (_, _, targets) = place_set(kind, &given, r)?;
    Ok(format!("the file(s) {picked} picked a moment ago, as {}", crate::mcp::prompt::listed(targets.iter().map(String::as_str))))
}

/// An agent's replace (import or adopt with replace: true), in words: every file of the game's it
/// writes over or takes away (replace_plan, as replace_in_game does it) and the weapons naming
/// them. Err: the plan can't be worked out (no game, an unknown token, a name the import refuses,
/// or a file in the way that isn't one the person added): then it isn't asked, it's refused.
pub fn replace_question(route: &str, body: &Value) -> Result<String, String> {
    let (hl, game) = noted_game()?;
    let kind = body["kind"].as_str().unwrap_or("");
    let given: Vec<String> = if route.ends_with("/adopt") {
        project_set(&super::editor::recent_projects(), body["project"].as_str().unwrap_or(""), body["path"].as_str().unwrap_or(""))?.iter().map(|f| f.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()).collect()
    } else {
        request_names(body)?
    };
    let rename = match &body["rename"] {
        Value::String(r) => Some(r.as_str()),
        Value::Null => None,
        _ => return Err("A replace keeps the file's own name or a name given (rename: a file name).".into()),
    };
    let (_, names, targets) = place_set(kind, &given, rename)?;
    let there: Vec<&String> = targets.iter().filter(|t| taken_in_game(&hl, &game, t)).collect();
    if there.iter().any(|t| yours_in_game(&hl, &game, t).is_none()) {
        return Err("A file in the way isn't one the person added, so it can't be replaced.".into());
    }
    let (_, stale) = replace_plan(&hl, &game, &names, &targets);
    let q = |l: &[&str]| crate::mcp::prompt::listed(l.iter().copied());
    let over: Vec<&str> = there.iter().map(|t| t.as_str()).collect();
    let gone: Vec<&str> = stale.iter().map(|(r, _)| r.as_str()).collect();
    let new_ones: Vec<&str> = targets.iter().filter(|t| !there.contains(t)).map(String::as_str).collect();
    let mut users: Vec<String> = Vec::new();
    for f in over.iter().chain(&gone) {
        for w in super::weaponassets::weapons_using(&hl.join(&game), f) {
            if let Some(n) = w["name"].as_str().filter(|n| !users.iter().any(|u| u == n)) {
                users.push(n.to_string());
            }
        }
    }
    let mut parts = vec![if over.is_empty() { "add new files (nothing there to replace)".to_string() } else { format!("write over {} (files you added before)", q(&over)) }];
    if !new_ones.is_empty() {
        parts.push(format!("add {}", q(&new_ones)));
    }
    if !gone.is_empty() {
        parts.push(format!("remove {} (the old model's own files the new one doesn't have)", q(&gone)));
    }
    let mut out = format!("replace in your game: {}; each old file is backed up", parts.join(", "));
    if !users.is_empty() {
        out.push_str(&format!(". The custom weapons {} name them and get the new files", q(&users.iter().map(String::as_str).collect::<Vec<_>>())));
    }
    Ok(out)
}

fn let_go(token: &str) {
    HELD.lock().unwrap_or_else(|e| e.into_inner()).retain(|x| x.0 != token);
}

/// An import of files already converted, keeping them (a token in the taken answer) when the name
/// is taken; `token`: the one they were kept under before.
fn import_held(hl: &Path, game: &str, kind: &str, files: Vec<(String, Vec<u8>)>, converted: Option<String>, rename: &Option<Value>, replace: bool, token: Option<&str>) -> Result<Value, String> {
    let mut r = import_plain(hl, game, kind, files.clone(), rename, replace)?;
    if r["taken"].is_object() {
        r["taken"]["token"] = json!(token.map(String::from).unwrap_or_else(|| hold(kind, files, converted)));
        return Ok(r);
    }
    if let Some(t) = token {
        let_go(t);
    }
    Ok(with_conversion(r, converted))
}

/// `rename` as a name: a string, or (true) the offered free name.
fn rename_of(r: &Option<Value>, offered: Option<&str>) -> Option<String> {
    match r {
        Some(Value::String(s)) => Some(s.clone()),
        Some(Value::Bool(true)) => offered.map(String::from),
        _ => None,
    }
}

fn decode(name: &str, data: &str) -> Result<Vec<u8>, String> {
    base64::engine::general_purpose::STANDARD.decode(data.as_bytes()).map_err(|_| crate::i18n::Msg::new("tools.assetimport.unreadable", "{{file}} couldn't be read.").arg("file", name).en())
}

/// An import that takes the offered name when asked to (rename: true). A sound is converted
/// first (an MP3, Ogg or FLAC, or a WAV the engine doesn't play well, becomes a WAV), and the
/// answer says what changed.
fn import_with(hl: &Path, game: &str, kind: &str, files: Vec<(String, Vec<u8>)>, rename: &Option<Value>, sound: super::soundconv::SoundOpts) -> Result<Value, String> {
    let (files, converted) = convert_sound(kind, files, sound)?;
    Ok(with_conversion(import_plain(hl, game, kind, files, rename, false)?, converted))
}

/// A done import's answer with what the sound conversion did.
fn with_conversion(mut r: Value, converted: Option<String>) -> Value {
    if let (Some(c), true) = (converted, r["ok"] == json!(true)) {
        let msg = r["message"].as_str().unwrap_or("").trim_end_matches('.').to_string();
        r["message"] = json!(format!("{msg}: {c}."));
        r["converted"] = json!(c);
    }
    r
}

/// A picker's sound converted for the game (its name becomes `<stem>.wav`); anything else as it is.
pub fn convert_sound(kind: &str, mut files: Vec<(String, Vec<u8>)>, sound: super::soundconv::SoundOpts) -> Result<(Vec<(String, Vec<u8>)>, Option<String>), String> {
    if kind != "sound" || files.is_empty() {
        return Ok((files, None));
    }
    let (name, bytes) = files.remove(0);
    let p = super::soundconv::prepare(&name, bytes, sound)?;
    files.insert(0, (p.name, p.bytes));
    Ok((files, p.summary))
}

fn import_plain(hl: &Path, game: &str, kind: &str, files: Vec<(String, Vec<u8>)>, rename: &Option<Value>, replace: bool) -> Result<Value, String> {
    if matches!(rename, Some(Value::Bool(true))) {
        let first = import_to_game(hl, game, kind, files.clone(), None)?;
        if let Some(s) = first["taken"]["suggestion"].as_str() {
            return import_to_game(hl, game, kind, files, Some(s));
        }
        return Ok(first);
    }
    import_to_game_as(hl, game, kind, files, rename_of(rename, None).as_deref(), replace)
}

async fn api_import(State(st): State<Shared>, h: HeaderMap, Json(req): Json<ImportReq>) -> Response {
    use tauri_plugin_dialog::DialogExt;
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    let (hl, game) = match target(&st) {
        Ok(x) => x,
        Err(e) => return answer(Err(e)),
    };
    let Some((ext, _)) = kind_spec(&req.kind) else { return answer(Err(crate::i18n::Msg::new("tools.assetimport.isntKindFilePickers", "That isn't a kind of file the pickers take.").en().into())) };
    if !req.token.is_empty() {
        // (a token stands for files picked before: never beside files of its own)
        if req.pick || !req.name.is_empty() || !req.data.is_empty() || !req.files.is_empty() {
            return answer(Err(crate::i18n::Msg::new("tools.assetimport.tokenAlone", "An import by its token takes no other file.").en().into()));
        }
        return blocking(move || {
            let (files, converted) = held(&req.token, &req.kind).ok_or_else(|| crate::i18n::Msg::new("tools.assetimport.pickAgain", "That file isn't waiting any more: import it again.").en())?;
            import_held(&hl, &game, &req.kind, files, converted, &req.rename, req.replace, Some(&req.token))
        })
        .await;
    }
    if req.pick && (!req.name.is_empty() || !req.data.is_empty() || !req.files.is_empty()) {
        return answer(Err(crate::i18n::Msg::new("tools.assetimport.pickAlone", "An import from the file picker takes no other file.").en().into()));
    }
    if req.pick {
        let Some(app) = st.app.get().cloned() else { return answer(Err(crate::i18n::Msg::new("tools.assetimport.theFilePickerIsntAvailable", "The file picker isn't available.").en().into())) };
        return blocking(move || {
            let title = format!("Add {} to your game", kind_words(&req.kind));
            let exts: &[&str] = if req.kind == "sound" { &["wav", "mp3", "ogg", "flac"] } else { &[ext] };
            let Some(picked) = app.dialog().file().set_title(&title).add_filter(kind_words(&req.kind), exts).blocking_pick_file() else {
                return Ok(json!({"cancelled": true}));
            };
            let p = picked.into_path().map_err(|e| e.to_string())?;
            let mut files = Vec::new();
            let mut total = 0usize;
            for f in with_companions(&p) {
                let n = f.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                total += std::fs::metadata(&f).map(|m| m.len() as usize).unwrap_or(usize::MAX);
                if total > MAX_TOTAL {
                    return Err(crate::i18n::Msg::new("tools.assetimport.thatsMoreThanMb", "That's more than {{maxMb}} MB.").arg("maxMb", &(MAX_TOTAL >> 20)).en());
                }
                files.push((n, std::fs::read(&f).map_err(|e| crate::i18n::Msg::new("tools.assetimport.couldntReadTheFile", "Couldn't read the file ({{reason}}).").arg("reason", &e).en())?));
            }
            let (files, converted) = convert_sound(&req.kind, files, req.sound)?;
            import_held(&hl, &game, &req.kind, files, converted, &req.rename, req.replace, None)
        })
        .await;
    }
    blocking(move || {
        let mut files = vec![(req.name.clone(), decode(&req.name, &req.data)?)];
        if req.files.len() > 16 {
            return Err(crate::i18n::Msg::new("tools.assetimport.tooManyFilesAtOnce", "Too many files at once.").en().into());
        }
        for f in &req.files {
            files.push((f.name.clone(), decode(&f.name, &f.data)?));
        }
        if files.iter().map(|f| f.1.len()).sum::<usize>() > MAX_TOTAL {
            return Err(crate::i18n::Msg::new("tools.assetimport.thatsMoreThanMb", "That's more than {{maxMb}} MB.").arg("maxMb", &(MAX_TOTAL >> 20)).en());
        }
        let (files, converted) = convert_sound(&req.kind, files, req.sound)?;
        Ok(with_conversion(import_plain(&hl, &game, &req.kind, files, &req.rename, req.replace)?, converted))
    })
    .await
}

#[derive(Deserialize)]
struct KindQ {
    kind: String,
}

async fn api_project_files(Query(q): Query<KindQ>) -> Response {
    if kind_spec(&q.kind).is_none() {
        return answer(Err(crate::i18n::Msg::new("tools.assetimport.isntKindFilePickers", "That isn't a kind of file the pickers take.").en().into()));
    }
    blocking(move || Ok(json!({"files": project_files(&super::editor::recent_projects(), &q.kind)}))).await
}

#[derive(Deserialize)]
struct AdoptReq {
    kind: String,
    project: String,
    path: String,
    #[serde(default)]
    rename: Option<Value>,
    /// write over a file you added before (import_to_game_as)
    #[serde(default)]
    replace: bool,
}

async fn api_adopt(State(st): State<Shared>, h: HeaderMap, Json(req): Json<AdoptReq>) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    let (hl, game) = match target(&st) {
        Ok(x) => x,
        Err(e) => return answer(Err(e)),
    };
    blocking(move || {
        let projects = super::editor::recent_projects();
        if matches!(req.rename, Some(Value::Bool(true))) {
            let first = adopt(&hl, &game, &projects, &req.kind, &req.project, &req.path, None)?;
            if let Some(s) = first["taken"]["suggestion"].as_str() {
                return adopt(&hl, &game, &projects, &req.kind, &req.project, &req.path, Some(s));
            }
            return Ok(first);
        }
        adopt_as(&hl, &game, &projects, &req.kind, &req.project, &req.path, rename_of(&req.rename, None).as_deref(), req.replace)
    })
    .await
}

#[derive(Deserialize)]
struct RemoveReq {
    kind: String,
    path: String,
}

/// Removes a file you added (remove_from_game); the page asks first, naming what uses it.
async fn api_remove(State(st): State<Shared>, h: HeaderMap, Json(req): Json<RemoveReq>) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    let (hl, game) = match target(&st) {
        Ok(x) => x,
        Err(e) => return answer(Err(e)),
    };
    blocking(move || remove_from_game(&hl, &game, &req.kind, &req.path)).await
}

pub fn routes() -> Router<Shared> {
    Router::new()
        .route("/api/tools/assets/import", post(api_import).layer(axum::extract::DefaultBodyLimit::max(MAX_TOTAL / 3 * 4 + (1 << 20))))
        .route("/api/tools/assets/project-files", get(api_project_files))
        .route("/api/tools/assets/adopt", post(api_adopt))
        .route("/api/tools/assets/remove", post(api_remove))
}

#[cfg(test)]
mod tests {
    use super::*;

    const MDL: &[u8] = b"IDST a model";
    const WAV: &[u8] = b"RIFF\0\0\0\0WAVEfmt ";

    fn game(tag: &str) -> PathBuf {
        let hl = std::env::temp_dir().join(format!("ls-assetimport-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&hl);
        std::fs::create_dir_all(hl.join("cstrike/models")).unwrap();
        std::fs::create_dir_all(hl.join("valve/models")).unwrap();
        // (a game folder: backups are made there, as the app does for the game it runs)
        crate::safety::store().allow_root(&hl);
        hl
    }

    /// A model header that says where its textures are (none inside: `xT.mdl`) and how many
    /// sequence groups it has (`x01.mdl`...).
    fn mdl_with(textures: i32, groups: i32) -> Vec<u8> {
        let mut b = vec![0u8; 244];
        b[0..4].copy_from_slice(b"IDST");
        b[4..8].copy_from_slice(&10i32.to_le_bytes());
        b[172..176].copy_from_slice(&groups.to_le_bytes());
        b[180..184].copy_from_slice(&textures.to_le_bytes());
        b
    }

    fn register(keys: &[&str]) {
        let rec = crate::sys::app_dir().join("tools").join("imported_models.json");
        let mut v: Value = std::fs::read(&rec).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or(json!({"files": []}));
        for k in keys {
            v["files"].as_array_mut().unwrap().push(json!(k));
        }
        std::fs::create_dir_all(rec.parent().unwrap()).unwrap();
        std::fs::write(&rec, v.to_string()).unwrap();
    }

    /// An MP3 picked for a sound becomes a WAV in sound/custom/, and the answer says what changed;
    /// a WAV taken again under the offered name is converted the same way.
    #[test]
    fn a_picked_mp3_becomes_a_wav_and_says_so() {
        let hl = game("snd");
        let mp3 = include_bytes!("testdata/sound/tone.mp3").to_vec();
        let r = import_with(&hl, "cstrike", "sound", vec![("Tone.mp3".into(), mp3.clone())], &None, Default::default()).unwrap();
        assert_eq!((r["path"].as_str(), r["use"].as_str()), (Some("sound/custom/Tone.wav"), Some("custom/Tone.wav")), "{r}");
        assert_eq!(r["converted"], "converted from 44.1 kHz stereo MP3 to 22 kHz mono WAV");
        assert!(r["message"].as_str().unwrap().contains("converted from 44.1 kHz stereo MP3"), "{r}");
        let w = super::super::soundconv::parse_wav(&std::fs::read(hl.join("cstrike/sound/custom/Tone.wav")).unwrap()).unwrap();
        assert_eq!((w.format, w.channels, w.rate, w.bits), (1, 1, 22050, 16));
        // taken: nothing written, the offered name works with the same conversion
        let again = import_with(&hl, "cstrike", "sound", vec![("Tone.mp3".into(), mp3.clone())], &None, Default::default()).unwrap();
        assert_eq!(again["taken"]["name"], "Tone.wav");
        let opts = super::super::soundconv::SoundOpts { rate: 11025, bits: 8, ..Default::default() };
        let r = import_with(&hl, "cstrike", "sound", vec![("Tone.mp3".into(), mp3)], &Some(Value::Bool(true)), opts).unwrap();
        assert_eq!(r["path"], "sound/custom/Tone_2.wav", "{r}");
        assert_eq!(r["converted"], "converted from 44.1 kHz stereo MP3 to 11 kHz mono WAV, 8-bit");
        // not a sound at all
        assert!(import_with(&hl, "cstrike", "sound", vec![("x.ogg".into(), b"text".to_vec())], &None, Default::default()).unwrap_err().contains("couldn't be read as Ogg"));
        let _ = std::fs::remove_dir_all(&hl);
    }

    #[test]
    fn imports_into_the_games_custom_folders_with_the_content_browsers_checks() {
        let hl = game("imp");
        // a model with its T and sequence files: all into models/custom/, the T file following
        let r = import_to_game(&hl, "cstrike", "model", vec![("Crawler.mdl".into(), MDL.to_vec()), ("CrawlerT.mdl".into(), b"IDST tex".to_vec()), ("Crawler01.mdl".into(), b"IDSQ seq".to_vec()), ("other.mdl".into(), MDL.to_vec())], None).unwrap();
        assert_eq!(r["path"], "models/custom/Crawler.mdl", "{r}");
        assert_eq!(r["files"].as_array().unwrap().len(), 3, "a file that isn't its companion is left out: {r}");
        assert!(hl.join("cstrike/models/custom/CrawlerT.mdl").is_file() && hl.join("cstrike/models/custom/Crawler01.mdl").is_file());
        // a sound: used without sound/
        let r = import_to_game(&hl, "cstrike", "sound", vec![("growl.wav".into(), WAV.to_vec())], None).unwrap();
        assert_eq!((r["path"].as_str(), r["use"].as_str()), (Some("sound/custom/growl.wav"), Some("custom/growl.wav")));
        // the checks: the real type, the kind, a safe name, the game's own names
        assert!(import_to_game(&hl, "cstrike", "model", vec![("fake.mdl".into(), b"PK\x03\x04".to_vec())], None).unwrap_err().contains("isn't really a .mdl"));
        assert!(import_to_game(&hl, "cstrike", "sprite", vec![("x.mdl".into(), MDL.to_vec())], None).unwrap_err().contains("takes a sprite"));
        assert!(import_to_game(&hl, "cstrike", "model", vec![("con.mdl".into(), MDL.to_vec())], None).is_err());
        assert!(import_to_game(&hl, "cstrike", "model", vec![("../../evil.mdl".into(), MDL.to_vec())], None).is_ok_and(|v| v["path"] == "models/custom/evil.mdl"), "only the file's own name counts");
        assert!(import_to_game(&hl, "cstrike", "model", vec![("a b.mdl".into(), MDL.to_vec())], None).is_err());
        let _ = std::fs::remove_dir_all(&hl);
    }

    #[test]
    fn a_taken_name_writes_nothing_and_a_new_name_takes_the_companions_along() {
        let hl = game("taken");
        std::fs::create_dir_all(hl.join("valve/models/custom")).unwrap();
        // in another folder the game reads, in other letter case: still taken
        std::fs::write(hl.join("valve/models/custom/CRAWLER.mdl"), b"IDST theirs").unwrap();
        let set = || vec![("crawler.mdl".to_string(), MDL.to_vec()), ("crawlerT.mdl".to_string(), b"IDST tex".to_vec())];
        let r = import_to_game(&hl, "cstrike", "model", set(), None).unwrap();
        assert_eq!(r["taken"]["name"], "crawler.mdl");
        assert_eq!(r["taken"]["suggestion"], "crawler_2.mdl");
        assert!(!hl.join("cstrike/models/custom").exists(), "nothing written, not even the T file");
        assert_eq!(std::fs::read(hl.join("valve/models/custom/CRAWLER.mdl")).unwrap(), b"IDST theirs");
        // a name of the player's own: the T file follows
        let r = import_to_game(&hl, "cstrike", "model", set(), Some("crawler_big")).unwrap();
        assert_eq!(r["path"], "models/custom/crawler_big.mdl");
        assert_eq!(std::fs::read(hl.join("cstrike/models/custom/crawler_bigT.mdl")).unwrap(), b"IDST tex");
        // the offered name (rename: true)
        let r = import_with(&hl, "cstrike", "model", set(), &Some(Value::Bool(true)), Default::default()).unwrap();
        assert_eq!(r["path"], "models/custom/crawler_2.mdl", "{r}");
        // never over its own earlier import either
        let again = import_to_game(&hl, "cstrike", "model", set(), Some("crawler_big")).unwrap();
        assert!(again["taken"].is_object());
        let _ = std::fs::remove_dir_all(&hl);
    }

    #[test]
    fn map_project_files_are_listed_and_copied_in_the_same_checked_way() {
        let hl = game("proj");
        let proj_dir = hl.join("projects/arena");
        std::fs::create_dir_all(proj_dir.join("models/props")).unwrap();
        std::fs::create_dir_all(proj_dir.join("sound/amb")).unwrap();
        let proj = proj_dir.join("arena.lsmap");
        std::fs::write(&proj, b"{}").unwrap();
        std::fs::write(proj_dir.join("models/props/barrel.mdl"), MDL).unwrap();
        std::fs::write(proj_dir.join("models/props/barrelT.mdl"), b"IDST tex").unwrap();
        std::fs::write(proj_dir.join("sound/amb/wind.wav"), WAV).unwrap();
        let projects = vec![proj.clone()];
        let models = project_files(&projects, "model");
        assert_eq!(models.len(), 1, "the T file isn't a pick of its own: {models:?}");
        assert_eq!((models[0]["path"].as_str(), models[0]["projectName"].as_str()), (Some("models/props/barrel.mdl"), Some("arena")));
        assert_eq!(project_files(&projects, "sound")[0]["name"], "wind.wav");
        let r = adopt(&hl, "cstrike", &projects, "model", &proj.to_string_lossy(), "models/props/barrel.mdl", None).unwrap();
        assert_eq!(r["path"], "models/custom/barrel.mdl", "{r}");
        assert!(hl.join("cstrike/models/custom/barrelT.mdl").is_file(), "its T file came along");
        // only recent projects, only files inside their folder
        assert!(adopt(&hl, "cstrike", &projects, "model", "/etc/passwd", "x.mdl", None).is_err());
        assert!(adopt(&hl, "cstrike", &projects, "model", &proj.to_string_lossy(), "../../cstrike/models/custom/barrel.mdl", None).is_err());
        assert!(adopt(&hl, "cstrike", &projects, "model", &proj.to_string_lossy(), "/etc/hosts", None).is_err());
        // copied twice: taken, nothing over it
        assert!(adopt(&hl, "cstrike", &projects, "model", &proj.to_string_lossy(), "models/props/barrel.mdl", None).unwrap()["taken"].is_object());
        let _ = std::fs::remove_dir_all(&hl);
    }

    /// A file the pickers put in the game travels and counts like any custom file: a shared
    /// creature packs it under its maker's folder, a mode's node packs it too, and the map
    /// doctor and the .res list it when a map names it.
    #[test]
    fn imported_files_are_packed_and_counted_like_custom_files() {
        let hl = game("pack");
        import_to_game(&hl, "cstrike", "model", vec![("crawler.mdl".into(), MDL.to_vec())], None).unwrap();
        import_to_game(&hl, "cstrike", "sprite", vec![("goal.spr".into(), b"IDSP sprite".to_vec())], None).unwrap();
        let ini = hl.join("cstrike").join(super::super::creatures::FILE_REL);
        std::fs::create_dir_all(ini.parent().unwrap()).unwrap();
        std::fs::write(&ini, "[crawler]\nbase = runner\nmodel = models/custom/crawler.mdl\n").unwrap();
        // a shared creature: its model under the maker's folder
        let pack = super::super::creaturepack::pack_types(&hl, "cstrike", &["crawler".into()], "gb7").unwrap();
        let names: Vec<String> = pack.entries(1 << 20).unwrap().into_iter().map(|(n, _)| n).collect();
        assert!(names.contains(&"models/gb7/custom/crawler.mdl".to_string()), "{names:?}");
        assert!(pack.text.contains("model = models/gb7/custom/crawler.mdl"), "{}", pack.text);
        // a mode: an Objective Marker's sprite goes with it
        let g = json!({"nodes": [{"type": "fx.marker", "params": {"sprite": "sprites/custom/goal.spr"}}, {"type": "prop.spawn", "params": {"model": "models/custom/crawler.mdl"}}]});
        let files = super::super::creaturepack::npc_files_in_graph_json(&g);
        assert!(super::super::creaturepack::any_custom(&hl, "cstrike", &files));
        let pack = super::super::creaturepack::Pack::default().with_npc(&hl, "cstrike", &files, "gb7").unwrap();
        let names: Vec<String> = pack.entries(1 << 20).unwrap().into_iter().map(|(n, _)| n).collect();
        assert!(names.contains(&"sprites/gb7/custom/goal.spr".to_string()) && names.contains(&"models/gb7/custom/crawler.mdl".to_string()), "{names:?}");
        let mut gv = g.clone();
        pack.rewrite_graph(&mut gv);
        assert_eq!(gv["nodes"][0]["params"]["sprite"], "sprites/gb7/custom/goal.spr");
        // a map naming it: the doctor finds it here (not the game's own) and the .res lists it
        let ents = "{\n\"classname\" \"worldspawn\"\n}\n{\n\"classname\" \"cycler\"\n\"model\" \"models/custom/crawler.mdl\"\n}\n";
        let checks = super::super::doctor::file_checks(&crate::mapcopy::Finder::default(), &hl, "cstrike", "qa_map", ents);
        let c = checks.iter().find(|c| c.rel == "models/custom/crawler.mdl").expect("the doctor checks it");
        assert!(matches!(c.found, super::super::doctor::Found::Here { stock: false, .. }), "{:?}", c.found);
        assert!(super::super::doctor::res_wanted(&checks).contains(&"models/custom/crawler.mdl".to_string()));
        let _ = std::fs::remove_dir_all(&hl);
    }

    fn weapons_ini(hl: &Path, text: &str) {
        let ini = hl.join("cstrike").join(super::super::weapons::FILE_REL);
        std::fs::create_dir_all(ini.parent().unwrap()).unwrap();
        std::fs::write(&ini, text).unwrap();
    }

    /// (player report, 2.0.1) An imported model whose game path is past the engine's 63 letters
    /// was written, but no picker ever listed it: the name is refused instead, saying how long
    /// it may be, and the longest name that fits is listed.
    #[test]
    fn a_name_too_long_for_the_game_is_refused_and_the_longest_that_fits_is_listed() {
        let hl = game("long");
        let long = format!("v_{}.mdl", "a".repeat(44)); // models/custom/ + 50 letters = 64
        let e = import_to_game(&hl, "cstrike", "model", vec![(long.clone(), MDL.to_vec())], None).unwrap_err();
        assert!(e.contains("too long") && e.contains("49"), "{e}");
        assert!(!hl.join("cstrike/models/custom").join(&long).exists());
        let fits = format!("v_{}.mdl", "a".repeat(43));
        let r = import_to_game(&hl, "cstrike", "model", vec![(fits.clone(), MDL.to_vec())], None).unwrap();
        let listed: Vec<String> = super::super::creatures::model_files(&hl, "cstrike").into_iter().map(|m| m.rel).collect();
        assert!(listed.contains(&r["path"].as_str().unwrap().to_string()), "{listed:?}");
        // a sound counts without sound/ (custom/ + 57 letters = 64)
        assert!(import_to_game(&hl, "cstrike", "sound", vec![(format!("{}.wav", "s".repeat(53)), WAV.to_vec())], None).is_err());
        assert!(import_to_game(&hl, "cstrike", "sound", vec![(format!("{}.wav", "s".repeat(52)), WAV.to_vec())], None).is_ok());
        let _ = std::fs::remove_dir_all(&hl);
    }

    /// (player report, 2.0.1: "I can't reimport it without renaming it") A model you imported
    /// before can be replaced under its own name: the weapons naming it keep it (they get the new
    /// one), the old file is backed up, and an old textures file the new model doesn't have goes.
    /// Someone else's file of that name (another folder the game reads) is never replaced.
    #[test]
    fn a_model_you_added_is_replaced_under_its_own_name_and_weapons_keep_it() {
        let hl = game("replace");
        let first = vec![("v_gun.mdl".to_string(), mdl_with(0, 1)), ("v_gunT.mdl".to_string(), b"IDST old tex".to_vec())];
        import_to_game(&hl, "cstrike", "model", first, None).unwrap();
        weapons_ini(&hl, "[gun]\nname = Gun\nbase = ak47\nmodel_v = models/custom/v_gun.mdl\n");
        // the same name again: taken, but it's yours, so it can be replaced; the gun uses it
        let fixed = || vec![("v_gun.mdl".to_string(), mdl_with(1, 1))];
        let t = import_to_game(&hl, "cstrike", "model", fixed(), None).unwrap();
        assert_eq!(t["taken"]["replaceable"], true, "{t}");
        assert_eq!(t["taken"]["usedBy"][0]["name"], "gun", "{t}");
        assert_eq!(t["taken"]["files"], json!(["models/custom/v_gun.mdl", "models/custom/v_gunT.mdl"]), "every file it changes is named: {t}");
        let r = import_to_game_as(&hl, "cstrike", "model", fixed(), None, true).unwrap();
        assert_eq!((r["ok"].as_bool(), r["replaced"].as_bool(), r["path"].as_str()), (Some(true), Some(true), Some("models/custom/v_gun.mdl")), "{r}");
        assert_eq!(std::fs::read(hl.join("cstrike/models/custom/v_gun.mdl")).unwrap(), mdl_with(1, 1));
        assert!(!hl.join("cstrike/models/custom/v_gunT.mdl").exists(), "the old textures file would shadow nothing but travel with it");
        let f = super::super::weapons::Files { hl: hl.clone(), game: "cstrike".into(), dir: hl.join("cstrike"), label: String::new() };
        let ws = super::super::weapons::every(&f.dir);
        assert!(super::super::weapons::missing_files(&f, &ws[0]).is_empty(), "the gun still finds its model");
        // someone else's file of that name: never replaced
        std::fs::create_dir_all(hl.join("valve/models/custom")).unwrap();
        std::fs::write(hl.join("valve/models/custom/p_theirs.mdl"), b"IDST theirs").unwrap();
        let t = import_to_game(&hl, "cstrike", "model", vec![("p_theirs.mdl".into(), MDL.to_vec())], None).unwrap();
        assert_eq!(t["taken"]["replaceable"], false, "{t}");
        assert!(import_to_game_as(&hl, "cstrike", "model", vec![("p_theirs.mdl".into(), MDL.to_vec())], None, true).unwrap_err().contains("Only a file you added"));
        assert_eq!(std::fs::read(hl.join("valve/models/custom/p_theirs.mdl")).unwrap(), b"IDST theirs");
        let _ = std::fs::remove_dir_all(&hl);
    }

    /// (player report, 2.0.1: "you can't remove models") A model you added can be removed, with
    /// its textures file; the answer names the weapons that still used it. Removing the weapon
    /// first leaves nothing behind that blocks importing the model again once it's removed, and
    /// the game's own or another folder's files are never removed here.
    #[test]
    fn a_model_you_added_is_removed_and_can_be_imported_again() {
        let hl = game("remove");
        import_to_game(&hl, "cstrike", "model", vec![("w_gun.mdl".into(), mdl_with(0, 1)), ("w_gunT.mdl".into(), b"IDST tex".to_vec())], None).unwrap();
        // a file named like a sequence file the header doesn't have: not the model's, it stays
        std::fs::write(hl.join("cstrike/models/custom/w_gun01.mdl"), b"IDST someone else's").unwrap();
        let set: Vec<String> = removal_set(&hl, "cstrike", "models/custom/w_gun.mdl").unwrap().into_iter().map(|(r, _)| r).collect();
        assert_eq!(set, ["models/custom/w_gun.mdl", "models/custom/w_gunT.mdl"]);
        weapons_ini(&hl, "[gun]\nname = Gun\nbase = ak47\nmodel_w = models/custom/w_gun.mdl\n");
        let r = remove_from_game(&hl, "cstrike", "model", "models/custom/w_gun.mdl").unwrap();
        assert_eq!(r["usedBy"][0]["name"], "gun", "{r}");
        assert_eq!(r["removed"].as_array().unwrap().len(), 2, "{r}");
        assert!(!hl.join("cstrike/models/custom/w_gun.mdl").exists() && !hl.join("cstrike/models/custom/w_gunT.mdl").exists());
        assert!(hl.join("cstrike/models/custom/w_gun01.mdl").exists());
        // the weapon removed, the model imported again: not taken
        weapons_ini(&hl, "");
        let again = import_to_game(&hl, "cstrike", "model", vec![("w_gun.mdl".into(), MDL.to_vec())], None).unwrap();
        assert_eq!(again["ok"], true, "{again}");
        // what isn't yours stays
        std::fs::write(hl.join("valve/models/v_hl.mdl"), MDL).unwrap();
        std::fs::write(hl.join("cstrike/models/v_ak47.mdl"), MDL).unwrap();
        assert!(remove_from_game(&hl, "cstrike", "model", "models/v_hl.mdl").unwrap_err().contains("Only files you added"));
        assert!(remove_from_game(&hl, "cstrike", "model", "models/v_ak47.mdl").is_err());
        assert!(remove_from_game(&hl, "cstrike", "model", "models/custom/../../liblist.gam").is_err());
        assert!(remove_from_game(&hl, "cstrike", "model", "models/custom/nothere.mdl").unwrap_err().contains("isn't in your game"));
        assert!(hl.join("valve/models/v_hl.mdl").exists() && hl.join("cstrike/models/v_ak47.mdl").exists());
        // a model Textures & models added (on its record): its textures file goes only when it's
        // on the record too, and a game file is never one, even when the record names it
        std::fs::write(hl.join("cstrike/models/qa_reg.mdl"), mdl_with(0, 3)).unwrap();
        for f in ["qa_regT.mdl", "qa_reg01.mdl", "qa_reg02.mdl", "hostage01.mdl"] {
            std::fs::write(hl.join("cstrike/models").join(f), b"IDST").unwrap();
        }
        register(&["cstrike/models/qa_reg.mdl", "cstrike/models/qa_reg01.mdl", "cstrike/models/hostage01.mdl"]);
        assert!(yours_in_game(&hl, "cstrike", "models/hostage01.mdl").is_none(), "the game's own file");
        let r = remove_from_game(&hl, "cstrike", "model", "models/qa_reg.mdl").unwrap();
        assert_eq!(r["removed"], json!(["models/qa_reg.mdl", "models/qa_reg01.mdl"]), "{r}");
        assert!(hl.join("cstrike/models/qa_regT.mdl").exists() && hl.join("cstrike/models/qa_reg02.mdl").exists() && hl.join("cstrike/models/hostage01.mdl").exists());
        let _ = std::fs::remove_dir_all(&hl);
    }

    /// Nothing is written over or taken away without its backup: outside a game folder the
    /// backups cover, a removal stops before anything goes.
    #[test]
    fn no_backup_no_removal() {
        let hl = std::env::temp_dir().join(format!("ls-assetimport-nobackup-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&hl);
        std::fs::create_dir_all(hl.join("cstrike/models/custom")).unwrap();
        std::fs::write(hl.join("cstrike/models/custom/v_safe.mdl"), MDL).unwrap();
        assert!(remove_from_game(&hl, "cstrike", "model", "models/custom/v_safe.mdl").is_err());
        assert!(hl.join("cstrike/models/custom/v_safe.mdl").exists(), "kept: no backup could be made");
        let _ = std::fs::remove_dir_all(&hl);
    }

    /// Files picked with the system dialog whose name was taken wait under a token: a new name or
    /// replace takes them without the dialog opening again.
    #[test]
    fn picked_files_wait_under_a_token_when_the_name_is_taken() {
        let hl = game("token");
        import_to_game(&hl, "cstrike", "model", vec![("v_tok.mdl".into(), MDL.to_vec())], None).unwrap();
        let t = import_held(&hl, "cstrike", "model", vec![("v_tok.mdl".into(), b"IDST new".to_vec())], None, &None, false, None).unwrap();
        let token = t["taken"]["token"].as_str().unwrap().to_string();
        let (files, _) = held(&token, "model").unwrap();
        assert!(held(&token, "sound").is_none(), "only for its own kind");
        let r = import_held(&hl, "cstrike", "model", files, None, &None, true, Some(&token)).unwrap();
        assert_eq!(r["replaced"], true, "{r}");
        assert_eq!(std::fs::read(hl.join("cstrike/models/custom/v_tok.mdl")).unwrap(), b"IDST new");
        assert!(held(&token, "model").is_none(), "let go once done");
        let _ = std::fs::remove_dir_all(&hl);
    }

    #[test]
    fn the_games_own_names_and_places_are_never_used() {
        let hl = game("stock");
        // a stock model name goes to models/custom/ (never the game's own place) and is refused
        // there as the game's own name
        let r = import_to_game(&hl, "cstrike", "model", vec![("v_ak47.mdl".into(), MDL.to_vec())], None);
        assert!(r.unwrap_err().contains("own file called v_ak47.mdl"));
        assert!(!hl.join("cstrike/models/v_ak47.mdl").exists() && !hl.join("cstrike/models/custom/v_ak47.mdl").exists());
        let _ = std::fs::remove_dir_all(&hl);
    }
}
