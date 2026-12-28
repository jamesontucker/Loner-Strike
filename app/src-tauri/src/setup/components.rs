//! Catalog components: game modes and add-ons made by the community.
//!
//! A component (catalog/components.json, catalog/parts/*.json) can have:
//!   vendor   folder (under the app's resources) mirroring the game folder: the mod's
//!            sources with Loner-Strike's bot patches, its configs and language files
//!   compile  plugins to build: {"src": path under scripting/, "out": name, "include": dir or null}
//!   fetch    resources from the original project, each file checked by sha256:
//!            {"archive": url, "strip": "prefix/inside/archive/", "files": {"rel/path": sha256}}
//!            {"url": url, "to": "rel/path", "sha256": "..."}
//!            a file's value can also be {"from": "path/in/archive", "sha256": "..."}
//!            each with "mirror": {"url", "sha256", "size"}, its backup copy on Loner-Strike's
//!            download server (dl.lonerstrike.com/mods/<id>/, fetch::Backup): the original
//!            first, the copy when the original can't send that file
//!   patches  unified diffs applied to fetched files (mods whose code has no license)
//!   maps     maps from GameBanana: {"mod": id, "file": id, "maps": [names]}
//!   dirs     empty folders the mod expects
//! Models, sounds and maps that already exist are never replaced.

use super::record::{inside, Record};
use super::{core, fetch, foundation::tree, patch, Ctx, TempDir};
use serde_json::Value;
use std::path::Path;
use std::time::Duration;

/// components.json plus one file per packaged mod in catalog/parts/ (those replace
/// the entry with the same id, in its place).
pub fn load_catalog(res: &Path) -> Result<Vec<Value>, String> {
    let main = res.join("catalog").join("components.json");
    let text = std::fs::read_to_string(&main).map_err(|e| crate::i18n::Msg::new("setup.components.lonerStrikesCatalogIsMissing", "Loner-Strike's catalog is missing ({{reason}}).").arg("reason", &e).en())?;
    let v: Value = serde_json::from_str(&text).map_err(|e| crate::i18n::Msg::new("setup.components.lonerStrikesCatalogIsDamaged", "Loner-Strike's catalog is damaged ({{reason}}).").arg("reason", &e).en())?;
    let mut comps: Vec<Value> = v["components"].as_array().cloned().unwrap_or_default();
    let parts = res.join("catalog").join("parts");
    let mut names: Vec<String> = std::fs::read_dir(&parts)
        .map(|rd| rd.flatten().map(|e| e.file_name().to_string_lossy().to_string()).filter(|n| n.ends_with(".json")).collect())
        .unwrap_or_default();
    names.sort();
    for name in names {
        let t = std::fs::read_to_string(parts.join(&name)).map_err(|e| crate::i18n::Msg::new("setup.components.couldntReadTheCatalog", "Couldn't read the catalog ({{name}}: {{reason}}).").arg("name", &name).arg("reason", &e).en())?;
        let part: Value = serde_json::from_str(&t).map_err(|e| crate::i18n::Msg::new("setup.components.lonerStrikesCatalogDamaged", "Loner-Strike's catalog is damaged ({{name}}: {{reason}}).").arg("name", &name).arg("reason", &e).en())?;
        match comps.iter().position(|c| c["id"] == part["id"]) {
            Some(i) => comps[i] = part,
            None => comps.push(part),
        }
    }
    Ok(comps)
}

/// The entry in components.json itself (parts don't repeat its notes, e.g. bot_patched).
pub fn base_entry(res: &Path, id: &str) -> Option<Value> {
    let text = std::fs::read_to_string(res.join("catalog").join("components.json")).ok()?;
    let v: Value = serde_json::from_str(&text).ok()?;
    v["components"].as_array()?.iter().find(|c| c["id"] == id).cloned()
}

pub fn strs(v: &Value) -> Vec<String> {
    v.as_array().into_iter().flatten().filter_map(|s| s.as_str().map(String::from)).collect()
}

pub fn installable(c: &Value) -> bool {
    matches!(c["kind"].as_str(), Some("mode") | Some("addon")) && c["installable"].as_bool() == Some(true)
}

/// Games a component works in (both when it doesn't say).
pub fn games_of(c: &Value) -> Vec<String> {
    match c.get("games") {
        Some(g) if g.is_array() => strs(g),
        _ => super::GAMES.iter().map(|(g, _)| g.to_string()).collect(),
    }
}

