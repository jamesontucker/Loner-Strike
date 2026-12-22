//! What the Windows uninstaller asks the app to do before the app's files go (r62 Windows bench,
//! finding 5): `loner-strike.exe --uninstall-cleanup [--keep-game]`, run by nsis/hooks.nsh with
//! the app closed, never on an update (/UPDATE).
//!
//! - **The game, put back the way Steam had it** (the uninstaller's "Put my game back the way Steam
//!   had it", ticked by default; --keep-game when it's unticked): for every game folder the app
//!   set up, the same full removal as Library › Mods › Remove (setup::plan_uninstall with no
//!   parts): each file in its record (.installed) removed or put back from the original it kept,
//!   liblist.gam and the game's dlls among them, the maps that came with the modes removed, the
//!   app's leftovers in the game folder cleared. A file of the player's own is never in a record,
//!   so their maps, configs, saves and demos stay. Without this, uninstalling left liblist.gam on
//!   Metamod, addons\, the brain and 213 plugins in the game, with nothing left to undo them.
//! - **The firewall rules**: Loner-Strike's own ("Loner-Strike game server") and the ones Windows
//!   made for the app's programs when someone clicked Allow (loner-strike.exe, the servers'
//!   hlds.exe): through one administrator prompt, and only when there are any.
//!
//! - **What only Steam can put back**: the game's own files Loner-Strike 1.1.0's nav pack wrote over
//!   without keeping a copy (Condition Zero's _cz navs; navpack::unnoted): one line for the player in
//!   %TEMP%\loner-strike-uninstall-verify.txt, which the uninstaller shows at its end
//!   ("Steam's Verify integrity of game files will put back 7 of Counter-Strike: Condition Zero's own files.").
//!
//! What it did goes to %TEMP%\loner-strike-uninstall.log. Exit codes: 0 done; 3 the game is
//! running (nothing changed: the uninstaller asks to close it and tries again); 1 a game
//! couldn't be put back completely (the uninstaller says so and asks whether to go on).

use std::io::Write;
use std::path::{Path, PathBuf};

pub const FLAG: &str = "--uninstall-cleanup";
pub const KEEP_GAME: &str = "--keep-game";
/// The firewall rules only (the uninstaller's own step, after the game: nsis/hooks.nsh)
pub const FIREWALL: &str = "--firewall";
/// What the uninstaller shows the player at its end (nsis/hooks.nsh LS_VERIFY_NOTE), when there's anything
pub const VERIFY_FILE: &str = "loner-strike-uninstall-verify.txt";
/// The firewall rules left, as wf.msc names them, for the uninstaller's Retry/Cancel (hooks.nsh)
pub const FIREWALL_FILE: &str = "loner-strike-uninstall-firewall.txt";
/// remove_firewall_rules's exit codes: Windows' prompt answered No or not answered; it didn't work
pub const FIREWALL_DECLINED: i32 = 4;
pub const FIREWALL_FAILED: i32 = 5;

/// What the uninstaller started the app for
#[derive(Debug, PartialEq)]
pub enum Cleanup {
    /// put the games back (unless keep_game)
    Game { keep_game: bool },
    /// remove the firewall rules
    Firewall,
}

/// Whether the app was started by the uninstaller (the flag), and for what.
pub fn wanted() -> Option<Cleanup> {
    parse(&std::env::args().skip(1).collect::<Vec<_>>())
}

fn parse(args: &[String]) -> Option<Cleanup> {
    let has = |f: &str| args.iter().any(|a| a == f);
    has(FLAG).then(|| if has(FIREWALL) { Cleanup::Firewall } else { Cleanup::Game { keep_game: has(KEEP_GAME) } })
}

struct Log(Option<std::fs::File>);

impl Log {
    fn say(&mut self, line: &str) {
        println!("{line}");
        if let Some(f) = self.0.as_mut() {
            let _ = writeln!(f, "{line}");
        }
    }
}

pub fn run(what: Cleanup) -> i32 {
    let log_path = std::env::temp_dir().join("loner-strike-uninstall.log");
    match what {
        Cleanup::Game { keep_game } => {
            let mut log = Log(std::fs::File::create(&log_path).ok());
            let _ = std::fs::remove_file(std::env::temp_dir().join(VERIFY_FILE));
            log.say(&format!("Loner-Strike {} uninstall cleanup (keep the game as it is: {keep_game})", env!("CARGO_PKG_VERSION")));
            if keep_game { 0 } else { put_games_back(&mut log) }
        }
        // (its own step, so the uninstaller can say what Windows' prompt is for before it comes,
        // and ask again or say how to remove them when they're still there)
        Cleanup::Firewall => {
            let mut log = Log(std::fs::OpenOptions::new().create(true).append(true).open(&log_path).ok());
            remove_firewall_rules(&mut log)
        }
    }
}

