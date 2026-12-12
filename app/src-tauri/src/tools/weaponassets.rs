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
    let candidates = [game_dir.join(&rel), hl.join("cstrike").join(&rel), hl.join("valve").join(&rel)];
    let Some(p) = candidates.iter().find(|p| p.is_file()) else {
        return listed(json!({"ok": false, "path": rel}), &[Msg::new("tools.weapons.file.missing", "The game doesn't have {{file}}.").arg("file", &rel)]);
    };
    // (in the game's own folders, not this mod's: a stock file; only Custom ones travel)
    let custom = !crate::fastdl::valves(&rel) && p.starts_with(game_dir);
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
    [game_dir.join(rel), hl.join("cstrike").join(rel), hl.join("valve").join(rel)].iter().find(|p| p.is_file()).and_then(|p| std::fs::read(p).ok())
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
