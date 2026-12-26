//! What a helper's role lets them do on the server they were given: every request from
//! the sharing listener is checked here before anything else sees it. Nothing is allowed
//! unless a rule below names it (method and path), and some requests are also checked or
//! trimmed by what they carry.
//!
//! Never for helpers, whatever their role: this computer's own things (its game, phone
//! access, updates, folders, other servers), the server's keys (console, HLTV, webhooks,
//! tunnel, the join password's setting; their app is given the join password to join), the machine itself (SSH, files, start options,
//! deleting or rebuilding the server), backups, and programs (their own plugins).

use super::Role;
use serde_json::{Map, Value};

/// What happens to a request.
#[derive(Debug, PartialEq)]
pub enum Verdict {
    /// let it through, with this body in place of the one sent (Some) or as it is (None)
    Allow(Option<Value>),
    /// refused, saying why
    Deny(String),
}

/// One request, as the listener saw it.
pub struct Ask<'a> {
    pub role: Role,
    /// "GET" or "POST" (anything else is refused)
    pub method: &'a str,
    pub path: &'a str,
    /// the server this helper was given
    pub server: &'a str,
    /// a POST's JSON body (None: not JSON or none)
    pub body: Option<&'a Value>,
}

/// The console commands of Loner-Strike's own plugin (/api/cmd, game.rs ALLOWED) a
/// Moderator may send: change or restart the map, and say something to everyone.
const MOD_CMDS: &[&str] = &["gm_map", "gm_restartmap", "gm_announce"];
/// ...and the ones no helper sends (a test command that crashes the game)
const NEVER_CMDS: &[&str] = &["gm_crash"];

/// Server settings (POST /api/servers/:id) an Admin may change; the rest (who can join,
/// the join password, port, listen address, public address, start options, the
/// Loner-Strike list) are left out of what reaches the server. Who can join stays with the
/// owner: listing it on Steam shows their address to everyone, and This network shuts out
/// everyone outside it.
const ADMIN_SERVER_FIELDS: &[&str] = &["name", "map", "maxplayers", "bots_when_empty"];

/// The longest ban a Moderator gives (7 days); only Admins and the owner ban for good.
pub const MOD_BAN_MINUTES: u64 = 7 * 24 * 60;

/// Paths under /api/servers/ that are the app's own, never a server's id
const RESERVED: &[&str] = &["select", "import", "remote", "pick-folder", "pick-key"];

fn deny(why: &str) -> Verdict {
    Verdict::Deny(why.to_string())
}

const NOT_YOURS: &str = "Only the server's owner can do that.";
const NOT_ROLE: &str = "Your role on this server doesn't include that.";
/// What a helper is told no with, as templates the reply middleware recognizes (i18n::annotate)
#[allow(dead_code)]
const DENY_TEXTS: [crate::i18n::Msg; 7] = [
    crate::i18n::Msg::new("control.rules.notYours", "Only the server's owner can do that."),
    crate::i18n::Msg::new("control.rules.notRole", "Your role on this server doesn't include that."),
    crate::i18n::Msg::new("control.rules.banLimit", "Moderators ban for up to 7 days. Ask an Admin or the owner for a longer ban."),
    crate::i18n::Msg::new("control.rules.muteLimit", "Moderators mute for up to 7 days. Ask an Admin or the owner for longer."),
    crate::i18n::Msg::new("control.rules.unmuteAdmin", "Lifting a mute is an Admin's call. A Moderator's mute ends by itself within 7 days."),
    crate::i18n::Msg::new("control.rules.mapsOnly", "Only maps can be added on a shared server. Other downloads are the owner's."),
    crate::i18n::Msg::new("control.rules.notSettings", "That isn't a settings change."),
];

