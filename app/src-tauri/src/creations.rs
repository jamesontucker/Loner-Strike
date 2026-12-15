//! What people make in the studios, in a backup (backup.rs, the part "creations"): custom weapons,
//! player classes, creatures and waves (their files in configs/gamemodes, and each mode's lists),
//! the models, sounds and sprites they use, Game Mode Studio's graphs, snippets, library and mode
//! settings, Plugin Studio's My plugins (their source), and the notes of what was installed from
//! Community, which Update and Remove need.
//!
//! A backup isn't trusted, so restoring checks each file the way its studio reads it, and no
//! compiled code comes in this way: a weapon's logic is built again here from its graph, like a
//! shared weapon's. The list of logic plugins (plugins-lsw-logic.ini, which AMX Mod X loads
//! from) is never copied, only read to see which weapons had logic. A compiled logic plugin is
//! only packed when its graph is gone, and then it's one of "your own plugins" (backup.rs), which
//! come back only when the person says so.

use crate::i18n::Msg;
use crate::tools::creaturepack as cp;
use crate::tools::studio::{self, graph};
use crate::tools::{classes, classkind, communitylib, creatures, doctor, weaponkind, weapons, weaponsend};
use serde_json::Value;
use std::collections::{BTreeSet, HashSet};
use std::path::{Path, PathBuf};

/// The part of a backup they're in (backup::PARTS), and what kind of item (backup::Item).
pub const PART: &str = "creations";
pub const KIND: &str = "studio";
/// The list of weapons' logic plugins, in the game folder.
pub const LOGIC: &str = "addons/amxmodx/configs/plugins-lsw-logic.ini";
/// Studio files bigger than these aren't (as the studios read them).
const MAX_INI: usize = 1 << 20;
pub const MAX_BYTES: u64 = 8 << 20;

/// What a file of this part is, by its path in the backup.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum What {
    /// a model, sound or sprite
    Asset,
    Weapons,
    Classes,
    Creatures,
    Waves,
    /// <mode>.weapons.ini, <mode>.classes.ini
    ModeList,
    /// Game Mode Studio's, in the app's folder (studio/... in the backup)
    Graph,
    /// the logic graph of a weapon from Community
    Shared,
    Snippet,
    Library,
    /// Plugin Studio's My plugins: source (studio/plugins/<name>.sma or .inc)
    Plugin,
    /// a host's values for a Studio mode's settings (data/studio_settings/<mode>.cfg)
    Values,
    /// what was installed from Community (studio/community/<key>.json)
    Community,
    /// Skin Studio's saved skins (studio/skins/<id>.lsskin)
    Skin,
    /// the Studio modes that were installed (studio/modes.json)
    Modes,
    Logic,
}

const MODES: &str = "studio/modes.json";
/// A plugin's source can be this big (as Plugin Studio reads it)
const MAX_SOURCE: usize = 2 << 20;

/// A Game Mode Studio mode that has to be built again before it can be played.
#[derive(serde::Serialize, Clone, Debug, PartialEq)]
pub struct ToBuild {
    pub id: String,
    pub name: String,
    /// "build" (a click builds it into this computer's game), "studio" (open it in Game Mode Studio:
    /// it does more than a click should allow, has problems, or is for a server), "community" (get it
    /// there again)
    pub how: &'static str,
}

pub fn what(path: &str) -> Option<What> {
    let low = path.to_ascii_lowercase();
    for (rel, w) in [(weapons::FILE_REL, What::Weapons), (classes::FILE_REL, What::Classes), (creatures::FILE_REL, What::Creatures), (creatures::WAVES_REL, What::Waves), (LOGIC, What::Logic)] {
        if low == rel {
            return Some(w);
        }
    }
    if path == MODES {
        return Some(What::Modes);
    }
    if studio::settings::values_mode(path).is_some() {
        return Some(What::Values);
    }
    if let Some(name) = low.strip_prefix(weapons::MODES_DIR).and_then(|r| r.strip_prefix('/')) {
        let mode = name.strip_suffix(".weapons.ini").or_else(|| name.strip_suffix(".classes.ini"))?;
        return weapons::mode_ok(mode).then_some(What::ModeList);
    }
    if let Some((dir, file)) = path.strip_prefix("studio/").and_then(|r| r.split_once('/')) {
        let (w, ext) = match dir {
            "graphs" => (What::Graph, ".graph.json"),
            "shared" => (What::Shared, ".graph.json"),
            "snippets" => (What::Snippet, ".snippet.json"),
            "library" => (What::Library, ".lib.json"),
            "plugins" => return crate::tools::plugins::safe_file(file).then_some(What::Plugin),
            "community" => return file.strip_suffix(".json").and_then(communitylib::parse_key).map(|_| What::Community),
            "skins" => return file.strip_suffix(".lsskin").is_some_and(crate::tools::weaponskins::valid_id).then_some(What::Skin),
            _ => return None,
        };
        return file.strip_suffix(ext).is_some_and(graph::valid_mode_id).then_some(w);
    }
    weapons::safe_rel(path).then_some(What::Asset)
}

/// The app's own folders these are kept in.
pub struct Dirs {
    pub graphs: PathBuf,
    pub snippets: PathBuf,
    pub library: PathBuf,
    /// Community's library (<key>/<id>.graph.json)
    pub community: PathBuf,
    /// Plugin Studio's My plugins
    pub plugins: PathBuf,
    /// Skin Studio's saved skins
    pub skins: PathBuf,
}

impl Dirs {
    pub fn here() -> Dirs {
        Dirs { graphs: studio::graphs_dir(), snippets: studio::snippets_dir(), library: studio::library_dir(), community: communitylib::lib_dir(), plugins: crate::sys::app_dir().join("plugin-studio").join("my-plugins"), skins: crate::tools::weaponskins::store_dir(&crate::sys::app_dir()) }
    }
}

// ---- backing up --------------------------------------------------------------------------

/// The studios' settings files a game folder has.
pub fn settings_files(gdir: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(gdir.join(weapons::MODES_DIR))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().is_file())
        .map(|e| format!("{}/{}", weapons::MODES_DIR, e.file_name().to_string_lossy()))
        .filter(|r| matches!(what(r), Some(What::Weapons | What::Classes | What::Creatures | What::Waves | What::ModeList)))
        .chain(studio::settings::values_files(gdir).into_iter().filter(|r| gdir.join(r).is_file()))
        .collect();
    v.sort();
    v
}

/// The weapons with logic in a list of logic plugins: (plugin, weapon, uid). Only lines as the
/// app writes them, each plugin named for its weapon.
pub fn logic_lines(text: &str) -> Vec<(String, String, String)> {
    let mut v: Vec<(String, String, String)> = studio::parse_logic_lines(text).into_iter().filter(|(p, w, _)| weapons::valid_name(w) && *p == studio::gen::plugin_name(&weaponkind::logic_id(w))).collect();
    v.dedup();
    v
}

/// Game Mode Studio's files a backup of a game folder takes along.
#[derive(Default)]
pub struct Studio {
    /// (path in the backup, the file)
    pub files: Vec<(String, Vec<u8>)>,
    /// logic plugins whose graph isn't here any more
    pub compiled: Vec<String>,
}

fn read_small(p: &Path) -> Option<Vec<u8>> {
    let m = std::fs::metadata(p).ok()?;
    (m.is_file() && m.len() <= MAX_BYTES).then(|| std::fs::read(p).ok())?
}

