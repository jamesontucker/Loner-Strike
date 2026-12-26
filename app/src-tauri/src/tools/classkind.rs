//! A shared class (Community's "class" kind, docs/CLASSES.md §5.1): one of your Class Studio
//! classes packed with its own player models, sounds and sprites under your name
//! (`gb<member id>_<name>`), the custom weapons and items it names (your own packed through
//! weaponkind's bundle, shared ones declared), the creature types its abilities (and those
//! weapons) spawn, a preview picture, and the usual manifest and readme. Get installs it as
//! managed blocks (classes.ini, weapons.ini, creatures.ini: the creatures' block format,
//! tools/creaturepack.rs) under the package's key; uninstalling takes them and the files only they
//! wrote, refused while something else here still uses the class. Remix copies an installed one
//! into your own part of classes.ini, crediting the original.
//!
//! Package:
//!   classes/classes.ini, models/player/gb<id>_<m>/gb<id>_<m>.mdl (and its T.mdl),
//!   sound/lsc/gb<id>/….wav, sprites/lsc/gb<id>/….spr, classes/preview.png|jpg,
//!   weapons/… (weaponkind's bundle), creatures/… (creaturepack's), loner-strike.json, README.txt
//! Every path read from a package, written or removed goes through weapons::safe_rel and stays
//! inside its folder (weapons::inside); every removal is kept by the safety net first.

use super::classes::{self, Class, FILE_REL};
use super::community::{decode_shot, md5_hex, package_refusal, Item, Kind, Package, PublishReq, Shot, SCHEMA, TAG_TITLE, TAG_VALUE};
use super::communitylib::{Credit, Installed};
use super::creaturepack as cp;
use super::weaponkind::{self, Except};
use super::weapons;
use super::{blocking, json_answer, Fail};
use crate::i18n::Msg;
use crate::server::Shared;
use axum::extract::{Path as UrlPath, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::path::{Path, PathBuf};

const TOOL: &str = "Class Studio";
/// player models can be big (the stock ones are ~3 MB, custom ones more)
pub const MAX_ZIP: u64 = 128 << 20;
const PREVIEW: &str = "classes/preview";
pub const PACK_INI: &str = "classes/classes.ini";

/// A shared class as the community list shows it (`classes` on an entry).
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[serde(default)]
pub struct ItemClass {
    pub name: String,
    /// it brings its own player model
    pub model: bool,
    /// how many abilities it has
    pub abilities: u32,
    /// how many custom weapons it gives or allows
    pub weapons: u32,
}

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn one_line(s: &str, max: usize) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(max).collect()
}

fn credit_key(name: &str) -> String {
    format!("class:{name}")
}

fn read_ini(dir: &Path) -> String {
    crate::sys::read_game_text(&dir.join(FILE_REL)).unwrap_or_default()
}

/// A shared class's name: `gb<id>_<name>`, 24 at most (the same rule as a shared weapon's).
pub fn shared_name(ns: &str, name: &str) -> String {
    weaponkind::shared_name(ns, name)
}

pub fn is_shared_name(name: &str) -> bool {
    weaponkind::is_shared_name(name)
}

/// A shared player model's name: `gb<id>_<m>` (31 at most), or the name as it is when it's under
/// your name already. (One that came with someone else's class, in a remix of it, is packed under
/// yours, like a weapon's files: a class may only bring models in its sharer's own folders.)
pub fn shared_model(ns: &str, model: &str) -> String {
    if model.starts_with(&format!("{ns}_")) {
        return model.to_string();
    }
    let mut n = format!("{ns}_{model}");
    n.truncate(31);
    n.trim_end_matches(['_', '-']).to_string()
}

/// Your class `name` (in your own part of classes.ini, not one from Community).
fn own_class(ini: &str, name: &str) -> Result<Class, String> {
    let n = name.trim().to_ascii_lowercase();
    if is_shared_name(&n) {
        return Err(Msg::new("tools.classes.share.fromCommunity", "{{name}} came from Community. Remix it to make your own copy, then share that.").arg("name", &n).en());
    }
    let (user, _) = cp::split_blocks(ini);
    classes::parse(&user).into_iter().find(|c| c.name == n).ok_or_else(|| Msg::new("tools.classes.share.noSuch", "There's no class called {{name}} in your classes. Save it in Class Studio first.").arg("name", &n).en())
}

/// A file that isn't the game's own (doctor's stock lists): it goes with the class.
fn custom(rel: &str) -> bool {
    !rel.is_empty() && weapons::safe_rel(rel) && !crate::fastdl::valves(rel)
}

/// The files of a player model `m` that `dir` has: its .mdl and its textures file (<m>T.mdl).
fn model_files(dir: &Path, model: &str) -> Vec<String> {
    let Some(rel) = classes::player_model_rel(model) else { return vec![] };
    let t = format!("models/player/{model}/{model}T.mdl");
    let mut out = vec![rel];
    if weapons::inside(dir, &t).is_some_and(|p| p.is_file()) {
        out.push(t);
    }
    out
}

/// The game files a class needs (as written in it): its models (and textures files `dir` has),
/// sounds and effect sprites, each a safe relative path.
pub fn files_of(c: &Class, dir: &Path) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for mdl in c.models() {
        out.extend(model_files(dir, &mdl));
    }
    let mut sounds: Vec<&str> = c.snd_pick.split_whitespace().collect();
    let abilities = c.used_abilities();
    for (_, a) in &abilities {
        sounds.extend(a.snd.split_whitespace());
    }
    for s in sounds {
        out.push(format!("sound/{s}"));
    }
    // effect sprites: the abilities' fx and the triggers' fx_ lists (each read as an effect list)
    let lists: Vec<&String> = abilities.iter().map(|(_, a)| &a.fx).chain(c.triggers.iter().filter(|(k, _)| k.starts_with("fx_")).map(|(_, v)| v)).collect();
    for v in lists.into_iter().filter(|v| !v.is_empty()) {
        let mut one = BTreeMap::new();
        one.insert("fx_fire".to_string(), v.clone());
        out.extend(super::weaponlayer::files(&one));
    }
    out.retain(|f| weapons::safe_rel(f));
    let mut seen: Vec<String> = Vec::new();
    out.retain(|f| {
        let new = !seen.iter().any(|x| x.eq_ignore_ascii_case(f));
        seen.push(f.clone());
        new
    });
    out
}

/// The class renamed under the namespace, its custom models, sounds and sprites moved there,
/// and the weapons it names through `renames` (your own as they're shared); with the files to
/// pack (path in the game → path in the package).
pub fn pack(c: &Class, ns: &str, dir: &Path, renames: &BTreeMap<String, String>) -> (Class, Vec<(String, String)>) {
    pack_in(c, ns, dir, renames, &mut weaponkind::Places::default())
}

/// `pack`, with where the rest of the package's files go (weaponkind::Places).
fn pack_in(c: &Class, ns: &str, dir: &Path, renames: &BTreeMap<String, String>, places: &mut weaponkind::Places) -> (Class, Vec<(String, String)>) {
    let mut out = c.clone();
    out.name = shared_name(ns, &c.name);
    let mut files: Vec<(String, String)> = Vec::new();
    // player models: a custom one under the namespace's own folder
    for field in 0..3 {
        let mdl = match field {
            0 => out.model.clone(),
            1 => out.model_t.clone(),
            _ => out.model_ct.clone(),
        };
        let Some(rel) = classes::player_model_rel(&mdl) else { continue };
        if !custom(&rel) {
            continue;
        }
        let to = shared_model(ns, &mdl);
        for f in model_files(dir, &mdl) {
            let dest = f.replace(&format!("models/player/{mdl}/{mdl}"), &format!("models/player/{to}/{to}"));
            if !files.iter().any(|(_, t)| *t == dest) {
                files.push((f, dest));
            }
        }
        match field {
            0 => out.model = to,
            1 => out.model_t = to,
            _ => out.model_ct = to,
        }
    }
    let mut take = |rel: &str| -> String {
        if !custom(rel) {
            return rel.to_string();
        }
        let to = places.place(rel, "lsc", ns);
        if !files.iter().any(|(_, t)| *t == to) {
            files.push((rel.to_string(), to.clone()));
        }
        to
    };
    let snd = |list: &str, take: &mut dyn FnMut(&str) -> String| -> String { list.split_whitespace().map(|s| take(&format!("sound/{s}")).trim_start_matches("sound/").to_string()).collect::<Vec<_>>().join(" ") };
    out.snd_pick = snd(&c.snd_pick, &mut take);
    for a in out.abilities.iter_mut().filter(|a| a.is_set()) {
        a.snd = snd(&a.snd.clone(), &mut take);
    }
    // weapons it gives, allows or forbids, and the ones its behaviors spawn or switch to
    let name = |n: &str| renames.get(n).cloned().unwrap_or_else(|| n.to_string());
    out.weapons = weaponkind::rewrite_refs(&out.weapons, renames);
    out.allow = weaponkind::rewrite_refs(&out.allow, renames);
    out.forbid = weaponkind::rewrite_refs(&out.forbid, renames);
    let out = classes::rewrite_lists(&out, &mut |rel: &str| if weapons::safe_rel(rel) { take(rel) } else { rel.to_string() }, &name);
    (out, files)
}

/// The custom weapons a class names, as a set (for weaponkind's bundle).
fn used_weapons(c: &Class) -> BTreeSet<String> {
    c.custom_weapons().into_iter().collect()
}

/// The Creature Studio types a class spawns: its own behaviors' and its weapons'.
pub fn creature_types_for(game_dir: &Path, c: &Class) -> Vec<String> {
    let mut out: BTreeSet<String> = c.creature_types().into_iter().collect();
    out.extend(weaponkind::creature_types_of(game_dir, &used_weapons(c)));
    out.into_iter().collect()
}

pub fn readiness(dir: &Path, lib: &Path, graphs: &Path, name: &str) -> Result<Value, String> {
    let c = own_class(&read_ini(dir), name)?;
    let mut blockers: Vec<Value> = Vec::new();
    // (R-022: packed under the person's own GameBanana name when known, as it will be published)
    let ns = weaponkind::check_namespace();
    let b = match weaponkind::bundle(dir, graphs, &used_weapons(&c), Some(&ns), true) {
        Ok(b) => b,
        Err(e) => {
            blockers.push(json!(e));
            weaponkind::Bundle::default()
        }
    };
    let (_, files) = pack(&c, &ns, dir, &b.renames);
    for (f, _) in &files {
        if weapons::inside(dir, f).map(|p| !p.is_file()).unwrap_or(true) {
            blockers.push(json!(Msg::new("tools.classes.share.missingFile", "The game doesn't have {{path}}: put it back or pick another file.").arg("path", f).en()));
        }
    }
    for f in b.missing(dir) {
        blockers.push(json!(Msg::new("tools.classes.share.missingFile", "The game doesn't have {{path}}: put it back or pick another file.").arg("path", &f).en()));
    }
    // (a model without the player's hitboxes can't be shared: headshots wouldn't work)
    for mdl in c.models() {
        if let Some(p) = classes::player_model_rel(&mdl).and_then(|r| weapons::inside(dir, &r)).filter(|p| p.is_file()) {
            if let Ok((groups, seqs)) = classes::read_model(&p) {
                let (mg, _) = classes::model_findings(&groups, &seqs);
                if !mg.is_empty() {
                    blockers.push(json!(Msg::new("tools.classes.share.noHitboxes", "{{model}} has no hitboxes for {{parts}}: use a player model with the player's hitboxes.").arg("model", &mdl).arg("parts", mg.join(", ")).en()));
                }
            }
        }
    }
    let ctypes = creature_types_for(dir, &c);
    let game = dir.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let l = cp::listing(dir.parent().unwrap_or(dir), &game, &ctypes);
    if let Some(p) = l["problem"].as_str() {
        blockers.push(json!(p));
    }
    let credit = super::communitylib::credits(lib).get(&credit_key(&c.name)).cloned();
    let mut v = json!({
        "name": c.name, "display": c.display,
        "includes": files.iter().map(|(f, _)| f.clone()).collect::<Vec<_>>(),
        "weapons": b.summary(), "declared": b.declared, "logic": b.caps,
        "creatures": l["includes"], "blockers": blockers, "remixOf": credit, "member": super::community::known_member(),
    });
    // (each blocker's and creature line's key, for Publish to show them translated)
    super::community::list_keys(&mut v, &["blockers", "creatures"]);
    Ok(v)
}

