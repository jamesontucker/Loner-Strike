//! Secret files Loner-Strike and its plugins keep in a game's or server's folder
//! (addons/amxmodx/data/gamemodes). They're named .ini because the engine never lets a player
//! download a .ini or .cfg file (its download filter), while it does serve .txt and .json files
//! from the game folder to anyone who asks (`dlfile`). 1.1.0 and earlier used .txt/.json names:
//! `migrate` moves those over and deletes the old file (servers on this computer at app start,
//! at a start and on the first status read; the player's own game with `ready_game`; a Linux
//! server's machine with `migrate_sh`; the plugin does the same as a map loads).

use std::path::{Path, PathBuf};

/// The panel's RCON password, shared with the plugin (gamemodes.sma apply_panel_rcon)
pub const PANEL_RCON: &str = "panel_rcon.ini";
/// The server's name and join password (JSON), as the Friends tab and Server settings write it
pub const FRIENDS: &str = "friends.ini";
/// A one-time owner claim: the SHA-256 of the code (servers::owner_claim_args)
pub const OWNER_CLAIM: &str = "owner_claim.ini";
/// What the plugin answered a claim with (servers::fold_claim)
pub const OWNER_CLAIMED: &str = "owner_claimed.ini";
/// Claimed Owners' standing passwords from 1.2's first versions ("<ID> <password>" lines), on
/// their way out (servers::retire_owner_passwords)
pub const OWNER_PASSWORDS: &str = "owner_passwords.ini";
/// The /link codes for the plugin to show (roles.rs deliver)
pub const LSLINK_ANSWERS: &str = "lslink/answers.ini";

/// (old name, new name, whether the old one's contents carry over) in the data folder. An old
/// plain-text claim code is only deleted: claims are hashed now.
pub const RENAMED: &[(&str, &str, bool)] = &[
    ("panel_rcon.txt", PANEL_RCON, true),
    ("friends.json", FRIENDS, true),
    ("owner_claim.txt", OWNER_CLAIM, false),
    ("owner_claimed.txt", OWNER_CLAIMED, true),
    ("lslink/answers.txt", LSLINK_ANSWERS, true),
];

/// Every secret file name, old and new (never copied to a new server, uploaded or listed)
pub fn is_secret(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    let base = n.rsplit('/').next().unwrap_or(&n);
    RENAMED.iter().any(|(old, new, _)| base == old.rsplit('/').next().unwrap_or(old) || base == new.rsplit('/').next().unwrap_or(new)) || base == OWNER_PASSWORDS
}

fn old_name(name: &str) -> Option<&'static str> {
    RENAMED.iter().find(|(_, new, keep)| *new == name && *keep).map(|(old, _, _)| *old)
}

/// The file to read `name` from: the .ini one, else (a folder not moved over yet) the old one
/// when it's there, else the .ini one.
pub fn path(data: &Path, name: &str) -> PathBuf {
    let new = data.join(name);
    if !new.exists() {
        if let Some(old) = old_name(name).map(|o| data.join(o)).filter(|o| o.is_file()) {
            return old;
        }
    }
    new
}

/// The file's text, trimmed (None: not there or empty)
pub fn read(data: &Path, name: &str) -> Option<String> {
    std::fs::read_to_string(path(data, name)).ok().map(|t| t.trim().to_string()).filter(|t| !t.is_empty())
}

/// Moves a data folder's old secret files to their .ini names. An old file is only deleted once
/// the .ini one has the same content, so nothing is lost when a file is locked or can't be
/// written: it stays, and the next call tries again. Returns how many old files went.
pub fn migrate(data: &Path) -> usize {
    let mut n = 0;
    for (old, new, keep) in RENAMED {
        let (o, nw) = (data.join(old), data.join(new));
        if !o.is_file() {
            continue;
        }
        if *keep {
            if !nw.exists() {
                if std::fs::rename(&o, &nw).is_ok() {
                    n += 1;
                    continue;
                }
                // (held open by another program: copied, the old one goes when it's let go)
                if let Ok(bytes) = std::fs::read(&o) {
                    let _ = crate::sys::write_secret(&nw, &bytes);
                }
            }
            let same = matches!((std::fs::read(&o), std::fs::read(&nw)), (Ok(a), Ok(b)) if a == b);
            if !same {
                continue;
            }
        }
        if std::fs::remove_file(&o).is_ok() {
            n += 1;
        }
    }
    n
}

