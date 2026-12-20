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
//! What it did goes to %TEMP%\loner-strike-uninstall.log. Exit codes: 0 done; 3 the game is
//! running (nothing changed: the uninstaller asks to close it and tries again); 1 a game
//! couldn't be put back completely (the uninstaller says so and asks whether to go on).

use std::io::Write;
use std::path::{Path, PathBuf};

pub const FLAG: &str = "--uninstall-cleanup";
pub const KEEP_GAME: &str = "--keep-game";

/// Whether the app was started by the uninstaller (the flag), and with --keep-game.
pub fn wanted() -> Option<bool> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    args.iter().any(|a| a == FLAG).then(|| args.iter().any(|a| a == KEEP_GAME))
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

pub fn run(keep_game: bool) -> i32 {
    let mut log = Log(std::fs::File::create(std::env::temp_dir().join("loner-strike-uninstall.log")).ok());
    log.say(&format!("Loner-Strike {} uninstall cleanup (keep the game as it is: {keep_game})", env!("CARGO_PKG_VERSION")));
    let mut code = 0;
    if !keep_game {
        code = put_games_back(&mut log);
        if code == 3 {
            return 3;
        }
    }
    remove_firewall_rules(&mut log);
    code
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
    for (install, g) in games {
        let where_ = install.hl.join(&g);
        match put_back(&install, &g, &res) {
            Ok(()) => log.say(&format!("Put back the way Steam had it: {}", where_.display())),
            Err(e) => {
                code = 1;
                log.say(&format!("Couldn't put {} back completely: {e}", where_.display()));
            }
        }
    }
    code
}

/// Library › Mods › Remove for one game, run here (setup::uninstall_now).
fn put_back(install: &crate::steam::Install, game: &str, res: &Path) -> Result<(), String> {
    let plan = crate::setup::plan_uninstall(install.clone(), &[game.to_string()], None, res)?;
    let hl = install.hl.clone();
    let store = std::sync::Arc::new(crate::gamebanana::MapStore::new(&hl, &hl.join(game), &crate::sys::app_dir(), std::sync::Arc::new(std::sync::Mutex::new(None))));
    crate::setup::uninstall_now(plan, res, Some(store))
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

fn remove_firewall_rules(log: &mut Log) {
    if !cfg!(windows) {
        return;
    }
    match crate::winfirewall::remove_rules(&rule_folders()) {
        Ok(0) => log.say("No firewall rules of Loner-Strike's to remove."),
        Ok(n) => log.say(&format!("Removed {n} firewall rules (Loner-Strike's and the ones Windows made for its programs).")),
        Err(e) => log.say(&format!("The firewall rules weren't removed: {e}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn the_flag_is_the_uninstallers_only() {
        assert_eq!(FLAG, "--uninstall-cleanup");
        assert!(wanted().is_none(), "a test run isn't the uninstaller");
    }
}
