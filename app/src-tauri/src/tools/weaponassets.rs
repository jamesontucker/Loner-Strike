//! Weapon Studio's checks on the files a weapon names (docs/WEAPONS.md §7.1): on top of the
//! Content Browser's import checks (assetimport.rs: real type, size, safe name, a model's T and
//! sequence files; sounds converted by soundconv.rs), a model's header and version, a first-person
//! model's sequences against what its base plays (idle, shoot, reload, draw), a sprite's header,
//! size limits, and how close the weapons bring the game to its 512 models / 512 sounds.

use super::weapons::{self, Weapon};
use crate::i18n::Msg;
use serde_json::{json, Value};
use std::path::Path;

/// Biggest files a weapon may name (a model with its own textures; a HUD or effect sprite; a sound).
pub const MAX_MODEL: u64 = 16 << 20;
pub const MAX_SPRITE: u64 = 2 << 20;
pub const MAX_SOUND: u64 = 4 << 20;
/// The engine's precache limits, and how many the game, a map and a mode usually take already.
pub const PRECACHE_MAX: usize = 512;
const BASELINE_MODELS: usize = 230;
const BASELINE_SOUNDS: usize = 330;

/// A studio model's header: version and its sequences' names (mstudioseqdesc_t, 176 bytes each).
#[derive(Debug, Clone, PartialEq)]
pub struct Mdl {
    pub version: i32,
    pub sequences: Vec<String>,
}

fn le_i32(b: &[u8], at: usize) -> Option<i32> {
    b.get(at..at + 4).map(|x| i32::from_le_bytes([x[0], x[1], x[2], x[3]]))
}

/// Reads a .mdl's header (IDST, version 10). Err says plainly what's wrong.
pub fn read_mdl(b: &[u8]) -> Result<Mdl, Msg> {
    if b.len() < 180 || &b[0..4] != b"IDST" {
        return Err(Msg::new("tools.weapons.file.notModel", "This isn't a Half-Life model (.mdl): its header is wrong."));
    }
    let version = le_i32(b, 4).unwrap_or(0);
    if version != 10 {
        return Err(Msg::new("tools.weapons.file.modelVersion", "This model is version {{version}}; Counter-Strike 1.6 reads version 10 only (a Source or newer model won't load).").arg("version", version));
    }
    let n = le_i32(b, 164).unwrap_or(0);
    let at = le_i32(b, 168).unwrap_or(0);
    if !(0..=512).contains(&n) || at < 0 {
        return Err(Msg::new("tools.weapons.file.seqDamaged", "This model's sequence table is damaged."));
    }
    let mut sequences = Vec::new();
    for i in 0..n as usize {
        let s = at as usize + i * 176;
        let Some(label) = b.get(s..s + 32) else { return Err(Msg::new("tools.weapons.file.seqShort", "This model's sequence table is cut short.")) };
        let end = label.iter().position(|c| *c == 0).unwrap_or(32);
        sequences.push(String::from_utf8_lossy(&label[..end]).to_ascii_lowercase());
    }
    Ok(Mdl { version, sequences })
}

/// A sprite's header (IDSP, version 2).
pub fn sprite_ok(b: &[u8]) -> Result<(), Msg> {
    if b.len() < 8 || &b[0..4] != b"IDSP" {
        return Err(Msg::new("tools.weapons.file.notSprite", "This isn't a Half-Life sprite (.spr): its header is wrong."));
    }
    if le_i32(b, 4) != Some(2) {
        return Err(Msg::new("tools.weapons.file.spriteVersion", "This sprite's version isn't one Counter-Strike 1.6 reads (2)."));
    }
    Ok(())
}

/// The base's actions a first-person model must have, each with the words its sequence names use.
const ACTIONS: [(&str, &[&str]); 4] = [("idle", &["idle"]), ("shoot", &["shoot", "fire", "attack", "shot"]), ("reload", &["reload", "insert", "start_reload"]), ("draw", &["draw", "deploy", "select"])];