/// What migrate_sh prints for a file that couldn't be moved: tried again later
pub const NOT_MOVED: &str = "@@LS-NOT-MOVED";

/// The player's own game, before the app hosts or launches from it (and when the app opens):
/// its secret files under their .ini names, whatever version its plugins are. A plugin from
/// before 1.2 only reads the RCON password from panel_rcon.txt, so panel control would be lost
/// with that file; but every version runs friends.cfg as a map starts (and again 4 s in), so the
/// password goes in there too (a .cfg is never served). A server on this computer gets the same
/// at a start (its plugins can be old too, when an update's didn't build). A game without Loner-Strike's plugin is
/// left alone.
pub fn ready_game(game_dir: &Path) {
    let data = game_dir.join("addons/amxmodx/data/gamemodes");
    if !data.is_dir() || !game_dir.join("addons/amxmodx/plugins/gamemodes.amxx").is_file() {
        return;
    }
    // friends.cfg first: if it can't be written, the old file stays for the old plugin
    if let Some(pw) = read(&data, PANEL_RCON).filter(|p| p.chars().all(|c| c.is_ascii_graphic() && c != '"')) {
        let cfg = data.join("friends.cfg");
        let old = match crate::sys::read_latin1(&cfg) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(_) => return,
        };
        let new = with_rcon_line(&old, &pw);
        if new != old && crate::sys::write_secret_latin1(&cfg, &new).is_err() {
            return;
        }
    }
    migrate(&data);
    tighten(game_dir);
}

/// Whether a friends.cfg line is the one `ready_game` writes
pub fn is_rcon_line(line: &str) -> bool {
    line.trim_start().to_ascii_lowercase().starts_with("rcon_password")
}

/// friends.cfg with its rcon_password line set to `pw`, the rest kept as it is
fn with_rcon_line(text: &str, pw: &str) -> String {
    let mut lines: Vec<&str> = text.lines().filter(|l| !is_rcon_line(l)).collect();
    if lines.is_empty() {
        lines.push("// Written by Loner-Strike");
    }
    format!("{}\nrcon_password \"{pw}\"\n", lines.join("\n"))
}

/// `migrate` for a Linux server's machine, as a shell line (`data`: its data folder there,
/// already quoted for the shell). Prints NOT_MOVED when a file couldn't be moved (kept there).
pub fn migrate_sh(data: &str) -> String {
    let mut out = format!("D={data}; ");
    for (old, new, keep) in RENAMED {
        let go = if *keep {
            format!("[ -e \"$D/{new}\" ] || mv -f \"$D/{old}\" \"$D/{new}\" || echo {NOT_MOVED}; if cmp -s \"$D/{old}\" \"$D/{new}\"; then rm -f \"$D/{old}\"; fi")
        } else {
            format!("rm -f \"$D/{old}\"")
        };
        out.push_str(&format!("if [ -f \"$D/{old}\" ]; then {go}; fi; "));
    }
    out.push_str("true");
    out
}

/// The secret files in a game folder the app keeps to this user (sys::write_secret): the game
/// runs as this user, so it still reads them
const PRIVATE: &[&str] = &[
    "addons/amxmodx/data/gamemodes/panel_rcon.ini",
    "addons/amxmodx/data/gamemodes/friends.ini",
    "addons/amxmodx/data/gamemodes/owner_passwords.ini",
    "addons/amxmodx/configs/users.ini",
    "lsrcon.cfg",
];

/// A game folder's secret files from before sys::write_secret made readable by this user only
pub fn tighten(game_dir: &Path) {
    for f in PRIVATE {
        crate::sys::tighten_secret(&game_dir.join(f));
    }
}

