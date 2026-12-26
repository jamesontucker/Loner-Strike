//! Small checks and filters shared word for word by the app and `ls-control` (the shared
//! control service on a Linux server, app/server-agent), which compiles this file in with
//! `#[path]`. Plain std only: nothing from the app's crate.

/// A SteamID as the game writes it: STEAM_X:Y:Z (X 0 to 5, Y 0 or 1, Z a number).
pub fn valid_steamid(s: &str) -> bool {
    let Some(rest) = s.strip_prefix("STEAM_") else { return false };
    let mut parts = rest.split(':');
    let (Some(x), Some(y), Some(z), None) = (parts.next(), parts.next(), parts.next(), parts.next()) else { return false };
    let digits = |p: &str, max: usize| !p.is_empty() && p.len() <= max && p.bytes().all(|c| c.is_ascii_digit());
    digits(x, 1) && x.as_bytes()[0] <= b'5' && (y == "0" || y == "1") && digits(z, 10) && z.parse::<u32>().is_ok() && !(z.len() > 1 && z.starts_with('0'))
}

/// A player's ID for moderation (bans, mutes, a Moderator's kick, who joined): a SteamID, or a
/// VALVE_ one ("VALVE_1:0:123456") that Reunion gives a client without Steam. Never a
/// STEAM_ID_* / VALVE_ID_* one (LAN, pending: anyone can have those). Roles and ownership keep
/// valid_steamid.
pub fn valid_playerid(s: &str) -> bool {
    valid_steamid(s) || s.strip_prefix("VALVE_").is_some_and(|rest| valid_steamid(&format!("STEAM_{rest}")))
}

/// What a Moderator is told when the player is the owner, an Admin, a Moderator or a helper.
pub const OUTRANKED: &str = "Moderators can't ban, mute, kick, slap or slay the server's owner, its Admins or Moderators, or anyone helping run it.";
/// OUTRANKED as a template the reply middleware recognizes (i18n::annotate)
#[allow(dead_code)]
const OUTRANKED_MSG: crate::i18n::Msg = crate::i18n::Msg::new("control.outranked", "Moderators can't ban, mute, kick, slap or slay the server's owner, its Admins or Moderators, or anyone helping run it.");

/// The SteamID of the player with this userid, from the game's `status` answer
/// (`#  2 "Name" 7 STEAM_0:1:123 0 05:00 30 0 1.2.3.4:27005`). None: not in the game.
pub fn steamid_for_uid(status: &str, uid: u32) -> Option<String> {
    status.lines().filter(|l| l.trim_start().starts_with('#')).find_map(|l| {
        let (_, rest) = l.rsplit_once('"')?;
        let mut w = rest.split_whitespace();
        (w.next()?.parse::<u32>().ok()? == uid).then(|| w.next().map(String::from)).flatten()
    })
}

/// Whether two SteamIDs are the same account. The game ignores the first number (the
/// "universe": STEAM_0 and STEAM_1 are one account), so only Y:Z counts.
pub fn same_steamid(a: &str, b: &str) -> bool {
    let tail = |s: &str| s.trim().to_ascii_uppercase().strip_prefix("STEAM_").and_then(|r| r.split_once(':')).map(|(_, yz)| yz.to_string());
    match (tail(a), tail(b)) {
        (Some(x), Some(y)) => x == y,
        _ => a.trim().eq_ignore_ascii_case(b.trim()),
    }
}

/// A command argument the panel may send: plain words only (the UI checks the same rule).
/// ('$' for maps like $2000$: the game's console doesn't expand it, and the commands sent to a
/// server on another machine quote every argument)
pub fn safe_arg(a: &str) -> bool {
    !a.is_empty() && a.len() <= 64 && a.bytes().all(|c| c.is_ascii_alphanumeric() || b"_.-$".contains(&c))
}

/// gm_announce's free text: only characters that can't end or extend the console command.
pub fn announce_text(args: &[String]) -> String {
    let text: String = args.join(" ").chars().filter(|c| c.is_ascii_alphanumeric() || " _.,!?'()+-:#@&%/".contains(*c)).take(120).collect();
    text.trim().to_string()
}