#[derive(Deserialize, Default, Clone)]
#[serde(default)]
pub struct ClassPublishReq {
    #[serde(flatten)]
    pub publish: PublishReq,
    /// the preview picture (PNG or JPEG, base64): the studio's player-model view
    pub preview: Shot,
}

pub fn build_package(dir: &Path, game: &str, lib: &Path, graphs: &Path, name: &str, req: &ClassPublishReq, out_dir: &Path) -> Result<Package, String> {
    let c = own_class(&read_ini(dir), name)?;
    let title = one_line(&req.publish.title, 80);
    let author = one_line(&req.publish.author, 40);
    if title.is_empty() || author.is_empty() {
        return Err(Msg::new("tools.community.giveNameSayMade", "Give it a name and say who made it (your GameBanana name).").en());
    }
    let member = if req.publish.member > 0 { req.publish.member } else { super::community::known_member() };
    let ns = cp::namespace_of(member).ok_or_else(|| Msg::new("tools.classes.share.needMember", "Add your GameBanana profile link: shared classes are named for your GameBanana account.").en())?;
    // the custom weapons it names: your own packed under your name (with their files and logic),
    // shared ones declared; the creature types it (and they) spawn in its creature pack
    let mut b = weaponkind::bundle(dir, graphs, &used_weapons(&c), Some(&ns), true)?;
    let ctypes = creature_types_for(dir, &c);
    let hl = dir.parent().unwrap_or(dir).to_path_buf();
    let cpack = cp::pack_types(&hl, game, &ctypes, &ns)?;
    b.rename_creatures(&cpack.renames);
    let (sc, files) = pack(&c, &ns, dir, &b.renames);
    let sc = classes::rename_creatures(&sc, &cpack.renames);
    // (a model without the player's hitboxes isn't shared)
    for mdl in c.models() {
        if let Some(p) = classes::player_model_rel(&mdl).and_then(|r| weapons::inside(dir, &r)).filter(|p| p.is_file()) {
            let (groups, seqs) = classes::read_model(&p)?;
            let (mg, _) = classes::model_findings(&groups, &seqs);
            if !mg.is_empty() {
                return Err(Msg::new("tools.classes.share.noHitboxes", "{{model}} has no hitboxes for {{parts}}: use a player model with the player's hitboxes.").arg("model", &mdl).arg("parts", mg.join(", ")).en());
            }
        }
    }
    let (pic, ext) = if req.preview.data.is_empty() { return Err(Msg::new("tools.classes.share.preview", "Add a preview picture (the player model view).").en()) } else { decode_shot(&req.preview)? };
    let remix_of: Option<Credit> = super::communitylib::credits(lib).get(&credit_key(&c.name)).cloned();
    let item = Item {
        kind: Kind::Class,
        name: title.clone(),
        author: author.clone(),
        summary: one_line(&req.publish.summary, 400),
        classes: vec![ItemClass { name: sc.name.clone(), model: files.iter().any(|(_, t)| t.starts_with("models/player/")), abilities: sc.used_abilities().len() as u32, weapons: b.item_weapons().len() as u32 }],
        weapons: b.item_weapons(),
        needs_weapons: b.declared.clone(),
        logic_capabilities: b.caps.clone(),
        creatures: cpack.item_creatures(),
        remix_of: remix_of.clone(),
        added: now(),
        updated: now(),
        ..Default::default()
    };
    let mut readme = format!(
        "{title}\r\nby {author}\r\n\r\n{}\r\n\r\nA player class for Counter-Strike 1.6 and Condition Zero with Loner-Strike (lonerstrike.com): no client mod, players download the files.\r\nIn the app: Tools > Community, Get. Its name is {}: modes offer it by that name (Class Studio > Modes).\r\n",
        item.summary, sc.name
    );
    if let Some(r) = &remix_of {
        readme.push_str(&format!("\r\nA remix of {} by {} (https://gamebanana.com/mods/{}).\r\n", r.name, r.author, r.gb));
    }
    if !item.needs_weapons.is_empty() {
        readme.push_str(&format!("\r\nNeeds:\r\n- Custom weapons (Weapon Studio, from Community): {}\r\n", item.needs_weapons.join(", ")));
    }
    readme.push_str("\r\nBy hand: add classes/classes.ini to cstrike/addons/amxmodx/configs/gamemodes/classes.ini (and weapons/weapons.ini to weapons.ini) and copy models/, sound/ and sprites/ into cstrike.\r\n");
    let manifest = json!({"schema": SCHEMA, "app": env!("CARGO_PKG_VERSION"), "item": item});
    let mut entries: Vec<(String, Vec<u8>)> = vec![
        ("README.txt".into(), readme.into_bytes()),
        ("loner-strike.json".into(), serde_json::to_vec_pretty(&manifest).unwrap_or_default()),
        (format!("{PREVIEW}.{ext}"), pic.clone()),
        (PACK_INI.into(), classes::write("", std::slice::from_ref(&sc)).into_bytes()),
    ];
    let mut size: u64 = 0;
    for (from, to) in &files {
        let p = weapons::inside(dir, from).filter(|p| p.is_file()).ok_or_else(|| Msg::new("tools.classes.share.noFile", "The game doesn't have {{path}}.").arg("path", from).en())?;
        let body = std::fs::read(&p).map_err(|e| Msg::new("tools.classes.share.cantRead", "Couldn't read {{path}} ({{reason}}).").arg("path", from).arg("reason", &e).en())?;
        size += body.len() as u64;
        if size > MAX_ZIP / 2 {
            return Err(Msg::new("tools.classes.share.tooBig", "The class's files are too big to share (64 MB at most).").en());
        }
        entries.push((to.clone(), body));
    }
    entries.extend(b.entries(dir, MAX_ZIP / 4)?);
    entries.extend(cpack.entries(MAX_ZIP / 4)?);
    let contents: Vec<String> = entries.iter().map(|e| e.0.clone()).collect();
    if let Some(why) = package_refusal(&item, &contents) {
        return Err(why);
    }
    std::fs::create_dir_all(out_dir).map_err(|e| Msg::new("tools.classes.share.noFolder", "Couldn't make the packages folder ({{reason}}).").arg("reason", &e).en())?;
    let stem = format!("{}-class-loner-strike", sc.name);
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
    crate::sys::write_atomic(&out_dir.join(format!("{stem}.zip")), &bytes).map_err(|e| Msg::new("tools.classes.share.cantSave", "Couldn't save the package ({{reason}}).").arg("reason", &e).en())?;
    let shot_dir = out_dir.join(format!("{stem}-screenshots"));
    let _ = std::fs::remove_dir_all(&shot_dir);
    std::fs::create_dir_all(&shot_dir).map_err(|e| Msg::new("tools.classes.share.cantSavePreview", "Couldn't save the preview ({{reason}}).").arg("reason", &e).en())?;
    let shot = format!("{stem}-1.{ext}");
    std::fs::write(shot_dir.join(&shot), &pic).map_err(|e| Msg::new("tools.classes.share.cantSavePreview", "Couldn't save the preview ({{reason}}).").arg("reason", &e).en())?;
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

pub fn gamebanana_form(p: &Package) -> Value {
    let it = &p.item;
    let name = it.classes.first().map(|c| c.name.as_str()).unwrap_or("");
    let mut text = format!(
        "{}\n\nA player class for Loner-Strike (lonerstrike.com): open Tools > Community in the app and click Get. Its name is {name}; modes offer it by that name, and bots pick and use it. No client mod: nothing in the download runs code, it's a classes.ini section with its player model, sounds and the custom weapons it carries.\n",
        it.summary
    );
    if let Some(r) = &it.remix_of {
        text.push_str(&format!("\n- A remix of {} by {} (https://gamebanana.com/mods/{})", r.name, r.author, r.gb));
    }
    json!({
        "submitUrl": "https://gamebanana.com/mods/add", "game": "Counter-Strike 1.6", "category": "Skins > Players",
        "title": it.name, "text": text, "tag": {"title": TAG_TITLE, "value": TAG_VALUE}, "file": p.file, "md5": p.md5,
    })
}

// ---- installing ---------------------------------------------------------------------------------

/// The shared classes an unpacked package `src` brings (classes/classes.ini), checked: only
/// classes named for `namespace`, custom player models in its own folders, every value as the
/// Studio's checks want (`known`: the custom weapons the game has once the package's are in).
/// None when it brings no classes.
pub fn read_pack(src: &Path, namespace: &str, known: &[String]) -> Result<Option<Vec<Class>>, String> {
    let p = src.join(PACK_INI);
    let Ok(meta) = std::fs::symlink_metadata(&p) else { return Ok(None) };
    let unreadable = || Msg::new("tools.classes.share.unreadable", "The classes in this download can't be read (classes/classes.ini).").en();
    if !meta.is_file() || meta.len() > 256 << 10 {
        return Err(unreadable());
    }
    let text = std::fs::read(&p).map(|b| crate::sys::game_text(&b)).map_err(|_| unreadable())?;
    let list = classes::parse(&text);
    if list.is_empty() {
        return Err(Msg::new("tools.classes.share.empty", "This download has no class in it (classes/classes.ini).").en());
    }
    // (the shared weapons it names may be left out at Get: declared, not packed)
    let mut known = known.to_vec();
    known.extend(list.iter().flat_map(|c| c.custom_weapons()).filter(|n| is_shared_name(n)));
    if namespace.is_empty() || !cp::valid_id(namespace) {
        return Err(Msg::new("tools.classes.share.noNamespace", "Its classes aren't named for who shared them: it wasn't installed.").en());
    }
    let prefix = format!("{namespace}_");
    if let Some(c) = list.iter().find(|c| !c.name.starts_with(&prefix)) {
        return Err(Msg::new("tools.classes.share.notTheirs", "{{name}} isn't named for who shared it: it wasn't installed.").arg("name", &c.name).en());
    }
    for c in &list {
        for mdl in c.models() {
            let custom_model = classes::player_model_rel(&mdl).is_some_and(|r| custom(&r));
            if custom_model && !mdl.starts_with(&prefix) {
                return Err(Msg::new("tools.classes.share.modelNotTheirs", "{{name}}'s player model {{model}} isn't in its sharer's folder: it wasn't installed.").arg("name", &c.name).arg("model", &mdl).en());
            }
        }
    }
    if let Some(p) = classes::check(&list, &known).into_iter().find(|p| p.error) {
        return Err(Msg::new("tools.classes.share.badClass", "{{name}}: {{text}}").arg("name", &p.at).arg("text", &p.text).en());
    }
    // every file it brings is in its sharer's own folders, never the game's or another maker's
    if let Some(f) = list.iter().flat_map(|c| files_of(c, src)).find(|f| !weaponkind::at_home(f, namespace) && src.join(f).exists()) {
        return Err(Msg::new("tools.classes.share.fileNotTheirs", "The download brings {{file}}, which isn't in its sharer's own folder: it wasn't installed.").arg("file", &f).en());
    }
    Ok(Some(list))
}

/// A player model the package brings, read before it goes in: one without the player's
/// hitboxes is refused (headshots wouldn't work).
fn model_refusal(src: &Path, list: &[Class]) -> Option<String> {
    for c in list {
        for mdl in c.models() {
            let Some(p) = classes::player_model_rel(&mdl).and_then(|r| weapons::inside(src, &r)).filter(|p| p.is_file()) else { continue };
            match classes::read_model(&p) {
                Err(e) => return Some(Msg::new("tools.classes.share.badModel", "{{model}} in this download can't be read ({{reason}}): it wasn't installed.").arg("model", &mdl).arg("reason", &e).en()),
                Ok((groups, seqs)) => {
                    let (mg, _) = classes::model_findings(&groups, &seqs);
                    if !mg.is_empty() {
                        return Some(Msg::new("tools.classes.share.noHitboxesInstall", "{{model}} in this download has no hitboxes for {{parts}}: it wasn't installed.").arg("model", &mdl).arg("parts", mg.join(", ")).en());
                    }
                }
            }
        }
    }
    None
}

/// Writes classes.ini (kept by the safety net first), the block note naming classes.
pub fn write_ini(p: &Path, text: &str, why: &str) -> Result<(), String> {
    crate::safety::before(TOOL, why, p);
    let fail = |e: std::io::Error| Msg::new("tools.classes.share.cantSaveIni", "Couldn't save classes.ini ({{reason}}).").arg("reason", &e).en();
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d).map_err(fail)?;
    }
    crate::sys::make_writable(p);
    crate::sys::write_game_text_atomic(p, &classes::block_note(text)).map_err(fail)
}