/// A v_ model's sequences against what its base plays: each action it lacks, and fewer sequences
/// than the base's own v_ model (the game plays the base's sequence numbers). `stock`: the base's
/// own model's sequences, when the game has it.
pub fn v_model_problems(m: &Mdl, base: &str, stock: Option<&Mdl>) -> Vec<Msg> {
    let mut out = Vec::new();
    for (action, words) in ACTIONS {
        if !m.sequences.iter().any(|s| words.iter().any(|w| s.contains(w))) {
            out.push(Msg::new("tools.weapons.file.noAction", "It has no {{action}} animation (a sequence named like {{like}}): the weapon shows the wrong pose or none for that.").arg("action", action).arg("like", words[0]));
        }
    }
    if let Some(st) = stock {
        if m.sequences.len() < st.sequences.len() {
            out.push(Msg::new("tools.weapons.file.fewSequences", "It has {{have}} sequences; {{base}}'s own first-person model has {{need}}: the game plays the base's sequence numbers, so some actions would show the wrong one.").arg("have", m.sequences.len()).arg("base", base).arg("need", st.sequences.len()));
        } else {
            for (i, (a, b)) in st.sequences.iter().zip(m.sequences.iter()).enumerate() {
                let kind = |s: &str| ACTIONS.iter().position(|(_, w)| w.iter().any(|x| s.contains(x)));
                if kind(a).is_some() && kind(a) != kind(b) {
                    out.push(Msg::new("tools.weapons.file.seqOrder", "Its sequence {{index}} is \"{{have}}\" where {{base}} has \"{{want}}\": the game would play it for that action.").arg("index", i).arg("have", b).arg("base", base).arg("want", a));
                    break;
                }
            }
        }
    }
    out
}

/// Checks one game file a weapon names. `slot`: model_v, model_p, model_w, proj_model, model_item,
/// hud, snd_* or fx (an effect sprite). Returns {ok, path, game: bool, problems, sequences?}.
pub fn check_file(game_dir: &Path, hl: &Path, rel: &str, slot: &str, base: &str) -> Value {
    let rel = if slot.starts_with("snd") && !rel.starts_with("sound/") { format!("sound/{rel}") } else { rel.to_string() };
    if !weapons::safe_rel(&rel) {
        return listed(json!({"ok": false, "path": rel}), &[Msg::new("tools.weapons.file.notGameFile", "That isn't a game file a weapon can name (a plain path under models/, sound/ or sprites/).")]);
    }
    let Some((folder, p)) = find_game_file(game_dir, hl, &rel) else {
        return listed(json!({"ok": false, "path": rel}), &[Msg::new("tools.weapons.file.missing", "The game doesn't have {{file}}.").arg("file", &rel)]);
    };
    let p = &p;
    // (in the game's own folders, not this mod's: a stock file; only Custom ones travel)
    let custom = !crate::fastdl::valves(&rel) && game_dir.file_name().is_some_and(|g| folder == g.to_string_lossy() || folder == format!("{}_downloads", g.to_string_lossy()));
    let size = std::fs::metadata(p).map(|m| m.len()).unwrap_or(0);
    let low = rel.to_ascii_lowercase();
    let mut problems: Vec<Msg> = Vec::new();
    let mut extra = json!({});
    let max = if low.ends_with(".mdl") { MAX_MODEL } else if low.ends_with(".spr") { MAX_SPRITE } else { MAX_SOUND };
    if size > max {
        problems.push(if low.ends_with(".mdl") { Msg::new("tools.weapons.file.bigModel", "It's {{size}} MB; a weapon's model can be {{max}} MB at most (players download it).").arg("size", size >> 20).arg("max", max >> 20) } else if low.ends_with(".spr") { Msg::new("tools.weapons.file.bigSprite", "It's {{size}} MB; a weapon's sprite can be {{max}} MB at most (players download it).").arg("size", size >> 20).arg("max", max >> 20) } else { Msg::new("tools.weapons.file.bigSound", "It's {{size}} MB; a weapon's sound can be {{max}} MB at most (players download it).").arg("size", size >> 20).arg("max", max >> 20) });
    }
    let bytes = std::fs::read(p).unwrap_or_default();
    if low.ends_with(".mdl") {
        match read_mdl(&bytes) {
            Err(e) => problems.push(e),
            Ok(m) => {
                if slot == "model_v" {
                    let stock = candidates_for(game_dir, hl, &format!("models/v_{base}.mdl")).and_then(|b| read_mdl(&b).ok());
                    problems.extend(v_model_problems(&m, base, stock.as_ref()));
                }
                extra = json!({"sequences": m.sequences});
            }
        }
    } else if low.ends_with(".spr") {
        if let Err(e) = sprite_ok(&bytes) {
            problems.push(e);
        }
    } else if low.ends_with(".wav") && (bytes.len() < 12 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE") {
        problems.push(Msg::new("tools.weapons.file.notWav", "This isn't a .wav sound: import it again (the import turns MP3, OGG and others into a .wav the game plays)."));
    }
    let mut v = listed(json!({"ok": problems.is_empty(), "path": rel, "custom": custom, "size": size}), &problems);
    if let (Value::Object(o), Value::Object(e)) = (&mut v, extra) {
        o.extend(e);
    }
    v
}