/// `before`: the component was installed already (an update or a repair).
fn copy_vendor(rec: &mut Record, ctx: &Ctx, vendor: &str, before: bool) -> Result<(), String> {
    let root = inside(ctx.res, vendor).ok_or_else(|| crate::i18n::Msg::new("setup.components.catalogNamesFolderOutside", "The catalog names a folder outside Loner-Strike's files.").en())?;
    if !root.is_dir() {
        return Err(crate::i18n::Msg::new("setup.components.lonerStrikesFilesAreIncomplete", "Loner-Strike's files are incomplete ({{vendor}} is missing). Reinstalling the app should fix it.").arg("vendor", &vendor).en());
    }
    copy_tree_in(rec, &root, before)
}

fn copy_tree_in(rec: &mut Record, root: &Path, before: bool) -> Result<(), String> {
    for (full, rel) in tree(root) {
        // a round-end track the player turned off, moved or removed on the Sounds page stays
        // that way (2.0.0 put the stock tracks back on at every update)
        if crate::sounds::left_out_by_player(&rec.game, &rel, before && rec.ours(&rel)) {
            continue;
        }
        rec.copy(&full, &rel)?;
    }
    Ok(())
}

/// Copies one fetched file, unless the player already has a file there.
#[cfg(test)]
fn place_resource(rec: &mut Record, src: &Path, rel: &str, sha: Option<&str>) -> Result<bool, String> {
    place_resource_as(rec, src, rel, sha, false)
}

/// `patched`: our bot fixes go onto this file, so it's always the downloaded original
/// (the player's own copy is backed up, not patched: it may be another version)
fn place_resource_as(rec: &mut Record, src: &Path, rel: &str, sha: Option<&str>, patched: bool) -> Result<bool, String> {
    if let Some(s) = sha {
        if !fetch::sha256(src).map(|h| h.eq_ignore_ascii_case(s)).unwrap_or(false) {
            return Err(format!("{rel} changed upstream (its checksum differs), so setup stopped to keep your game safe."));
        }
    }
    if !patched && rec.exists(rel) && !rec.ours(rel) {
        return Ok(false);
    }
    rec.copy(src, rel)?;
    Ok(true)
}

pub(crate) fn fetch_all(rec: &mut Record, ctx: &Ctx, comp: &Value, tmp: &TempDir) -> Result<(), String> {
    let name = comp["name"].as_str().unwrap_or("this mode");
    // the files our patches change
    let patched: std::collections::HashSet<String> = strs(&comp["patches"])
        .iter()
        .filter_map(|p| inside(ctx.res, p))
        .filter_map(|p| crate::sys::read_latin1(&p).ok())
        .filter_map(|t| patch::parse(&t).ok())
        .flat_map(|files| files.into_iter().map(|(rel, _)| rel.to_lowercase()))
        .collect();
    let items = comp["fetch"].as_array().cloned().unwrap_or_default();
    // (an original's host that failed once in this install isn't waited on again: its other
    // files come from their backup copies)
    let mut down = std::collections::HashSet::new();
    for (i, item) in items.iter().enumerate() {
        ctx.progress.fraction(0.6 * i as f64 / items.len().max(1) as f64);
        let what = if items.len() > 1 { format!("files for {name} ({} of {})", i + 1, items.len()) } else { format!("files for {name}") };
        let backup = fetch::Backup::of(item);
        if let Some(url) = item["archive"].as_str() {
            let strip = item["strip"].as_str().unwrap_or("");
            let dest = tmp.0.join(i.to_string());
            // every file it takes from the archive there, with its sha256 (all of them checked
            // before any goes in: an archive that isn't the one tested is the backup copy's turn)
            let take = |file: &Path| -> Result<Vec<(String, std::path::PathBuf)>, String> {
                ctx.progress.detail(&format!("Unpacking {what}"));
                let _ = std::fs::remove_dir_all(&dest);
                let where_ = fetch::unpack(file, &dest)?;
                let mut out = Vec::new();
                for (rel, spec) in item["files"].as_object().into_iter().flatten() {
                    let (origin, sha) = match spec {
                        Value::Object(o) => (o.get("from").and_then(|v| v.as_str()).unwrap_or(rel).to_string(), o.get("sha256").and_then(|v| v.as_str())),
                        v => (rel.clone(), v.as_str()),
                    };
                    let src = inside(&where_, &format!("{strip}{origin}")).filter(|p| p.is_file());
                    let Some(src) = src else {
                        return Err(format!("{rel} is missing from the download of {name}."));
                    };
                    if let Some(s) = sha {
                        if !fetch::sha256(&src).map(|h| h.eq_ignore_ascii_case(s)).unwrap_or(false) {
                            return Err(format!("{rel} changed upstream (its checksum differs), so setup stopped to keep your game safe."));
                        }
                    }
                    out.push((rel.clone(), src));
                }
                Ok(out)
            };
            for (rel, src) in get_checked(url, item["sha256"].as_str(), backup.as_ref(), &what, ctx, &mut down, take)? {
                // (checked above)
                place_resource_as(rec, &src, &rel, None, patched.contains(&rel.to_lowercase()))?;
            }
        } else if let (Some(url), Some(to)) = (item["url"].as_str(), item["to"].as_str()) {
            let sha = item["sha256"].as_str();
            let file = get_checked(url, sha, backup.as_ref(), &what, ctx, &mut down, |f| Ok(f.to_path_buf()))?;
            place_resource_as(rec, &file, to, sha, patched.contains(&to.to_lowercase()))?;
        }
    }
    Ok(())
}