/// Puts a block (id `id`) of shared classes into `game_dir` from an unpacked package `src`: only
/// classes named for `namespace`, their files where the game has none (one in the maker's folder
/// that another of their packages brought, different, gets a name of its own: weaponsend::fit_names,
/// which changes `src`; another different file there is kept), the block replacing one of the same id. A class another block already brings stays
/// that block's. Returns (names, kept files).
pub fn install_block(game_dir: &Path, src: &Path, id: &str, namespace: &str) -> Result<(Vec<String>, Vec<String>), String> {
    if !cp::valid_id(id) {
        return Err(Msg::new("tools.classes.share.badId", "That package can't be named in classes.ini.").en());
    }
    let known = classes::weapon_names(game_dir);
    let mut list = read_pack(src, namespace, &known)?.ok_or_else(|| Msg::new("tools.classes.share.empty", "This download has no class in it (classes/classes.ini).").en())?;
    if let Some(why) = model_refusal(src, &list) {
        return Err(why);
    }
    // (the game takes 32 classes: yours, the other packages' and these)
    {
        let (user, blocks) = cp::split_blocks(&read_ini(game_dir));
        let mut all: Vec<String> = classes::parse(&user).into_iter().map(|c| c.name).collect();
        all.extend(blocks.iter().filter(|b| b.id != id).flat_map(|b| classes::parse(&b.body).into_iter().map(|c| c.name)));
        let more = list.iter().filter(|c| !all.contains(&c.name)).count();
        if all.len() + more > classes::MAX_CLASSES {
            return Err(Msg::new("tools.classes.share.tooMany", "Not installed: with this the game would have more than {{max}} classes ({{have}} now). Remove some first.").arg("max", classes::MAX_CLASSES).arg("have", all.len()).en());
        }
    }
    drop_block(game_dir, id)?;
    let (_, others) = cp::split_blocks(&read_ini(game_dir));
    let elsewhere: Vec<String> = others.iter().flat_map(|b| classes::parse(&b.body).into_iter().map(|c| c.name)).collect();
    list.retain(|c| !elsewhere.contains(&c.name));
    if list.is_empty() {
        return Ok((vec![], vec![]));
    }
    let mut files: Vec<String> = Vec::new();
    for c in &list {
        for f in files_of(c, src) {
            if !files.iter().any(|x| x.eq_ignore_ascii_case(&f)) {
                files.push(f);
            }
        }
    }
    // a file of its maker's folder that another of their packages brought here with other contents:
    // this package's gets a name of its own (its texts follow it), and its classes are read again
    if !super::weaponsend::fit_names(src, game_dir, &mut files, &|f: &str| weaponkind::at_home(f, namespace))?.is_empty() {
        list = read_pack(src, namespace, &known)?.ok_or_else(|| Msg::new("tools.classes.share.empty", "This download has no class in it (classes/classes.ini).").en())?;
        list.retain(|c| !elsewhere.contains(&c.name));
    }
    // (only files in its sharer's own folders, like a creature's: read_pack refused any other)
    let mut wrote: Vec<String> = Vec::new();
    let mut kept: Vec<String> = Vec::new();
    // (what was copied goes again when the install fails before the block is written)
    let take_back = |wrote: &[String]| {
        for rel in wrote {
            if let Some(p) = weapons::inside(game_dir, rel).filter(|p| p.is_file()) {
                crate::safety::before(TOOL, &Msg::new("tools.classes.history.takeBackFile", "take back a file of a class that didn't install").en(), &p);
                let _ = std::fs::remove_file(&p);
            }
        }
    };
    for rel in files.iter().filter(|f| weaponkind::at_home(f, namespace)) {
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
        let copied = dest.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|_| std::fs::copy(&from, &dest));
        if let Err(e) = copied {
            take_back(&wrote);
            return Err(Msg::new("tools.classes.share.cantCopy", "Couldn't copy {{path}} ({{reason}}).").arg("path", rel).arg("reason", &e).en());
        }
        wrote.push(rel.clone());
    }
    let names: Vec<String> = list.iter().map(|c| c.name.clone()).collect();
    let body = classes::write("", &list);
    let b = format!(
        "; >>> from {id}\n; owner: {namespace}\n; types: {}\n; files: {}\n{}{}; <<< end {id}\n",
        names.join(" "),
        files.join(" "),
        if wrote.is_empty() { String::new() } else { format!("; wrote: {}\n", wrote.join(" ")) },
        body
    );
    let p = game_dir.join(FILE_REL);
    let (user, mut blocks) = cp::split_blocks(&read_ini(game_dir));
    let (_, mut new) = cp::split_blocks(&b);
    new.iter_mut().for_each(|b| b.note_sums(game_dir, &wrote));
    blocks.append(&mut new);
    if let Err(e) = write_ini(&p, &cp::join_blocks(&user, &blocks), &Msg::new("tools.classes.history.installShared", "Install a shared class").en()) {
        take_back(&wrote);
        return Err(e);
    }
    Ok((names, kept))
}

/// Everything a class package brings, in order (its creature types, its custom weapons and their
/// logic, built by `build_logic`, then the class), as block `key`; anything failing takes all of
/// it back out (nothing half-installed). Returns {types, weapons, creatures, logic, kept}.
pub fn install_content(game_dir: &Path, src: &Path, key: &str, ns: &str, build_logic: &mut dyn FnMut(&[String]) -> Result<Vec<String>, String>) -> Result<Value, String> {
    let names: Vec<String> = crate::archive::walk(src).iter().filter_map(|p| p.strip_prefix(src).ok().map(|r| r.to_string_lossy().replace('\\', "/"))).collect();
    if let Some(why) = package_refusal(&Item { kind: Kind::Class, ..Default::default() }, &names) {
        return Err(why);
    }
    let undo = || {
        let _ = drop_block(game_dir, key);
        let _ = super::weaponsend::drop_block(game_dir, key);
        let _ = cp::uninstall_pack(game_dir, key);
    };
    let r = (|| -> Result<Value, String> {
        let mut creatures: Vec<String> = Vec::new();
        if let Some((_, t)) = cp::find_pack(src) {
            creatures = cp::install_pack(game_dir, key, &t, Some(src), ns)?.types;
        }
        let weapons = weaponkind::install_bundle(game_dir, src, key, ns)?;
        let logic = build_logic(&weapons)?;
        let (types, kept) = install_block(game_dir, src, key, ns)?;
        Ok(json!({"types": types, "weapons": weapons, "creatures": creatures, "logic": logic, "kept": kept}))
    })();
    if r.is_err() {
        undo();
    }
    r
}

/// Community's install of a class package (after the capability gate): `install_content` with
/// the weapons' logic built here, noted in the library.
pub fn install(st: &Shared, game_dir: &Path, src: &Path, ns: &str, mut note: Installed) -> Result<Value, String> {
    let key = note.key();
    let logic_dir = src.join(weaponkind::BUNDLE_LOGIC);
    let mut v = install_content(game_dir, src, &key, ns, &mut |names: &[String]| weaponkind::install_logic(st, &logic_dir, names, &key))?;
    note.installed = now();
    note.pending = 0;
    if let Err(e) = super::communitylib::save(&super::communitylib::lib_dir(), &note) {
        let _ = drop_block(game_dir, &key);
        let _ = super::weaponsend::drop_block(game_dir, &key);
        let _ = cp::uninstall_pack(game_dir, &key);
        return Err(e);
    }
    let types: Vec<String> = v["types"].as_array().into_iter().flatten().filter_map(|x| x.as_str().map(String::from)).collect();
    // one message the panel can translate: each added sentence wraps the one before ({{text}})
    let mut msg = if types.is_empty() {
        Msg::new("tools.classes.share.alreadyHere", "Its classes were already here (another installed item brings them).").en()
    } else {
        Msg::new("tools.classes.share.added", "Added {{names}}. Modes offer it once you list it in Class Studio > Modes.").arg("names", types.join(", ")).en()
    };
    let weapons: Vec<String> = v["weapons"].as_array().into_iter().flatten().filter_map(|x| x.as_str().map(String::from)).collect();
    if !weapons.is_empty() {
        msg = Msg::new("tools.community.bringsWeaponsAfter", "{{text}} Brings the custom weapons {{names}}.").arg("text", &msg).arg("names", weapons.join(", ")).en();
    }
    let kept: Vec<String> = v["kept"].as_array().into_iter().flatten().filter_map(|x| x.as_str().map(String::from)).collect();
    if !kept.is_empty() {
        msg = Msg::new("tools.community.keptOwnAfter", "{{text}} Kept your own {{files}} (a different file of that name).").arg("text", &msg).arg("files", kept.join(", ")).en();
    }
    v["ok"] = json!(true);
    v["kind"] = json!("class");
    v["message"] = json!(msg);
    Ok(v)
}

/// Takes a block off classes.ini, with the files the app wrote for it that no other block still
/// needs (only safe paths inside the game; each kept by the safety net before it goes).
pub fn drop_block(game_dir: &Path, id: &str) -> Result<(), String> {
    let p = game_dir.join(FILE_REL);
    let text = read_ini(game_dir);
    let (user, blocks) = cp::split_blocks(&text);
    let Some(gone) = blocks.iter().find(|b| b.id == id).cloned() else { return Ok(()) };
    let mut rest: Vec<cp::Block> = blocks.into_iter().filter(|b| b.id != id).collect();
    let named: Vec<String> = classes::parse(&gone.body).iter().flat_map(|c| files_of(c, game_dir)).collect();
    // (your own classes count as a block that needs their files: a remix keeps the shared one's
    // model and sounds, and they stay when the package goes)
    let mut own = cp::Block::default();
    own.files = classes::parse(&user).iter().flat_map(|c| files_of(c, game_dir)).collect();
    let keep: Vec<cp::Block> = rest.iter().cloned().chain(std::iter::once(own)).collect();
    super::weaponsend::remove_written(game_dir, &gone, &keep, &named, &[], TOOL, &Msg::new("tools.classes.history.removeSharedFile", "remove a shared class's file").en());
    super::weaponsend::hand_over(game_dir, &gone, &mut rest, &named, &[]);
    write_ini(&p, &cp::join_blocks(&user, &rest), &Msg::new("tools.classes.history.removeShared", "Remove a shared class").en())
}