/// A reply with its `problems` in English and, beside them, each one's key and values (`problems_keys` /
/// `problems_args`, as serverList reads them), so the page shows them in the app's language.
fn listed(mut v: Value, problems: &[Msg]) -> Value {
    let each: Vec<Value> = problems.iter().map(|m| m.error_json()).collect();
    v["problems"] = json!(each.iter().map(|e| e["error"].clone()).collect::<Vec<_>>());
    v["problems_keys"] = json!(each.iter().map(|e| e["error_key"].clone()).collect::<Vec<_>>());
    v["problems_args"] = json!(each.iter().map(|e| e["error_args"].clone()).collect::<Vec<_>>());
    v
}

fn candidates_for(game_dir: &Path, hl: &Path, rel: &str) -> Option<Vec<u8>> {
    find_game_file(game_dir, hl, rel).and_then(|(_, p)| std::fs::read(p).ok())
}

/// The folders the game reads a weapon's files from, in its order: its own (`game_dir`), its
/// downloads, CS's for Condition Zero, Half-Life's. (folder name, folder)
pub fn game_folders(game_dir: &Path, hl: &Path) -> Vec<(String, std::path::PathBuf)> {
    let game = game_dir.file_name().map(|g| g.to_string_lossy().to_string()).unwrap_or_else(|| "cstrike".into());
    let mut out = vec![(game.clone(), game_dir.to_path_buf())];
    out.extend(super::creatures::search_dirs(hl, &game).into_iter().filter(|(n, _)| *n != game));
    out
}

/// Where the game finds a file a weapon names: the first of its folders that has it, in any
/// letter case (a model the picker lists is always found here too).
pub fn find_game_file(game_dir: &Path, hl: &Path, rel: &str) -> Option<(String, std::path::PathBuf)> {
    if !weapons::safe_rel(rel) {
        return None;
    }
    super::creatures::find_in(&game_folders(game_dir, hl), rel)
}

/// The weapons (yours, and the community's installed ones) that name a game file, by name and
/// shown name: what removing or replacing that file touches.
pub fn weapons_using(game_dir: &Path, rel: &str) -> Vec<Value> {
    let text = weapons::read_text(&game_dir.join(weapons::FILE_REL)).ok().flatten().unwrap_or_default();
    let (own, installed) = weapons::split(&text);
    let want = rel.replace('\\', "/").to_ascii_lowercase();
    let mut out: Vec<Value> = Vec::new();
    for w in own.iter().chain(installed.iter().map(|(w, _)| w)) {
        if super::weaponsend::files_of(w).iter().any(|f| f.to_ascii_lowercase() == want) && !out.iter().any(|x| x["name"] == json!(w.name)) {
            out.push(json!({"name": w.name, "display": w.display}));
        }
    }
    out
}

/// The custom place the pickers' Import puts models in (anything there is the player's own).
const IMPORTED_DIR: &str = "models/custom/";
/// At most this many models in the picker's list.
const MAX_LISTED_MODELS: usize = 8000;

