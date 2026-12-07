//! Reunion (github.com/rehlds/ReUnion, GPL-3): a Metamod plugin for ReHLDS servers that lets in
//! protocol 47/48 clients that don't sign in with Steam. Downloaded from its official release
//! with a pinned checksum like our other parts; never shipped in the app.
//!
//! Its settings here are about who is who:
//! - Steam players keep their real SteamID (Steam checks it, as before).
//! - Every other client gets a VALVE_ ID, never a STEAM_ one: from the client's own hardware key
//!   when its ticket has one, else from its address. So no client can take a real player's
//!   SteamID (an Owner's, an admin's or a banned one), and the same client gets the same ID
//!   every time.
//! - Those IDs are hashed with a salt of the server's own (SteamIdHashSalt, AuthVersion 4), made
//!   once when Reunion goes in and kept: a new salt would give everyone new IDs.
//! - Owner powers never go to a VALVE_ ID by itself: admins.rs only lists one the Owner claimed
//!   in game with a one-time code (servers::owner_claim_args).

use rand::Rng;

/// The file Reunion reads its settings from (in the game folder; it also looks in the server's)
pub const CFG: &str = "reunion.cfg";

/// Its library in the game folder, as Metamod's plugins.ini names it (Windows and Mac servers
/// run the Windows build)
pub fn dll(linux: bool) -> &'static str {
    if linux {
        "addons/reunion/reunion_mm_i386.so"
    } else {
        "addons/reunion/reunion_mm.dll"
    }
}

/// The plugins.ini line that loads it
pub fn plugins_line(linux: bool) -> String {
    if linux {
        format!("linux {}", dll(true))
    } else {
        format!("win32 {}", dll(false).replace('/', "\\"))
    }
}

/// The first line of the reunion.cfg Loner-Strike writes, so it knows the file is its own
pub const MARK: &str = "# Loner-Strike's Reunion settings";

/// Where the salt goes in TEMPLATE
pub const SALT_SLOT: &str = "@SALT@";

/// reunion.cfg with Loner-Strike's settings (SALT_SLOT stands for the salt). What isn't here
/// is Reunion's default.
pub const TEMPLATE: &str = "# Loner-Strike's Reunion settings
# Steam players keep their SteamID; any other client gets a VALVE_ ID (2 = from its own
# hardware key, 4 = from its address), so it can't take a Steam player's ID.
# Keep SteamIdHashSalt as it is: a new one gives every VALVE_ ID a new value.
# cid_SteamPending 5: a Steam player whose ID didn't come through is turned away (try again).
# IDClientsLimit 3: at most three players under one ID (one home behind one address).
cid_Steam = 1
cid_SteamPending = 5
cid_HLTV = 7
cid_NoSteam47 = 4
cid_NoSteam48 = 4
cid_RevEmu = 2
cid_RevEmu2013 = 2
cid_SC2009 = 2
cid_OldRevEmu = 2
cid_SteamEmu = 2
cid_AVSMP = 2
cid_Setti = 4
cid_SXEI = 2
AuthVersion = 4
SteamIdHashSalt = @SALT@
SC2009_RevCompatMode = 1
EnableSXEIdGeneration = 0
EnableGenPrefix2 = 0
HLTVExcept_IP = 127.0.0.1
ServerInfoAnswerType = 0
FixBuggedQuery = 1
EnableQueryLimiter = 1
QueryFloodBanLevel = 400
QueryFloodBanTime = 10
AllowSplitPackets = 0
IDClientsLimit = 3
LoggingMode = 0

[QueryLimiterExceptIP]
127.0.0.1
";

/// A new salt: 48 letters and digits (Reunion wants 16 or more, recommends 32)
pub fn new_salt() -> String {
    const CHARS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    let mut rng = rand::thread_rng();
    (0..48).map(|_| CHARS[rng.gen_range(0..CHARS.len())] as char).collect()
}