/// Takes an installed package's classes (and the files only they wrote) off the game, refused
/// while something else here uses one.
pub fn uninstall(game_dir: &Path, id: &str, except: &Except) -> Result<(), String> {
    guard(game_dir, id, except)?;
    drop_block(game_dir, id)
}

fn graphs() -> Option<PathBuf> {
    // (tests never read the app's own graphs folder)
    if cfg!(test) {
        None
    } else {
        Some(super::studio::graphs_dir())
    }
}

/// Err with the plain sentence when something in this game still uses a class of block `id`.
pub fn guard(game_dir: &Path, id: &str, except: &Except) -> Result<(), String> {
    let users = used_by_except(game_dir, graphs().as_deref(), id, except);
    if users.is_empty() {
        return Ok(());
    }
    Err(Msg::new("tools.classes.share.stillUsed", "Not removed: its classes are still in use by {{users}}. Remove or change what uses them first.")
        .arg("users", users.join(", "))
        .en())
}

/// What uses a class of block `id` (besides what `except` says goes with it).
pub fn used_by_except(game_dir: &Path, graphs: Option<&Path>, id: &str, except: &Except) -> Vec<String> {
    let (_, blocks) = cp::split_blocks(&read_ini(game_dir));
    let Some(block) = blocks.iter().find(|b| b.id == id) else { return vec![] };
    let mine: Vec<String> = classes::parse(&block.body).into_iter().map(|c| c.name).collect();
    if mine.is_empty() {
        return vec![];
    }
    users(game_dir, graphs, &mine, except, id)
}

/// What uses one of your own classes (removing it is refused while something does).
pub fn own_users(game_dir: &Path, name: &str) -> Vec<String> {
    users(game_dir, graphs().as_deref(), &[name.to_string()], &Except::default(), "")
}

/// What else here uses one of these classes (besides the package `block`).
pub fn users_here(game_dir: &Path, names: &[String], except: &Except, block: &str) -> Vec<String> {
    if names.is_empty() {
        return vec![];
    }
    users(game_dir, graphs().as_deref(), names, except, block)
}

/// The class names a value lists (space or comma between, `lsc:` allowed), lower case.
fn names_in(v: &str) -> Vec<String> {
    v.split([' ', ',', '\t']).filter(|w| !w.is_empty()).map(|w| { let w = w.to_ascii_lowercase(); w.strip_prefix("lsc:").map(str::to_string).unwrap_or(w) }).collect()
}

/// Everything in this game that names one of `names`: modes' <mode>.classes.ini, Game Mode
/// Studio graphs (`graphs`: their class lists and any setting naming one), maps whose entities
/// say `classes`, weapons whose `classes =` names one, creatures that hate `class:<name>`.
/// `block`: the package going (its own weapons and creatures don't count).
pub fn users(game_dir: &Path, graphs: Option<&Path>, names: &[String], except: &Except, block: &str) -> Vec<String> {
    users_in(game_dir, graphs, names, except, block, true)
}

/// What uses one of your own classes outside the modes' lists (Class Studio's Save takes a removed
/// class out of those itself, right after): Game Mode Studio graphs, maps, weapons, creatures.
pub fn own_users_but_modes(game_dir: &Path, names: &[String]) -> Vec<String> {
    if names.is_empty() {
        return vec![];
    }
    users_in(game_dir, graphs().as_deref(), names, &Except::default(), "", false)
}

fn users_in(game_dir: &Path, graphs: Option<&Path>, names: &[String], except: &Except, block: &str, modes: bool) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut add = |s: String| {
        if !out.contains(&s) {
            out.push(s);
        }
    };
    let named = |v: &str| names_in(v).iter().any(|n| names.contains(n));
    // modes' lists
    if let Some(rd) = std::fs::read_dir(game_dir.join(classes::MODES_DIR)).ok().filter(|_| modes) {
        let mut files: Vec<_> = rd.flatten().collect();
        files.sort_by_key(|e| e.file_name());
        for e in files {
            let f = e.file_name().to_string_lossy().to_string();
            let low = f.to_ascii_lowercase();
            let Some(mode) = low.strip_suffix(".classes.ini") else { continue };
            if !except.mode.is_empty() && mode == except.mode.to_ascii_lowercase() {
                continue;
            }
            let Ok(body) = crate::sys::read_game_text(&e.path()) else { continue };
            if classes::parse_mode(&body).classes.iter().any(|o| names.contains(&o.class)) {
                add(format!("the mode {mode}"));
            }
        }
    }
    // Game Mode Studio graphs: the mode's class list, and any setting that names one
    if let Some(gd) = graphs.filter(|d| d.is_dir()) {
        if let Ok(rd) = std::fs::read_dir(gd) {
            let mut files: Vec<_> = rd.flatten().filter(|e| e.file_name().to_string_lossy().ends_with(".graph.json")).collect();
            files.sort_by_key(|e| e.file_name());
            for e in files {
                let Ok(text) = crate::caps::read_text(&e.path(), "mode graph", 4 << 20) else { continue };
                let Ok(v) = serde_json::from_str::<Value>(&text) else { continue };
                let id = v["mode"]["id"].as_str().unwrap_or("").to_string();
                if !except.mode.is_empty() && id.eq_ignore_ascii_case(&except.mode) {
                    continue;
                }
                let listed = v["classes"]["classes"].as_array().into_iter().flatten().any(|o| o["class"].as_str().is_some_and(|c| names.iter().any(|n| n == c)));
                let mut in_nodes = false;
                for n in v["nodes"].as_array().into_iter().flatten() {
                    // (the class nodes' settings: Class Is takes several names, a space between)
                    let class_node = n["type"].as_str().is_some_and(|t| t.starts_with("cls."));
                    for p in n["params"].as_object().into_iter().flatten().map(|(_, p)| p) {
                        if p.as_str().is_some_and(|s| names.iter().any(|x| s.eq_ignore_ascii_case(x) || s.eq_ignore_ascii_case(&format!("lsc:{x}"))) || (class_node && named(s))) {
                            in_nodes = true;
                        }
                    }
                }
                if listed || in_nodes {
                    add(format!("the Game Mode Studio mode {}", if id.is_empty() { e.file_name().to_string_lossy().to_string() } else { id }));
                }
            }
        }
    }
    // maps whose entities name one (`classes` on spawners, pickups, class changers)
    if let Ok(rd) = std::fs::read_dir(game_dir.join("maps")) {
        let mut bsps: Vec<_> = rd.flatten().filter(|e| e.file_name().to_string_lossy().to_ascii_lowercase().ends_with(".bsp")).collect();
        bsps.sort_by_key(|e| e.file_name());
        for e in bsps {
            let f = e.file_name().to_string_lossy().to_string();
            let map = f[..f.len() - 4].to_string();
            if except.maps.iter().any(|x| x.eq_ignore_ascii_case(&map)) || crate::maps::is_stock_file(&format!("maps/{f}")) {
                continue;
            }
            if crate::navs::entity_text(&e.path()).is_some_and(|t| entity_values(&t, "classes").iter().any(|v| named(v))) {
                add(format!("the map {map}"));
            }
        }
    }
    // custom weapons only these classes may hold (weapons.ini `classes =`)
    let wini = crate::sys::read_game_text(&game_dir.join(weapons::FILE_REL)).unwrap_or_default();
    let (wuser, wblocks) = cp::split_blocks(&wini);
    for (n, body) in super::weaponsend::sections(&wuser) {
        if key_values(&body, "classes").iter().any(|v| named(v)) {
            add(format!("your weapon {n}"));
        }
    }
    for b in wblocks.iter().filter(|b| b.id != block) {
        for (n, body) in super::weaponsend::sections(&b.body) {
            if key_values(&body, "classes").iter().any(|v| named(v)) {
                add(format!("the installed weapon {n}"));
            }
        }
    }
    // creatures that hate (or ignore) players of one (`class:<name>`)
    let cini = crate::sys::read_game_text(&game_dir.join(super::creatures::FILE_REL)).unwrap_or_default();
    let (cuser, cblocks) = cp::split_blocks(&cini);
    let hates = |body: &str| {
        let low = body.to_ascii_lowercase();
        names.iter().any(|n| {
            let pat = format!("class:{n}");
            low.match_indices(&pat).any(|(i, _)| low.as_bytes().get(i + pat.len()).is_none_or(|c| !(c.is_ascii_alphanumeric() || *c == b'_')))
        })
    };
    for (n, body) in super::creaturesrv::sections(&cuser) {
        if hates(&body) {
            add(format!("your creature {n}"));
        }
    }
    for b in cblocks.iter().filter(|b| !(except.creatures && b.id == block)) {
        for (n, body) in super::creaturesrv::sections(&b.body) {
            if hates(&body) {
                add(format!("the installed creature {n}"));
            }
        }
    }
    out
}

/// The values of a key in a section's lines (`key = value`, comments cut).
fn key_values(body: &str, key: &str) -> Vec<String> {
    body.lines()
        .filter_map(|l| {
            let l = l.split([';', '#']).next().unwrap_or("");
            let (k, v) = l.split_once('=')?;
            k.trim().eq_ignore_ascii_case(key).then(|| v.trim().to_string())
        })
        .collect()
}

/// The values of a key in a map's entity text (`"key" "value"` lines).
fn entity_values(text: &str, key: &str) -> Vec<String> {
    let want = format!("\"{key}\"");
    text.lines()
        .filter_map(|l| {
            let t = l.trim();
            let rest = t.strip_prefix(&want)?;
            let v = rest.trim();
            v.strip_prefix('"').and_then(|v| v.strip_suffix('"')).map(str::to_string)
        })
        .collect()
}

/// The classes in this game that name one of the custom weapons `weapons` (gives, allows,
/// forbids, or its abilities spawn): "your class x", "the installed class y"; `except` a classes
/// block going with them (the same package). For weaponkind's used-by: a weapon isn't removed
/// while a class names it.
pub fn weapon_users(game_dir: &Path, weapons: &[String], except: &str) -> Vec<String> {
    let (user, blocks) = cp::split_blocks(&read_ini(game_dir));
    let uses = |c: &Class| c.custom_weapons().iter().any(|w| weapons.contains(w));
    let mut out: Vec<String> = classes::parse(&user).iter().filter(|c| uses(c)).map(|c| format!("your class {}", c.name)).collect();
    for b in blocks.iter().filter(|b| b.id != except) {
        for c in classes::parse(&b.body).iter().filter(|c| uses(c)) {
            out.push(format!("the installed class {}", c.name));
        }
    }
    out.sort();
    out.dedup();
    out
}

// ---- the classes a Studio mode carries (community.rs build_mode_package, communitylib install_mode) -

/// The classes a Game Mode Studio graph uses: its Classes list and what its class nodes name
/// (Set Class, Class Is, the class events' filter), each a valid class name, lower case.
pub fn classes_used(g: &super::studio::graph::Graph) -> BTreeSet<String> {
    let mut out: BTreeSet<String> = g.classes.classes.iter().map(|o| o.class.trim().to_ascii_lowercase()).filter(|n| classes::valid_name(n)).collect();
    out.extend(super::studio::gen::cls::classes_named(g).into_iter().filter(|n| classes::valid_name(n)));
    out
}