/// `own_game`: this computer's own game takes everything in Game Mode Studio along; a server,
/// the graphs of the modes and weapon logic it has.
pub fn studio_files(gdir: &Path, own_game: bool, dirs: &Dirs) -> Studio {
    let mut out = Studio::default();
    let logic = logic_lines(&crate::sys::read_latin1(&gdir.join(LOGIC)).unwrap_or_default());
    let list = |dir: &Path, ext: &str| -> Vec<(String, PathBuf)> {
        let mut v: Vec<(String, PathBuf)> = std::fs::read_dir(dir)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| Some((e.file_name().to_string_lossy().strip_suffix(ext).filter(|id| graph::valid_mode_id(id))?.to_string(), e.path())))
            .collect();
        v.sort();
        v
    };
    let game = gdir.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    // the Studio modes the folder has, yours and Community's
    let mut modes: Vec<String> = Vec::new();
    let mut note_mode = |b: &[u8]| {
        let g = std::str::from_utf8(b).ok().and_then(|t| graph::parse(t).ok()).filter(|g| g.mode.weapon.is_empty());
        let here = g.is_some_and(|g| {
            let here = studio::installed(gdir, &studio::install_id(gdir, &g));
            if here && !modes.contains(&g.mode.id) {
                modes.push(g.mode.id);
            }
            here
        });
        here
    };
    for (id, p) in list(&dirs.graphs, ".graph.json") {
        let used = || logic.iter().any(|(pl, _, _)| *pl == studio::gen::plugin_name(&id)) || studio::installed(gdir, &id);
        if own_game || used() {
            if let Some(b) = read_small(&p) {
                note_mode(&b);
                out.files.push((format!("studio/graphs/{id}.graph.json"), b));
            }
        }
    }
    for it in communitylib::load_all(&dirs.community).into_iter().filter(|it| it.game == game) {
        // (a mode from Community: its graph, when the folder has the mode)
        if graph::valid_mode_id(&it.mode) {
            if let Some(b) = read_small(&dirs.community.join(it.key()).join(format!("{}.graph.json", it.mode))) {
                if note_mode(&b) || own_game {
                    out.files.push((format!("studio/shared/{}.graph.json", it.mode), b));
                }
            }
        }
        if own_game {
            out.files.push((format!("studio/community/{}.json", it.key()), serde_json::to_vec_pretty(&it).unwrap_or_default()));
        }
    }
    if !modes.is_empty() {
        out.files.push((MODES.into(), serde_json::to_vec(&modes).unwrap_or_default()));
    }
    if own_game {
        let mut mine: Vec<PathBuf> = std::fs::read_dir(&dirs.plugins).into_iter().flatten().flatten().map(|e| e.path()).collect();
        mine.sort();
        for p in mine {
            let name = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            if let Some(b) = read_small(&p).filter(|b| crate::tools::plugins::safe_file(&name) && b.len() <= MAX_SOURCE) {
                out.files.push((format!("studio/plugins/{name}"), b));
            }
        }
        // Skin Studio's skins (the app's, not a game folder's: they go with the player's own game)
        let mut skins: Vec<PathBuf> = std::fs::read_dir(&dirs.skins).into_iter().flatten().flatten().map(|e| e.path()).collect();
        skins.sort();
        for p in skins {
            let Some(id) = p.file_name().and_then(|n| n.to_str()).and_then(|n| n.strip_suffix(".lsskin")).filter(|id| crate::tools::weaponskins::valid_id(id)).map(str::to_string) else { continue };
            if let Some(b) = read_small(&p) {
                out.files.push((format!("studio/skins/{id}.lsskin"), b));
            }
        }
        for (dir, name, ext) in [(&dirs.snippets, "snippets", ".snippet.json"), (&dirs.library, "library", ".lib.json")] {
            for (id, p) in list(dir, ext) {
                if let Some(b) = read_small(&p) {
                    out.files.push((format!("studio/{name}/{id}{ext}"), b));
                }
            }
        }
    }
    for (plugin, weapon, _) in &logic {
        let is_its = |b: &[u8]| std::str::from_utf8(b).ok().and_then(|t| graph::parse(t).ok()).is_some_and(|g| g.mode.weapon == *weapon);
        let file = format!("{}.graph.json", weaponkind::logic_id(weapon));
        if out.files.iter().any(|(p, b)| *p == format!("studio/graphs/{file}") && is_its(b)) {
            continue;
        }
        let shared = std::fs::read_dir(&dirs.community).into_iter().flatten().flatten().filter_map(|e| read_small(&e.path().join(&file))).find(|b| is_its(b));
        match shared {
            Some(b) => out.files.push((format!("studio/shared/{file}"), b)),
            None => out.compiled.push(plugin.clone()),
        }
    }
    out
}

/// The models, sounds and sprites of a game folder that its weapons, classes, creatures and
/// graphs (`studio`) use and that aren't the game's own (paths in small letters).
pub fn assets(gdir: &Path, studio: &Studio) -> HashSet<String> {
    let game = gdir.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let mut v: Vec<String> = Vec::new();
    for w in weapons::every(gdir) {
        v.extend(weaponsend::files_in(&w, gdir));
    }
    for c in classes::every(gdir) {
        v.extend(classkind::files_of(&c, gdir));
    }
    let text = crate::sys::read_game_text(&gdir.join(creatures::FILE_REL)).unwrap_or_default();
    for r in creatures::resolve(&creatures::Doc::parse(&text)).into_iter().filter(|r| r.in_file) {
        v.extend(r.t.model.split([' ', '|']).map(String::from));
        v.extend(r.t.snd.iter().flat_map(|s| s.split([' ', '|'])).map(|s| format!("sound/{s}")));
        // (a projectile's own sprite: projectile_sprite = sprites/....spr)
        v.extend(Some(r.t.projectile_sprite.clone()).filter(|s| !s.is_empty()));
    }
    for rel in [weapons::FILE_REL, classes::FILE_REL, creatures::FILE_REL] {
        let text = crate::sys::read_game_text(&gdir.join(rel)).unwrap_or_default();
        for b in cp::split_blocks(&text).1 {
            v.extend(b.files.into_iter().chain(b.wrote).chain(b.npc));
        }
    }
    for (_, b) in studio.files.iter().filter(|(p, _)| p.ends_with(".graph.json")) {
        let Some(g) = std::str::from_utf8(b).ok().and_then(|t| graph::parse(t).ok()) else { continue };
        for t in g.nodes.iter().flat_map(|n| n.params.values()).filter_map(Value::as_str) {
            v.push(if t.to_ascii_lowercase().ends_with(".wav") && !t.starts_with("sound/") { format!("sound/{t}") } else { t.to_string() });
        }
    }
    let mut out = HashSet::new();
    for f in v.into_iter().map(|f| f.replace('\\', "/")) {
        // a model's textures and extra animations are in files next to it
        let beside: Vec<String> = match f.len().checked_sub(4).and_then(|at| f.is_char_boundary(at).then(|| f.split_at(at))) {
            Some((stem, ext)) if ext.eq_ignore_ascii_case(".mdl") => ["t", "01", "02", "03"].iter().map(|x| format!("{stem}{x}.mdl")).collect(),
            _ => vec![],
        };
        for f in std::iter::once(f).chain(beside) {
            if own_file(&f, &game) {
                out.insert(f.to_ascii_lowercase());
            }
        }
    }
    out
}

/// A model, sound or sprite that can be someone's own: a safe path, and not one of Valve's.
pub fn own_file(rel: &str, game: &str) -> bool {
    weapons::safe_rel(rel) && !doctor::is_stock(rel, game)
}

// ---- restoring ---------------------------------------------------------------------------

/// What a restore did.
#[derive(Default, Debug)]
pub struct Done {
    pub restored: usize,
    /// "path (why)"
    pub failed: Vec<String>,
    /// not used: the game's own files, or setup's
    pub refused: usize,
    pub notes: Vec<String>,
    /// Studio modes to build again
    pub to_build: Vec<ToBuild>,
}