/// `tighten` for a Linux server's machine, after migrate_sh (its $D). Only when the server's
/// service runs as the user we sign in as (as the app sets it up): one changed by hand to run
/// as another user keeps its files readable to it.
pub fn tighten_sh(unit: &str) -> String {
    let files: Vec<String> = PRIVATE.iter().map(|f| format!("\"$D/../../../../{f}\"")).collect();
    format!(
        "if [ \"$(systemctl show -p User --value {unit} 2>/dev/null)\" = \"$(id -un)\" ]; then for f in {}; do if [ -f \"$f\" ] && [ -O \"$f\" ]; then chmod go-rwx \"$f\"; fi; done; fi; true",
        files.join(" ")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_secret_files_move_to_ini_names() {
        let d = std::env::temp_dir().join(format!("ls-secrets-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("lslink")).unwrap();
        std::fs::write(d.join("panel_rcon.txt"), "Rcon123\n").unwrap();
        std::fs::write(d.join("friends.json"), r#"{"name":"x","password":"pw"}"#).unwrap();
        std::fs::write(d.join("owner_claim.txt"), "plaincode").unwrap();
        std::fs::write(d.join("lslink/answers.txt"), "1 STEAM_0:0:1 show AB\n").unwrap();
        // before: read from the old names
        assert_eq!(read(&d, PANEL_RCON).as_deref(), Some("Rcon123"));
        assert_eq!(migrate(&d), 4);
        assert_eq!(read(&d, PANEL_RCON).as_deref(), Some("Rcon123"));
        assert!(std::fs::read_to_string(d.join(FRIENDS)).unwrap().contains("\"pw\""));
        assert!(d.join(LSLINK_ANSWERS).is_file());
        for (old, _, _) in RENAMED {
            assert!(!d.join(old).exists(), "{old} left");
        }
        // a plain-text claim never becomes a hashed one
        assert!(!d.join(OWNER_CLAIM).exists());
        // an old file beside a .ini one: only deleted when nothing in it would be lost
        std::fs::write(d.join("panel_rcon.txt"), "Other\n").unwrap();
        assert_eq!(migrate(&d), 0);
        assert_eq!(std::fs::read_to_string(d.join("panel_rcon.txt")).unwrap(), "Other\n");
        assert_eq!(read(&d, PANEL_RCON).as_deref(), Some("Rcon123"));
        std::fs::write(d.join("panel_rcon.txt"), "Rcon123\n").unwrap();
        assert_eq!(migrate(&d), 1);
        assert_eq!(read(&d, PANEL_RCON).as_deref(), Some("Rcon123"));
        assert_eq!(migrate(&d), 0);
        let _ = std::fs::remove_dir_all(&d);
    }

    /// The game's secrets are this user's alone, old ones too; a link is followed, not replaced
    #[cfg(unix)]
    #[test]
    fn secrets_are_this_users_only() {
        use std::os::unix::fs::PermissionsExt;
        let g = std::env::temp_dir().join(format!("ls-private-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&g);
        let mode = |p: &Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
        for f in PRIVATE {
            let p = g.join(f);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(&p, "x").unwrap();
            std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o644)).unwrap();
        }
        tighten(&g);
        for f in PRIVATE {
            assert_eq!(mode(&g.join(f)), 0o600, "{f}");
        }
        let rcon = g.join("addons/amxmodx/data/gamemodes").join(PANEL_RCON);
        std::fs::set_permissions(&rcon, std::fs::Permissions::from_mode(0o644)).unwrap();
        crate::sys::write_secret(&rcon, b"new\n").unwrap();
        assert_eq!((mode(&rcon), std::fs::read_to_string(&rcon).unwrap().as_str()), (0o600, "new\n"));
        let link = g.join("linked.ini");
        std::os::unix::fs::symlink(&rcon, &link).unwrap();
        crate::sys::write_secret_latin1(&link, "both\n").unwrap();
        assert!(std::fs::symlink_metadata(&link).unwrap().file_type().is_symlink());
        assert_eq!(std::fs::read_to_string(&rcon).unwrap(), "both\n");
        let _ = std::fs::remove_dir_all(&g);
    }

    /// A folder that can't be changed: nothing lost, and moved once it can be
    #[cfg(unix)]
    #[test]
    fn a_read_only_folder_keeps_its_secrets() {
        use std::os::unix::fs::PermissionsExt;
        let d = std::env::temp_dir().join(format!("ls-secretsro-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("panel_rcon.txt"), "Rcon123\n").unwrap();
        std::fs::set_permissions(&d, std::fs::Permissions::from_mode(0o555)).unwrap();
        // (root can write there all the same: nothing to see then)
        if std::fs::write(d.join("probe"), "x").is_err() {
            assert_eq!(migrate(&d), 0);
            assert_eq!(read(&d, PANEL_RCON).as_deref(), Some("Rcon123"), "read from the old name meanwhile");
        }
        std::fs::set_permissions(&d, std::fs::Permissions::from_mode(0o755)).unwrap();
        assert_eq!(migrate(&d), 1);
        assert!(d.join(PANEL_RCON).is_file() && !d.join("panel_rcon.txt").exists());
        let _ = std::fs::remove_dir_all(&d);
    }

    /// A file another program holds open: copied, and the old one goes once it's let go
    #[cfg(windows)]
    #[test]
    fn a_locked_file_keeps_its_secret() {
        use std::os::windows::fs::OpenOptionsExt;
        let d = std::env::temp_dir().join(format!("ls-secretslock-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let old = d.join("panel_rcon.txt");
        std::fs::write(&old, "Rcon123\n").unwrap();
        // (FILE_SHARE_READ alone: it can't be renamed or deleted)
        let held = std::fs::OpenOptions::new().read(true).share_mode(1).open(&old).unwrap();
        assert_eq!(migrate(&d), 0);
        assert!(old.is_file());
        assert_eq!(read(&d, PANEL_RCON).as_deref(), Some("Rcon123"));
        drop(held);
        assert_eq!(migrate(&d), 1);
        assert!(!old.exists());
        assert_eq!(read(&d, PANEL_RCON).as_deref(), Some("Rcon123"));
        let _ = std::fs::remove_dir_all(&d);
    }

    /// The player's own game: moved over whatever its plugins are, with the RCON password where
    /// a plugin that only knows the old file name still gets it (friends.cfg)
    #[test]
    fn own_game_moves_over_and_keeps_panel_control() {
        let g = std::env::temp_dir().join(format!("ls-owngame-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&g);
        let d = g.join("addons/amxmodx/data/gamemodes");
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("panel_rcon.txt"), "Rcon123\n").unwrap();
        // no Loner-Strike there: nothing touched
        ready_game(&g);
        assert!(d.join("panel_rcon.txt").is_file() && !d.join("friends.cfg").exists());
        std::fs::create_dir_all(g.join("addons/amxmodx/plugins")).unwrap();
        std::fs::write(g.join("addons/amxmodx/plugins/gamemodes.amxx"), "x").unwrap();
        std::fs::write(d.join("friends.json"), "{}").unwrap();
        std::fs::write(d.join("friends.cfg"), "hostname \"Me\"\nrcon_password \"stale\"\nsv_password \"pw\"\n").unwrap();
        ready_game(&g);
        assert!(!d.join("panel_rcon.txt").exists() && !d.join("friends.json").exists());
        assert_eq!(read(&d, PANEL_RCON).as_deref(), Some("Rcon123"));
        let cfg = std::fs::read_to_string(d.join("friends.cfg")).unwrap();
        assert_eq!(cfg, "hostname \"Me\"\nsv_password \"pw\"\nrcon_password \"Rcon123\"\n");
        // again: the same
        ready_game(&g);
        assert_eq!(std::fs::read_to_string(d.join("friends.cfg")).unwrap(), cfg);
        let _ = std::fs::remove_dir_all(&g);
    }

    #[test]
    fn a_machines_files_stay_readable_to_another_user() {
        let sh = tighten_sh("lonerstrike-x");
        assert!(sh.starts_with("if [ \"$(systemctl show -p User --value lonerstrike-x 2>/dev/null)\" = \"$(id -un)\" ]"));
        assert!(sh.contains("[ -O \"$f\" ]") && sh.contains("\"$D/../../../../addons/amxmodx/configs/users.ini\"") && sh.contains("\"$D/../../../../lsrcon.cfg\""));
    }

    #[test]
    fn the_engine_refuses_every_secret_name() {
        for (_, new, _) in RENAMED {
            assert!(new.ends_with(".ini"), "{new}");
        }
        assert!(OWNER_PASSWORDS.ends_with(".ini"));
        assert!(is_secret("panel_rcon.txt") && is_secret("PANEL_RCON.INI") && is_secret("friends.json") && is_secret("answers.ini") && is_secret(OWNER_PASSWORDS));
        assert!(!is_secret("global.cfg") && !is_secret("gags.txt"));
        let sh = migrate_sh("'/srv/x/cstrike/addons/amxmodx/data/gamemodes'");
        assert!(sh.contains("if cmp -s \"$D/panel_rcon.txt\" \"$D/panel_rcon.ini\"; then rm -f \"$D/panel_rcon.txt\"; fi"), "{sh}");
        assert!(sh.contains("mv -f \"$D/panel_rcon.txt\" \"$D/panel_rcon.ini\"") && sh.contains("rm -f \"$D/owner_claim.txt\""));
        assert!(!sh.contains("\"$D/owner_claim.ini\""), "an old claim code is never moved");
    }
}