/// A creation's classes, as weaponkind's Bundle is for weapons: your own packed under the
/// namespace (renamed, files relocated), shared ones (gb<id>_) declared for Get to fetch.
#[derive(Debug, Clone, Default)]
pub struct ClassBundle {
    /// your own classes it uses, as they are (packed by `pack_all` once the weapons are renamed)
    pub own: Vec<Class>,
    /// packed, renamed under the namespace
    pub classes: Vec<Class>,
    /// (game path here, path in the package)
    pub files: Vec<(String, String)>,
    /// your name -> its shared name
    pub renames: BTreeMap<String, String>,
    /// shared classes it needs that come from Community on their own
    pub declared: Vec<String>,
}

impl ClassBundle {
    /// The custom weapons your own classes name (they travel in the weapon bundle too).
    pub fn weapons(&self) -> BTreeSet<String> {
        self.own.iter().flat_map(used_weapons).collect()
    }
    /// The creature types your own classes (and their weapons) spawn.
    pub fn creature_types(&self, game_dir: &Path) -> Vec<String> {
        let mut out: BTreeSet<String> = BTreeSet::new();
        for c in &self.own {
            out.extend(creature_types_for(game_dir, c));
        }
        out.into_iter().collect()
    }
    /// Packs your own classes under `ns`, naming the weapons and creature types as packed.
    /// Err when two of them would be shared under one name (R-022).
    pub fn pack_all(&mut self, game_dir: &Path, ns: &str, weapon_renames: &BTreeMap<String, String>, creature_renames: &BTreeMap<String, String>) -> Result<(), String> {
        self.classes.clear();
        self.files.clear();
        self.renames.clear();
        let mut places = weaponkind::Places::default();
        for c in &self.own {
            let (sc, files) = pack_in(c, ns, game_dir, weapon_renames, &mut places);
            let sc = classes::rename_creatures(&sc, creature_renames);
            self.renames.insert(c.name.clone(), sc.name.clone());
            for f in files {
                if !self.files.contains(&f) {
                    self.files.push(f);
                }
            }
            self.classes.push(sc);
        }
        let pairs: Vec<(String, String)> = self.renames.iter().map(|(a, b)| (a.clone(), b.clone())).collect();
        weaponkind::shared_name_clash(&pairs, &self.declared).map_or(Ok(()), Err)
    }
    /// The entry's `classes` list.
    pub fn item_classes(&self) -> Vec<ItemClass> {
        self.classes
            .iter()
            .map(|c| ItemClass { name: c.name.clone(), model: c.models().iter().any(|m| self.files.iter().any(|(_, t)| t.starts_with(&format!("models/player/{m}/")))), abilities: c.used_abilities().len() as u32, weapons: c.custom_weapons().len().min(16) as u32 })
            .collect()
    }
    /// The package's entries: classes/classes.ini and the classes' files (`limit` bytes at most).
    pub fn entries(&self, game_dir: &Path, limit: u64) -> Result<Vec<(String, Vec<u8>)>, String> {
        if self.classes.is_empty() {
            return Ok(vec![]);
        }
        let mut out: Vec<(String, Vec<u8>)> = vec![(PACK_INI.into(), classes::write("", &self.classes).into_bytes())];
        let mut size: u64 = 0;
        for (from, to) in &self.files {
            let p = weapons::inside(game_dir, from).filter(|p| p.is_file()).ok_or_else(|| Msg::new("tools.classes.share.noFile", "The game doesn't have {{path}}.").arg("path", from).en())?;
            let body = std::fs::read(&p).map_err(|e| Msg::new("tools.classes.share.cantRead", "Couldn't read {{path}} ({{reason}}).").arg("path", from).arg("reason", &e).en())?;
            size += body.len() as u64;
            if size > limit {
                return Err(Msg::new("tools.classes.share.tooBig", "The class's files are too big to share (64 MB at most).").en());
            }
            out.push((to.clone(), body));
        }
        Ok(out)
    }
}

/// The classes `used` names, split: your own (in your part of classes.ini) and shared ones
/// (gb<id>_, installed or not) declared. A name that's neither (no such class here) is left
/// out: the mode runs, that class just isn't offered.
pub fn bundle_for(game_dir: &Path, used: &BTreeSet<String>) -> ClassBundle {
    let (user, _) = cp::split_blocks(&read_ini(game_dir));
    let mine = classes::parse(&user);
    let mut b = ClassBundle::default();
    for n in used {
        if is_shared_name(n) {
            b.declared.push(n.clone());
        } else if let Some(c) = mine.iter().find(|c| c.name == *n) {
            b.own.push(c.clone());
        }
    }
    b
}

/// A graph (as JSON) with its classes renamed: the Classes list and the class nodes' settings.
pub fn rewrite_graph(v: &mut Value, renames: &BTreeMap<String, String>) {
    if renames.is_empty() {
        return;
    }
    if let Some(list) = v.get_mut("classes").and_then(|c| c.get_mut("classes")).and_then(|l| l.as_array_mut()) {
        for o in list.iter_mut() {
            if let Some(to) = o.get("class").and_then(|n| n.as_str()).and_then(|n| renames.get(&n.trim().to_ascii_lowercase())).cloned() {
                o["class"] = json!(to);
            }
        }
    }
    for n in v.get_mut("nodes").and_then(|n| n.as_array_mut()).into_iter().flatten() {
        if !n.get("type").and_then(|t| t.as_str()).is_some_and(|t| t.starts_with("cls.")) {
            continue;
        }
        for k in ["class", "name"] {
            let Some(s) = n.get("params").and_then(|p| p.get(k)).and_then(|x| x.as_str()) else { continue };
            let to: Vec<String> = s.split_whitespace().map(|w| renames.get(&w.to_ascii_lowercase()).cloned().unwrap_or_else(|| w.to_string())).collect();
            n["params"][k] = json!(to.join(" "));
        }
    }
}

/// Of these, the classes this game doesn't have (yours or installed).
pub fn classes_missing(game_dir: &Path, used: &[String]) -> Vec<String> {
    let have: Vec<String> = classes::parse(&read_ini(game_dir)).into_iter().map(|c| c.name).collect();
    used.iter().filter(|n| !have.contains(n)).cloned().collect()
}

/// The shared classes an entry needs that this game doesn't have, each with the Community class
/// that brings it (None: none on the list, or one that can't be installed). Only the member a
/// class is named for may provide it.
pub fn deps(needs: &[String], idx: &super::community::Index, game_dir: &Path) -> Vec<(String, Option<Item>)> {
    classes_missing(game_dir, needs)
        .into_iter()
        .map(|n| {
            let by = idx
                .items
                .iter()
                .find(|i| i.kind == Kind::Class && i.classes.iter().any(|c| c.name == n) && weaponkind::provides(i, &n) && super::community::try_refusal(i.status).is_none() && !super::community::is_revoked(idx, i))
                .cloned();
            (n, by)
        })
        .collect()
}

// ---- keeping a block across an update (communitylib keep_previous / restore_previous) -----------

/// Keeps block `id` as it is now in `keep` (block.ini, files/), so a failed update or Go back
/// puts exactly this back. False when the game has no such block.
pub fn keep_block(game_dir: &Path, id: &str, keep: &Path) -> Result<bool, String> {
    let (_, blocks) = cp::split_blocks(&read_ini(game_dir));
    let Some(b) = blocks.iter().find(|b| b.id == id) else { return Ok(false) };
    let fail = |e: std::io::Error| Msg::new("tools.classes.share.cantKeep", "Couldn't keep the classes you have ({{reason}}).").arg("reason", &e).en();
    let _ = std::fs::remove_dir_all(keep);
    std::fs::create_dir_all(keep.join("files")).map_err(fail)?;
    crate::sys::write_game_text_atomic(&keep.join("block.ini"), &cp::join_blocks("", std::slice::from_ref(b))).map_err(fail)?;
    for rel in &b.wrote {
        let Some(src) = weapons::inside(game_dir, rel).filter(|p| p.is_file()) else { continue };
        let dst = keep.join("files").join(rel);
        if let Some(d) = dst.parent() {
            std::fs::create_dir_all(d).map_err(fail)?;
        }
        std::fs::copy(&src, &dst).map_err(fail)?;
    }
    Ok(true)
}

/// Puts block `id` back as `keep` has it, in place of whatever block `id` the game has now (an
/// update's); without a kept block the current one just goes.
pub fn restore_kept(game_dir: &Path, id: &str, keep: &Path) -> Result<(), String> {
    let kept = std::fs::read(keep.join("block.ini")).ok().map(|b| crate::sys::game_text(&b));
    drop_block(game_dir, id)?;
    let Some(kept) = kept else { return Ok(()) };
    let (_, mut old) = cp::split_blocks(&kept);
    old.retain(|b| b.id == id);
    let Some(block) = old.first().cloned() else { return Err(Msg::new("tools.classes.share.keptUnreadable", "The classes kept from before can't be read.").en()) };
    for rel in block.wrote.iter() {
        let (Some(src), Some(dst)) = (weapons::inside(keep.join("files").as_path(), rel), weapons::inside(game_dir, rel)) else { continue };
        if !src.is_file() || dst.exists() {
            continue;
        }
        if let Some(d) = dst.parent() {
            std::fs::create_dir_all(d).map_err(|e| Msg::new("tools.classes.share.cantPutBack", "Couldn't put {{path}} back ({{reason}}).").arg("path", rel).arg("reason", &e).en())?;
        }
        std::fs::copy(&src, &dst).map_err(|e| Msg::new("tools.classes.share.cantPutBack", "Couldn't put {{path}} back ({{reason}}).").arg("path", rel).arg("reason", &e).en())?;
    }
    let (user, mut blocks) = cp::split_blocks(&read_ini(game_dir));
    blocks.retain(|b| b.id != id);
    blocks.push(block);
    write_ini(&game_dir.join(FILE_REL), &cp::join_blocks(&user, &blocks), &Msg::new("tools.classes.history.putBackEarlier", "Put the earlier classes back").en())
}