/// The decision for one request. `known_setting(mode, cvar)`: whether the server's own
/// game reports that setting for that mode (asked only for mode settings).
pub fn check(a: &Ask, known_setting: &dyn Fn(&str, &str) -> bool) -> Verdict {
    let admin = a.role == Role::Admin;
    let seg: Vec<&str> = a.path.trim_start_matches('/').split('/').collect();
    // a path naming a server names theirs, or nothing happens
    if seg.len() >= 3 && seg[0] == "api" && seg[1] == "servers" && (seg[2] != a.server || RESERVED.contains(&seg[2])) {
        return deny(NOT_YOURS);
    }
    let both = Verdict::Allow(None);
    let admins = || if admin { Verdict::Allow(None) } else { deny(NOT_ROLE) };
    match (a.method, seg.as_slice()) {
        // ---- community roles (roles.rs): an Admin sees their server's moderator applications,
        // makes Moderator invites for approved ones and revokes them; never the claim or switches
        ("GET", ["api", "roles", "server", s, "applications"]) if *s == a.server => admins(),
        ("POST", ["api", "roles", "server", s, "applications", _, "invite" | "revoke"]) if *s == a.server => admins(),
        ("GET" | "POST", ["api", "roles", ..]) => deny(NOT_YOURS),

        // ---- reading ---------------------------------------------------------------
        ("GET", ["api", "state"] | ["api", "health"] | ["api", "maps"] | ["api", "modes", _, "maps"] | ["thumb", _]) => both,
        ("GET", ["api", "control", "me"]) => both,
        ("GET", ["api", "servers", _, "console"]) => both,
        // typing in the console: their role's commands (console_line), and suggestions for those
        ("POST", ["api", "servers", _, "console", "send"]) => {
            let line = a.body.and_then(|b| b["command"].as_str()).unwrap_or("");
            match console_line(a.role, line) {
                Ok(()) => both,
                Err(why) => Verdict::Deny(why),
            }
        }
        ("POST", ["api", "servers", _, "console", "hints"]) => both,
        // the ban list and who has joined (not the admin list: that's the owner's)
        ("GET", ["api", "admins", "bans"]) => both,
        ("GET", ["api", "community"] | ["api", "community", "chat"] | ["api", "community", "reports"] | ["api", "community", "stats"]) => both,
        (
            "GET",
            ["api", "extras"]
            | ["api", "welcome"]
            | ["api", "modevote"]
            | ["api", "chatwords"]
            | ["api", "scrim"]
            | ["api", "servercontent"]
            | ["api", "gb", "browse"]
            | ["api", "gb", "jobs"]
            | ["api", "gb", "installed"]
            | ["api", "gb", "mod", _]
            | ["api", "sounds"]
            | ["api", "sounds", "file"]
            | ["api", "mods", "plugins"]
            | ["api", "app", "mode-settings"]
            | ["api", "app", "mode-tables"],
        ) => admins(),

        // ---- the game, live --------------------------------------------------------
        ("POST", ["api", "cmd"]) => {
            let cmd = a.body.and_then(|b| b["cmd"].as_str()).unwrap_or("");
            // (game.rs only passes Loner-Strike's own commands, with plain arguments, and
            // gm_set only its settings table; a setting that's a key or password is refused
            // here too, as in the console, in case one is ever added there)
            // (an announcement's words are text; a map's or a player's name isn't a setting's)
            let sets = matches!(cmd, "gm_set" | "gm_addonset");
            let secret_arg = !only_text(cmd) && a.body.and_then(|b| b["args"].as_array()).into_iter().flatten().filter_map(|v| v.as_str()).any(|w| if sets { secret_setting(w) || gives_access(&w.to_ascii_lowercase()) } else { secret_name(w) });
            if NEVER_CMDS.contains(&cmd) || secret_arg {
                deny(NOT_ROLE)
            } else if admin || MOD_CMDS.contains(&cmd) {
                both
            } else {
                deny(NOT_ROLE)
            }
        }

        // ---- players ---------------------------------------------------------------
        ("POST", ["api", "admins", "kick"]) => both,
        // the ban file only holds bans for good: lifting one is an Admin's call
        ("POST", ["api", "admins", "unban"]) => admins(),
        ("POST", ["api", "admins", "ban"]) => {
            let minutes = a.body.and_then(|b| b["minutes"].as_u64()).unwrap_or(0);
            if admin || (1..=MOD_BAN_MINUTES).contains(&minutes) {
                both
            } else {
                deny("Moderators ban for up to 7 days. Ask an Admin or the owner for a longer ban.")
            }
        }
        ("POST", ["api", "community", "gag"]) => {
            let minutes = a.body.and_then(|b| b["minutes"].as_u64()).unwrap_or(0);
            if admin || (1..=MOD_BAN_MINUTES).contains(&minutes) {
                both
            } else {
                deny("Moderators mute for up to 7 days. Ask an Admin or the owner for longer.")
            }
        }
        ("POST", ["api", "community", "reports"]) => both,
        // like lifting a ban: an Admin's call (a Moderator could otherwise undo an Admin's or
        // the owner's mute; theirs last 7 days at most)
        ("POST", ["api", "community", "ungag"]) => if admin { both } else { deny("Lifting a mute is an Admin's call. A Moderator's mute ends by itself within 7 days.") },
        ("POST", ["api", "community", "settings"] | ["api", "community", "stats", "reset"]) => admins(),

        // ---- the server's setup ----------------------------------------------------
        ("POST", ["api", "extras", "rotation"] | ["api", "extras", "schedule"] | ["api", "extras", "settings"]) => admins(),
        ("POST", ["api", "welcome"] | ["api", "modevote"] | ["api", "chatwords"] | ["api", "scrim", "settings"] | ["api", "scrim", "action"]) => admins(),
        // maps only: other downloads (skins, sounds...) go into the owner's own game
        ("POST", ["api", "gb", "install"] | ["api", "gb", "uninstall"]) => {
            // (no section is maps; anything else, null included, isn't)
            let section = a.body.and_then(|b| b.get("section"));
            if !admin {
                deny(NOT_ROLE)
            } else if section.is_none() || section.is_some_and(|s| s.as_str() == Some("maps")) {
                both
            } else {
                deny("Only maps can be added on a shared server. Other downloads are the owner's.")
            }
        }
        ("POST", ["api", "mapflag"]) => admins(),
        ("POST", ["api", "sounds", "track"] | ["api", "sounds", "announcer"] | ["api", "sounds", "addon"]) => admins(),
        // the Rules page's tables: only the mode's own table files, every value checked against its
        // column's range there (modetables.rs save), so the body needs nothing trimmed here
        ("POST", ["api", "app", "mode-tables"]) => admins(),
        ("POST", ["api", "app", "mode-settings"]) => {
            if !admin {
                return deny(NOT_ROLE);
            }
            // only a setting the server's own game has for that mode (the endpoint takes any
            // name, so a password or rcon_password could otherwise go into the mode's config)
            let mode = a.body.and_then(|b| b["mode"].as_str()).unwrap_or("");
            let cvar = a.body.and_then(|b| b["cvar"].as_str()).unwrap_or("").to_ascii_lowercase();
            // and nothing the console keeps from them (config files the server runs, logs)
            if secret_setting(&cvar) || !known_setting(mode, &cvar) || console_line(Role::Admin, &cvar).is_err() {
                deny(NOT_YOURS)
            } else {
                both
            }
        }
        ("POST", ["api", "servers", _]) => {
            if !admin {
                return deny(NOT_ROLE);
            }
            // only the settings an Admin changes; the owner's ones never reach the server
            let Some(Value::Object(body)) = a.body else { return deny("That isn't a settings change.") };
            let kept: Map<String, Value> = body.iter().filter(|(k, _)| ADMIN_SERVER_FIELDS.contains(&k.as_str())).map(|(k, v)| (k.clone(), v.clone())).collect();
            Verdict::Allow(Some(Value::Object(kept)))
        }
        ("POST", ["api", "servers", _, action]) => {
            if admin && matches!(*action, "start" | "stop" | "restart") {
                both
            } else if matches!(*action, "start" | "stop" | "restart") {
                deny(NOT_ROLE)
            } else {
                deny(NOT_YOURS)
            }
        }

        // ---- sharing itself ----------------------------------------------------------
        ("POST", ["api", "control", "invite"]) => admins(),
        // joining it from their own game (the address and join password, used by their app)
        ("POST", ["api", "control", "join"]) => both,

        _ => deny(NOT_YOURS),
    }
}