/// A kick reason the player sees: letters, digits and plain punctuation only, so it can't
/// end or extend the console command.
pub fn kick_reason(s: &str) -> String {
    let kept: String = s.chars().filter(|c| c.is_ascii_alphanumeric() || " _.,!?'()+-:#@&%/".contains(*c)).take(64).collect();
    kept.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The engine's own kick by userid, with the reason shown to them when there is one.
pub fn kick_line(uid: u32, reason: &str) -> String {
    let reason = kick_reason(reason);
    if reason.is_empty() {
        format!("kick #{uid}")
    } else {
        format!("kick #{uid} \"{reason}\"")
    }
}

/// The console without the app's own checks every few seconds ("Rcon from <from>", the
/// address the app knocks on, and the gm_status it sent), which would bury chat and
/// everything else; nor what the console's suggestions ask for (the command lists, and a
/// setting's value: one word on its own).
pub fn without_polls(lines: Vec<String>, from: &str, is_setting: &dyn Fn(&str) -> bool) -> Vec<String> {
    let ours = format!("Rcon from {from}:");
    let mut after_ours = false;
    lines
        .into_iter()
        .filter(|l| {
            let t = l.trim();
            let was_ours = std::mem::replace(&mut after_ours, t.starts_with(&ours) || t.starts_with("Rcon from 127.0.0.1:"));
            if after_ours {
                return false;
            }
            if !t.starts_with("rcon ") {
                return true;
            }
            if t.ends_with(" gm_status") || t.ends_with(" gm_status_full") {
                return false;
            }
            // the voice add-on telling the server where to send voice, every 30 s
            if t.splitn(2, "\" ").nth(1).is_some_and(|c| c.trim().starts_with("sv_ls_voice_feed ")) {
                return false;
            }
            // rcon <challenge> "<password>" <command>
            let cmd = t.splitn(2, "\" ").nth(1).unwrap_or("").trim();
            let lists = matches!(cmd, "cmdlist" | "cvarlist" | "amxx cmds" | "amxx cvars") || cmd.strip_prefix("amx_help ").is_some_and(|n| n.parse::<u32>().is_ok());
            // a setting's value looked up for the suggestions (a known setting on its own);
            // a one-word command typed in the console (status) stays
            !(was_ours && (lists || (!cmd.is_empty() && !cmd.contains(' ') && is_setting(cmd))))
        })
        .collect()
}

/// The server logs every RCON command with its password ("rcon 1234 "secret" status"),
/// and rcon_password / sv_password changes too: blank them out before showing the console.
pub fn hide_passwords(line: &str) -> String {
    // a setting as cvarlist lists it ("rcon_password                : secret, sv"), or
    // as the game answers its name ("rcon_password" is "secret"): a key's value blanked
    if let Some((name, _)) = line.split_once(" : ") {
        let name = name.trim();
        // (a setting's, not someone's whose chat line it is: "SecretAgent : hi")
        let setting = super::rules::secret_name(name) || (super::rules::secret_setting(name) && name.contains('_') && !name.contains(|c: char| c.is_ascii_uppercase()) && line.contains("  "));
        if !name.contains(' ') && setting {
            return format!("{} : ••••", line.split_once(" : ").map_or("", |p| p.0));
        }
    }
    if let Some(rest) = line.trim_start().strip_prefix('"') {
        if let Some((name, after)) = rest.split_once('"') {
            if after.trim_start().starts_with("is ") && super::rules::secret_setting(name) {
                return format!("\"{name}\" is \"••••\"");
            }
        }
    }
    hide_named(&hide_rcon(line))
}

/// The blanked value
pub const HIDDEN: &str = "••••";

/// `rcon <challenge> "<password>" <command>` with the password blanked, each time it's there.
fn hide_rcon(line: &str) -> String {
    let lower = line.to_ascii_lowercase();
    let mut out = String::new();
    let mut at = 0;
    while let Some(i) = lower[at..].find("rcon ").map(|i| at + i + 5) {
        let rest = &line[i..];
        let digits = rest.trim_start().bytes().take_while(|b| b.is_ascii_digit()).count();
        let after = rest.trim_start()[digits..].trim_start();
        if digits > 0 && !after.is_empty() && !after.starts_with('"') {
            // not quoted: the one word
            let start = line.len() - after.len();
            let end = start + after.find(char::is_whitespace).unwrap_or(after.len());
            out.push_str(&line[at..start]);
            out.push_str(HIDDEN);
            at = end;
        } else if let Some(q) = rest.find('"').map(|q| i + q) {
            out.push_str(&line[at..q]);
            out.push_str(&format!("\"{HIDDEN}\""));
            match line[q + 1..].find('"') {
                Some(e) => at = q + 1 + e + 1,
                None => return out, // never closed: the rest is the password
            }
        } else {
            out.push_str(&line[at..i]);
            at = i;
        }
    }
    out.push_str(&line[at..]);
    out
}

/// The value after the name of a key or password setting blanked, however the game or a plugin
/// words it (`sv_password abc`, `"sv_password" "abc"`, `cvar "sv_password" changed to "abc"`,
/// AMX Mod X's `set cvar (name "sv_password") (value "abc")`). Only a real setting's name counts
/// (rules::secret_name), or a plain "password" that's clearly one's name: what people are called,
/// maps and what they say stay as they are.
fn hide_named(line: &str) -> String {
    // (a row of the game's player list)
    if line.trim_start().starts_with('#') {
        return line.to_string();
    }
    let word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let mut out = String::new();
    let mut at = 0; // what's been passed on to `out`
    let mut i = 0;
    while let Some(start) = line[i..].find(word).map(|s| i + s) {
        let end = start + line[start..].find(|c: char| !word(c)).unwrap_or(line.len() - start);
        i = end;
        let name = &line[start..end];
        let plain = name.eq_ignore_ascii_case("password") || name.eq_ignore_ascii_case("passwd");
        if !plain && !super::rules::secret_name(name) {
            continue;
        }
        let mut rest = &line[end..];
        // a file (gm_fastdl.amxx), a player ("name<3><STEAM_...>")
        if rest.strip_prefix('.').is_some_and(|r| r.starts_with(word)) || rest.starts_with('<') {
            continue;
        }
        let quoted_name = line[..start].ends_with('"') && rest.starts_with('"');
        if quoted_name {
            rest = &rest[1..];
        } else if rest.starts_with('"') {
            continue; // the end of what someone said
        }
        // (in a plugin's source a name is followed by a comma: only a value in quotes is one)
        let code = quoted_name && rest.trim_start().starts_with(',') && !rest.trim_start()[1..].trim_start().starts_with('"');
        // (name "sv_password") (value "abc")
        if let Some(r) = rest.strip_prefix(')').and_then(|r| r.trim_start().strip_prefix("(value")) {
            rest = r;
        }
        let mut sep = false;
        loop {
            let t = rest.trim_start();
            if let Some(r) = t.strip_prefix([':', '=', ',']) {
                sep |= !t.starts_with(',');
                rest = r;
                continue;
            }
            let w = t.len() - t.trim_start_matches(word).len();
            let joins = ["is", "to", "changed", "set", "now", "was", "value"].iter().any(|j| t[..w].eq_ignore_ascii_case(j));
            // (the last word of the line is the value, whatever it is)
            if joins && !t[w..].trim().is_empty() {
                sep |= t[..w].eq_ignore_ascii_case("to");
                rest = &t[w..];
                continue;
            }
            rest = t;
            break;
        }
        let value = line.len() - rest.len();
        if rest.starts_with('"') {
            out.push_str(&line[at..value]);
            out.push_str(&format!("\"{HIDDEN}\""));
            match line[value + 1..].find('"') {
                Some(e) => {
                    at = value + 1 + e + 1;
                    i = at;
                    continue;
                }
                None => return out, // never closed: the rest is the value
            }
        }
        let first = line[..start].trim_start_matches(['"', ' ', '\t']).is_empty();
        let flag = ["true", "false", "null"].iter().any(|f| rest.strip_prefix(*f).is_some_and(|r| !r.starts_with(word)));
        // ("password abc", the command, and nothing more; or a line that starts "password: abc")
        let named = !plain || (first && (sep || (name == "password" && !rest.trim_end().contains(char::is_whitespace)))) || (quoted_name && sep);
        if flag || code || !named || !rest.contains(|c: char| c.is_alphanumeric()) || rest.starts_with(')') {
            continue;
        }
        out.push_str(&line[at..value]);
        out.push_str(HIDDEN);
        if first || sep {
            return out; // all that follows
        }
        at = value + rest.find([' ', '\t', '"', ';']).unwrap_or(rest.len());
        i = at;
    }
    out.push_str(&line[at..]);
    out
}

/// hide_passwords for a text of several lines, everything else as it was (line ends included).
#[allow(dead_code)] // (ls-control doesn't use it)
pub fn hide_lines(text: &str) -> String {
    by_line(text, hide_passwords)
}

/// A program's source (a plugin an AI agent reads and may save back): only what's plainly a
/// password goes, a setting given a value (`sv_password abc`, at the start of a line or a text in
/// quotes, or after + - ; set seta amx_cvar rcon), a quoted name with its quoted value, or an `rcon`
/// line. Code and comments stay as they are.
#[allow(dead_code)]
pub fn hide_in_text(text: &str) -> String {
    by_line(text, |l| if gives_secret(l) { hide_passwords(l) } else { l.to_string() })
}

#[allow(dead_code)]
fn by_line(text: &str, hide: impl Fn(&str) -> String) -> String {
    let mut out = String::with_capacity(text.len());
    for line in text.split_inclusive('\n') {
        let body = line.trim_end_matches(['\r', '\n']);
        out.push_str(&hide(body));
        out.push_str(&line[body.len()..]);
    }
    out
}

/// Whether a line of source gives a password or key a value.
#[allow(dead_code)]
fn gives_secret(line: &str) -> bool {
    let low = line.to_ascii_lowercase();
    if low.find("rcon ").is_some_and(|i| low[i + 5..].trim_start().starts_with(|c: char| c.is_ascii_digit())) {
        return true;
    }
    // "name" ... "value", side by side
    if line.split('"').collect::<Vec<_>>().windows(3).any(|w| super::rules::secret_name(w[0]) && w[1].trim().chars().all(|c| ",:=".contains(c)) && !w[2].is_empty()) {
        return true;
    }
    let word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let mut i = 0;
    while let Some(start) = line[i..].find(word).map(|s| i + s) {
        let end = start + line[start..].find(|c: char| !word(c)).unwrap_or(line.len() - start);
        i = end;
        if !super::rules::secret_name(&line[start..end]) {
            continue;
        }
        let before = &line[..start];
        let mut after = &line[end..];
        if before.ends_with('"') {
            after = after.strip_prefix('"').unwrap_or(after);
        }
        // a value after it: not an operator (code), nor the next word of a sentence
        let value = after.trim_start();
        let first = value.split(|c: char| !word(c)).next().unwrap_or("");
        let prose = ["is", "was", "are", "to", "for", "in", "on", "of", "not", "and", "or", "the", "must", "can", "has", "needs"].contains(&first.to_ascii_lowercase().as_str());
        if !after.starts_with([' ', '\t']) || value.is_empty() || prose || value.starts_with(['=', ',', ';', ')', '(', '[', ']', '{', '}', '+', '*', '/', '<', '>', '|', '&', '?', ':', '%', '\\']) || value.starts_with("- ") {
            continue;
        }
        let told = before.trim_end();
        let last = low[..told.len()].rsplit(|c: char| !word(c)).next().unwrap_or("");
        if told.is_empty() || told == "\"" || before.ends_with(['+', '-', '"']) || told.ends_with(';') || ["set", "seta", "amx_cvar", "rcon"].contains(&last) {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_account_any_universe() {
        assert!(same_steamid("STEAM_0:1:200", "STEAM_1:1:200") && same_steamid("steam_0:0:5", "STEAM_0:0:5"));
        assert!(!same_steamid("STEAM_0:1:200", "STEAM_0:0:200") && !same_steamid("STEAM_0:1:200", "STEAM_0:1:2000"));
    }

    #[test]
    fn userids_to_steamids() {
        let st = "# userid name uniqueid connected ping loss state rate adr\n#  1 \"Pat \"the\" one\" 3 STEAM_0:1:42 0 05:00 30 0 1.2.3.4:27005\n#  2 \"Bot\" 4 BOT 0 05:00 0 0\n";
        assert_eq!(steamid_for_uid(st, 3).as_deref(), Some("STEAM_0:1:42"));
        assert_eq!(steamid_for_uid(st, 4).as_deref(), Some("BOT"));
        assert_eq!(steamid_for_uid(st, 5), None);
    }

    #[test]
    fn setting_lists_hide_keys() {
        for (line, secret) in [("rcon_password                :       Abc123secret, sv", "Abc123secret"), ("sv_password     : hunter2, sv", "hunter2"), ("gm_webhook_url  : https://x", "https://x")] {
            let out = hide_passwords(line);
            assert!(!out.contains(secret) && out.ends_with(": ••••") && out.starts_with(line.split(' ').next().unwrap()), "{out}");
        }
        assert_eq!(hide_passwords(r#""rcon_password" is "Abc123secret""#), r#""rcon_password" is "••••""#);
        assert_eq!(hide_passwords("mp_roundtime    :      2.5, sv"), "mp_roundtime    :      2.5, sv");
        assert_eq!(hide_passwords(r#""mp_timelimit" is "20""#), r#""mp_timelimit" is "20""#);
    }

    #[test]
    fn values_after_a_secrets_name_are_hidden() {
        for line in [
            "sv_password hunter2",
            "sv_password \"hunter2\"",
            "\"sv_password\" \"hunter2\"",
            "\"SV_PASSWORD\" hunter2",
            "sv_password = hunter2",
            "sv_password is hunter2",
            "Cvar \"sv_password\" changed to \"hunter2\"",
            "[AMXX] ADMIN set cvar sv_password to \"hunter2\"",
            "[AMXX] Cvar \"rcon_password\" is \"hunter2\"",
            "sv_password \"hunter2",
            "sv_password \"hunter2 and more\" ok",
            "sv_password my hunter2",
            "sv_password is",
            "{\"password\":\"hunter2\"}",
            "password hunter2",
            "password: hunter2",
            "the password is \"hunter2\"",
            "L 12/07/2026 - 10:00:00: [admincmd.amxx] Cmd: \"Bob<1><STEAM_0:1:5><>\" set cvar (name \"sv_password\") (value \"hunter2\")",
            "[AMXX] Cmd: \"Bob<1><STEAM_0:1:5><>\" set cvar (name \"sv_password\") (value \"hunter2",
            "adminpassword hunter2",
            "amx_sql_pass hunter2",
            "rcon 123 hunter2 status",
            "rcon 123 \"hunter2\" sv_password hunter2",
            "rcon 123 \"hunter2\" status; rcon 4 \"hunter2\" status",
            "L 1: Rcon: \"rcon 123 \"hunter2\" amx_cvar sv_password hunter2\" from \"1.2.3.4:5\"",
            "sv_password \"hunter2\" then rcon_password \"hunter2\"",
            "İİ sv_password hunter2",
        ] {
            let out = hide_passwords(line);
            assert!(!out.contains("hunter2"), "{line} -> {out}");
            assert!(out == line || out.contains("••••"), "{line} -> {out}");
            assert_eq!(hide_passwords(&out), out, "the same again");
        }
        // who people are, where they play and what they say stay
        for line in [
            "#  2 \"secret_key\" 3 STEAM_0:1:5 0 05:00 30 0 1.2.3.4:27005", "# 1 \"sv_password x\" 4 STEAM_0:1:6 0", "SecretAgent : gg", "\"SecretAgent<3><STEAM_0:1:5><CT>\" say \"hi\"", "\"my_token<3><STEAM_0:1:5><CT>\" say \"hi\"",
            "Map: zm_secret_lab (12 players)", "\"Bob<1><STEAM_0:1:5><CT>\" say \"the password is on our Discord\"", "\"Bob<1><STEAM_0:1:5><CT>\" say \"what's the sv_password\"", "Join password needed: see our Discord", "The secret token: ask Bob", "L 1: Started map \"de_secret\" (CRC 1)",
        ] {
            assert_eq!(hide_passwords(line), line);
        }
        let line = hide_passwords("[AMXX] Cmd: \"Bob<1><STEAM_0:1:5><>\" set cvar (name \"sv_password\") (value \"hunter2\")");
        assert!(line.contains("STEAM_0:1:5") && line.contains("sv_password"), "{line}");
        for line in ["Wrong password, try again.", "Bad rcon_password.", "[ 3] GM FastDL 1.0 gm_fastdl.amxx running", "{\"hasPassword\":true,\"n\":1}", "mp_timelimit 20", "Rcon from 127.0.0.1:27005:", "", "\"", "İ rcon ", "sv_password"] {
            assert_eq!(hide_passwords(line), line);
        }
    }

    #[test]
    fn steamids() {
        assert!(valid_steamid("STEAM_0:1:12345") && valid_steamid("STEAM_5:0:0"));
        for bad in ["", "bob", "STEAM_0:1:1; rcon_password x", "STEAM_6:0:1", "STEAM_0:2:1", "STEAM_0:1:01", "STEAM_0:1:", "steam_0:1:1", "STEAM_0:1:99999999999"] {
            assert!(!valid_steamid(bad), "{bad}");
        }
    }

    #[test]
    fn words_and_reasons() {
        assert!(safe_arg("de_dust2") && !safe_arg("a;b") && !safe_arg("") && !safe_arg(&"a".repeat(65)));
        assert_eq!(kick_line(5, "spam; quit"), "kick #5 \"spam quit\"");
        assert_eq!(kick_line(5, ""), "kick #5");
        assert_eq!(announce_text(&["hi\";".into(), "all".into()]), "hi all");
    }

    /// What must go and what must stay, side by side: in anything an agent or a helper reads, and
    /// (the third column) in a plugin's source.
    #[test]
    fn what_is_hidden_and_what_is_not() {
        const X: &str = "Xq7hunter2";
        // (the line, hidden in a plugin's source too)
        let hidden: &[(&str, bool)] = &[
            ("sv_password Xq7hunter2", true),
            ("  sv_password \"Xq7hunter2\"", true),
            ("\"sv_password\" \"Xq7hunter2\"", true),
            ("\"SV_PASSWORD\" Xq7hunter2", true),
            ("sv_password Xq7hunter2;", true),
            ("sv_password Xq7hunter2,", true),
            ("sv_password Xq7hunter2)", true),
            ("sv_password \"Xq7hunter2\");", true),
            ("sv_password (Xq7hunter2)", false),
            ("+sv_password Xq7hunter2", true),
            ("-sv_password Xq7hunter2", true),
            ("hlds -game cstrike +rcon_password Xq7hunter2 +map de_dust2", true),
            ("set sv_password Xq7hunter2;", true),
            ("seta rcon_password \"Xq7hunter2\",", true),
            ("SET SV_PASSWORD Xq7hunter2", true),
            ("amx_cvar sv_password Xq7hunter2)", true),
            ("amx_cvar \"rcon_password\" \"Xq7hunter2\"", true),
            ("rcon sv_password Xq7hunter2", true),
            ("rcon 12 \"Xq7hunter2\" status", true),
            ("rcon 12 Xq7hunter2 status", true),
            ("mp_timelimit 5; sv_password Xq7hunter2; say hi", true),
            ("\tserver_cmd(\"sv_password Xq7hunter2\")", true),
            ("\tset_cvar_string(\"sv_password\", \"Xq7hunter2\")", true),
            ("\tregister_cvar(\"bb_sql_pass\", \"Xq7hunter2\")", true),
            ("amx_sql_pass \"Xq7hunter2\"", true),
            ("gm_discord_webhook https://discord.com/api/webhooks/1/Xq7hunter2", true),
            ("my_api_key Xq7hunter2", true),
            ("sv_password = Xq7hunter2", false),
            ("sv_password is Xq7hunter2", false),
            ("\"sv_password\" is \"Xq7hunter2\"", false),
            ("sv_password                  : Xq7hunter2, sv", false),
            ("Cvar \"sv_password\" changed to \"Xq7hunter2\"", false),
            ("[AMXX] Cmd: \"Bob<1><STEAM_0:1:5><>\" set cvar (name \"sv_password\") (value \"Xq7hunter2\")", false),
            ("{\"password\":\"Xq7hunter2\"}", false),
            ("password: Xq7hunter2", false),
            ("password Xq7hunter2", false),
            ("the password is \"Xq7hunter2\"", false),
        ];
        for (line, source) in hidden {
            for eol in ["", "\n", "\r\n"] {
                let out = hide_lines(&format!("{line}{eol}"));
                assert!(!out.contains(X) && out.contains(HIDDEN) && out.ends_with(eol), "{line} -> {out}");
            }
            if *source {
                let out = hide_in_text(&format!("before\r\n{line}\r\nafter\n"));
                assert!(!out.contains(X) && out.starts_with("before\r\n") && out.ends_with("\r\nafter\n"), "in source: {line} -> {out}");
            }
        }
        // the rest of a line stays
        assert_eq!(hide_lines("hlds +rcon_password Xq7hunter2 +map de_dust2"), format!("hlds +rcon_password {HIDDEN} +map de_dust2"));
        let left = [
            "",
            "mp_timelimit 30;",
            "sv_password",
            "sv_gravity 800",
            "hostname \"The Secret Server\"",
            "#  2 \"secret_key\" 3 STEAM_0:1:5 0 05:00 30 0 1.2.3.4:27005",
            "# 1 \"sv_password x\" 4 STEAM_0:1:6 0",
            "\"SecretAgent<3><STEAM_0:1:5><CT>\" killed \"my_token<4><STEAM_0:1:6><TERRORIST>\" with \"ak47\"",
            "SecretAgent : gg",
            "SecretAgent",
            "Password Pete",
            "STEAM_0:1:12345",
            "zm_secret_lab",
            "de_secret",
            "Map: zm_secret_lab (12 players)",
            "L 12/07/2026 - 10:00:00: Started map \"de_secret\" (CRC 1)",
            "The password is on our Discord!",
            "Ask an admin for the password",
            "Win 50 tokens tonight",
            "Join password needed: see our Discord",
            "The secret token: ask Bob",
            "\"Bob<1><STEAM_0:1:5><CT>\" say \"the password is on our Discord\"",
            "\"Bob<1><STEAM_0:1:5><CT>\" say \"what's the sv_password\"",
            "Wrong password, try again.",
            "Bad rcon_password.",
            "[ 3] GM FastDL 1.0 gm_fastdl.amxx running",
            "{\"hasPassword\":true,\"n\":1}",
            "Rcon from 127.0.0.1:27005:",
            "mysql_amxx_i386.so",
            "Zoë Жук 猫: hi",
        ];
        for line in left {
            assert_eq!(hide_lines(line), line);
            assert_eq!(hide_in_text(line), line);
            assert_eq!(hide_lines(&format!("{line}\r\n\r\n{line}\n")), format!("{line}\r\n\r\n{line}\n"));
        }
        // code and comments, which only a plugin's source has
        for line in [
            "new g_password[32], my_token;",
            "\tg_secret_key = 5;",
            "if (my_token == 5 && my_api_key > 2)",
            "\tget_cvar_string(\"sv_password\", g_password, charsmax(g_password))",
            "\tformat(cmd, 63, \"sv_password %s\", pass)",
            "\tclient_print(id, print_chat, \"sv_password is set\")",
            "// the sv_password setting is read here",
            "public check_password(id, const pass[])",
            "\tregister_cvar(\"bb_sql_pass\", \"\")",
            "return my_token;",
        ] {
            assert_eq!(hide_in_text(line), line);
        }
        assert!(hidden.len() >= 30 && left.len() >= 30);
    }

    #[test]
    fn plugin_source_is_left_as_it_is() {
        let source = "#include <amxmodx>\r\nnew g_password[32], my_token;\r\n\tg_secret_key = 5;\n  my_token = read_key(id);\npublic check_password(id, const pass[])\n{\n\tget_cvar_string(\"sv_password\", g_password, charsmax(g_password))\n\tclient_print(id, print_chat, \"Wrong password: try again\")\n\tregister_cvar(\"bb_sql_pass\", \"\")\n\tif (equal(arg, \"sv_password\"))\n\t\treturn // rcon is off\n}\n\n";
        assert_eq!(hide_in_text(source), source, "every line and line end");
        for t in ["", "\n", "\r\n\r\n", "no end", "The password is on our Discord\nzm_secret_lab\n"] {
            assert_eq!(hide_in_text(t), t);
        }
        // a real one still goes, and the rest of the text with it doesn't
        let cfg = "hostname \"Friday\"\r\nsv_password \"hunter2\"\r\nrcon_password hunter2\r\namx_sql_pass \"hunter2\"\r\nmp_timelimit 30\r\nset_cvar(\"sv_password\", \"hunter2\")\r\nrcon 12 \"hunter2\" status\r\n";
        let out = hide_in_text(cfg);
        assert!(!out.contains("hunter2") && out.contains("hostname \"Friday\"\r\n") && out.contains("mp_timelimit 30\r\n") && out.matches("\r\n").count() == 7, "{out}");
    }
}
