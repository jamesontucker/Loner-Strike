//! Reunion (github.com/rehlds/ReUnion, GPL-3): a Metamod plugin for ReHLDS servers that lets in
//! protocol 47/48 copies of the game that aren't started through Steam (build 8684 and older,
//! and Xash3D's GoldSrc mode: `connect ip:port gs`). Downloaded from its official release with
//! a pinned checksum like our other parts; never shipped in the app.
//!
//! Its settings here are about who is who:
//! - Steam players keep their real SteamID (Steam checks it, as before).
//! - Every other kind gets a VALVE_ ID, never a STEAM_ one: from the copy's own hardware key
//!   when its ticket has one (RevEmu and the other emulators, Xash), else from its address. So a
//!   copy without Steam can never take a real player's SteamID (no spoofing an Owner, an admin
//!   or a ban), and the same copy gets the same ID every time.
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
# Steam players keep their SteamID; any other copy of the game gets a VALVE_ ID (2 = from its
# own hardware key, 4 = from its address), so it can't take a Steam player's ID.
# Keep SteamIdHashSalt as it is: a new one gives everyone without Steam a new ID.
# IDClientsLimit 0: two players behind one address (one home) both get in.
cid_Steam = 1
cid_SteamPending = 4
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
IDClientsLimit = 0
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

/// The reunion.cfg to write: None when the one there stays (anyone's own file, or ours with a
/// salt already in it). Ours without a salt, or none at all, gets TEMPLATE with a new salt.
pub fn cfg_to_write(existing: Option<&str>) -> Option<String> {
    if let Some(text) = existing {
        if !text.starts_with(MARK) || salt_in(text).is_some() {
            return None;
        }
    }
    Some(TEMPLATE.replace(SALT_SLOT, &new_salt()))
}

/// The salt set in a reunion.cfg (None: none, or "0", hashing off)
pub fn salt_in(text: &str) -> Option<String> {
    text.lines().find_map(|l| {
        let (k, v) = l.split_once('=')?;
        (k.trim() == "SteamIdHashSalt").then(|| v.trim().to_string())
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
        // someone's own: kept
        assert_eq!(cfg_to_write(Some("cid_Steam = 1\nSteamIdHashSalt =\n")), None);
        // ours without a salt: a salt put in
        assert!(cfg_to_write(Some(TEMPLATE)).is_some_and(|t| salt_in(&t).is_some()));
        // a different salt each time a server gets one
        assert_ne!(salt_in(&cfg_to_write(None).unwrap()), Some(salt));
        // non-Steam kinds never get a STEAM_ ID (1 or 3) and none is turned away (5)
        for l in TEMPLATE.lines().filter(|l| l.starts_with("cid_") && !l.starts_with("cid_Steam ") && !l.starts_with("cid_HLTV")) {
            let v = l.split('=').nth(1).unwrap().trim();
            assert!(v == "2" || v == "4", "{l}");
        }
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