/// Weapon Studio's model picker: every model in the game's folders (models/ and the folders under
/// it, custom/ too), weapon models (v_, p_, w_) included, with who has each, which slot its name
/// is for, whether it's one you added (`yours`: it can be replaced and removed here) and the
/// weapons that use it.
pub fn weapon_models(hl: &Path, game: &str, app: &Path) -> Vec<Value> {
    let game_dir = hl.join(game);
    let imported = super::creatures::imported_models(app);
    // (each weapon's files, once, for usedBy)
    let text = weapons::read_text(&game_dir.join(weapons::FILE_REL)).ok().flatten().unwrap_or_default();
    let (own, installed) = weapons::split(&text);
    let uses: Vec<(String, String, Vec<String>)> = own
        .iter()
        .chain(installed.iter().map(|(w, _)| w))
        .map(|w| (w.name.clone(), w.display.clone(), super::weaponsend::files_of(w).into_iter().map(|f| f.to_ascii_lowercase()).collect()))
        .collect();
    let mut files = super::creatures::model_files(hl, game);
    // (too many: weapon models and yours first, then the game's own folders' before downloads)
    if files.len() > MAX_LISTED_MODELS {
        let weaponish = |m: &super::creatures::ModelFile| {
            let low = m.rel.to_ascii_lowercase();
            let file = low.rsplit('/').next().unwrap_or("").to_string();
            ["v_", "p_", "w_"].iter().any(|p| file.starts_with(p)) || low.starts_with(IMPORTED_DIR)
        };
        files.sort_by_key(|m| (!weaponish(m), m.folder.ends_with("_downloads")));
        files.truncate(MAX_LISTED_MODELS);
        files.sort_by(|a, b| a.rel.to_lowercase().cmp(&b.rel.to_lowercase()));
    }
    files
        .into_iter()
        .map(|m| {
            let low = m.rel.to_ascii_lowercase();
            let file = low.rsplit('/').next().unwrap_or("");
            let slot = ["v", "p", "w"].into_iter().find(|p| file.starts_with(&format!("{p}_"))).unwrap_or("");
            let stock = crate::tools::doctor::is_stock(&low, game);
            let (kind, note) = if m.folder == "valve" {
                super::creatures::availability(&m.folder, &m.rel, &imported)
            } else if stock && !m.folder.ends_with("_downloads") {
                ("game", super::creatures::stock_file_note())
            } else {
                ("custom", super::creatures::custom_file_note())
            };
            let yours = m.folder == game && !stock && (low.starts_with(IMPORTED_DIR) || imported.contains(&format!("{}/{low}", m.folder)));
            let used: Vec<Value> = uses.iter().filter(|(_, _, f)| f.contains(&low)).map(|(n, d, _)| json!({"name": n, "display": d})).collect();
            let mut v = json!({"path": m.rel, "folder": m.folder, "kind": kind, "slot": slot, "yours": yours, "usedBy": used, "size": std::fs::metadata(&m.path).map(|x| x.len()).unwrap_or(0)});
            // (the note with its key here: a long list is past what the reply middleware reads)
            note.put(&mut v, "note");
            // (yours: every file Remove takes away, its own texture and sequence files too)
            if yours {
                v["files"] = json!(super::assetimport::removal_set(hl, game, &m.rel).map(|set| set.into_iter().map(|(r, _)| r).collect::<Vec<_>>()).unwrap_or_else(|| vec![m.rel.clone()]));
            }
            v
        })
        .collect()
}

