//! What a share card may show: game data the player sees, and nothing that identifies or
//! opens up their accounts or servers. Every string that goes on a card passes here first,
//! whichever page made the card (and whatever an agent sent).
//!
//! - Fields with a private meaning (an IP, a Steam ID, an email, a password, a webhook, a token,
//!   an account) are dropped by name, at any depth.
//! - In the text that's left: email addresses, IP addresses (v4 and v6, with ports), Steam IDs
//!   (STEAM_0:1:2, [U:1:2], 7656119…, VALVE_), `sv_password`/`rcon_password`/`password=` values,
//!   `connect <address>`, `host.name:port`, Discord webhook links (any form), Steam profile
//!   links, key-like link query values (`?token=`, `&api_key=`) and the user name in home folder
//!   paths (/Users/<name>, /home/<name>, C:\Users\<name>) become "[hidden]".
//! - The words the app knows are private here (the Steam account's sign-in names, the servers'
//!   join, console and HLTV passwords, the Discord webhooks, the computer's user name) become
//!   "[hidden]" wherever they appear.
//! - The player's own in-game name stays only if they chose to show it; otherwise it reads "Me".

use regex::Regex;
use serde_json::Value;
use std::sync::OnceLock;

pub const HIDDEN: &str = "[hidden]";
pub const ME: &str = "Me";

/// Field names whose values never go on a card.
const PRIVATE_KEYS: &[&str] = &[
    "ip", "ips", "address", "addr", "host", "hostname", "email", "mail", "password", "passwd", "pass", "sv_password", "rcon", "rcon_password", "steamid", "steam_id", "steamid64",
    "steam", "account", "account_name", "accountname", "login", "webhook", "hook", "token", "secret", "key", "api_key", "apikey", "auth", "cookie", "session", "connect", "port",
];

/// What the filter knows about this computer.
#[derive(Default, Clone, Debug)]
pub struct Private {
    /// account names and passwords: always hidden
    pub words: Vec<String>,
    /// the player's names, in-game and Steam (hidden unless `show_name`)
    pub names: Vec<String>,
    pub show_name: bool,
}