/// Where a restore puts things, and what it may do.
pub struct Place<'a> {
    pub gdir: &'a Path,
    pub dirs: &'a Dirs,
    /// it's this computer's own game, and the one the app is using (Game Mode Studio builds into it)
    pub own_game: bool,
    pub builds_here: bool,
    /// files setup installed in the game folder (small letters): never written over
    pub setups: &'a HashSet<String>,
    /// compiled logic plugins the person let in (small letters, without .amxx)
    pub plugins: &'a HashSet<String>,
    /// builds a weapon's logic from its graph, for this game folder
    pub build: &'a dyn Fn(&graph::Graph) -> Result<(), String>,
}

/// Restores this part's files (paths already checked: backup::checked). `read` gives a file's
/// bytes; with a place, it writes the file there instead.
pub fn restore(to: &Place, paths: &[&str], read: &mut dyn FnMut(&str, Option<&Path>) -> Result<Vec<u8>, String>) -> Done {
    let mut done = Done::default();
    let game = to.gdir.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    // the settings after the files they name, classes after the weapons they name, logic last
    let mut list: Vec<(What, &str)> = paths.iter().filter_map(|p| Some((what(p)?, *p))).collect();
    list.sort();
    let mut logic: Vec<(String, String, String)> = Vec::new();
    let mut graphs: Vec<(What, graph::Graph, Vec<u8>)> = Vec::new();
    let mut modes: Vec<String> = Vec::new();
    // (a graph put next to yours: the id it's under in the Studio)
    let mut under: Vec<(String, String)> = Vec::new();
    // which files Community's blocks may say they wrote (removing a block deletes those): what the
    // same block here says now, and what's restored
    let mut wrote = Wrote::default();
    for rel in [weapons::FILE_REL, classes::FILE_REL, creatures::FILE_REL] {
        for b in cp::split_blocks(&crate::sys::read_game_text(&to.gdir.join(rel)).unwrap_or_default()).1 {
            wrote.had.extend(b.wrote.iter().map(|f| (rel, b.id.clone(), f.to_ascii_lowercase())));
        }
    }
    for (w, path) in list {
        if w == What::Asset {
            if to.setups.contains(&path.to_ascii_lowercase()) || !own_file(path, &game) {
                done.refused += 1;
                continue;
            }
            match read(path, Some(&to.gdir.join(path))) {
                Ok(_) => {
                    wrote.restored.insert(path.to_ascii_lowercase());
                    done.restored += 1;
                }
                Err(why) => done.failed.push(format!("{path} ({why})")),
            }
            continue;
        }
        let r = read(path, None).and_then(|bytes| match w {
            What::Logic => {
                logic = logic_lines(&crate::rcon::latin1(&bytes));
                Ok(())
            }
            What::Graph | What::Shared => {
                let g = parse_graph(path, &bytes)?;
                if w == What::Graph {
                    match studio::restore_graph(&to.dirs.graphs, &g)? {
                        studio::RestoredGraph::Kept => done.notes.push(Msg::new("backup.graphYoursKept", "{{name}} is different in Game Mode Studio here, so yours was kept.").arg("name", &g.mode.name).en()),
                        studio::RestoredGraph::Beside(id) => {
                            done.notes.push(Msg::new("backup.graphBeside", "{{name}} is different in Game Mode Studio here. Yours was kept, and the backup's is next to it as {{id}}.").arg("name", &g.mode.name).arg("id", &id).en());
                            under.push((g.mode.id.clone(), id));
                        }
                        studio::RestoredGraph::Restored | studio::RestoredGraph::Same => {}
                    }
                }
                graphs.push((w, g, bytes));
                Ok(())
            }
            What::Snippet | What::Library => {
                let check: fn(&Value) -> Result<(), String> = if w == What::Snippet { studio::check_snippet } else { studio::check_library_item };
                let dir = if w == What::Snippet { &to.dirs.snippets } else { &to.dirs.library };
                let v: Value = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
                check(&v)?;
                let name = path.rsplit('/').next().unwrap_or(path);
                let dest = dir.join(name);
                if dest.exists() {
                    let mine = std::fs::read(&dest).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok());
                    if mine.as_ref() != Some(&v) {
                        done.notes.push(Msg::new("backup.graphYoursKept", "{{name}} is different in Game Mode Studio here, so yours was kept.").arg("name", v["name"].as_str().unwrap_or(name)).en());
                    }
                    return Ok(());
                }
                std::fs::create_dir_all(dir).and_then(|_| crate::sys::write_atomic(&dest, &bytes)).map_err(|e| e.to_string())
            }
            What::Plugin => restore_source(&to.dirs.plugins, path.rsplit('/').next().unwrap_or(path), &bytes).map(|beside| {
                if let Some(n) = beside {
                    done.notes.push(Msg::new("backup.pluginBeside", "{{name}} is different in Plugin Studio here. Yours was kept, and the backup's is next to it as {{other}}.").arg("name", path.rsplit('/').next().unwrap_or(path)).arg("other", &n).en());
                }
            }),
            What::Modes => {
                modes = serde_json::from_slice::<Vec<String>>(&bytes).map_err(|e| e.to_string())?.into_iter().filter(|m| graph::valid_mode_id(m)).take(128).collect();
                Ok(())
            }
            // Skin Studio: a skin, checked like a skin file you open; one here already is kept
            What::Skin if !to.own_game => Ok(()),
            What::Skin => {
                let v: Value = serde_json::from_slice(&bytes).map_err(|_| Msg::new("backup.notSkin", "it isn't a skin file").en())?;
                let tidy = crate::tools::weaponskins::check_skin(&v)?;
                let name = path.rsplit('/').next().unwrap_or(path);
                let dest = to.dirs.skins.join(name);
                if dest.exists() {
                    let mine = std::fs::read(&dest).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok());
                    if mine.as_ref() != Some(&tidy) {
                        done.notes.push(Msg::new("backup.skinYoursKept", "The skin {{name}} is different in Skin Studio here, so yours was kept.").arg("name", tidy["name"].as_str().unwrap_or(name)).en());
                    }
                    return Ok(());
                }
                std::fs::create_dir_all(&to.dirs.skins).and_then(|_| crate::sys::write_atomic(&dest, serde_json::to_string(&tidy).unwrap_or_default().as_bytes())).map_err(|e| e.to_string())
            }
            // (the player's game's: a server has no notes of its own)
            What::Community if !to.own_game => Ok(()),
            What::Community => restore_note(to, path, &game, &bytes, &graphs),
            What::Values => {
                if bytes.len() > MAX_INI {
                    return Err(Msg::new("backup.notStudioFile", "it isn't a settings file").en());
                }
                let dest = to.gdir.join(path);
                std::fs::create_dir_all(dest.parent().unwrap_or(to.gdir)).and_then(|_| crate::sys::write_atomic(&dest, studio::settings::clean_values(&crate::rcon::latin1(&bytes)).as_bytes())).map_err(|e| e.to_string())
            }
            _ => {
                let (bytes, off) = checked_settings(w, &bytes, to.gdir, &wrote)?;
                let dest = to.gdir.join(path.to_ascii_lowercase());
                crate::safety::before("Backup", "restore a backup", &dest);
                if let Some(d) = dest.parent() {
                    std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
                }
                crate::sys::make_writable(&dest);
                crate::sys::write_atomic(&dest, &bytes).map_err(|e| e.to_string())?;
                if off > 0 {
                    done.notes.push(Msg::plural("backup.studioLinesOff", "{{count}} line in {{file}} named a file that can't be used, so it was turned off.", "{{count}} lines in {{file}} named files that can't be used, so they were turned off.").count(off).arg("file", path.rsplit('/').next().unwrap_or(path)).en());
                }
                Ok(())
            }
        });
        match r {
            Ok(()) => done.restored += usize::from(!matches!(w, What::Logic | What::Modes) && !(matches!(w, What::Community | What::Skin) && !to.own_game)),
            Err(why) => done.failed.push(format!("{path} ({why})")),
        }
    }
    for id in modes {
        // (yours before one of Community's with that id)
        match graphs.iter().find(|(_, g, _)| g.mode.id == id && g.mode.weapon.is_empty()) {
            Some((from, g, _)) => {
                // (R-024: one restored next to yours is checked as that copy, under its own id and
                // uid: the backup's uid is yours, which would find your mode installed)
                let renamed = under.iter().find(|(was, _)| *was == id).map(|(_, now)| now.clone());
                let copy = renamed.as_deref().and_then(|now| studio::read_graph(&to.dirs.graphs, now).ok());
                let g = copy.as_ref().unwrap_or(g);
                if studio::installed(to.gdir, &studio::install_id(to.gdir, g)) {
                    continue;
                }
                let plain = graph::capabilities(g).is_empty() && !graph::has_errors(&graph::validate(g));
                let how = if *from == What::Shared { "community" } else if to.builds_here && plain { "build" } else { "studio" };
                done.to_build.push(ToBuild { id: renamed.unwrap_or(id), name: g.mode.name.clone(), how });
            }
            None if studio::installed(to.gdir, &id) => {}
            None => done.notes.push(Msg::new("backup.modeNoGraph", "The mode {{id}} isn't back: its graph isn't in the backup.").arg("id", &id).en()),
        }
    }
    if !done.to_build.is_empty() {
        let names: Vec<&str> = done.to_build.iter().map(|m| m.name.as_str()).collect();
        done.notes.push(if to.own_game {
            Msg::new("backup.modesToBuild", "These modes have to be built again before you can play them: {{names}}.").arg("names", names.join(", ")).en()
        } else {
            Msg::new("backup.modesToBuildServer", "These modes have to be built again on this computer, then added to the server again: {{names}}.").arg("names", names.join(", ")).en()
        });
    }
    for l in &logic {
        if let Err(why) = restore_logic(to, l, &graphs) {
            done.notes.push(Msg::new("backup.logicNotBack", "{{weapon}}'s own logic isn't back: {{reason}}").arg("weapon", &l.1).arg("reason", &why).en());
        }
    }
    done
}