/// How many models and sounds the weapons add to what the game precaches, against the engine's
/// 512 each (the game, a map and a mode take most already): a note when it's getting close.
pub fn precache_note(list: &[Weapon]) -> Option<String> {
    let mut models: Vec<String> = Vec::new();
    let mut sounds: Vec<String> = Vec::new();
    for w in list {
        for f in super::weaponsend::files_of(w) {
            let l = f.to_ascii_lowercase();
            let into = if l.starts_with("sound/") { &mut sounds } else if l.ends_with(".mdl") || l.ends_with(".spr") { &mut models } else { continue };
            if !into.contains(&l) {
                into.push(l);
            }
        }
    }
    let (m, s) = (BASELINE_MODELS + models.len(), BASELINE_SOUNDS + sounds.len());
    let near = |n: usize| n * 100 >= PRECACHE_MAX * 85;
    (near(m) || near(s)).then(|| {
        Msg::new("tools.weapons.check.precacheNear", "Your weapons add {{models}} models and sprites and {{sounds}} sounds. With what the game, a map and a mode load (about {{baseModels}} and {{baseSounds}}), that's near the engine's {{max}}: a big map may not start (\"too many models\"). Share files between weapons, or use fewer.")
            .arg("models", models.len())
            .arg("sounds", sounds.len())
            .arg("baseModels", BASELINE_MODELS)
            .arg("baseSounds", BASELINE_SOUNDS)
            .arg("max", PRECACHE_MAX)
            .en()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tiny model with these sequence names (the header fields the check reads).
    pub fn fake_mdl(version: i32, seqs: &[&str]) -> Vec<u8> {
        let at = 244usize;
        let mut b = vec![0u8; at + seqs.len() * 176];
        b[0..4].copy_from_slice(b"IDST");
        b[4..8].copy_from_slice(&version.to_le_bytes());
        b[164..168].copy_from_slice(&(seqs.len() as i32).to_le_bytes());
        b[168..172].copy_from_slice(&(at as i32).to_le_bytes());
        for (i, s) in seqs.iter().enumerate() {
            b[at + i * 176..at + i * 176 + s.len()].copy_from_slice(s.as_bytes());
        }
        b
    }

    fn scratch(tag: &str) -> std::path::PathBuf {
        let hl = std::env::temp_dir().join(format!("ls-wsmodels-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&hl);
        for d in ["cstrike/models/custom", "cstrike_downloads/models/maps", "valve/models"] {
            std::fs::create_dir_all(hl.join(d)).unwrap();
        }
        hl
    }

    /// (player report, 2.0.1: "it won't detect the model and won't show it on lists despite it
    /// being in the files") Weapon Studio's picker read Creature Studio's list, which leaves out
    /// every v_, p_ and w_ model, so no weapon model (the game's, a downloaded one or one imported
    /// a minute ago) was ever on it. Its own list has them all: each with the slot its name is for,
    /// yours (can be replaced and removed) and the weapons using it; textures files aren't picks.
    #[test]
    fn the_weapon_picker_lists_every_weapon_model_and_your_imports() {
        let hl = scratch("list");
        let mdl = fake_mdl(10, &["idle"]);
        for f in ["cstrike/models/v_ak47.mdl", "cstrike/models/custom/V_Gun.mdl", "cstrike/models/custom/V_GunT.mdl", "cstrike/models/custom/p_gun.mdl", "cstrike_downloads/models/maps/w_crate.mdl", "valve/models/v_crowbar.mdl", "cstrike/models/zombie.mdl"] {
            std::fs::write(hl.join(f), &mdl).unwrap();
        }
        let ini = hl.join("cstrike").join(weapons::FILE_REL);
        std::fs::create_dir_all(ini.parent().unwrap()).unwrap();
        std::fs::write(&ini, "[gun]\nname = Gun\nbase = ak47\nmodel_v = models/custom/V_Gun.mdl\n").unwrap();
        // (before: the creature list, the picker's old source, has none of them)
        let creature: Vec<String> = super::super::creatures::list_models(&hl, "cstrike", &hl.join("app")).iter().map(|m| m["path"].as_str().unwrap().to_string()).collect();
        assert_eq!(creature, ["models/zombie.mdl"]);
        let list = weapon_models(&hl, "cstrike", &hl.join("app"));
        let paths: Vec<&str> = list.iter().map(|m| m["path"].as_str().unwrap()).collect();
        assert_eq!(paths, ["models/custom/p_gun.mdl", "models/custom/V_Gun.mdl", "models/maps/w_crate.mdl", "models/v_ak47.mdl", "models/v_crowbar.mdl", "models/zombie.mdl"]);
        let at = |p: &str| list.iter().find(|m| m["path"] == p).unwrap().clone();
        let gun = at("models/custom/V_Gun.mdl");
        assert_eq!((gun["slot"].as_str(), gun["yours"].as_bool(), gun["kind"].as_str()), (Some("v"), Some(true), Some("custom")));
        assert_eq!(gun["usedBy"][0]["name"], "gun");
        assert_eq!((at("models/v_ak47.mdl")["kind"].as_str(), at("models/v_ak47.mdl")["yours"].as_bool()), (Some("game"), Some(false)));
        assert_eq!((at("models/maps/w_crate.mdl")["folder"].as_str(), at("models/maps/w_crate.mdl")["yours"].as_bool(), at("models/maps/w_crate.mdl")["slot"].as_str()), (Some("cstrike_downloads"), Some(false), Some("w")));
        assert_eq!(at("models/v_crowbar.mdl")["kind"], "hl");
        let _ = std::fs::remove_dir_all(&hl);
    }

    /// A model the picker lists (a downloaded one, in cstrike_downloads) is one the file check and
    /// the save's missing-file note find too: they looked in the game's folder, cstrike and valve
    /// only, so a picked model was called missing.
    #[test]
    fn a_model_in_the_downloads_folder_is_found_by_the_checks() {
        let hl = scratch("dl");
        std::fs::write(hl.join("cstrike_downloads/models/maps/w_crate.mdl"), fake_mdl(10, &["idle"])).unwrap();
        let r = check_file(&hl.join("cstrike"), &hl, "models/maps/w_crate.mdl", "model_w", "ak47");
        assert_eq!(r["ok"], true, "{r}");
        assert_eq!(r["custom"], true, "a downloaded model isn't one of the game's own: {r}");
        let f = weapons::Files { hl: hl.clone(), game: "cstrike".into(), dir: hl.join("cstrike"), label: String::new() };
        let mut w = weapons::defaults("crate");
        w.model_w = "models/maps/w_crate.mdl".into();
        assert!(weapons::missing_files(&f, &w).is_empty());
        w.model_w = "models/maps/w_nothere.mdl".into();
        assert_eq!(weapons::missing_files(&f, &w).len(), 1);
        let _ = std::fs::remove_dir_all(&hl);
    }

    #[test]
    fn reads_models_and_sprites() {
        let m = read_mdl(&fake_mdl(10, &["idle", "reload", "draw", "shoot1"])).unwrap();
        assert_eq!(m.sequences, vec!["idle", "reload", "draw", "shoot1"]);
        assert!(read_mdl(&fake_mdl(44, &["idle"])).unwrap_err().en().contains("version 44"));
        assert!(read_mdl(b"not a model at all, long enough to be read as one maybe...........................................................................................................................................................").is_err());
        let mut spr = b"IDSP".to_vec();
        spr.extend(2i32.to_le_bytes());
        assert!(sprite_ok(&spr).is_ok());
        assert!(sprite_ok(b"IDSP\x01\0\0\0").is_err());
    }

    #[test]
    fn a_first_person_model_needs_its_bases_actions() {
        let stock = read_mdl(&fake_mdl(10, &["idle", "reload", "draw", "shoot1", "shoot2", "shoot3"])).unwrap();
        let good = read_mdl(&fake_mdl(10, &["idle1", "reload", "draw", "fire1", "fire2", "fire3"])).unwrap();
        assert!(v_model_problems(&good, "ak47", Some(&stock)).is_empty());
        let no_reload = read_mdl(&fake_mdl(10, &["idle", "draw", "shoot"])).unwrap();
        let p = v_model_problems(&no_reload, "ak47", Some(&stock));
        assert!(p.iter().any(|x| x.en().contains("no reload")), "{p:?}");
        assert!(p.iter().any(|x| x.en().contains("3 sequences")), "{p:?}");
        let swapped = read_mdl(&fake_mdl(10, &["idle", "draw", "reload", "shoot1", "shoot2", "shoot3"])).unwrap();
        assert!(v_model_problems(&swapped, "ak47", Some(&stock)).iter().any(|x| x.en().contains("sequence 1")));
    }

    #[test]
    fn checks_files_in_the_game() {
        let d = std::env::temp_dir().join(format!("ls-wassets-{}", std::process::id()));
        let game = d.join("cstrike");
        std::fs::create_dir_all(game.join("models/mine")).unwrap();
        std::fs::write(game.join("models/v_ak47.mdl"), fake_mdl(10, &["idle", "reload", "draw", "shoot1"])).unwrap();
        std::fs::write(game.join("models/mine/v_gun.mdl"), fake_mdl(10, &["idle", "draw", "shoot"])).unwrap();
        let v = check_file(&game, &d, "models/mine/v_gun.mdl", "model_v", "ak47");
        assert_eq!(v["ok"], false);
        assert_eq!(v["custom"], true);
        assert!(v["problems"].to_string().contains("no reload"));
        // (each problem's key beside it: the page shows it in the app's language)
        assert_eq!(v["problems_keys"][0], "tools.weapons.file.noAction");
        assert_eq!(v["problems_args"][0]["action"], "reload");
        let bad = check_file(&game, &d, "models/../../etc/passwd", "model_v", "ak47");
        assert_eq!(bad["ok"], false);
        assert!(check_file(&game, &d, "models/nope.mdl", "model_w", "ak47")["problems"].to_string().contains("doesn't have"));
        let _ = std::fs::remove_dir_all(&d);
    }
}