/// The app's own folder, where the uninstaller runs it from (its resources are next to it)
fn exe_dir() -> Option<PathBuf> {
    std::env::current_exe().ok().and_then(|p| p.parent().map(Path::to_path_buf))
}

/// The game folders Loner-Strike set up on this computer: (install, game), the player's own games
/// only (a dedicated server's folder is the app's, and stays with its data).
fn set_up_games() -> Vec<(crate::steam::Install, String)> {
    let mut out = Vec::new();
    for install in crate::steam::find_installs().into_iter().filter(|i| !i.dedicated) {
        for g in install.games.clone() {
            let rec = crate::setup::record::Record::open(&install.hl.join(&g));
            if rec.broken || !rec.data.files.is_empty() {
                out.push((install.clone(), g));
            }
        }
    }
    out
}

fn put_games_back(log: &mut Log) -> i32 {
    let games = set_up_games();
    if games.is_empty() {
        log.say("No game folder has Loner-Strike's files: nothing to put back.");
        return 0;
    }
    if crate::sys::game_running() {
        log.say("The game is running: close Counter-Strike, then try again. Nothing was changed.");
        return 3;
    }
    let res = match crate::setup::resource_root(exe_dir()) {
        Ok(r) => r,
        Err(e) => {
            log.say(&format!("Loner-Strike's files couldn't be read ({e}): the game wasn't put back."));
            return 1;
        }
    };
    let mut code = 0;
    let mut verify = vec![];
    for (install, g) in games {
        let where_ = install.hl.join(&g);
        let amxx_ours = amxx_was_ours(&crate::setup::record::Record::open(&where_));
        match put_back(&install, &g, &res) {
            Ok(()) => {
                log.say(&format!("Put back the way Steam had it: {}", where_.display()));
                if let Some(text) = left_in_place(&install, &g, amxx_ours) {
                    log.say(&text);
                }
            }
            Err(e) => {
                code = 1;
                log.say(&format!("Couldn't put {} back completely: {e}", where_.display()));
            }
        }
        if let Some(text) = crate::setup::verify_note(&where_, &g) {
            log.say(&text);
            verify.push(text);
        }
    }
    if !verify.is_empty() {
        let _ = std::fs::write(std::env::temp_dir().join(VERIFY_FILE), verify.join(" "));
    }
    code
}

/// Library › Mods › Remove for one game, run here (setup::uninstall_now), then what Loner-Strike and
/// the AMX Mod X it put in wrote there outside its record (leftovers).
fn put_back(install: &crate::steam::Install, game: &str, res: &Path) -> Result<(), String> {
    let game_dir = install.hl.join(game);
    let amxx_ours = amxx_was_ours(&crate::setup::record::Record::open(&game_dir));
    let plan = crate::setup::plan_uninstall(install.clone(), &[game.to_string()], None, res)?;
    let hl = install.hl.clone();
    let store = std::sync::Arc::new(crate::gamebanana::MapStore::new(&hl, &hl.join(game), &crate::sys::app_dir(), std::sync::Arc::new(std::sync::Mutex::new(None))));
    crate::setup::uninstall_now(plan, res, Some(store))?;
    leftovers(&game_dir, amxx_ours);
    Ok(())
}

/// put_back's line for the log: what was left in place because it may be the player's
fn left_in_place(install: &crate::steam::Install, game: &str, amxx_ours: bool) -> Option<String> {
    crate::setup::left_in_place_note(&crate::setup::record::maybe_yours(&install.hl.join(game), amxx_ours))
}

/// Whether AMX Mod X was Loner-Strike's own (its module in the record with no original kept: the
/// game had none before setup), so what it wrote while it ran is Loner-Strike's to take away too.
fn amxx_was_ours(rec: &crate::setup::record::Record) -> bool {
    // (the Linux game's module too: amxmodx_mm_i386.so)
    rec.amxx_ours()
}

