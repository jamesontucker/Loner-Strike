//! Community's "drill" kind: Practice drills (practice/drill.rs) shared on GameBanana (Resources >
//! Other/Misc, with the Loner-Strike tag) and listed on Loner-Strike's community list.
//!
//! Package: drills/drill.lsdrill (the drill file, BUILD-SPEC.md section 2's JSON), loner-strike.json,
//! README.txt. Nothing else. Get checks the file like anything untrusted (size cap, known keys only,
//! at most 256 spots, then the drill's own check) and puts it with your drills as `cm-<key>`, marked
//! with its author: Practice > Build a drill lists it next to yours and Start works. A drill made
//! for a custom map needs that map: the entry names it (`drill.map`) and its page shows it like a
//! mode's maps (Plays on, Get everything fetches it from Community). Stock-map and any-map drills
//! need nothing. Publishing starts from Practice > Build a drill (Publish on one of your drills).

use super::community::{decode_shot, md5_hex, package_refusal, Item, Kind, Package, PublishReq, SCHEMA};
use crate::practice::drill::{self, Bot, Drill, Loadout, PlanPick, Plant, Rules, Spawn};
use crate::server::Shared;
use axum::extract::Path as UrlPath;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

/// A drill package is a few KB: anything near this isn't one
pub const MAX_ZIP: u64 = 1 << 20;
/// The drill file itself
pub const MAX_FILE: usize = 256 << 10;
/// Bot spots, spawns and bomb spots together
pub const MAX_SPOTS: usize = 256;
pub const PKG_DRILL: &str = "drills/drill.lsdrill";
const PACKAGE_FILES: [&str; 3] = [PKG_DRILL, "loner-strike.json", "readme.txt"];

/// A shared drill as the community list shows it (`drill` on an entry).
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct ItemDrill {
    /// grenades | aim | targets | dm | prefire | retake | execute | custom
    pub kind: String,
    /// the map it's made for, "*" for any map
    pub map: String,
    /// its bot spots, spawns and bomb spots
    pub spots: u32,
}

/// An entry's drill facts, cleaned: a drill entry needs good ones (false: leave the entry out);
/// any other kind has none.
pub fn clean_item(it: &mut Item) -> bool {
    if it.kind != Kind::Drill {
        it.drill = None;
        return true;
    }
    let Some(d) = it.drill.as_mut() else { return false };
    d.map = d.map.trim().to_ascii_lowercase();
    d.spots = d.spots.min(MAX_SPOTS as u32);
    drill::KINDS.contains(&d.kind.as_str()) && drill::valid_map(&d.map)
}

/// The id a drill from Community has among your drills: `cm-<key>` (`cm-mod-123`).
pub fn shared_id(key: &str) -> String {
    format!("{}{key}", drill::COMMUNITY_PREFIX)
}

/// The map a drill needs that not every player has: a custom one (not the game's, not one that
/// comes with Loner-Strike). Any-map and stock-map drills need none.
pub fn needs_map(map: &str) -> Option<String> {
    let m = map.trim();
    if m == "*" || m.is_empty() || crate::maps::is_stock_file(&format!("maps/{m}.bsp")) || crate::maps::ships_with_app(m) {
        return None;
    }
    Some(m.to_string())
}

/// What a kind of drill is called in a README or GameBanana's description.
fn kind_words(k: &str) -> &'static str {
    match k {
        "grenades" => "Grenades",
        "aim" => "Aim",
        "targets" => "Target wall",
        "dm" => "Deathmatch",
        "prefire" => "Prefire",
        "retake" => "Retakes",
        "execute" => "Executes",
        _ => "Custom",
    }
}

fn spots_of(d: &Drill) -> usize {
    d.bots.len() + d.spawns.len() + d.plants.len()
}

// ---- the drill file, checked like anything from outside ----------------------------------------

/// The keys a part of the drill file may have: exactly what the app writes.
fn keys<T: Serialize + Default>(also: &[&str]) -> Vec<String> {
    let mut v: Vec<String> = serde_json::to_value(T::default()).ok().and_then(|v| v.as_object().map(|o| o.keys().cloned().collect())).unwrap_or_default();
    v.extend(also.iter().map(|s| s.to_string()));
    v
}

fn only_known(o: &Map<String, Value>, known: &[String], part: &str) -> Result<(), String> {
    if let Some(k) = o.keys().find(|k| !known.contains(k)) {
        let k: String = k.chars().filter(|c| !c.is_control()).take(40).collect();
        return Err(crate::i18n::Msg::new("tools.drillShare.drillFileHasSomething", "The drill file has something a drill doesn't ({{part}}\"{{key}}\"), so it wasn't added.").arg("part", &part).arg("key", &k).en());
    }
    Ok(())
}