/// Copies the installed shared class `shared` into your own classes as `new_name` (or its name
/// without the namespace, made free), crediting where it came from.
pub fn remix(game_dir: &Path, lib: &Path, shared: &str, new_name: Option<&str>) -> Result<String, String> {
    let shared = shared.trim().to_ascii_lowercase();
    let text = read_ini(game_dir);
    let (user, blocks) = cp::split_blocks(&text);
    let (block, c) = blocks
        .iter()
        .find_map(|b| classes::parse(&b.body).into_iter().find(|c| c.name == shared).map(|c| (b.id.clone(), c)))
        .ok_or_else(|| Msg::new("tools.classes.share.notInstalled", "{{name}} isn't installed.").arg("name", &shared).en())?;
    let mut own = classes::parse(&user);
    let taken = |n: &str| own.iter().any(|x| x.name == n) || is_shared_name(n) || classes::name_problem(n).is_some();
    let name = match new_name.map(str::trim).filter(|n| !n.is_empty()) {
        Some(n) => n.to_ascii_lowercase(),
        None => {
            let stem: String = shared.split_once('_').map(|(_, r)| r).unwrap_or(&shared).chars().take(classes::MAX_NAME - 3).collect();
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
    if classes::name_problem(&name).is_some() || taken(&name) {
        return Err(Msg::new("tools.classes.share.nameTaken", "{{name}} can't be used: pick another name.").arg("name", &name).en());
    }
    let installed: usize = blocks.iter().map(|b| classes::parse(&b.body).len()).sum();
    if own.len() + installed >= classes::MAX_CLASSES {
        return Err(Msg::new("tools.classes.share.remixFull", "No room for a copy: the game takes {{max}} classes. Remove one first.").arg("max", classes::MAX_CLASSES).en());
    }
    let mut copy = c.clone();
    copy.name = name.clone();
    own.push(copy);
    let new = cp::join_blocks(&format!("{}; Remixed from {shared}\n", classes::write(&user, &own)), &blocks);
    write_ini(&game_dir.join(FILE_REL), &new, &Msg::new("tools.classes.history.remixShared", "Remix a shared class").en())?;
    let credit = super::communitylib::parse_key(&block)
        .map(|(model, gb)| {
            let it = super::communitylib::load(lib, model, gb);
            Credit { uid: String::new(), model, gb, name: it.as_ref().map(|i| i.name.clone()).unwrap_or_else(|| shared.clone()), author: it.map(|i| i.author).unwrap_or_default() }
        })
        .unwrap_or_else(|| Credit { name: shared.clone(), ..Default::default() });
    let mut all: BTreeMap<String, Credit> = super::communitylib::credits(lib);
    all.insert(credit_key(&name), credit);
    std::fs::create_dir_all(lib).map_err(|e| e.to_string())?;
    crate::sys::write_atomic(&lib.join("remixes.json"), &serde_json::to_vec_pretty(&all).unwrap_or_default()).map_err(|e| Msg::new("tools.classes.share.cantNote", "Couldn't note where it came from ({{reason}}).").arg("reason", &e).en())?;
    Ok(name)
}

/// An entry's class lists, cleaned: shared names only, each once, capped.
pub fn clean_item_classes(it: &mut Item) {
    let ok = |n: &str| is_shared_name(n) && classes::valid_name(n);
    let mut seen: Vec<String> = Vec::new();
    it.classes.retain(|c| ok(c.name.as_str()) && !seen.contains(&c.name) && {
        seen.push(c.name.clone());
        true
    });
    it.classes.truncate(8);
    for c in it.classes.iter_mut() {
        c.abilities = c.abilities.min(classes::MAX_ABILITIES as u32);
        c.weapons = c.weapons.min(16);
    }
    let mut needs: Vec<String> = it.needs_classes.iter().map(|n| n.trim().to_ascii_lowercase()).filter(|n| ok(n.as_str()) && !seen.contains(n)).collect();
    needs.sort();
    needs.dedup();
    needs.truncate(16);
    it.needs_classes = needs;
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
            readiness(&g.dir, &super::communitylib::lib_dir(), &super::studio::graphs_dir(), &name).map_err(|e| Fail::new(StatusCode::OK, e))
        })
        .await,
    )
}

async fn api_publish(State(st): State<Shared>, h: HeaderMap, UrlPath(name): UrlPath<String>, Json(req): Json<ClassPublishReq>) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    json_answer(
        blocking(move || {
            let g = own_game(&st)?;
            let pkg = build_package(&g.dir, &g.name, &super::communitylib::lib_dir(), &super::studio::graphs_dir(), &name, &req, &packages_dir()).map_err(|e| Fail::new(StatusCode::OK, e))?;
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
            Ok(json!({"ok": true, "name": name, "message": Msg::new("tools.classes.share.remixed", "Made {{name}}, your own copy of {{from}}. Share it when you've made it yours.").arg("name", &name).arg("from", &r.name).en()}))
        })
        .await,
    )
}