/// A plugin's source back in My plugins. One that's there already is never written over: a
/// different one goes next to it, under the name returned. (Source only: nothing here is built.)
fn restore_source(dir: &Path, name: &str, bytes: &[u8]) -> Result<Option<String>, String> {
    if bytes.len() > MAX_SOURCE || bytes.contains(&0) {
        return Err(Msg::new("backup.notSource", "it isn't a plugin's source").en());
    }
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let (stem, ext) = name.rsplit_once('.').unwrap_or((name, "sma"));
    for n in 1..1000 {
        let try_name = if n == 1 { name.to_string() } else { format!("{}_{n}.{ext}", &stem[..stem.len().min(50)]) };
        let p = dir.join(&try_name);
        if !p.exists() {
            crate::sys::write_atomic(&p, bytes).map_err(|e| e.to_string())?;
            return Ok((n > 1).then_some(try_name));
        }
        if std::fs::read(&p).is_ok_and(|b| b == bytes) {
            return Ok(None);
        }
    }
    Ok(None)
}

/// The note of something installed from Community, so Update and Remove work: checked
/// (communitylib::note_from_backup), never over one that's here, and only with the creation
/// itself restored too (a weapon's, class's or creature's block; a mode's graph).
fn restore_note(to: &Place, path: &str, game: &str, bytes: &[u8], graphs: &[(What, graph::Graph, Vec<u8>)]) -> Result<(), String> {
    use crate::tools::community::Kind;
    let key = path.rsplit('/').next().and_then(|n| n.strip_suffix(".json")).unwrap_or("");
    let mut it = communitylib::note_from_backup(key, game, bytes).ok_or_else(|| Msg::new("backup.noteUnusable", "it can't be used").en())?;
    if communitylib::load(&to.dirs.community, it.model, it.gb).is_some() {
        return Ok(());
    }
    // a mode or map is one creation's: a note can't claim what another one here has
    let others = communitylib::load_all(&to.dirs.community);
    if !it.mode.is_empty() && (others.iter().any(|o| o.mode == it.mode) || studio::installed(to.gdir, &it.mode)) {
        return Err(Msg::new("backup.noteTaken", "the mode {{id}} here is something else's").arg("id", &it.mode).en());
    }
    it.maps.retain(|m| !others.iter().any(|o| o.maps.iter().any(|x| x.eq_ignore_ascii_case(m))));
    let missing = || Msg::new("backup.noteMissing", "what it's for isn't here: get it again in Community").en();
    let block = |rel: &str| cp::split_blocks(&crate::sys::read_game_text(&to.gdir.join(rel)).unwrap_or_default()).1.iter().any(|b| b.id == key);
    let here = match it.kind {
        Kind::Weapon => block(weapons::FILE_REL),
        Kind::Class => block(classes::FILE_REL),
        Kind::Creature => block(creatures::FILE_REL),
        // (Practice: drills aren't in backups, so the drill has to be here already)
        Kind::Drill => crate::tools::drillkind::is_here(key),
        // (Remove takes the mode out: never one that's the player's own)
        Kind::Mode => {
            let g = graphs.iter().find(|(w, g, _)| *w == What::Shared && g.mode.id == it.mode && g.mode.weapon.is_empty()).filter(|_| !to.dirs.graphs.join(format!("{}.graph.json", it.mode)).exists());
            let Some((_, _, b)) = g else { return Err(missing()) };
            let dir = to.dirs.community.join(key);
            std::fs::create_dir_all(&dir).and_then(|_| crate::sys::write_atomic(&dir.join(format!("{}.graph.json", it.mode)), b)).map_err(|e| e.to_string())?;
            true
        }
        // (maps, sprays and textures: the store's own records say what Remove takes out)
        _ => true,
    };
    if !here {
        return Err(missing());
    }
    communitylib::save(&to.dirs.community, &it)
}

/// A graph from a backup: one the Studio reads, named as its file is.
fn parse_graph(path: &str, bytes: &[u8]) -> Result<graph::Graph, String> {
    let text = std::str::from_utf8(bytes).map_err(|e| e.to_string())?;
    let g = graph::parse(text)?;
    let id = path.rsplit('/').next().and_then(|n| n.strip_suffix(".graph.json")).unwrap_or("");
    if g.mode.id != id || !graph::valid_mode_id(id) {
        return Err(Msg::new("tools.studio.graph.isntGameModeStudio", "That isn't a Game Mode Studio graph.").en());
    }
    Ok(g)
}

/// A weapon's logic, built here from the backup's graph (never its compiled plugin, unless the
/// person let that in and there's no graph).
fn restore_logic(to: &Place, (plugin, weapon, uid): &(String, String, String), graphs: &[(What, graph::Graph, Vec<u8>)]) -> Result<(), String> {
    let text = crate::sys::read_game_text(&to.gdir.join(weapons::FILE_REL)).unwrap_or_default();
    let (own, shared) = weapons::split(&text);
    if !own.iter().chain(shared.iter().map(|(w, _)| w)).any(|w| w.name == *weapon) {
        return Err(Msg::new("backup.logicNoWeapon", "that weapon isn't here.").en());
    }
    let id = weaponkind::logic_id(weapon);
    let Some((from, g, bytes)) = graphs.iter().find(|(_, g, _)| g.mode.weapon == *weapon && g.mode.id == id) else {
        if to.plugins.contains(plugin) && to.gdir.join("addons/amxmodx/plugins").join(format!("{plugin}.amxx")).is_file() {
            return studio::register_weapon_logic(&to.gdir.join("addons/amxmodx/configs"), weapon, if uid == "-" { "" } else { uid.as_str() }, &id, plugin);
        }
        return Err(Msg::new("backup.logicNoGraph", "its graph isn't in the backup, and its compiled plugin was left out.").en());
    };
    // what a shared weapon's logic needs the person's yes for isn't built by a restore either
    if !graph::capabilities(g).is_empty() {
        return Err(Msg::new("backup.logicAsks", "it runs commands or other plugins, which a backup can't bring by itself. Open it in Game Mode Studio and build it there, or get the weapon again in Community.").en());
    }
    if graph::has_errors(&graph::validate(g)) {
        return Err(Msg::new("backup.logicProblems", "its graph has problems. Fix them in Game Mode Studio and build it there.").en());
    }
    (to.build)(g)?;
    // (a Community weapon's: kept where Remix and the next backup look for it)
    if let Some((_, block)) = shared.iter().find(|(w, b)| *from == What::Shared && w.name == *weapon && communitylib::parse_key(b).is_some()) {
        let dest = to.dirs.community.join(block).join(format!("{id}.graph.json"));
        if !dest.exists() {
            let _ = dest.parent().map(std::fs::create_dir_all);
            let _ = crate::sys::write_atomic(&dest, bytes);
        }
    }
    Ok(())
}

