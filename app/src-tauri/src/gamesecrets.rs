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
/// A new panel RCON password: 24 letters, digits, - and _ (safe inside the quotes of a cfg line)
pub fn new_panel_password() -> String {
    use rand::Rng;
    const CHARS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut rng = rand::thread_rng();
    (0..24).map(|_| CHARS[rng.gen_range(0..CHARS.len())] as char).collect()
}

/// Writes the panel's RCON password file with a new password when the data folder has none
/// (a server's setup, here or on another machine: it's there before anything asks the server)
pub fn ensure_panel_password(data: &Path) -> Result<(), String> {
    if read(data, PANEL_RCON).is_some() {
        return Ok(());
    }
    std::fs::create_dir_all(data).map_err(|e| e.to_string())?;
    crate::sys::write_secret(&data.join(PANEL_RCON), format!("{}\n", new_panel_password()).as_bytes()).map_err(|e| e.to_string())
}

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

/// Every secret file name, old and new (never copied to a new server, uploaded or listed); the
/// game's one-shot start cfg too (steam.rs CMDLINE_CFG: it can hold a join password)
pub fn is_secret(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    let base = n.rsplit('/').next().unwrap_or(&n);
    base == crate::steam::CMDLINE_CFG || RENAMED.iter().any(|(old, new, _)| base == old.rsplit('/').next().unwrap_or(old) || base == new.rsplit('/').next().unwrap_or(new)) || base == OWNER_PASSWORDS || is_old_copy(base)
}

/// Whether a file name is a copy `migrate` kept of an old secret file that differed from its .ini
/// one ("panel_rcon.old.ini", "panel_rcon.old2.ini")
pub fn is_old_copy(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    RENAMED.iter().filter(|(_, _, keep)| *keep).any(|(_, new, _)| {
        let stem = new.rsplit('/').next().unwrap_or(new).trim_end_matches(".ini");
        n.strip_prefix(stem).and_then(|r| r.strip_prefix(".old")).and_then(|r| r.strip_suffix(".ini")).is_some_and(|r| r.bytes().all(|b| b.is_ascii_digit()))
    })
}

/// Whether a file is there with something in it
fn usable(p: &Path) -> bool {
    std::fs::read(p).is_ok_and(|b| !b.trim_ascii().is_empty())
}

fn old_name(name: &str) -> Option<&'static str> {
    RENAMED.iter().find(|(_, new, keep)| *new == name && *keep).map(|(old, _, _)| *old)
}