/// A fetch item's download, through `check`. With a backup copy (`fetch::Backup`, on Loner-
/// Strike's download server), the original first; when it can't be had or doesn't pass `check`,
/// the backup copy, checked by its SHA-256 and `check` the same way. Without one, `fetch::download`
/// as always. `down`: the originals' hosts that already failed in this install, whose other files
/// go straight to their copies.
fn get_checked<T>(url: &str, sha: Option<&str>, backup: Option<&fetch::Backup>, what: &str, ctx: &Ctx, down: &mut std::collections::HashSet<String>, check: impl Fn(&Path) -> Result<T, String>) -> Result<T, String> {
    let Some(b) = backup else {
        let file = fetch::download(url, sha, what, ctx.progress)?;
        return check(&file);
    };
    let host = reqwest::Url::parse(url).ok().and_then(|u| u.host_str().map(str::to_lowercase)).unwrap_or_default();
    let why = if down.contains(&host) {
        None
    } else {
        match fetch::download_original(url, sha, what, ctx.progress) {
            Ok(file) => match check(&file) {
                Ok(t) => return Ok(t),
                Err(e) => Some(e),
            },
            Err(e) => {
                down.insert(host.clone());
                Some(e)
            }
        }
    };
    if let Some(why) = &why {
        eprintln!("[setup] {what} from {host}: {why} Using Loner-Strike's backup copy.");
    }
    let from_copy = fetch::download_backup(url, b, what, ctx.progress).and_then(|f| check(&f));
    from_copy.map_err(|e| {
        eprintln!("[setup] {what}: Loner-Strike's backup copy didn't work either: {e}");
        match why {
            Some(why) => format!("{} Loner-Strike's backup copy couldn't be used either.", why.trim_end()),
            None => e,
        }
    })
}

fn apply_patches(rec: &mut Record, ctx: &Ctx, comp: &Value) -> Result<(), String> {
    for p in strs(&comp["patches"]) {
        let path = inside(ctx.res, &p).ok_or_else(|| crate::i18n::Msg::new("setup.components.catalogNamesPatchOutside", "The catalog names a patch outside Loner-Strike's files.").en())?;
        let text = crate::sys::read_latin1(&path).map_err(|e| crate::i18n::Msg::new("setup.components.lonerStrikesFilesAre", "Loner-Strike's files are incomplete ({{file}}: {{reason}}).").arg("file", &p).arg("reason", &e).en())?;
        let files = patch::parse(&text).map_err(|e| format!("{p}: {e}"))?;
        for (rel, hunks) in files {
            let Some(text) = rec.read(&rel) else {
                return Err(format!("{p} needs {rel}, which wasn't downloaded."));
            };
            let new = patch::apply(&text, &hunks).map_err(|e| crate::i18n::Msg::new("setup.components.lonerStrikesBotFixes", "Loner-Strike's bot fixes for {{rel}} don't fit the downloaded file ({{reason}}).").arg("rel", &rel).arg("reason", &e).en())?;
            rec.write(&rel, &new)?;
        }
    }
    Ok(())
}