/// What's left in a game folder after the record's files are gone, written by Loner-Strike and its
/// plugins while the game ran rather than installed (r63 Windows bench: 25,604 files stayed under
/// addons\amxmodx after the record's own were removed, nearly all the bot voice pack):
/// - always: the bot voice pack and the plugins' own data (data\gm_botvoice, gm_micspam, gamemodes),
///   Loner-Strike's own plugins (gm_*) and mode sources it compiled from (scripting\zp5*), and the
///   files the app writes into the game (loner_start.cfg, BotProfile_Career.db);
/// - when AMX Mod X was Loner-Strike's: what AMX Mod X itself wrote while it ran (logs, data\vault,
///   data\lang, data\csstats.dat, configs\cmdaccess.ini, configs\zp50).
/// Anything else stays (a plugin of the player's own, their maps and plans); folders left empty go.
/// Returns how many entries were removed.
pub(crate) fn leftovers(game_dir: &Path, amxx_ours: bool) -> usize {
    let amxx = game_dir.join("addons").join("amxmodx");
    let mut gone = 0;
    let mut rm = |p: PathBuf| {
        let ok = if p.is_dir() { std::fs::remove_dir_all(&p).is_ok() } else { p.is_file() && std::fs::remove_file(&p).is_ok() };
        if ok {
            gone += 1;
        }
    };
    for d in ["data/gm_botvoice", "data/gm_micspam", "data/gamemodes", "scripting/zp5", "scripting/zp5_include"] {
        rm(amxx.join(d));
    }
    for d in ["plugins", "scripting"] {
        for e in std::fs::read_dir(amxx.join(d)).into_iter().flatten().flatten() {
            if e.file_name().to_string_lossy().starts_with("gm_") && e.path().is_file() {
                rm(e.path());
            }
        }
    }
    for f in ["loner_start.cfg", "BotProfile_Career.db"] {
        rm(game_dir.join(f));
    }
    if amxx_ours {
        for d in ["logs", "data/vault", "data/lang", "data/csstats.dat", "configs/cmdaccess.ini", "configs/zp50"] {
            rm(amxx.join(d));
        }
        // (and the rest of what it and its plugins wrote as they ran: the whole data folder, Ham copies)
        let _ = crate::setup::record::remove_runtime(game_dir, true);
    }
    prune_empty(&game_dir.join("addons"));
    gone
}

/// Removes the folders under (and including) `dir` that hold no files.
fn prune_empty(dir: &Path) -> bool {
    let Ok(rd) = std::fs::read_dir(dir) else { return false };
    let mut empty = true;
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() && !p.is_symlink() {
            if !prune_empty(&p) {
                empty = false;
            }
        } else {
            empty = false;
        }
    }
    empty && std::fs::remove_dir(dir).is_ok()
}

/// Folders whose programs' firewall rules are the app's: its own folder and its servers'.
fn rule_folders() -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = exe_dir().into_iter().collect();
    dirs.extend(crate::servers::load().into_iter().filter(|e| e.remote.is_none()).map(|e| e.dir));
    for install in crate::steam::find_installs() {
        if let Ok(root) = crate::servers::root_for(&install) {
            dirs.push(root);
        }
    }
    dirs.sort();
    dirs.dedup();
    dirs
}

fn remove_firewall_rules(log: &mut Log) -> i32 {
    let file = std::env::temp_dir().join(FIREWALL_FILE);
    let _ = std::fs::remove_file(&file);
    if !cfg!(windows) {
        return 0;
    }
    match crate::winfirewall::remove_rules(&rule_folders()) {
        Ok(0) => log.say("No firewall rules of Loner-Strike's to remove."),
        Ok(n) => log.say(&format!("Removed {n} firewall rules (Loner-Strike's and the ones Windows made for its programs).")),
        Err(e) => {
            log.say(&format!("The firewall rules weren't removed: {}. Still there: {}", e.why, e.names.join(", ")));
            let _ = std::fs::write(&file, firewall_note(&e.names));
            return if e.declined { FIREWALL_DECLINED } else { FIREWALL_FAILED };
        }
    }
    0
}