/// The file to read `name` from: the .ini one, else (not there or empty: a folder not moved over
/// yet) the old one when it's there, else the .ini one.
pub fn path(data: &Path, name: &str) -> PathBuf {
    let new = data.join(name);
    if !usable(&new) {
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

/// Moves a data folder's old secret files to their .ini names, so none stays where players could
/// download it, and without losing one: an old file that differs from a .ini one with something in
/// it is kept as a copy under a name the engine never serves (old_copy). It only stays where it is
/// while it can't be moved (locked, a read-only folder), and the next call tries again. Returns
/// how many old files went.
pub fn migrate(data: &Path) -> usize {
    let mut n = 0;
    for (old, new, keep) in RENAMED {
        let (o, nw) = (data.join(old), data.join(new));
        if !o.is_file() {
            continue;
        }
        let gone = if !*keep {
            std::fs::remove_file(&o).is_ok()
        } else {
            (!usable(&nw) && moved(&o, &nw)) || (usable(&nw) && (o.is_file() && moved(&o, &old_copy(&o, &nw))))
        };
        if gone {
            n += 1;
        }
    }
    n
}

/// Moves `from` over `to`, which only this user can read then. One another program holds open is
/// copied, and goes the next time. Whether `from` is gone; never removed unless `to` has all of it.
fn moved(from: &Path, to: &Path) -> bool {
    let same = || matches!((std::fs::read(from), std::fs::read(to)), (Ok(a), Ok(b)) if a == b);
    if !same() {
        if std::fs::rename(from, to).is_ok() {
            crate::sys::tighten_secret(to);
            return true;
        }
        if let Ok(bytes) = std::fs::read(from) {
            let _ = crate::sys::write_secret(to, &bytes);
        }
    }
    same() && std::fs::remove_file(from).is_ok()
}

/// Where an old file goes that differs from its .ini one `new`: that one when they're the same,
/// else the first copy's name that's free (or already has the same in it)
fn old_copy(old: &Path, new: &Path) -> PathBuf {
    let Ok(bytes) = std::fs::read(old) else { return free_copy(new, None) };
    if std::fs::read(new).is_ok_and(|b| b == bytes) {
        return new.to_path_buf();
    }
    free_copy(new, Some(&bytes))
}

fn free_copy(new: &Path, bytes: Option<&[u8]>) -> PathBuf {
    let stem = new.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    let name = |i: usize| new.with_file_name(if i == 1 { format!("{stem}.old.ini") } else { format!("{stem}.old{i}.ini") });
    (1..).map(name).find(|p| !p.exists() || bytes.is_some_and(|b| std::fs::read(p).is_ok_and(|x| x == b))).unwrap_or_else(|| name(1))
}

/// What migrate_sh prints while an old file is still there: tried again later
pub const NOT_MOVED: &str = "@@LS-NOT-MOVED";

/// The player's own game, before the app hosts or launches from it (and when the app opens):
/// its secret files under their .ini names, whatever version its plugins are. A plugin from
/// before 1.2 only reads the RCON password from panel_rcon.txt, so panel control would be lost
/// with that file; but every version runs friends.cfg as a map starts (and again 4 s in), so the
/// password goes in there too (a .cfg is never served). A server on this computer gets the same
/// at a start (its plugins can be old too, when an update's didn't build). A game without Loner-Strike's
/// plugin is left alone.
pub fn ready_game(game_dir: &Path) {
    let data = game_dir.join("addons/amxmodx/data/gamemodes");
    if !data.is_dir() || !game_dir.join("addons/amxmodx/plugins/gamemodes.amxx").is_file() {
        return;
    }
    // friends.cfg first: if it can't be written, an old file that's the only one stays for the
    // old plugin
    let settled = usable(&data.join(PANEL_RCON));
    if let Some(pw) = read(&data, PANEL_RCON).filter(|p| p.chars().all(|c| c.is_ascii_graphic() && c != '"')) {
        let cfg = data.join("friends.cfg");
        let old = match crate::sys::read_latin1(&cfg) {
            Ok(t) => Some(t),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Some(String::new()),
            Err(_) => None,
        };
        let done = old.is_some_and(|old| {
            let new = with_rcon_line(&old, &pw);
            new == old || crate::sys::write_secret_latin1(&cfg, &new).is_ok()
        });
        if !done && !settled {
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
/// already quoted for the shell). Prints NOT_MOVED at its end while any old file is still there.
pub fn migrate_sh(data: &str) -> String {
    let mut out = format!("D={data}; ");
    for (old, new, keep) in RENAMED {
        let (o, n, stem) = (format!("\"$D/{old}\""), format!("\"$D/{new}\""), new.trim_end_matches(".ini"));
        if !*keep {
            out.push_str(&format!("rm -f {o}; "));
            continue;
        }
        // (the .ini one missing or empty: moved. Both there: the same, deleted; else kept as a copy)
        let copy = format!("\"$D/{stem}.old$i.ini\"");
        out.push_str(&format!(
            "if [ -f {o} ]; then \
             grep -q '[^[:space:]]' {n} 2>/dev/null || mv -f {o} {n}; \
             if [ -f {o} ] && grep -q '[^[:space:]]' {n} 2>/dev/null; then \
             if cmp -s {o} {n}; then rm -f {o}; else \
             i=; while [ -e {copy} ] && ! cmp -s {o} {copy}; do i=$((${{i:-1}}+1)); done; \
             mv -f {o} {copy} && chmod 600 {copy}; fi; fi; fi; "
        ));
    }
    let olds: Vec<String> = RENAMED.iter().map(|(old, _, _)| format!("\"$D/{old}\"")).collect();
    out.push_str(&format!("for f in {}; do if [ -e \"$f\" ]; then echo {NOT_MOVED}; fi; done; true", olds.join(" ")));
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
    // (copies the plugin kept: it can't set who reads them)
    let data = game_dir.join("addons/amxmodx/data/gamemodes");
    for dir in [data.join("lslink"), data] {
        for e in std::fs::read_dir(dir).into_iter().flatten().flatten().filter(|e| is_old_copy(&e.file_name().to_string_lossy())) {
            crate::sys::tighten_secret(&e.path());
        }
    }
}

/// `tighten` for a Linux server's machine, after migrate_sh (its $D). The secret files only when the
/// server's service runs as the user we sign in as (`owned`, remote::runs_as_signed_in, as the app
/// sets it up): one changed by hand to run as another user keeps its files readable to it. (Asked
/// by the app outside the sandbox this runs in: systemd can't be asked from inside it, so asking
/// here never tightened anything: 2.0 review R-046.)
pub fn tighten_sh(owned: bool) -> String {
    let olds = "for f in \"$D\"/*.old*.ini \"$D\"/lslink/*.old*.ini; do if [ -f \"$f\" ] && [ ! -L \"$f\" ] && [ -O \"$f\" ]; then chmod 600 \"$f\"; fi; done; ";
    if !owned {
        return format!("{olds}true");
    }
    let files: Vec<String> = PRIVATE.iter().map(|f| format!("\"$D/../../../../{f}\"")).collect();
    format!("{olds}for f in {}; do if [ -f \"$f\" ] && [ ! -L \"$f\" ] && [ -O \"$f\" ]; then chmod go-rwx \"$f\"; fi; done; true", files.join(" "))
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
        // an old file that differs from its .ini one: kept, under a name that's never served
        let text = |f: &str| std::fs::read_to_string(d.join(f)).unwrap_or_default();
        for (old, copy) in [("Other\n", "panel_rcon.old.ini"), ("Third\n", "panel_rcon.old2.ini"), ("Other\n", "panel_rcon.old.ini")] {
            std::fs::write(d.join("panel_rcon.txt"), old).unwrap();
            assert_eq!(migrate(&d), 1);
            assert!(!d.join("panel_rcon.txt").exists());
            assert_eq!(text(copy), old);
            assert!(is_secret(copy) && is_old_copy(copy) && !crate::prefs::exportable(Path::new(copy)));
        }
        assert!(!d.join("panel_rcon.old3.ini").exists(), "the same one isn't kept twice");
        assert_eq!(read(&d, PANEL_RCON).as_deref(), Some("Rcon123"));
        // an empty .ini isn't one: the old file is read, and takes its place
        std::fs::write(d.join(FRIENDS), " \n").unwrap();
        std::fs::write(d.join("friends.json"), "{}").unwrap();
        assert_eq!(read(&d, FRIENDS).as_deref(), Some("{}"));
        assert_eq!(migrate(&d), 1);
        assert!(text(FRIENDS) == "{}" && !d.join("friends.json").exists());
        assert!(!is_old_copy("panel_rcon.ini") && !is_old_copy("panel_rcon.older.ini") && !is_old_copy("global.old.ini"));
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

    /// The machine's own script does the same, and says when an old file is still there
    #[cfg(unix)]
    #[test]
    fn a_machine_moves_its_secrets() {
        use std::os::unix::fs::PermissionsExt;
        let d = std::env::temp_dir().join(format!("ls-secretsh-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("lslink")).unwrap();
        let run = || {
            let o = std::process::Command::new("sh").arg("-c").arg(migrate_sh(&format!("'{}'", d.display()))).output().unwrap();
            assert!(o.status.success());
            String::from_utf8_lossy(&o.stdout).to_string()
        };
        let text = |f: &str| std::fs::read_to_string(d.join(f)).unwrap_or_default();
        std::fs::write(d.join("panel_rcon.txt"), "A\n").unwrap();
        std::fs::write(d.join("friends.json"), "new").unwrap();
        std::fs::write(d.join(FRIENDS), "\n").unwrap();
        std::fs::write(d.join("lslink/answers.txt"), "x").unwrap();
        std::fs::write(d.join("owner_claim.txt"), "code").unwrap();
        assert_eq!(run(), "");
        assert!(text(PANEL_RCON) == "A\n" && text(FRIENDS) == "new" && text(LSLINK_ANSWERS) == "x" && !d.join(OWNER_CLAIM).exists());
        for (old, copy) in [("B", "panel_rcon.old.ini"), ("C", "panel_rcon.old2.ini"), ("B", "panel_rcon.old.ini")] {
            std::fs::write(d.join("panel_rcon.txt"), old).unwrap();
            assert_eq!(run(), "");
            assert!(text(copy) == old && text(PANEL_RCON) == "A\n" && !d.join("panel_rcon.txt").exists());
            assert_eq!(std::fs::metadata(d.join(copy)).unwrap().permissions().mode() & 0o777, 0o600);
        }
        assert!(!d.join("panel_rcon.old3.ini").exists());
        // one that can't be moved
        std::fs::write(d.join("panel_rcon.txt"), "D").unwrap();
        std::fs::set_permissions(&d, std::fs::Permissions::from_mode(0o555)).unwrap();
        if std::fs::write(d.join("probe"), "x").is_err() {
            assert!(run().contains(NOT_MOVED));
            assert_eq!(text("panel_rcon.txt"), "D");
        }
        std::fs::set_permissions(&d, std::fs::Permissions::from_mode(0o755)).unwrap();
        assert!(!run().contains(NOT_MOVED) && text("panel_rcon.old3.ini") == "D");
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

    /// (2.0 review R-046) Nothing asks systemd from inside the sandbox the script runs in (it can't
    /// be reached there: the files were never tightened); the app says whether the service runs as
    /// the signed-in user. Its files tightened then, and old copies always; a service changed by hand
    /// to run as another user keeps them readable to it. Run here on stand-in files where there's a sh.
    #[test]
    fn a_machines_files_stay_readable_to_another_user() {
        let (mine, theirs) = (tighten_sh(true), tighten_sh(false));
        assert!(!mine.contains("systemctl") && !theirs.contains("systemctl"));
        assert!(mine.contains("[ ! -L \"$f\" ] && [ -O \"$f\" ]") && mine.contains("\"$D/../../../../addons/amxmodx/configs/users.ini\"") && mine.contains("\"$D/../../../../lsrcon.cfg\""));
        assert!(!theirs.contains("users.ini") && theirs.contains("*.old*.ini") && mine.contains("*.old*.ini"));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let g = std::env::temp_dir().join(format!("ls-tighten-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&g);
            let d = g.join("addons/amxmodx/data/gamemodes");
            std::fs::create_dir_all(d.join("lslink")).unwrap();
            std::fs::create_dir_all(g.join("addons/amxmodx/configs")).unwrap();
            let mode = |p: &std::path::Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
            for owned in [false, true] {
                for f in [g.join("addons/amxmodx/configs/users.ini"), g.join("lsrcon.cfg"), d.join("panel_rcon.old.ini")] {
                    std::fs::write(&f, "x").unwrap();
                    std::fs::set_permissions(&f, std::fs::Permissions::from_mode(0o644)).unwrap();
                }
                let o = std::process::Command::new("sh").arg("-c").arg(format!("D={}; {}", crate::remote::shell_quote(&d.to_string_lossy()), tighten_sh(owned))).output().unwrap();
                assert!(o.status.success());
                assert_eq!(mode(&d.join("panel_rcon.old.ini")), 0o600);
                let want = if owned { 0o600 } else { 0o644 };
                assert_eq!((mode(&g.join("addons/amxmodx/configs/users.ini")), mode(&g.join("lsrcon.cfg"))), (want, want), "owned {owned}");
            }
            let _ = std::fs::remove_dir_all(&g);
        }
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
        assert!(sh.ends_with(&format!("echo {NOT_MOVED}; fi; done; true")), "the last thing it checks");
        assert!(!sh.contains("\"$D/owner_claim.ini\""), "an old claim code is never moved");
    }
}
