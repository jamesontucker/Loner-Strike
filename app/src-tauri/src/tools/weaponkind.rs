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
use std::collections::{BTreeMap, BTreeSet};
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
    crate::sys::read_game_text(&dir.join(FILE_REL)).unwrap_or_default()
}

/// A shared weapon's name: `gb<id>_<name>`, 24 at most (the HUD's weapon_lsw_ name).
pub fn shared_name(ns: &str, name: &str) -> String {
    let mut n = format!("{ns}_{name}");
    n.truncate(weapons::MAX_NAME);
    n.trim_end_matches('_').to_string()
}

/// R-022: why a package can't go out because packing cut two names to the same shared name (or
/// to the name of a shared one it uses as it is), or None. `pairs`: (your name, its shared name);
/// `taken`: names it carries as they are (shared weapons or classes it needs). Two the same could
/// be published but never installed, or one would quietly stand in for the other.
pub fn shared_name_clash(pairs: &[(String, String)], taken: &[String]) -> Option<String> {
    for (i, (a, x)) in pairs.iter().enumerate() {
        if let Some((b, _)) = pairs[..i].iter().find(|(b, y)| y == x && b != a) {
            return Some(
                crate::i18n::Msg::new("tools.community.sharedNameClash", "{{a}} and {{b}} would both be shared as {{shared}}: shared names are cut to {{max}} characters with your GameBanana name in front. Give one of them a shorter name, or one that differs sooner.")
                    .arg("a", b)
                    .arg("b", a)
                    .arg("shared", x)
                    .arg("max", weapons::MAX_NAME.to_string())
                    .en(),
            );
        }
        if taken.iter().any(|t| t == x) {
            return Some(
                crate::i18n::Msg::new("tools.community.sharedNameTaken", "{{a}} would be shared as {{shared}}, the name of the shared one it uses: shared names are cut to {{max}} characters with your GameBanana name in front. Give it a shorter name.")
                    .arg("a", a)
                    .arg("shared", x)
                    .arg("max", weapons::MAX_NAME.to_string())
                    .en(),
            );
        }
    }
    None
}

/// The namespace the publish checks pack under before publishing: the person's own GameBanana
/// name when it's known (so names cut to 24 characters are cut as they will be), else a stand-in.
pub fn check_namespace() -> String {
    cp::namespace_of(super::community::known_member()).unwrap_or_else(|| "gb1".into())
}

/// Is `name` one of someone's shared weapons (`gb<digits>_…`)?
pub fn is_shared_name(name: &str) -> bool {
    name.strip_prefix("gb").and_then(|r| r.split_once('_')).is_some_and(|(d, rest)| !d.is_empty() && d.bytes().all(|c| c.is_ascii_digit()) && !d.starts_with('0') && !rest.is_empty())
}

/// Your weapon `name` (in your own part of weapons.ini, not one from Community).
fn own_weapon(ini: &str, name: &str) -> Result<Weapon, String> {
    let n = name.trim().to_ascii_lowercase();
    if is_shared_name(&n) {
        return Err(crate::i18n::Msg::new("tools.classes.share.fromCommunity", "{{name}} came from Community. Remix it to make your own copy, then share that.").arg("name", &n).en());
    }
    let (user, _) = cp::split_blocks(ini);
    weapons::parse(&user).into_iter().find(|w| w.name == n).ok_or_else(|| crate::i18n::Msg::new("tools.weaponShare.theresNoWeaponCalled", "There's no weapon called {{name}} in your weapons. Save it in Weapon Studio first.").arg("name", &n).en())
}

/// A file the weapon names that isn't the game's own (doctor's stock lists): it goes with it.
fn custom(rel: &str) -> bool {
    !rel.is_empty() && weapons::safe_rel(rel) && !crate::fastdl::valves(rel)
}

/// Where a package's custom files go (and in the game it's installed in): all in the maker's own
/// folder, each under its own name; another of that name, from another folder, gets a number
/// (zap.wav, zap_2.wav). One of these for everything in a package, so every reference agrees.
#[derive(Debug, Default)]
pub struct Places(Vec<(String, String)>);

impl Places {
    /// Where the game file `rel` goes, in `home` (lsw, or lsc for a class's own files).
    pub fn place(&mut self, rel: &str, home: &str, ns: &str) -> String {
        if let Some((_, to)) = self.0.iter().find(|(r, t)| r.eq_ignore_ascii_case(rel) && t.split('/').nth(1) == Some(home)) {
            return to.clone();
        }
        let top = rel.split('/').next().unwrap_or("");
        let file = rel.rsplit('/').next().unwrap_or(rel);
        let (stem, ext) = file.rsplit_once('.').unwrap_or((file, ""));
        let mut to = format!("{top}/{home}/{ns}/{file}");
        let mut n = 2;
        while self.0.iter().any(|(_, t)| t.eq_ignore_ascii_case(&to)) {
            to = format!("{top}/{home}/{ns}/{stem}_{n}.{ext}");
            n += 1;
        }
        self.0.push((rel.to_string(), to.clone()));
        to
    }
}

/// The weapon renamed and its custom files moved under the namespace, with the files to pack
/// (path in the game → path in the package).
pub fn pack(w: &Weapon, ns: &str) -> (Weapon, Vec<(String, String)>) {
    pack_in(w, ns, &mut Places::default())
}

