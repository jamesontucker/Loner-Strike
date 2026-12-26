//! Export for any server (2.0): a mode, weapon, class or creature made in the Studios as one zip
//! that installs on a plain ReHLDS / HLDS server with Metamod and AMX Mod X, no Loner-Strike
//! needed. What it has:
//!
//! - `<game>/`: copied into the server's game folder as it is. The compiled plugins and their
//!   sources (`addons/amxmodx/plugins`, `scripting` with our includes), the item's own models,
//!   sounds and sprites, its configs (`configs/plugins-lsx-<name>.ini`, a mode's settings
//!   `configs/lsx/<mode>.cfg`), the in-game text (`data/lang`: Loner-Strike's dictionaries and the
//!   mode's own translations, texts.rs). Nothing in it is a file another export or the server
//!   already has a different use for.
//! - `merge/<game>/`: the shared lists (weapons.ini, classes.ini, creatures.ini, the default
//!   mode's lists, the always-loaded plugin lists). The item's part of each is one marked block
//!   (`; >>> from export.<name>` ... `; <<< end export.<name>`, the app's own block format,
//!   creaturepack.rs), or lines a server needs once. The install scripts put them in, replacing
//!   an older copy of the same block; by hand, copy the file when the server has none, else add
//!   the block (or the missing lines) at the end.
//! - `install.sh`, `install.bat` (+ `install.ps1`), `README.txt` (both systems by hand too),
//!   `fastdl.txt` and `<name>.res` (the files players download), `loner-strike-export.json`.
//!
//! What it bundles of Loner-Strike's own runtime (GPL-3.0, like everything in `plugins/`; the
//! sources come along): the plugins the item runs on (`RUNTIME`): gm_customweapons (custom
//! weapons and items), gm_classes (classes), gm_components (the Studio's components, loot,
//! waves, NPCs), gm_botnav (NPC and bot routes on the nav mesh), with their dictionaries. A small
//! plugin of its own, `lsx_<name>`, says in the server's console and log what's missing (Loner-
//! Strike's ReGameDLL, a runtime plugin) and, for creatures, loads their types as each map starts
//! and gives admins `lsx_spawn`.
//!
//! What it never bundles: the bot brain. Creatures live in Loner-Strike's ReGameDLL (its
//! `ls_creature`), and a mode's bot orders and goals are hints the brain reads: the export says
//! so (`needs`, the README and `lsx_<name>` in the server's log) with where to get it. On a stock
//! ReGameDLL a mode still runs and its bots play as usual; creatures don't spawn. Modes built on
//! Loner-Strike's Jailbreak, Racing or Zombie Escape need those plugins too (said, not bundled).
//!
//!   GET  /api/tools/export/plan?kind=&name=      what the package would have and what the server needs
//!   POST /api/tools/export/standalone {kind, name}  builds it in the exports folder
//!   POST /api/tools/export/reveal {file}          shows it in the file manager

use super::creaturepack as cp;
use super::{blocking, json_answer, Fail};
use crate::i18n::Msg;
use crate::server::Shared;
use axum::extract::{Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub const KINDS: [&str; 4] = ["mode", "weapon", "class", "creature"];

/// Our plugins an export may bundle, in the order they load (gm_customweapons before gm_classes,
/// as setup lists them).
pub const RUNTIME: [&str; 4] = ["gm_components", "gm_botnav", "gm_customweapons", "gm_classes"];

/// The always-loaded list of the bundled runtime (one line each, merged).
const RUNTIME_INI: &str = "addons/amxmodx/configs/plugins-lonerstrike.ini";

/// Loner-Strike's ReGameDLL, for what the bot brain does (setup/foundation.rs REGAMEDLL).
pub const BRAIN_URL: &str = "https://github.com/jamesontucker/ReGameDLL_CS/releases";

/// Shared files: the item's part is a block (or lines) merged into the server's.
const MERGED: [&str; 7] = [
    "addons/amxmodx/configs/gamemodes/weapons.ini",
    "addons/amxmodx/configs/gamemodes/classes.ini",
    "addons/amxmodx/configs/gamemodes/creatures.ini",
    "addons/amxmodx/configs/gamemodes/classic.weapons.ini",
    "addons/amxmodx/configs/gamemodes/classic.classes.ini",
    "addons/amxmodx/configs/plugins-lsw-logic.ini",
    RUNTIME_INI,
];

/// One export at a time (they share the compiler's work folder).
static BUSY: Mutex<()> = Mutex::new(());

#[derive(Debug, Clone, Serialize)]
pub struct Need {
    /// what the server needs
    pub what: String,
    /// "required" (it won't work without), "optional" (part of it works without), "included"
    pub level: &'static str,
    pub why: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

/// What a package has and needs (the dialog shows it before exporting).
#[derive(Debug, Clone, Serialize, Default)]
pub struct Plan {
    pub kind: String,
    pub name: String,
    pub title: String,
    /// the zip's file name
    pub file: String,
    /// the plugins it has (.amxx), the item's own first
    pub plugins: Vec<String>,
    /// Loner-Strike's own plugins in it
    pub runtime: Vec<String>,
    /// models, sounds, sprites and other game files
    pub files: Vec<String>,
    /// settings and lists copied as they are
    pub configs: Vec<String>,
    /// shared lists merged into the server's
    pub merge: Vec<String>,
    /// in-game text (dictionaries)
    pub lang: Vec<String>,
    /// what the files players download are (FastDL)
    pub fastdl: Vec<String>,
    pub needs: Vec<Need>,
    /// what stops the export
    pub blockers: Vec<String>,
    pub notes: Vec<String>,
    /// custom weapons, classes and creature types it carries
    pub weapons: Vec<String>,
    pub classes: Vec<String>,
    pub creatures: Vec<String>,
    /// languages the mode's text is translated into (AMX Mod X codes)
    pub languages: Vec<String>,
}

/// Where the export's files come from: the player's game, the Studio's graphs, and the compiler
/// (None: the plan only, nothing compiled).
pub struct Source<'a> {
    pub game: &'a Path,
    pub game_name: &'a str,
    pub graphs: &'a Path,
    pub compiler: Option<&'a crate::steam::Install>,
    /// where the package is put together (removed after)
    pub work: &'a Path,
}

pub fn exports_dir() -> PathBuf {
    crate::sys::app_dir().join("exports")
}

fn fail(m: Msg) -> String {
    m.en()
}

/// A plain name for files and blocks: small letters, digits and _ (the Studios' names are).
fn safe_name(n: &str) -> Option<String> {
    let ok = !n.is_empty() && n.len() <= 40 && n.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_' || c == b'.');
    (ok && !n.starts_with('.') && !n.contains("..")).then(|| n.to_string())
}

/// The block id the item's lines have in the shared lists.
fn block_id(name: &str) -> String {
    format!("export.{name}")
}

/// The short name of the item's own plugin (`lsx_<name>`, as plugin names go: 31 bytes at most).
fn helper_name(name: &str) -> String {
    let n: String = name.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '_').take(24).collect();
    format!("lsx_{n}")
}

fn write(p: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d).map_err(|e| crate::i18n::Msg::new("backup.couldntWrite", "Couldn't write {{path}} ({{reason}}).").arg("path", p.display()).arg("reason", &e).en())?;
    }
    std::fs::write(p, bytes).map_err(|e| crate::i18n::Msg::new("backup.couldntWrite", "Couldn't write {{path}} ({{reason}}).").arg("path", p.display()).arg("reason", &e).en())
}

