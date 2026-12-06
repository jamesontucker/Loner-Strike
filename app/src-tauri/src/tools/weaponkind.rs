//! A shared custom weapon (Community's "weapon" kind): one of your Weapon Studio weapons packed
//! with its own models, sounds and sprites under your name (`gb<member id>_<name>`), a preview
//! picture, and the usual manifest and readme. Get installs it as a managed block in
//! weapons.ini (the creatures' block format, tools/creaturepack.rs); uninstalling takes the block
//! and the files only it wrote. Remix copies an installed one into your own part of weapons.ini,
//! crediting the original.
//!
//! Package:
//!   weapons/weapons.ini, models/lsw/gb<id>/….mdl, sound/lsw/gb<id>/….wav,
//!   sprites/lsw/gb<id>/….spr, sprites/weapon_lsw_<name>.txt, weapons/preview.png|jpg,
//!   loner-strike.json, README.txt
//! Every path read from a package, written or removed goes through weapons::safe_rel and stays
//! inside its folder (weapons::inside).

use super::community::{decode_shot, md5_hex, package_refusal, Item, Kind, Package, PublishReq, Shot, SCHEMA, TAG_TITLE, TAG_VALUE};
use super::communitylib::{Credit, Installed};
use super::creaturepack as cp;
use super::weapons::{self, Weapon, FILE_REL};
use super::{blocking, json_answer, Fail};
use crate::server::Shared;
use axum::extract::{Path as UrlPath, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};

pub const MAX_ZIP: u64 = 64 << 20;
const PREVIEW: &str = "weapons/preview";
const PACK_INI: &str = "weapons/weapons.ini";

/// A shared weapon as the community list shows it (`weapons` on an entry).
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[serde(default)]
pub struct ItemWeapon {
    pub name: String,
    /// it brings its own view model
    pub model: bool,
    /// how many of its own sounds it brings
    pub sounds: u32,
}

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn one_line(s: &str, max: usize) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(max).collect()
}

fn credit_key(name: &str) -> String {
    format!("weapon:{name}")
}

fn read_ini(dir: &Path) -> String {
    crate::sys::read_latin1(&dir.join(FILE_REL)).unwrap_or_default()
}

/// A shared weapon's name: `gb<id>_<name>`, 24 at most (the HUD's weapon_lsw_ name).
pub fn shared_name(ns: &str, name: &str) -> String {
    let mut n = format!("{ns}_{name}");
    n.truncate(weapons::MAX_NAME);
    n.trim_end_matches('_').to_string()
}

/// Is `name` one of someone's shared weapons (`gb<digits>_…`)?
pub fn is_shared_name(name: &str) -> bool {
    name.strip_prefix("gb").and_then(|r| r.split_once('_')).is_some_and(|(d, rest)| !d.is_empty() && d.bytes().all(|c| c.is_ascii_digit()) && !d.starts_with('0') && !rest.is_empty())
}

/// Your weapon `name` (in your own part of weapons.ini, not one from Community).
fn own_weapon(ini: &str, name: &str) -> Result<Weapon, String> {
    let n = name.trim().to_ascii_lowercase();
    if is_shared_name(&n) {
        return Err(format!("{n} came from Community. Remix it to make your own copy, then share that."));
    }
    let (user, _) = cp::split_blocks(ini);
    weapons::parse(&user).into_iter().find(|w| w.name == n).ok_or_else(|| format!("There's no weapon called {n} in your weapons. Save it in Weapon Studio first."))
}

/// A file the weapon names that isn't the game's own (doctor's stock lists): it goes with it.
fn custom(rel: &str) -> bool {
    !rel.is_empty() && weapons::safe_rel(rel) && !crate::fastdl::valves(rel)
}

/// Where a custom file goes in the package (and in the game it's installed in).
fn relocated(rel: &str, ns: &str) -> String {
    let mut parts = rel.splitn(2, '/');
    let top = parts.next().unwrap_or("");
    let file = rel.rsplit('/').next().unwrap_or(rel);
    format!("{top}/lsw/{ns}/{file}")
}

/// The weapon renamed and its custom files moved under the namespace, with the files to pack
/// (path in the game → path in the package).
pub fn pack(w: &Weapon, ns: &str) -> (Weapon, Vec<(String, String)>) {
    let mut out = w.clone();
    out.name = shared_name(ns, &w.name);
    let mut files: Vec<(String, String)> = Vec::new();
    let mut take = |rel: &str| -> String {
        if !custom(rel) {
            return rel.to_string();
        }
        let to = relocated(rel, ns);
        if !files.iter().any(|(_, t)| *t == to) {
            files.push((rel.to_string(), to.clone()));
        }
        to
    };
    out.model_v = take(&w.model_v);
    out.model_p = take(&w.model_p);
    out.model_w = take(&w.model_w);
    out.proj_model = take(&w.proj_model);
    out.hud = take(&w.hud);
    let snd = |list: &str, take: &mut dyn FnMut(&str) -> String| -> String {
        list.split_whitespace().map(|s| take(&format!("sound/{s}")).trim_start_matches("sound/").to_string()).collect::<Vec<_>>().join(" ")
    };
    out.snd_fire = snd(&w.snd_fire, &mut take);
    out.snd_reload = snd(&w.snd_reload, &mut take);
    // the creative layer: effect sprites, the item's model and sound; other weapons it names
    // (split children, mode switches) carry the same namespace (they're packed with it)
    out.more = super::weaponlayer::rewrite(&w.more, &mut |rel: &str| if weapons::safe_rel(rel) { take(rel) } else { rel.to_string() }, &|n: &str| shared_name(ns, n));
    (out, files)
}