struct Patterns(Vec<(Regex, &'static str)>);

fn patterns() -> &'static Patterns {
    static P: OnceLock<Patterns> = OnceLock::new();
    P.get_or_init(|| {
        let r = |s: &str| Regex::new(s).expect("privacy pattern");
        Patterns(vec![
            // a webhook link first (it holds digits an IP or ID rule would half-take): with or
            // without https://, any subdomain (ptb., canary.), an API version or none
            (r(r"(?i)(?:https?://)?(?:[a-z0-9-]+\.)*discord(?:app)?\.com/api(?:/v\d+)?/webhooks/[^\s]*"), HIDDEN),
            // a Steam profile link (custom name or the 7656119... number)
            (r(r"(?i)(?:https?://)?(?:[a-z0-9-]+\.)*steamcommunity\.com/(?:id|profiles)/[^\s/?#]+"), HIDDEN),
            // a link's query value whose name says it's a key: ?token=, &api_key=, &sig=, ...
            (r(r"(?i)([?&][a-z0-9_.-]*(?:token|key|secret|auth|sig|password)[a-z0-9_.-]*=)[^&\s#]+"), "${1}[hidden]"),
            // a home folder names the computer's user: /Users/<name>, /home/<name>, C:\Users\<name>
            (r(r"(?i)((?:\b[a-z]:)?[\\/](?:users|home)[\\/])[^\s\\/\x22'<>|:*?]+"), "${1}[hidden]"),
            (r(r"(?i)[a-z0-9._%+-]+@[a-z0-9.-]+\.[a-z]{2,}"), HIDDEN),
            (r(r"(?i)\b(?:STEAM|VALVE)_[0-5]:[01]:\d+\b"), HIDDEN),
            (r(r"(?i)\[U:1:\d+\]"), HIDDEN),
            (r(r"\b7656119\d{10}\b"), HIDDEN),
            (r(r"(?i)\b((?:sv_|rcon_)password)\s*[=:]?\s*(?:\x22[^\x22]*\x22|[^\s]+)"), "$1 [hidden]"),
            (r(r"(?i)\b(password|passwd|pw)\s*[=:]\s*(?:\x22[^\x22]*\x22|[^\s]+)"), "$1: [hidden]"),
            (r(r"(?i)\b(connect)\s+[^\s;]+"), "$1 [hidden]"),
            // a server's name with its port: "join cs.example.org:27015" (a letter top-level part,
            // so a score 16:14, a time 12:30 or a map de_dust2 stays)
            (r(r"(?i)\b(?:[a-z0-9](?:[a-z0-9-]*[a-z0-9])?\.)+[a-z]{2,}:\d{2,5}\b"), HIDDEN),
            (r(r"\b(?:25[0-5]|2[0-4]\d|1?\d?\d)(?:\.(?:25[0-5]|2[0-4]\d|1?\d?\d)){3}(?::\d{1,5})?\b"), HIDDEN),
            // IPv6: "::" in it, or five or more groups (a time like 12:30:45 has three)
            (r(r"(?i)\b(?:[0-9a-f]{1,4}:){1,7}:(?:[0-9a-f]{1,4}(?::[0-9a-f]{1,4})*)?|\b(?:[0-9a-f]{1,4}:){4,7}[0-9a-f]{1,4}\b"), HIDDEN),
        ])
    })
}

/// One string, cleaned. Returns how many things were hidden too.
pub fn clean_text(s: &str, p: &Private) -> (String, usize) {
    let mut out: String = s.chars().filter(|c| !c.is_control() || *c == '\n').collect();
    let mut hidden = 0;
    let mut words: Vec<&str> = p.words.iter().map(|w| w.trim()).filter(|w| w.chars().count() >= 3).collect();
    words.sort_by_key(|w| std::cmp::Reverse(w.chars().count()));
    for w in words {
        let (o, n) = replace_ci(&out, w, HIDDEN);
        out = o;
        hidden += n;
    }
    for (re, with) in &patterns().0 {
        let n = re.find_iter(&out).filter(|m| !m.as_str().contains(HIDDEN)).count();
        if n > 0 {
            hidden += n;
            out = re.replace_all(&out, *with).into_owned();
        }
    }
    if !p.show_name {
        // (the longest first: "SteamViper" before "Viper")
        let mut names: Vec<&str> = p.names.iter().map(|n| n.trim()).filter(|n| n.chars().count() >= 2 && !n.eq_ignore_ascii_case(ME)).collect();
        names.sort_by_key(|n| std::cmp::Reverse(n.chars().count()));
        for name in names {
            let (o, n) = replace_ci(&out, name, ME);
            out = o;
            hidden += n;
        }
    }
    (out, hidden)
}

/// Every string in `v` cleaned, private fields dropped; how many things were hidden.
pub fn clean(v: &mut Value, p: &Private) -> usize {
    // a number can be a Steam ID (7656119...), an account number, an IP packed into a number or a
    // password of digits: checked as text, and long ones (nine digits and more: no score, kill
    // count or price is) hidden outright
    if let Value::Number(x) = v {
        let t = x.to_string();
        let digits = t.chars().take_while(|c| c.is_ascii_digit() || *c == '-').filter(char::is_ascii_digit).count();
        let (o, mut n) = clean_text(&t, p);
        let o = if digits >= 9 && n == 0 {
            n = 1;
            HIDDEN.to_string()
        } else {
            o
        };
        if n > 0 {
            *v = Value::String(o);
        }
        return n;
    }
    match v {
        Value::String(s) => {
            let (o, n) = clean_text(s, p);
            *s = o;
            n
        }
        Value::Array(a) => a.iter_mut().map(|x| clean(x, p)).sum(),
        Value::Object(m) => {
            let before = m.len();
            m.retain(|k, _| !is_private_key(k));
            let mut n = before - m.len();
            for x in m.values_mut() {
                n += clean(x, p);
            }
            n
        }
        _ => 0,
    }
}

pub fn is_private_key(k: &str) -> bool {
    let k = snake(k);
    // (and run together: hostName, host_name and hostname are one name)
    let joined = k.replace('_', "");
    PRIVATE_KEYS.contains(&k.as_str())
        || PRIVATE_KEYS.contains(&joined.as_str())
        || ["password", "passwd", "token", "secret", "webhook", "steamid"].iter().any(|w| joined.contains(w))
        || k.ends_with("_ip")
        || k.ends_with("_ips")
}

/// A field name in snake_case: serverIp -> server_ip, APIKey -> api_key, rcon-password ->
/// rcon_password.
fn snake(k: &str) -> String {
    let c: Vec<char> = k.chars().collect();
    let mut out = String::with_capacity(k.len() + 4);
    for (i, &ch) in c.iter().enumerate() {
        if ch == '-' || ch == ' ' || ch == '.' {
            out.push('_');
            continue;
        }
        if ch.is_uppercase() && i > 0 {
            let prev = c[i - 1];
            let next_lower = c.get(i + 1).is_some_and(|n| n.is_lowercase());
            if prev.is_lowercase() || prev.is_ascii_digit() || (prev.is_uppercase() && next_lower) {
                out.push('_');
            }
        }
        out.extend(ch.to_lowercase());
    }
    out
}

/// `from` replaced in `s` ignoring case (letters compared one by one, so any script works).
fn replace_ci(s: &str, from: &str, to: &str) -> (String, usize) {
    let low: Vec<char> = from.chars().flat_map(char::to_lowercase).collect();
    if low.is_empty() {
        return (s.to_string(), 0);
    }
    let chars: Vec<char> = s.chars().collect();
    let lowered: Vec<(char, usize)> = chars.iter().enumerate().flat_map(|(i, c)| c.to_lowercase().map(move |l| (l, i))).collect();
    let (mut out, mut n, mut i, mut last_src) = (String::new(), 0, 0, 0usize);
    while i + low.len() <= lowered.len() {
        if lowered[i..i + low.len()].iter().map(|x| x.0).eq(low.iter().copied()) {
            let start = lowered[i].1;
            let end = lowered[i + low.len() - 1].1 + 1;
            if start >= last_src {
                out.extend(&chars[last_src..start]);
                out.push_str(to);
                last_src = end;
                n += 1;
            }
            i += low.len();
        } else {
            i += 1;
        }
    }
    out.extend(&chars[last_src.min(chars.len())..]);
    (out, n)
}