/// A plain relative game path (`/`, no `..`, no drive or root, printable) joined under `base`, when
/// what's there resolves inside it (no link out).
fn inside(base: &Path, rel: &str) -> Option<PathBuf> {
    let ok = !rel.is_empty() && rel.len() <= 200 && !rel.starts_with('/') && !rel.contains('\\') && !rel.contains(':') && rel.split('/').all(|p| !p.is_empty() && p != "." && p != "..") && rel.chars().all(|c| !c.is_control());
    if !ok {
        return None;
    }
    let root = std::fs::canonicalize(base).ok()?;
    let p = base.join(rel);
    let mut probe = p.clone();
    while !probe.exists() {
        probe = probe.parent()?.to_path_buf();
    }
    std::fs::canonicalize(&probe).ok()?.starts_with(&root).then_some(p)
}

/// Copies a game file (a plain file inside the game folder, never a link) into the stage.
fn copy_rel(src_game: &Path, stage: &Path, rel: &str) -> Result<bool, String> {
    let (Some(src), Some(dest)) = (inside(src_game, rel), inside(stage, rel)) else { return Ok(false) };
    if !std::fs::symlink_metadata(&src).is_ok_and(|m| m.is_file()) {
        return Ok(false);
    }
    if let Some(d) = dest.parent() {
        std::fs::create_dir_all(d).map_err(|e| crate::i18n::Msg::new("extras.couldntCopy", "Couldn't copy {{path}} ({{reason}}).").arg("path", &rel).arg("reason", &e).en())?;
    }
    std::fs::copy(&src, &dest).map_err(|e| crate::i18n::Msg::new("extras.couldntCopy", "Couldn't copy {{path}} ({{reason}}).").arg("path", &rel).arg("reason", &e).en())?;
    Ok(true)
}

/// A file's path under `root` as the game reads it (`/`, no leading `/`).
fn rel_of(root: &Path, p: &Path) -> String {
    p.strip_prefix(root).unwrap_or(p).components().map(|c| c.as_os_str().to_string_lossy().to_string()).collect::<Vec<_>>().join("/")
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut v: Vec<PathBuf> = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).collect();
    v.sort();
    for p in v {
        if std::fs::symlink_metadata(&p).is_ok_and(|m| m.is_dir()) {
            walk(&p, out);
        } else if p.is_file() {
            out.push(p);
        }
    }
}

/// The game files players download: what's under models, sound, sprites, gfx, maps, overviews.
fn downloaded(rel: &str) -> bool {
    ["models/", "sound/", "sprites/", "gfx/", "maps/", "overviews/"].iter().any(|d| rel.starts_with(d))
}

fn uniq_push(v: &mut Vec<String>, s: String) {
    if !v.iter().any(|x| x.eq_ignore_ascii_case(&s)) {
        v.push(s);
    }
}

// ---- the item's own plugin ----------------------------------------------------------------

/// `lsx_<name>.sma`: says what the server lacks, once a map is running; for creatures, their
/// types are loaded as each map starts and admins get `lsx_spawn <type>`.
pub fn helper_source(plan: &Plan, brain_required: bool, brain_bots: bool) -> String {
    let name = helper_name(&plan.name);
    let title = super::studio::gen::safe_text(&plan.title, 40);
    let mut s = format!(
        "// {name}.sma: made by Loner-Strike's standalone export for \"{}\" ({}).\n// It says in the server's console and log when something this needs isn't there{}.\n#include <amxmodx>\n#include <amxmisc>\n\n",
        super::studio::gen::comment_text(&plan.title),
        plan.kind,
        if plan.creatures.is_empty() { "" } else { ", loads the creature types as each map starts, and gives admins lsx_spawn <type>" }
    );
    if !plan.creatures.is_empty() {
        s.push_str(&format!("new const TYPES[] = {}\n\n", super::studio::gen::pawn_str(&plan.creatures.join(" "))));
        // (as the Studio's modes do: added to ls_creature_precache before the map's precache ends)
        s.push_str("public plugin_precache()\n{\n\tif (!get_cvar_pointer(\"ls_creature_precache\"))\n\t\treturn\n\tnew cur[256], w[32], rest[256], padded[280], pw[36]\n\tget_cvar_string(\"ls_creature_precache\", cur, charsmax(cur))\n\tif (equali(cur, \"all\"))\n\t\treturn\n\tcopy(rest, charsmax(rest), TYPES)\n\twhile (rest[0])\n\t{\n\t\tstrtok(rest, w, charsmax(w), rest, charsmax(rest), ' ')\n\t\tformatex(padded, charsmax(padded), \" %s \", cur)\n\t\tformatex(pw, charsmax(pw), \" %s \", w)\n\t\tif (w[0] && containi(padded, pw) < 0)\n\t\t{\n\t\t\tif (cur[0])\n\t\t\t\tadd(cur, charsmax(cur), \" \")\n\t\t\tadd(cur, charsmax(cur), w)\n\t\t}\n\t}\n\tset_cvar_string(\"ls_creature_precache\", cur)\n}\n\n");
    }
    s.push_str(&format!("public plugin_init()\n{{\n\tregister_plugin({}, {}, \"Loner-Strike export\")\n\tregister_srvcmd({}, \"cmd_check\")\n", super::studio::gen::pawn_str(&title), super::studio::gen::pawn_str(env!("CARGO_PKG_VERSION")), super::studio::gen::pawn_str(&name)));
    if !plan.creatures.is_empty() {
        s.push_str("\tregister_concmd(\"lsx_spawn\", \"cmd_spawn\", ADMIN_CFG, \"<type>: a creature where you look\")\n");
    }
    s.push_str("\tset_task(3.0, \"check\")\n}\n\npublic cmd_check()\n{\n\tcheck()\n\treturn PLUGIN_HANDLED\n}\n\n");
    s.push_str("public check()\n{\n\tnew bad = 0\n");
    for r in &plan.runtime {
        s.push_str(&format!("\tif (is_plugin_loaded(\"{r}.amxx\", true) == -1)\n\t{{\n\t\tlog_amx(\"[{name}] {r}.amxx isn't running: add it to addons/amxmodx/configs/plugins-lonerstrike.ini (it's in this export).\")\n\t\tbad++\n\t}}\n"));
    }
    if brain_required {
        s.push_str(&format!("\tif (!get_cvar_pointer(\"ls_creature_ver\"))\n\t{{\n\t\tlog_amx(\"[{name}] Its creatures need Loner-Strike's ReGameDLL (the bot brain), which this server doesn't run: they don't spawn. Get it at {BRAIN_URL}\")\n\t\tbad++\n\t}}\n"));
    }
    if brain_bots {
        s.push_str(&format!("\tif (!get_cvar_pointer(\"bot_ls_fight\"))\n\t\tlog_amx(\"[{name}] Bots play as usual here: the mode's bot orders and goals need Loner-Strike's ReGameDLL ({BRAIN_URL}).\")\n"));
    }
    s.push_str(&format!("\tif (!bad)\n\t\tserver_print(\"[{name}] Everything it needs is here.\")\n}}\n"));
    if !plan.creatures.is_empty() {
        s.push_str("\npublic cmd_spawn(id, level, cid)\n{\n\tif (!cmd_access(id, level, cid, 2))\n\t\treturn PLUGIN_HANDLED\n\tif (!get_cvar_pointer(\"ls_creature_ver\"))\n\t{\n\t\tconsole_print(id, \"This server doesn't run Loner-Strike's ReGameDLL: no creatures.\")\n\t\treturn PLUGIN_HANDLED\n\t}\n\tnew type[32], at[3]\n\tread_argv(1, type, charsmax(type))\n\tfor (new i = 0; type[i]; i++)\n\t\tif (!isalnum(type[i]) && type[i] != '_' && type[i] != '.')\n\t\t\treturn PLUGIN_HANDLED\n\tif (id)\n\t\tget_user_origin(id, at, 3)\n\tserver_cmd(\"ls_creature spawn %s %d %d %d\", type, at[0], at[1], at[2] + 16)\n\treturn PLUGIN_HANDLED\n}\n");
    }
    s
}