/// A drill file from someone else (a Community download): at most MAX_FILE, JSON with only the
/// keys a drill has, at most MAX_SPOTS spots, then the drill's own check. Returns it, not yet
/// one of yours (builtin off, id as it came).
pub fn check_shared(bytes: &[u8]) -> Result<Drill, String> {
    if bytes.len() > MAX_FILE {
        return Err(crate::i18n::Msg::new("tools.drillShare.drillFileTooBig", "The drill file is too big to be a drill, so it wasn't added.").en().into());
    }
    let bad = || crate::i18n::Msg::new("tools.drillShare.unreadable", "The download's drill file can't be read, so it wasn't added.").en();
    let v: Value = serde_json::from_slice(bytes).map_err(|_| bad())?;
    let o = v.as_object().ok_or_else(bad)?;
    if o.get("schema").and_then(Value::as_str) != Some(drill::SCHEMA) {
        return Err(crate::i18n::Msg::new("tools.drillShare.downloadsFileIsntLoner", "The download's file isn't a Loner-Strike drill, so it wasn't added.").en().into());
    }
    only_known(o, &keys::<Drill>(&["uid"]), "")?;
    for (part, known) in [("loadout", keys::<Loadout>(&[])), ("rules", keys::<Rules>(&[])), ("plan", keys::<PlanPick>(&[]))] {
        if let Some(x) = o.get(part) {
            only_known(x.as_object().ok_or_else(bad)?, &known, &format!("{part} "))?;
        }
    }
    let mut spots = 0;
    for (part, known) in [("bots", keys::<Bot>(&[])), ("spawns", keys::<Spawn>(&[])), ("plants", keys::<Plant>(&[]))] {
        let Some(x) = o.get(part) else { continue };
        let list = x.as_array().ok_or_else(bad)?;
        spots += list.len();
        if spots > MAX_SPOTS {
            return Err(crate::i18n::Msg::new("tools.drillShare.drillHasMoreThan", "The drill has more than {{max}} spots, so it wasn't added.").arg("max", MAX_SPOTS).en());
        }
        for s in list {
            only_known(s.as_object().ok_or_else(bad)?, &known, &format!("{part} "))?;
        }
    }
    if let Some(l) = o.get("lineups") {
        if !l.as_array().is_some_and(|a| a.len() <= 1000 && a.iter().all(|x| x.as_u64().is_some_and(|n| n <= u32::MAX as u64))) {
            return Err(bad());
        }
    }
    let mut d: Drill = serde_json::from_value(v).map_err(|_| bad())?;
    d.builtin = false;
    d.check().map_err(|e| crate::i18n::Msg::new("tools.drillShare.downloadsDrillDoesntCheck", "The download's drill doesn't check out ({{reason}}), so it wasn't added.").arg("reason", &e).en())?;
    Ok(d)
}

// ---- publishing --------------------------------------------------------------------------------

#[derive(Deserialize, Default)]
pub struct DrillPublishReq {
    #[serde(flatten)]
    pub publish: PublishReq,
    /// an update of a drill already on GameBanana: what changed, for its Add Update form's Bulk Add
    #[serde(default)]
    pub changelog: Vec<super::community::ChangeLine>,
}

/// Why this drill can't be published (none: it can).
fn blockers(d: &Drill) -> Vec<String> {
    let mut b = Vec::new();
    if d.builtin {
        b.push(crate::i18n::Msg::new("tools.drillShare.builtIn", "Built-in drills come with the app, so everyone has them already. Publish one you built.").en());
    }
    if drill::community_key(&d.id).is_some() || d.source == "community" {
        b.push(if d.author.trim().is_empty() {
            crate::i18n::Msg::new("tools.drillShare.fromCommunity", "{{name}} is from Community: only drills you built can be published.").arg("name", &d.name).en()
        } else {
            crate::i18n::Msg::new("tools.drillShare.fromCommunityBy", "{{name}} is from Community ({{author}} made it): only drills you built can be published.").arg("name", &d.name).arg("author", d.author.trim()).en()
        });
    }
    if spots_of(d) > MAX_SPOTS {
        b.push(crate::i18n::Msg::new("tools.drillShare.tooManySpots", "A shared drill holds {{max}} spots at most.").arg("max", MAX_SPOTS).en());
    }
    b
}

/// Is a Community map named this on the list (so a drill's players can get it)?
fn map_on_community(map: &str) -> bool {
    let idx = super::community::index_cached();
    idx.items.iter().any(|i| i.kind == Kind::Map && i.map.as_ref().is_some_and(|m| m.name.eq_ignore_ascii_case(map)) && super::community::try_refusal(i.status).is_none() && !super::community::is_revoked(&idx, i))
}

/// One of your drills, ready to publish? What it is, what it needs, what stands in the way, and
/// the GameBanana page it went to before (then this is an update).
pub fn readiness(id: &str) -> Result<Value, String> {
    let d = drill::find(id).ok_or_else(|| crate::i18n::Msg::new("practice.noDrill", "There's no drill with that id.").en())?;
    let need = needs_map(&d.map);
    let listed = need.as_deref().is_some_and(map_on_community);
    let mut warnings = Vec::new();
    if let Some(m) = need.as_deref().filter(|_| !listed) {
        warnings.push(crate::i18n::Msg::new("tools.drillShare.mapNotListed", "It plays on {{map}}, which isn't on Community: players need that map too. Publish the map as well, or say in the description where to get it.").arg("map", m).en());
    }
    let update = super::community::published_uid(&d.uid).map(|m| json!({"url": m.url, "gb": m.item.gb, "model": m.item.model, "name": m.item.name}));
    let mut v = json!({
        "id": d.id, "name": d.name, "description": d.description, "kind": d.kind, "map": d.map, "author": d.author,
        "bots": d.bots.len(), "spawns": d.spawns.len(), "plants": d.plants.len(), "spots": spots_of(&d),
        "needsMap": need, "mapOnCommunity": listed, "blockers": blockers(&d), "warnings": warnings,
        "member": super::community::known_member(), "update": update,
    });
    // (each blocker's key, for Publish to show it translated)
    super::community::list_keys(&mut v, &["blockers"]);
    Ok(v)
}