/// A weapon and every weapon it needs (split children, mode switches, spawned projectiles),
/// each once, the weapon first. Err when one it needs isn't in your weapons.
pub fn with_needs(ini: &str, name: &str) -> Result<Vec<Weapon>, String> {
    let first = own_weapon(ini, name)?;
    let (user, _) = cp::split_blocks(ini);
    let all = weapons::parse(&user);
    let mut out = vec![first];
    let mut i = 0;
    while i < out.len() {
        for n in super::weaponlayer::needs(&out[i].more) {
            if out.iter().any(|w| w.name == n) {
                continue;
            }
            let w = all.iter().find(|w| w.name == n).cloned().ok_or_else(|| format!("{} needs {n}, which isn't in your weapons: save it in Weapon Studio first.", out[0].name))?;
            out.push(w);
        }
        i += 1;
        if out.len() > 8 {
            return Err("That weapon needs more than 8 others: share fewer at once.".into());
        }
    }
    Ok(out)
}

pub fn readiness(dir: &Path, lib: &Path, name: &str) -> Result<Value, String> {
    let list = with_needs(&read_ini(dir), name)?;
    let w = list[0].clone();
    let mut files: Vec<(String, String)> = Vec::new();
    for x in &list {
        for f in pack(x, "gb0").1 {
            if !files.contains(&f) {
                files.push(f);
            }
        }
    }
    let missing: Vec<String> = files.iter().filter(|(from, _)| weapons::inside(dir, from).map(|p| !p.is_file()).unwrap_or(true)).map(|(f, _)| f.clone()).collect();
    let blockers: Vec<Value> = missing.iter().map(|f| json!(format!("The game doesn't have {f}: put it back or pick another file."))).collect();
    let credit = super::communitylib::credits(lib).get(&credit_key(&w.name)).cloned();
    let includes: Vec<String> = files.iter().map(|(f, _)| f.clone()).collect();
    let needs: Vec<String> = list.iter().skip(1).map(|x| x.name.clone()).collect();
    let mut blockers = blockers;
    let mut logic: Vec<String> = Vec::new();
    for x in &list {
        match logic_graph(&super::studio::graphs_dir(), &x.name) {
            Ok(Some(_)) => logic.push(x.name.clone()),
            Ok(None) => {}
            Err(e) => blockers.push(json!(e)),
        }
    }
    Ok(json!({"name": w.name, "display": w.display, "includes": includes, "needs": needs, "logic": logic, "blockers": blockers, "remixOf": credit, "member": super::community::known_member()}))
}

#[derive(Deserialize, Default, Clone)]
#[serde(default)]
pub struct WeaponPublishReq {
    #[serde(flatten)]
    pub publish: PublishReq,
    /// the preview picture (PNG or JPEG, base64): the studio's 3D view
    pub preview: Shot,
}

pub fn build_package(dir: &Path, game: &str, lib: &Path, name: &str, req: &WeaponPublishReq, out_dir: &Path) -> Result<Package, String> {
    let list = with_needs(&read_ini(dir), name)?;
    let w = list[0].clone();
    let title = one_line(&req.publish.title, 80);
    let author = one_line(&req.publish.author, 40);
    if title.is_empty() || author.is_empty() {
        return Err("Give it a name and say who made it (your GameBanana name).".into());
    }
    let member = if req.publish.member > 0 { req.publish.member } else { super::community::known_member() };
    let ns = cp::namespace_of(member).ok_or("Add your GameBanana profile link: shared weapons are named for your GameBanana account.")?;
    // the weapon and what it needs (split children, mode switches), all under the namespace
    let mut shared_list: Vec<Weapon> = Vec::new();
    let mut files: Vec<(String, String)> = Vec::new();
    for x in &list {
        let (sx, fx) = pack(x, &ns);
        shared_list.push(sx);
        for f in fx {
            if !files.contains(&f) {
                files.push(f);
            }
        }
    }
    let shared = shared_list[0].clone();
    // each weapon's logic graph (Game Mode Studio) travels with it, renamed for the namespace,
    // with the files it names; the app that installs it builds it (nothing compiled is shared)
    let mut logic: Vec<(String, Vec<u8>)> = Vec::new();
    for (x, sx) in list.iter().zip(shared_list.iter()) {
        if let Some(g) = logic_graph(&super::studio::graphs_dir(), &x.name)? {
            let (lg, lf) = pack_logic(&g, &sx.name, &ns);
            for f in lf {
                if !files.contains(&f) {
                    files.push(f);
                }
            }
            logic.push((format!("logic/{}.graph.json", lg.mode.id), serde_json::to_vec_pretty(&lg).map_err(|e| e.to_string())?));
        }
    }
    let (pic, ext) = if req.preview.data.is_empty() { return Err("Add a preview picture (the 3D view).".into()) } else { decode_shot(&req.preview)? };
    let remix_of: Option<Credit> = super::communitylib::credits(lib).get(&credit_key(&w.name)).cloned();
    let item = Item {
        kind: Kind::Weapon,
        name: title.clone(),
        author: author.clone(),
        summary: one_line(&req.publish.summary, 400),
        weapons: list
            .iter()
            .zip(shared_list.iter())
            .map(|(x, sx)| ItemWeapon { name: sx.name.clone(), model: custom(&x.model_v), sounds: x.snd_fire.split_whitespace().chain(x.snd_reload.split_whitespace()).filter(|s| custom(&format!("sound/{s}"))).count() as u32 })
            .collect(),
        remix_of: remix_of.clone(),
        added: now(),
        updated: now(),
        ..Default::default()
    };
    let mut readme = format!(
        "{title}\r\nby {author}\r\n\r\n{}\r\n\r\nA custom weapon for Counter-Strike 1.6 and Condition Zero with Loner-Strike (lonerstrike.com): no client mod, players download the files.\r\nIn the app: Tools > Community, Get. Its name is {}: modes offer it by that name.\r\n",
        item.summary, shared.name
    );
    if let Some(r) = &remix_of {
        readme.push_str(&format!("\r\nA remix of {} by {} (https://gamebanana.com/mods/{}).\r\n", r.name, r.author, r.gb));
    }
    readme.push_str("\r\nBy hand: add weapons/weapons.ini to cstrike/addons/amxmodx/configs/gamemodes/weapons.ini and copy models/, sound/ and sprites/ into cstrike.\r\n");
    let manifest = json!({"schema": SCHEMA, "app": env!("CARGO_PKG_VERSION"), "item": item});
    let section = weapons::write("", &shared_list);
    let mut entries: Vec<(String, Vec<u8>)> = vec![
        ("README.txt".into(), readme.into_bytes()),
        ("loner-strike.json".into(), serde_json::to_vec_pretty(&manifest).unwrap_or_default()),
        (format!("{PREVIEW}.{ext}"), pic.clone()),
        (PACK_INI.into(), section.into_bytes()),
    ];
    let mut size: u64 = 0;
    for (from, to) in &files {
        let p = weapons::inside(dir, from).filter(|p| p.is_file()).ok_or_else(|| format!("The game doesn't have {from}."))?;
        let body = std::fs::read(&p).map_err(|e| format!("Couldn't read {from} ({e})."))?;
        size += body.len() as u64;
        if size > MAX_ZIP {
            return Err("The weapon's files are too big to share (64 MB at most).".into());
        }
        entries.push((to.clone(), body));
    }
    // each weapon's HUD entry under its shared name (items and parts have none)
    for (x, sx) in list.iter().zip(shared_list.iter()).filter(|(x, _)| !x.is_item() && !x.is_part()) {
        let hud = std::fs::read_to_string(dir.join("sprites").join(format!("weapon_lsw_{}.txt", x.name))).unwrap_or_default();
        let hud = if hud.is_empty() { weapons::hud_txt(sx, None) } else { hud_with_sheet(&hud, sx) };
        entries.push((format!("sprites/weapon_lsw_{}.txt", sx.name), hud.into_bytes()));
    }
    entries.extend(logic);
    let contents: Vec<String> = entries.iter().map(|e| e.0.clone()).collect();
    if let Some(why) = package_refusal(&item, &contents) {
        return Err(why);
    }
    let _ = game;
    std::fs::create_dir_all(out_dir).map_err(|e| format!("Couldn't make the packages folder ({e})."))?;
    let stem = format!("{}-weapon-loner-strike", shared.name);
    let mut buf = std::io::Cursor::new(Vec::new());
    {
        let mut z = zip::ZipWriter::new(&mut buf);
        let opts = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        for (path, body) in &entries {
            z.start_file(path.as_str(), opts).map_err(|e| e.to_string())?;
            z.write_all(body).map_err(|e| e.to_string())?;
        }
        z.finish().map_err(|e| e.to_string())?;
    }
    let bytes = buf.into_inner();
    crate::sys::write_atomic(&out_dir.join(format!("{stem}.zip")), &bytes).map_err(|e| format!("Couldn't save the package ({e})."))?;
    let shot_dir = out_dir.join(format!("{stem}-screenshots"));
    let _ = std::fs::remove_dir_all(&shot_dir);
    std::fs::create_dir_all(&shot_dir).map_err(|e| format!("Couldn't save the preview ({e})."))?;
    let shot = format!("{stem}-1.{ext}");
    std::fs::write(shot_dir.join(&shot), &pic).map_err(|e| format!("Couldn't save the preview ({e})."))?;
    let pkg = Package {
        file: format!("{stem}.zip"),
        size: bytes.len() as u64,
        md5: md5_hex(&bytes),
        sha256: Sha256::digest(&bytes).iter().map(|b| format!("{b:02x}")).collect(),
        contents,
        screenshots: vec![shot],
        item,
        warnings: vec![],
    };
    let _ = std::fs::write(out_dir.join(format!("{stem}.json")), serde_json::to_vec_pretty(&pkg).unwrap_or_default());
    Ok(pkg)
}