// ---- building the package ------------------------------------------------------------------

/// The stage: `<root>/<game>/` and `<root>/merge/<game>/` are made from it at the end.
struct Stage {
    root: PathBuf,
    game: PathBuf,
}

impl Drop for Stage {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn new_stage(work: &Path, game_name: &str, kind: &str, name: &str) -> Result<Stage, String> {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let root = work.join(format!("{kind}-{name}-{}-{nanos}", std::process::id()));
    let game = root.join(game_name);
    std::fs::create_dir_all(&game).map_err(|e| crate::i18n::Msg::new("tools.standalone.couldntMakeExportsWork", "Couldn't make the export's work folder ({{reason}}).").arg("reason", &e).en())?;
    Ok(Stage { root, game })
}

/// The weapons a section list names that a mode or the default mode offers (not parts).
fn offered(stage_game: &Path) -> Vec<String> {
    let text = std::fs::read(stage_game.join(super::weapons::FILE_REL)).map(|b| crate::sys::game_text(&b)).unwrap_or_default();
    let (_, blocks) = cp::split_blocks(&text);
    blocks.iter().flat_map(|b| super::weapons::parse(&b.body)).filter(|w| !w.is_part()).map(|w| w.name).collect()
}

/// A block (the app's format) of lines for a shared list.
fn block(id: &str, lines: &str) -> String {
    format!("; >>> from {id}\n{lines}; <<< end {id}\n")
}

/// Weapons (and what they need) into the stage as the item's block; returns the names carried.
fn carry_weapons(src: &Source, sg: &Path, id: &str, used: &BTreeSet<String>, plan: &mut Plan) -> Result<(), String> {
    if used.is_empty() {
        return Ok(());
    }
    let r = super::weaponsend::carry_used(src.game, sg, id, used)?;
    for n in r["types"].as_array().into_iter().flatten().filter_map(Value::as_str) {
        uniq_push(&mut plan.weapons, n.to_string());
    }
    let missing: Vec<&String> = used.iter().filter(|n| !plan.weapons.iter().any(|w| w == *n)).collect();
    if !missing.is_empty() {
        plan.blockers.push(Msg::new("tools.export.weaponsMissing", "This game doesn't have the custom weapons {{names}}: make or install them first.").arg("names", missing.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", ")).en());
    }
    if !plan.runtime.iter().any(|r| r == "gm_customweapons") {
        plan.runtime.push("gm_customweapons".into());
    }
    // (the creature types their behaviors spawn came along as their own block)
    for t in super::weaponkind::creature_types_of(src.game, used) {
        uniq_push(&mut plan.creatures, t);
    }
    Ok(())
}