pub fn routes() -> Router<Shared> {
    Router::new()
        .route("/api/tools/community/publish-class/:name", get(api_ready).post(api_publish).layer(axum::extract::DefaultBodyLimit::max(16 << 20)))
        .route("/api/tools/community/remix-class", post(api_remix))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tools::classes::{defaults, ClassOffer, ModeClasses, ModeReq, SaveReq};

    fn tmp(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("ls-ckind-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    /// A tiny studio model with hitboxes in these groups (no sequences).
    fn mdl(groups: &[i32]) -> Vec<u8> {
        let mut b = vec![0u8; 244];
        b[0..4].copy_from_slice(b"IDST");
        b[4..8].copy_from_slice(&10i32.to_le_bytes());
        let at = b.len();
        for g in groups {
            let mut h = vec![0u8; 32];
            h[4..8].copy_from_slice(&g.to_le_bytes());
            b.extend(h);
        }
        b[156..160].copy_from_slice(&(groups.len() as i32).to_le_bytes());
        b[160..164].copy_from_slice(&(at as i32).to_le_bytes());
        b
    }

    /// A tiny Half-Life map file: version 30, the entity lump, nothing else.
    fn bsp(ents: &str) -> Vec<u8> {
        let mut b = vec![0u8; 124];
        b[0..4].copy_from_slice(&30u32.to_le_bytes());
        let off = b.len() as u32;
        b.extend_from_slice(ents.as_bytes());
        b.push(0);
        b[4..8].copy_from_slice(&off.to_le_bytes());
        b[8..12].copy_from_slice(&(ents.len() as u32 + 1).to_le_bytes());
        b
    }

    fn unpack(dir: &Path, entries: &[(String, Vec<u8>)]) {
        for (p, body) in entries {
            let f = dir.join(p);
            std::fs::create_dir_all(f.parent().unwrap()).unwrap();
            std::fs::write(f, body).unwrap();
        }
    }

    fn put(p: &Path, body: &[u8]) {
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, body).unwrap();
    }

    fn files(hl: &Path) -> weapons::Files {
        weapons::Files { hl: hl.to_path_buf(), game: "cstrike".into(), dir: hl.join("cstrike"), label: "Counter-Strike 1.6".into() }
    }

    const ALL_GROUPS: [i32; 8] = [0, 1, 2, 3, 4, 5, 6, 7];

    /// A Studio mode carries its classes like its weapons: the Classes list and the class nodes
    /// name them, your own are packed under your name (with the custom weapons they give, renamed),
    /// shared ones declared; the graph is rewritten to the shared names; and a graph whose Class Is
    /// lists a class keeps it from being removed (used-by).
    #[test]
    fn a_mode_carries_its_classes() {
        let hl = tmp("m-hl");
        let maker = hl.join("cstrike");
        let f = files(&hl);
        put(&maker.join("models/mine/v_plasma.mdl"), b"IDST plasma");
        put(&maker.join(weapons::FILE_REL), b"[plasma]\nname = Plasma\nmodel_v = models/mine/v_plasma.mdl\n");
        let mut c = defaults("medic");
        for (k, v) in [("name", "Medic"), ("weapons", "knife lsw:plasma")] {
            c.set(k, v);
        }
        assert!(classes::save(&f, &SaveReq { classes: vec![c] }).unwrap());
        let g = crate::tools::studio::graph::parse(
            &json!({
                "schema": crate::tools::studio::graph::SCHEMA, "version": crate::tools::studio::graph::VERSION, "mode": {"id": "medics", "name": "Medics"}, "variables": [], "comments": [],
                "classes": {"pick": "menu", "when": "spawn", "change": "next", "classes": [{"class": "medic", "team": "any"}]},
                "nodes": [
                    {"id": "s", "type": "cls.set", "pos": {"x": 0, "y": 0}, "params": {"class": "gb7_tank"}},
                    {"id": "i", "type": "cls.is", "pos": {"x": 0, "y": 200}, "params": {"class": "medic gb7_tank"}}
                ],
                "edges": []
            })
            .to_string(),
        )
        .unwrap();
        let used = classes_used(&g);
        assert_eq!(used.iter().cloned().collect::<Vec<_>>(), vec!["gb7_tank", "medic"]);
        let mut cb = bundle_for(&maker, &used);
        assert_eq!((cb.own.len(), cb.declared.clone()), (1, vec!["gb7_tank".to_string()]));
        assert!(cb.weapons().contains("plasma"), "its class's weapon travels too");
        let graphs = tmp("m-graphs");
        let wb = weaponkind::bundle(&maker, &graphs, &cb.weapons(), Some("gb42"), true).unwrap();
        cb.pack_all(&maker, "gb42", &wb.renames, &BTreeMap::new()).unwrap();
        assert_eq!(cb.classes[0].name, "gb42_medic");
        assert_eq!(cb.classes[0].weapons, "knife lsw:gb42_plasma");
        assert_eq!(cb.item_classes()[0].name, "gb42_medic");
        let e = cb.entries(&maker, 1 << 20).unwrap();
        assert_eq!(e[0].0, PACK_INI);
        assert!(String::from_utf8_lossy(&e[0].1).contains("[gb42_medic]"));
        // the graph names the shared class now (the list and both nodes; the shared one stays)
        let mut v = serde_json::to_value(&g).unwrap();
        rewrite_graph(&mut v, &cb.renames);
        assert_eq!(v["classes"]["classes"][0]["class"], "gb42_medic");
        let is = v["nodes"].as_array().unwrap().iter().find(|n| n["id"] == "i").unwrap();
        assert_eq!(is["params"]["class"], "gb42_medic gb7_tank");
        // used-by: a graph naming it only in Class Is' list counts
        let gd = tmp("m-usedby");
        std::fs::write(gd.join("other.graph.json"), json!({"mode": {"id": "other"}, "nodes": [{"id": "i", "type": "cls.is", "params": {"class": "tank medic"}}]}).to_string()).unwrap();
        assert_eq!(users(&maker, Some(&gd), &["medic".to_string()], &Except::default(), ""), vec!["the Game Mode Studio mode other"]);
        // missing ones are said
        assert_eq!(classes_missing(&maker, &["medic".to_string(), "gb7_tank".to_string()]), vec!["gb7_tank"]);
    }

    /// C16 share edge case (classes): two class packages by one maker, each with its own player model
    /// and sound of one name. The second used to get the first one's ("kept"). Now its model gets a
    /// folder and name of its own (gb42_guy_2/gb42_guy_2.mdl, its T file with it) and its sound
    /// whoosh_2.wav; its classes.ini follows (the model keys only: a class called what its model is
    /// keeps its name); the same files are shared; removing takes what only it used.
    #[test]
    fn a_makers_player_models_of_one_name_in_two_packages_each_come() {
        let game = tmp("fitc-game");
        std::fs::create_dir_all(game.join(classes::MODES_DIR)).unwrap();
        let pkg = |tag: &str, class: &str, model: Vec<u8>, whoosh: &[u8]| -> PathBuf {
            let src = tmp(tag);
            let mut c = defaults(class);
            for (k, v) in [("name", "Guy"), ("model", "gb42_guy"), ("ability1", "dash force=700 up=120"), ("ability1_name", "Dash"), ("ability1_snd", "lsc/gb42/whoosh.wav"), ("ability1_cd", "6")] {
                c.set(k, v);
            }
            let t = [b"T".as_slice(), &model].concat();
            unpack(&src, &[
                (PACK_INI.into(), classes::write("", &[c]).into_bytes()),
                ("models/player/gb42_guy/gb42_guy.mdl".into(), model),
                ("models/player/gb42_guy/gb42_guyT.mdl".into(), t),
                ("sound/lsc/gb42/whoosh.wav".into(), whoosh.to_vec()),
            ]);
            src
        };
        let installed = |name: &str| {
            let (_, blocks) = cp::split_blocks(&read_ini(&game));
            blocks.iter().flat_map(|b| classes::parse(&b.body)).find(|c| c.name == name).unwrap()
        };
        let one = mdl(&ALL_GROUPS);
        let other = mdl(&[7, 6, 5, 4, 3, 2, 1, 0]);
        let a = pkg("fitc-a", "gb42_a", one.clone(), b"W1");
        install_block(&game, &a, "mod-1", "gb42").unwrap();
        // another class, named what its model is, with another model and sound of those names
        let b = pkg("fitc-b", "gb42_guy", other.clone(), b"W2");
        let (names, kept) = install_block(&game, &b, "mod-2", "gb42").unwrap();
        assert_eq!((names, kept), (vec!["gb42_guy".to_string()], vec![]));
        let cb = installed("gb42_guy");
        assert_eq!((cb.model.as_str(), cb.abilities[0].snd.as_str()), ("gb42_guy_2", "lsc/gb42/whoosh_2.wav"));
        assert_eq!(std::fs::read(game.join("models/player/gb42_guy_2/gb42_guy_2.mdl")).unwrap(), other);
        assert!(game.join("models/player/gb42_guy_2/gb42_guy_2T.mdl").is_file());
        assert_eq!(std::fs::read(game.join("models/player/gb42_guy/gb42_guy.mdl")).unwrap(), one, "the first one's stays");
        assert_eq!(std::fs::read(game.join("sound/lsc/gb42/whoosh_2.wav")).unwrap(), b"W2");
        assert_eq!(installed("gb42_a").model, "gb42_guy");
        // a third with the first one's files: shared, nothing new
        let c = pkg("fitc-c", "gb42_c", one.clone(), b"W1");
        install_block(&game, &c, "mod-3", "gb42").unwrap();
        assert_eq!(installed("gb42_c").model, "gb42_guy");
        assert!(!game.join("models/player/gb42_guy_3").exists());
        // removing: the second's own files go; the first one's stay while the third uses them
        uninstall(&game, "mod-2", &Except::default()).unwrap();
        assert!(!game.join("models/player/gb42_guy_2/gb42_guy_2.mdl").exists() && !game.join("sound/lsc/gb42/whoosh_2.wav").exists());
        uninstall(&game, "mod-1", &Except::default()).unwrap();
        assert!(game.join("models/player/gb42_guy/gb42_guy.mdl").is_file() && game.join("sound/lsc/gb42/whoosh.wav").is_file(), "the third still uses them");
        uninstall(&game, "mod-3", &Except::default()).unwrap();
        assert!(!game.join("models/player/gb42_guy/gb42_guy.mdl").exists() && !game.join("sound/lsc/gb42/whoosh.wav").exists(), "and they go with the last one using them");
        for d in [game, a, b, c] {
            let _ = std::fs::remove_dir_all(d);
        }
    }

    /// Class Studio across the studios (docs/CLASSES.md §7 phase 8): a class with its own player
    /// model, a custom weapon and an ability; a mode offering it; packed as a community class with
    /// the weapon under the namespace; installed into a clean game where everything resolves;
    /// uninstall refused while a mode (or a graph, a map, a weapon, a creature) names it; remixed
    /// with the credit (and the remix keeps the weapon from going); sent to a server and taken off.
    #[test]
    fn a_class_with_a_custom_weapon_round_trip() {
        let hl = tmp("x-hl");
        let maker = hl.join("cstrike");
        let f = files(&hl);
        put(&maker.join("models/mine/v_plasma.mdl"), b"IDST plasma");
        put(&maker.join("sound/mine/zap.wav"), b"RIFF zap");
        put(&maker.join("sound/mine/whoosh.wav"), b"RIFF whoosh");
        put(&maker.join("models/player/scoutguy/scoutguy.mdl"), &mdl(&ALL_GROUPS));
        put(&maker.join("models/player/scoutguy/scoutguyT.mdl"), b"IDST textures");
        put(&maker.join(weapons::FILE_REL), b"[plasma]\nname = Plasma\nmodel_v = models/mine/v_plasma.mdl\nsnd_fire = mine/zap.wav\n");
        // the class, with the weapon and an ability
        let mut c = defaults("scout");
        for (k, v) in [("name", "Scout"), ("model", "scoutguy"), ("weapons", "knife lsw:plasma"), ("speed", "1.15"), ("ability1", "dash force=700 up=120"), ("ability1_name", "Dash"), ("ability1_snd", "mine/whoosh.wav"), ("ability1_cd", "6")] {
            c.set(k, v);
        }
        assert!(classes::save(&f, &SaveReq { classes: vec![c] }).unwrap());
        // a mode offering it (Class Studio's Modes tab): removing your own class is refused then
        let offer = ModeClasses { classes: vec![ClassOffer { class: "scout".into(), team: "any".into() }], ..Default::default() };
        assert!(classes::save_mode(&f, &ModeReq { mode: "classic".into(), classes: offer, reset: false }).unwrap());
        assert_eq!(own_users(&maker, "scout"), vec!["the mode classic"]);
        assert!(classes::one(&f, "scout", &json!({}), "", true).unwrap_err().contains("classic"));

        // packed: the weapon under the namespace, the model in its own folder, the sound moved
        let c = classes::every(&maker).into_iter().find(|c| c.name == "scout").unwrap();
        let graphs = tmp("x-graphs");
        let b = weaponkind::bundle(&maker, &graphs, &used_weapons(&c), Some("gb42"), true).unwrap();
        assert_eq!(b.renames["plasma"], "gb42_plasma");
        let (sc, packed) = pack(&c, "gb42", &maker, &b.renames);
        assert_eq!((sc.name.as_str(), sc.model.as_str(), sc.weapons.as_str()), ("gb42_scout", "gb42_scoutguy", "knife lsw:gb42_plasma"));
        assert_eq!(sc.abilities[0].snd, "lsc/gb42/whoosh.wav");
        assert!(packed.contains(&("models/player/scoutguy/scoutguy.mdl".to_string(), "models/player/gb42_scoutguy/gb42_scoutguy.mdl".to_string())), "{packed:?}");
        assert!(packed.iter().any(|(_, t)| t == "models/player/gb42_scoutguy/gb42_scoutguyT.mdl"));
        let pkg = tmp("x-pkg");
        let mut entries: Vec<(String, Vec<u8>)> = vec![(PACK_INI.into(), classes::write("", std::slice::from_ref(&sc)).into_bytes())];
        for (from, to) in &packed {
            entries.push((to.clone(), std::fs::read(maker.join(from)).unwrap()));
        }
        entries.extend(b.entries(&maker, 64 << 20).unwrap());
        unpack(&pkg, &entries);

        // a clean game: its weapon, then the class, as the package's blocks
        let phl = tmp("x-player");
        let player = phl.join("cstrike");
        std::fs::create_dir_all(player.join(classes::MODES_DIR)).unwrap();
        assert!(read_pack(&pkg, "gb9", &[]).is_err(), "named for who shared it");
        let v = install_content(&player, &pkg, "mod-77", "gb42", &mut |_: &[String]| Ok(vec![])).unwrap();
        assert_eq!((v["types"].clone(), v["weapons"].clone()), (json!(["gb42_scout"]), json!(["gb42_plasma"])));
        assert!(player.join("models/player/gb42_scoutguy/gb42_scoutguy.mdl").is_file() && player.join("models/player/gb42_scoutguy/gb42_scoutguyT.mdl").is_file());
        assert!(player.join("sound/lsc/gb42/whoosh.wav").is_file());
        let w = weapons::parse(&std::fs::read_to_string(player.join(weapons::FILE_REL)).unwrap()).into_iter().find(|w| w.name == "gb42_plasma").unwrap();
        assert!(player.join(&w.model_v).is_file(), "the weapon's model resolves");
        let (own, inst) = classes::split(&read_ini(&player));
        assert!(own.is_empty() && inst.len() == 1 && inst[0].0.weapons == "knife lsw:gb42_plasma");
        assert!(classes::check(&[inst[0].0.clone()], &classes::weapon_names(&player)).iter().all(|p| !p.error));
        assert!(read_ini(&player).contains("(shared classes"), "the block note names classes");

        // used-by: a mode's list keeps it (unless that mode goes with it), and so do a Game Mode
        // Studio graph, a map's entities, a weapon's classes= and a creature that hates it
        std::fs::write(player.join(classes::MODES_DIR).join("classic.classes.ini"), "pick = menu\ngb42_scout any\n").unwrap();
        let none = Except::default();
        assert_eq!(used_by_except(&player, None, "mod-77", &none), vec!["the mode classic"]);
        assert!(uninstall(&player, "mod-77", &none).unwrap_err().contains("the mode classic"));
        let own_mode = Except { mode: "classic".into(), ..Default::default() };
        assert!(used_by_except(&player, None, "mod-77", &own_mode).is_empty());
        let gd = tmp("x-gms");
        std::fs::write(gd.join("mymode.graph.json"), r#"{"schema":"loner-strike/graph","version":4,"mode":{"id":"mymode","name":"Mine"},"classes":{"pick":"menu","when":"spawn","change":"next","classes":[{"class":"gb42_scout","team":"ct"}]},"nodes":[],"edges":[]}"#).unwrap();
        assert_eq!(used_by_except(&player, Some(&gd), "mod-77", &own_mode), vec!["the Game Mode Studio mode mymode"]);
        // (a Studio graph reads its class list too)
        let g = super::super::studio::graph::parse(&std::fs::read_to_string(gd.join("mymode.graph.json")).unwrap()).unwrap();
        assert_eq!(g.classes.classes[0].class, "gb42_scout");
        put(&player.join("maps/cl_map.bsp"), &bsp("{\n\"classname\" \"worldspawn\"\n}\n{\n\"classname\" \"ls_pickup\"\n\"classes\" \"tank gb42_scout\"\n}\n"));
        put(&player.join(weapons::FILE_REL), format!("[rail]\nname = Rail\nclasses = gb42_scout\n{}", std::fs::read_to_string(player.join(weapons::FILE_REL)).unwrap()).as_bytes());
        put(&player.join(super::super::creatures::FILE_REL), b"[imp]\nbase = zombie\nhates = class:gb42_scout\n[imp2]\nbase = zombie\nhates = class:gb42_scouts\n");
        let u = used_by_except(&player, None, "mod-77", &own_mode);
        assert_eq!(u, vec!["the map cl_map", "your weapon rail", "your creature imp"], "{u:?}");
        std::fs::remove_file(player.join("maps/cl_map.bsp")).unwrap();
        std::fs::remove_file(player.join(super::super::creatures::FILE_REL)).unwrap();
        let wtext = std::fs::read_to_string(player.join(weapons::FILE_REL)).unwrap().replace("[rail]\nname = Rail\nclasses = gb42_scout\n", "");
        std::fs::write(player.join(weapons::FILE_REL), wtext).unwrap();
        std::fs::remove_file(player.join(classes::MODES_DIR).join("classic.classes.ini")).unwrap();

        // remix: your copy, the credit kept; it names the shared weapon, so that weapon can't go
        let lib = tmp("x-lib");
        assert_eq!(remix(&player, &lib, "gb42_scout", Some("my_scout")).unwrap(), "my_scout");
        assert!(super::super::communitylib::credits(&lib).contains_key(&credit_key("my_scout")));
        assert_eq!(weaponkind::used_by(&player, "mod-77"), vec!["your class my_scout"]);
        assert!(weaponkind::guard(&player, "mod-77", &Except::default()).unwrap_err().contains("my_scout"));
        // a remix keeps the shared class's model and sound: they stay when the package goes
        let pf = files(&phl);
        classes::one(&pf, "my_scout", &json!({"weapons": "knife"}), "", false).unwrap();
        assert!(weaponkind::used_by(&player, "mod-77").is_empty());
        uninstall(&player, "mod-77", &none).unwrap();
        assert!(player.join("models/player/gb42_scoutguy/gb42_scoutguy.mdl").is_file() && player.join("sound/lsc/gb42/whoosh.wav").is_file(), "the remix still uses them");
        assert!(classes::check(&classes::every(&player), &[]).iter().all(|p| !p.error));
        // (taken out again, nothing uses the class files: the weapon package comes off with its files)
        classes::one(&pf, "my_scout", &json!({}), "", true).unwrap();
        super::super::weaponsend::drop_block(&player, "mod-77").unwrap();
        assert!(!player.join(&w.model_v).exists());
        assert!(classes::split(&read_ini(&player)).1.is_empty());

        // send to a server: the class with its model and sound, and the weapon it carries
        let server = tmp("x-server");
        let v = super::super::classsend::send(&maker, &server, &["scout".to_string()], &[]).unwrap();
        assert_eq!((v["types"].clone(), v["weapons"].clone()), (json!(["scout"]), json!(["plasma"])));
        assert!(server.join("models/player/scoutguy/scoutguy.mdl").is_file() && server.join("sound/mine/whoosh.wav").is_file() && server.join("models/mine/v_plasma.mdl").is_file());
        assert_eq!(classes::parse(&read_ini(&server)).len(), 1);
        assert_eq!(weapons::parse(&std::fs::read_to_string(server.join(weapons::FILE_REL)).unwrap()).len(), 1);
        assert!(super::super::classsend::status(&maker, &server).contains(&json!({"name": "scout", "state": "current"})));
        // taken off: the class, its files and the weapon go
        super::super::classsend::send(&maker, &server, &[], &["scout".to_string()]).unwrap();
        assert!(!server.join("models/player/scoutguy/scoutguy.mdl").exists() && !server.join("models/mine/v_plasma.mdl").exists());
        assert!(classes::parse(&read_ini(&server)).is_empty());
        assert!(weapons::parse(&std::fs::read_to_string(server.join(weapons::FILE_REL)).unwrap_or_default()).is_empty());
        for d in [hl, graphs, pkg, phl, gd, lib, server] {
            let _ = std::fs::remove_dir_all(d);
        }
    }

    #[test]
    fn a_hostile_class_package_writes_nothing() {
        let game = tmp("h-game");
        let src = tmp("h-src");
        put(&src.join("models/player/gb42_nohead/gb42_nohead.mdl"), &mdl(&[2, 3, 4]));
        for (ini, why) in [
            ("[gb42_x]\nname = X\nmodel = ../../evil\n", "player model"),
            ("[gb7_x]\nname = X\n", "named for who shared it"),
            ("[gb42_x]\nname = X\n[evil]\nhealth = 1\n", "named for who shared it"),
            ("[gb42_x]\nname = X\nmodel = otherguy\n", "folder"),
            ("[gb42_x]\nname = X\nweapons = lsw:ghost\n", "ghost"),
            ("[gb42_x]\nname = X\nmodel = gb42_nohead\n", "hitboxes"),
        ] {
            put(&src.join(PACK_INI), ini.as_bytes());
            let e = install_block(&game, &src, "mod-1", "gb42").unwrap_err();
            assert!(e.contains(why), "{ini}: {e}");
            assert!(!game.join(FILE_REL).exists(), "{ini}");
        }
        // a block whose wrote: line names files outside the game: nothing outside goes
        let outside = tmp("h-outside");
        std::fs::write(outside.join("keep.mdl"), b"x").unwrap();
        put(&game.join(FILE_REL), format!("; >>> from mod-2\n; types: gb42_a\n; wrote: {} models/../../h-outside/keep.mdl\n[gb42_a]\nname = A\n; <<< end mod-2\n", outside.join("keep.mdl").display()).as_bytes());
        drop_block(&game, "mod-2").unwrap();
        assert!(outside.join("keep.mdl").is_file());
        assert!(classes::split(&read_ini(&game)).1.is_empty());
        for d in [game, src, outside] {
            let _ = std::fs::remove_dir_all(d);
        }
    }

    /// Anything failing takes the whole package back out: a class whose weapon is missing leaves
    /// no weapons block behind.
    #[test]
    fn a_failed_install_leaves_nothing_half_in() {
        let game = tmp("r-game");
        let src = tmp("r-src");
        put(&src.join(weaponkind::BUNDLE_INI), b"[gb42_plasma]\nname = Plasma\n");
        put(&src.join(PACK_INI), b"[gb42_x]\nname = X\nweapons = lsw:plasma\n");
        assert!(install_content(&game, &src, "mod-3", "gb42", &mut |_: &[String]| Ok(vec![])).is_err());
        assert!(weapons::split(&std::fs::read_to_string(game.join(weapons::FILE_REL)).unwrap_or_default()).1.is_empty());
        assert!(classes::split(&read_ini(&game)).1.is_empty());
        // and a weapon logic that won't build takes the class's weapons back out too
        put(&src.join(PACK_INI), b"[gb42_x]\nname = X\nweapons = lsw:gb42_plasma\n");
        assert!(install_content(&game, &src, "mod-3", "gb42", &mut |_: &[String]| Err("won't build".into())).unwrap_err().contains("won't build"));
        assert!(weapons::split(&std::fs::read_to_string(game.join(weapons::FILE_REL)).unwrap_or_default()).1.is_empty());
        let v = install_content(&game, &src, "mod-3", "gb42", &mut |_: &[String]| Ok(vec![])).unwrap();
        assert_eq!(v["types"], json!(["gb42_x"]));
        for d in [game, src] {
            let _ = std::fs::remove_dir_all(d);
        }
    }

    #[test]
    fn a_failed_update_puts_the_old_class_back() {
        let game = tmp("u-game");
        let v1 = tmp("u-v1");
        let v2 = tmp("u-v2");
        let keep = tmp("u-keep");
        for (src, hp, file) in [(&v1, "90", "one.wav"), (&v2, "200", "two.wav")] {
            put(&src.join(format!("sound/lsc/gb42/{file}")), file.as_bytes());
            put(&src.join(PACK_INI), format!("[gb42_tank]\nname = Tank\nhealth = {hp}\nsnd_pick = lsc/gb42/{file}\n").as_bytes());
        }
        put(&game.join(FILE_REL), b"[mine]\nname = Mine\nspeed = 1.2\n");
        install_block(&game, &v1, "mod-9", "gb42").unwrap();
        assert!(keep_block(&game, "mod-9", &keep).unwrap());
        install_block(&game, &v2, "mod-9", "gb42").unwrap();
        assert!(game.join("sound/lsc/gb42/two.wav").is_file() && !game.join("sound/lsc/gb42/one.wav").exists());
        restore_kept(&game, "mod-9", &keep).unwrap();
        let (own, inst) = classes::split(&read_ini(&game));
        assert_eq!(inst[0].0.health, 90.0);
        assert_eq!(own.len(), 1, "your own part untouched");
        assert!(game.join("sound/lsc/gb42/one.wav").is_file() && !game.join("sound/lsc/gb42/two.wav").exists());
        uninstall(&game, "mod-9", &Except::default()).unwrap();
        assert!(!game.join("sound/lsc/gb42/one.wav").exists());
        for d in [game, v1, v2, keep] {
            let _ = std::fs::remove_dir_all(d);
        }
    }

    #[test]
    fn the_class_kind_is_known_and_asks_about_creatures() {
        use super::super::community::{trust, Kind};
        assert_eq!(Kind::parse("class"), Some(Kind::Class));
        assert!(Kind::Class.can_install());
        assert_eq!(serde_json::to_value(Kind::Class).unwrap(), json!("class"));
        let it = Item { kind: Kind::Class, creatures: vec![cp::ItemCreature { name: "gb42.imp".into(), model: false, sounds: 0 }], ..Default::default() };
        let t = trust(Kind::Class, Some(&it), false);
        assert!(t.allowed && t.confirm.as_deref().is_some_and(|c| c.contains("gb42.imp")));
        let mut it = Item { kind: Kind::Class, classes: vec![ItemClass { name: "gb42_scout".into(), ..Default::default() }, ItemClass { name: "scout".into(), ..Default::default() }], needs_classes: vec!["gb7_tank".into(), "../x".into()], ..Default::default() };
        clean_item_classes(&mut it);
        assert_eq!(it.classes.len(), 1);
        assert_eq!(it.needs_classes, vec!["gb7_tank"]);
        // a class carrying creature-spawning abilities brings the type: its own under the namespace
        let mut c = defaults("summoner");
        c.set("ability1", "creature type=imp count=1");
        let dir = tmp("k-game");
        assert_eq!(creature_types_for(&dir, &c), vec!["imp"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_class_only_brings_files_in_its_makers_folders() {
        let (game, src) = (tmp("home-game"), tmp("home-src"));
        put(&src.join(PACK_INI), b"[gb42_x]\nname = X\nsnd_pick = weapons/ak47-1.wav\n");
        put(&src.join("sound/weapons/ak47-1.wav"), b"RIFF not the game's");
        assert!(install_block(&game, &src, "mod-1", "gb42").unwrap_err().contains("own folder"));
        assert!(!game.join("sound/weapons/ak47-1.wav").exists() && !game.join(FILE_REL).exists());
        std::fs::remove_file(src.join("sound/weapons/ak47-1.wav")).unwrap();
        install_block(&game, &src, "mod-1", "gb42").unwrap();
        // a remix of someone's class packs their model under the remixer's name
        assert_eq!((shared_model("gb7", "gb42_guy"), shared_model("gb7", "gb7_guy"), shared_model("gb7", "guy")), ("gb7_gb42_guy".into(), "gb7_guy".into(), "gb7_guy".into()));
        for d in [game, src] {
            let _ = std::fs::remove_dir_all(d);
        }
    }

    /// A community mode's classes go to a server with it: installed ones with their files, the
    /// custom weapons they give, the creatures they spawn; all of it comes off again.
    #[test]
    fn a_modes_classes_go_to_a_server_with_it() {
        use super::super::{classsend, creatures, weaponsend};
        let (local, server, src) = (tmp("srv-hl").join("cstrike"), tmp("srv-hlds").join("cstrike"), tmp("srv-src"));
        for d in [&local, &server] {
            std::fs::create_dir_all(d.join(classes::MODES_DIR)).unwrap();
        }
        put(&src.join(weaponkind::BUNDLE_INI), b"[gb42_plasma]\nname = Plasma\n");
        put(&src.join("sound/lsc/gb42/hi.wav"), b"RIFF hi");
        put(&src.join(PACK_INI), b"[gb42_medic]\nname = Medic\nweapons = knife lsw:gb42_plasma\nsnd_pick = lsc/gb42/hi.wav\nability1 = creature type=gb42.imp count=1\n[gb42_tank]\nname = Tank\n");
        weaponkind::install_bundle(&local, &src, "mod-5", "gb42").unwrap();
        install_block(&local, &src, "mod-5", "gb42").unwrap();
        put(&local.join(creatures::FILE_REL), b"; >>> from mod-5\n; owner: gb42\n; types: gb42.imp\n[gb42.imp]\nbase = zombie\n; <<< end mod-5\n");
        put(&server.join(FILE_REL), b"[gb42_tank]\nname = The server's own\n");
        let used: BTreeSet<String> = ["gb42_medic", "gb42_tank", "gb9_gone"].into_iter().map(String::from).collect();
        let w = classsend::weapons_of(&local, &used);
        assert_eq!(w.iter().collect::<Vec<_>>(), ["gb42_plasma"]);
        weaponsend::carry_used(&local, &server, "mod-5", &w).unwrap();
        for _ in 0..2 {
            let v = classsend::carry_used(&local, &server, "mod-5", &used).unwrap();
            assert_eq!((v["types"].clone(), v["skipped"].clone(), v["creatures"].clone()), (json!(["gb42_medic"]), json!(["gb42_tank"]), json!(["gb42.imp"])));
        }
        assert!(server.join("sound/lsc/gb42/hi.wav").is_file());
        assert_eq!(weapons::parse(&std::fs::read_to_string(server.join(weapons::FILE_REL)).unwrap()).len(), 1);
        classsend::drop_all(&server, "mod-5").unwrap();
        assert!(!server.join("sound/lsc/gb42/hi.wav").exists());
        assert_eq!(std::fs::read_to_string(server.join(FILE_REL)).unwrap(), "[gb42_tank]\nname = The server's own\n");
        assert!(!std::fs::read_to_string(server.join(creatures::FILE_REL)).unwrap().contains("[gb42.imp]"));
        assert!(classsend::carry_used(&local, &server, "bad id", &used).is_err());
    }
}