// ---- typing in the console ------------------------------------------------------------

/// Console commands no helper types: keys and passwords, running other files or new
/// commands, what players download, logs, admins and plugins, and shutting it down.
const CONSOLE_NEVER: &[&str] = &[
    "exec", "alias", "writecfg", "cfg", "unbind", "bind", "quit", "exit", "sv_downloadurl", "sv_allowupload", "sv_allowdownload", "log", "developer",
    "meta", "amxx", "amx_rcon", "amx_cvar", "amx_cfg", "amx_addadmin", "amx_reloadadmins", "amx_execall", "amx_exec", "amx_execteam", "amx_pausecfg", "amx_on", "amx_off",
    "amx_plugincmd", "user", "sv_allow_dlfile", "gm_crash", "gm_fastdl", "gm_ai_url", "gm_ai_model", "mapchangecfgfile", "motd_write", "ls_list", "setinfo", "localinfo", "motdfile", "mapcyclefile", "servercfgfile", "lservercfgfile", "bannedcfgfile", "listipcfgfile",
    // where players' voices are sent
    "sv_ls_voice_feed",
    // what proves who owns the server or who a player is to the list service and Discord, and
    // ends an owner's claim
    "ls_claim", "ls_link_show", "ls_link_fail", "gm_ownerend",
];
/// Settings and commands that decide who has admin access in the game: what everyone without a
/// role may do (amx_default_access), how people log in (amx_mode), a plugin's admin level.
fn gives_access(name: &str) -> bool {
    name == "amx_mode" || name.contains("access") || ["amx_addadmin", "amx_sqladd", "amx_import"].iter().any(|p| name.starts_with(p))
}

/// Whether a console command or setting stays with the server's owner (any case).
pub fn owner_only(name: &str) -> bool {
    let c = name.to_ascii_lowercase();
    let starts = ["log", "logaddress", "sv_log", "sv_rcon", "rcon", "amx_plugin", "amx_pause", "amx_unpause"];
    CONSOLE_NEVER.contains(&c.as_str()) || starts.iter().any(|p| c.starts_with(p)) || gives_access(&c) || c.starts_with("ls_claim") || c.starts_with("ls_link") || c.starts_with("gm_owner") || secret_setting(&c)
}

/// The names in a console line however it's quoted or joined up, lowercase: its runs of
/// letters, digits and _, read with the quotes as breaks and again with them taken out.
pub fn names_in(line: &str) -> Vec<String> {
    let lower = line.to_ascii_lowercase();
    let mut out: Vec<String> = vec![];
    for text in [lower.replace('"', ""), lower] {
        for w in text.split(|c: char| !c.is_ascii_alphanumeric() && c != '_').filter(|w| !w.is_empty()) {
            if !out.iter().any(|o| o == w) {
                out.push(w.to_string());
            }
        }
    }
    out
}

/// Whether a console line names a key or password anywhere, quoted or not (a real setting's name:
/// a map or a player called secret_something isn't one).
pub fn names_secret(line: &str) -> bool {
    names_in(line).iter().any(|w| secret_name(w))
}

/// Commands whose words are text people read, whatever they say.
pub fn only_text(cmd: &str) -> bool {
    ["say", "amx_say", "amx_csay", "amx_tsay", "amx_chat", "amx_psay", "gm_announce"].iter().any(|c| c.eq_ignore_ascii_case(cmd))
}