/// Builds the package's folder; compiles when `src.compiler` is there. The plan says what's in it.
fn stage(src: &Source, kind: &str, name: &str) -> Result<(Stage, Plan), String> {
    let name = safe_name(name).ok_or_else(|| fail(Msg::new("tools.export.badName", "That isn't the name of something you made.")))?;
    if !KINDS.contains(&kind) {
        return Err(fail(Msg::new("tools.export.badKind", "Export a mode, weapon, class or creature.")));
    }
    let st = new_stage(src.work, src.game_name, kind, &name)?;
    let sg = st.game.clone();
    let id = block_id(&name);
    let mut plan = Plan { kind: kind.into(), name: name.clone(), file: format!("{name}-{kind}-standalone.zip"), ..Default::default() };
    let mut brain_required = false;
    let mut brain_bots = false;
    let mut mode_plugin: Option<(String, String)> = None; // (plugin name, source)
    plan.needs.push(Need {
        what: Msg::new("tools.export.needAmxx", "AMX Mod X 1.9 or 1.10 on Metamod (Metamod-R or Metamod-P), ReHLDS or HLDS").en(),
        level: "required",
        why: Msg::new("tools.export.needAmxxWhy", "Its plugins are AMX Mod X plugins, with the cstrike, fun, fakemeta, hamsandwich and engine modules (they load on their own).").en(),
        url: Some("https://www.amxmodx.org/downloads.php".into()),
    });
    match kind {
        "weapon" => {
            let w = super::weapons::every(src.game).into_iter().find(|w| w.name == name).ok_or_else(|| fail(Msg::new("tools.export.noWeapon", "This game has no custom weapon of that name.")))?;
            plan.title = if w.display.is_empty() { w.name.clone() } else { w.display.clone() };
            carry_weapons(src, &sg, &id, &BTreeSet::from([name.clone()]), &mut plan)?;
            // (on in the default mode: a server without the Game Mode Menu plays "classic")
            let lines: String = offered(&sg).iter().filter(|w| **w == name).map(|w| format!("{w} - - buy\n")).collect();
            write(&sg.join("addons/amxmodx/configs/gamemodes/classic.weapons.ini"), block(&id, &lines).as_bytes())?;
        }
        "class" => {
            let c = super::classes::every(src.game).into_iter().find(|c| c.name == name).ok_or_else(|| fail(Msg::new("tools.export.noClass", "This game has no class of that name.")))?;
            plan.title = if c.display.is_empty() { c.name.clone() } else { c.display.clone() };
            let one = BTreeSet::from([name.clone()]);
            let r = super::classsend::carry_used(src.game, &sg, &id, &one)?;
            for n in r["types"].as_array().into_iter().flatten().filter_map(Value::as_str) {
                uniq_push(&mut plan.classes, n.to_string());
            }
            for t in r["creatures"].as_array().into_iter().flatten().filter_map(Value::as_str) {
                uniq_push(&mut plan.creatures, t.to_string());
            }
            carry_weapons(src, &sg, &id, &super::classsend::weapons_of(src.game, &one), &mut plan)?;
            plan.runtime.push("gm_classes".into());
            let mc = super::classes::ModeClasses { classes: vec![super::classes::ClassOffer { class: name.clone(), team: "any".into() }], ..Default::default() };
            let text = super::classes::write_mode("classic", &mc);
            let lines: String = text.lines().filter(|l| !l.starts_with(';')).map(|l| format!("{l}\n")).collect();
            write(&sg.join("addons/amxmodx/configs/gamemodes/classic.classes.ini"), block(&id, &lines).as_bytes())?;
        }
        "creature" => {
            let own = super::creaturesend::own_types(src.game);
            let installed = cp::installed_types(src.game);
            let builtin = cp::is_builtin(&name);
            if !own.contains_key(&name) && !installed.contains_key(&name) && !builtin {
                return Err(fail(Msg::new("tools.export.noCreature", "This game has no creature type of that name.")));
            }
            // (what players see: the section's name =, else the built-in's)
            let ini = std::fs::read(src.game.join(super::creatures::FILE_REL)).map(|b| crate::sys::game_text(&b)).unwrap_or_default();
            let shown = super::creaturesrv::section_key(&ini, &name, "name");
            plan.title = shown.or_else(|| super::creatures::builtin(&name).map(|c| c.display)).filter(|d| !d.is_empty()).unwrap_or_else(|| name.clone());
            if !builtin {
                let r = super::creaturesrv::carry_types(src.game, src.game_name, &sg, &id, &BTreeSet::from([name.clone()]), "a standalone export")?;
                for t in r["types"].as_array().into_iter().flatten().filter_map(Value::as_str) {
                    uniq_push(&mut plan.creatures, t.to_string());
                }
            }
            uniq_push(&mut plan.creatures, name.clone());
        }
        _ => {
            // a Game Mode Studio mode
            let path = src.graphs.join(format!("{name}.graph.json"));
            let text = crate::caps::read_text(&path, "graph", 8 << 20).map_err(|_| fail(Msg::new("tools.export.noMode", "There's no Game Mode Studio mode with that id.")))?;
            let mut g = super::studio::graph::parse(&text)?;
            if !g.mode.weapon.is_empty() {
                return Err(fail(Msg::new("tools.export.weaponLogic", "This graph is a weapon's logic: export its weapon instead.")));
            }
            g.mode.id = name.clone();
            plan.title = g.mode.name.clone();
            let problems = super::studio::graph::validate(&g);
            if super::studio::graph::has_errors(&problems) {
                plan.blockers.push(fail(Msg::new("tools.export.graphProblems", "The graph has problems. Fix them in Game Mode Studio first.")));
                return Ok((st, plan));
            }
            let gen = super::studio::gen::generate_with(&g, false, true);
            let plugin = super::studio::gen::plugin_name(&name);
            write(&sg.join(format!("addons/amxmodx/scripting/{plugin}.sma")), gen.source.as_bytes())?;
            super::studio::write_includes(&sg.join("addons/amxmodx/scripting/include")).map_err(|e| e.to_string())?;
            mode_plugin = Some((plugin.clone(), gen.source));
            // its settings (the graph's, as each map starts: the plugin runs this file)
            let allowed = super::studio::graph::allowed_settings();
            let mut cfg = format!("// {} (made in Loner-Strike's Game Mode Studio): its settings, run as each map starts.\n", super::studio::gen::comment_text(&g.mode.name));
            for s in g.mode.settings.iter().filter(|s| allowed.contains(&s.cvar.as_str()) && s.value.is_finite()) {
                let v = s.value.clamp(0.0, super::studio::graph::NUMBER_LIMIT);
                let v = if v.fract() == 0.0 { format!("{}", v as i64) } else { format!("{v}") };
                cfg.push_str(&format!("{} \"{v}\"\n", s.cvar));
            }
            write(&sg.join(format!("addons/amxmodx/configs/lsx/{name}.cfg")), cfg.as_bytes())?;
            // what it needs of our runtime
            let needs = super::studio::gen::needs(&g);
            if needs.components {
                plan.runtime.push("gm_components".into());
            }
            if super::studio::gen::coverage::needs_botnav(&g) {
                plan.runtime.push("gm_botnav".into());
            }
            if let Some(rules) = super::studio::gen::ours::rules(&g) {
                plan.needs.push(Need { what: Msg::new("tools.export.needRules", "Loner-Strike's {{rules}} plugins").arg("rules", &rules).en(), level: "required", why: Msg::new("tools.export.needRulesWhy", "The mode builds on Loner-Strike's {{rules}}: its plugins and files aren't in this export (they come with Loner-Strike's servers).").arg("rules", &rules).en(), url: None });
            }
            // custom weapons it uses or offers, classes, creatures
            let mut used: BTreeSet<String> = super::weaponkind::weapons_used(&g).into_iter().collect();
            used.extend(g.weapons.iter().map(|o| o.weapon.clone()));
            let classes = super::classkind::classes_used(&g);
            used.extend(super::classsend::weapons_of(src.game, &classes));
            let mut types: BTreeSet<String> = super::creaturepack::types_for_mode(&g, Some(src.game)).into_iter().filter(|t| t != "all").collect();
            if needs.creatures.iter().any(|t| t == "all") {
                plan.notes.push(Msg::new("tools.export.wavesTypes", "Its waves spawn the creature types their wave tables name: those in this game's creatures.ini that it names come along.").en());
            }
            types.extend(super::weaponkind::creature_types_of(src.game, &used));
            carry_weapons(src, &sg, &id, &used, &mut plan)?;
            if !g.weapons.is_empty() {
                write(&sg.join(format!("addons/amxmodx/configs/gamemodes/{name}.weapons.ini")), super::weapons::write_offers(&name, &g.weapons).as_bytes())?;
            }
            if !classes.is_empty() {
                let r = super::classsend::carry_used(src.game, &sg, &id, &classes)?;
                for n in r["types"].as_array().into_iter().flatten().filter_map(Value::as_str) {
                    uniq_push(&mut plan.classes, n.to_string());
                }
                plan.runtime.push("gm_classes".into());
            }
            let mc = super::studio::mode_classes(&g);
            if !mc.classes.is_empty() || !mc.also.is_empty() {
                write(&sg.join(format!("addons/amxmodx/configs/gamemodes/{name}.classes.ini")), super::classes::write_mode(&name, &mc).as_bytes())?;
            }
            // (the mode's own lists are read for the mode playing now: the Game Mode Menu's file)
            if !g.weapons.is_empty() || !g.classes.is_empty() {
                write(&sg.join("addons/amxmodx/data/gamemodes/current.txt"), format!("{name}\n").as_bytes())?;
                plan.notes.push(Msg::new("tools.export.oneModeLists", "Its custom weapons and classes are read for the mode {{mode}} (data/gamemodes/current.txt): one such mode per server at a time.").arg("mode", &name).en());
            }
            if !types.is_empty() {
                let custom: BTreeSet<String> = types.iter().filter(|t| !cp::is_builtin(t)).cloned().collect();
                if !custom.is_empty() {
                    super::creaturesrv::carry_types(src.game, src.game_name, &sg, &format!("{id}.creatures"), &custom, "a standalone export")?;
                }
                for t in types {
                    uniq_push(&mut plan.creatures, t);
                }
            }
            // its own models, sounds and sprites (not the game's own: every server has those)
            let mut content: BTreeSet<String> = super::requirements::content_of(&g);
            content.extend(cp::npc_files_in_graph_json(&serde_json::to_value(&g).unwrap_or_default()));
            for rel in content {
                if crate::tools::doctor::is_stock(&rel, src.game_name) || sg.join(&rel).is_file() {
                    continue;
                }
                if !copy_rel(src.game, &sg, &rel)? {
                    plan.blockers.push(Msg::new("tools.export.usesMissing", "It uses {{path}}, which this game doesn't have: put it back or pick another file.").arg("path", &rel).en());
                }
            }
            // its texts in other languages
            if let Some(d) = super::studio::texts::dictionary(&g, &name) {
                write(&sg.join(super::studio::texts::dictionary_rel(&name)), d.as_bytes())?;
                plan.languages = g.translations.iter().filter(|(_, m)| m.values().any(|t| !t.trim().is_empty())).map(|(c, _)| c.clone()).collect();
            }
            // the maps it's made for
            let marks: Vec<String> = g.markers.iter().filter(|m| m.min > 0).map(|m| m.label.clone()).collect();
            if !marks.is_empty() {
                plan.notes.push(Msg::new("tools.export.needsMarkers", "It needs these markers in the map: {{markers}}. Loner-Strike's map editor places them; maps made for the mode have them.").arg("markers", marks.join(", ")).en());
            }
            let saved = super::requirements::load(src.graphs, &name);
            let mut maps: Vec<String> = Vec::new();
            for m in std::iter::once(saved.default_map.clone()).chain(saved.maps.iter().cloned()).filter(|m| !m.is_empty()) {
                if !maps.contains(&m) {
                    maps.push(m);
                }
            }
            if !maps.is_empty() {
                plan.notes.push(Msg::new("tools.export.madeForMaps", "Made for the maps {{maps}} (not in this export: the server needs them).").arg("maps", maps.join(", ")).en());
            }
            // bots
            let mn = super::requirements::mode_needs(&g);
            if mn["modeVer"].as_u64().unwrap_or(0) > 0 {
                brain_bots = true;
            }
            if !plan.creatures.is_empty() || mn["creatureVer"].as_u64().unwrap_or(0) > 0 {
                brain_required = true;
            }
        }
    }
    if !plan.creatures.is_empty() {
        brain_required = true;
    }
    if brain_required {
        plan.needs.push(Need {
            what: Msg::new("tools.export.needBrain", "Loner-Strike's ReGameDLL (its bot brain)").en(),
            level: "required",
            why: Msg::new("tools.export.needBrainWhy", "Creatures ({{types}}) live in it: on a stock ReGameDLL or Valve's game code they don't spawn (the server's log says so). Put its cs.so (Linux) or mp.dll (Windows) in the game's dlls folder; everything else stays as it is.").arg("types", plan.creatures.join(", ")).en(),
            url: Some(BRAIN_URL.into()),
        });
    } else if brain_bots {
        plan.needs.push(Need {
            what: Msg::new("tools.export.needBrainBots", "Loner-Strike's ReGameDLL (its bot brain), for its bots").en(),
            level: "optional",
            why: Msg::new("tools.export.needBrainBotsWhy", "The mode's bot orders and goals are read by Loner-Strike's bot brain. With a stock ReGameDLL the mode works and bots play as usual, ignoring them.").en(),
            url: Some(BRAIN_URL.into()),
        });
    }
    if !plan.weapons.is_empty() {
        plan.notes.push(Msg::new("tools.export.botsBuyWeapons", "Bots buy and use custom weapons only with Loner-Strike's bot brain; players buy them with say /weapons.").en());
    }
    // our runtime: the plugins, their sources and includes, their in-game text
    let mut order: Vec<String> = RUNTIME.iter().filter(|r| plan.runtime.iter().any(|x| x == *r)).map(|r| r.to_string()).collect();
    order.dedup();
    plan.runtime = order;
    for r in &plan.runtime {
        if !copy_rel(src.game, &sg, &format!("addons/amxmodx/plugins/{r}.amxx"))? {
            plan.blockers.push(Msg::new("tools.export.noCompiledPlugin", "This game has no compiled {{plugin}}.amxx: run Loner-Strike's setup again (Settings), then export.").arg("plugin", r).en());
        }
        copy_rel(src.game, &sg, &format!("addons/amxmodx/scripting/{r}.sma"))?;
    }
    if !plan.runtime.is_empty() || mode_plugin.is_some() {
        // (our includes, for compiling the sources elsewhere: never AMX Mod X's own)
        let inc = src.game.join("addons/amxmodx/scripting/include");
        let ours = |n: &str| n.ends_with(".inc") && (n == "loner.inc" || n.starts_with("ls_") || n.starts_with("gm_"));
        for e in std::fs::read_dir(&inc).into_iter().flatten().flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            if ours(&n) && !sg.join("addons/amxmodx/scripting/include").join(&n).is_file() {
                copy_rel(src.game, &sg, &format!("addons/amxmodx/scripting/include/{n}"))?;
            }
        }
    }
    if !plan.runtime.is_empty() {
        let lang = src.game.join("addons/amxmodx/data/lang");
        for e in std::fs::read_dir(&lang).into_iter().flatten().flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            if n.starts_with("loner_") && n.ends_with(".txt") {
                copy_rel(src.game, &sg, &format!("addons/amxmodx/data/lang/{n}"))?;
            }
        }
        let lines: String = plan.runtime.iter().map(|r| format!("{r}.amxx\n")).collect();
        write(&sg.join(RUNTIME_INI), format!("; Loner-Strike's plugins (GPL-3.0): what its standalone exports run on. Each once.\n{lines}").as_bytes())?;
        plan.needs.push(Need { what: Msg::new("tools.export.ourPlugins", "Loner-Strike's {{plugins}}").arg("plugins", plan.runtime.iter().map(|r| format!("{r}.amxx")).collect::<Vec<_>>().join(", ")).en(), level: "included", why: Msg::new("tools.export.ourPluginsWhy", "In this export, with their sources (GPL-3.0).").en(), url: None });
    }
    // its own plugin, and the mode's
    let helper = helper_name(&name);
    write(&sg.join(format!("addons/amxmodx/scripting/{helper}.sma")), helper_source(&plan, brain_required, brain_bots).as_bytes())?;
    let mut list = format!("; {} ({}, made with Loner-Strike): its plugins.\n", super::studio::gen::comment_text(&plan.title), kind);
    if let Some((p, _)) = &mode_plugin {
        list.push_str(&format!("{p}.amxx\n"));
        plan.plugins.push(format!("{p}.amxx"));
    }
    list.push_str(&format!("{helper}.amxx\n"));
    plan.plugins.push(format!("{helper}.amxx"));
    write(&sg.join(format!("addons/amxmodx/configs/plugins-lsx-{name}.ini")), list.as_bytes())?;
    // (weapon logic plugins came with their weapons, compiled here)
    let logic = std::fs::read_to_string(sg.join("addons/amxmodx/configs").join(super::studio::WEAPON_LOGIC_INI)).unwrap_or_default();
    for (p, _, _) in super::studio::parse_logic_lines(&logic) {
        uniq_push(&mut plan.plugins, format!("{p}.amxx"));
        copy_rel(src.game, &sg, &format!("addons/amxmodx/scripting/{p}.sma"))?;
    }
    for r in &plan.runtime {
        plan.plugins.push(format!("{r}.amxx"));
    }
    // compiled (the export itself; the plan only says so)
    if let Some(install) = src.compiler {
        let scripting = src.game.join("addons/amxmodx/scripting");
        let work = scripting.join("studio").join("export");
        let inc = work.join("include");
        let _one = super::studio::COMPILING.lock().unwrap_or_else(|e| e.into_inner());
        super::studio::write_includes(&inc).map_err(|e| crate::i18n::Msg::new("studio.testrun.couldntWritePlugin", "Couldn't write the plugin ({{reason}}).").arg("reason", &e).en())?;
        let mut sources: Vec<(String, String)> = vec![(helper.clone(), helper_source(&plan, brain_required, brain_bots))];
        if let Some(m) = &mode_plugin {
            sources.insert(0, m.clone());
        }
        for (p, source) in sources {
            let s = work.join(format!("{p}.sma"));
            let out = work.join(format!("{p}.amxx"));
            crate::sys::write_atomic(&s, source.as_bytes()).map_err(|e| crate::i18n::Msg::new("studio.testrun.couldntWritePlugin", "Couldn't write the plugin ({{reason}}).").arg("reason", &e).en())?;
            let (ok, output) = super::studio::run_amxxpc(install, &scripting, &s, &inc, &out)?;
            if !ok {
                crate::diagnostics::log_error("export: compile", &output.chars().rev().take(3000).collect::<String>().chars().rev().collect::<String>());
                let _ = std::fs::remove_file(&s);
                return Err(Msg::new("tools.export.didntCompile", "{{plugin}} didn't compile. Copy diagnostics in Settings has the compiler's output.").arg("plugin", &p).en());
            }
            let _ = std::fs::create_dir_all(sg.join("addons/amxmodx/plugins"));
            std::fs::copy(&out, sg.join(format!("addons/amxmodx/plugins/{p}.amxx"))).map_err(|e| crate::i18n::Msg::new("tools.standalone.couldntCopyAmxx", "Couldn't copy {{plugin}}.amxx ({{reason}}).").arg("plugin", &p).arg("reason", &e).en())?;
            let _ = std::fs::remove_file(&s);
            let _ = std::fs::remove_file(&out);
        }
    } else {
        plan.notes.push(Msg::new("tools.export.compiledOnExport", "Its own plugins are compiled when you export.").en());
    }
    // every file the lists name is in the package or the game's own (a server without one of
    // them stops at the map's precache)
    for rel in named_files(&sg, src.game_name) {
        if !sg.join(&rel).is_file() && !crate::tools::doctor::is_stock(&rel, src.game_name) {
            plan.blockers.push(Msg::new("tools.export.namesMissing", "It names {{path}}, which this game doesn't have: put it back or pick another file.").arg("path", &rel).en());
        }
    }
    // the lists: what's in it
    let mut all: Vec<PathBuf> = Vec::new();
    walk(&sg, &mut all);
    for p in &all {
        let rel = rel_of(&sg, p);
        if MERGED.contains(&rel.as_str()) {
            plan.merge.push(rel);
        } else if rel.starts_with("addons/amxmodx/data/lang/") {
            plan.lang.push(rel);
        } else if rel.starts_with("addons/amxmodx/configs/") || rel.starts_with("addons/amxmodx/data/") {
            plan.configs.push(rel);
        } else if !rel.starts_with("addons/amxmodx/plugins/") && !rel.starts_with("addons/amxmodx/scripting/") {
            if downloaded(&rel) {
                plan.fastdl.push(rel.clone());
            }
            plan.files.push(rel);
        }
    }
    Ok((st, plan))
}