/// A studio's settings file from a backup, checked the way the studio checks it: its own text as
/// it was, except that lines naming files it couldn't save are turned into comments (the rest of
/// that weapon, class or creature stays), and that a Community block only claims files it may have
/// written (`wrote`: removing the block takes those away). Returns the file and how many lines
/// were turned off.
fn checked_settings(w: What, bytes: &[u8], gdir: &Path, wrote: &Wrote) -> Result<(Vec<u8>, usize), String> {
    if bytes.len() > MAX_INI || bytes.contains(&0) {
        return Err(Msg::new("backup.notStudioFile", "it isn't a settings file").en());
    }
    if !matches!(w, What::Weapons | What::Classes | What::Creatures) {
        return Ok((bytes.to_vec(), 0));
    }
    let game = gdir.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let known = if w == What::Classes { classes::weapon_names(gdir) } else { vec![] };
    let (user, mut blocks) = cp::split_blocks(&crate::sys::game_text(bytes));
    let (user, mut off) = turn_off(&user, &bad_keys(w, &user, &known));
    let mut claims = false;
    for b in &mut blocks {
        let (body, n) = turn_off(&b.body, &bad_keys(w, &b.body, &known));
        b.body = body;
        off += n;
        let had = (b.files.len(), b.wrote.len(), b.npc.len());
        b.files.retain(|f| own_file(f, &game));
        b.npc.retain(|f| own_file(f, &game));
        let id = &b.id;
        b.wrote.retain(|f| own_file(f, &game) && wrote.trusted(w, id, f));
        claims |= had != (b.files.len(), b.wrote.len(), b.npc.len());
    }
    if off == 0 && !claims {
        return Ok((bytes.to_vec(), 0));
    }
    let note = match w {
        What::Weapons => "(shared weapons: Loner-Strike",
        What::Classes => "(shared classes: Loner-Strike",
        _ => "(shared creatures: Loner-Strike",
    };
    let text = cp::join_blocks(&user, &blocks).replace("(shared creatures: Loner-Strike", note);
    Ok((crate::sys::game_bytes(&text), off))
}

/// The files a restored block may say it wrote.
#[derive(Default)]
struct Wrote {
    /// (the settings file, the block, a file it said it wrote) before the restore
    had: HashSet<(&'static str, String, String)>,
    restored: HashSet<String>,
}

impl Wrote {
    fn trusted(&self, w: What, block: &str, file: &str) -> bool {
        let rel = match w {
            What::Weapons => weapons::FILE_REL,
            What::Classes => classes::FILE_REL,
            _ => creatures::FILE_REL,
        };
        let file = file.to_ascii_lowercase();
        self.restored.contains(&file) || self.had.contains(&(rel, block.to_string(), file))
    }
}

/// The (section, key) of each value the studio's own check refuses for the file it names.
fn bad_keys(w: What, text: &str, known: &[String]) -> BTreeSet<(String, String)> {
    let names_file = |f: &str| ["model", "snd_", "proj_model", "hud", "fx_"].iter().any(|p| f.starts_with(p)) || f.ends_with("_snd") || f.ends_with("_fx");
    let problems: Vec<(String, String)> = match w {
        What::Weapons => weapons::check(&weapons::parse(text)).into_iter().filter(|p| p.error).map(|p| (p.at, p.field)).collect(),
        What::Classes => classes::check(&classes::parse(text), known).into_iter().filter(|p| p.error).map(|p| (p.at, p.field)).collect(),
        _ => {
            let types: Vec<creatures::Creature> = creatures::resolve(&creatures::Doc::parse(text)).into_iter().filter(|r| r.in_file).map(|r| r.t).collect();
            creatures::check(&types).into_iter().filter(|p| p.error).map(|p| (p.at, p.field)).collect()
        }
    };
    problems.into_iter().map(|(at, f)| (at.to_ascii_lowercase(), f.to_ascii_lowercase())).filter(|(_, f)| names_file(f)).collect()
}

fn turn_off(text: &str, bad: &BTreeSet<(String, String)>) -> (String, usize) {
    if bad.is_empty() {
        return (text.to_string(), 0);
    }
    let (mut out, mut n, mut section) = (String::with_capacity(text.len()), 0, String::new());
    for line in text.split_inclusive('\n') {
        let t = line.trim();
        if let Some(r) = t.strip_prefix('[') {
            section = r.split(']').next().unwrap_or("").trim().to_ascii_lowercase();
        } else if let Some((k, _)) = t.split_once('=') {
            if bad.contains(&(section.clone(), k.trim().to_ascii_lowercase())) {
                out.push_str("; ");
                n += 1;
            }
        }
        out.push_str(line);
    }
    (out, n)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn put(root: &Path, rel: &str, body: &str) {
        let p = root.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, body).unwrap();
    }

    fn temp(name: &str) -> PathBuf {
        crate::sys::make_temp_dir(&std::env::temp_dir(), &format!("ls-creations-{name}-")).unwrap()
    }

    fn dirs(root: &Path) -> Dirs {
        Dirs { graphs: root.join("graphs"), snippets: root.join("snippets"), library: root.join("library"), community: root.join("community"), plugins: root.join("plugins"), skins: root.join("skins") }
    }

    /// Restores files given as text.
    fn run(gdir: &Path, d: &Dirs, plugins: &[&str], files: &[(&str, &str)], build: &dyn Fn(&graph::Graph) -> Result<(), String>) -> Done {
        let setups: HashSet<String> = ["models/mode/zombie.mdl".to_string()].into();
        let plugins: HashSet<String> = plugins.iter().map(|p| p.to_string()).collect();
        let paths: Vec<&str> = files.iter().map(|(p, _)| *p).collect();
        restore(&Place { gdir, dirs: d, own_game: true, builds_here: true, setups: &setups, plugins: &plugins, build }, &paths, &mut |path, dest| {
            let body = files.iter().find(|(p, _)| *p == path).unwrap().1.as_bytes().to_vec();
            if let Some(dest) = dest {
                std::fs::create_dir_all(dest.parent().unwrap()).unwrap();
                std::fs::write(dest, &body).unwrap();
            }
            Ok(body)
        })
    }