/// `pack`, with where the rest of the package's files go.
pub fn pack_in(w: &Weapon, ns: &str, places: &mut Places) -> (Weapon, Vec<(String, String)>) {
    let mut out = w.clone();
    out.name = shared_name(ns, &w.name);
    let mut files: Vec<(String, String)> = Vec::new();
    let mut take = |rel: &str| -> String {
        if !custom(rel) {
            return rel.to_string();
        }
        let to = places.place(rel, "lsw", ns);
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
    // (a weapon someone shared, installed here, keeps its name: it's declared, not packed)
    out.more = super::weaponlayer::rewrite(&w.more, &mut |rel: &str| if weapons::safe_rel(rel) { take(rel) } else { rel.to_string() }, &|n: &str| if is_shared_name(n) { n.to_string() } else { shared_name(ns, n) });
    (out, files)
}

/// A weapon and every weapon it needs (split children, mode switches, spawned projectiles),
/// each once, the weapon first. A shared weapon installed here that one needs isn't in the list
/// (it's declared: `with_needs_declared`). Err when one it needs isn't in this game at all.
pub fn with_needs(ini: &str, name: &str) -> Result<Vec<Weapon>, String> {
    with_needs_declared(ini, name).map(|(own, _)| own)
}

/// `with_needs`, and the shared weapons installed here it needs (they travel by name).
pub fn with_needs_declared(ini: &str, name: &str) -> Result<(Vec<Weapon>, Vec<String>), String> {
    let first = own_weapon(ini, name)?;
    let (own, declared) = closure(ini, std::slice::from_ref(&first.name), 9)?;
    if own.len() > 9 {
        return Err(crate::i18n::Msg::new("tools.weaponShare.weaponNeedsMoreThan", "That weapon needs more than 8 others: share fewer at once.").en().into());
    }
    Ok((own, declared))
}

/// The weapons `roots` name and every weapon they need: your own (to pack, in order) and the
/// shared ones installed here (declared). Err for a name this game doesn't have, or past `cap`.
fn closure(ini: &str, roots: &[String], cap: usize) -> Result<(Vec<Weapon>, Vec<String>), String> {
    let (user, blocks) = cp::split_blocks(ini);
    let own = weapons::parse(&user);
    let installed: Vec<String> = blocks.iter().flat_map(|b| weapons::parse(&b.body).into_iter().map(|w| w.name)).collect();
    let mut out: Vec<Weapon> = Vec::new();
    let mut declared: Vec<String> = Vec::new();
    let mut queue: Vec<String> = roots.iter().map(|n| n.trim().to_ascii_lowercase()).collect();
    let mut i = 0;
    while i < queue.len() {
        let n = queue[i].clone();
        i += 1;
        if out.iter().any(|w| w.name == n) || declared.contains(&n) {
            continue;
        }
        if let Some(w) = own.iter().find(|w| w.name == n) {
            queue.extend(super::weaponlayer::needs(&w.more));
            out.push(w.clone());
            if out.len() > cap {
                return Err(crate::i18n::Msg::new("tools.weaponShare.usesMoreThanYour", "It uses more than {{max}} of your own weapons: share fewer at once.").arg("max", &cap).en());
            }
        } else if installed.contains(&n) {
            declared.push(n);
        } else {
            let by = out.iter().find(|w| super::weaponlayer::needs(&w.more).contains(&n)).map(|w| w.name.clone());
            return Err(match by {
                Some(b) => crate::i18n::Msg::new("tools.weaponShare.needsUnsaved", "{{weapon}} needs {{name}}, which isn't in your weapons: save it in Weapon Studio first.").arg("weapon", &b).arg("name", &n).en(),
                None => crate::i18n::Msg::new("tools.weaponShare.usesMissingWeapon", "It uses the custom weapon {{name}}, which isn't in this game's weapons: make it in Weapon Studio (or get it from Community), or take it out.").arg("name", &n).en(),
            });
        }
    }
    declared.sort();
    Ok((out, declared))
}

pub fn readiness(dir: &Path, lib: &Path, name: &str) -> Result<Value, String> {
    let (list, declared) = with_needs_declared(&read_ini(dir), name)?;
    let w = list[0].clone();
    let mut files: Vec<(String, String)> = Vec::new();
    for x in &list {
        for f in pack(x, "gb0").1 {
            if !files.contains(&f) {
                files.push(f);
            }
        }
    }
    super::weaponsend::with_companion_pairs(dir, &mut files);
    let missing: Vec<String> = files.iter().filter(|(from, _)| weapons::inside(dir, from).map(|p| !p.is_file()).unwrap_or(true)).map(|(f, _)| f.clone()).collect();
    let blockers: Vec<Value> = missing.iter().map(|f| json!(crate::i18n::Msg::new("tools.classes.share.missingFile", "The game doesn't have {{path}}: put it back or pick another file.").arg("path", f).en())).collect();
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
    // the creature types its behaviors spawn: packed with it (one that can't be shared stops it)
    let ctypes: Vec<String> = list.iter().flat_map(|x| super::weaponlayer::creature_types(&x.more).into_iter().chain(logic_creatures(dir, &x.name))).collect::<BTreeSet<_>>().into_iter().collect();
    let game = dir.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let l = cp::listing(dir.parent().unwrap_or(dir), &game, &ctypes);
    if let Some(p) = l["problem"].as_str() {
        blockers.push(json!(p));
    }
    // (R-022: two names cut to the same shared name, with the person's own GameBanana name when
    // it's known; build_package checks again with the one it's published under)
    if let Some(ns) = cp::namespace_of(super::community::known_member()) {
        let pairs: Vec<(String, String)> = list.iter().map(|x| (x.name.clone(), pack(x, &ns).0.name)).collect();
        if let Some(why) = shared_name_clash(&pairs, &declared) {
            blockers.push(json!(why));
        }
    }
    // (shared weapons it needs that are installed here: named in its listing, fetched on install)
    let mut v = json!({"name": w.name, "display": w.display, "includes": includes, "needs": needs, "declared": declared, "logic": logic, "creatures": l["includes"], "blockers": blockers, "remixOf": credit, "member": super::community::known_member()});
    // (each blocker's key, for Publish to show it translated)
    super::community::list_keys(&mut v, &["blockers", "creatures"]);
    Ok(v)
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
    let (list, declared) = with_needs_declared(&read_ini(dir), name)?;
    let w = list[0].clone();
    let title = one_line(&req.publish.title, 80);
    let author = one_line(&req.publish.author, 40);
    if title.is_empty() || author.is_empty() {
        return Err(crate::i18n::Msg::new("tools.community.giveNameSayMade", "Give it a name and say who made it (your GameBanana name).").en().into());
    }
    let member = if req.publish.member > 0 { req.publish.member } else { super::community::known_member() };
    let ns = cp::namespace_of(member).ok_or_else(|| crate::i18n::Msg::new("tools.weaponShare.addYourGamebananaProfile", "Add your GameBanana profile link: shared weapons are named for your GameBanana account.").en())?;
    // the weapon and what it needs (split children, mode switches), all under the namespace
    let mut shared_list: Vec<Weapon> = Vec::new();
    let mut files: Vec<(String, String)> = Vec::new();
    let mut places = Places::default();
    for x in &list {
        let (sx, fx) = pack_in(x, &ns, &mut places);
        shared_list.push(sx);
        for f in fx {
            if !files.contains(&f) {
                files.push(f);
            }
        }
    }
    let pairs: Vec<(String, String)> = list.iter().zip(&shared_list).map(|(x, sx)| (x.name.clone(), sx.name.clone())).collect();
    if let Some(why) = shared_name_clash(&pairs, &declared) {
        return Err(why);
    }
    // the creature types its behaviors spawn (Creature Studio) travel in its creature pack, named
    // for you as a creature shared on its own is (an installed one of someone else's as it came)
    let ctypes: Vec<String> = list.iter().flat_map(|x| super::weaponlayer::creature_types(&x.more).into_iter().chain(logic_creatures(dir, &x.name))).collect::<BTreeSet<_>>().into_iter().collect();
    let hl = dir.parent().unwrap_or(dir).to_path_buf();
    let cpack = cp::pack_types(&hl, game, &ctypes, &ns)?;
    for sx in shared_list.iter_mut() {
        sx.more = super::weaponlayer::rename_creatures(&sx.more, &cpack.renames);
    }
    let shared = shared_list[0].clone();
    // each weapon's logic graph (Game Mode Studio) travels with it, renamed for the namespace,
    // with the files it names; the app that installs it builds it (nothing compiled is shared)
    let mut logic: Vec<(String, Vec<u8>)> = Vec::new();
    let mut caps: Vec<String> = Vec::new();
    for (x, sx) in list.iter().zip(shared_list.iter()) {
        if let Some(g) = logic_graph(&super::studio::graphs_dir(), &x.name)? {
            let (lg, lf) = pack_logic_in(&g, &sx.name, &ns, &mut places);
            for c in super::studio::graph::capabilities(&lg) {
                if !caps.iter().any(|x| x == c) {
                    caps.push(c.to_string());
                }
            }
            for f in lf {
                if !files.contains(&f) {
                    files.push(f);
                }
            }
            // (the creatures and weapons it names, as they're shared)
            let mut v = serde_json::to_value(&lg).map_err(|e| e.to_string())?;
            cp::rewrite_graph_json(&mut v, &cpack.renames);
            rewrite_graph(&mut v, &list.iter().zip(shared_list.iter()).map(|(x, sx)| (x.name.clone(), sx.name.clone())).collect());
            logic.push((format!("logic/{}.graph.json", lg.mode.id), serde_json::to_vec_pretty(&v).map_err(|e| e.to_string())?));
        }
    }
    let (pic, ext) = if req.preview.data.is_empty() { return Err(crate::i18n::Msg::new("tools.creaturekind.addPreviewPictureD", "Add a preview picture (the 3D view).").en().into()) } else { decode_shot(&req.preview)? };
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
        needs_weapons: declared,
        logic_capabilities: caps,
        creatures: cpack.item_creatures(),
        remix_of: remix_of.clone(),
        added: now(),
        updated: now(),
        ..Default::default()
    };
    let mut readme = format!(
        "{title}\r\nby {author}\r\n\r\n{}\r\n\r\nA custom weapon for Counter-Strike 1.6 and Condition Zero with Loner-Strike (lonerstrike.com): no client mod, players download the files.\r\nIn the app: Community, Get. Its name is {}: modes offer it by that name.\r\n",
        item.summary, shared.name
    );
    if let Some(r) = &remix_of {
        readme.push_str(&format!("\r\nA remix of {} by {} (https://gamebanana.com/mods/{}).\r\n", r.name, r.author, r.gb));
    }
    if !item.needs_weapons.is_empty() {
        readme.push_str(&format!("\r\nNeeds:\r\n- Custom weapons (Weapon Studio, from Community): {}\r\n", item.needs_weapons.join(", ")));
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
    // (a model's textures and sequence files go with it)
    super::weaponsend::with_companion_pairs(dir, &mut files);
    let mut size: u64 = 0;
    for (from, to) in &files {
        let p = weapons::inside(dir, from).filter(|p| p.is_file()).ok_or_else(|| crate::i18n::Msg::new("tools.classes.share.noFile", "The game doesn't have {{path}}.").arg("path", &from).en())?;
        let body = std::fs::read(&p).map_err(|e| crate::i18n::Msg::new("fastdl.couldntRead", "Couldn't read {{path}} ({{reason}}).").arg("path", &from).arg("reason", &e).en())?;
        size += body.len() as u64;
        if size > MAX_ZIP {
            return Err(crate::i18n::Msg::new("tools.weaponShare.weaponsFilesAreToo", "The weapon's files are too big to share (64 MB at most).").en().into());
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
    entries.extend(cpack.entries(MAX_ZIP / 2)?);
    let contents: Vec<String> = entries.iter().map(|e| e.0.clone()).collect();
    if let Some(why) = package_refusal(&item, &contents) {
        return Err(why);
    }
    std::fs::create_dir_all(out_dir).map_err(|e| crate::i18n::Msg::new("tools.classes.share.noFolder", "Couldn't make the packages folder ({{reason}}).").arg("reason", &e).en())?;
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
    crate::sys::write_atomic(&out_dir.join(format!("{stem}.zip")), &bytes).map_err(|e| crate::i18n::Msg::new("tools.classes.share.cantSave", "Couldn't save the package ({{reason}}).").arg("reason", &e).en())?;
    let shot_dir = out_dir.join(format!("{stem}-screenshots"));
    let _ = std::fs::remove_dir_all(&shot_dir);
    std::fs::create_dir_all(&shot_dir).map_err(|e| crate::i18n::Msg::new("tools.classes.share.cantSavePreview", "Couldn't save the preview ({{reason}}).").arg("reason", &e).en())?;
    let shot = format!("{stem}-1.{ext}");
    std::fs::write(shot_dir.join(&shot), &pic).map_err(|e| crate::i18n::Msg::new("tools.classes.share.cantSavePreview", "Couldn't save the preview ({{reason}}).").arg("reason", &e).en())?;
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
        "{}\n\nA custom weapon for Loner-Strike (lonerstrike.com): open Community in the app and click Get. Its name is {name}; modes offer it by that name, and bots buy and use it. No client mod: nothing in the download runs code, it's a weapons.ini section with its model, sounds and sprites.\n",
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

/// Is a file in `ns`'s own folders: under lsw/<ns>/ or lsc/<ns>/ (models, sounds, sprites), its
/// player models (models/player/<ns>_…/) and its weapons' HUD entries. Nothing else may come from
/// what `ns` shares, so it never stands in for the game's own file or another maker's.
pub fn at_home(rel: &str, ns: &str) -> bool {
    let low = rel.to_ascii_lowercase();
    !ns.is_empty()
        && !crate::fastdl::valves(&low)
        && (["models", "sound", "sprites"].iter().any(|top| low.starts_with(&format!("{top}/lsw/{ns}/")) || low.starts_with(&format!("{top}/lsc/{ns}/")))
            || low.starts_with(&format!("models/player/{ns}_"))
            || low.starts_with(&format!("sprites/weapon_lsw_{ns}_")))
}

/// The custom files the logic graphs in an unpacked package name, for the weapons `names` (a graph
/// that can't be read names none: the capability gate refuses it).
fn package_logic_files(src: &Path, names: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for dir in ["logic", BUNDLE_LOGIC].iter().map(|d| src.join(d)).filter(|d| d.is_dir()) {
        for p in crate::archive::walk(&dir).into_iter().filter(|p| p.to_string_lossy().to_ascii_lowercase().ends_with(".graph.json")) {
            let Some(g) = crate::caps::read_text(&p, "weapon's logic graph", 2 << 20).ok().and_then(|t| super::studio::graph::parse(&t).ok()) else { continue };
            if names.contains(&g.mode.weapon) {
                out.extend(logic_files(&g));
            }
        }
    }
    out
}

/// The shared weapons an unpacked package `src` brings (weapons/weapons.ini), checked: only
/// weapons named for `namespace`, every value and file path as the Studio's checks want. None
/// when it brings no weapons.
pub fn read_pack(src: &Path, namespace: &str) -> Result<Option<Vec<Weapon>>, String> {
    let p = src.join(PACK_INI);
    let Ok(meta) = std::fs::symlink_metadata(&p) else { return Ok(None) };
    if !meta.is_file() || meta.len() > 256 << 10 {
        return Err(crate::i18n::Msg::new("tools.weaponShare.weaponsDownloadCantRead", "The weapons in this download can't be read (weapons/weapons.ini).").en().into());
    }
    let text = std::fs::read(&p).map(|b| crate::sys::game_text(&b)).map_err(|_| crate::i18n::Msg::new("tools.weaponShare.weaponsDownloadCantRead", "The weapons in this download can't be read (weapons/weapons.ini).").en())?;
    let list = weapons::parse(&text);
    if list.is_empty() {
        return Err(crate::i18n::Msg::new("tools.weaponShare.downloadHasNoWeapon", "This download has no weapon in it (weapons/weapons.ini).").en().into());
    }
    if namespace.is_empty() || !cp::valid_id(namespace) {
        return Err(crate::i18n::Msg::new("tools.weaponShare.weaponsArentNamedWho", "Its weapons aren't named for who shared them: it wasn't installed.").en().into());
    }
    let prefix = format!("{namespace}_");
    if let Some(w) = list.iter().find(|w| !w.name.starts_with(&prefix)) {
        return Err(crate::i18n::Msg::new("tools.classes.share.notTheirs", "{{name}} isn't named for who shared it: it wasn't installed.").arg("name", &w.name).en());
    }
    // (a shared weapon of another maker's it needs comes on its own: declared, not packed)
    let others: Vec<String> = list.iter().flat_map(|w| super::weaponlayer::needs(&w.more)).filter(|n| is_shared_name(n) && !n.starts_with(&prefix)).collect();
    if let Some(p) = weapons::check_with(&list, &others).into_iter().find(|p| p.error) {
        return Err(format!("{}: {}", p.at, p.text));
    }
    // every file it brings is in its sharer's own folders, never the game's or another maker's
    let names: Vec<String> = list.iter().map(|w| w.name.clone()).collect();
    if let Some(f) = list.iter().flat_map(|w| super::weaponsend::files_in(w, src)).chain(package_logic_files(src, &names)).find(|f| !at_home(f, namespace) && src.join(f).exists()) {
        return Err(crate::i18n::Msg::new("tools.classes.share.fileNotTheirs", "The download brings {{file}}, which isn't in its sharer's own folder: it wasn't installed.").arg("file", &f).en());
    }
    Ok(Some(list))
}

/// Puts a block (id `id`) of shared weapons into `game_dir` from an unpacked package `src`: only
/// weapons named for `namespace`, their files where the game has none (one in the maker's folder
/// that another of their packages brought, different, gets a name of its own: weaponsend::fit_names,
/// which changes `src`; another different file there is kept), the block replacing one of the same id. A weapon another block already brings stays
/// that block's (a map and a mode bringing the same shared weapon: it's there once). Returns
/// (names, kept files).
pub fn install_block(game_dir: &Path, src: &Path, id: &str, namespace: &str) -> Result<(Vec<String>, Vec<String>), String> {
    if !cp::valid_id(id) {
        return Err(crate::i18n::Msg::new("tools.weaponShare.packageCantNamedWeapons", "That package can't be named in weapons.ini.").en().into());
    }
    let mut list = read_pack(src, namespace)?.ok_or_else(|| crate::i18n::Msg::new("tools.weaponShare.downloadHasNoWeapon", "This download has no weapon in it (weapons/weapons.ini).").en())?;
    // (the block's previous version first: an update replaces it)
    super::weaponsend::drop_block(game_dir, id)?;
    let (_, others) = cp::split_blocks(&read_ini(game_dir));
    let elsewhere: Vec<String> = others.iter().flat_map(|b| weapons::parse(&b.body).into_iter().map(|w| w.name)).collect();
    list.retain(|w| !elsewhere.contains(&w.name));
    if list.is_empty() {
        return Ok((vec![], vec![]));
    }
    let mut files: Vec<String> = Vec::new();
    for w in &list {
        for f in super::weaponsend::files_in(w, src) {
            if !files.iter().any(|x| x.eq_ignore_ascii_case(&f)) {
                files.push(f);
            }
        }
    }
    // (and what their logic uses: its plugin loads those files with the map)
    let names: Vec<String> = list.iter().map(|w| w.name.clone()).collect();
    for f in package_logic_files(src, &names) {
        if at_home(&f, namespace) && !files.iter().any(|x| x.eq_ignore_ascii_case(&f)) {
            files.push(f);
        }
    }
    let home = |f: &str| at_home(f, namespace);
    // a file of its maker's folder that another of their packages brought here with other contents:
    // this package's gets a name of its own (its texts follow it), and its weapons are read again
    if !super::weaponsend::fit_names(src, game_dir, &mut files, &home)?.is_empty() {
        list = read_pack(src, namespace)?.ok_or_else(|| crate::i18n::Msg::new("tools.weaponShare.downloadHasNoWeapon", "This download has no weapon in it (weapons/weapons.ini).").en())?;
        list.retain(|w| !elsewhere.contains(&w.name));
    }
    let (wrote, kept) = super::weaponsend::copy_new(src, game_dir, &files, Some(&home))?;
    let body = weapons::write("", &list);
    let b = format!("; >>> from {id}\n; owner: {namespace}\n; types: {}\n; files: {}\n{}{}; <<< end {id}\n", names.join(" "), files.join(" "), if wrote.is_empty() { String::new() } else { format!("; wrote: {}\n", wrote.join(" ")) }, body);
    let p = game_dir.join(FILE_REL);
    let (user, mut blocks) = cp::split_blocks(&read_ini(game_dir));
    let (_, mut new) = cp::split_blocks(&b);
    new.iter_mut().for_each(|b| b.note_sums(game_dir, &wrote));
    blocks.append(&mut new);
    super::weaponsend::write_ini(&p, &cp::join_blocks(&user, &blocks), &crate::i18n::Msg::new("tools.weaponShare.history.installShared", "Install a shared weapon").en())?;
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
    let mut msg = if types.is_empty() {
        crate::i18n::Msg::new("tools.weaponShare.alreadyHere", "Its weapons were already here (another installed item brings them).").en()
    } else {
        crate::i18n::Msg::plural("tools.weaponShare.added", "Added {{names}}. Modes offer it from the next map (Weapon Studio > Modes).", "Added {{names}}. Modes offer them from the next map (Weapon Studio > Modes).").count(types.len()).arg("names", types.join(", ")).en()
    };
    if !kept.is_empty() {
        msg = crate::i18n::Msg::new("tools.community.keptOwnAfter", "{{text}} Kept your own {{files}} (a different file of that name).").arg("text", &msg).arg("files", kept.join(", ")).en();
    }
    Ok(json!({"ok": true, "kind": "weapon", "types": types, "kept": kept, "message": msg}))
}

// ---- weapons other creations use (modes, maps, creatures: docs/WEAPONS.md §7.10) ----------------

fn name_byte(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

/// The `lsw:<name>` spans in a text: (start of the name, end), each a valid weapon name.
fn ref_spans(text: &str) -> Vec<(usize, usize)> {
    // (ASCII lower-casing keeps every byte where it was)
    let low = text.to_ascii_lowercase();
    let b = low.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(at) = low[i..].find("lsw:") {
        let at = i + at;
        let s = at + 4;
        let mut e = s;
        while e < b.len() && name_byte(b[e]) {
            e += 1;
        }
        // (a word of its own: not "xlsw:", and the name ends at a non-name character)
        if (at == 0 || !name_byte(b[at - 1])) && e > s && weapons::valid_name(&low[s..e]) {
            out.push((s, e));
        }
        i = s;
    }
    out
}

/// The custom weapons a text names as `lsw:<name>` (map entity values, creatures.ini drops,
/// loot lines, a graph's settings).
pub fn refs_in_text(text: &str) -> BTreeSet<String> {
    let low = text.to_ascii_lowercase();
    ref_spans(text).into_iter().map(|(a, b)| low[a..b].to_string()).collect()
}

/// The text with `lsw:<old>` written `lsw:<new>` for each rename (nothing else touched).
pub fn rewrite_refs(text: &str, renames: &BTreeMap<String, String>) -> String {
    if renames.is_empty() {
        return text.to_string();
    }
    let low = text.to_ascii_lowercase();
    let mut out = text.to_string();
    for (a, b) in ref_spans(text).into_iter().rev() {
        if let Some(to) = renames.get(&low[a..b]) {
            out.replace_range(a..b, to);
        }
    }
    out
}

/// Every string in a JSON value (a graph), walked.
fn json_strings_mut(v: &mut Value, f: &mut dyn FnMut(&mut String)) {
    match v {
        Value::String(s) => f(s),
        Value::Array(a) => {
            for x in a.iter_mut() {
                json_strings_mut(x, &mut *f);
            }
        }
        Value::Object(o) => {
            for x in o.values_mut() {
                json_strings_mut(x, &mut *f);
            }
        }
        _ => {}
    }
}

/// The custom weapons a mode graph uses: its offer list, and anything that names `lsw:<name>`
/// (node settings, start values, table cells).
pub fn weapons_used(g: &super::studio::graph::Graph) -> Vec<String> {
    let mut out: BTreeSet<String> = g.weapons.iter().map(|o| o.weapon.trim().to_ascii_lowercase()).filter(|n| weapons::valid_name(n)).collect();
    let mut v = serde_json::to_value(g).unwrap_or_default();
    json_strings_mut(&mut v, &mut |s: &mut String| out.extend(refs_in_text(s.as_str())));
    out.into_iter().collect()
}

/// A graph (as JSON) with its custom weapons renamed: the offer list and every `lsw:<name>`.
pub fn rewrite_graph(v: &mut Value, renames: &BTreeMap<String, String>) {
    if renames.is_empty() {
        return;
    }
    if let Some(list) = v.get_mut("weapons").and_then(|w| w.as_array_mut()) {
        for o in list.iter_mut() {
            if let Some(to) = o.get("weapon").and_then(|n| n.as_str()).and_then(|n| renames.get(&n.trim().to_ascii_lowercase())).cloned() {
                o["weapon"] = json!(to);
            }
        }
    }
    // (a weapon node's or event's plain name; lsw:<name> ones below)
    for n in v.get_mut("nodes").and_then(|n| n.as_array_mut()).into_iter().flatten() {
        if !n.get("type").and_then(|t| t.as_str()).is_some_and(|t| t.starts_with("wpn.")) {
            continue;
        }
        for k in ["name", "weapon"] {
            let Some(to) = n.get("params").and_then(|p| p.get(k)).and_then(|x| x.as_str()).and_then(|s| renames.get(&s.trim().to_ascii_lowercase())).cloned() else { continue };
            n["params"][k] = json!(to);
        }
    }
    json_strings_mut(v, &mut |s: &mut String| {
        if s.to_ascii_lowercase().contains("lsw:") {
            *s = rewrite_refs(s.as_str(), renames);
        }
    });
}

/// Of these, the ones this game doesn't have (yours or installed, parts included).
pub fn weapons_missing(game_dir: &Path, used: &[String]) -> Vec<String> {
    let have: Vec<String> = weapons::parse(&read_ini(game_dir)).into_iter().map(|w| w.name).collect();
    used.iter().filter(|n| !have.contains(n)).cloned().collect()
}

/// Your own weapons among `used` (what makes a publish need your GameBanana account).
pub fn own_used(game_dir: &Path, used: &BTreeSet<String>) -> bool {
    let (user, _) = cp::split_blocks(&read_ini(game_dir));
    weapons::parse(&user).iter().any(|w| used.contains(&w.name))
}

/// The Creature Studio types the weapons `used` names (and every weapon they need, yours or
/// installed) spawn: they travel in the creation's creature pack.
pub fn creature_types_of(game_dir: &Path, used: &BTreeSet<String>) -> Vec<String> {
    let all = weapons::parse(&read_ini(game_dir));
    let mut queue: Vec<String> = used.iter().cloned().collect();
    let mut seen: Vec<String> = Vec::new();
    let mut out: Vec<String> = Vec::new();
    while let Some(n) = queue.pop() {
        if seen.contains(&n) {
            continue;
        }
        seen.push(n.clone());
        let Some(w) = all.iter().find(|w| w.name == n) else { continue };
        queue.extend(super::weaponlayer::needs(&w.more));
        out.extend(super::weaponlayer::creature_types(&w.more));
        out.extend(logic_creatures(game_dir, &n));
    }
    out.sort();
    out.dedup();
    out
}

/// Where weapons' logic graphs are: (your own, the Studio's graphs; the library, where an install
/// keeps an installed weapon's under `<lib>/<its block>/`). Tests read only what a test set for
/// itself (`TEST_LOGIC_DIRS`), never the app's own folders.
fn logic_dirs() -> Option<(PathBuf, PathBuf)> {
    #[cfg(test)]
    return TEST_LOGIC_DIRS.with(|d| d.borrow().clone());
    #[allow(unreachable_code)]
    Some((super::studio::graphs_dir(), super::communitylib::lib_dir()))
}

#[cfg(test)]
thread_local! {
    pub static TEST_LOGIC_DIRS: std::cell::RefCell<Option<(PathBuf, PathBuf)>> = const { std::cell::RefCell::new(None) };
}

/// The custom creature types a weapon's logic graph spawns: your own weapon's graph, or, for a
/// shared weapon installed in `game_dir`, the one its install kept (a weapon sent to a server
/// alone, or with a mode, took only the creatures its behaviors name, and its logic spawned
/// nothing there).
fn logic_creatures(game_dir: &Path, weapon: &str) -> Vec<String> {
    let Some((own, lib)) = logic_dirs() else { return vec![] };
    let (_, blocks) = cp::split_blocks(&read_ini(game_dir));
    let dir = blocks.iter().find(|b| cp::valid_id(&b.id) && weapons::parse(&b.body).iter().any(|w| w.name == weapon)).map(|b| lib.join(&b.id)).unwrap_or(own);
    let g = logic_graph(&dir, weapon).ok().flatten();
    g.map(|g| cp::types_in_graph(&g).into_iter().filter(|t| cp::has_custom(std::slice::from_ref(t))).collect()).unwrap_or_default()
}

/// What in weapons.ini spawns one of `types` (a creature block going would leave them spawning
/// nothing): "your weapon x", "the installed weapon y"; `except` a weapons block going with it.
pub fn creature_users(game_dir: &Path, types: &[String], except: &str) -> Vec<String> {
    let (user, blocks) = cp::split_blocks(&read_ini(game_dir));
    let mut out = Vec::new();
    let uses = |w: &Weapon| super::weaponlayer::creature_types(&w.more).iter().any(|t| types.iter().any(|x| x.eq_ignore_ascii_case(t)));
    for w in weapons::parse(&user).iter().filter(|w| uses(w)) {
        out.push(format!("your weapon {}", w.name));
    }
    for b in blocks.iter().filter(|b| b.id != except) {
        for w in weapons::parse(&b.body).iter().filter(|w| uses(w)) {
            out.push(format!("the installed weapon {}", w.name));
        }
    }
    out.sort();
    out.dedup();
    out
}

/// Where a creation's packed weapons sit in its package (beside its other files).
pub const BUNDLE_INI: &str = PACK_INI;
/// ...and their logic graphs (built by the app that installs it).
pub const BUNDLE_LOGIC: &str = "weapons/logic";

/// The custom weapons a creation (a map, a mode, a creature) brings or names: your own ones
/// packed under your namespace, with their files and logic, and the shared ones installed here
/// declared by name (the installing app fetches them from Community, asking first).
#[derive(Debug, Clone, Default)]
pub struct Bundle {
    /// packed, renamed under the namespace, files relocated
    pub weapons: Vec<Weapon>,
    /// (game path here, path in the package)
    pub files: Vec<(String, String)>,
    /// (path in the package, text): HUD entries and logic graphs
    pub texts: Vec<(String, Vec<u8>)>,
    /// your name -> its shared name (for the creation's own references)
    pub renames: BTreeMap<String, String>,
    /// shared weapons it needs that come from Community on their own
    pub declared: Vec<String>,
    /// your weapons it packs (as you named them), for the publish checks
    pub from: Vec<String>,
    /// what their logic graphs do beyond their own game (the entry's logicCapabilities)
    pub caps: Vec<String>,
}

impl Bundle {
    pub fn is_empty(&self) -> bool {
        self.weapons.is_empty() && self.declared.is_empty()
    }
    /// The entry's `weapons` list.
    pub fn item_weapons(&self) -> Vec<ItemWeapon> {
        self.weapons
            .iter()
            .filter(|w| !w.is_part())
            .map(|w| ItemWeapon {
                name: w.name.clone(),
                model: w.model_v.contains("/lsw/"),
                sounds: w.snd_fire.split_whitespace().chain(w.snd_reload.split_whitespace()).filter(|s| s.starts_with("lsw/")).count() as u32,
            })
            .collect()
    }
    /// A text (entities, creatures.ini) with your weapons' names as they're shared.
    pub fn rewrite(&self, text: &str) -> String {
        rewrite_refs(text, &self.renames)
    }
    /// What goes in the package: (path, bytes); the files read from `game_dir`, checked against `limit`.
    pub fn entries(&self, game_dir: &Path, limit: u64) -> Result<Vec<(String, Vec<u8>)>, String> {
        if self.weapons.is_empty() {
            return Ok(vec![]);
        }
        let mut out: Vec<(String, Vec<u8>)> = vec![(BUNDLE_INI.to_string(), weapons::write("", &self.weapons).into_bytes())];
        let mut size = 0u64;
        for (from, to) in &self.files {
            let p = weapons::inside(game_dir, from).filter(|p| p.is_file()).ok_or_else(|| crate::i18n::Msg::new("tools.weaponShare.missingFileStudio", "The game doesn't have {{path}}: put it back or pick another file in Weapon Studio.").arg("path", from).en())?;
            let body = std::fs::read(&p).map_err(|e| crate::i18n::Msg::new("tools.classes.share.cantRead", "Couldn't read {{path}} ({{reason}}).").arg("path", from).arg("reason", &e).en())?;
            size += body.len() as u64;
            if size > limit {
                return Err(crate::i18n::Msg::new("tools.weaponShare.filesOver", "The custom weapons' files are over {{mb}} MB.").arg("mb", limit >> 20).en());
            }
            out.push((to.clone(), body));
        }
        out.extend(self.texts.iter().cloned());
        Ok(out)
    }
    /// Files it would pack that this game doesn't have (a publish blocker).
    pub fn missing(&self, game_dir: &Path) -> Vec<String> {
        self.files.iter().filter(|(f, _)| weapons::inside(game_dir, f).map(|p| !p.is_file()).unwrap_or(true)).map(|(f, _)| f.clone()).collect()
    }
    /// The packed weapons with the creature types their behaviors spawn renamed as the
    /// creation's creature pack shares them.
    pub fn rename_creatures(&mut self, renames: &BTreeMap<String, String>) {
        for w in self.weapons.iter_mut() {
            w.more = super::weaponlayer::rename_creatures(&w.more, renames);
        }
        // (and the ones their logic graphs spawn)
        self.edit_logic(&|v| cp::rewrite_graph_json(v, renames));
    }
    /// Changes the packed logic graphs, as JSON.
    fn edit_logic(&mut self, f: &dyn Fn(&mut Value)) {
        for (_, body) in self.texts.iter_mut().filter(|(p, _)| p.starts_with(BUNDLE_LOGIC)) {
            let Ok(mut v) = serde_json::from_slice::<Value>(body) else { continue };
            f(&mut v);
            *body = serde_json::to_vec_pretty(&v).unwrap_or_else(|_| body.clone());
        }
    }
    /// For a publish page: your weapons it packs, as you named them.
    pub fn summary(&self) -> Vec<String> {
        self.from.clone()
    }
}

/// The bundle for a creation that uses `used`: your own weapons (and everything they need)
/// packed under `ns`, shared ones installed here declared. `logic_ok`: a weapon with a logic
/// graph can travel (a mode or a creature: the app that installs it builds it); a map can't
/// (its install has no compiler), so it's said instead. Err for a weapon this game doesn't
/// have, or your own weapons with no namespace (`ns` None: no GameBanana account known).
pub fn bundle(game_dir: &Path, graphs: &Path, used: &BTreeSet<String>, ns: Option<&str>, logic_ok: bool) -> Result<Bundle, String> {
    let ini = read_ini(game_dir);
    let roots: Vec<String> = used.iter().cloned().collect();
    // (with the weapons their logic graphs name)
    let mut roots = roots;
    let (own, declared) = loop {
        let found = closure(&ini, &roots, 16)?;
        let before = roots.len();
        for w in &found.0 {
            if let Some(g) = logic_graph(graphs, &w.name)? {
                roots.extend(weapons_used(&g).into_iter().filter(|n| !roots.contains(n) && !found.0.iter().any(|w| w.name == *n)).collect::<Vec<_>>());
            }
        }
        if roots.len() == before {
            break found;
        }
    };
    let mut b = Bundle { declared, ..Default::default() };
    if own.is_empty() {
        return Ok(b);
    }
    let ns = ns.filter(|n| !n.is_empty()).ok_or_else(|| crate::i18n::Msg::new("tools.weaponShare.ownWeaponsNeedMember", "It uses your own custom weapons: add your GameBanana profile link, so they're named for you.").en())?;
    let mut places = Places::default();
    for w in &own {
        let (sw, fx) = pack_in(w, ns, &mut places);
        b.renames.insert(w.name.clone(), sw.name.clone());
        for f in fx {
            if !b.files.contains(&f) {
                b.files.push(f);
            }
        }
        if !w.is_item() && !w.is_part() {
            let hud = std::fs::read_to_string(game_dir.join("sprites").join(format!("weapon_lsw_{}.txt", w.name))).unwrap_or_default();
            let hud = if hud.is_empty() { weapons::hud_txt(&sw, None) } else { hud_with_sheet(&hud, &sw) };
            b.texts.push((format!("sprites/weapon_lsw_{}.txt", sw.name), hud.into_bytes()));
        }
        if let Some(g) = logic_graph(graphs, &w.name)? {
            if !logic_ok {
                return Err(crate::i18n::Msg::new("tools.weaponShare.logicCantTravel", "{{name}} has its own logic graph, which can't travel inside a map. Share {{name}} on its own first (Weapon Studio > Share), then use the shared one.").arg("name", &w.name).en());
            }
            let (lg, lf) = pack_logic_in(&g, &sw.name, ns, &mut places);
            for c in super::studio::graph::capabilities(&lg) {
                if !b.caps.iter().any(|x| x == c) {
                    b.caps.push(c.to_string());
                }
            }
            for f in lf {
                if !b.files.contains(&f) {
                    b.files.push(f);
                }
            }
            b.texts.push((format!("{BUNDLE_LOGIC}/{}.graph.json", lg.mode.id), serde_json::to_vec_pretty(&lg).map_err(|e| e.to_string())?));
        }
        b.from.push(w.name.clone());
        b.weapons.push(sw);
    }
    // (R-022: two of them cut to the same shared name, or to a shared one's it uses)
    let pairs: Vec<(String, String)> = b.from.iter().zip(&b.weapons).map(|(x, sw)| (x.clone(), sw.name.clone())).collect();
    if let Some(why) = shared_name_clash(&pairs, &b.declared) {
        return Err(why);
    }
    // (a model's textures and sequence files go with it)
    super::weaponsend::with_companion_pairs(game_dir, &mut b.files);
    // (their logic names the packed weapons as they're shared too)
    let renames = b.renames.clone();
    b.edit_logic(&|v| rewrite_graph(v, &renames));
    Ok(b)
}

/// Installs the weapons a creation's package brings (`weapons/weapons.ini`) as the block `key`,
/// named for `namespace`; their logic graphs are built by `install_logic` after. Returns the
/// names (none when it brings none).
pub fn install_bundle(game_dir: &Path, src: &Path, key: &str, namespace: &str) -> Result<Vec<String>, String> {
    if read_pack(src, namespace)?.is_none() {
        return Ok(vec![]);
    }
    install_block(game_dir, src, key, namespace).map(|(names, _)| names)
}

/// May this entry provide the shared weapon `name`? Only the member its name is named for
/// (`gb<id>_`, the list's verified uploader of the entry): anyone can claim a name in a package.
pub fn provides(it: &super::community::Item, name: &str) -> bool {
    cp::namespace_of(it.owner_id).is_some_and(|ns| name.starts_with(&format!("{ns}_")))
}

/// The custom weapons an entry needs that this game doesn't have, each with the Community
/// weapon that brings it (None: none on the list, or one that can't be installed).
pub fn deps(needs: &[String], idx: &super::community::Index, game_dir: &Path) -> Vec<(String, Option<super::community::Item>)> {
    let missing = weapons_missing(game_dir, needs);
    missing
        .into_iter()
        .map(|n| {
            let by = idx
                .items
                .iter()
                .find(|i| i.kind == Kind::Weapon && i.weapons.iter().any(|w| w.name == n) && provides(i, &n) && super::community::try_refusal(i.status).is_none() && !super::community::is_revoked(idx, i))
                .cloned();
            (n, by)
        })
        .collect()
}

// ---- a weapon's logic graph (Game Mode Studio, docs/WEAPONS.md §7.5) ----------------------------

/// The graph id a weapon's logic has (24 letters at most, like the UI's logicId).
/// The {{what}} word caps::read_text gets for a weapon's logic graph, with its key (the panel
/// shows it translated inside "The {{what}} couldn't be read." and the like; i18n::annotate).
#[allow(dead_code)]
const WHAT_WORDS: [crate::i18n::Msg; 1] = [crate::i18n::Msg::new("tools.weaponShare.what.logicGraph", "weapon's logic graph")];

/// What can still use a shared weapon, class or creature, as used_by / users_of name it (these
/// files, classkind.rs and communitylib.rs build the same English with format!): each item of a
/// "{{users}}" list ("Not removed: its classes are still in use by {{users}}."), so the panel can
/// show each one translated (users_list, i18n.rs) and join them its language's way.
#[allow(dead_code)]
pub const USER_PHRASES: [crate::i18n::Msg; 10] = [
    crate::i18n::Msg::new("tools.users.mode", "the mode {{name}}"),
    crate::i18n::Msg::new("tools.users.studioMode", "the Game Mode Studio mode {{name}}"),
    crate::i18n::Msg::new("tools.users.map", "the map {{name}}"),
    crate::i18n::Msg::new("tools.users.installedWeapon", "the installed weapon {{name}}"),
    crate::i18n::Msg::new("tools.users.installedCreature", "the installed creature {{name}}"),
    crate::i18n::Msg::new("tools.users.installedClass", "the installed class {{name}}"),
    crate::i18n::Msg::new("tools.users.yourWeapon", "your weapon {{name}}"),
    crate::i18n::Msg::new("tools.users.yourCreature", "your creature {{name}}"),
    crate::i18n::Msg::new("tools.users.yourClass", "your class {{name}}"),
    crate::i18n::Msg::new("tools.users.weaponLogic", "the logic of your weapon {{name}}"),
];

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
        return Err(crate::i18n::Msg::new("tools.weaponShare.logicHasProblems", "{{name}}'s logic graph has problems: fix them in Game Mode Studio first.").arg("name", &name).en());
    }
    Ok(Some(g))
}

/// A logic graph for its shared weapon: its id and weapon renamed, its weapon events filtered to
/// it, its custom files moved under the namespace (path in the game, path in the package).
pub fn pack_logic(g: &super::studio::graph::Graph, shared: &str, ns: &str) -> (super::studio::graph::Graph, Vec<(String, String)>) {
    pack_logic_in(g, shared, ns, &mut Places::default())
}

/// The game file a logic graph's value names, if it's a custom one: (its path, whether the value
/// leaves out sound/).
fn logic_file(t: &str) -> Option<(String, bool)> {
    // (models/ and sprites/ as they are, a sound without sound/)
    let snd = t.to_ascii_lowercase().ends_with(".wav") && !t.to_ascii_lowercase().starts_with("sound/");
    let rel = if snd { format!("sound/{t}") } else { t.to_string() };
    custom(&rel).then_some((rel, snd))
}

/// Every value of a logic graph that may name a game file: its nodes' settings, and its
/// variables' starting files.
fn logic_values(g: &mut super::studio::graph::Graph) -> Vec<&mut Value> {
    let vars = g.variables.iter_mut().filter(|v| ["model", "sprite", "sound", "visual"].contains(&v.ty.as_str())).map(|v| &mut v.default);
    g.nodes.iter_mut().flat_map(|n| n.params.values_mut()).chain(vars).collect()
}

/// The custom game files a logic graph names.
pub fn logic_files(g: &super::studio::graph::Graph) -> Vec<String> {
    let mut g = g.clone();
    let mut out: Vec<String> = Vec::new();
    for v in logic_values(&mut g) {
        if let Some((rel, _)) = v.as_str().and_then(logic_file) {
            if !out.iter().any(|x| x.eq_ignore_ascii_case(&rel)) {
                out.push(rel);
            }
        }
    }
    out
}

/// `pack_logic`, with where the rest of the package's files go.
pub fn pack_logic_in(g: &super::studio::graph::Graph, shared: &str, ns: &str, places: &mut Places) -> (super::studio::graph::Graph, Vec<(String, String)>) {
    let mut out = g.clone();
    out.mode.id = logic_id(shared);
    out.mode.weapon = shared.to_string();
    let mut files: Vec<(String, String)> = Vec::new();
    for n in out.nodes.iter_mut() {
        if n.kind.starts_with("wpn.on_") {
            n.params.insert("name".into(), json!(shared));
        }
    }
    for v in logic_values(&mut out) {
        let Some((rel, snd)) = v.as_str().and_then(logic_file) else { continue };
        let to = places.place(&rel, "lsw", ns);
        if !files.iter().any(|(_, x)| *x == to) {
            files.push((rel.clone(), to.clone()));
        }
        *v = json!(if snd { to.trim_start_matches("sound/").to_string() } else { to });
    }
    (out, files)
}

/// What the logic graphs under `dir` do beyond their own game (Game Mode Studio's capability
/// codes, as a mode's), each once; none when there are none. Err for a graph that can't be read:
/// nothing gets built from a package whose graphs can't be checked.
pub fn logic_caps_in(dir: &Path) -> Result<Vec<String>, String> {
    if !dir.is_dir() {
        return Ok(vec![]);
    }
    let mut out: Vec<String> = Vec::new();
    for p in crate::archive::walk(dir).into_iter().filter(|p| p.to_string_lossy().to_ascii_lowercase().ends_with(".graph.json")) {
        let text = crate::caps::read_text(&p, "weapon's logic graph", 2 << 20)?;
        let g = super::studio::graph::parse(&text)?;
        for c in super::studio::graph::capabilities(&g) {
            if !out.iter().any(|x| x == c) {
                out.push(c.to_string());
            }
        }
    }
    Ok(out)
}

/// Whether a package's logic graph is to be built: one for a weapon it just brought (`names`) is;
/// one for a weapon another installed item already brings (`elsewhere`) has come with that one.
/// Err when it's neither, or the Studio wouldn't build it.
pub fn wants_logic(g: &super::studio::graph::Graph, names: &[String], elsewhere: &[String]) -> Result<bool, String> {
    if g.mode.weapon.is_empty() || g.mode.id != logic_id(&g.mode.weapon) || !(names.contains(&g.mode.weapon) || elsewhere.contains(&g.mode.weapon)) {
        return Err(crate::i18n::Msg::new("tools.weaponShare.logicNotOwn", "Its logic graph isn't for one of its own weapons: it wasn't installed.").en());
    }
    if !names.contains(&g.mode.weapon) {
        return Ok(false);
    }
    if super::studio::graph::has_errors(&super::studio::graph::validate(g)) {
        return Err(crate::i18n::Msg::new("tools.weaponShare.logicWontBuild", "{{name}}'s logic graph has problems the Studio won't build.").arg("name", &g.mode.weapon).en());
    }
    Ok(true)
}

/// The weapons this game has from blocks other than `key`.
fn brought_elsewhere(game_dir: &Path, key: &str) -> Vec<String> {
    let (_, blocks) = cp::split_blocks(&read_ini(game_dir));
    blocks.iter().filter(|b| b.id != key).flat_map(|b| weapons::parse(&b.body).into_iter().map(|w| w.name)).collect()
}

/// Everything about an unpacked package's creatures, weapons and their logic (graphs under
/// `logic_dir`) that would stop its install as block `key`, found before anything is written.
pub fn precheck(game_dir: &Path, src: &Path, logic_dir: &Path, key: &str, namespace: &str) -> Result<(), String> {
    if let Some((_, t)) = cp::find_pack(src) {
        cp::check_for(game_dir, &t, namespace, key)?;
    }
    let pack: Vec<String> = read_pack(src, namespace)?.unwrap_or_default().into_iter().map(|w| w.name).collect();
    if !logic_dir.is_dir() {
        return Ok(());
    }
    let elsewhere = brought_elsewhere(game_dir, key);
    let names: Vec<String> = pack.iter().filter(|n| !elsewhere.contains(n)).cloned().collect();
    // (the same package's earlier version: its logic goes with it)
    let (_, blocks) = cp::split_blocks(&read_ini(game_dir));
    let before: Vec<String> = blocks.iter().filter(|b| b.id == key).flat_map(|b| weapons::parse(&b.body).into_iter().map(|w| w.name)).collect();
    for p in crate::archive::walk(logic_dir).into_iter().filter(|p| p.to_string_lossy().to_ascii_lowercase().ends_with(".graph.json")) {
        let g = super::studio::graph::parse(&crate::caps::read_text(&p, "weapon's logic graph", 2 << 20)?)?;
        // (a weapon that's another item's has to be in this package too)
        let here: Vec<String> = elsewhere.iter().filter(|n| pack.contains(n)).cloned().collect();
        if wants_logic(&g, &names, &here)? {
            let uid = if before.contains(&g.mode.weapon) { "" } else { g.mode.uid.as_str() };
            super::studio::check_weapon_logic(&game_dir.join("addons/amxmodx/configs"), &g.mode.weapon, uid, &g.mode.id, &super::studio::gen::plugin_name(&g.mode.id))?;
        }
    }
    Ok(())
}

/// Builds the logic graphs a weapon package carries (`logic/*.graph.json`), each only for a
/// weapon `names` just installed, with the Studio's compiler on this computer, and keeps them in
/// the library (`<lib>/<key>/`). Returns the weapons that have logic. A graph that isn't one of
/// these weapons' logic, or won't build, stops the install.
pub fn install_logic(st: &Shared, src: &Path, names: &[String], key: &str) -> Result<Vec<String>, String> {
    if !src.is_dir() {
        return Ok(vec![]);
    }
    let found: Vec<PathBuf> = crate::archive::walk(src).into_iter().filter(|p| p.to_string_lossy().to_ascii_lowercase().ends_with(".graph.json")).collect();
    let elsewhere = st.local_game().map(|g| brought_elsewhere(&g.dir, key)).unwrap_or_default();
    let mut done = Vec::new();
    for p in found {
        let text = crate::caps::read_text(&p, "weapon's logic graph", 2 << 20)?;
        let g = super::studio::graph::parse(&text)?;
        if !wants_logic(&g, names, &elsewhere)? {
            continue;
        }
        let r = super::studio::compile(st, g.clone(), false)?;
        if r["ok"] != json!(true) {
            return Err(crate::i18n::Msg::new("tools.weaponShare.logicCouldntBuild", "{{name}}'s logic couldn't be built on this computer.").arg("name", &g.mode.weapon).en());
        }
        let dir = super::communitylib::lib_dir().join(key);
        let _ = std::fs::create_dir_all(&dir);
        crate::sys::write_atomic(&dir.join(format!("{}.graph.json", g.mode.id)), text.as_bytes()).map_err(|e| crate::i18n::Msg::new("tools.weaponShare.cantKeepLogic", "Couldn't keep the logic graph ({{reason}}).").arg("reason", &e).en())?;
        done.push(g.mode.weapon.clone());
    }
    Ok(done)
}

/// Takes an installed package's weapons (and the files only they wrote) off the game.
pub fn uninstall(game_dir: &Path, id: &str) -> Result<(), String> {
    guard(game_dir, id, &Except::default())?;
    super::weaponsend::drop_block(game_dir, id)
}

/// Err with the plain sentence when something in this game still uses a weapon of block `id`
/// (besides what `except` says is going with it).
pub fn guard(game_dir: &Path, id: &str, except: &Except) -> Result<(), String> {
    let users = used_by_except(game_dir, id, except);
    if users.is_empty() {
        return Ok(());
    }
    Err(if users.len() == 1 { crate::i18n::Msg::new("tools.weaponShare.stillUsedOne", "Not removed: {{users}} still uses its custom weapons. Remove or change that first.") } else { crate::i18n::Msg::new("tools.weaponShare.stillUsedMany", "Not removed: {{users}} still use its custom weapons. Remove or change those first.") }.arg("users", users.join(", ")).en())
}

/// What goes along with a block's owner when it's removed (its own uses don't count).
#[derive(Debug, Clone, Default)]
pub struct Except {
    /// maps (names) removed with it
    pub maps: Vec<String>,
    /// a mode removed with it
    pub mode: String,
    /// its creature block in creatures.ini (the same key), removed with it
    pub creatures: bool,
}

/// What else in this game uses a weapon of block `id` (see `used_by_except`).
pub fn used_by(game_dir: &Path, id: &str) -> Vec<String> {
    used_by_except(game_dir, id, &Except::default())
}

/// What else in this game uses a weapon of block `id`: your own weapons and other installed
/// blocks that need one (split children, mode switches), modes that offer one
/// (`<mode>.weapons.ini`), loot tables, creature types that drop one (creatures.ini, yours or
/// installed), player classes that name one (classes.ini, yours or installed), and maps whose
/// entities name one (a weapon spawner's `lsw:<name>`).
pub fn used_by_except(game_dir: &Path, id: &str, except: &Except) -> Vec<String> {
    let (_, blocks) = cp::split_blocks(&read_ini(game_dir));
    let Some(block) = blocks.iter().find(|b| b.id == id) else { return vec![] };
    let mine: Vec<String> = weapons::parse(&block.body).into_iter().map(|w| w.name).collect();
    let mut out = users_of(game_dir, &mine, id, except);
    let mut add = |s: String| {
        if !out.contains(&s) {
            out.push(s);
        }
    };
    // your Game Mode Studio graphs (modes not installed yet, weapons' logic) that offer or name one
    if let Ok(rd) = std::fs::read_dir(super::studio::graphs_dir()) {
        let mut graphs: Vec<_> = rd.flatten().map(|e| e.path()).filter(|p| p.to_string_lossy().ends_with(".graph.json")).collect();
        graphs.sort();
        for p in graphs {
            let Some(g) = crate::caps::read_text(&p, "mode graph", 4 << 20).ok().and_then(|t| super::studio::graph::parse(&t).ok()) else { continue };
            if !except.mode.is_empty() && g.mode.id == except.mode {
                continue;
            }
            if weapons_used(&g).iter().any(|n| mine.contains(n)) {
                add(if g.mode.weapon.is_empty() { format!("the Game Mode Studio mode {}", g.mode.id) } else { format!("the logic of your weapon {}", g.mode.weapon) });
            }
        }
    }
    out
}

/// What else in this game (besides block `id`) uses one of the weapons `mine`: see `used_by_except`.
pub fn users_of(game_dir: &Path, mine: &[String], id: &str, except: &Except) -> Vec<String> {
    if mine.is_empty() {
        return vec![];
    }
    let (user, blocks) = cp::split_blocks(&read_ini(game_dir));
    let mut out: Vec<String> = Vec::new();
    let mut add = |s: String| {
        if !out.contains(&s) {
            out.push(s);
        }
    };
    // (the files the going block wrote: a weapon of yours that names one would lose it, as a remix
    // made before remixes took their own copies does)
    let wrote: Vec<String> = blocks.iter().find(|b| b.id == id).map(|b| b.wrote.clone()).unwrap_or_default();
    for w in weapons::parse(&user) {
        if super::weaponlayer::needs(&w.more).iter().any(|n| mine.contains(n)) || super::weaponsend::files_of(&w).iter().any(|f| wrote.iter().any(|x| x.eq_ignore_ascii_case(f))) {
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
    let names_one = |t: &str| refs_in_text(t).iter().any(|n| mine.contains(n));
    // files that name weapons: mode offers, loot tables
    let cfg = game_dir.join(weapons::MODES_DIR);
    if let Ok(rd) = std::fs::read_dir(&cfg) {
        let mut files: Vec<_> = rd.flatten().collect();
        files.sort_by_key(|e| e.file_name());
        for e in files {
            let f = e.file_name().to_string_lossy().to_string();
            let low = f.to_ascii_lowercase();
            let offers = low.ends_with(".weapons.ini");
            if !(offers || low.ends_with(".loot.ini") || low == "loot.ini") {
                continue;
            }
            if offers && !except.mode.is_empty() && low == format!("{}.weapons.ini", except.mode.to_ascii_lowercase()) {
                continue;
            }
            let Ok(body) = crate::sys::read_game_text(&e.path()) else { continue };
            let uses = body.lines().any(|l| {
                let l = l.split(';').next().unwrap_or("").to_ascii_lowercase();
                names_one(&l) || (offers && l.split_whitespace().next().is_some_and(|n| mine.iter().any(|m| m == n)))
            });
            if uses {
                add(if offers { format!("the mode {}", f.trim_end_matches(".weapons.ini")) } else { f.clone() });
            }
        }
    }
    // creature types that drop one: yours, and each installed block (not the one going with it)
    let cini = crate::sys::read_game_text(&game_dir.join(super::creatures::FILE_REL)).unwrap_or_default();
    let (cuser, cblocks) = cp::split_blocks(&cini);
    for (n, body) in super::creaturesrv::sections(&cuser) {
        if names_one(&body) {
            add(format!("your creature {n}"));
        }
    }
    for b in cblocks.iter().filter(|b| !(except.creatures && b.id == id)) {
        for (n, body) in super::creaturesrv::sections(&b.body) {
            if names_one(&body) {
                add(format!("the installed creature {n}"));
            }
        }
    }
    // player classes that give, allow, forbid or spawn one (Class Studio): yours, and installed
    // ones (a class package's own weapons go with its classes, so its block doesn't count)
    for u in super::classkind::weapon_users(game_dir, mine, id) {
        add(u);
    }
    // maps whose entities name one (the game's own maps never do)
    if let Ok(rd) = std::fs::read_dir(game_dir.join("maps")) {
        let mut bsps: Vec<_> = rd.flatten().filter(|e| e.file_name().to_string_lossy().to_ascii_lowercase().ends_with(".bsp")).collect();
        bsps.sort_by_key(|e| e.file_name());
        for e in bsps {
            let f = e.file_name().to_string_lossy().to_string();
            let map = f[..f.len() - 4].to_string();
            if except.maps.iter().any(|m| m.eq_ignore_ascii_case(&map)) || crate::maps::is_stock_file(&format!("maps/{f}")) {
                continue;
            }
            if crate::navs::entity_text(&e.path()).is_some_and(|t| t.to_ascii_lowercase().contains("lsw:") && names_one(&t)) {
                add(format!("the map {map}"));
            }
        }
    }
    out
}

// ---- keeping a block across an update (communitylib keep_previous / restore_previous) -----------

/// Keeps block `id` as it is now in `keep` (block.ini: its text; files/: the files its package
/// wrote; logic/: its logic graphs from the library folder `lib_key`), so a failed update or Go
/// back puts exactly this back. False when the game has no such block.
pub fn keep_block(game_dir: &Path, lib_key: &Path, id: &str, keep: &Path) -> Result<bool, String> {
    let text = read_ini(game_dir);
    let (_, blocks) = cp::split_blocks(&text);
    let Some(b) = blocks.iter().find(|b| b.id == id) else { return Ok(false) };
    let _ = std::fs::remove_dir_all(keep);
    let fail = |e: std::io::Error| crate::i18n::Msg::new("tools.weaponShare.cantKeep", "Couldn't keep the weapons you have ({{reason}}).").arg("reason", &e).en();
    std::fs::create_dir_all(keep.join("files")).map_err(fail)?;
    // (the block alone, written the way split_blocks reads it back)
    crate::sys::write_game_text_atomic(&keep.join("block.ini"), &cp::join_blocks("", std::slice::from_ref(b))).map_err(fail)?;
    for rel in &b.wrote {
        let Some(src) = weapons::inside(game_dir, rel).filter(|p| p.is_file()) else { continue };
        let dst = keep.join("files").join(rel);
        if let Some(d) = dst.parent() {
            std::fs::create_dir_all(d).map_err(fail)?;
        }
        std::fs::copy(&src, &dst).map_err(fail)?;
    }
    if lib_key.is_dir() {
        for g in std::fs::read_dir(lib_key).map_err(fail)?.flatten().filter(|e| e.file_name().to_string_lossy().starts_with("lsw_") && e.file_name().to_string_lossy().ends_with(".graph.json")) {
            let _ = std::fs::create_dir_all(keep.join("logic"));
            std::fs::copy(g.path(), keep.join("logic").join(g.file_name())).map_err(fail)?;
        }
    }
    Ok(true)
}

/// Puts block `id` back as `keep` has it, in place of whatever block `id` the game has now (an
/// update's): one swap of weapons.ini (written to a temporary file, then renamed over it, the
/// safety net keeping the old one first), its files where the game has none, its logic graphs
/// back in the library and built again (`st`; none: built with the next install). Without a kept
/// block (there was none before), the current one just goes.
pub fn restore_kept(st: Option<&Shared>, game_dir: &Path, lib_key: &Path, id: &str, keep: &Path) -> Result<(), String> {
    let kept = std::fs::read(keep.join("block.ini")).ok().map(|b| crate::sys::game_text(&b));
    // the update's block (its files and logic) out first
    super::weaponsend::drop_block(game_dir, id)?;
    let Some(kept) = kept else { return Ok(()) };
    let (_, mut old) = cp::split_blocks(&kept);
    old.retain(|b| b.id == id);
    let Some(block) = old.first().cloned() else { return Err(crate::i18n::Msg::new("tools.weaponShare.keptUnreadable", "The weapons kept from before can't be read.").en()) };
    // (only what the block says, at safe paths inside the game: kept files are copied back where missing)
    for rel in block.wrote.iter() {
        let (Some(src), Some(dst)) = (weapons::inside(keep.join("files").as_path(), rel), weapons::inside(game_dir, rel)) else { continue };
        if !src.is_file() || dst.exists() {
            continue;
        }
        if let Some(d) = dst.parent() {
            std::fs::create_dir_all(d).map_err(|e| crate::i18n::Msg::new("tools.classes.share.cantPutBack", "Couldn't put {{path}} back ({{reason}}).").arg("path", rel).arg("reason", &e).en())?;
        }
        std::fs::copy(&src, &dst).map_err(|e| crate::i18n::Msg::new("tools.classes.share.cantPutBack", "Couldn't put {{path}} back ({{reason}}).").arg("path", rel).arg("reason", &e).en())?;
    }
    let (user, mut blocks) = cp::split_blocks(&read_ini(game_dir));
    blocks.retain(|b| b.id != id);
    blocks.push(block.clone());
    super::weaponsend::write_ini(&game_dir.join(FILE_REL), &cp::join_blocks(&user, &blocks), &crate::i18n::Msg::new("tools.weaponShare.history.putBackEarlier", "Put the earlier weapons back").en())?;
    // its logic: back in the library, and built again
    let names: Vec<String> = weapons::parse(&block.body).into_iter().map(|w| w.name).collect();
    if keep.join("logic").is_dir() {
        let _ = std::fs::create_dir_all(lib_key);
        for g in crate::archive::walk(&keep.join("logic")) {
            if let Some(n) = g.file_name() {
                if let Ok(body) = std::fs::read(&g) {
                    let _ = crate::sys::write_atomic(&lib_key.join(n), &body);
                }
            }
        }
        if let Some(st) = st {
            let key = lib_key.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            install_logic(st, &keep.join("logic"), &names, &key)?;
        }
    }
    Ok(())
}

/// Copies the installed shared weapon `shared` into your own weapons as `new_name` (or its
/// name without the namespace, made free), crediting where it came from.
/// A remix's copy with the files its maker's package brought (in `owner`'s folders) moved under
/// models|sound|sprites/remix/<name>/, and the files to copy (where they are → where they go).
fn remix_files(w: &Weapon, owner: &str, name: &str) -> (Weapon, Vec<(String, String)>) {
    let mut places = Places::default();
    let mut files: Vec<(String, String)> = Vec::new();
    let mut take = |rel: &str| -> String {
        if owner.is_empty() || !at_home(rel, owner) {
            return rel.to_string();
        }
        let to = places.place(rel, "remix", name);
        if !files.iter().any(|(_, t)| *t == to) {
            files.push((rel.to_string(), to.clone()));
        }
        to
    };
    let mut out = w.clone();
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
    out.more = super::weaponlayer::rewrite(&w.more, &mut |rel: &str| if weapons::safe_rel(rel) { take(rel) } else { rel.to_string() }, &|n: &str| n.to_string());
    (out, files)
}

pub fn remix(game_dir: &Path, lib: &Path, shared: &str, new_name: Option<&str>) -> Result<String, String> {
    let shared = shared.trim().to_ascii_lowercase();
    let text = read_ini(game_dir);
    let (user, blocks) = cp::split_blocks(&text);
    let (block, w) = blocks.iter().find_map(|b| weapons::parse(&b.body).into_iter().find(|w| w.name == shared).map(|w| (b.id.clone(), w))).ok_or_else(|| crate::i18n::Msg::new("tools.classes.share.notInstalled", "{{name}} isn't installed.").arg("name", &shared).en())?;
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
        return Err(crate::i18n::Msg::new("tools.classes.share.nameTaken", "{{name}} can't be used: pick another name.").arg("name", &name).en());
    }
    let mut copy = w.clone();
    copy.name = name.clone();
    // its files become yours too (models/remix/<name>/...): removing the shared one takes its own
    // files, never your copy's
    let owner = blocks.iter().find(|b| b.id == block).map(|b| b.owner.clone()).unwrap_or_default();
    let (copy, files) = remix_files(&copy, &owner, &name);
    let mut pairs = files;
    super::weaponsend::with_companion_pairs(game_dir, &mut pairs);
    for (from, to) in &pairs {
        let (Some(src), Some(dest)) = (weapons::inside(game_dir, from), weapons::inside(game_dir, to)) else { continue };
        if !src.is_file() {
            continue;
        }
        if std::fs::symlink_metadata(&dest).is_ok() {
            if crate::archive::same_file(&src, &dest) {
                continue;
            }
            return Err(crate::i18n::Msg::new("tools.weaponShare.remixFileThere", "{{path}} is there already: remove it or give the copy another name.").arg("path", to).en());
        }
        let cant_copy = |e: std::io::Error| crate::i18n::Msg::new("tools.classes.share.cantCopy", "Couldn't copy {{path}} ({{reason}}).").arg("path", from).arg("reason", &e).en();
        let body = std::fs::read(&src).map_err(cant_copy)?;
        crate::sys::write_atomic(&dest, &body).map_err(cant_copy)?;
    }
    // (and its HUD entry, under the copy's name, as Save writes one)
    if !copy.is_item() && !copy.is_part() {
        let had = std::fs::read_to_string(game_dir.join("sprites").join(format!("weapon_lsw_{shared}.txt"))).ok();
        let txt = weapons::hud_txt(&copy, had.as_deref());
        let _ = crate::sys::write_game_text_atomic(&game_dir.join("sprites").join(format!("weapon_lsw_{name}.txt")), &txt);
    }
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
                crate::sys::write_atomic(&dest, serde_json::to_string_pretty(&g).unwrap_or_default().as_bytes()).map_err(|e| crate::i18n::Msg::new("tools.weaponShare.cantCopyLogic", "Couldn't copy its logic graph ({{reason}}).").arg("reason", &e).en())?;
            }
        }
    }
    super::weaponsend::write_ini(&game_dir.join(FILE_REL), &new, &crate::i18n::Msg::new("tools.weaponShare.history.remixShared", "Remix a shared weapon").en())?;
    let credit = super::communitylib::parse_key(&block)
        .map(|(model, gb)| {
            let it = super::communitylib::load(lib, model, gb);
            Credit { uid: String::new(), model, gb, name: it.as_ref().map(|i| i.name.clone()).unwrap_or_else(|| shared.clone()), author: it.map(|i| i.author).unwrap_or_default() }
        })
        .unwrap_or_else(|| Credit { name: shared.clone(), ..Default::default() });
    let mut all: BTreeMap<String, Credit> = super::communitylib::credits(lib);
    all.insert(credit_key(&name), credit);
    std::fs::create_dir_all(lib).map_err(|e| e.to_string())?;
    crate::sys::write_atomic(&lib.join("remixes.json"), &serde_json::to_vec_pretty(&all).unwrap_or_default()).map_err(|e| crate::i18n::Msg::new("tools.classes.share.cantNote", "Couldn't note where it came from ({{reason}}).").arg("reason", &e).en())?;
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
            Ok(json!({"ok": true, "name": name, "message": crate::i18n::Msg::new("tools.classes.share.remixed", "Made {{name}}, your own copy of {{from}}. Share it when you've made it yours.").arg("name", &name).arg("from", &r.name).en()}))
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
        assert_eq!(shared_name("gb123456789", "averylongweaponname").len(), weapons::MAX_NAME);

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
        // (with its own copy of the files, and its own HUD entry)
        assert_eq!(own[0].model_v, "models/remix/plasma/v_plasma.mdl");
        assert!(game.join("models/remix/plasma/v_plasma.mdl").is_file());
        assert!(game.join("sprites/weapon_lsw_plasma.txt").is_file());
        uninstall(&game, "mod-9").unwrap();
        assert!(!game.join("models/lsw/gb42/v_plasma.mdl").exists());
        assert!(game.join("models/remix/plasma/v_plasma.mdl").is_file(), "the remix keeps its files");
        let (own, installed) = weapons::split(&read_ini(&game));
        assert_eq!((own.len(), installed.len()), (1, 0));
        // a weapon of yours naming a shared one's files (a remix from before) keeps it installed
        let (names, _) = install_block(&game, &src, "mod-9", "gb42").unwrap();
        assert_eq!(names, vec!["gb42_plasma"]);
        let mut ini = read_ini(&game);
        ini = ini.replacen("[plasma]", "[old]\nmodel_v = models/lsw/gb42/v_plasma.mdl\n[plasma]", 1);
        std::fs::write(game.join(FILE_REL), &ini).unwrap();
        assert!(used_by(&game, "mod-9").iter().any(|u| u == "your weapon old"), "{:?}", used_by(&game, "mod-9"));
        // ids that would climb out of a folder aren't ids
        assert!(!cp::valid_id("..") && !cp::valid_id(".") && !cp::valid_id(".x") && cp::valid_id("mod-9") && cp::valid_id("map.de_x"));
        for d in [src, game, lib] {
            let _ = std::fs::remove_dir_all(d);
        }
    }

    /// R-022: two weapons packed together whose names are cut to the same shared name (the
    /// GameBanana prefix leaves about 12 characters) are refused before anything is packed, by
    /// name; with a short prefix they go. A name cut to a shared one's it uses is refused too.
    #[test]
    fn names_cut_to_the_same_shared_name_are_refused() {
        let game = tmp("clash");
        let graphs = tmp("clash-graphs");
        std::fs::create_dir_all(game.join(FILE_REL).parent().unwrap()).unwrap();
        std::fs::write(game.join(FILE_REL), "[abcdefghijklmn_a]\nname = A\non_secondary = mode to=abcdefghijklmn_b\n[abcdefghijklmn_b]\nname = B\non_secondary = mode to=abcdefghijklmn_a\n").unwrap();
        let used: BTreeSet<String> = ["abcdefghijklmn_a".to_string()].into();
        let e = bundle(&game, &graphs, &used, Some("gb123456789"), true).expect_err("refused");
        assert!(e.contains("abcdefghijklmn_a and abcdefghijklmn_b would both be shared as gb123456789_abcdefghijkl"), "{e}");
        let b = bundle(&game, &graphs, &used, Some("gb1"), true).unwrap();
        assert_eq!(b.weapons.len(), 2);
        let list = with_needs(&read_ini(&game), "abcdefghijklmn_a").unwrap();
        let pairs: Vec<(String, String)> = list.iter().map(|x| (x.name.clone(), pack(x, "gb123456789").0.name)).collect();
        assert!(shared_name_clash(&pairs, &[]).is_some());
        assert!(shared_name_clash(&[("plasma".into(), "gb7_plasma".into())], &["gb7_plasma".into()]).unwrap().contains("the name of the shared one it uses"));
        assert!(shared_name_clash(&[("plasma".into(), "gb7_plasma".into()), ("laser".into(), "gb7_laser".into())], &["gb9_plasma".into()]).is_none());
        for d in [game, graphs] {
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

    /// Writes a package's entries into a folder (what the installer unpacks).
    fn unpack(dir: &Path, entries: &[(String, Vec<u8>)]) {
        for (p, body) in entries {
            let f = dir.join(p);
            std::fs::create_dir_all(f.parent().unwrap()).unwrap();
            std::fs::write(f, body).unwrap();
        }
    }

    #[test]
    fn refs_are_found_and_renamed_as_words() {
        let t = "\"item\" \"lsw:plasma\"\n\"x\" \"xlsw:plasma lsw:Plasma lsw:disc_2 lsw: lsw:a-b\"";
        let r = refs_in_text(t);
        assert_eq!(r.into_iter().collect::<Vec<_>>(), vec!["a", "disc_2", "plasma"]);
        let mut ren = BTreeMap::new();
        ren.insert("plasma".to_string(), "gb5_plasma".to_string());
        assert_eq!(rewrite_refs(t, &ren), "\"item\" \"lsw:gb5_plasma\"\n\"x\" \"xlsw:plasma lsw:gb5_plasma lsw:disc_2 lsw: lsw:a-b\"");
    }

    /// Weapon Studio across the studios (docs/WEAPONS.md §7.10): a weapon with its own model and
    /// sound, used by a Game Mode Studio mode and placed as a map pickup, shared with both, installed
    /// into a clean game where everything resolves; used-by keeps it while the map or mode is there;
    /// a remix keeps the credit; a send to a server carries it.
    #[test]
    fn cross_studio_round_trip() {
        let maker = tmp("x-maker");
        let graphs = tmp("x-graphs");
        // the weapon, with custom files, and a split child it needs
        std::fs::create_dir_all(maker.join(weapons::MODES_DIR)).unwrap();
        std::fs::create_dir_all(maker.join("models/mine")).unwrap();
        std::fs::create_dir_all(maker.join("sound/mine")).unwrap();
        std::fs::write(maker.join("models/mine/v_plasma.mdl"), b"IDST plasma").unwrap();
        std::fs::write(maker.join("sound/mine/zap.wav"), b"RIFF zap").unwrap();
        std::fs::write(maker.join(FILE_REL), "[plasma]\nname = Plasma\nmodel_v = models/mine/v_plasma.mdl\nsnd_fire = mine/zap.wav\nprojectile = plasma\nproj_split = spark\n[spark]\nname = Spark\npart = 1\nprojectile = plasma\n").unwrap();
        // the mode and the map that use it, and a shared weapon from someone else the map also names
        let g = super::super::studio::graph::parse(
            r#"{"schema":"loner-strike/graph","version":4,"mode":{"id":"plasmawar","name":"Plasma war"},"weapons":[{"weapon":"plasma","price":null,"team":null,"give":"buy"}],"nodes":[{"id":"n1","type":"player.give_weapon","pos":{"x":0,"y":0},"params":{"weapon":"lsw:plasma"}}],"edges":[]}"#,
        )
        .unwrap();
        let ents = "{\n\"classname\" \"worldspawn\"\n}\n{\n\"classname\" \"ls_weapon_spawner\"\n\"item\" \"lsw:plasma\"\n}\n{\n\"classname\" \"ls_weapon_spawner\"\n\"item\" \"lsw:gb7_disc\"\n}\n";
        // (someone's shared disc, installed on the maker's computer)
        let disc_src = tmp("x-disc");
        std::fs::create_dir_all(disc_src.join("weapons")).unwrap();
        std::fs::write(disc_src.join(PACK_INI), "[gb7_disc]\nname = Disc\nprojectile = plasma\n").unwrap();
        install_block(&maker, &disc_src, "mod-7", "gb7").unwrap();

        // what each declares: your own packed under your name, the shared one by name
        let mode_used: BTreeSet<String> = weapons_used(&g).into_iter().collect();
        let mb = bundle(&maker, &graphs, &mode_used, Some("gb42"), true).unwrap();
        assert_eq!(mb.from, vec!["plasma", "spark"], "the split child comes along");
        assert_eq!(mb.renames["plasma"], "gb42_plasma");
        assert!(mb.declared.is_empty());
        let map_used = refs_in_text(ents);
        let wb = bundle(&maker, &graphs, &map_used, Some("gb42"), false).unwrap();
        assert_eq!(wb.declared, vec!["gb7_disc"]);
        assert_eq!(wb.item_weapons().iter().map(|w| w.name.as_str()).collect::<Vec<_>>(), vec!["gb42_plasma"], "parts aren't listed");
        assert!(wb.item_weapons()[0].model && wb.item_weapons()[0].sounds == 1);
        // your own weapons need your account; a weapon this game doesn't have stops it
        assert!(bundle(&maker, &graphs, &map_used, None, false).unwrap_err().contains("GameBanana"));
        let mut ghost = map_used.clone();
        ghost.insert("ghost".into());
        assert!(bundle(&maker, &graphs, &ghost, Some("gb42"), false).unwrap_err().contains("ghost"));

        // the packages: the map's entities and the mode's graph renamed to the shared names
        let map_pkg = tmp("x-mappkg");
        let mut entries = wb.entries(&maker, 64 << 20).unwrap();
        entries.push(("maps/plasma_map.bsp".into(), super::super::creaturepack::bsp_with_entities(&bsp(ents), &wb.rewrite(ents)).unwrap()));
        unpack(&map_pkg, &entries);
        let packed_ents = super::super::creaturepack::bsp_entities(&std::fs::read(map_pkg.join("maps/plasma_map.bsp")).unwrap()).unwrap();
        assert!(packed_ents.contains("lsw:gb42_plasma") && packed_ents.contains("lsw:gb7_disc") && !packed_ents.contains("lsw:plasma\""));
        assert!(map_pkg.join("models/lsw/gb42/v_plasma.mdl").is_file() && map_pkg.join("sound/lsw/gb42/zap.wav").is_file());
        assert!(map_pkg.join("sprites/weapon_lsw_gb42_plasma.txt").is_file());
        let mode_pkg = tmp("x-modepkg");
        let mut gv = serde_json::to_value(&g).unwrap();
        rewrite_graph(&mut gv, &mb.renames);
        assert_eq!(gv["weapons"][0]["weapon"], json!("gb42_plasma"));
        assert_eq!(gv["nodes"][0]["params"]["weapon"], json!("lsw:gb42_plasma"));
        unpack(&mode_pkg, &mb.entries(&maker, 64 << 20).unwrap());

        // a clean game: the mode's and the map's weapons go in as their blocks (the same weapon
        // once), the shared disc is what Get fetches (here: its own block)
        let player = tmp("x-player");
        std::fs::create_dir_all(player.join(weapons::MODES_DIR)).unwrap();
        assert!(read_pack(&mode_pkg, "gb9").is_err(), "named for who shared it");
        assert_eq!(install_bundle(&player, &mode_pkg, "mod-100", "gb42").unwrap(), vec!["gb42_plasma", "gb42_spark"]);
        assert!(install_bundle(&player, &map_pkg, "mod-200", "gb42").unwrap().is_empty(), "already there from the mode");
        let deps_left = weapons_missing(&player, &wb.declared);
        assert_eq!(deps_left, vec!["gb7_disc"]);
        install_block(&player, &disc_src, "mod-7", "gb7").unwrap();
        assert!(weapons_missing(&player, &wb.declared).is_empty());
        let have: Vec<String> = weapons::parse(&read_ini(&player)).into_iter().map(|w| w.name).collect();
        for n in ["gb42_plasma", "gb42_spark", "gb7_disc"] {
            assert!(have.contains(&n.to_string()), "{n} resolves");
        }
        let w = weapons::parse(&read_ini(&player)).into_iter().find(|w| w.name == "gb42_plasma").unwrap();
        assert_eq!(w.more["proj_split"], "gb42_spark");
        assert!(player.join(&w.model_v).is_file() && player.join("sound").join(&w.snd_fire).is_file());

        // used-by: the installed map and the mode's offers keep the weapons; a creature's drop too
        std::fs::create_dir_all(player.join("maps")).unwrap();
        std::fs::write(player.join("maps/plasma_map.bsp"), std::fs::read(map_pkg.join("maps/plasma_map.bsp")).unwrap()).unwrap();
        std::fs::write(player.join(weapons::MODES_DIR).join("plasmawar.weapons.ini"), "gb42_plasma 3000 any buy\n").unwrap();
        let u = used_by(&player, "mod-100");
        assert!(u.contains(&"the map plasma_map".to_string()) && u.contains(&"the mode plasmawar".to_string()), "{u:?}");
        assert!(uninstall(&player, "mod-100").is_err());
        // (the mode going with its own block: only the map still counts)
        let except = Except { maps: vec![], mode: "plasmawar".into(), creatures: true };
        assert_eq!(used_by_except(&player, "mod-100", &except), vec!["the map plasma_map"]);
        std::fs::remove_file(player.join("maps/plasma_map.bsp")).unwrap();
        std::fs::write(player.join(super::super::creatures::FILE_REL), "[tank]\nbase = brute\ndrops = lsw:gb7_disc 50\n").unwrap();
        assert_eq!(used_by(&player, "mod-7"), vec!["your creature tank"]);
        assert!(uninstall(&player, "mod-7").unwrap_err().contains("tank"));

        // remix keeps the credit
        let lib = tmp("x-lib");
        let mine = remix(&player, &lib, "gb42_plasma", Some("my_plasma")).unwrap();
        assert_eq!(mine, "my_plasma");
        let credits = super::super::communitylib::credits(&lib);
        assert!(credits.contains_key(&credit_key("my_plasma")));

        // send to a server: the map's weapons as its block, with the files their package wrote
        let server = tmp("x-server");
        let mut used = BTreeSet::new();
        used.insert("gb42_plasma".to_string());
        let v = super::super::weaponsend::carry_used(&player, &server, "map.plasma_map", &used).unwrap();
        assert_eq!(v["types"], json!(["gb42_plasma", "gb42_spark"]));
        assert!(server.join(&w.model_v).is_file());
        assert_eq!(weapons::parse(&read_ini(&server)).len(), 2);
        // the map isn't on the server: its block goes
        assert!(super::super::weaponsend::prune(&server).unwrap());
        assert!(weapons::parse(&read_ini(&server)).is_empty());
        assert!(!server.join(&w.model_v).exists());
        for d in [maker, graphs, disc_src, map_pkg, mode_pkg, player, lib, server] {
            let _ = std::fs::remove_dir_all(d);
        }
    }

    #[test]
    fn only_the_named_member_provides_a_shared_weapon() {
        use super::super::community::{Index, Item};
        let w = |name: &str| ItemWeapon { name: name.into(), model: false, sounds: 0 };
        let real = Item { kind: Kind::Weapon, gb: 10, name: "Disc".into(), owner_id: 7, weapons: vec![w("gb7_disc")], ..Default::default() };
        let fake = Item { kind: Kind::Weapon, gb: 11, name: "Disc (not theirs)".into(), owner_id: 99, weapons: vec![w("gb7_disc")], ..Default::default() };
        assert!(provides(&real, "gb7_disc") && !provides(&fake, "gb7_disc"));
        assert!(!provides(&Item { owner_id: 0, ..real.clone() }, "gb7_disc"), "an unknown owner provides nothing");
        let game = tmp("prov");
        std::fs::create_dir_all(game.join(weapons::MODES_DIR)).unwrap();
        // the impostor listed first: still the real one is picked; only the impostor: none
        let idx = Index { schema: 1, items: vec![fake.clone(), real.clone()], ..Default::default() };
        assert_eq!(deps(&["gb7_disc".into()], &idx, &game)[0].1.as_ref().map(|i| i.gb), Some(10));
        let idx = Index { schema: 1, items: vec![fake], ..Default::default() };
        assert!(deps(&["gb7_disc".into()], &idx, &game)[0].1.is_none());
        let _ = std::fs::remove_dir_all(&game);
    }

    #[test]
    fn weapon_logic_in_any_package_meets_the_mode_capability_gate() {
        use super::super::community::{logic_gate, trust, Item};
        let src = tmp("gate");
        let logic = src.join(BUNDLE_LOGIC);
        std::fs::create_dir_all(&logic).unwrap();
        // no logic: nothing to ask
        assert!(logic_gate(&src.join("none"), &[], &[]).unwrap().is_none());
        std::fs::write(logic.join("lsw_gb7_disc.graph.json"), r#"{"schema":"loner-strike/graph","version":4,"mode":{"id":"lsw_gb7_disc","name":"Disc logic","weapon":"gb7_disc"},"nodes":[{"id":"n1","type":"wpn.on_hit","pos":{"x":0,"y":0},"params":{"name":"gb7_disc"}},{"id":"n2","type":"game.run_command","pos":{"x":300,"y":0},"params":{"command":"sv_gravity 200"}}],"edges":[]}"#).unwrap();
        assert_eq!(logic_caps_in(&logic).unwrap(), vec!["server_commands"]);
        // asked when the player hasn't said yes to it (and said that the listing hid it)
        let ask = logic_gate(&logic, &[], &[]).unwrap().expect("asked");
        assert_eq!(ask["riskCodes"], json!(["server_commands"]));
        assert_eq!((ask["differs"].clone(), ask["logic"].clone()), (json!(true), json!(true)));
        assert!(ask["needsConfirm"].as_str().unwrap().contains("logic"));
        assert!(logic_gate(&logic, &["server_commands".into()], &["server_commands".into()]).unwrap().is_none());
        // a graph that can't be read: nothing gets built
        std::fs::write(logic.join("lsw_gb7_bad.graph.json"), "{not json").unwrap();
        assert!(logic_gate(&logic, &[], &["server_commands".into()]).is_err());
        // the trust question names it for a creature or weapon entry, as for a mode
        for kind in [Kind::Creature, Kind::Weapon, Kind::Map] {
            let it = Item { kind, logic_capabilities: vec!["server_commands".into()], ..Default::default() };
            let t = trust(kind, Some(&it), false);
            assert!(t.allowed && t.confirm.is_some() && t.risk_codes == vec!["server_commands"], "{kind:?}");
            let plain = trust(kind, Some(&Item { kind, ..Default::default() }), false);
            assert!(plain.confirm.is_none());
        }
        // a weapon bringing the creature types it spawns says so first
        let it = Item { kind: Kind::Weapon, creatures: vec![super::super::creaturepack::ItemCreature { name: "gb42.imp".into(), model: false, sounds: 0 }], ..Default::default() };
        let t = trust(Kind::Weapon, Some(&it), false);
        assert!(t.allowed && t.confirm.as_deref().is_some_and(|c| c.contains("gb42.imp")));
        let _ = std::fs::remove_dir_all(&src);
    }

    #[test]
    fn a_failed_update_puts_the_old_weapons_back() {
        // version 1 installed, kept; version 2 goes in (another body, another file); it fails:
        // version 1 is back exactly, with its file, and nothing of version 2 is left
        let game = tmp("upd-game");
        let v1 = tmp("upd-v1");
        let v2 = tmp("upd-v2");
        let keep = tmp("upd-keep");
        let lib = tmp("upd-lib").join("mod-9");
        for (src, dmg, file) in [(&v1, "30", "v_one.mdl"), (&v2, "99", "v_two.mdl")] {
            std::fs::create_dir_all(src.join("weapons")).unwrap();
            std::fs::create_dir_all(src.join("models/lsw/gb42")).unwrap();
            std::fs::write(src.join(format!("models/lsw/gb42/{file}")), file.as_bytes()).unwrap();
            std::fs::write(src.join(PACK_INI), format!("[gb42_plasma]\nname = Plasma\ndamage = {dmg}\nmodel_v = models/lsw/gb42/{file}\n")).unwrap();
        }
        std::fs::create_dir_all(game.join(weapons::MODES_DIR)).unwrap();
        std::fs::write(game.join(FILE_REL), "[mine]\nname = Mine\n").unwrap();
        install_block(&game, &v1, "mod-9", "gb42").unwrap();
        let before = read_ini(&game);
        assert!(keep_block(&game, &lib, "mod-9", &keep).unwrap());
        install_block(&game, &v2, "mod-9", "gb42").unwrap();
        assert!(game.join("models/lsw/gb42/v_two.mdl").is_file() && !game.join("models/lsw/gb42/v_one.mdl").exists());
        restore_kept(None, &game, &lib, "mod-9", &keep).unwrap();
        let after = read_ini(&game);
        let w = weapons::parse(&after).into_iter().find(|w| w.name == "gb42_plasma").unwrap();
        assert_eq!(w.damage, 30.0);
        assert!(game.join("models/lsw/gb42/v_one.mdl").is_file(), "its file is back");
        assert!(!game.join("models/lsw/gb42/v_two.mdl").exists(), "the update's file went");
        assert!(after.starts_with("[mine]\nname = Mine\n"), "your own part untouched: {after}");
        assert_eq!(weapons::split(&after).1.len(), weapons::split(&before).1.len());
        // the block can be taken off again as normal (its wrote line was kept)
        uninstall(&game, "mod-9").unwrap();
        assert!(!game.join("models/lsw/gb42/v_one.mdl").exists());
        // nothing kept (the first version brought no weapons): the update's block just goes
        let empty = tmp("upd-none");
        install_block(&game, &v2, "mod-9", "gb42").unwrap();
        restore_kept(None, &game, &lib, "mod-9", &empty).unwrap();
        assert!(weapons::split(&read_ini(&game)).1.is_empty());
        for d in [game, v1, v2, keep, empty] {
            let _ = std::fs::remove_dir_all(d);
        }
    }

    #[test]
    fn a_weapon_that_spawns_a_creature_brings_it() {
        let hl = tmp("cr-hl");
        let game = hl.join("cstrike");
        std::fs::create_dir_all(game.join(weapons::MODES_DIR)).unwrap();
        std::fs::create_dir_all(hl.join("valve")).unwrap();
        std::fs::write(game.join(FILE_REL), "[summoner]\nname = Summoner\non_secondary = creature type=imp count=1 | knockback force=200\n[caster]\nname = Caster\non_hit = spawn proj=summoner\n").unwrap();
        std::fs::write(game.join(super::super::creatures::FILE_REL), "[imp]\nbase = zombie\nhp = 50\n").unwrap();
        assert_eq!(super::super::weaponlayer::creature_types(&weapons::parse(&read_ini(&game))[0].more), vec!["imp"]);
        // (through the weapons it needs too)
        let mut used = BTreeSet::new();
        used.insert("caster".to_string());
        assert_eq!(creature_types_of(&game, &used), vec!["imp"]);
        // packed: the creature under your name, the weapon pointing at it
        let pack = cp::pack_types(&hl, "cstrike", &creature_types_of(&game, &used), "gb42").unwrap();
        assert_eq!(pack.renames["imp"], "gb42.imp");
        let mut b = bundle(&game, &tmp("cr-graphs"), &used, Some("gb42"), true).unwrap();
        b.rename_creatures(&pack.renames);
        let s = b.weapons.iter().find(|w| w.name == "gb42_summoner").unwrap();
        assert_eq!(s.more["on_secondary"], "creature type=gb42.imp count=1 | knockback force=200");
        // used-by: a weapon spawning a type keeps a creature block that brought it
        assert_eq!(creature_users(&game, &["imp".to_string()], ""), vec!["your weapon summoner"]);
        assert!(creature_users(&game, &["zed".to_string()], "").is_empty());
        // a server: the weapon and the creature type it spawns, as their own blocks; both go with it
        let server = tmp("cr-server");
        std::fs::create_dir_all(server.join(weapons::MODES_DIR)).unwrap();
        let mut one = BTreeSet::new();
        one.insert("summoner".to_string());
        let v = super::super::weaponsend::carry_used(&game, &server, "map.cr_map", &one).unwrap();
        assert_eq!(v["creatures"], json!(["imp"]));
        let cini = std::fs::read_to_string(server.join(super::super::creatures::FILE_REL)).unwrap();
        assert!(cini.contains("weapons.map.cr_map") && cini.contains("[imp]"), "{cini}");
        super::super::weaponsend::drop_block(&server, "map.cr_map").unwrap();
        let cini = std::fs::read_to_string(server.join(super::super::creatures::FILE_REL)).unwrap_or_default();
        assert!(!cini.contains("[imp]"), "{cini}");
        for d in [hl, server] {
            let _ = std::fs::remove_dir_all(d);
        }
    }

    /// C16 share edge case: a weapon sent to a server alone (Weapon Studio's Send) took only the
    /// creatures its behaviors name. One its logic graph spawns (your own weapon's graph, or an
    /// installed weapon's, kept in the library) stayed behind, and the logic spawned nothing there;
    /// a weapon of yours it needs (what it fires) didn't go either. Now both go with it.
    #[test]
    fn a_weapon_sent_alone_brings_what_its_logic_spawns() {
        let hl = tmp("lc-hl");
        let game = hl.join("cstrike");
        std::fs::create_dir_all(game.join(weapons::MODES_DIR)).unwrap();
        std::fs::create_dir_all(hl.join("valve")).unwrap();
        let (graphs, lib) = (tmp("lc-graphs"), tmp("lc-lib"));
        std::fs::write(
            game.join(FILE_REL),
            "[caster]\nname = Caster\non_hit = spawn proj=bolt\n[bolt]\nname = Bolt\n; >>> from mod-5\n; owner: gb7\n; types: gb7_caller\n[gb7_caller]\nname = Caller\n; <<< end mod-5\n",
        )
        .unwrap();
        std::fs::write(game.join(super::super::creatures::FILE_REL), "[imp]\nbase = zombie\nhp = 50\n[gnat]\nbase = zombie\nhp = 20\n").unwrap();
        let graph = |weapon: &str, kind: &str| {
            json!({
                "schema": super::super::studio::graph::SCHEMA, "version": super::super::studio::graph::VERSION,
                "mode": {"id": logic_id(weapon), "name": "Logic", "weapon": weapon},
                "variables": [], "comments": [],
                "nodes": [
                    {"id": "h", "type": "wpn.on_hit", "pos": {"x": 0, "y": 0}, "params": {"name": weapon}},
                    {"id": "c", "type": "creature.spawn", "pos": {"x": 300, "y": 0}, "params": {"kind": kind}}
                ],
                "edges": [
                    {"id": "w1", "from": {"node": "h", "pin": "then"}, "to": {"node": "c", "pin": "exec"}},
                    {"id": "w2", "from": {"node": "h", "pin": "victim"}, "to": {"node": "c", "pin": "at_ent"}}
                ]
            })
            .to_string()
        };
        std::fs::write(graphs.join("lsw_caster.graph.json"), graph("caster", "imp")).unwrap();
        std::fs::create_dir_all(lib.join("mod-5")).unwrap();
        std::fs::write(lib.join("mod-5/lsw_gb7_caller.graph.json"), graph("gb7_caller", "gnat")).unwrap();
        TEST_LOGIC_DIRS.with(|d| *d.borrow_mut() = Some((graphs.clone(), lib.clone())));
        let mut used = BTreeSet::new();
        used.insert("caster".to_string());
        assert_eq!(creature_types_of(&game, &used), vec!["imp"], "your own weapon's logic");
        let server = tmp("lc-server");
        std::fs::create_dir_all(server.join(weapons::MODES_DIR)).unwrap();
        let v = super::super::weaponsend::send(&game, &server, &["caster".to_string()], &[]).unwrap();
        assert_eq!(v["creatures"], json!(["imp"]));
        let wini = std::fs::read_to_string(server.join(FILE_REL)).unwrap();
        assert!(wini.contains("[caster]") && wini.contains("[bolt]"), "what it fires goes with it: {wini}");
        assert!(std::fs::read_to_string(server.join(super::super::creatures::FILE_REL)).unwrap().contains("[imp]"));
        assert_eq!(v["sent"], json!(["caster"]), "(only what was picked is turned on in modes)");
        // an installed weapon's logic: the graph its install kept in the library
        let mut one = BTreeSet::new();
        one.insert("gb7_caller".to_string());
        let v = super::super::weaponsend::carry_used(&game, &server, "map.lc_map", &one).unwrap();
        assert_eq!(v["creatures"], json!(["gnat"]));
        assert!(std::fs::read_to_string(server.join(super::super::creatures::FILE_REL)).unwrap().contains("[gnat]"));
        TEST_LOGIC_DIRS.with(|d| *d.borrow_mut() = None);
        for d in [hl, server, graphs, lib] {
            let _ = std::fs::remove_dir_all(d);
        }
    }

    #[test]
    fn a_prefab_carries_the_weapons_it_places() {
        use std::io::Read;
        let game = tmp("pf-game");
        std::fs::create_dir_all(game.join(weapons::MODES_DIR)).unwrap();
        std::fs::create_dir_all(game.join("models/mine")).unwrap();
        std::fs::write(game.join("models/mine/w_plasma.mdl"), b"IDST").unwrap();
        std::fs::write(game.join(FILE_REL), "[plasma]\nname = Plasma\nmodel_w = models/mine/w_plasma.mdl\n").unwrap();
        // the editor's package: a prefab .map with a spawner of it
        let zip_path = tmp("pf-out").join("p.zip");
        {
            let mut z = zip::ZipWriter::new(std::fs::File::create(&zip_path).unwrap());
            z.start_file("prefabs/arena.map", zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(b"{\n\"classname\" \"ls_weapon_spawner\"\n\"item\" \"lsw:plasma\"\n\"origin\" \"0 0 0\"\n}\n").unwrap();
            z.finish().unwrap();
        }
        let text = cp::maps_text_in_zip(&zip_path).unwrap();
        let used = refs_in_text(&text);
        let b = bundle(&game, &tmp("pf-graphs"), &used, Some("gb42"), true).unwrap();
        cp::repack_zip_with(&zip_path, &cp::Pack::default(), b.entries(&game, 1 << 20).unwrap(), &|t: &str| b.rewrite(t), 1 << 20).unwrap();
        let mut z = zip::ZipArchive::new(std::fs::File::open(&zip_path).unwrap()).unwrap();
        let mut map = String::new();
        z.by_name("prefabs/arena.map").unwrap().read_to_string(&mut map).unwrap();
        assert!(map.contains("lsw:gb42_plasma"), "{map}");
        assert!(z.by_name(BUNDLE_INI).is_ok() && z.by_name("models/lsw/gb42/w_plasma.mdl").is_ok());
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

    #[test]
    fn a_package_only_brings_files_in_its_makers_folders() {
        for ok in ["models/lsw/gb7/v.mdl", "sound/lsw/gb7/a.wav", "sprites/lsc/gb7/s.spr", "models/player/gb7_guy/gb7_guy.mdl", "sprites/weapon_lsw_gb7_x.txt", "MODELS/LSW/GB7/v.mdl"] {
            assert!(at_home(ok, "gb7"), "{ok}");
        }
        for bad in ["models/v_ak47.mdl", "models/lsw/gb77/v.mdl", "models/lsw/v.mdl", "models/gb7/v.mdl", "models/player/gb77_guy/gb77_guy.mdl", "sprites/weapon_lsw_gb77_x.txt", "sound/weapons/ak47-1.wav"] {
            assert!(!at_home(bad, "gb7"), "{bad}");
        }
        assert!(!at_home("models/lsw//v.mdl", ""));
        for file in ["models/v_ak47.mdl", "models/lsw/gb9/v.mdl", "models/anything.mdl"] {
            let (src, game) = (tmp("home-src"), tmp("home-game"));
            for f in [file.to_string(), PACK_INI.to_string()] {
                std::fs::create_dir_all(src.join(&f).parent().unwrap()).unwrap();
            }
            std::fs::write(src.join(file), b"IDST").unwrap();
            std::fs::write(src.join(PACK_INI), format!("[gb7_x]\nname = X\nmodel_v = {file}\n")).unwrap();
            let e = install_block(&game, &src, "mod-1", "gb7").unwrap_err();
            assert!(e.contains("own folder"), "{e}");
            assert!(!game.join(file).exists() && !game.join(FILE_REL).exists());
            // named, not brought (the game's own file): fine
            std::fs::remove_file(src.join(file)).unwrap();
            install_block(&game, &src, "mod-1", "gb7").unwrap();
            for d in [src, game] {
                let _ = std::fs::remove_dir_all(d);
            }
        }
    }

    #[test]
    fn shared_things_that_use_other_shared_things_install() {
        let (src, game) = (tmp("dep-src"), tmp("dep-game"));
        std::fs::create_dir_all(src.join("weapons")).unwrap();
        // its own shared creature, another maker's weapon to switch to, another maker's creature
        std::fs::write(src.join(PACK_INI), "[gb7_x]\nname = X\non_secondary = mode to=gb9_y\non_hit = creature type=gb7.imp count=1 | creature type=gb9.wolf count=1\n").unwrap();
        assert_eq!(install_block(&game, &src, "mod-1", "gb7").unwrap().0, vec!["gb7_x"]);
        // a weapon that's neither shared nor brought, or should be its own, still isn't there
        for ini in ["[gb7_x]\nname = X\non_secondary = mode to=y\n", "[gb7_x]\nname = X\non_secondary = mode to=gb7_y\n", "[gb7_x]\nname = X\non_hit = creature type=../x\n", "[gb7_x]\nname = X\non_hit = creature type=gb7.a.b\n"] {
            std::fs::write(src.join(PACK_INI), ini).unwrap();
            assert!(read_pack(&src, "gb7").is_err(), "{ini}");
        }
        for d in [src, game] {
            let _ = std::fs::remove_dir_all(d);
        }
    }

    #[test]
    fn logic_another_item_brought_isnt_in_the_way() {
        let graph = |id: &str, weapon: &str| super::super::studio::graph::parse(&format!(r#"{{"schema":"loner-strike/graph","version":4,"mode":{{"id":"{id}","name":"L","weapon":"{weapon}"}},"nodes":[],"edges":[]}}"#)).unwrap();
        let g = graph("lsw_gb7_x", "gb7_x");
        let x = vec!["gb7_x".to_string()];
        assert_ne!(wants_logic(&g, &x, &[]), Ok(false), "its own is built (or refused for its own problems)");
        assert_eq!(wants_logic(&g, &[], &x), Ok(false), "the other item's logic stays");
        assert!(wants_logic(&g, &[], &[]).is_err() && wants_logic(&graph("other", "gb7_x"), &x, &x).is_err());

        // before anything is written: a graph for a weapon that isn't in the package, or a plugin
        // that's another weapon's
        let (src, game) = (tmp("pre-src"), tmp("pre-game"));
        let cfg = game.join("addons/amxmodx/configs");
        std::fs::create_dir_all(cfg.join("gamemodes")).unwrap();
        std::fs::create_dir_all(src.join("weapons")).unwrap();
        let logic = src.join(BUNDLE_LOGIC);
        std::fs::create_dir_all(&logic).unwrap();
        std::fs::write(src.join(PACK_INI), "[gb7_x]\nname = X\n").unwrap();
        let put = |id: &str, weapon: &str| std::fs::write(logic.join("l.graph.json"), format!(r#"{{"schema":"loner-strike/graph","version":4,"mode":{{"id":"{id}","name":"L","weapon":"{weapon}"}},"nodes":[],"edges":[]}}"#)).unwrap();
        put("lsw_gb9_y", "gb9_y");
        assert!(precheck(&game, &src, &logic, "mod-1", "gb7").is_err());
        std::fs::write(game.join(FILE_REL), "; >>> from mod-9\n; owner: gb9\n; types: gb9_y\n[gb9_y]\nname = Y\n; <<< end mod-9\n").unwrap();
        assert!(precheck(&game, &src, &logic, "mod-1", "gb7").is_err(), "another's weapon, not in this package");
        put("lsw_gb7_x", "gb7_x");
        std::fs::write(cfg.join(super::super::studio::WEAPON_LOGIC_INI), "studio_lsw_gb7_x.amxx ; weapon other uid u\n").unwrap();
        assert!(precheck(&game, &src, &logic, "mod-1", "gb7").is_err());
        assert!(precheck(&game, &src, &logic, "mod-1", "gb8").is_err(), "another maker's names");
        assert!(weapons::split(&read_ini(&game)).1.len() == 1, "nothing written");
        for d in [src, game] {
            let _ = std::fs::remove_dir_all(d);
        }
    }

    #[test]
    fn files_of_one_name_are_both_kept() {
        let mut w = weapons::defaults("x");
        w.model_v = "models/a/gun.mdl".into();
        w.model_p = "models/b/gun.mdl".into();
        w.model_w = "models/A/gun.mdl".into();
        w.snd_fire = "a/zap.wav b/zap.wav a/zap.wav".into();
        let (p, files) = pack(&w, "gb7");
        assert_eq!((p.model_v.as_str(), p.model_p.as_str(), p.model_w.as_str()), ("models/lsw/gb7/gun.mdl", "models/lsw/gb7/gun_2.mdl", "models/lsw/gb7/gun.mdl"));
        assert_eq!(p.snd_fire, "lsw/gb7/zap.wav lsw/gb7/zap_2.wav lsw/gb7/zap.wav");
        assert_eq!(files.iter().find(|(_, t)| t == "sound/lsw/gb7/zap_2.wav").unwrap().0, "sound/b/zap.wav");
        assert_eq!(files.len(), 4);
        // across a package's weapons and their logic, and never a name that's taken already
        let mut at = Places::default();
        let places: Vec<String> = ["sprites/a/z.spr", "sprites/b/z.spr", "sprites/c/z_2.spr", "sprites/d/z.spr", "sprites/b/z.spr"].iter().map(|r| at.place(r, "lsw", "gb7")).collect();
        assert_eq!(places, ["sprites/lsw/gb7/z.spr", "sprites/lsw/gb7/z_2.spr", "sprites/lsw/gb7/z_2_2.spr", "sprites/lsw/gb7/z_3.spr", "sprites/lsw/gb7/z_2.spr"]);
        assert_eq!(at.place("sprites/a/z.spr", "lsc", "gb7"), "sprites/lsc/gb7/z.spr", "a class's own");
        assert!(places.iter().all(|p| weapons::safe_rel(p) && at_home(p, "gb7")));
    }

    /// C16 share edge case: two packages by one maker, each with its own file of one name in the
    /// maker's folder (fire.wav for two weapons; a model changed between two publishes). The first
    /// one in stayed and the second used it ("kept"), and an update's file never applied while
    /// another package had the old one. Now each different one gets a name of its own, the
    /// package's texts (weapons.ini, the HUD .txt) follow, the same file is shared, and removing
    /// takes only what nothing else uses.
    #[test]
    fn a_makers_files_of_one_name_in_two_packages_each_come() {
        let game = tmp("fit-game");
        let put = |dir: &Path, rel: &str, body: &str| {
            std::fs::create_dir_all(dir.join(rel).parent().unwrap()).unwrap();
            std::fs::write(dir.join(rel), body).unwrap();
        };
        let pkg = |tag: &str, name: &str, fire: &str, model: &str, hud: &str| -> PathBuf {
            let src = tmp(tag);
            let mut w = weapons::defaults(name);
            w.model_v = "models/lsw/gb7/v_x.mdl".into();
            w.snd_fire = "lsw/gb7/fire.wav".into();
            w.hud = "sprites/lsw/gb7/hud.spr".into();
            put(&src, PACK_INI, &weapons::write("", &[w.clone()]));
            put(&src, "models/lsw/gb7/v_x.mdl", model);
            put(&src, "models/lsw/gb7/v_xT.mdl", &format!("{model}T"));
            put(&src, "sound/lsw/gb7/fire.wav", fire);
            put(&src, "sprites/lsw/gb7/hud.spr", hud);
            put(&src, &format!("sprites/weapon_lsw_{name}.txt"), &weapons::hud_txt(&w, None));
            src
        };
        let read = |rel: &str| std::fs::read_to_string(game.join(rel)).unwrap_or_default();
        let installed = |name: &str| weapons::split(&read_ini(&game)).1.into_iter().find(|(w, _)| w.name == name).unwrap().0;
        let a = pkg("fit-a", "gb7_a", "A", "MODEL", "HUD A");
        install_block(&game, &a, "mod-1", "gb7").unwrap();
        // another weapon: its own fire.wav and HUD sheet, the same model
        let b = pkg("fit-b", "gb7_b", "B", "MODEL", "HUD B");
        let (names, kept) = install_block(&game, &b, "mod-2", "gb7").unwrap();
        assert_eq!((names, kept), (vec!["gb7_b".to_string()], vec![]));
        assert_eq!((read("sound/lsw/gb7/fire.wav"), read("sound/lsw/gb7/fire_2.wav")), ("A".into(), "B".into()));
        assert_eq!((read("sprites/lsw/gb7/hud.spr"), read("sprites/lsw/gb7/hud_2.spr")), ("HUD A".into(), "HUD B".into()));
        assert!(!game.join("models/lsw/gb7/v_x_2.mdl").exists(), "the same model is shared");
        let wb = installed("gb7_b");
        assert_eq!((wb.snd_fire.as_str(), wb.hud.as_str(), wb.model_v.as_str()), ("lsw/gb7/fire_2.wav", "sprites/lsw/gb7/hud_2.spr", "models/lsw/gb7/v_x.mdl"));
        let txt = read("sprites/weapon_lsw_gb7_b.txt");
        assert!(txt.contains(" lsw/gb7/hud_2\t") && !txt.contains(" lsw/gb7/hud\t"), "{txt}");
        assert!(read("sprites/weapon_lsw_gb7_a.txt").contains(" lsw/gb7/hud\t"));
        // a third: b's fire.wav (shared with it) and a changed model (with its textures file)
        let c = pkg("fit-c", "gb7_c", "B", "MODEL 2", "HUD A");
        install_block(&game, &c, "mod-3", "gb7").unwrap();
        let wc = installed("gb7_c");
        assert_eq!((wc.snd_fire.as_str(), wc.model_v.as_str(), wc.hud.as_str()), ("lsw/gb7/fire_2.wav", "models/lsw/gb7/v_x_2.mdl", "sprites/lsw/gb7/hud.spr"));
        assert_eq!((read("models/lsw/gb7/v_x_2.mdl"), read("models/lsw/gb7/v_x_2T.mdl")), ("MODEL 2".into(), "MODEL 2T".into()));
        assert_eq!((read("models/lsw/gb7/v_x.mdl"), read("models/lsw/gb7/v_xT.mdl")), ("MODEL".into(), "MODELT".into()));
        // an update of the first: its new fire.wav applies (no other package has that one)
        let a2 = pkg("fit-a2", "gb7_a", "A2", "MODEL", "HUD A");
        install_block(&game, &a2, "mod-1", "gb7").unwrap();
        assert_eq!(read("sound/lsw/gb7/fire.wav"), "A2");
        assert_eq!(installed("gb7_a").snd_fire, "lsw/gb7/fire.wav");
        // removing takes what only it used
        uninstall(&game, "mod-2").unwrap();
        assert!(!game.join("sprites/lsw/gb7/hud_2.spr").exists());
        assert_eq!(read("sound/lsw/gb7/fire_2.wav"), "B", "the third still uses it");
        uninstall(&game, "mod-3").unwrap();
        assert!(!game.join("sound/lsw/gb7/fire_2.wav").exists() && !game.join("models/lsw/gb7/v_x_2.mdl").exists() && !game.join("models/lsw/gb7/v_x_2T.mdl").exists());
        assert_eq!((read("sound/lsw/gb7/fire.wav"), read("models/lsw/gb7/v_x.mdl"), read("sprites/lsw/gb7/hud.spr")), ("A2".into(), "MODEL".into(), "HUD A".into()));
        for d in [game, a, b, c, a2] {
            let _ = std::fs::remove_dir_all(d);
        }
    }

    #[test]
    fn what_a_weapons_logic_uses_comes_and_goes_with_it() {
        let (src, game) = (tmp("lf-src"), tmp("lf-game"));
        let put = |rel: &str, body: &str| {
            std::fs::create_dir_all(src.join(rel).parent().unwrap()).unwrap();
            std::fs::write(src.join(rel), body).unwrap();
        };
        let graph = |sprite: &str, sound: &str| format!(r#"{{"schema":"loner-strike/graph","version":4,"mode":{{"id":"lsw_gb7_x","name":"L","weapon":"gb7_x"}},"nodes":[{{"id":"a","type":"fx.sprite_at","pos":{{"x":0,"y":0}},"params":{{"sprite":"{sprite}"}}}},{{"id":"b","type":"snd.play_2d","pos":{{"x":0,"y":0}},"params":{{"sound":"{sound}"}}}}],"edges":[]}}"#);
        put(PACK_INI, "[gb7_x]\nname = X\n");
        for (place, f) in [("logic", "a"), (BUNDLE_LOGIC, "b")] {
            let (spr, snd) = (format!("sprites/lsw/gb7/{f}.spr"), format!("lsw/gb7/{f}.wav"));
            put(&format!("{place}/l.graph.json"), &graph(&spr, &snd));
            put(&spr, f);
            put(&format!("sound/{snd}"), f);
            install_block(&game, &src, "mod-1", "gb7").unwrap();
            assert!(game.join(&spr).is_file() && game.join("sound").join(&snd).is_file(), "{place}");
            super::super::weaponsend::drop_block(&game, "mod-1").unwrap();
            assert!(!game.join(&spr).exists() && !game.join("sound").join(&snd).exists(), "{place}");
            std::fs::remove_dir_all(src.join(place)).unwrap();
        }
        // not its maker's folder, or not a file a weapon may bring
        put("logic/l.graph.json", &graph("sprites/lsw/gb9/a.spr", "lsw/gb7/a.wav"));
        put("sprites/lsw/gb9/a.spr", "x");
        assert!(install_block(&game, &src, "mod-1", "gb7").unwrap_err().contains("own folder"));
        for bad in ["../../x.spr", "addons/x.amxx", "sprites/lsw/gb7/a b.spr", "C:/x.spr"] {
            put("logic/l.graph.json", &graph(bad, "lsw/gb7/a.wav"));
            assert!(!package_logic_files(&src, &["gb7_x".into()]).iter().any(|f| f == bad), "{bad}");
        }
        // another weapon's graph brings nothing
        assert!(package_logic_files(&src, &["gb7_y".into()]).is_empty());
        for d in [src, game] {
            let _ = std::fs::remove_dir_all(d);
        }
    }
}