/// A HUD entry with its weapon-list picture pointed at the shared sheet.
fn hud_with_sheet(txt: &str, w: &Weapon) -> String {
    if w.hud.is_empty() {
        return txt.to_string();
    }
    let sheet = w.hud.trim_start_matches("sprites/").trim_end_matches(".spr");
    txt.lines()
        .map(|l| {
            let f: Vec<&str> = l.split_whitespace().collect();
            if f.len() >= 7 && (f[0] == "weapon" || f[0] == "weapon_s") {
                format!("{}\t\t\t{} {sheet}\t{}\t{}\t{}\t{}", f[0], f[1], f[3], f[4], f[5], f[6])
            } else {
                l.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n"
}

pub fn gamebanana_form(p: &Package) -> Value {
    let it = &p.item;
    let name = it.weapons.first().map(|w| w.name.as_str()).unwrap_or("");
    let mut text = format!(
        "{}\n\nA custom weapon for Loner-Strike (lonerstrike.com): open Tools > Community in the app and click Get. Its name is {name}; modes offer it by that name, and bots buy and use it. No client mod: nothing in the download runs code, it's a weapons.ini section with its model, sounds and sprites.\n",
        it.summary
    );
    if let Some(r) = &it.remix_of {
        text.push_str(&format!("\n- A remix of {} by {} (https://gamebanana.com/mods/{})", r.name, r.author, r.gb));
    }
    json!({
        "submitUrl": "https://gamebanana.com/mods/add", "game": "Counter-Strike 1.6", "category": "Skins > Weapons",
        "title": it.name, "text": text, "tag": {"title": TAG_TITLE, "value": TAG_VALUE}, "file": p.file, "md5": p.md5,
    })
}

/// Puts a block (id `id`) of shared weapons into `game_dir` from an unpacked package `src`: only
/// weapons named for `namespace`, their files where the game has none (a different file there is
/// kept), the block replacing one of the same id. Returns (names, kept files).
pub fn install_block(game_dir: &Path, src: &Path, id: &str, namespace: &str) -> Result<(Vec<String>, Vec<String>), String> {
    if !cp::valid_id(id) {
        return Err("That package can't be named in weapons.ini.".into());
    }
    let text = std::fs::read(src.join(PACK_INI)).map(|b| b.iter().map(|c| *c as char).collect::<String>()).map_err(|_| "This download has no weapon in it (weapons/weapons.ini).".to_string())?;
    let list = weapons::parse(&text);
    if list.is_empty() {
        return Err("This download has no weapon in it (weapons/weapons.ini).".into());
    }
    let prefix = format!("{namespace}_");
    if let Some(w) = list.iter().find(|w| !w.name.starts_with(&prefix)) {
        return Err(format!("{} isn't named for who shared it: it wasn't installed.", w.name));
    }
    if let Some(p) = weapons::check(&list).into_iter().find(|p| p.error) {
        return Err(format!("{}: {}", p.at, p.text));
    }
    let mut files: Vec<String> = Vec::new();
    for w in &list {
        for f in super::weaponsend::files_of(w) {
            if !files.iter().any(|x| x.eq_ignore_ascii_case(&f)) {
                files.push(f);
            }
        }
    }
    // (the block's previous version first: an update replaces it)
    super::weaponsend::drop_block(game_dir, id)?;
    let mut wrote: Vec<String> = Vec::new();
    let mut kept: Vec<String> = Vec::new();
    for rel in &files {
        let (Some(from), Some(dest)) = (weapons::inside(src, rel), weapons::inside(game_dir, rel)) else { continue };
        if !from.is_file() || std::fs::symlink_metadata(&from).map(|m| !m.is_file()).unwrap_or(true) {
            continue;
        }
        if dest.exists() {
            if !crate::archive::same_file(&from, &dest) {
                kept.push(rel.clone());
            }
            continue;
        }
        if let Some(d) = dest.parent() {
            std::fs::create_dir_all(d).map_err(|e| format!("Couldn't copy {rel} ({e})."))?;
        }
        std::fs::copy(&from, &dest).map_err(|e| format!("Couldn't copy {rel} ({e})."))?;
        wrote.push(rel.clone());
    }
    let names: Vec<String> = list.iter().map(|w| w.name.clone()).collect();
    let body = weapons::write("", &list);
    let b = format!("; >>> from {id}\n; owner: {namespace}\n; types: {}\n; files: {}\n{}{}; <<< end {id}\n", names.join(" "), files.join(" "), if wrote.is_empty() { String::new() } else { format!("; wrote: {}\n", wrote.join(" ")) }, body);
    let p = game_dir.join(FILE_REL);
    let (user, mut blocks) = cp::split_blocks(&read_ini(game_dir));
    let (_, mut new) = cp::split_blocks(&b);
    blocks.append(&mut new);
    super::weaponsend::write_ini(&p, &cp::join_blocks(&user, &blocks), "Install a shared weapon")?;
    Ok((names, kept))
}

pub fn install(game_dir: &Path, src: &Path, namespace: &str, mut note: Installed) -> Result<Value, String> {
    let names: Vec<String> = crate::archive::walk(src).iter().filter_map(|p| p.strip_prefix(src).ok().map(|r| r.to_string_lossy().replace('\\', "/"))).collect();
    if let Some(why) = package_refusal(&Item { kind: Kind::Weapon, ..Default::default() }, &names) {
        return Err(why);
    }
    let (types, kept) = install_block(game_dir, src, &note.key(), namespace)?;
    note.installed = now();
    note.pending = 0;
    super::communitylib::save(&super::communitylib::lib_dir(), &note)?;
    let mut msg = format!("Added {}. Modes offer it from the next map (Weapon Studio > Modes).", types.join(", "));
    if !kept.is_empty() {
        msg.push_str(&format!(" Kept your own {} (a different file of that name).", kept.join(", ")));
    }
    Ok(json!({"ok": true, "kind": "weapon", "types": types, "kept": kept, "message": msg}))
}

// ---- what a mode needs (a shared mode says which custom weapons it uses) ----------------------

/// The custom weapons a mode graph uses: its offer list, and any setting that names `lsw:<name>`.
pub fn weapons_used(g: &super::studio::graph::Graph) -> Vec<String> {
    let mut out: Vec<String> = g.weapons.iter().map(|o| o.weapon.clone()).collect();
    for n in &g.nodes {
        for v in n.params.values() {
            if let Some(name) = v.as_str().and_then(|t| t.strip_prefix("lsw:")) {
                out.push(name.to_string());
            }
        }
    }
    out.retain(|n| weapons::valid_name(n));
    out.sort();
    out.dedup();
    out
}

/// Of these, the ones this game doesn't have (yours or installed).
pub fn weapons_missing(game_dir: &Path, used: &[String]) -> Vec<String> {
    let have: Vec<String> = weapons::every(game_dir).into_iter().map(|w| w.name).collect();
    used.iter().filter(|n| !have.contains(n)).cloned().collect()
}

// ---- a weapon's logic graph (Game Mode Studio, docs/WEAPONS.md §7.5) ----------------------------

/// The graph id a weapon's logic has (24 letters at most, like the UI's logicId).
pub fn logic_id(name: &str) -> String {
    let mut id = format!("lsw_{name}");
    id.truncate(24);
    id.trim_end_matches('_').to_string()
}

/// Your weapon `name`'s logic graph, when it has one (a graph `lsw_<name>` marked with it).
/// Err when it has problems the Studio wouldn't build.
pub fn logic_graph(graphs: &Path, name: &str) -> Result<Option<super::studio::graph::Graph>, String> {
    let p = graphs.join(format!("{}.graph.json", logic_id(name)));
    if !p.is_file() {
        return Ok(None);
    }
    let text = crate::caps::read_text(&p, "weapon's logic graph", 2 << 20)?;
    let g = super::studio::graph::parse(&text)?;
    if g.mode.weapon != name {
        return Ok(None);
    }
    if super::studio::graph::has_errors(&super::studio::graph::validate(&g)) {
        return Err(format!("{name}'s logic graph has problems: fix them in Game Mode Studio first."));
    }
    Ok(Some(g))
}

/// A logic graph for its shared weapon: its id and weapon renamed, its weapon events filtered to
/// it, its custom files moved under the namespace (path in the game, path in the package).
pub fn pack_logic(g: &super::studio::graph::Graph, shared: &str, ns: &str) -> (super::studio::graph::Graph, Vec<(String, String)>) {
    let mut out = g.clone();
    out.mode.id = logic_id(shared);
    out.mode.weapon = shared.to_string();
    let mut files: Vec<(String, String)> = Vec::new();
    for n in out.nodes.iter_mut() {
        if n.kind.starts_with("wpn.on_") {
            n.params.insert("name".into(), json!(shared));
        }
        for v in n.params.values_mut() {
            let Some(t) = v.as_str().map(str::to_string) else { continue };
            // (a game file a setting names: models/ and sprites/ as they are, a sound without sound/)
            let (rel, snd) = if t.to_ascii_lowercase().ends_with(".wav") && !t.starts_with("sound/") { (format!("sound/{t}"), true) } else { (t.clone(), false) };
            if !custom(&rel) {
                continue;
            }
            let to = relocated(&rel, ns);
            if !files.iter().any(|(_, x)| *x == to) {
                files.push((rel.clone(), to.clone()));
            }
            *v = json!(if snd { to.trim_start_matches("sound/").to_string() } else { to });
        }
    }
    (out, files)
}

/// Builds the logic graphs a weapon package carries (`logic/*.graph.json`), each only for a
/// weapon `names` just installed, with the Studio's compiler on this computer, and keeps them in
/// the library (`<lib>/<key>/`). Returns the weapons that have logic. A graph that isn't one of
/// these weapons' logic, or won't build, stops the install.
pub fn install_logic(st: &Shared, src: &Path, names: &[String], key: &str) -> Result<Vec<String>, String> {
    let found: Vec<PathBuf> = crate::archive::walk(src).into_iter().filter(|p| p.to_string_lossy().to_ascii_lowercase().ends_with(".graph.json")).collect();
    let mut done = Vec::new();
    for p in found {
        let text = crate::caps::read_text(&p, "weapon's logic graph", 2 << 20)?;
        let g = super::studio::graph::parse(&text)?;
        if g.mode.weapon.is_empty() || !names.contains(&g.mode.weapon) || g.mode.id != logic_id(&g.mode.weapon) {
            return Err("Its logic graph isn't for one of its own weapons: it wasn't installed.".into());
        }
        if super::studio::graph::has_errors(&super::studio::graph::validate(&g)) {
            return Err(format!("{}'s logic graph has problems the Studio won't build.", g.mode.weapon));
        }
        let r = super::studio::compile(st, g.clone(), false)?;
        if r["ok"] != json!(true) {
            return Err(format!("{}'s logic couldn't be built on this computer.", g.mode.weapon));
        }
        let dir = super::communitylib::lib_dir().join(key);
        let _ = std::fs::create_dir_all(&dir);
        crate::sys::write_atomic(&dir.join(format!("{}.graph.json", g.mode.id)), text.as_bytes()).map_err(|e| format!("Couldn't keep the logic graph ({e})."))?;
        done.push(g.mode.weapon.clone());
    }
    Ok(done)
}

/// Takes an installed package's weapons (and the files only they wrote) off the game.
pub fn uninstall(game_dir: &Path, id: &str) -> Result<(), String> {
    let users = used_by(game_dir, id);
    if !users.is_empty() {
        return Err(format!("Not removed: {} still use{} it. Remove or change {} first.", users.join(", "), if users.len() == 1 { "s" } else { "" }, if users.len() == 1 { "that" } else { "those" }));
    }
    super::weaponsend::drop_block(game_dir, id)
}

/// What else in this game uses a weapon of block `id`: your own weapons and other installed
/// blocks that need one (split children, mode switches), modes that offer one
/// (`<mode>.weapons.ini`), loot tables and creatures that drop one (`lsw:<name>`).
pub fn used_by(game_dir: &Path, id: &str) -> Vec<String> {
    let text = read_ini(game_dir);
    let (user, blocks) = cp::split_blocks(&text);
    let Some(block) = blocks.iter().find(|b| b.id == id) else { return vec![] };
    let mine: Vec<String> = weapons::parse(&block.body).into_iter().map(|w| w.name).collect();
    if mine.is_empty() {
        return vec![];
    }
    let mut out: Vec<String> = Vec::new();
    let mut add = |s: String| {
        if !out.contains(&s) {
            out.push(s);
        }
    };
    for w in weapons::parse(&user) {
        if super::weaponlayer::needs(&w.more).iter().any(|n| mine.contains(n)) {
            add(format!("your weapon {}", w.name));
        }
    }
    for b in blocks.iter().filter(|b| b.id != id) {
        for w in weapons::parse(&b.body) {
            if super::weaponlayer::needs(&w.more).iter().any(|n| mine.contains(n)) {
                add(format!("the installed weapon {}", w.name));
            }
        }
    }
    // files that name weapons: mode offers, loot tables, creatures
    let cfg = game_dir.join(weapons::MODES_DIR);
    if let Ok(rd) = std::fs::read_dir(&cfg) {
        for e in rd.flatten() {
            let f = e.file_name().to_string_lossy().to_string();
            let low = f.to_ascii_lowercase();
            let offers = low.ends_with(".weapons.ini");
            if !(offers || low.ends_with(".loot.ini") || low == "loot.ini" || low == "creatures.ini") {
                continue;
            }
            let Ok(body) = crate::sys::read_latin1(&e.path()) else { continue };
            let names_it = |n: &str| {
                body.lines().any(|l| {
                    let l = l.split(';').next().unwrap_or("").to_ascii_lowercase();
                    l.contains(&format!("lsw:{n}")) || (offers && l.split_whitespace().next() == Some(n))
                })
            };
            if mine.iter().any(|n| names_it(n)) {
                add(if offers { format!("the mode {}", f.trim_end_matches(".weapons.ini")) } else { f.clone() });
            }
        }
    }
    out
}

/// Copies the installed shared weapon `shared` into your own weapons as `new_name` (or its
/// name without the namespace, made free), crediting where it came from.
pub fn remix(game_dir: &Path, lib: &Path, shared: &str, new_name: Option<&str>) -> Result<String, String> {
    let shared = shared.trim().to_ascii_lowercase();
    let text = read_ini(game_dir);
    let (user, blocks) = cp::split_blocks(&text);
    let (block, w) = blocks.iter().find_map(|b| weapons::parse(&b.body).into_iter().find(|w| w.name == shared).map(|w| (b.id.clone(), w))).ok_or_else(|| format!("{shared} isn't installed."))?;
    let mut own = weapons::parse(&user);
    let taken = |n: &str| own.iter().any(|x| x.name == n) || weapons::base(n).is_some() || is_shared_name(n);
    let name = match new_name.map(str::trim).filter(|n| !n.is_empty()) {
        Some(n) => n.to_ascii_lowercase(),
        None => {
            let stem: String = shared.split_once('_').map(|(_, r)| r).unwrap_or(&shared).chars().take(weapons::MAX_NAME - 3).collect();
            let mut n = 1;
            loop {
                let c = if n == 1 { stem.clone() } else { format!("{stem}_{n}") };
                if !taken(&c) {
                    break c;
                }
                n += 1;
            }
        }
    };
    if weapons::name_problem(&name).is_some() || taken(&name) {
        return Err(format!("{name} can't be used: pick another name."));
    }
    let mut copy = w.clone();
    copy.name = name.clone();
    own.push(copy);
    let new = cp::join_blocks(&format!("{}; Remixed from {shared}\n", weapons::write(&user, &own)), &blocks);
    // its logic graph (from the library) becomes yours too, for your copy
    let lg = lib.join(&block).join(format!("{}.graph.json", logic_id(&shared)));
    if let Ok(text) = crate::caps::read_text(&lg, "weapon's logic graph", 2 << 20) {
        if let Ok(mut g) = super::studio::graph::parse(&text) {
            g.mode.id = logic_id(&name);
            g.mode.weapon = name.clone();
            g.mode.uid = super::studio::graph::new_uid();
            for n in g.nodes.iter_mut().filter(|n| n.kind.starts_with("wpn.on_")) {
                n.params.insert("name".into(), json!(name));
            }
            let dest = super::studio::graphs_dir().join(format!("{}.graph.json", g.mode.id));
            if !dest.exists() {
                let _ = std::fs::create_dir_all(super::studio::graphs_dir());
                crate::sys::write_atomic(&dest, serde_json::to_string_pretty(&g).unwrap_or_default().as_bytes()).map_err(|e| format!("Couldn't copy its logic graph ({e})."))?;
            }
        }
    }
    super::weaponsend::write_ini(&game_dir.join(FILE_REL), &new, "Remix a shared weapon")?;
    let credit = super::communitylib::parse_key(&block)
        .map(|(model, gb)| {
            let it = super::communitylib::load(lib, model, gb);
            Credit { uid: String::new(), model, gb, name: it.as_ref().map(|i| i.name.clone()).unwrap_or_else(|| shared.clone()), author: it.map(|i| i.author).unwrap_or_default() }
        })
        .unwrap_or_else(|| Credit { name: shared.clone(), ..Default::default() });
    let mut all: BTreeMap<String, Credit> = super::communitylib::credits(lib);
    all.insert(credit_key(&name), credit);
    std::fs::create_dir_all(lib).map_err(|e| e.to_string())?;
    crate::sys::write_atomic(&lib.join("remixes.json"), &serde_json::to_vec_pretty(&all).unwrap_or_default()).map_err(|e| format!("Couldn't note where it came from ({e})."))?;
    Ok(name)
}

// ---- routes --------------------------------------------------------------------------------------

fn forbidden() -> Response {
    (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"}))).into_response()
}

fn packages_dir() -> PathBuf {
    crate::localdata::join(&crate::sys::app_dir().join("tools").join("community"), "packages")
}

fn own_game(st: &Shared) -> Result<std::sync::Arc<crate::game::Game>, Fail> {
    st.local_game().ok_or_else(|| Fail::new(StatusCode::OK, "Set up the game on this computer first."))
}

async fn api_ready(State(st): State<Shared>, UrlPath(name): UrlPath<String>) -> Response {
    json_answer(
        blocking(move || {
            let g = own_game(&st)?;
            readiness(&g.dir, &super::communitylib::lib_dir(), &name).map_err(|e| Fail::new(StatusCode::OK, e))
        })
        .await,
    )
}

async fn api_publish(State(st): State<Shared>, h: HeaderMap, UrlPath(name): UrlPath<String>, Json(req): Json<WeaponPublishReq>) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    json_answer(
        blocking(move || {
            let g = own_game(&st)?;
            let pkg = build_package(&g.dir, &g.name, &super::communitylib::lib_dir(), &name, &req, &packages_dir()).map_err(|e| Fail::new(StatusCode::OK, e))?;
            Ok(json!({"package": pkg, "form": super::community::publish_form(&pkg, req.publish.member)}))
        })
        .await,
    )
}

#[derive(Deserialize)]
struct RemixReq {
    name: String,
    #[serde(default)]
    to: String,
}

async fn api_remix(State(st): State<Shared>, h: HeaderMap, Json(r): Json<RemixReq>) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    json_answer(
        blocking(move || {
            let g = own_game(&st)?;
            let name = remix(&g.dir, &super::communitylib::lib_dir(), &r.name, Some(r.to.as_str())).map_err(|e| Fail::new(StatusCode::OK, e))?;
            Ok(json!({"ok": true, "name": name, "message": format!("Made {name}, your own copy of {}. Share it when you've made it yours.", r.name)}))
        })
        .await,
    )
}

pub fn routes() -> Router<Shared> {
    Router::new()
        .route("/api/tools/community/publish-weapon/:name", get(api_ready).post(api_publish).layer(axum::extract::DefaultBodyLimit::max(16 << 20)))
        .route("/api/tools/community/remix-weapon", post(api_remix))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("ls-wkind-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn packs_under_the_namespace_and_installs_as_a_block() {
        let mut w = weapons::defaults("plasma");
        w.model_v = "models/mine/v_plasma.mdl".into();
        w.model_p = "models/p_ak47.mdl".into();
        w.snd_fire = "mine/fire1.wav weapons/ak47-1.wav".into();
        let (p, files) = pack(&w, "gb42");
        assert_eq!(p.name, "gb42_plasma");
        assert_eq!(p.model_v, "models/lsw/gb42/v_plasma.mdl");
        assert_eq!(p.model_p, "models/p_ak47.mdl", "the game's own stays");
        assert_eq!(p.snd_fire, "lsw/gb42/fire1.wav weapons/ak47-1.wav");
        assert_eq!(files.len(), 2);
        assert!(is_shared_name("gb42_plasma") && !is_shared_name("plasma") && !is_shared_name("gb_x"));
        assert_eq!(shared_name("gb123456789", "a_very_long_weapon_name").len(), weapons::MAX_NAME);

        // install: only the uploader's names, files copied, a block; uninstall takes it all off
        let src = tmp("src");
        let game = tmp("game");
        std::fs::create_dir_all(src.join("weapons")).unwrap();
        std::fs::write(src.join(PACK_INI), weapons::write("", &[p.clone()])).unwrap();
        std::fs::create_dir_all(src.join("models/lsw/gb42")).unwrap();
        std::fs::write(src.join("models/lsw/gb42/v_plasma.mdl"), b"IDST").unwrap();
        assert!(install_block(&game, &src, "mod-9", "gb7").unwrap_err().contains("isn't named"));
        let (names, _) = install_block(&game, &src, "mod-9", "gb42").unwrap();
        assert_eq!(names, vec!["gb42_plasma"]);
        assert!(game.join("models/lsw/gb42/v_plasma.mdl").is_file());
        let (own, installed) = weapons::split(&read_ini(&game));
        assert!(own.is_empty() && installed.len() == 1);
        // remix: your own copy, the shared one stays
        let lib = tmp("lib");
        assert_eq!(remix(&game, &lib, "gb42_plasma", None).unwrap(), "plasma");
        let (own, installed) = weapons::split(&read_ini(&game));
        assert_eq!((own.len(), installed.len()), (1, 1));
        uninstall(&game, "mod-9").unwrap();
        assert!(!game.join("models/lsw/gb42/v_plasma.mdl").exists());
        let (own, installed) = weapons::split(&read_ini(&game));
        assert_eq!((own.len(), installed.len()), (1, 0));
        for d in [src, game, lib] {
            let _ = std::fs::remove_dir_all(d);
        }
    }

    #[test]
    fn needs_travel_with_a_shared_weapon_and_used_by_guards_uninstall() {
        // a cluster grenade needs its bomblet; a mode switch needs its other half
        let ini = "[cluster]\nname = Cluster\nprojectile = grenade\nproj_split = bomb\nfx_impact = sprite sprite=sprites/mine/boom.spr\n[bomb]\nname = Bomb\npart = 1\nprojectile = grenade\n[lone]\nname = Lone\non_secondary = mode to=ghost\n";
        let list = with_needs(ini, "cluster").unwrap();
        assert_eq!(list.iter().map(|w| w.name.as_str()).collect::<Vec<_>>(), vec!["cluster", "bomb"]);
        assert!(with_needs(ini, "lone").unwrap_err().contains("ghost"));
        let (p, files) = pack(&list[0], "gb5");
        assert_eq!(p.more["proj_split"], "gb5_bomb");
        assert_eq!(p.more["fx_impact"], "sprite sprite=sprites/lsw/gb5/boom.spr");
        assert!(files.iter().any(|(f, _)| f == "sprites/mine/boom.spr"));

        // installed as one block: both weapons; a mode offering one, and your own weapon needing
        // one, keep it from being removed
        let src = tmp("nsrc");
        let game = tmp("ngame");
        std::fs::create_dir_all(src.join("weapons")).unwrap();
        let shared: Vec<Weapon> = list.iter().map(|w| pack(w, "gb5").0).collect();
        std::fs::write(src.join(PACK_INI), weapons::write("", &shared)).unwrap();
        let (names, _) = install_block(&game, &src, "mod-5", "gb5").unwrap();
        assert_eq!(names.len(), 2);
        assert!(used_by(&game, "mod-5").is_empty());
        let cfg = game.join(weapons::MODES_DIR);
        std::fs::write(cfg.join("mymode.weapons.ini"), "gb5_cluster 3000 any buy\n").unwrap();
        assert_eq!(used_by(&game, "mod-5"), vec!["the mode mymode"]);
        assert!(uninstall(&game, "mod-5").unwrap_err().contains("mymode"));
        std::fs::remove_file(cfg.join("mymode.weapons.ini")).unwrap();
        std::fs::write(cfg.join("loot.ini"), "lsw:gb5_bomb 10 ; a drop\n").unwrap();
        assert_eq!(used_by(&game, "mod-5"), vec!["loot.ini"]);
        std::fs::remove_file(cfg.join("loot.ini")).unwrap();
        let text = read_ini(&game);
        std::fs::write(game.join(FILE_REL), format!("[mine]\nname = Mine\non_hit = spawn proj=gb5_bomb\n{text}")).unwrap();
        assert_eq!(used_by(&game, "mod-5"), vec!["your weapon mine"]);
        assert!(uninstall(&game, "mod-5").is_err());
        let _ = std::fs::remove_dir_all(&src);
        let _ = std::fs::remove_dir_all(&game);
    }

    #[test]
    fn weapon_logic_is_only_a_weapons_and_only_its_own() {
        use super::super::studio;
        let game = tmp("logic");
        let cfg = game.join("addons/amxmodx/configs");
        std::fs::create_dir_all(cfg.join("gamemodes")).unwrap();
        std::fs::create_dir_all(game.join("addons/amxmodx/plugins")).unwrap();
        std::fs::write(cfg.join("gamemodes/modes.ini"), "classic  \"Classic\"  \"\"  \"\"  \"\"\n").unwrap();
        studio::register_weapon_logic(&cfg, "disc", "uid-a", "lsw_disc", "studio_lsw_disc").unwrap();
        // a rebuild is fine; another weapon, or another graph, with that id isn't
        studio::register_weapon_logic(&cfg, "disc", "uid-a", "lsw_disc", "studio_lsw_disc").unwrap();
        assert!(studio::register_weapon_logic(&cfg, "other", "uid-a", "lsw_disc", "studio_lsw_disc").is_err());
        assert!(studio::register_weapon_logic(&cfg, "disc", "uid-b", "lsw_disc", "studio_lsw_disc").is_err());
        // a mode's id is taken, and a weapon logic's id is taken for a mode
        assert!(studio::register_weapon_logic(&cfg, "disc", "uid-a", "classic", "studio_classic").is_err());
        let graphs = tmp("logicgraphs");
        assert!(super::super::communitylib::mode_clash(&game, &graphs, &[], "lsw_disc", super::super::community::Model::Mod, 7).is_some());
        assert_eq!(studio::weapon_logic_line(&game, "studio_lsw_disc"), Some(("disc".into(), "uid-a".into())));
        // uninstall: only the line of that weapon and uid
        std::fs::write(game.join("addons/amxmodx/plugins/studio_lsw_disc.amxx"), b"x").unwrap();
        assert!(!studio::uninstall_weapon_logic(&game, "studio_lsw_disc", Some("other"), None).unwrap());
        assert!(!studio::uninstall_weapon_logic(&game, "studio_lsw_disc", Some("disc"), Some("uid-b")).unwrap());
        assert!(game.join("addons/amxmodx/plugins/studio_lsw_disc.amxx").is_file());
        assert!(studio::uninstall_weapon_logic(&game, "studio_lsw_disc", Some("disc"), Some("uid-a")).unwrap());
        assert!(!game.join("addons/amxmodx/plugins/studio_lsw_disc.amxx").exists());
        assert!(studio::weapon_logic_line(&game, "studio_lsw_disc").is_none());
        // a weapon's block coming off takes its logic along (weaponsend::drop_block)
        studio::register_weapon_logic(&cfg, "gb5_disc", "u", "lsw_gb5_disc", "studio_lsw_gb5_disc").unwrap();
        studio::uninstall_logic_of(&game, &["gb5_disc".to_string()]).unwrap();
        assert!(studio::weapon_logic_line(&game, "studio_lsw_gb5_disc").is_none());
        let _ = std::fs::remove_dir_all(&game);
        let _ = std::fs::remove_dir_all(&graphs);
    }

    #[test]
    fn a_mode_package_or_server_send_cant_be_weapon_logic() {
        let src = tmp("modelogic");
        std::fs::write(src.join("x.graph.json"), r#"{"schema":"loner-strike/graph","version":4,"mode":{"id":"lsw_x","name":"X","weapon":"x"},"nodes":[],"edges":[]}"#).unwrap();
        let e = super::super::communitylib::mode_graph(&src).unwrap_err();
        assert!(e.contains("weapon's logic"), "{e}");
        let _ = std::fs::remove_dir_all(&src);
    }

    #[test]
    fn logic_graphs_travel_renamed_with_their_files() {
        let g = super::super::studio::graph::parse(
            r#"{"schema":"loner-strike/graph","version":4,"mode":{"id":"lsw_disc","name":"Disc logic","weapon":"disc"},"nodes":[{"id":"n1","type":"wpn.on_hit","pos":{"x":0,"y":0},"params":{"name":"disc"}},{"id":"n2","type":"fx.sprite_at","pos":{"x":300,"y":0},"params":{"sprite":"sprites/mine/zap.spr"}}],"edges":[]}"#,
        )
        .unwrap();
        let (p, files) = pack_logic(&g, "gb9_disc", "gb9");
        assert_eq!((p.mode.id.as_str(), p.mode.weapon.as_str()), ("lsw_gb9_disc", "gb9_disc"));
        assert_eq!(p.nodes[0].params["name"], json!("gb9_disc"));
        assert_eq!(p.nodes[1].params["sprite"], json!("sprites/lsw/gb9/zap.spr"));
        assert_eq!(files, vec![("sprites/mine/zap.spr".to_string(), "sprites/lsw/gb9/zap.spr".to_string())]);
        assert_eq!(logic_id("a_very_long_weapon_name_xx"), "lsw_a_very_long_weapon_n");
    }

    #[test]
    fn a_mode_says_which_custom_weapons_it_needs() {
        let g = super::super::studio::graph::parse(
            r#"{"schema":"loner-strike/graph","version":4,"mode":{"id":"mymode","name":"My mode"},"weapons":[{"weapon":"gb5_disc","price":null,"team":null,"give":"buy"}],"nodes":[{"id":"n1","type":"player.give_weapon","pos":{"x":0,"y":0},"params":{"weapon":"lsw:gb5_medkit"}}],"edges":[]}"#,
        )
        .unwrap();
        assert_eq!(weapons_used(&g), vec!["gb5_disc", "gb5_medkit"]);
        let game = tmp("needsgame");
        std::fs::create_dir_all(game.join(weapons::MODES_DIR)).unwrap();
        std::fs::write(game.join(FILE_REL), "[gb5_disc]\nname = Disc\n").unwrap();
        assert_eq!(weapons_missing(&game, &weapons_used(&g)), vec!["gb5_medkit"]);
        let _ = std::fs::remove_dir_all(&game);
    }

    #[test]
    fn a_hostile_package_writes_nothing_outside() {
        let src = tmp("hsrc");
        let game = tmp("hgame");
        std::fs::create_dir_all(src.join("weapons")).unwrap();
        std::fs::write(src.join(PACK_INI), "[gb42_x]\nname = X\nmodel_v = models/../../evil.mdl\n").unwrap();
        // (the check refuses the path before anything is copied)
        assert!(install_block(&game, &src, "mod-1", "gb42").is_err());
        assert!(!game.join(FILE_REL).exists());
        let _ = std::fs::remove_dir_all(&src);
        let _ = std::fs::remove_dir_all(&game);
    }
}