/// The rules' names for the uninstaller's message, on one line (NSIS reads one), short enough for
/// its strings (1024 characters with the message around it)
fn firewall_note(names: &[String]) -> String {
    let mut out = String::new();
    for (i, n) in names.iter().map(|n| n.replace(['\r', '\n'], " ")).enumerate() {
        let sep = if out.is_empty() { "" } else { ", " };
        if out.len() + sep.len() + n.len() > 300 {
            out.push_str(&format!("{sep}and {} more", names.len() - i));
            break;
        }
        out.push_str(sep);
        out.push_str(&n);
    }
    if out.is_empty() { "Loner-Strike game server".into() } else { out }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// r65 Windows bench: the firewall is the uninstaller's own step (--firewall), so it says what
    /// Windows' prompt is for first, and asks again or says how when the rules are still there
    #[test]
    fn the_uninstallers_steps_and_the_firewall_note() {
        let a = |v: &[&str]| parse(&v.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        assert_eq!(a(&[]), None);
        assert_eq!(a(&["--keep-game"]), None);
        assert_eq!(a(&[FLAG]), Some(Cleanup::Game { keep_game: false }));
        assert_eq!(a(&[FLAG, KEEP_GAME]), Some(Cleanup::Game { keep_game: true }));
        assert_eq!(a(&[FLAG, FIREWALL]), Some(Cleanup::Firewall));
        assert_eq!(firewall_note(&["hlds-windowless.exe".into(), "Loner-Strike game server".into()]), "hlds-windowless.exe, Loner-Strike game server");
        assert_eq!(firewall_note(&[]), "Loner-Strike game server");
        let many: Vec<String> = (0..40).map(|i| format!("a rule with a long name {i:02}")).collect();
        let n = firewall_note(&many);
        assert!(n.len() < 340 && n.ends_with(" more") && !n.contains('\n'), "{n}");
        assert_eq!(firewall_note(&["two\r\nlines".into()]), "two  lines");
        // the step's exit codes are what hooks.nsh reads
        let hooks = include_str!("../nsis/hooks.nsh").replace("\r\n", "\n");
        assert!(hooks.contains(&format!("--uninstall-cleanup {FIREWALL}")));
        // (4 and up: still there; 4 the prompt, else it didn't work)
        assert!(hooks.contains(&format!("$R8 >= {FIREWALL_DECLINED}")) && hooks.contains(&format!("${{If}} $R8 = {FIREWALL_DECLINED}")));
        assert!(FIREWALL_FAILED > FIREWALL_DECLINED);
        assert!(hooks.contains(&format!("$TEMP\\{FIREWALL_FILE}")));
    }

    /// r62 finding 5: the uninstaller's "Put my game back the way Steam had it" is Remove for the
    /// whole game: liblist.gam and the game's dll back as Steam had them, Loner-Strike's files gone,
    /// the player's own (a demo, their config, a map, a save) untouched.
    #[test]
    fn putting_the_game_back_restores_steams_files_and_keeps_the_players() {
        let root = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "uninst-").unwrap();
        let hl = root.join("Half-Life");
        let g = hl.join("cstrike");
        std::fs::create_dir_all(g.join("dlls")).unwrap();
        std::fs::create_dir_all(g.join("maps")).unwrap();
        std::fs::create_dir_all(g.join("SAVE")).unwrap();
        let liblist = "game \"Counter-Strike\"\r\ngamedll \"dlls\\mp.dll\"\r\ngamedll_linux \"dlls/cs.so\"\r\n";
        std::fs::write(g.join("liblist.gam"), liblist).unwrap();
        std::fs::write(g.join(crate::gamebin::MP), b"MZ original server code").unwrap();
        let own = [("config.cfg", "name \"Player\"\r\n"), ("my_demo.dem", "HLDEMO"), ("maps/my_map.bsp", "BSP"), ("SAVE/quick.sav", "SAV")];
        for (f, t) in own {
            std::fs::write(g.join(f), t).unwrap();
        }
        // Loner-Strike's foundation: liblist on Metamod (the record keeps Steam's), a file of its own
        let mut rec = crate::setup::record::Record::open(&g);
        rec.begin("foundation");
        crate::setup::foundation::liblist(&mut rec).unwrap();
        rec.done("foundation", serde_json::json!(1)).unwrap();
        assert_ne!(std::fs::read_to_string(g.join("liblist.gam")).unwrap(), liblist);
        let install = crate::steam::Install { hl: hl.clone(), kind: if cfg!(windows) { "steam".into() } else { "crossover".into() }, bottle: None, games: vec!["cstrike".into()], dedicated: false };
        put_back(&install, "cstrike", &crate::setup::repo_root()).unwrap();
        assert_eq!(std::fs::read_to_string(g.join("liblist.gam")).unwrap(), liblist, "Steam's liblist.gam");
        assert_eq!(std::fs::read(g.join(crate::gamebin::MP)).unwrap(), b"MZ original server code");
        assert!(!g.join("addons").exists());
        for (f, t) in own {
            assert_eq!(std::fs::read_to_string(g.join(f)).unwrap(), t, "{f} is the player's");
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    /// r63 Windows bench: after the record's files went, the bot voice pack, the plugins' data and
    /// AMX Mod X's own runtime files stayed. They go; a plugin of the player's own and their plans stay.
    #[test]
    fn leftovers_go_and_the_players_own_stay() {
        let root = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "leftover-").unwrap();
        let g = root.join("cstrike");
        let made = [
            "addons/amxmodx/data/gm_botvoice/preview/kai.ogg",
            "addons/amxmodx/data/gm_botvoice/voices.ini",
            "addons/amxmodx/data/gm_micspam/x.wav",
            "addons/amxmodx/data/gamemodes/status.json",
            "addons/amxmodx/plugins/gm_simrec.amxx",
            "addons/amxmodx/scripting/gm_simrec.sma",
            "addons/amxmodx/scripting/zp5/zp50_core.sma",
            "addons/amxmodx/logs/L20261220.log",
            "addons/amxmodx/data/vault/x.vault",
            "addons/amxmodx/data/csstats.dat",
            "addons/amxmodx/configs/cmdaccess.ini",
            "loner_start.cfg",
            "BotProfile_Career.db",
        ];
        let own = ["addons/amxmodx/plugins/my_plugin.amxx", "maps/de_dust2.mine.lsp", "config.cfg"];
        for f in made.iter().chain(own.iter()) {
            let p = g.join(f);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, b"x").unwrap();
        }
        assert!(leftovers(&g, true) >= 10);
        for f in made {
            assert!(!g.join(f).exists(), "{f} should go");
        }
        for f in own {
            assert!(g.join(f).is_file(), "{f} is the player's");
        }
        // (the empty folders went, the one with the player's plugin stayed)
        assert!(!g.join("addons/amxmodx/data").exists() && !g.join("addons/amxmodx/logs").exists());
        assert!(g.join("addons/amxmodx/plugins").is_dir());
        // AMX Mod X the player had before: its own files stay
        std::fs::create_dir_all(g.join("addons/amxmodx/logs")).unwrap();
        std::fs::write(g.join("addons/amxmodx/logs/L1.log"), b"x").unwrap();
        leftovers(&g, false);
        assert!(g.join("addons/amxmodx/logs/L1.log").is_file());
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Every file the app writes into the game while it's used goes into the record as it's written
    /// (setup/record.rs OWNED), and the full uninstall takes them out through the record alone, with
    /// no leftovers pass.
    #[test]
    fn what_the_app_writes_into_the_game_is_recorded_and_uninstalled() {
        let root = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "owned-").unwrap();
        let g = root.join("cstrike");
        std::fs::create_dir_all(g.join("dlls")).unwrap();
        std::fs::write(g.join("liblist.gam"), "game \"Counter-Strike\"\r\ngamedll \"dlls\\mp.dll\"\r\n").unwrap();
        // not set up yet: nothing is recorded, and no record is made
        crate::app_api::write_start_cfg(&g, "").unwrap();
        assert!(!crate::setup::record::Record::path_in(&g).exists(), "no record made for a game Loner-Strike isn't in");
        let mut rec = crate::setup::record::Record::open(&g);
        rec.begin("foundation");
        crate::setup::foundation::liblist(&mut rec).unwrap();
        rec.done("foundation", serde_json::json!(1)).unwrap();

        // each writer, as the app runs it
        let pack = root.join("pack");
        std::fs::create_dir_all(pack.join("kai")).unwrap();
        std::fs::write(pack.join("voices.ini"), "kai m 30 English 1\n").unwrap();
        std::fs::write(pack.join("kai").join("hi.ogg"), b"ogg").unwrap();
        assert!(crate::botvoice::pack::install_from("t1", &pack, &g).unwrap());
        let board_dir = root.join("micspam");
        std::fs::create_dir_all(&board_dir).unwrap();
        crate::botvoice::micspam::install_into(&board_dir, &crate::botvoice::micspam::Board::default(), &g).unwrap();
        crate::app_api::write_start_cfg(&g, "map de_dust2\n").unwrap();
        let am = g.join("addons/amxmodx");
        for f in ["plugins/gm_simrec.amxx", "plugins/gm_simrec.amxx.src", "scripting/gm_simrec.sma"] {
            std::fs::create_dir_all(am.join(f).parent().unwrap()).unwrap();
            std::fs::write(am.join(f), b"x").unwrap();
        }
        crate::tools::health::note_recorder(&am);
        // (a record opened before those notes and saved after keeps them: a setup running meanwhile)
        let mut open_before = crate::setup::record::Record::open(&g);
        crate::setup::record::note_owned(&g, crate::setup::GAMEMODES_DATA);
        std::fs::create_dir_all(g.join(crate::setup::GAMEMODES_DATA)).unwrap();
        std::fs::write(g.join(crate::setup::GAMEMODES_DATA).join("status.json"), b"{}").unwrap();
        open_before.data.extra.insert("x".into(), serde_json::json!(1));
        open_before.save().unwrap();

        let owned = crate::setup::record::Record::open(&g).owned();
        for rel in [crate::botvoice::pack::GAME_REL, crate::botvoice::micspam::GAME_DIR, "loner_start.cfg", "addons/amxmodx/plugins/gm_simrec.amxx", "addons/amxmodx/plugins/gm_simrec.amxx.src", "addons/amxmodx/scripting/gm_simrec.sma", crate::setup::GAMEMODES_DATA] {
            assert!(owned.iter().any(|o| o == rel), "{rel} is in the record: {owned:?}");
            assert!(g.join(rel).exists(), "{rel} was written");
        }
        // a path out of the game is never noted
        crate::setup::record::note_owned(&g, "../outside.txt");
        assert!(!crate::setup::record::Record::open(&g).owned().iter().any(|o| o.contains("..")));

        // the full uninstall, through the record alone
        crate::setup::record::Record::open(&g).uninstall(None).unwrap();
        for rel in owned {
            assert!(!g.join(&rel).exists(), "{rel} went with the record");
        }
        assert!(!g.join("addons").exists(), "nothing of Loner-Strike's left");
        assert!(g.join("liblist.gam").is_file());
        let _ = std::fs::remove_dir_all(&root);
    }

    /// r63d Windows bench: what Loner-Strike writes over in a game outside a setup is kept first and
    /// put back by a full removal (a nav the bots learned over Valve's own Condition Zero nav, the
    /// main map rotation), and what it makes new there goes (note_write); a record opened before
    /// and saved after keeps the list.
    #[test]
    fn the_games_files_written_over_outside_a_setup_are_put_back() {
        let root = crate::sys::make_temp_dir(&std::env::temp_dir().join("loner-strike-tests"), "originals-").unwrap();
        let g = root.join("czero");
        std::fs::create_dir_all(g.join("maps")).unwrap();
        let valve = b"Valve's own de_dust2_cz nav".to_vec();
        std::fs::write(g.join("maps/de_dust2_cz.nav"), &valve).unwrap();
        std::fs::write(g.join("maps/de_dust2_cz.bsp"), b"map").unwrap();
        std::fs::write(g.join("mapcycle.txt"), "de_dust2_cz\r\nde_aztec_cz\r\n").unwrap();
        std::fs::write(g.join("maps/de_x.lineups.lsp"), "a community one").unwrap();
        // not set up: nothing kept, nothing made
        crate::setup::record::note_original(&g, "mapcycle.txt");
        assert!(!crate::setup::record::Record::path_in(&g).exists());
        let mut rec = crate::setup::record::Record::open(&g);
        rec.begin("foundation");
        rec.done("foundation", serde_json::json!(1)).unwrap();
        let mut open_before = crate::setup::record::Record::open(&g);

        // Maps › teach bots on a CZ map: the hidden server's nav over Valve's
        let learned = root.join("learned.nav");
        std::fs::write(&learned, b"the nav the bots learned").unwrap();
        let m = crate::navs::LocalMap { name: "de_dust2_cz".into(), game: "czero".into(), bsp: g.join("maps/de_dust2_cz.bsp") };
        crate::navs::install_nav(&root, &m, &learned, false).unwrap();
        assert_eq!(std::fs::read(g.join("maps/de_dust2_cz.nav")).unwrap(), b"the nav the bots learned");
        // twice: the first original is the one kept
        crate::navs::install_nav(&root, &m, &learned, false).unwrap();
        // the Rotation page over the game's mapcycle.txt (extras.rs), a Practice file over one that was there, one new
        crate::setup::record::note_original(&g, "mapcycle.txt");
        std::fs::write(g.join("mapcycle.txt"), "de_x\n").unwrap();
        crate::setup::record::note_write(&g, "maps/de_x.lineups.lsp");
        std::fs::write(g.join("maps/de_x.lineups.lsp"), "Loner-Strike's").unwrap();
        crate::setup::record::note_write(&g, "maps/de_x.practice.lsp");
        std::fs::write(g.join("maps/de_x.practice.lsp"), "drill").unwrap();
        crate::setup::record::note_original(&g, "../outside.txt");
        open_before.save().unwrap();

        let rec = crate::setup::record::Record::open(&g);
        let kept: Vec<String> = rec.data.extra[crate::setup::record::ORIGINALS].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect();
        assert_eq!(kept, ["mapcycle.txt", "maps/de_dust2_cz.nav", "maps/de_x.lineups.lsp"]);
        assert!(rec.owned().iter().any(|o| o == "maps/de_x.practice.lsp"));

        crate::setup::record::Record::open(&g).uninstall(None).unwrap();
        assert_eq!(std::fs::read(g.join("maps/de_dust2_cz.nav")).unwrap(), valve, "Valve's nav back");
        assert_eq!(std::fs::read_to_string(g.join("mapcycle.txt")).unwrap(), "de_dust2_cz\r\nde_aztec_cz\r\n");
        assert_eq!(std::fs::read_to_string(g.join("maps/de_x.lineups.lsp")).unwrap(), "a community one");
        assert!(!g.join("maps/de_x.practice.lsp").exists());
        assert!(!g.join("addons").exists(), "the kept copies went with the record");
        assert_eq!(crate::setup::verify_note(&g, "czero"), None);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The r63d sweep: every place the app writes into a player's game outside a setup (not the
    /// player's own work from a Tools page, which stays theirs), and how a full removal knows it:
    /// noted in the install record as it's written (note_owned / note_write / note_original), or
    /// removed by name or by what it says (setup::remove_leftovers, uninstall_game, Record::uninstall).
    /// A new writer into the game goes on this list with what records it.
    #[test]
    fn every_writer_into_the_game_is_recorded() {
        let writers: &[(&str, &str, &[&str])] = &[
            ("the bot voice pack (data/gm_botvoice)", include_str!("botvoice/pack.rs"), &["note_owned(game_dir, GAME_REL)"]),
            ("the soundboard (data/gm_micspam)", include_str!("botvoice/micspam.rs"), &["note_owned(game, GAME_DIR)"]),
            ("loner_start.cfg at each game start", include_str!("app_api.rs"), &["note_owned(game_dir, START_CFG)"]),
            ("Career's BotProfile_Career.db", include_str!("career/night.rs"), &["note_owned(dir, PROFILE)"]),
            ("Career's plan files (maps/<map>.career_*.lsp, career.knows)", include_str!("career/mod.rs"), &["note_owned(&g.dir, &rel)"]),
            ("Career's recordings folder (data/simrec)", include_str!("career/mod.rs"), &["note_owned(&g.dir, \"addons/amxmodx/data/simrec\")"]),
            ("gm_simrec and its recordings folder", include_str!("tools/health.rs"), &["\"addons/amxmodx/data/simrec\"]", "note_recorder(am);\n    write(&src, SIMREC_SMA)"]),
            ("Career's sprites (sprites/lonerstrike/career)", include_str!("career/feel/art.rs"), &["note_owned(dir, DIR)"]),
            ("Career's clan and skin models (models/player/lsc*, lss*)", include_str!("tools/playerskins.rs"), &["note_owned(d, &format!(\"models/player/{name}\"))"]),
            ("the auto radar's overviews", include_str!("tools/autoradar.rs"), &["note_owned(&game_dir, &format!(\"overviews/{}.{ext}\", m.name))", "note_owned(game_dir, &format!(\"maps/{}\""]),
            ("the auto radar's overviews made before they were noted", include_str!("setup/mod.rs"), &["autoradar::remove_all(game_dir)"]),
            ("the Radar maker's own radar over an auto one (the player's from then on)", include_str!("tools/overview.rs"), &["forget_owned("]),
            ("Practice's drill plan (maps/<map>.practice.lsp)", include_str!("practice/mod.rs"), &["note_write(&g.dir, &format!(\"maps/{map}.practice.lsp\"))"]),
            ("Practice's lineups (maps/<map>.lineups.lsp)", include_str!("practice/lineups.rs"), &["note_write(&game.dir, &format!(\"maps/{map}.lineups.lsp\"))"]),
            ("Game Mode Studio's debug notes (data/studio)", include_str!("tools/studio/debug.rs"), &["note_owned(game_dir, \"addons/amxmodx/data/studio\")", "note_dir(game_dir);\n    let _ = std::fs::write(", "note_dir(game_dir);\n    std::fs::create_dir_all"]),
            ("Game Mode Studio's debug commands", include_str!("tools/studio/mod.rs"), &["debug::note_dir(&game.dir);\n        debug::send("]),
            ("Demos' ls_playdemo.cfg", include_str!("tools/demos.rs"), &["note_owned(&dir, PLAY_CFG)"]),
            ("the Ham Sandwich module that replaced ours, kept aside", include_str!("hamguard.rs"), &["note_owned(game_dir, &rel"]),
            ("Maps › teach bots over a nav that was there", include_str!("navs.rs"), &["note_original(game_dir, &format!(\"maps/{}\""]),
            ("the Rotation page over the game's mapcycle.txt", include_str!("extras.rs"), &["note_original(&g.dir, &cycle_name(&g.dir))"]),
            ("the nav pack (its ledger), and the files 1.1.0 laid unnoted", include_str!("setup/record.rs"), &["navpack::undo(&self.game)", "navpack::remove_unnoted(&self.game)", "self.put_back_originals()", "self.remove_owned()", "clean_userconfig(&self.game)"]),
            ("the Game Mode Menu's plugin lists and the admins block", include_str!("setup/mod.rs"), &["[\"plugins-gamemode.ini\", \"plugins-gmaddons.ini\"]", "admins::strip_users("]),
            ("the health check's liblist.gam copies and the brain's logs", include_str!("setup/mod.rs"), &["liblist.gam.steam-", "ls_crash.log"]),
            // linuxfix2-120 (the Ubuntu bench's Remove everything left these):
            ("the auto radar's lines in a map's own .res", include_str!("tools/autoradar.rs"), &["note_original(game_dir, &format!(\"maps/{}\", name.to_string_lossy()))"]),
            // (not recorded, so left in place and named in the summary: the owner's rule)
            ("the auto radar's lines in a map's own .res from before the record kept it", include_str!("setup/record.rs"), &["out.extend(maybe_yours_res(game));", "crate::tools::autoradar::res_with_its_lines(game)"]),
            (
                "what AMX Mod X and every plugin write as they run (data: csstats.dat, vaults, each plugin's data; logs; cmdaccess.ini), and Ham copies kept aside: gone with an AMX Mod X put in fresh, else named",
                include_str!("setup/record.rs"),
                &[
                    "\"addons/amxmodx/data\", \"addons/amxmodx/logs\", \"addons/amxmodx/configs/cmdaccess.ini\"",
                    "self.data.extra.insert(AMXX_BEFORE.into(), Value::from(existed));",
                    "out.extend(ham_copies(game));",
                ],
            ),
            // (a game's Remove keeps them on purpose; Remove everything and the uninstaller take them)
            ("...decided at each game's removal, from the record", include_str!("setup/mod.rs"), &["record::note_amxx_at_removal(&plan.install.hl.join(g), rec.amxx_ours());"]),
            ("...taken by Remove everything", include_str!("app_api.rs"), &["failed.extend(crate::setup::record::remove_runtime(game_dir, true));", "crate::setup::record::maybe_yours(game_dir, amxx_ours)"]),
            ("...taken by the Windows uninstaller", include_str!("uninstall.rs"), &["crate::setup::record::remove_runtime(game_dir, true)"]),
            ("the removals' summaries of what was left in place", include_str!("setup/mod.rs"), &["record::maybe_yours_res(&plan.install.hl.join(g))", "if let Some(text) = left_in_place_note(&left) {"]),
            ("...and Remove everything's", include_str!("app_api.rs"), &["\"left_in_place\": note"]),
        ];
        for (what, src, needles) in writers {
            // (a Windows checkout's line ends)
            let src = src.replace("\r\n", "\n");
            for n in *needles {
                assert!(src.contains(n), "{what}: no {n:?}");
            }
        }
        // AMX Mod X's module on every platform's game (the Linux one's too: the Ubuntu bench)
        for module in [crate::gamebin::WINDOWS_FLAVOR.amxx_mm, crate::gamebin::LINUX_FLAVOR.amxx_mm] {
            assert!(crate::setup::record::AMXX_MODULES.contains(&module), "{module}");
        }
        // every vault Loner-Strike's plugins and mods keep, so one goes from an AMX Mod X the player
        // had too (record.rs OUR_VAULTS): each nvault_open("name") in their sources
        let repo = crate::setup::repo_root();
        let mut opened = std::collections::BTreeSet::new();
        let re = regex::Regex::new(r#"nvault_open\s*\(\s*"([^"]+)""#).unwrap();
        fn walk(d: &Path, out: &mut Vec<PathBuf>) {
            for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
                let p = e.path();
                if p.is_dir() {
                    walk(&p, out);
                } else if p.extension().is_some_and(|x| x == "sma" || x == "inc") {
                    out.push(p);
                }
            }
        }
        let mut files = vec![];
        for d in ["plugins", "mods"] {
            walk(&repo.join(d), &mut files);
        }
        assert!(files.len() > 50, "the plugins' sources: {}", repo.display());
        for f in files {
            let t = String::from_utf8_lossy(&std::fs::read(&f).unwrap()).to_string();
            for c in re.captures_iter(&t) {
                opened.insert(c[1].to_string());
            }
        }
        assert!(opened.contains("gm_people"), "{opened:?}");
        for v in &opened {
            assert!(crate::setup::record::OUR_VAULTS.contains(&v.as_str()), "{v}'s vault isn't in record.rs OUR_VAULTS");
        }
        // and the in-app Remove everything runs the same full removal before its own pass
        assert!(include_str!("setup/mod.rs").replace("\r\n", "\n").contains("rec.uninstall(None)?;\n                remove_leftovers(&plan.install.hl.join(g));"));
    }

    #[test]
    fn the_flag_is_the_uninstallers_only() {
        assert_eq!(FLAG, "--uninstall-cleanup");
        assert!(wanted().is_none(), "a test run isn't the uninstaller");
    }
}