/// The game files the package's weapons, classes and creature types name.
fn named_files(sg: &Path, game: &str) -> Vec<String> {
    let read = |rel: &str| std::fs::read(sg.join(rel)).map(|b| crate::sys::game_text(&b)).unwrap_or_default();
    let body = |rel: &str| cp::split_blocks(&read(rel)).1.into_iter().map(|b| b.body).collect::<Vec<_>>().join("\n");
    let mut out: Vec<String> = Vec::new();
    for w in super::weapons::parse(&body(super::weapons::FILE_REL)) {
        out.extend(super::weaponsend::files_of(&w));
    }
    for c in super::classes::parse(&body(super::classes::FILE_REL)) {
        out.extend(super::classkind::files_of(&c, sg));
    }
    out.extend(super::creaturesrv::files_of(&body(super::creatures::FILE_REL), game));
    out.retain(|f| super::weapons::safe_rel(f));
    out.sort();
    out.dedup();
    out
}

/// What the package would have and need, without making it.
pub fn plan(src: &Source, kind: &str, name: &str) -> Result<Plan, String> {
    let src = Source { compiler: None, ..*src };
    stage(&src, kind, name).map(|(_, p)| p)
}

/// Makes the package in `out_dir`: Ok(the plan, with its file).
pub fn export(src: &Source, kind: &str, name: &str, out_dir: &Path) -> Result<Plan, String> {
    let _one = BUSY.lock().unwrap_or_else(|e| e.into_inner());
    if src.compiler.is_none() {
        return Err(fail(Msg::new("tools.export.noCompiler", "The game has no AMX Mod X compiler. Run setup again (Settings), then export.")));
    }
    let (st, plan) = stage(src, kind, name)?;
    if let Some(b) = plan.blockers.first() {
        return Err(b.clone());
    }
    write_zip(&st, &plan, src.game_name, out_dir)?;
    Ok(plan)
}