/// The reunion.cfg to write: None when the one there stays (anyone's own file, or ours as
/// TEMPLATE has it now). Ours with a salt gets this version's TEMPLATE with the same salt (the
/// same IDs); ours without a salt, or none at all, gets TEMPLATE with a new salt.
pub fn cfg_to_write(existing: Option<&str>) -> Option<String> {
    if let Some(text) = existing {
        if !text.starts_with(MARK) {
            return None;
        }
        if let Some(salt) = salt_in(text) {
            let now = TEMPLATE.replace(SALT_SLOT, &salt);
            return (now != text).then_some(now);
        }
    }
    Some(TEMPLATE.replace(SALT_SLOT, &new_salt()))
}

/// The salt set in a reunion.cfg (None: none, or "0", hashing off)
pub fn salt_in(text: &str) -> Option<String> {
    text.lines().find_map(|l| {
        let (k, v) = l.split_once('=')?;
        k.trim().eq_ignore_ascii_case("SteamIdHashSalt").then(|| v.trim().to_string())
    })
    .filter(|v| v.len() >= 16 && v != SALT_SLOT)
}

/// Metamod's plugins.ini with Reunion's line first, as Reunion asks (None when it's there
/// already). As bytes: the file may not be UTF-8 and its other lines stay as they are.
pub fn with_plugins_line(text: &[u8], linux: bool) -> Option<Vec<u8>> {
    let needle = dll(linux).rsplit('/').next().unwrap_or_default().as_bytes().to_ascii_lowercase();
    let has = text.split(|&b| b == b'\n').any(|l| {
        let l = l.to_ascii_lowercase();
        let t = l.iter().skip_while(|b| b.is_ascii_whitespace()).copied().collect::<Vec<u8>>();
        !t.starts_with(b";") && !t.starts_with(b"//") && t.windows(needle.len()).any(|w| w == needle.as_slice())
    });
    if has {
        return None;
    }
    let nl: &[u8] = if text.windows(2).any(|w| w == b"\r\n") { b"\r\n" } else { b"\n" };
    let mut out = plugins_line(linux).into_bytes();
    out.extend_from_slice(nl);
    out.extend_from_slice(text);
    Some(out)
}

/// Metamod's plugins.ini without Reunion's line (None when it has none): turning "Allow players
/// with their own copy of the game" off. Its files and reunion.cfg (the salt) stay, so the same
/// players get the same IDs when it's turned on again.
pub fn without_plugins_line(text: &[u8]) -> Option<Vec<u8>> {
    let has = |l: &[u8]| l.windows(10).any(|w| w.eq_ignore_ascii_case(b"reunion_mm"));
    if !text.split(|&b| b == b'\n').any(has) {
        return None;
    }
    let mut out = Vec::with_capacity(text.len());
    for line in text.split_inclusive(|&b| b == b'\n') {
        if !has(line) {
            out.extend_from_slice(line);
        }
    }
    Some(out)
}

/// The settings that make a reunion.cfg unsafe with "Allow players with their own copy of the
/// game", as they should be ("cid_RevEmu = 2"); none: it's safe. A kind of client that isn't
/// Steam's has to get a VALVE_ ID (2 or 4) or be turned away (5), or it could take a Steam
/// player's ID, with their bans, roles or ownership. One that isn't set counts as unsafe
/// (Reunion's own default), and so does one set in a section or twice with one bad value. A salt
/// of 16 or more has to be there (none: Reunion won't start; 0: IDs anyone can work out).
/// Names in any case, as Reunion reads them.
pub fn cfg_problems(text: &str) -> Vec<String> {
    let mut set: Vec<(String, String)> = Vec::new();
    let mut top = true;
    for l in text.lines() {
        let l = l.split('#').next().unwrap_or_default().trim();
        if l.starts_with('[') {
            top = false;
        }
        let Some((k, v)) = l.split_once('=') else { continue };
        let v = if top { v.trim().trim_end_matches(';').trim() } else { "" };
        set.push((k.trim().to_string(), v.to_string()));
    }
    let values = |key: &str| set.iter().filter(|(k, _)| k.eq_ignore_ascii_case(key)).map(|(_, v)| v.as_str()).collect::<Vec<&str>>();
    let wanted: Vec<(&str, &str)> = TEMPLATE.lines().filter(|l| l.starts_with("cid_")).filter_map(|l| l.split_once(" = ")).collect();
    let mut out = Vec::new();
    for (key, want) in &wanted {
        let ok = |v: &str| match *key {
            "cid_Steam" => v == "1",
            "cid_HLTV" => matches!(v, "2" | "4" | "5" | "7"),
            _ => matches!(v, "2" | "4" | "5"),
        };
        let got = values(key);
        if got.is_empty() || !got.into_iter().all(ok) {
            out.push(format!("{key} = {want}"));
        }
    }
    // a kind of client Loner-Strike doesn't know of
    for (k, v) in &set {
        let known = wanted.iter().any(|(w, _)| k.eq_ignore_ascii_case(w));
        if !known && k.to_ascii_lowercase().starts_with("cid_") && !matches!(v.as_str(), "2" | "4" | "5") {
            out.push(format!("{k} = 2"));
        }
    }
    let salt = values("SteamIdHashSalt");
    if salt.is_empty() || salt.iter().any(|v| v.len() < 16) {
        out.push("SteamIdHashSalt".into());
    }
    out
}

