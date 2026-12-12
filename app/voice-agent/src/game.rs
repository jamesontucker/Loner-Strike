//! Talking to the game server without RCON (RCON's password would land in the server's console
//! log, which the console page and crash reports show): a folder next to the server's data,
//! `addons/amxmodx/data/gamemodes/lsvoice/`. ls-voice writes one file per request, `<n>.cmd`:
//! "feed <port>" (where the engine sends players' voice), "ask <userid> <words>" (a line the bots
//! answer), "heard <userid> <words>" / "miss <userid>" (what was heard, or that nothing was, shown
//! to that player alone), "talk host <1|0>" (Play voice hears the host talking: bots wait) or "state <starting|ready>"; gm_extras.amxx reads and removes them, and every 10 s writes
//! `status.txt` (the map, then the bots' names), which also says the server is up.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

pub struct Game {
    dir: PathBuf,
    n: AtomicU64,
    /// said once: the folder can't be written
    warned: std::sync::atomic::AtomicBool,
}

impl Game {
    /// The folder beside the server's data folder (where panel_rcon.txt is).
    pub fn beside(data_file: &Path) -> Game {
        let dir = data_file.parent().unwrap_or(Path::new(".")).join("lsvoice");
        let _ = std::fs::create_dir_all(&dir);
        Game { dir, n: AtomicU64::new(0), warned: std::sync::atomic::AtomicBool::new(false) }
    }

    /// The folder in a game's data folder (addons/amxmodx/data/gamemodes): Play voice, which
    /// has no server entry or password file to go by.
    pub fn in_dir(data: &Path) -> Game {
        let dir = data.join("lsvoice");
        let _ = std::fs::create_dir_all(&dir);
        Game { dir, n: AtomicU64::new(0), warned: std::sync::atomic::AtomicBool::new(false) }
    }

    /// One request for the plugin (written whole, then renamed, so it's never read half done).
    pub fn send(&self, line: &str) -> bool {
        let line: String = line.chars().filter(|c| !c.is_control()).collect();
        let n = self.n.fetch_add(1, Ordering::SeqCst);
        let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
        let name = format!("{stamp}-{}-{n}", std::process::id());
        let tmp = self.dir.join(format!("{name}.tmp"));
        // (a new file, never through a link put at its name: this folder is the game's too, and the
        // unit's ReadWritePaths were resolved when it started)
        let write = || -> std::io::Result<()> {
            use std::io::Write;
            let mut o = std::fs::OpenOptions::new();
            o.write(true).create_new(true);
            #[cfg(target_os = "linux")]
            {
                use std::os::unix::fs::OpenOptionsExt;
                o.custom_flags(0o400000); // O_NOFOLLOW (x86-64)
            }
            o.open(&tmp)?.write_all(format!("{line}\n").as_bytes())
        };
        match write().and_then(|_| std::fs::rename(&tmp, self.dir.join(format!("{name}.cmd")))) {
            Ok(()) => true,
            Err(e) => {
                if !self.warned.swap(true, Ordering::SeqCst) {
                    eprintln!("ls-voice: can't write to {} ({e}): the game can't be told anything. Update the server's files from Loner-Strike.", self.dir.display());
                }
                false
            }
        }
    }

    /// Requests nobody picked up (no gm_extras, or an older one): removed after a minute, so they
    /// don't pile up. True when there were some.
    pub fn sweep(&self) -> bool {
        let mut any = false;
        for e in std::fs::read_dir(&self.dir).into_iter().flatten().flatten() {
            let p = e.path();
            let old = e.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|a| a > Duration::from_secs(60));
            if old && p.extension().is_some_and(|x| x == "cmd" || x == "tmp") {
                let _ = std::fs::remove_file(&p);
                any = true;
            }
        }
        any
    }

    /// The bots' names and the map, from the plugin's status.txt; None when it's older than a
    /// minute (the server, or Loner-Strike's plugin, isn't running).
    pub fn status(&self) -> Option<(Vec<String>, String)> {
        let p = self.dir.join("status.txt");
        let age = std::fs::metadata(&p).and_then(|m| m.modified()).ok()?.elapsed().ok()?;
        if age > Duration::from_secs(60) {
            return None;
        }
        Some(parse_status(&std::fs::read_to_string(&p).ok()?))
    }

    /// What the engine's voice feed is set to, by the plugin's status.txt (None: not said).
    pub fn feed(&self) -> Option<i64> {
        let text = std::fs::read_to_string(self.dir.join("status.txt")).ok()?;
        text.lines().find_map(|l| l.strip_prefix("feed ")).and_then(|v| v.trim().parse().ok())
    }
}

pub fn parse_status(text: &str) -> (Vec<String>, String) {
    let mut bots = Vec::new();
    let mut map = String::new();
    for l in text.lines() {
        if let Some(m) = l.strip_prefix("map ") {
            map = m.trim().to_string();
        } else if let Some(b) = l.strip_prefix("bot ") {
            if !b.trim().is_empty() {
                bots.push(b.trim().to_string());
            }
        }
    }
    (bots, map)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_that_cant_be_written_says_so_once() {
        let g = Game { dir: PathBuf::from("/nonexistent-ls-voice-dir/lsvoice"), n: AtomicU64::new(0), warned: std::sync::atomic::AtomicBool::new(false) };
        assert!(!g.send("feed 1") && !g.send("feed 1"));
        assert!(g.warned.load(Ordering::SeqCst));
    }

    #[test]
    fn requests_and_status_through_the_folder() {
        let d = std::env::temp_dir().join(format!("ls-voice-game-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let g = Game::beside(&d.join("panel_rcon.txt"));
        assert!(g.status().is_none());
        assert!(g.send("feed 27615") && g.send("ask 3 \"rush b\nquit"));
        let mut cmds: Vec<String> = std::fs::read_dir(d.join("lsvoice")).unwrap().flatten().map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x == "cmd")).map(|p| std::fs::read_to_string(p).unwrap()).collect();
        cmds.sort();
        assert_eq!(cmds, vec!["ask 3 \"rush bquit\n".to_string(), "feed 27615\n".to_string()]);
        std::fs::write(d.join("lsvoice/status.txt"), "map de_dust2\nbot Kyle\nbot  \nbot Zoë [LS]\n").unwrap();
        assert_eq!(g.status(), Some((vec!["Kyle".to_string(), "Zoë [LS]".to_string()], "de_dust2".to_string())));
        assert_eq!(g.feed(), None);
        std::fs::write(d.join("lsvoice/status.txt"), "map de_dust2\nfeed 27615\nchannel 1\n").unwrap();
        assert_eq!(g.feed(), Some(27615));
        // nothing picked them up: gone after a minute (made old here)
        let old = std::time::SystemTime::now() - Duration::from_secs(120);
        for e in std::fs::read_dir(d.join("lsvoice")).unwrap().flatten() {
            if e.path().extension().is_some_and(|x| x == "cmd") {
                std::fs::File::options().write(true).open(e.path()).unwrap().set_modified(old).unwrap();
            }
        }
        assert!(g.sweep());
        assert!(!g.sweep());
        std::fs::remove_dir_all(&d).unwrap();
    }
}