/// The staged package as `<out_dir>/<plan.file>`.
fn write_zip(st: &Stage, plan: &Plan, game_name: &str, out_dir: &Path) -> Result<(), String> {
    let src_game_name = game_name;
    let top = plan.file.trim_end_matches(".zip").to_string();
    let mut entries: Vec<(String, Vec<u8>)> = Vec::new();
    let mut all: Vec<PathBuf> = Vec::new();
    walk(&st.game, &mut all);
    for p in &all {
        let rel = rel_of(&st.game, p);
        let body = std::fs::read(p).map_err(|e| crate::i18n::Msg::new("fastdl.couldntRead", "Couldn't read {{path}} ({{reason}}).").arg("path", &rel).arg("reason", &e).en())?;
        let folder = if MERGED.contains(&rel.as_str()) { format!("merge/{src_game_name}") } else { src_game_name.to_string() };
        entries.push((format!("{top}/{folder}/{rel}"), body));
    }
    let res = res_text(plan);
    let res_name = format!("{}.res", plan.name);
    for (n, text) in [
        ("README.txt", readme(plan, src_game_name)),
        ("install.sh", INSTALL_SH.replace("__GAME__", src_game_name)),
        ("install.ps1", INSTALL_PS1.replace("__GAME__", src_game_name)),
        ("install.bat", INSTALL_BAT.to_string()),
        ("fastdl.txt", plan.fastdl.iter().map(|f| format!("{f}\n")).collect()),
        (res_name.as_str(), res),
        ("loner-strike-export.json", serde_json::to_string_pretty(&json!({"schema": "loner-strike/standalone-export", "version": 1, "app": env!("CARGO_PKG_VERSION"), "game": src_game_name, "plan": plan})).unwrap_or_default()),
    ] {
        // (the scripts and the README in the line ends their systems like)
        let text = if n.ends_with(".bat") || n.ends_with(".ps1") || n == "README.txt" { text.replace("\r\n", "\n").replace('\n', "\r\n") } else { text };
        entries.push((format!("{top}/{n}"), text.into_bytes()));
    }
    let mut buf = std::io::Cursor::new(Vec::new());
    {
        let mut z = zip::ZipWriter::new(&mut buf);
        let opts = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        for (n, body) in &entries {
            let o = if n.ends_with("install.sh") { opts.unix_permissions(0o755) } else { opts };
            z.start_file(n.as_str(), o).map_err(|e| e.to_string())?;
            z.write_all(body).map_err(|e| e.to_string())?;
        }
        z.finish().map_err(|e| e.to_string())?;
    }
    std::fs::create_dir_all(out_dir).map_err(|e| crate::i18n::Msg::new("tools.standalone.couldntMakeExportsFolder", "Couldn't make the exports folder ({{reason}}).").arg("reason", &e).en())?;
    crate::sys::write_atomic(&out_dir.join(&plan.file), &buf.into_inner()).map_err(|e| crate::i18n::Msg::new("tools.standalone.couldntSaveExport", "Couldn't save the export ({{reason}}).").arg("reason", &e).en())
}

/// The files players download, as a map's .res lists them.
fn res_text(plan: &Plan) -> String {
    let mut s = format!("// {} (made with Loner-Strike): the files players download.\n// Precached files download by themselves; copy these lines into maps/<map>.res for a map that should send them anyway.\n", super::studio::gen::comment_text(&plan.title));
    for f in &plan.fastdl {
        s.push_str(&format!("{f}\n"));
    }
    s
}