/// What a Moderator types: talk, look, kick, ban and mute for up to 7 days, change the map
/// (kicks, slaps and slays by SteamID, like bans).
/// (Lifting a mute is an Admin's call, as on the Community page: no amx_ungag.)
const CONSOLE_MOD: &[&str] = &[
    "say", "status", "users", "banid", "changelevel", "amx_kick", "amx_ban", "amx_banip", "amx_map", "amx_say", "amx_csay",
    "amx_tsay", "amx_chat", "amx_who", "amx_gag", "amx_slap", "amx_slay", "amx_last",
];

/// Whether a helper may send this console line. One command per line (no `;` or line
/// breaks, which the game would run as more commands), nothing on CONSOLE_NEVER or naming
/// a key or password, and for a Moderator only CONSOLE_MOD, with bans of 1 to 7 days.
pub fn console_line(role: Role, line: &str) -> Result<(), String> {
    let line = line.trim();
    if line.is_empty() || line.len() > 200 || line.chars().any(|c| c.is_control()) {
        return Err(crate::i18n::Msg::new("control.rules.thatCommandCantBeSent", "That command can't be sent.").en().into());
    }
    if line.contains(';') {
        return Err(crate::i18n::Msg::new("control.rules.oneCommandAtATime", "One command at a time (no ;).").en().into());
    }
    // the game reads a quoted name ("exec") as the command itself, and may read letters
    // outside plain ASCII as spaces: the command has to be a plain word, the line plain text
    if !line.chars().all(|c| c.is_ascii_graphic() || c == ' ') {
        return Err(crate::i18n::Msg::new("control.rules.plainLettersNumbersSymbols", "Only plain letters, numbers and symbols can be sent.").en().into());
    }
    let words: Vec<&str> = line.split_whitespace().collect();
    let cmd = words[0].to_ascii_lowercase();
    if !cmd.chars().all(|c| c.is_ascii_alphanumeric() || "_+-.".contains(c)) {
        return Err(crate::i18n::Msg::new("control.rules.startWithTheCommandsPlain", "Start with the command's plain name (no quotes).").en().into());
    }
    // quotes could make the game see other words than these (a ban's length)
    if role == Role::Moderator && line.contains('"') {
        return Err(crate::i18n::Msg::new("control.rules.moderatorsSendCommandsWithoutQuotes", "Moderators send commands without quotes.").en().into());
    }
    if owner_only(&cmd) {
        return Err(crate::i18n::Msg::new("control.rules.ownerCommand", "{{command}} stays with the server's owner.").arg("command", &cmd).en());
    }
    // a setting named in the line (amx_cvar is out already): no keys or passwords either
    if !only_text(&cmd) && names_secret(line) {
        return Err(crate::i18n::Msg::new("control.rules.passwordsKeysStayServers", "Passwords and keys stay with the server's owner.").en().into());
    }
    if role == Role::Admin {
        return Ok(());
    }
    if !CONSOLE_MOD.contains(&cmd.as_str()) {
        return Err(format!("{cmd} isn't in a Moderator's commands."));
    }
    // bans: banid <minutes> <id>; amx_ban / amx_banip <player> <minutes> [reason]
    let minutes = match cmd.as_str() {
        "banid" => Some(words.get(1)),
        // amx_gag <player> <minutes>: 0 would be until removed
        "amx_ban" | "amx_banip" | "amx_gag" => Some(words.get(2)),
        _ => None,
    };
    // kicks, slaps and slays by SteamID too, so the guard can tell who it is (plain kick
    // takes a name or #userid: the Players page kicks for them instead)
    if matches!(cmd.as_str(), "amx_kick" | "amx_slap" | "amx_slay") && mod_target(line).is_none() {
        return Err(crate::i18n::Msg::new("control.rules.moderatorsKickSlapAndSlay", "Moderators kick, slap and slay by SteamID here (STEAM_0:1:12345). For a player in the game, use the Players page.").en().into());
    }
    if let Some(m) = minutes {
        let ok = m.and_then(|m| m.parse::<u64>().ok()).is_some_and(|m| (1..=MOD_BAN_MINUTES).contains(&m));
        if !ok {
            return Err(crate::i18n::Msg::new("control.rules.moderatorsBanMinuteDays", "Moderators ban for 1 minute to 7 days (10080 minutes).").en().into());
        }
        // by SteamID, so the owner's app can tell it isn't the owner, an Admin or a helper
        if mod_target(line).is_none() {
            return Err(crate::i18n::Msg::new("control.rules.moderatorsBanMuteSteamid", "Moderators ban and mute by SteamID here (STEAM_0:1:12345). For a player in the game, use the Players page.").en().into());
        }
    }
    Ok(())
}

/// The SteamID a Moderator's console ban, mute, kick, slap or slay is for: banid <minutes> <id>,
/// amx_ban / amx_banip / amx_gag <player> <minutes>, amx_kick / amx_slap / amx_slay <player>.
pub fn mod_target(line: &str) -> Option<String> {
    let words: Vec<&str> = line.split_whitespace().collect();
    let who = match words.first()?.to_ascii_lowercase().as_str() {
        "banid" => words.get(2)?,
        "amx_ban" | "amx_banip" | "amx_gag" | "amx_kick" | "amx_slap" | "amx_slay" => words.get(1)?,
        _ => return None,
    };
    let id = who.to_ascii_uppercase();
    crate::admins::valid_playerid(&id).then_some(id)
}

