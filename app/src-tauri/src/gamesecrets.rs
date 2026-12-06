//! Secret files Loner-Strike and its plugins keep in a game's or server's folder
//! (addons/amxmodx/data/gamemodes). They're named .ini because the engine never lets a player
//! download a .ini or .cfg file (its download filter), while it does serve .txt and .json files
//! from the game folder to anyone who asks (`dlfile`). 1.1.0 and earlier used .txt/.json names:
//! `migrate` moves those over and deletes the old file (servers on this computer at app start,
//! at a start and on the first status read; a Linux server's machine with `migrate_sh`; the
//! plugin does the same as a map loads).

use std::path::{Path, PathBuf};

/// The panel's RCON password, shared with the plugin (gamemodes.sma apply_panel_rcon)
pub const PANEL_RCON: &str = "panel_rcon.ini";
/// The server's name and join password (JSON), as the Friends tab and Server settings write it
pub const FRIENDS: &str = "friends.ini";
/// A one-time owner claim: the SHA-256 of the code (servers::owner_claim_args)
pub const OWNER_CLAIM: &str = "owner_claim.ini";
/// What the plugin answered a claim with (servers::fold_claim)
pub const OWNER_CLAIMED: &str = "owner_claimed.ini";
/// The AMX Mod X passwords of claimed Owners without Steam ("<ID> <password>" lines)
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

/// Moves a data folder's old secret files to their .ini names and deletes the old ones (an old
/// file next to a .ini one is stale: deleted). Returns how many old files went.
pub fn migrate(data: &Path) -> usize {
    let mut n = 0;
    for (old, new, keep) in RENAMED {
        let (o, nw) = (data.join(old), data.join(new));
        if !o.is_file() {
            continue;
        }
        if *keep && !nw.exists() && std::fs::rename(&o, &nw).is_ok() {
            n += 1;
            continue;
        }
        if std::fs::remove_file(&o).is_ok() {
            n += 1;
        }
    }
    n
}

/// `migrate` for a Linux server's machine, as a shell line (`data`: its data folder there,
/// already quoted for the shell)
pub fn migrate_sh(data: &str) -> String {
    let mut out = format!("D={data}; ");
    for (old, new, keep) in RENAMED {
        let mv = if *keep { format!("[ -e \"$D/{new}\" ] || mv -f \"$D/{old}\" \"$D/{new}\"; ") } else { String::new() };
        out.push_str(&format!("if [ -f \"$D/{old}\" ]; then {mv}rm -f \"$D/{old}\"; fi; "));
    }
    out.push_str("true");
    out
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
        // an old file beside a newer .ini: the old one goes, the .ini stays
        std::fs::write(d.join("panel_rcon.txt"), "Stale\n").unwrap();
        assert_eq!(migrate(&d), 1);
        assert_eq!(read(&d, PANEL_RCON).as_deref(), Some("Rcon123"));
        assert_eq!(migrate(&d), 0);
        let _ = std::fs::remove_dir_all(&d);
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
        assert!(sh.contains("mv -f \"$D/panel_rcon.txt\" \"$D/panel_rcon.ini\"") && sh.contains("rm -f \"$D/owner_claim.txt\""));
        assert!(!sh.contains("\"$D/owner_claim.ini\""), "an old claim code is never moved");
    }
}