fn readme(plan: &Plan, game: &str) -> String {
    let kind_word = match plan.kind.as_str() {
        "mode" => "game mode",
        "weapon" => "custom weapon",
        "class" => "player class",
        _ => "creature",
    };
    let mut s = format!("{}\r\nA {kind_word} made with Loner-Strike (lonerstrike.com), packed to run on any Counter-Strike server with AMX Mod X.\r\n\r\n", plan.title);
    s.push_str("WHAT THE SERVER NEEDS\r\n");
    for n in &plan.needs {
        let level = match n.level {
            "required" => "Needed",
            "optional" => "Optional",
            _ => "Included",
        };
        s.push_str(&format!("- {level}: {}. {}{}\r\n", n.what, n.why, n.url.as_ref().map(|u| format!(" ({u})")).unwrap_or_default()));
    }
    s.push_str(&format!(
        "\r\nINSTALL\r\nStop the server first.\r\n\r\nLinux: copy this folder to the server and run\r\n    ./install.sh /path/to/server/{game}\r\nWindows: double-click install.bat and pick the server's {game} folder, or run\r\n    install.bat \"C:\\path\\to\\server\\{game}\"\r\n\r\nBy hand (either system):\r\n1. Copy everything inside the {game} folder of this export into the server's {game} folder.\r\n2. For each file inside merge/{game}: if the server doesn't have it, copy it. If it does, open both: add the lines\r\n   from the one starting \"; >>> from {}\" to \"; <<< end {}\" at the end of the server's file (replace an older copy of that part),\r\n   and in plugins-lonerstrike.ini add only the lines it doesn't have yet.\r\n3. Start the server. Its console says \"[{}] Everything it needs is here.\" or what's missing (also in addons/amxmodx/logs).\r\n",
        block_id(&plan.name),
        block_id(&plan.name),
        helper_name(&plan.name)
    ));
    s.push_str("\r\nUSING IT\r\n");
    match plan.kind.as_str() {
        "mode" => {
            s.push_str(&format!("The mode runs on every map while its plugins are listed (addons/amxmodx/configs/plugins-lsx-{0}.ini). Its settings are in addons/amxmodx/configs/lsx/{0}.cfg, run as each map starts.\r\nTo stop it, delete plugins-lsx-{0}.ini (cvars it set stay until the server restarts).\r\n", plan.name));
            if !plan.languages.is_empty() {
                s.push_str(&format!("Its text is in English, {} (addons/amxmodx/data/lang/{}.txt): each player reads it in their game's language (setinfo lang, AMX Mod X's amx_client_languages 1).\r\n", plan.languages.iter().map(|c| super::studio::texts::lang_name(c)).collect::<Vec<_>>().join(", "), super::studio::gen::plugin_name(&plan.name)));
            }
        }
        "weapon" => s.push_str(&format!("Players buy it with say /weapons (or the console command lsw_buy {0}). Admins: lsw_give {0} [player], lsw_list.\r\nIts price, side and how it's given are in addons/amxmodx/configs/gamemodes/classic.weapons.ini.\r\n", plan.name)),
        "class" => s.push_str("Players pick it from the class menu as they spawn (addons/amxmodx/configs/gamemodes/classic.classes.ini says how). Admins: lsc_set.\r\n"),
        _ => s.push_str(&format!("With Loner-Strike's ReGameDLL: admins spawn it where they look with lsx_spawn {0}; plugins and maps with the server command ls_creature spawn {0} <x> <y> <z>, or an ls_creature entity with type {0}.\r\nIts types load as each map starts (ls_creature_precache).\r\n", plan.name)),
    }
    if !plan.notes.is_empty() {
        s.push_str("\r\nGOOD TO KNOW\r\n");
        for n in &plan.notes {
            s.push_str(&format!("- {n}\r\n"));
        }
    }
    if !plan.fastdl.is_empty() {
        s.push_str("\r\nFASTDL\r\nPlayers download its files from the server, or faster from your FastDL host (sv_downloadurl): upload the files fastdl.txt lists, at the same paths. A map that should send them even unused can list them in its maps/<map>.res (");
        s.push_str(&format!("{}.res has the lines).\r\n", plan.name));
    }
    s.push_str(&format!("\r\nUNINSTALL\r\nDelete plugins-lsx-{0}.ini and the part between \"; >>> from {1}\" and \"; <<< end {1}\" in the merged files. The files it copied can stay.\r\n", plan.name, block_id(&plan.name)));
    s.push_str("\r\nLICENSE\r\nLoner-Strike's plugins in it are GPL-3.0; their sources are in addons/amxmodx/scripting. The item's own files are its maker's.\r\n");
    s
}

// ---- the install scripts -----------------------------------------------------------------------

/// Linux: copies the game folder, merges the shared lists (a block replaces the older one of its
/// id; a list of plugins gets the lines it lacks). Run again: the same result.
const INSTALL_SH: &str = r#"#!/bin/sh
# Installs this Loner-Strike export into a server's game folder.
# Usage: ./install.sh /path/to/server/__GAME__
set -eu
here=$(cd "$(dirname "$0")" && pwd)
dest=${1:-}
if [ -z "$dest" ] || [ ! -d "$dest" ]; then
  echo "Usage: $0 /path/to/server/__GAME__"
  exit 1
fi
if [ ! -d "$dest/addons/amxmodx" ]; then
  echo "$dest has no addons/amxmodx: install Metamod and AMX Mod X first."
  exit 1
fi
cp -R "$here/__GAME__/." "$dest/"
if [ -d "$here/merge/__GAME__" ]; then
  cd "$here/merge/__GAME__"
  find . -type f | while read -r f; do
    f=${f#./}
    target="$dest/$f"
    mkdir -p "$(dirname "$target")"
    if [ ! -f "$target" ]; then
      cp "$f" "$target"
      echo "added $f"
      continue
    fi
    # (a block starts "; >>> from <id>", maybe with a note after the id, and ends "; <<< end <id>")
    ids=$(sed -n 's/^; >>> from \([^ ]*\).*/\1/p' "$f")
    if [ -n "$ids" ]; then
      tmp="$target.lsx.tmp"
      cp "$target" "$tmp"
      for id in $ids; do
        awk -v id="$id" 'BEGIN{s=0; p="; >>> from " id} $0==p || index($0, p " ")==1 {s=1; next} s&&$0=="; <<< end " id {s=0; next} !s' "$tmp" > "$tmp.2" && mv "$tmp.2" "$tmp"
      done
      # (a last line without its newline gets one first)
      if [ -s "$tmp" ] && [ "$(tail -c 1 "$tmp" | od -An -c | tr -d ' ')" != '\n' ]; then echo >> "$tmp"; fi
      cat "$f" >> "$tmp"
      mv "$tmp" "$target"
    else
      while IFS= read -r line || [ -n "$line" ]; do
        case "$line" in ""|";"*) continue ;; esac
        grep -qxF "$line" "$target" || printf '%s\n' "$line" >> "$target"
      done < "$f"
    fi
    echo "merged $f"
  done
fi
echo "Done. Start the server: its console says whether everything this needs is there."
"#;

const INSTALL_BAT: &str = "@echo off\r\nrem Installs this Loner-Strike export into a server's game folder (install.ps1 does the work).\r\npowershell -NoProfile -ExecutionPolicy Bypass -File \"%~dp0install.ps1\" %*\r\npause\r\n";