/// Whether a reunion.cfg can be used with the setting on: the refusal, naming what to change.
pub fn cfg_check(text: &str) -> Result<(), String> {
    let bad = cfg_problems(text);
    if bad.is_empty() {
        return Ok(());
    }
    Err(crate::i18n::Msg::new(
        "servers.reunionCfgUnsafe",
        "This server's own reunion.cfg isn't safe with \"Allow players with their own copy of the game\": a player could take someone else's ID. Keep that setting off, delete the file (Loner-Strike makes a safe one), or set these in it (SteamIdHashSalt: 32 letters and digits): {{settings}}"
    )
    .arg("settings", &bad.join(", "))
    .en())
}

/// For a Linux server's setup script (remote.rs): TEMPLATE in base64, put in place with a salt
/// made on the machine when the server has no reunion.cfg of its own.
pub fn template_b64() -> String {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD.encode(TEMPLATE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_keep_the_salt_and_others_files() {
        let fresh = cfg_to_write(None).unwrap();
        let salt = salt_in(&fresh).unwrap();
        assert_eq!(salt.len(), 48);
        assert!(fresh.starts_with(MARK) && !fresh.contains(SALT_SLOT));
        // ours with a salt: kept (the same IDs on every start)
        assert_eq!(cfg_to_write(Some(&fresh)), None);
        // ours from an earlier version: this version's settings, the same salt
        let older = fresh.replace("IDClientsLimit = 3", "IDClientsLimit = 0");
        assert_eq!(cfg_to_write(Some(&older)).as_deref(), Some(fresh.as_str()));
        // someone's own: kept
        assert_eq!(cfg_to_write(Some("cid_Steam = 1\nSteamIdHashSalt =\n")), None);
        // ours without a salt: a salt put in
        assert!(cfg_to_write(Some(TEMPLATE)).is_some_and(|t| salt_in(&t).is_some()));
        // a different salt each time a server gets one
        assert_ne!(salt_in(&cfg_to_write(None).unwrap()), Some(salt));
        // other kinds never get a STEAM_ ID (1 or 3) and none is turned away (5); a Steam
        // player without an ID is (5)
        for l in TEMPLATE.lines().filter(|l| l.starts_with("cid_") && !l.starts_with("cid_Steam ") && !l.starts_with("cid_HLTV") && !l.starts_with("cid_SteamPending")) {
            let v = l.split('=').nth(1).unwrap().trim();
            assert!(v == "2" || v == "4", "{l}");
        }
        assert!(TEMPLATE.contains("\ncid_SteamPending = 5\n") && TEMPLATE.contains("\nIDClientsLimit = 3\n"));
        assert!(cfg_problems(&fresh).is_empty(), "ours is fine");
    }

    #[test]
    fn someone_elses_reunion_cfg_is_checked() {
        // nothing set at all: every kind of client, and the salt
        assert_eq!(cfg_problems("").len(), TEMPLATE.lines().filter(|l| l.starts_with("cid_")).count() + 1);
        let fine = cfg_to_write(None).unwrap().replace(MARK, "# mine");
        assert!(cfg_problems(&fine).is_empty() && cfg_check(&fine).is_ok());
        // names in any case, a note after the value, a kind turned away
        assert!(cfg_problems(&fine.to_ascii_lowercase()).is_empty());
        assert!(cfg_problems(&fine.replace("cid_RevEmu = 2", "CID_REVEMU=5 # no")).is_empty());
        for (was, now, says) in [
            ("cid_RevEmu = 2", "cid_RevEmu = 1", "cid_RevEmu = 2"),
            ("cid_RevEmu = 2", "cid_revemu = 3", "cid_RevEmu = 2"),
            ("cid_Setti = 4\n", "", "cid_Setti = 4"),
            ("cid_Setti = 4", "; cid_Setti = 4", "cid_Setti = 4"),
            ("cid_Steam = 1", "cid_Steam = 3", "cid_Steam = 1"),
            ("cid_HLTV = 7", "cid_HLTV = 1", "cid_HLTV = 7"),
            // twice: the bad one counts; in a section: not where Reunion reads it
            ("AuthVersion = 4", "cid_SXEI = 1", "cid_SXEI = 2"),
            ("cid_Steam = 1", "[x]\ncid_Steam = 1", "cid_Steam = 1"),
            ("AuthVersion = 4", "cid_NewKind = 1", "cid_NewKind = 2"),
            ("SteamIdHashSalt = ", "SteamIdHashSalt = 0 # ", "SteamIdHashSalt"),
            ("SteamIdHashSalt = ", "Salt = ", "SteamIdHashSalt"),
        ] {
            let text = fine.replace(was, now);
            assert_ne!(text, fine);
            assert!(cfg_problems(&text).iter().any(|p| p == says), "{now}: {:?}", cfg_problems(&text));
        }
        let why = cfg_check(&fine.replace("cid_RevEmu = 2", "cid_RevEmu = 1")).unwrap_err();
        assert!(why.contains("cid_RevEmu = 2") && why.contains("their own copy of the game"), "{why}");
        assert_eq!(salt_in("steamidhashsalt = abcdefghijklmnop\n").as_deref(), Some("abcdefghijklmnop"));
        // turning it off: its line goes, the others stay
        let ini = b"linux addons/reunion/reunion_mm_i386.so\nlinux addons/amxmodx/dlls/amxmodx_mm_i386.so\n";
        assert_eq!(without_plugins_line(ini).unwrap(), b"linux addons/amxmodx/dlls/amxmodx_mm_i386.so\n");
        assert_eq!(without_plugins_line(b"win32 addons\\amxmodx\\dlls\\amxmodx_mm.dll\r\n"), None);
        assert_eq!(without_plugins_line(b"win32 addons\\reunion\\reunion_mm.dll\r\nwin32 x.dll\r\n").unwrap(), b"win32 x.dll\r\n");
    }

    #[test]
    fn plugins_line_goes_first_once() {
        let ini = b"win32 addons\\amxmodx\\dlls\\amxmodx_mm.dll\r\n";
        let out = with_plugins_line(ini, false).unwrap();
        assert!(out.starts_with(b"win32 addons\\reunion\\reunion_mm.dll\r\nwin32 addons\\amxmodx"));
        assert_eq!(with_plugins_line(&out, false), None);
        let linux = with_plugins_line(b"linux addons/amxmodx/dlls/amxmodx_mm_i386.so\n", true).unwrap();
        assert!(linux.starts_with(b"linux addons/reunion/reunion_mm_i386.so\nlinux addons/amxmodx"));
        // a commented-out line doesn't count
        assert!(with_plugins_line(b"; linux addons/reunion/reunion_mm_i386.so\n", true).is_some());
        assert!(with_plugins_line(b"", true).is_some());
    }
}