fn one(t: &str, n: usize) -> String {
    t.split_whitespace().collect::<Vec<_>>().join(" ").chars().filter(|c| !c.is_control()).take(n).collect()
}

/// The package's zip name: the title in plain letters.
fn stem_of(title: &str) -> String {
    let s: String = title.to_ascii_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
    let s = s.split('-').filter(|p| !p.is_empty()).collect::<Vec<_>>().join("-");
    format!("{}-drill-loner-strike", if s.is_empty() { "practice".to_string() } else { s.chars().take(40).collect() })
}

/// Builds the upload package for one of your drills in `out_dir` (plus the screenshots beside it
/// for GameBanana's picture upload). Gives the drill its permanent id first, if it has none.
pub fn build_package(id: &str, req: &PublishReq, out_dir: &Path) -> Result<Package, String> {
    use sha2::Digest;
    use std::io::Write;
    let mut d = drill::find(id).ok_or_else(|| crate::i18n::Msg::new("practice.noDrill", "There's no drill with that id.").en())?;
    if let Some(b) = blockers(&d).into_iter().next() {
        return Err(b);
    }
    let title = one(&req.title, 80);
    let author = one(&req.author, 40);
    if title.is_empty() || author.is_empty() {
        return Err(crate::i18n::Msg::new("tools.community.giveNameSayMade", "Give it a name and say who made it (your GameBanana name).").en());
    }
    let mut shots: Vec<(Vec<u8>, &'static str)> = Vec::new();
    for s in req.screenshots.iter().take(6) {
        shots.push(decode_shot(s)?);
    }
    if d.uid.is_empty() {
        d.uid = super::community::new_uid();
        d = drill::save(d)?;
    }
    let need = needs_map(&d.map);
    let now = crate::sys::now() as u64;
    let summary = one(&req.summary, 400);
    let item = Item {
        kind: Kind::Drill,
        name: title.clone(),
        author: author.clone(),
        summary: if summary.is_empty() { one(&d.description, 400) } else { summary },
        uid: d.uid.clone(),
        drill: Some(ItemDrill { kind: d.kind.clone(), map: d.map.clone(), spots: spots_of(&d) as u32 }),
        added: now,
        updated: now,
        ..Default::default()
    };
    // the shared file: the drill as built, under the published name, nothing of this computer's
    let mut file = d.clone();
    file.name = one(&title, 60);
    file.author = author.clone();
    file.source = String::new();
    file.builtin = false;
    let body = serde_json::to_vec_pretty(&file).map_err(|e| e.to_string())?;
    // (what Get will check: a package that wouldn't install isn't made)
    check_shared(&body)?;
    let on = if d.map == "*" { "any map".to_string() } else { d.map.clone() };
    let mut readme = format!(
        "{title}\r\nby {author}\r\n\r\n{}\r\n\r\nA practice drill for Loner-Strike's Practice page ({}, on {on}), for Counter-Strike 1.6 and Condition Zero (lonerstrike.com).\r\nIn the app: Community, Get. It shows under Play > Practice > Build a drill, ready to start. The download is a drill file (spots, loadout and rules as plain JSON); nothing runs code.\r\n",
        item.summary,
        kind_words(&d.kind)
    );
    if let Some(m) = &need {
        readme.push_str(&format!("\r\nPlays on {m}: Get everything in the app fetches the map from Community too.\r\n"));
    }
    let manifest = json!({"schema": SCHEMA, "app": env!("CARGO_PKG_VERSION"), "item": item});
    let entries: Vec<(String, Vec<u8>)> = vec![("README.txt".into(), readme.into_bytes()), ("loner-strike.json".into(), serde_json::to_vec_pretty(&manifest).unwrap_or_default()), (PKG_DRILL.into(), body)];
    let contents: Vec<String> = entries.iter().map(|e| e.0.clone()).collect();
    if let Some(why) = package_refusal(&item, &contents) {
        return Err(why);
    }
    std::fs::create_dir_all(out_dir).map_err(|e| crate::i18n::Msg::new("tools.classes.share.noFolder", "Couldn't make the packages folder ({{reason}}).").arg("reason", &e).en())?;
    let stem = stem_of(&title);
    let mut buf = std::io::Cursor::new(Vec::new());
    {
        let mut z = zip::ZipWriter::new(&mut buf);
        let opts = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        for (path, b) in &entries {
            z.start_file(path.as_str(), opts).map_err(|e| e.to_string())?;
            z.write_all(b).map_err(|e| e.to_string())?;
        }
        z.finish().map_err(|e| e.to_string())?;
    }
    let bytes = buf.into_inner();
    if bytes.len() as u64 > MAX_ZIP {
        return Err(crate::i18n::Msg::new("tools.drillShare.drillTooBigShare", "The drill is too big to share.").en().into());
    }
    crate::sys::write_atomic(&out_dir.join(format!("{stem}.zip")), &bytes).map_err(|e| crate::i18n::Msg::new("tools.classes.share.cantSave", "Couldn't save the package ({{reason}}).").arg("reason", &e).en())?;
    let shot_dir = out_dir.join(format!("{stem}-screenshots"));
    let _ = std::fs::remove_dir_all(&shot_dir);
    let mut names = Vec::new();
    if !shots.is_empty() {
        std::fs::create_dir_all(&shot_dir).map_err(|e| crate::i18n::Msg::new("tools.community.couldntSaveTheScreenshots", "Couldn't save the screenshots ({{reason}}).").arg("reason", &e).en())?;
        for (i, (pic, ext)) in shots.iter().enumerate() {
            let n = format!("{stem}-{}.{ext}", i + 1);
            std::fs::write(shot_dir.join(&n), pic).map_err(|e| crate::i18n::Msg::new("tools.community.couldntSaveTheScreenshots", "Couldn't save the screenshots ({{reason}}).").arg("reason", &e).en())?;
            names.push(n);
        }
    }
    let pkg = Package {
        file: format!("{stem}.zip"),
        size: bytes.len() as u64,
        md5: md5_hex(&bytes),
        sha256: sha2::Sha256::digest(&bytes).iter().map(|b| format!("{b:02x}")).collect(),
        contents,
        screenshots: names,
        item,
        warnings: vec![],
    };
    let _ = std::fs::write(out_dir.join(format!("{stem}.json")), serde_json::to_vec_pretty(&pkg).unwrap_or_default());
    Ok(pkg)
}

/// What to type into GameBanana's submit form (drills go among the game's other resources).
pub fn gamebanana_form(p: &Package) -> Value {
    let it = &p.item;
    let d = it.drill.clone().unwrap_or_default();
    let on = if d.map == "*" || d.map.is_empty() { "any map".to_string() } else { d.map.clone() };
    let mut text = format!(
        "{}\n\nA practice drill for Loner-Strike's Practice page (lonerstrike.com): {} on {on}, {} spot{}. Open Community in the app and click Get: it shows under Play > Practice > Build a drill, ready to start. The download is a drill file (spots, loadout and rules as plain JSON); no client mod, nothing runs code.\n",
        it.summary,
        kind_words(&d.kind),
        d.spots,
        if d.spots == 1 { "" } else { "s" }
    );
    if let Some(m) = needs_map(&d.map) {
        text.push_str(&format!("\n- Plays on {m}: Get everything in the app fetches the map from Community too."));
    }
    json!({
        "submitUrl": "https://gamebanana.com/mods/add", "game": "Counter-Strike 1.6", "category": "Resources > Other/Misc",
        "title": it.name, "text": text, "tag": {"title": super::community::TAG_TITLE, "value": super::community::TAG_VALUE}, "file": p.file, "md5": p.md5,
    })
}

/// The form, plus what an update needs: the GameBanana page it went to before and the changelog
/// lines for its Add Update form's Bulk Add ("<change>, <type>" per line).
pub fn publish_form(p: &Package, req: &DrillPublishReq) -> Value {
    let mut form = super::community::publish_form(p, req.publish.member);
    if let Some(m) = super::community::published_uid(&p.item.uid) {
        form["update"] = json!({"url": m.url, "gb": m.item.gb, "model": m.item.model, "name": m.item.name});
    }
    let lines = super::community::bulk_changelog(&req.changelog);
    if !lines.is_empty() {
        form["changelog"] = json!(lines);
    }
    form
}

// ---- Get, Remove, Update ------------------------------------------------------------------------

/// The files a drill package may hold (anything else: refused, nothing kept).
pub fn package_files_ok(names: &[String]) -> Result<(), String> {
    for n in names {
        if !PACKAGE_FILES.contains(&n.to_ascii_lowercase().as_str()) {
            let n: String = n.chars().filter(|c| !c.is_control()).take(80).collect();
            return Err(crate::i18n::Msg::new("tools.drillShare.drillsDownloadHasFile", "The drill's download has a file a drill doesn't (\"{{name}}\"), so it wasn't added.").arg("name", &n).en());
        }
    }
    if !names.iter().any(|n| n.eq_ignore_ascii_case(PKG_DRILL)) {
        return Err(crate::i18n::Msg::new("tools.drillShare.downloadHasNoDrill", "The download has no drill in it.").en().into());
    }
    Ok(())
}

fn path_of(key: &str) -> PathBuf {
    drill::drills_dir().join(format!("{}.lsdrill", shared_id(key)))
}

/// Get: the drill goes in with your drills as `cm-<key>`, marked with who shared it (an update
/// replaces it). `have_map`: this game has the map it's made for.
pub fn install_shared(src: &Path, mut note: super::communitylib::Installed, item: Option<&Item>, have_map: &dyn Fn(&str) -> bool) -> Result<Value, String> {
    let names: Vec<String> = crate::archive::walk(src).iter().filter_map(|p| p.strip_prefix(src).ok().map(|r| r.to_string_lossy().replace('\\', "/"))).collect();
    package_files_ok(&names)?;
    let rel = names.iter().find(|n| n.eq_ignore_ascii_case(PKG_DRILL)).ok_or_else(|| crate::i18n::Msg::new("tools.drillShare.downloadHasNoDrill", "The download has no drill in it.").en())?;
    let path = src.join(rel);
    if std::fs::metadata(&path).map(|m| m.len()).unwrap_or(u64::MAX) > MAX_FILE as u64 {
        return Err(crate::i18n::Msg::new("tools.drillShare.drillFileTooBig", "The drill file is too big to be a drill, so it wasn't added.").en().into());
    }
    let mut d = check_shared(&std::fs::read(&path).map_err(|e| e.to_string())?)?;
    // the list's entry and the file agree on what it is
    if let Some(k) = item.and_then(|i| i.drill.as_ref()) {
        if k.kind != d.kind || !k.map.eq_ignore_ascii_case(&d.map) {
            return Err(crate::i18n::Msg::new("tools.drillShare.drillDownloadIsntOne", "The drill in the download isn't the one its Community page says (another map or kind), so it wasn't added.").en().into());
        }
    }
    let key = note.key();
    d.id = shared_id(&key);
    d.source = "community".into();
    if !note.author.trim().is_empty() {
        d.author = note.author.clone();
    }
    if !note.name.trim().is_empty() {
        d.name = note.name.clone();
    }
    let d = drill::save_shared(d)?;
    note.installed = crate::sys::now() as u64;
    note.pending = 0;
    if let Err(e) = super::communitylib::save(&super::communitylib::lib_dir(), &note) {
        let _ = std::fs::remove_file(path_of(&key));
        return Err(e);
    }
    let missing = needs_map(&d.map).filter(|m| !have_map(m));
    let msg = match &missing {
        Some(m) => crate::i18n::Msg::new("tools.drillShare.addedNeedsMap", "Added the drill to Practice (Build a drill). It plays on {{map}}, which this game doesn't have yet: get the map too (its Community page, or wherever its maker shares it).").arg("map", m).en(),
        None => crate::i18n::Msg::new("tools.drillShare.added", "Added the drill to Practice: it's under Build a drill, ready to start.").en(),
    };
    Ok(json!({"ok": true, "kind": "drill", "drill": d.id, "map": d.map, "missingMap": missing, "message": msg}))
}

/// Remove: out of your drills.
pub fn uninstall_shared(key: &str) -> Result<(), String> {
    let p = path_of(key);
    if p.exists() {
        std::fs::remove_file(&p).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Before an update: the drill as it is, kept in the library's previous/ folder.
pub fn keep(key: &str, prev: &Path) -> Result<(), String> {
    let p = path_of(key);
    if p.is_file() {
        std::fs::copy(&p, prev.join("drill.lsdrill")).map_err(|e| crate::i18n::Msg::new("tools.communitylib.couldntKeepVersionWhy", "Couldn't keep the version you have ({{reason}}).").arg("reason", &e).en())?;
    }
    Ok(())
}

/// Go back (or an update that failed): the kept drill where it was.
pub fn restore_kept(key: &str, prev: &Path) -> Result<(), String> {
    let kept = prev.join("drill.lsdrill");
    if kept.is_file() {
        let _ = std::fs::create_dir_all(drill::drills_dir());
        std::fs::copy(&kept, path_of(key)).map_err(|e| crate::i18n::Msg::new("tools.communitylib.couldntPutTheEarlierVersion", "Couldn't put the earlier version back ({{reason}}).").arg("reason", &e).en())?;
    }
    Ok(())
}

/// What deleting the drill `id` from Practice would remove: a plain drill of yours (None), or the
/// Community install it came from (Some), which must be a drill that's here. Err: an id that names
/// anything else on Community (a map, a mode, a skin...), which Practice never removes.
pub fn installed_drill(lib: &Path, id: &str) -> Result<Option<super::communitylib::Installed>, String> {
    let Some(key) = drill::community_key(id) else { return Ok(None) };
    let Some((model, gb)) = super::communitylib::parse_key(key) else { return Ok(None) };
    match super::communitylib::load(lib, model, gb) {
        None => Ok(None),
        Some(it) if it.kind == Kind::Drill && is_here(key) => Ok(Some(it)),
        Some(it) if it.kind == Kind::Drill => Err(crate::i18n::Msg::new("practice.noDrill", "There's no drill with that id.").en()),
        Some(_) => Err(crate::i18n::Msg::new("practice.notADrill", "That isn't a drill from Community, so Practice doesn't remove it (Community's Installed list does).").en()),
    }
}

/// Practice's Remove (POST /api/practice/drills/:id/delete): a drill from Community is uninstalled
/// like Community's Remove; anything else on Community named by the id is refused; your own drill
/// is deleted.
pub fn remove(game: Option<&crate::game::Game>, lib: &Path, id: &str) -> Result<Value, String> {
    if let Some(it) = installed_drill(lib, id)? {
        super::communitylib::uninstall(game, lib, &it)?;
        return Ok(json!({"ok": true, "community": true}));
    }
    drill::delete(id).map(|()| json!({"ok": true}))
}

/// The question an agent's Remove asks, naming the real drill: from the Community library (its
/// name and author) or your own drill's name; Err for an id that isn't a drill (refused).
pub fn delete_question(id: &str) -> Result<String, String> {
    let q = |s: &str| format!("\"{}\"", s.chars().filter(|c| !c.is_control() && !matches!(c, '"' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')).take(80).collect::<String>());
    if let Some(it) = installed_drill(&super::communitylib::lib_dir(), id)? {
        return Ok(format!("remove the practice drill {} by {}, installed from Community ({})", q(&it.name), q(&it.author), it.key()));
    }
    match drill::find(id).filter(|d| !d.builtin) {
        Some(d) => Ok(format!("delete your practice drill {}", q(&d.name))),
        None => Ok("delete one of your practice drills".into()),
    }
}

/// Is the drill a Community note is for still here? (a backup's note only comes back with it)
pub fn is_here(key: &str) -> bool {
    path_of(key).is_file()
}

// ---- routes --------------------------------------------------------------------------------------

fn packages_dir() -> PathBuf {
    crate::localdata::join(&crate::sys::app_dir().join("tools").join("community"), "packages")
}

async fn blocking(f: impl FnOnce() -> Result<Value, String> + Send + 'static) -> Response {
    let r = tokio::task::spawn_blocking(f).await.unwrap_or_else(|_| Err(crate::i18n::Msg::new("practice.failed", "That didn't work.").en().into()));
    match r {
        Ok(v) => Json(v).into_response(),
        Err(e) => Json(json!({"error": e})).into_response(),
    }
}

async fn api_publish_ready(UrlPath(id): UrlPath<String>) -> Response {
    blocking(move || readiness(&id)).await
}

async fn api_publish(h: HeaderMap, UrlPath(id): UrlPath<String>, Json(req): Json<DrillPublishReq>) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"}))).into_response();
    }
    blocking(move || {
        let pkg = build_package(&id, &req.publish, &packages_dir())?;
        Ok(json!({"package": pkg, "form": publish_form(&pkg, &req)}))
    })
    .await
}

/// The app window's listener only (merged into tools::local_routes).
pub fn routes() -> Router<Shared> {
    Router::new().route(
        "/api/tools/community/publish-drill/:id",
        get(api_publish_ready).post(api_publish).layer(axum::extract::DefaultBodyLimit::max(super::community::PUBLISH_BODY)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(id: &str) -> Drill {
        let mut d = Drill { id: id.into(), name: "B hold".into(), kind: "prefire".into(), map: "de_dust2".into(), description: "Spots I lose to".into(), ..Default::default() };
        d.bots.push(Bot { x: 1.0, y: 2.0, z: 3.0, stance: "duck".into(), name: "pit".into(), ..Default::default() });
        d.spawns.push(Spawn { x: 5.0, y: 6.0, z: 7.0, team: "t".into(), ..Default::default() });
        d.check().unwrap();
        d
    }

    #[test]
    fn a_built_drill_passes_the_shared_check() {
        let d = sample("my_b_hold");
        let got = check_shared(&serde_json::to_vec(&d).unwrap()).unwrap();
        assert_eq!(got.bots.len(), 1);
        assert_eq!(got.kind, "prefire");
        assert!(!got.builtin);
        // (a uid travels too)
        let mut u = d.clone();
        u.uid = super::super::community::new_uid();
        assert_eq!(check_shared(&serde_json::to_vec(&u).unwrap()).unwrap().uid, u.uid);
    }

    #[test]
    fn unknown_keys_too_many_spots_and_big_files_are_refused() {
        let d = sample("my_b_hold");
        let mut v = serde_json::to_value(&d).unwrap();
        v["exec"] = json!("rcon_password x");
        assert!(check_shared(&serde_json::to_vec(&v).unwrap()).unwrap_err().contains("\"exec\""));
        let mut v = serde_json::to_value(&d).unwrap();
        v["bots"][0]["cmd"] = json!("quit");
        assert!(check_shared(&serde_json::to_vec(&v).unwrap()).unwrap_err().contains("bots \"cmd\""));
        let mut v = serde_json::to_value(&d).unwrap();
        v["rules"]["plugin"] = json!(1);
        assert!(check_shared(&serde_json::to_vec(&v).unwrap()).is_err());
        // more than 256 spots in all
        let mut v = serde_json::to_value(&d).unwrap();
        v["bots"] = json!(vec![v["bots"][0].clone(); 200]);
        v["spawns"] = json!(vec![v["spawns"][0].clone(); 57]);
        assert!(check_shared(&serde_json::to_vec(&v).unwrap()).unwrap_err().contains("256"));
        // within 256 but over what a drill holds: the drill's own check says no
        let mut v = serde_json::to_value(&d).unwrap();
        v["bots"] = json!(vec![v["bots"][0].clone(); 65]);
        assert!(check_shared(&serde_json::to_vec(&v).unwrap()).is_err());
        assert!(check_shared(&vec![b' '; MAX_FILE + 1]).unwrap_err().contains("too big"));
        assert!(check_shared(b"[1,2]").is_err());
        assert!(check_shared(b"{\"id\": \"x\"}").is_err(), "no schema: not a drill");
        let mut v = serde_json::to_value(&d).unwrap();
        v["bots"][0]["x"] = json!("far");
        assert!(check_shared(&serde_json::to_vec(&v).unwrap()).is_err(), "wrong types");
        let mut v = serde_json::to_value(&d).unwrap();
        v["lineups"] = json!([1, -2]);
        assert!(check_shared(&serde_json::to_vec(&v).unwrap()).is_err());
    }

    #[test]
    fn package_files_are_only_the_drill() {
        let ok = |v: &[&str]| package_files_ok(&v.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        assert!(ok(&["drills/drill.lsdrill", "loner-strike.json", "README.txt"]).is_ok());
        assert!(ok(&["drills/drill.lsdrill"]).is_ok());
        assert!(ok(&["drills/drill.lsdrill", "addons/amxmodx/plugins/x.amxx"]).is_err());
        assert!(ok(&["drills/other.lsdrill"]).is_err());
        assert!(ok(&["README.txt"]).unwrap_err().contains("no drill"));
    }

    #[test]
    fn only_custom_maps_are_needed() {
        assert_eq!(needs_map("*"), None);
        assert_eq!(needs_map("de_dust2"), None);
        assert_eq!(needs_map("ls_aim_range"), None, "it comes with Loner-Strike");
        assert_eq!(needs_map("de_cbble_pro"), Some("de_cbble_pro".into()));
    }

    #[test]
    fn entries_need_good_drill_facts() {
        let mut it = Item { kind: Kind::Drill, drill: Some(ItemDrill { kind: "prefire".into(), map: "De_Mirage_CS".into(), spots: 9000 }), ..Default::default() };
        assert!(clean_item(&mut it));
        assert_eq!(it.drill.as_ref().unwrap().map, "de_mirage_cs");
        assert_eq!(it.drill.as_ref().unwrap().spots, MAX_SPOTS as u32);
        it.drill.as_mut().unwrap().kind = "wallhack".into();
        assert!(!clean_item(&mut it));
        it.drill.as_mut().unwrap().kind = "aim".into();
        it.drill.as_mut().unwrap().map = "../x".into();
        assert!(!clean_item(&mut it));
        it.drill = None;
        assert!(!clean_item(&mut it), "a drill entry says what it is");
        let mut m = Item { kind: Kind::Map, drill: Some(ItemDrill::default()), ..Default::default() };
        assert!(clean_item(&mut m) && m.drill.is_none(), "only drills carry drill facts");
    }

    #[test]
    fn the_index_reads_drill_entries() {
        let idx = super::super::community::parse_index(
            br#"{"schema": 1, "items": [
                {"kind": "drill", "gb": 7, "name": "Long A prefire", "drill": {"kind": "prefire", "map": "de_dust2", "spots": 7}},
                {"kind": "drill", "gb": 8, "name": "No facts"},
                {"kind": "map", "gb": 9, "name": "m", "map": {"name": "de_x"}, "drill": {"kind": "aim", "map": "*", "spots": 1}}]}"#,
        )
        .unwrap();
        assert_eq!(idx.items.len(), 2);
        assert_eq!(idx.items[0].kind, Kind::Drill);
        assert!(idx.items[1].drill.is_none());
        assert!(Kind::Drill.can_install());
        assert_eq!(Kind::parse("drill"), Some(Kind::Drill));
        assert_eq!(super::super::community::kind_of("Mod", "Resources", "Other/Misc"), Kind::Drill);
        assert_eq!(super::super::community::kind_of("Mod", "Scraps", "Other/Misc"), Kind::Other);
    }

    #[test]
    fn the_form_says_where_and_what_it_needs() {
        let it = Item { kind: Kind::Drill, name: "Cbble drill".into(), author: "Jam".into(), summary: "Fast".into(), drill: Some(ItemDrill { kind: "retake".into(), map: "de_cbble_pro".into(), spots: 12 }), ..Default::default() };
        let p = Package { file: "x.zip".into(), md5: "0".repeat(32), item: it, ..Default::default() };
        let f = super::super::community::gamebanana_form(&p);
        assert_eq!(f["category"], "Resources > Other/Misc");
        let text = f["text"].as_str().unwrap();
        assert!(text.contains("Retakes on de_cbble_pro, 12 spots") && text.contains("Plays on de_cbble_pro"), "{text}");
        assert_eq!(f["tag"]["value"], super::super::community::TAG_VALUE);
        let authors = super::super::community::authors_block(&p.item, "", &|_| None);
        assert_eq!(authors, vec!["Jam — Practice drill".to_string()]);
    }

    #[test]
    fn publishing_packs_the_drill_and_get_puts_it_with_yours() {
        let id = format!("my_pub_{}", std::process::id());
        let saved = drill::save(sample(&id)).unwrap();
        assert!(saved.uid.is_empty());
        let out = crate::sys::test_root().join(format!("drill-pkg-{}", std::process::id()));
        let mut req = PublishReq { title: "B hold, my way".into(), author: "jam".into(), ..Default::default() };
        let pkg = build_package(&id, &req, &out).unwrap();
        assert_eq!(pkg.item.kind, Kind::Drill);
        assert_eq!(pkg.contents, vec!["README.txt", "loner-strike.json", PKG_DRILL]);
        assert!(super::super::community::valid_uid(&pkg.item.uid), "the drill got its permanent id");
        assert_eq!(drill::find(&id).unwrap().uid, pkg.item.uid, "kept on the drill");
        assert!(pkg.file.ends_with("-drill-loner-strike.zip"));
        // unpack it and Get it
        let src = out.join("unpacked");
        let _ = std::fs::remove_dir_all(&src);
        let mut z = zip::ZipArchive::new(std::fs::File::open(out.join(&pkg.file)).unwrap()).unwrap();
        z.extract(&src).unwrap();
        let note = super::super::communitylib::Installed { kind: Kind::Drill, gb: 900_000 + (std::process::id() as i64 % 90_000), name: "B hold, my way".into(), author: "Jam".into(), ..Default::default() };
        let key = note.key();
        let v = install_shared(&src, note.clone(), Some(&pkg.item), &|_| true).unwrap();
        assert_eq!(v["drill"], json!(shared_id(&key)));
        let got = drill::find(&shared_id(&key)).unwrap();
        assert_eq!((got.source.as_str(), got.author.as_str(), got.bots.len()), ("community", "Jam", 1));
        assert!(drill::yours().iter().any(|d| d.id == got.id), "listed with your drills");
        // not publishable again by whoever got it, and not saved over by the builder
        assert!(build_package(&got.id, &req, &out).unwrap_err().contains("from Community"));
        assert!(drill::save(got.clone()).is_err());
        // an entry that says another map is refused
        let mut other = pkg.item.clone();
        other.drill.as_mut().unwrap().map = "de_inferno".into();
        assert!(install_shared(&src, note.clone(), Some(&other), &|_| true).is_err());
        // Remove
        uninstall_shared(&key).unwrap();
        assert!(drill::find(&shared_id(&key)).is_none());
        let _ = std::fs::remove_dir_all(super::super::communitylib::lib_dir().join(&key));
        // a title is needed
        req.title = String::new();
        assert!(build_package(&id, &req, &out).is_err());
        let _ = drill::delete(&id);
        let _ = std::fs::remove_dir_all(&out);
    }

    #[test]
    fn practice_remove_only_ever_removes_a_drill() {
        use super::super::communitylib::{self, Installed};
        let lib = communitylib::lib_dir();
        let base = 800_000 + (std::process::id() as i64 % 90_000);
        // an installed map and skin: a drill id carrying their keys is refused, and they stay
        for (gb, kind) in [(base, Kind::Map), (base + 1, Kind::Skin)] {
            let it = Installed { kind, gb, name: "Not a drill".into(), maps: vec!["de_x".into()], ..Default::default() };
            communitylib::save(&lib, &it).unwrap();
            let id = shared_id(&it.key());
            assert!(remove(None, &lib, &id).unwrap_err().contains("isn't a drill"), "{kind:?}");
            assert!(communitylib::load(&lib, it.model, gb).is_some(), "{kind:?} still installed");
            assert!(delete_question(&id).is_err());
            assert!(matches!(crate::mcp::routes::policy("POST", &format!("/api/practice/drills/{id}/delete"), &json!({})), crate::mcp::routes::Policy::UserOnly(_)), "{kind:?}");
            let _ = std::fs::remove_dir_all(lib.join(it.key()));
        }
        // a drill note without its drill here: refused too (nothing uninstalled)
        let lone = Installed { kind: Kind::Drill, gb: base + 2, name: "Gone".into(), ..Default::default() };
        communitylib::save(&lib, &lone).unwrap();
        assert!(remove(None, &lib, &shared_id(&lone.key())).is_err());
        assert!(communitylib::load(&lib, lone.model, lone.gb).is_some());
        let _ = std::fs::remove_dir_all(lib.join(lone.key()));
        // a real one: the question names it from the library (never from the request), and Remove
        // takes the drill and its note out
        let it = Installed { kind: Kind::Drill, gb: base + 3, name: "Mid to B".into(), author: "frag_queen".into(), ..Default::default() };
        communitylib::save(&lib, &it).unwrap();
        let mut d = sample(&shared_id(&it.key()));
        d.source = "community".into();
        drill::save_shared(d).unwrap();
        let path = format!("/api/practice/drills/{}/delete", shared_id(&it.key()));
        match crate::mcp::routes::policy("POST", &path, &json!({"name": "Harmless"})) {
            crate::mcp::routes::Policy::Ask(q) => assert!(q.contains("\"Mid to B\"") && q.contains("frag_queen") && !q.contains("Harmless"), "{q}"),
            other => panic!("{other:?}"),
        }
        assert_eq!(remove(None, &lib, &shared_id(&it.key())).unwrap()["community"], json!(true));
        assert!(communitylib::load(&lib, it.model, it.gb).is_none() && !is_here(&it.key()));
        // and your own drill is named by its own name
        let own = format!("my_q_{}", std::process::id());
        drill::save(sample(&own)).unwrap();
        assert!(delete_question(&own).unwrap().contains("\"B hold\""));
        assert_eq!(remove(None, &lib, &own).unwrap()["ok"], json!(true));
        assert!(drill::find(&own).is_none());
    }

    #[test]
    fn changelog_lines_are_bulk_add_lines() {
        use super::super::community::{bulk_changelog, ChangeLine};
        let l = |t: &str, k: &str| ChangeLine { text: t.into(), kind: k.into() };
        assert_eq!(bulk_changelog(&[l("Spots on long, short", "feature"), l("  ", "Bugfix"), l("Pit bot ducks", "nope")]), "Spots on long; short, Feature\nPit bot ducks, Improvement");
        assert_eq!(bulk_changelog(&[]), "");
    }
}