const INSTALL_PS1: &str = r#"# Installs this Loner-Strike export into a server's game folder.
# Usage: install.ps1 "C:\path\to\server\__GAME__"  (no folder: you're asked to pick it)
param([string]$Dest = "")
$ErrorActionPreference = "Stop"
$here = Split-Path -Parent $MyInvocation.MyCommand.Path
if (-not $Dest) {
  Add-Type -AssemblyName System.Windows.Forms
  $d = New-Object System.Windows.Forms.FolderBrowserDialog
  $d.Description = "Pick the server's __GAME__ folder"
  if ($d.ShowDialog() -ne "OK") { exit 1 }
  $Dest = $d.SelectedPath
}
if (-not (Test-Path (Join-Path $Dest "addons\amxmodx"))) { Write-Host "$Dest has no addons\amxmodx: install Metamod and AMX Mod X first."; exit 1 }
Copy-Item -Path (Join-Path $here "__GAME__\*") -Destination $Dest -Recurse -Force
$merge = Join-Path $here "merge\__GAME__"
if (Test-Path $merge) {
  Get-ChildItem -Path $merge -Recurse -File | ForEach-Object {
    $rel = $_.FullName.Substring($merge.Length + 1)
    $target = Join-Path $Dest $rel
    New-Item -ItemType Directory -Force -Path (Split-Path -Parent $target) | Out-Null
    if (-not (Test-Path $target)) { Copy-Item $_.FullName $target; Write-Host "added $rel"; return }
    $new = Get-Content -LiteralPath $_.FullName -Encoding UTF8
    $old = @(Get-Content -LiteralPath $target -Encoding UTF8)
    $ids = @($new | Where-Object { $_ -like "; >>> from *" } | ForEach-Object { ($_.Substring(11) -split " ")[0] })
    if ($ids.Count -gt 0) {
      foreach ($id in $ids) {
        $keep = @(); $skip = $false
        foreach ($l in $old) {
          if ($l -eq "; >>> from $id" -or $l.StartsWith("; >>> from $id ")) { $skip = $true; continue }
          if ($skip -and $l -eq "; <<< end $id") { $skip = $false; continue }
          if (-not $skip) { $keep += $l }
        }
        $old = $keep
      }
      $out = @($old) + @($new)
    } else {
      $out = @($old)
      foreach ($l in $new) { if ($l -and -not $l.StartsWith(";") -and -not ($out -contains $l)) { $out += $l } }
    }
    [System.IO.File]::WriteAllText($target, (($out -join "`n") + "`n"), (New-Object System.Text.UTF8Encoding($false)))
    Write-Host "merged $rel"
  }
}
Write-Host "Done. Start the server: its console says whether everything this needs is there."
"#;

// ---- routes ------------------------------------------------------------------------------------

fn forbidden() -> Response {
    (StatusCode::FORBIDDEN, Json(json!({"error": "This request didn't come from Loner-Strike's own window."}))).into_response()
}

fn own_game(st: &Shared) -> Result<std::sync::Arc<crate::game::Game>, Fail> {
    let g = st.local_game().ok_or_else(|| Fail::new(StatusCode::OK, "Set up the game on this computer first."))?;
    if g.dedicated || g.remote.is_some() {
        return Err(Fail::new(StatusCode::OK, Msg::new("tools.export.notHere", "Exports are made from the game on this computer. Switch to it first.").en()));
    }
    Ok(g)
}

#[derive(Deserialize)]
struct PlanQuery {
    kind: String,
    name: String,
}

async fn api_plan(State(st): State<Shared>, Query(q): Query<PlanQuery>) -> Response {
    json_answer(
        blocking(move || {
            let g = own_game(&st)?;
            let work = exports_dir().join("work");
            let src = Source { game: &g.dir, game_name: &g.name, graphs: &super::studio::graphs_dir(), compiler: None, work: &work };
            let p = plan(&src, &q.kind, &q.name).map_err(|e| Fail::new(StatusCode::OK, e))?;
            Ok(with_keys(serde_json::to_value(p).unwrap_or_default()))
        })
        .await,
    )
}

/// The plan with its messages' keys (each blocker, need and note), for the sheet to show them
/// translated; the English stays as it is (the README is written from it).
fn with_keys(mut v: Value) -> Value {
    super::community::list_keys(&mut v, &["blockers"]);
    if let Some(needs) = v["needs"].as_array_mut() {
        for n in needs {
            if let Some((k, a)) = n["what"].as_str().and_then(crate::i18n::key_of) {
                n["what_key"] = json!(k);
                n["what_args"] = a;
            }
        }
    }
    // (why and notes: the reply middleware's fields, done here too in case the plan is big)
    crate::i18n::annotate(&mut v);
    v
}

#[derive(Deserialize)]
struct ExportReq {
    kind: String,
    name: String,
}

async fn api_export(State(st): State<Shared>, h: HeaderMap, Json(req): Json<ExportReq>) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    json_answer(
        blocking(move || {
            let g = own_game(&st)?;
            let install = super::studio::compiler_install(&st, &g.dir);
            let dir = exports_dir();
            let work = dir.join("work");
            let src = Source { game: &g.dir, game_name: &g.name, graphs: &super::studio::graphs_dir(), compiler: install.as_ref(), work: &work };
            let p = export(&src, &req.kind, &req.name, &dir).map_err(|e| Fail::new(StatusCode::OK, e))?;
            let mut v = serde_json::to_value(&p).unwrap_or_default();
            v["path"] = json!(dir.join(&p.file).to_string_lossy());
            v["ok"] = json!(true);
            Ok(v)
        })
        .await,
    )
}

#[derive(Deserialize)]
struct RevealReq {
    file: String,
}

async fn api_reveal(h: HeaderMap, Json(req): Json<RevealReq>) -> Response {
    if !crate::panel_api::from_panel(&h) {
        return forbidden();
    }
    let ok_name = !req.file.is_empty() && req.file.len() < 100 && req.file.ends_with("-standalone.zip") && req.file.bytes().all(|c| c.is_ascii_alphanumeric() || b"_.-".contains(&c)) && !req.file.contains("..");
    let p = exports_dir().join(&req.file);
    if !ok_name || !p.is_file() {
        return json_answer(Err(Fail::new(StatusCode::OK, Msg::new("tools.export.gone", "That export isn't there any more.").en())));
    }
    #[cfg(target_os = "macos")]
    let r = crate::sys::host_command("open").arg("-R").arg(&p).spawn().map(crate::sys::reap);
    #[cfg(windows)]
    let r = crate::sys::host_command("explorer").arg(format!("/select,{}", p.display())).spawn().map(crate::sys::reap);
    #[cfg(not(any(target_os = "macos", windows)))]
    let r = crate::sys::host_command("xdg-open").arg(p.parent().unwrap_or(&p)).spawn().map(crate::sys::reap);
    json_answer(r.map(|_| json!({"ok": true})).map_err(|e| Fail::new(StatusCode::OK, Msg::new("tools.demos.couldntShowTheFolder", "Couldn't show the folder ({{reason}}).").arg("reason", &e).en())))
}

pub fn routes() -> Router<Shared> {
    Router::new().route("/api/tools/export/plan", get(api_plan)).route("/api/tools/export/standalone", post(api_export)).route("/api/tools/export/reveal", post(api_reveal))
}

#[cfg(test)]
mod tests;