/// The words that make a name a key's or password's: the one list (settings here and in the
/// console's suggestions, the names in what AI agents read).
pub const SECRET_WORDS: &[&str] = &["password", "passwd", "rcon", "token", "secret", "webhook", "apikey"];

/// Settings whose names look like a password's by the rules below but are plain switches: the
/// brain's ZE ladder switch (pass = go past each other on a ladder).
pub const NOT_SECRET: &[&str] = &["bot_ls_ze_zombie_ladder_pass"];

/// Settings that are keys or passwords, never set by a helper anywhere. For something known to be
/// a setting's name: broad, so one nobody thought of is kept too. (In a text: `secret_name`.)
pub fn secret_setting(cvar: &str) -> bool {
    let c = cvar.to_ascii_lowercase();
    if NOT_SECRET.contains(&c.as_str()) {
        return false;
    }
    SECRET_WORDS.iter().chain(&["downloadurl", "fastdl", "ai_url", "_key", "sql_"]).any(|w| c.contains(w)) || c.ends_with("_pass") || c.contains("_pass_") || c == "sv_lan"
}

/// Whether a word in a text is the name of a key or password setting: a known one, or one made the
/// way settings are (sv_password, bb_sql_pass, gm_discord_webhook, x_api_key). Not a word people
/// write (password, SecretAgent), nor a map (zm_secret_lab, de_secret).
pub fn secret_name(word: &str) -> bool {
    let c = word.to_ascii_lowercase();
    if NOT_SECRET.contains(&c.as_str()) {
        return false;
    }
    if ["sv_lan", "gm_fastdl", "gm_ai_url", "adminpassword", "serverpassword", "joinpassword", "proxypassword", "spectatorpassword"].contains(&c.as_str()) || c.contains("downloadurl") {
        return true;
    }
    let parts: Vec<&str> = c.split('_').collect();
    // (one word: a sentence isn't a name)
    if parts.len() < 2 || !c.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
        return false;
    }
    if parts.iter().any(|p| p.ends_with("password") || p.ends_with("passwd") || ["rcon", "sql", "webhook"].contains(p)) {
        return true;
    }
    const MAPS: &[&str] = &["de", "cs", "as", "es", "zm", "ze", "jail", "jb", "surf", "kz", "hns", "dr", "deathrun", "gg", "aim", "fy", "awp", "he", "ka", "bb", "br", "fun", "sj", "dm", "ba", "bhop", "cz", "ls", "ttt"];
    let ends = parts.last().is_some_and(|p| ["pass", "pw", "token", "secret", "apikey", "key"].contains(p));
    ends && (parts.len() > 2 || !MAPS.contains(&parts[0]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn ask<'a>(role: Role, method: &'a str, path: &'a str, body: Option<&'a Value>) -> Verdict {
        check(&Ask { role, method, path, server: "friday", body }, &|mode, cvar| mode == "zp5" && cvar == "zp_lighting")
    }
    fn ok(v: &Verdict) -> bool {
        matches!(v, Verdict::Allow(_))
    }

    #[test]
    fn nothing_unless_named() {
        for r in [Role::Moderator, Role::Admin] {
            for (m, p) in [
                ("GET", "/api/servers"),
                ("POST", "/api/servers/friday/delete"),
                ("POST", "/api/servers/friday/rebuild"),
                ("POST", "/api/servers/friday/join"),
                ("POST", "/api/servers/friday/rcon-password"),
                ("POST", "/api/servers/friday/rcon-password/show"),
                ("POST", "/api/servers/friday/webstatus/secret"),
                ("GET", "/api/servers/friday/webstatus"),
                ("GET", "/api/servers/friday/hltv"),
                ("POST", "/api/servers/friday/console/send"),
                ("POST", "/api/servers/select"),
                ("GET", "/api/app"),
                ("GET", "/api/app/phone"),
                ("POST", "/api/app/update/check"),
                ("GET", "/api/app/diagnostics"),
                ("POST", "/api/share"),
                ("GET", "/api/admins"),
                ("POST", "/api/admins/person"),
                ("POST", "/api/admins/settings"),
                ("POST", "/api/lists"),
                ("POST", "/api/setup/install"),
                ("POST", "/api/backup/export"),
                ("POST", "/api/mods/plugins/add"),
                ("POST", "/api/mods/plugins/pick"),
                ("POST", "/api/mods/plugins/install"),
                ("POST", "/api/mods/plugins/cancel"),
                ("POST", "/api/mods/plugins/remove"),
                ("DELETE", "/api/state"),
                ("GET", "/api/nothing"),
            ] {
                assert!(!ok(&ask(r, m, p, None)), "{r:?} {m} {p}");
            }
        }
    }

    #[test]
    fn both_read_bans() {
        for r in [Role::Moderator, Role::Admin] {
            assert!(ok(&ask(r, "GET", "/api/admins/bans", None)), "{r:?}");
            assert!(!ok(&ask(r, "GET", "/api/admins", None)), "{r:?}");
        }
        assert!(!ok(&ask(Role::Moderator, "POST", "/api/admins/unban", Some(&json!({"kind": "id", "value": "STEAM_0:1:1"})))));
    }

    #[test]
    fn only_their_server() {
        assert!(!ok(&ask(Role::Admin, "GET", "/api/servers/other/console", None)));
        assert!(!ok(&ask(Role::Admin, "POST", "/api/servers/other/restart", None)));
        assert!(ok(&ask(Role::Admin, "POST", "/api/servers/friday/restart", None)));
        assert!(ok(&ask(Role::Moderator, "GET", "/api/servers/friday/console", None)));
    }

    #[test]
    fn moderators() {
        let m = Role::Moderator;
        assert!(ok(&ask(m, "GET", "/api/state", None)));
        assert!(ok(&ask(m, "POST", "/api/admins/kick", Some(&json!({"id": "STEAM_0:1:1"})))));
        assert!(ok(&ask(m, "POST", "/api/admins/ban", Some(&json!({"id": "STEAM_0:1:1", "minutes": 60})))));
        assert!(!ok(&ask(m, "POST", "/api/admins/ban", Some(&json!({"id": "STEAM_0:1:1", "minutes": 0})))), "for good: admins only");
        assert!(!ok(&ask(m, "POST", "/api/admins/ban", Some(&json!({"id": "STEAM_0:1:1", "minutes": MOD_BAN_MINUTES + 1})))));
        assert!(ok(&ask(m, "POST", "/api/cmd", Some(&json!({"cmd": "gm_map", "args": ["de_dust2"]})))));
        assert!(!ok(&ask(m, "POST", "/api/cmd", Some(&json!({"cmd": "gm_set", "args": ["mp_timelimit", "5"]})))));
        assert!(!ok(&ask(m, "POST", "/api/servers/friday/restart", None)));
        assert!(!ok(&ask(m, "POST", "/api/servers/friday", Some(&json!({"name": "x"})))));
        assert!(!ok(&ask(m, "POST", "/api/gb/install", None)));
        assert!(!ok(&ask(m, "POST", "/api/control/invite", None)));
        assert!(!ok(&ask(m, "GET", "/api/extras", None)));
    }

    #[test]
    fn console() {
        let (a, m) = (Role::Admin, Role::Moderator);
        for ok in ["mp_timelimit 30", "changelevel de_inferno", "bot_add", "say \"hello there\"", "amx_ban bob 0 cheating"] {
            assert!(console_line(a, ok).is_ok(), "admin: {ok}");
        }
        for bad in ["\"exec\" x.cfg", "\"logaddress_add\" 1.2.3.4 27500", "\"alias\" x quit", "gm_fastdl http://x", "gm_ai_url 1.2.3.4:80", "gm_ai_model 1.2.3.4:80", "\u{e9}exec x", "rcon_password x", "sv_password abc", "say hi; rcon_password x", "exec evil.cfg", "alias x quit", "amx_cvar sv_password x", "amx_rcon status", "amx_addadmin me abcdefghijklmnopqrstu", "sv_downloadurl http://x", "logaddress_add 1.2.3.4 1", "meta unload amxx", "amxx pause admin.amxx", "quit", "echo hi
quit", "SV_PASSWORD x", "sv_rcon_banpenalty 0", "amx_pluginsdisable x", "user Bob", "user #2", "sv_allow_dlfile 1"] {
            assert!(console_line(a, bad).is_err(), "admin: {bad}");
        }
        assert!(console_line(m, "say hi").is_ok() && console_line(m, "changelevel de_dust2").is_ok());
        // kicks, slaps and slays by SteamID, so the guard knows who (the Players page for the rest)
        assert!(console_line(m, "kick bob").is_err() && console_line(m, "amx_slay bob").is_err() && console_line(m, "amx_kick #5").is_err());
        assert!(console_line(m, "amx_kick STEAM_0:1:5 afk").is_ok() && console_line(m, "amx_slap STEAM_0:1:5 0").is_ok());
        assert_eq!(mod_target("amx_slay STEAM_0:1:5"), Some("STEAM_0:1:5".into()));
        assert!(console_line(m, "banid 60 STEAM_0:1:1 kick").is_ok() && console_line(m, "amx_ban STEAM_0:1:2 10080 spam").is_ok());
        assert!(console_line(m, "amx_ban bob 60 spam").is_err() && console_line(m, "banid 60 #5").is_err(), "by SteamID only");
        assert_eq!(mod_target("amx_gag steam_0:0:7 60"), Some("STEAM_0:0:7".into()));
        // players with their own copy of the game (Reunion's VALVE_ IDs) too; never a LAN one
        assert_eq!(mod_target("amx_kick valve_1:0:9 afk"), Some("VALVE_1:0:9".into()));
        assert_eq!(mod_target("amx_kick VALVE_ID_LAN"), None);
        assert!(secret_setting("amx_sql_pass") && !secret_setting("wc3_cham_passive"));
        // (the brain's ZE ladder switch ends in _pass but is a switch; a made-up one still counts)
        assert!(!secret_setting("bot_ls_ze_zombie_ladder_pass") && !secret_name("bot_ls_ze_zombie_ladder_pass"));
        assert!(secret_setting("bot_ls_ze_admin_pass") && secret_name("bot_ls_ze_admin_pass"));
        assert!(console_line(m, "banid 0 STEAM_0:1:1").is_err(), "for good: admins only");
        assert!(console_line(m, "amx_ban bob 99999").is_err() && console_line(m, "amx_ban bob").is_err());
        assert!(console_line(m, "amx_gag STEAM_0:1:3 60 chat").is_ok() && console_line(m, "amx_gag STEAM_0:1:3 0").is_err(), "mutes until removed: admins only");
        assert!(console_line(m, "amx_ungag STEAM_0:1:3").is_err() && console_line(a, "amx_ungag STEAM_0:1:3").is_ok(), "lifting a mute: admins only");
        assert!(console_line(a, "sv_cheats 1").is_ok() && console_line(m, "sv_cheats 1").is_err());
        assert!(console_line(m, "amx_ban \"#5 60 x\" 0 spam").is_err(), "quotes could hide a ban for good");
        assert!(console_line(a, "say \"hello there\"").is_ok(), "admins may quote what they say");
        assert!(console_line(m, "mp_timelimit 30").is_err() && console_line(m, "bot_add").is_err());
        assert!(ok(&ask(m, "POST", "/api/servers/friday/console/send", Some(&json!({"command": "amx_kick STEAM_0:1:9"})))));
        assert!(!ok(&ask(a, "POST", "/api/servers/friday/console/send", Some(&json!({"command": "rcon_password x"})))));
        assert!(!ok(&ask(a, "POST", "/api/servers/other/console/send", Some(&json!({"command": "status"})))));
    }

    #[test]
    fn community_roles_for_admins_of_their_server_only() {
        let (a, m) = (Role::Admin, Role::Moderator);
        assert!(ok(&ask(a, "GET", "/api/roles/server/friday/applications", None)));
        assert!(ok(&ask(a, "POST", "/api/roles/server/friday/applications/7/invite", None)));
        assert!(ok(&ask(a, "POST", "/api/roles/server/friday/applications/7/revoke", None)));
        for p in ["/api/roles/server/other/applications", "/api/roles/server/friday", "/api/roles/server/friday/claim", "/api/roles/server/friday/settings",
                  "/api/roles/server/friday/owner-code", "/api/roles/server/friday/unclaim", "/api/roles/server/other/applications/7/invite"] {
            assert!(!ok(&ask(a, "GET", p, None)) && !ok(&ask(a, "POST", p, None)), "{p}");
        }
        assert!(!ok(&ask(m, "GET", "/api/roles/server/friday/applications", None)));
        assert!(!ok(&ask(m, "POST", "/api/roles/server/friday/applications/7/invite", None)));
    }

    #[test]
    fn admins() {
        let a = Role::Admin;
        assert!(ok(&ask(a, "POST", "/api/cmd", Some(&json!({"cmd": "gm_set", "args": ["mp_timelimit", "5"]})))));
        assert!(!ok(&ask(a, "POST", "/api/cmd", Some(&json!({"cmd": "gm_crash"})))));
        assert!(ok(&ask(a, "POST", "/api/admins/ban", Some(&json!({"id": "STEAM_0:1:1", "minutes": 0})))));
        assert!(ok(&ask(a, "POST", "/api/gb/install", None)));
        assert!(ok(&ask(a, "POST", "/api/gb/install", Some(&json!({"mod": 1, "file": 2, "section": "maps"})))));
        assert!(!ok(&ask(a, "POST", "/api/gb/install", Some(&json!({"mod": 1, "file": 2, "section": "skins"})))), "the owner's own game");
        assert!(!ok(&ask(a, "POST", "/api/gb/uninstall", Some(&json!({"mod": 1, "section": "sounds"})))));
        assert!(!ok(&check(&Ask { role: a, method: "POST", path: "/api/servers/select", server: "select", body: Some(&json!({})) }, &|_, _| false)));
        assert!(!ok(&ask(Role::Moderator, "POST", "/api/community/gag", Some(&json!({"id": "x", "minutes": 0})))));
        assert!(ok(&ask(Role::Moderator, "POST", "/api/community/gag", Some(&json!({"id": "x", "minutes": 60})))));
        assert!(ok(&ask(a, "POST", "/api/control/invite", None)));
        // the owner's settings never get through: only theirs are kept
        let body = json!({"name": "New", "maxplayers": 16, "visibility": "listed", "password": "x", "port": 27099, "listen_ip": "1.2.3.4", "extra_args": "+exec evil.cfg", "public_address": "a.b", "ls_listed": true});
        assert_eq!(ask(a, "POST", "/api/servers/friday", Some(&body)), Verdict::Allow(Some(json!({"name": "New", "maxplayers": 16}))));
        // mode settings: only what the game reports, never passwords or rcon
        assert!(ok(&ask(a, "POST", "/api/app/mode-settings", Some(&json!({"mode": "zp5", "cvar": "zp_lighting", "value": "a"})))));
        assert!(!ok(&ask(a, "POST", "/api/app/mode-settings", Some(&json!({"mode": "zp5", "cvar": "rcon_password", "value": "a"})))));
        assert!(!ok(&ask(a, "POST", "/api/app/mode-settings", Some(&json!({"mode": "zp5", "cvar": "servercfgfile", "value": "x.cfg"})))));
        assert!(!ok(&ask(a, "POST", "/api/app/mode-settings", Some(&json!({"mode": "zp5", "cvar": "mapchangecfgfile", "value": "x.cfg"})))));
        // the Rules page's tables (STAB M1): an Admin's, as the mode settings are; never a Moderator's
        let row = json!({"mode": "zp5", "table": "zp5_zombies", "rows": [{"id": "Classic Zombie", "values": {"HEALTH": "2500"}}]});
        assert!(ok(&ask(a, "GET", "/api/app/mode-tables", None)));
        assert!(ok(&ask(a, "POST", "/api/app/mode-tables", Some(&row))));
        assert!(!ok(&ask(Role::Moderator, "GET", "/api/app/mode-tables", None)));
        assert!(!ok(&ask(Role::Moderator, "POST", "/api/app/mode-tables", Some(&row))));
    }

    #[test]
    fn helpers_never_prove_ownership() {
        for line in ["ls_claim lsc-abc", "LS_CLAIM x", "ls_claim", "ls_link_show 5 ABCD", "ls_link_fail 5 x", "gm_ownerend \"STEAM_0:1:5\"", "gm_ownerend x", "ls_list 1"] {
            for role in [Role::Admin, Role::Moderator] {
                assert!(console_line(role, line).is_err(), "{line}");
            }
        }
        let set = json!({"mode": "zp5", "cvar": "ls_claim", "value": "x"});
        assert!(!ok(&check(&Ask { role: Role::Admin, method: "POST", path: "/api/app/mode-settings", server: "friday", body: Some(&set) }, &|_, _| true)));
    }

    #[test]
    fn helpers_never_raise_access() {
        for line in ["amx_default_access abcdefghijklmnopqrstu", "AMX_DEFAULT_ACCESS z", "amx_mode 0", "sh_adminaccess z", "amx_addadmin x", "amx_sqladdadmin x", "sv_ls_voice_feed 1.2.3.4:5"] {
            assert!(console_line(Role::Admin, line).is_err(), "{line}");
        }
        for cvar in ["amx_default_access", "amx_mode", "sh_adminaccess"] {
            for c in [cvar.to_string(), cvar.to_uppercase()] {
                let body = json!({"mode": "zp5", "cvar": c, "value": "z"});
                assert!(!ok(&check(&Ask { role: Role::Admin, method: "POST", path: "/api/app/mode-settings", server: "friday", body: Some(&body) }, &|_, _| true)), "{c}");
                assert!(!ok(&ask(Role::Admin, "POST", "/api/cmd", Some(&json!({"cmd": "gm_set", "args": [c, "z"]})))), "{c}");
            }
        }
    }

    #[test]
    fn secrets_named_anywhere() {
        for line in ["amx_cvar sv_password x", "amx_cvar \"SV_Password\" x", "x \"y sv_lan\"", "amx_cvar sv_pass\"word\" x", "a,rcon_password,b", "echo \"amx_sql_pass"] {
            assert!(names_secret(line), "{line}");
            assert!(console_line(Role::Admin, line).is_err(), "{line}");
        }
        // what people write, players and maps aren't settings
        for line in ["changelevel zm_secret_lab", "changelevel de_secret", "say the password is on our Discord", "amx_say ask for the sv_password", "amx_ban SecretAgent 0 stole a token", "amx_kick \"The Secretary\""] {
            assert!(console_line(Role::Admin, line).is_ok(), "{line}");
        }
        for args in [json!(["the", "password", "is", "on", "Discord"]), json!(["tokens for everyone!"])] {
            assert!(ok(&ask(Role::Moderator, "POST", "/api/cmd", Some(&json!({"cmd": "gm_announce", "args": args})))));
        }
        assert!(ok(&ask(Role::Moderator, "POST", "/api/cmd", Some(&json!({"cmd": "gm_map", "args": ["zm_secret_lab"]})))));
        assert!(!ok(&ask(Role::Admin, "POST", "/api/cmd", Some(&json!({"cmd": "gm_map", "args": ["rcon_password"]})))));
        for name in ["sv_password", "RCON_password", "bb_sql_pass", "kz_sql_host", "gm_discord_webhook", "x_api_key", "my_token", "adminPassword", "sv_downloadurl"] {
            assert!(secret_name(name) && secret_setting(name), "{name}");
        }
        for name in ["password", "SecretAgent", "zm_secret_lab", "de_secret", "token", "mysql_amxx", "passive_key_x", "sv_gravity"] {
            assert!(!secret_name(name), "{name}");
        }
        assert!(!names_secret("mp_timelimit 30") && !names_secret("say \"hello there\"") && !names_secret("wc3_cham_passive 1"));
        assert_eq!(names_in("A \"b c\";d"), ["a", "b", "c", "d"]);
    }

    #[test]
    fn cmd_never_sets_a_secret() {
        let body = json!({"cmd": "gm_set", "args": ["rcon_password", "x"]});
        assert!(!ok(&ask(Role::Admin, "POST", "/api/cmd", Some(&body))));
        let body = json!({"cmd": "gm_set", "args": ["gm_hb_aim", "1"]});
        assert!(ok(&ask(Role::Admin, "POST", "/api/cmd", Some(&body))));
    }
}