    #[test]
    fn skins_go_in_backups_and_come_back() {
        let root = temp("skins");
        let (gdir, d) = (root.join("cstrike"), dirs(&root.join("app")));
        std::fs::create_dir_all(&gdir).unwrap();
        // a tiny skin file (one 2×2 texture)
        let png = format!("data:image/png;base64,{}", base64::Engine::encode(&base64::engine::general_purpose::STANDARD, crate::goldsrc::png(2, 2, &[255, 95, 184, 255].repeat(4), true).unwrap()));
        let skin = json!({"format": "loner-strike-skin", "version": 1, "name": "Pink AK", "weapon": "ak47", "dither": true, "created": 5, "game": "cstrike",
            "models": [{"slot": "v", "path": "models/v_ak47.mdl", "textures": [{"index": 0, "name": "wood.bmp", "width": 2, "height": 2, "masked": false, "png": png}]}]});
        put(&d.skins, "pink-ak-1.lsskin", &skin.to_string());
        put(&d.skins, "../evil.lsskin", "{}");
        // backed up with the player's own game, not a server's
        let s = studio_files(&gdir, true, &d);
        let files: Vec<&str> = s.files.iter().map(|(p, _)| p.as_str()).filter(|p| p.starts_with("studio/skins/")).collect();
        assert_eq!(files, vec!["studio/skins/pink-ak-1.lsskin"]);
        assert_eq!(what("studio/skins/pink-ak-1.lsskin"), Some(What::Skin));
        for bad in ["studio/skins/../x.lsskin", "studio/skins/x.mdl", "studio/skins/a b.lsskin"] {
            assert_eq!(what(bad), None, "{bad}");
        }
        assert!(!studio_files(&gdir, false, &d).files.iter().any(|(p, _)| p.starts_with("studio/skins/")));
        // restored onto a computer without it: back in Skin Studio, checked like an opened file
        let (gdir2, d2) = (root.join("b/cstrike"), dirs(&root.join("b/app")));
        std::fs::create_dir_all(&gdir2).unwrap();
        let body = skin.to_string();
        let done = run(&gdir2, &d2, &[], &[("studio/skins/pink-ak-1.lsskin", body.as_str())], &|_| Ok(()));
        assert!(done.failed.is_empty(), "{:?}", done.failed);
        let back: Value = serde_json::from_slice(&std::fs::read(d2.skins.join("pink-ak-1.lsskin")).unwrap()).unwrap();
        assert_eq!(back["name"], "Pink AK");
        // a damaged or hostile one fails and writes nothing; one here already is kept
        let bad = skin.to_string().replace("models/v_ak47.mdl", "../../hl.exe");
        let done = run(&gdir2, &d2, &[], &[("studio/skins/other-1.lsskin", bad.as_str())], &|_| Ok(()));
        assert_eq!(done.failed.len(), 1);
        assert!(!d2.skins.join("other-1.lsskin").exists());
        let changed = skin.to_string().replace("Pink AK", "Blue AK");
        let done = run(&gdir2, &d2, &[], &[("studio/skins/pink-ak-1.lsskin", changed.as_str())], &|_| Ok(()));
        assert!(done.notes.iter().any(|n| n.contains("yours was kept")), "{:?}", done.notes);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn only_the_studios_own_files() {
        for (p, w) in [
            (weapons::FILE_REL, What::Weapons),
            ("addons/amxmodx/configs/gamemodes/mymode.weapons.ini", What::ModeList),
            ("addons/amxmodx/configs/gamemodes/waves.ini", What::Waves),
            (LOGIC, What::Logic),
            ("studio/graphs/my_mode.graph.json", What::Graph),
            ("models/mine/x.mdl", What::Asset),
            ("sprites/weapon_lsw_plasma.txt", What::Asset),
        ] {
            assert_eq!(what(p), Some(w), "{p}");
        }
        for p in [
            "addons/amxmodx/configs/plugins.ini",
            "addons/amxmodx/configs/plugins-x.ini",
            "addons/amxmodx/configs/gamemodes/modes.ini",
            "addons/amxmodx/configs/gamemodes/classic.plugins.ini",
            "addons/amxmodx/configs/gamemodes/../users.weapons.ini",
            "addons/amxmodx/configs/gamemodes/a/b.weapons.ini",
            "addons/amxmodx/plugins/studio_lsw_x.amxx",
            "studio/graphs/../x.graph.json",
            "studio/graphs/x.amxx",
            "studio/other/my_mode.graph.json",
            "studio/plugins/x.amxx",
            "studio/plugins/../x.sma",
            "studio/community/mod-01.json",
            "addons/amxmodx/data/studio_settings/../x.cfg",
            "addons/amxmodx/data/studio_settings/x.ini",
            "models/../server.cfg",
            "models/x.dll",
            "server.cfg",
        ] {
            assert_eq!(what(p), None, "{p}");
        }
    }

    /// A list of logic plugins can't name any other plugin.
    #[test]
    fn a_logic_list_only_names_its_weapons_plugins() {
        let l = logic_lines("; x\nadmin.amxx\nevil.amxx ; weapon plasma uid -\nstudio_lsw_plasma.amxx ; weapon plasma uid u-1\nstudio_lsw_disc.amxx ; weapon plasma uid -\n../x.amxx ; weapon x uid -\n");
        assert_eq!(l, vec![("studio_lsw_plasma".to_string(), "plasma".to_string(), "u-1".to_string())]);
    }

    /// A hostile backup: files it can't use are turned off, the rest of the work stays, and nothing
    /// of the game's or setup's is written over or claimed.
    #[test]
    fn a_backups_files_are_checked() {
        let root = temp("hostile");
        let g = root.join("cstrike");
        let ini = "; mine\n[plasma]\nname = Плазма\ndamage = 44\nmodel_v = models/../../../x.mdl\nsnd_fire = mine/ok.wav\n; >>> from mod-7 (shared weapons: Loner-Strike adds and removes this block)\n; types: gb7_laser\n; files: models/lsw/gb7/v.mdl\n; wrote: models/lsw/gb7/v.mdl models/v_ak47.mdl models/people/own.mdl ../server.cfg\n[gb7_laser]\nname = Laser\nmodel_v = models/lsw/gb7/v.mdl\n; <<< end mod-7\n";
        let files = [
            (weapons::FILE_REL, ini),
            (classes::FILE_REL, "[scout]\nname = Scout\0"),
            ("models/v_ak47.mdl", "not valve's"),
            ("models/mode/zombie.mdl", "not setup's"),
            ("models/mine/ok.mdl", "mine"),
            ("models/lsw/gb7/v.mdl", "laser"),
            ("studio/graphs/my_mode.graph.json", "{\"schema\": \"else\"}"),
            (LOGIC, "evil.amxx\nstudio_lsw_plasma.amxx ; weapon plasma uid -\n"),
        ];
        let d = run(&g, &dirs(&root), &[], &files, &|_| panic!("nothing to build"));
        let text = std::fs::read_to_string(g.join(weapons::FILE_REL)).unwrap();
        assert!(text.contains("name = Плазма\ndamage = 44\n; model_v = models/../../../x.mdl\nsnd_fire = mine/ok.wav\n"), "{text}");
        assert!(text.contains("; wrote: models/lsw/gb7/v.mdl\n") && text.contains("(shared weapons:"), "{text}");
        assert_eq!(weapons::every(&g).len(), 2);
        assert!(!g.join("models/v_ak47.mdl").exists() && !g.join("models/mode/zombie.mdl").exists() && g.join("models/mine/ok.mdl").exists());
        assert_eq!(d.refused, 2);
        assert_eq!(d.failed.len(), 2, "{:?}", d.failed);
        assert!(!g.join(classes::FILE_REL).exists() && !g.join(LOGIC).exists());
        assert!(d.notes.iter().any(|n| n.contains("plasma's own logic")), "{:?}", d.notes);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Removing a restored Community creation only deletes what the restore put there, or what that
    /// creation had put there before.
    #[test]
    fn a_block_only_claims_its_own_files() {
        let root = temp("claims");
        let g = root.join("cstrike");
        let block = |id: &str, wrote: &str| format!("; >>> from {id} (shared weapons: Loner-Strike adds and removes this block)\n; types: gb7_laser\n; wrote: {wrote}\n[gb7_laser]\nname = Laser\n; <<< end {id}\n");
        put(&g, weapons::FILE_REL, &block("mod-7", "models/lsw/gb7/old.mdl"));
        for f in ["models/lsw/gb7/old.mdl", "models/people/own.mdl"] {
            put(&g, f, "x");
        }
        let claimed = |id: &str, with: &[(&str, &str)]| {
            let text = block(id, "models/lsw/gb7/old.mdl models/lsw/gb7/new.mdl models/people/own.mdl");
            let files: Vec<(&str, &str)> = [(weapons::FILE_REL, text.as_str())].into_iter().chain(with.iter().copied()).collect();
            let d = run(&g, &dirs(&root), &[], &files, &|_| Ok(()));
            assert!(d.failed.is_empty() && d.notes.is_empty(), "{d:?}");
            cp::split_blocks(&std::fs::read_to_string(g.join(weapons::FILE_REL)).unwrap()).1.remove(0).wrote
        };
        // another creation's claim to what mod-7 wrote
        let before = std::fs::read(g.join(weapons::FILE_REL)).unwrap();
        assert!(claimed("mod-8", &[]).is_empty());
        std::fs::write(g.join(weapons::FILE_REL), before).unwrap();
        // its own, and what's just been restored
        assert_eq!(claimed("mod-7", &[("models/lsw/gb7/new.mdl", "n")]), ["models/lsw/gb7/old.mdl", "models/lsw/gb7/new.mdl"]);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_good_file_is_restored_byte_for_byte() {
        let root = temp("same");
        let g = root.join("cstrike");
        // (a block in the middle, Windows line ends, a key the app doesn't know)
        let ini = "; >>> from mod-7 (shared weapons: Loner-Strike adds and removes this block)\r\n; types: gb7_laser\r\n[gb7_laser]\r\nname = Laser\r\n; <<< end mod-7\r\n[plasma]\r\nname = Café\r\nmystery = 1\r\n";
        run(&g, &dirs(&root), &[], &[(weapons::FILE_REL, ini)], &|_| Ok(()));
        assert_eq!(std::fs::read_to_string(g.join(weapons::FILE_REL)).unwrap(), ini);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A weapon's logic goes along as its graph, and is built again where it's restored.
    #[test]
    fn logic_is_built_from_its_graph() {
        let root = temp("logic");
        let (a, b) = (root.join("a/cstrike"), root.join("b/cstrike"));
        let (da, db) = (dirs(&root.join("app-a")), dirs(&root.join("app-b")));
        let list = "studio_lsw_plasma.amxx ; weapon plasma uid -\n";
        let ini = "[plasma]\nname = Plasma\n";
        put(&a, weapons::FILE_REL, ini);
        put(&a, LOGIC, list);
        // its graph is gone: the plugin is all there is
        assert_eq!(studio_files(&a, false, &da).compiled, vec!["studio_lsw_plasma".to_string()]);
        let g = graph::from_value(weapons::template_logic("shock_rifle", "plasma").unwrap()).unwrap();
        assert_eq!(studio::restore_graph(&da.graphs, &g).unwrap(), studio::RestoredGraph::Restored);
        let s = studio_files(&a, false, &da);
        assert!(s.compiled.is_empty());
        let (path, bytes) = &s.files[0];
        assert_eq!((path.as_str(), s.files.len()), ("studio/graphs/lsw_plasma.graph.json", 1));
        let text = String::from_utf8(bytes.clone()).unwrap();

        let built = std::cell::RefCell::new(Vec::new());
        let build = |g: &graph::Graph| {
            built.borrow_mut().push(g.mode.weapon.clone());
            Ok(())
        };
        let files = [(weapons::FILE_REL, ini), (LOGIC, list), (path.as_str(), text.as_str())];
        let d = run(&b, &db, &[], &files, &build);
        assert!(d.failed.is_empty() && d.notes.is_empty(), "{d:?}");
        assert_eq!(*built.borrow(), vec!["plasma".to_string()]);
        assert!(db.graphs.join("lsw_plasma.graph.json").is_file());
        assert!(!b.join(LOGIC).exists(), "the list is only ever written by a build");
        // one that runs commands waits for the person, in the Studio
        let mut v: Value = serde_json::from_str(&text).unwrap();
        v["nodes"].as_array_mut().unwrap().push(json!({"id": "x", "type": "game.run_command", "pos": {"x": 0, "y": 0}, "params": {}}));
        let risky = v.to_string();
        let d = run(&b, &dirs(&root.join("app-c")), &[], &[(weapons::FILE_REL, ini), (LOGIC, list), (path.as_str(), risky.as_str())], &|_| panic!("built"));
        assert_eq!(d.notes.len(), 1, "{d:?}");
        // without its graph: only a plugin the person let in is listed
        std::fs::create_dir_all(b.join("addons/amxmodx/configs")).unwrap();
        put(&b, "addons/amxmodx/plugins/studio_lsw_plasma.amxx", "x");
        run(&b, &db, &[], &files[..2], &build);
        assert!(!b.join(LOGIC).exists());
        run(&b, &db, &["studio_lsw_plasma"], &files[..2], &build);
        assert!(std::fs::read_to_string(b.join(LOGIC)).unwrap().contains("studio_lsw_plasma.amxx ; weapon plasma uid -"));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A graph that's here is never written over by a backup's.
    #[test]
    fn graphs_here_are_kept() {
        let root = temp("graphs");
        let mut g = graph::from_value(weapons::template_logic("shock_rifle", "plasma").unwrap()).unwrap();
        g.mode.id = "my_mode".into();
        g.mode.weapon.clear();
        g.mode.uid = graph::new_uid();
        assert_eq!(studio::restore_graph(&root, &g).unwrap(), studio::RestoredGraph::Restored);
        assert_eq!(studio::restore_graph(&root, &g).unwrap(), studio::RestoredGraph::Same);
        let mine = std::fs::read(root.join("my_mode.graph.json")).unwrap();
        g.mode.name = "Older".into();
        assert_eq!(studio::restore_graph(&root, &g).unwrap(), studio::RestoredGraph::Beside("my_mode_2".into()));
        // (R-024: the copy is a mode of its own, so building it never installs over yours)
        let uid_of = |id: &str| serde_json::from_slice::<Value>(&std::fs::read(root.join(format!("{id}.graph.json"))).unwrap()).unwrap()["mode"]["uid"].as_str().unwrap_or("").to_string();
        assert!(graph::valid_uid(&uid_of("my_mode_2")), "{}", uid_of("my_mode_2"));
        assert_ne!(uid_of("my_mode_2"), uid_of("my_mode"));
        assert_eq!(studio::restore_graph(&root, &g).unwrap(), studio::RestoredGraph::Same, "restored twice: once");
        assert_eq!(std::fs::read(root.join("my_mode.graph.json")).unwrap(), mine);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Plugin Studio's sources, a host's mode settings, Community's notes and the modes to build,
    /// from one computer to an empty one.
    #[test]
    fn the_rest_of_the_studios_comes_along() {
        use crate::tools::community::{Kind, Model};
        let root = temp("rest");
        let (a, b) = (root.join("a/cstrike"), root.join("b/cstrike"));
        let (da, db) = (dirs(&root.join("app-a")), dirs(&root.join("app-b")));
        let gm = "addons/amxmodx/configs/gamemodes";
        put(&da.plugins, "hello.sma", "// Привет\n");
        put(&da.plugins, "hello.amxx", "compiled");
        put(&a, "addons/amxmodx/data/studio_settings/my_mode.cfg", "// this server's values for the mode's settings (the app and the admin menu write it; read, never run)\nlsm_my_mode_speed \"2.5\"\n");
        put(&a, &format!("{gm}/modes.ini"), "my_mode  \"Mine\"  \"\"  \"\"  \"\"\nrisky  \"Risky\"  \"\"  \"\"  \"\"\n");
        put(&a, weapons::FILE_REL, "; >>> from mod-7 (shared weapons: Loner-Strike adds and removes this block)\n; types: gb7_laser\n[gb7_laser]\nname = Laser\n; <<< end mod-7\n");
        for id in ["my_mode", "risky", "unbuilt"] {
            let mut v = json!({"schema": graph::SCHEMA, "version": graph::VERSION, "mode": {"id": id, "name": id}, "nodes": [], "edges": []});
            if id == "risky" {
                v["nodes"] = json!([{"id": "x", "type": "game.run_command", "pos": {"x": 0, "y": 0}, "params": {}}]);
            }
            studio::restore_graph(&da.graphs, &graph::from_value(v).unwrap()).unwrap();
            if id != "unbuilt" {
                put(&a, &format!("{gm}/{id}.plugins.ini"), &format!("studio_{id}.amxx\n"));
            }
        }
        let laser = communitylib::Installed { kind: Kind::Weapon, model: Model::Mod, gb: 7, file: 9, name: "Laser".into(), game: "cstrike".into(), previous_file: 4, owner_id: 55, ..Default::default() };
        communitylib::save(&da.community, &laser).unwrap();
        let gone = communitylib::Installed { gb: 8, name: "Gone".into(), ..laser.clone() };
        communitylib::save(&da.community, &gone).unwrap();

        let packed = studio_files(&a, true, &da);
        let mut files: Vec<(String, String)> = packed.files.iter().map(|(p, b)| (p.clone(), String::from_utf8(b.clone()).unwrap())).collect();
        files.extend(settings_files(&a).into_iter().map(|p| (p.clone(), std::fs::read_to_string(a.join(&p)).unwrap())));
        assert!(files.iter().all(|(p, _)| what(p).is_some()) && !files.iter().any(|(p, _)| p.ends_with(".amxx")), "{files:?}");
        let given: Vec<(&str, &str)> = files.iter().map(|(p, t)| (p.as_str(), t.as_str())).collect();
        let d = run(&b, &db, &[], &given, &|_| Ok(()));
        for rel in ["addons/amxmodx/data/studio_settings/my_mode.cfg", weapons::FILE_REL] {
            assert_eq!(std::fs::read(a.join(rel)).unwrap(), std::fs::read(b.join(rel)).unwrap(), "{rel}");
        }
        assert_eq!(std::fs::read(da.plugins.join("hello.sma")).unwrap(), std::fs::read(db.plugins.join("hello.sma")).unwrap());
        assert!(!db.plugins.join("hello.amxx").exists());
        // the modes that were playable, and only those; the one that runs commands isn't a click
        let hows: Vec<(&str, &str)> = d.to_build.iter().map(|m| (m.id.as_str(), m.how)).collect();
        assert!(hows.len() == 2 && hows.contains(&("risky", "studio")) && hows.iter().any(|(id, _)| *id == "my_mode"), "{hows:?}");
        assert!(d.notes.iter().any(|n| n.contains("my_mode") && n.contains("built again")), "{:?}", d.notes);
        // Community: the weapon that's back can be updated and removed; the one that isn't, isn't listed
        let note = communitylib::load(&db.community, Model::Mod, 7).unwrap();
        assert_eq!((note.file, note.previous_file, note.owner_id), (9, 0, 0));
        assert!(communitylib::load(&db.community, Model::Mod, 8).is_none());
        // again, with a different plugin here: both kept
        put(&db.plugins, "hello.sma", "// mine\n");
        run(&b, &db, &[], &given, &|_| Ok(()));
        run(&b, &db, &[], &given, &|_| Ok(()));
        assert_eq!(std::fs::read_to_string(db.plugins.join("hello.sma")).unwrap(), "// mine\n");
        assert_eq!(std::fs::read_to_string(db.plugins.join("hello_2.sma")).unwrap(), "// Привет\n");
        assert!(!db.plugins.join("hello_3.sma").exists());
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A note can't take another creation's mode or map, so removing it can't remove theirs.
    #[test]
    fn a_note_cant_claim_anothers_mode() {
        use crate::tools::community::Kind;
        let root = temp("notes");
        let (g, d) = (root.join("cstrike"), dirs(&root.join("app")));
        let item = |gb: i64, kind: Kind, mode: &str, map: &str| communitylib::Installed { kind, gb, name: format!("n{gb}"), game: "cstrike".into(), mode: mode.into(), maps: if map.is_empty() { vec![] } else { vec![map.into()] }, ..Default::default() };
        communitylib::save(&d.community, &item(1, Kind::Mode, "lava", "")).unwrap();
        communitylib::save(&d.community, &item(2, Kind::Map, "", "de_Lonely")).unwrap();
        let graph = |id: &str| json!({"schema": graph::SCHEMA, "version": graph::VERSION, "mode": {"id": id, "name": id}, "nodes": [], "edges": []}).to_string();
        let note = |i: &communitylib::Installed| serde_json::to_string(i).unwrap();
        let (lava, fresh, map) = (item(91, Kind::Mode, "lava", ""), item(92, Kind::Mode, "fresh", ""), item(93, Kind::Map, "", "de_lonely"));
        let built = item(94, Kind::Mode, "built", "");
        put(&g, "addons/amxmodx/configs/gamemodes/modes.ini", "built  \"Built\"  \"\"  \"\"  \"\"\n");
        put(&g, "addons/amxmodx/configs/gamemodes/built.plugins.ini", "studio_built.amxx\n");
        let texts = [
            ("studio/shared/lava.graph.json", graph("lava")),
            ("studio/shared/fresh.graph.json", graph("fresh")),
            ("studio/shared/built.graph.json", graph("built")),
            ("studio/community/mod-91.json", note(&lava)),
            ("studio/community/mod-92.json", note(&fresh)),
            ("studio/community/mod-93.json", note(&map)),
            ("studio/community/mod-94.json", note(&built)),
        ];
        let files: Vec<(&str, &str)> = texts.iter().map(|(p, t)| (*p, t.as_str())).collect();
        let done = run(&g, &d, &[], &files, &|_| Ok(()));
        let has = |gb: i64| communitylib::load(&d.community, Default::default(), gb);
        assert!(has(91).is_none() && has(94).is_none() && has(92).is_some_and(|i| i.mode == "fresh"), "{done:?}");
        assert!(has(93).is_some_and(|i| i.maps.is_empty()));
        assert_eq!(has(1).unwrap().mode, "lava");
        assert_eq!(done.failed.len(), 2, "{done:?}");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn hostile_notes_and_values() {
        let ok = json!({"kind": "weapon", "model": "Mod", "gb": 7, "game": "cstrike", "name": "x", "prefabs": ["mine:a"], "maps": ["de_dust2"], "mode": "classic", "previousFile": 5, "pending": 6});
        let read = |key: &str, v: &Value| communitylib::note_from_backup(key, "cstrike", v.to_string().as_bytes());
        let kind = serde_json::to_value(crate::tools::community::Kind::Weapon).unwrap();
        let model = serde_json::to_value(crate::tools::community::Model::Mod).unwrap();
        let mut good = ok.clone();
        good["kind"] = kind;
        good["model"] = model;
        let it = read("mod-7", &good).unwrap();
        assert!(it.prefabs.is_empty() && it.maps.is_empty() && it.mode.is_empty() && it.previous_file == 0 && it.pending == 0);
        assert!(read("mod-8", &good).is_none() && read("../mod-7", &good).is_none());
        assert_eq!(communitylib::note_from_backup("mod-7", "czero", good.to_string().as_bytes()), None);
        // values: names and numbers only
        let t = studio::settings::clean_values("lsm_a_b \"1\"\nrcon_password \"x\"\nbad;name \"2\"\nexec \"x.cfg\"\n");
        assert!(t.contains("lsm_a_b \"1\"") && !t.contains("rcon") && !t.contains("exec") && !t.contains("bad"), "{t}");
    }
}