/// Installs the component's GameBanana maps and remembers the ones it put in, so uninstalling
/// the component removes them again. A map it put in earlier that the list no longer has (one
/// replaced because its download was missing files) comes out again, and one it put in that the
/// player has since removed (Get maps) isn't fetched again. `base`..`base + span` is the part of
/// the step's progress bar the downloads fill.
pub(crate) fn maps(rec: &mut Record, ctx: &Ctx, comp: &Value, base: f64, span: f64) {
    let Some(list) = comp["maps"].as_array().filter(|l| !l.is_empty()) else { return };
    let Some(store) = ctx.store.as_ref() else { return };
    let id = comp["id"].as_str().unwrap_or_default().to_string();
    let mut ours = rec.map_mods(&id);
    let installed = |m: i64| store.records().contains_key(&m.to_string());
    // (0.1.2 noted a map as ours before its download had worked: the first time through, only
    // what really came in stays noted, so a download that failed then is tried again)
    let checked_key = "maps_checked";
    let mut checked: Vec<String> = rec.data.extra.get(checked_key).map(strs).unwrap_or_default();
    if !checked.contains(&id) {
        ours.retain(|m| installed(*m));
        checked.push(id.clone());
        rec.data.extra.insert(checked_key.into(), Value::from(checked));
    }
    let listed: Vec<i64> = list.iter().filter_map(|m| m["mod"].as_i64()).collect();
    let dropped: Vec<i64> = ours.iter().copied().filter(|m| !listed.contains(m)).collect();
    for m in dropped {
        if store.uninstall(m).is_ok() || !installed(m) {
            ours.retain(|x| *x != m);
        }
    }
    rec.data.maps.insert(id.clone(), Value::from(ours.clone()));
    let maps_dir = store.maps_dir();
    // what's to fetch: not there already, and not put in by us once and removed by the player since
    // (an entry with "pick": a map pack only some of whose maps are taken: just those come in)
    // (and an entry's "files": single files a map needs out of another download - ze_jurassicpark4's two sounds, which
    // only its author's zm_assault_escape2 carries - picked by their paths under cstrike)
    let todo: Vec<(Vec<String>, i64, i64, bool)> = list
        .iter()
        .filter(|m| !entry_present(m, &maps_dir))
        .filter_map(|m| {
            let mut names = strs(&m["maps"]);
            names.extend(strs(&m["files"]));
            Some((names, m["mod"].as_i64()?, m["file"].as_i64()?, m["pick"].as_bool() == Some(true) || m["files"].is_array()))
        })
        .filter(|(_, mod_id, _, _)| !(ours.contains(mod_id) && !installed(*mod_id)))
        .collect();
    let total = todo.len();
    if total == 0 {
        return;
    }
    // a few at a time (QA4-CORE: 24 one by one took minutes), each counted as it finishes
    let say = |finished: usize| {
        ctx.progress.detail(&format!("Downloading maps ({} of {total})", (finished + 1).min(total)));
        ctx.progress.fraction(base + span * finished as f64 / total as f64);
    };
    let mut waiting: std::collections::VecDeque<(Vec<String>, i64, i64, bool)> = todo.into();
    // (job id, names, mod id, the player's own copy of it already (never claimed), deadline)
    let mut active: Vec<(String, Vec<String>, i64, bool, std::time::Instant)> = Vec::new();
    let mut finished = 0;
    say(0);
    loop {
        while active.len() < PARALLEL_MAPS {
            // (a second file of a mod waits for the first: the store runs one job a mod)
            let Some(at) = waiting.iter().position(|(_, m, _, _)| !active.iter().any(|a| a.2 == *m)) else { break };
            let Some((names, mod_id, file_id, pick)) = waiting.remove(at) else { break };
            let theirs = installed(mod_id);
            let job = if pick { store.start_install_picked(mod_id, file_id, names.clone()) } else { store.start_install(mod_id, file_id) };
            active.push((job, names, mod_id, theirs, std::time::Instant::now() + Duration::from_secs(1800)));
        }
        if active.is_empty() {
            break;
        }
        std::thread::sleep(Duration::from_millis(400));
        let jobs = store.job_list();
        let mut i = 0;
        while i < active.len() {
            let (job, names, mod_id, theirs, deadline) = &active[i];
            let ok = match jobs.iter().find(|j| &j.id == job) {
                Some(j) if j.state == "done" => Some(true),
                Some(j) if j.state == "error" => {
                    ctx.progress.note(&format!("Couldn't install the map {}: {}", names.join(", "), j.message));
                    Some(false)
                }
                None => Some(false),
                _ if std::time::Instant::now() > *deadline => {
                    ctx.progress.note(&format!("Gave up waiting for the map {}.", names.join(", ")));
                    Some(false)
                }
                _ => None,
            };
            let Some(ok) = ok else {
                i += 1;
                continue;
            };
            let (mod_id, theirs) = (*mod_id, *theirs);
            active.remove(i);
            finished += 1;
            say(finished);
            if ok && !theirs && installed(mod_id) && !ours.contains(&mod_id) {
                ours.push(mod_id);
                rec.data.maps.insert(id.clone(), Value::from(ours.clone()));
            }
        }
    }
}

/// How many maps setup downloads at once.
const PARALLEL_MAPS: usize = 4;

/// How many of a component's maps setup would still download for a game (not there yet):
/// what the install step's share of the progress bar is sized by.
pub fn maps_to_get(comp: &Value, maps_dir: &std::path::Path) -> usize {
    comp["maps"].as_array().map(|l| l.iter().filter(|m| !entry_present(m, maps_dir)).count()).unwrap_or(0)
}

/// A funmaps entry already in the game: every map it lists (maps/<name>.bsp) and every file it picks ("files", paths
/// under cstrike - the folder maps/ is in)
fn entry_present(m: &Value, maps_dir: &std::path::Path) -> bool {
    let game = maps_dir.parent().unwrap_or(maps_dir);
    strs(&m["maps"]).iter().all(|n| maps_dir.join(format!("{n}.bsp")).exists())
        && strs(&m["files"]).iter().all(|f| inside(game, f).is_some_and(|p| p.exists()))
}

/// Installs one component. Ok(false) if a plugin didn't compile (it won't load).
pub fn install_component(rec: &mut Record, ctx: &Ctx, comp: &Value) -> Result<bool, String> {
    let id = comp["id"].as_str().unwrap_or_default();
    let before = rec.installed(id);
    rec.begin(id);
    if let Some(v) = comp["vendor"].as_str() {
        ctx.progress.detail("Copying the mod's files");
        copy_vendor(rec, ctx, v, before)?;
    }
    for d in strs(&comp["dirs"]) {
        if let Some(p) = inside(&rec.game, &d) {
            let _ = std::fs::create_dir_all(p);
        }
    }
    let tmp = TempDir::new()?;
    fetch_all(rec, ctx, comp, &tmp)?;
    drop(tmp);
    if comp["patches"].as_array().map(|a| !a.is_empty()).unwrap_or(false) {
        ctx.progress.detail("Applying Loner-Strike's bot fixes");
        apply_patches(rec, ctx, comp)?;
    }
    let mut ok = true;
    let builds = comp["compile"].as_array().cloned().unwrap_or_default();
    for (i, c) in builds.iter().enumerate() {
        let (Some(src), Some(out)) = (c["src"].as_str(), c["out"].as_str()) else { continue };
        ctx.progress.detail(&format!("Compiling {out} ({} of {})", i + 1, builds.len()));
        ctx.progress.fraction(0.6 + 0.2 * i as f64 / builds.len() as f64);
        ok = core::compile_plugin(rec, ctx, src, out, c["include"].as_str())? && ok;
    }
    maps(rec, ctx, comp, 0.8, 0.2);
    // a mode whose plugin didn't build stays out of the menu (it would load its settings
    // without its plugin); setup says it failed, and running it again tries again
    if ok {
        rec.done(id, Value::from(super::shipped_version(ctx.res, id)))?;
    }
    Ok(ok)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resources_are_checked_and_players_files_kept() {
        let root = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "res-").unwrap();
        let game = root.join("cstrike");
        std::fs::create_dir_all(game.join("sound")).unwrap();
        std::fs::write(game.join("sound/mine.wav"), b"the player's own").unwrap();
        let src = root.join("download.wav");
        std::fs::write(&src, b"fetched").unwrap();
        let sha = fetch::sha256(&src).unwrap();
        let mut rec = Record::open(&game);
        rec.begin("mode-x");
        let err = place_resource(&mut rec, &src, "sound/new.wav", Some(&"0".repeat(64))).unwrap_err();
        assert!(err.contains("changed upstream"), "{err}");
        assert!(!place_resource(&mut rec, &src, "sound/mine.wav", Some(&sha)).unwrap());
        assert_eq!(std::fs::read(game.join("sound/mine.wav")).unwrap(), b"the player's own");
        assert!(place_resource(&mut rec, &src, "sound/new.wav", Some(&sha)).unwrap());
        // a file that's ours gets replaced on a repair
        assert!(place_resource(&mut rec, &src, "sound/new.wav", Some(&sha)).unwrap());
        assert!(rec.prepare("../outside.txt").is_err());
        let _ = std::fs::remove_dir_all(root);
    }

    /// The round-end music add-on's stock tracks: an update (or a repair) puts the add-on's files
    /// in again, but never a track the player turned off, moved or removed on the Sounds page
    #[test]
    fn an_update_keeps_round_music_the_player_turned_off() {
        let root = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "rmv-").unwrap();
        let vendor = root.join("mods/roundmusic");
        for f in ["addons/amxmodx/scripting/roundmusic/roundmusic.sma", "sound/roundsound/t_win/a.mp3", "sound/roundsound/t_win/b.mp3", "sound/roundsound/t_win/c.mp3", "sound/roundsound/ct_win/d.mp3", "sound/roundsound/CREDITS.txt"] {
            std::fs::create_dir_all(vendor.join(f).parent().unwrap()).unwrap();
            std::fs::write(vendor.join(f), b"ID3 v1").unwrap();
        }
        let game = root.join("czero");
        let mut rec = Record::open(&game);
        rec.begin("addon-roundmusic");
        copy_tree_in(&mut rec, &vendor, false).unwrap();
        rec.done("addon-roundmusic", Value::from("v1")).unwrap();
        let t = game.join("sound/roundsound/t_win");
        assert!(["a.mp3", "b.mp3", "c.mp3"].iter().all(|n| t.join(n).is_file()));
        // on the Sounds page: a off, b removed, d moved to the T list; c left on
        crate::sounds::move_track(&game, "t", "a.mp3", false, "t", true).unwrap();
        crate::sounds::remove_track(&game, "t", "b.mp3", false).unwrap();
        crate::sounds::move_track(&game, "ct", "d.mp3", false, "t", false).unwrap();
        // the update: new files for the add-on
        for f in ["sound/roundsound/t_win/a.mp3", "sound/roundsound/t_win/c.mp3", "addons/amxmodx/scripting/roundmusic/roundmusic.sma"] {
            std::fs::write(vendor.join(f), b"ID3 v2").unwrap();
        }
        let mut rec = Record::open(&game);
        let before = rec.installed("addon-roundmusic");
        assert!(before);
        rec.begin("addon-roundmusic");
        copy_tree_in(&mut rec, &vendor, before).unwrap();
        assert!(!t.join("a.mp3").exists() && t.join("off/a.mp3").is_file(), "off stays off");
        assert!(!t.join("b.mp3").exists(), "removed stays removed");
        assert!(!game.join("sound/roundsound/ct_win/d.mp3").exists() && t.join("d.mp3").is_file(), "moved stays moved");
        assert_eq!(std::fs::read(t.join("c.mp3")).unwrap(), b"ID3 v2", "a track that's on is updated");
        assert_eq!(std::fs::read(game.join("addons/amxmodx/scripting/roundmusic/roundmusic.sma")).unwrap(), b"ID3 v2");
        assert!(game.join("sound/roundsound/CREDITS.txt").is_file());
        // a first install into a game whose player had turned one off already (an off copy there)
        let other = root.join("cstrike");
        std::fs::create_dir_all(other.join("sound/roundsound/t_win/off")).unwrap();
        std::fs::write(other.join("sound/roundsound/t_win/off/a.mp3"), b"ID3 v1").unwrap();
        let mut rec = Record::open(&other);
        rec.begin("addon-roundmusic");
        copy_tree_in(&mut rec, &vendor, false).unwrap();
        assert!(!other.join("sound/roundsound/t_win/a.mp3").exists() && other.join("sound/roundsound/t_win/b.mp3").is_file());
        let _ = std::fs::remove_dir_all(root);
    }
}
