//! The words of a question for the person (catalog::ask): what they approve must be exactly
//! what then happens. Names are shown without characters that hide or reorder text, anything
//! cut says so, lists name each thing once and say how many aren't named, and values that
//! decide who or what (a SteamID, a folder) are refused when they can't be shown in full.

use serde_json::Value;
use std::path::Path;

/// The longest question (a longer one can't be read in a dialog, so it isn't asked).
pub const MAX: usize = 2400;
/// The longest folder a question shows.
const MAX_PATH: usize = 300;
/// Things a list names before "and N more".
pub const LISTED: usize = 20;

/// A character that doesn't show, or changes how the text around it shows: controls, zero-width
/// and other format characters, text direction, fillers that look like nothing, variation
/// selectors and tags.
pub fn hidden(c: char) -> bool {
    c.is_control()
        || matches!(c as u32,
            0xAD | 0x34F | 0x61C | 0x115F..=0x1160 | 0x17B4..=0x17B5 | 0x180B..=0x180F | 0x200B..=0x200F | 0x2028..=0x202E | 0x2060..=0x206F
            | 0x2800 | 0x3164 | 0xFE00..=0xFE0F | 0xFEFF | 0xFFA0 | 0xFFF0..=0xFFFB | 0x110BD | 0x13430..=0x1345F | 0x1BCA0..=0x1BCA3
            | 0x1D173..=0x1D17A | 0xE0000..=0xE0FFF)
}

/// A name as a question shows it, at most `max` characters: no hidden characters or quotes,
/// runs of spaces (of any kind) as one, and "… (N characters in all)" when it's cut.
pub fn shown(name: &str, max: usize) -> String {
    let plain: String = name.chars().filter(|c| *c == '\n' || *c == '\t' || !hidden(*c)).filter(|c| *c != '"').collect();
    let plain = plain.split_whitespace().collect::<Vec<_>>().join(" ");
    let n = plain.chars().count();
    if n <= max {
        return plain;
    }
    format!("{}… ({n} characters in all)", plain.chars().take(max).collect::<String>().trim_end())
}

/// `shown`, in quotes.
pub fn quoted(name: &str) -> String {
    format!("\"{}\"", shown(name, 60))
}

/// What sending or taking off weapons or classes does to each server's mode lists, from the app's own
/// look at them (GET /api/tools/<kind>/servers): the modes by name. `kind`: "weapons" or "classes".
pub fn mode_changes(seen: &serde_json::Value, kind: &str, servers: &[&str], add: &[&str], remove: &[&str], modes: bool) -> Vec<String> {
    let mut out = vec![];
    let mut found = vec![];
    for sv in seen["servers"].as_array().into_iter().flatten() {
        let Some(id) = sv["id"].as_str().filter(|id| servers.contains(id)) else { continue };
        found.push(id);
        // (what was sent before and isn't on this computer any more goes with any send)
        let gone = sv[kind].as_array().into_iter().flatten().filter(|x| x["state"] == "gone").filter_map(|x| x["name"].as_str());
        let off: Vec<String> = remove.iter().copied().chain(gone).map(str::to_ascii_lowercase).collect();
        let on: Vec<String> = add.iter().map(|n| n.to_ascii_lowercase()).filter(|n| !off.contains(n)).collect();
        let in_modes = |key: &str, names: &[String]| -> Vec<&str> {
            let hit = |m: &&Value| m[key].as_array().into_iter().flatten().filter_map(Value::as_str).any(|n| names.iter().any(|x| x == n));
            sv["modes"].as_array().into_iter().flatten().filter(hit).filter_map(|m| m["name"].as_str()).collect()
        };
        let place = quoted(sv["name"].as_str().unwrap_or(id));
        let on = if modes { in_modes("on", &on) } else { vec![] };
        if !on.is_empty() {
            out.push(format!("turned on in {} on {place}", listed(on)));
        }
        let off = in_modes("has", &off);
        if !off.is_empty() {
            out.push(format!("taken out of {} on {place}", listed(off)));
        }
    }
    if modes && !add.is_empty() && servers.iter().any(|s| !found.contains(s)) {
        out.push("turned on in the same modes there as on this computer".into());
    }
    out
}

/// Each once, the first LISTED quoted, then how many more there are.
pub fn listed<'a>(items: impl IntoIterator<Item = &'a str>) -> String {
    let (names, more) = once(items);
    with_more(names.iter().map(|n| quoted(n)).collect(), more)
}

/// Each once: the first LISTED, and how many more.
pub fn once<'a>(items: impl IntoIterator<Item = &'a str>) -> (Vec<String>, usize) {
    let mut out: Vec<String> = vec![];
    for i in items {
        if !out.iter().any(|o| o == i) {
            out.push(i.to_string());
        }
    }
    let more = out.len().saturating_sub(LISTED);
    out.truncate(LISTED);
    (out, more)
}

pub fn with_more(mut names: Vec<String>, more: usize) -> String {
    if more > 0 {
        names.push(format!("and {more} more"));
    }
    names.join(", ")
}

/// The strings of a list in a request.
pub fn strings(v: Option<&Value>) -> Vec<&str> {
    v.and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).collect()
}

/// The whole question, ready to ask: a hidden character left in it shows as one. Err when it's
/// too long to read.
pub fn question(text: &str) -> Result<String, String> {
    if text.chars().count() > MAX {
        return Err("That's too much to ask the person about in one question: do less at once.".into());
    }
    Ok(text.chars().map(|c| if hidden(c) { '\u{FFFD}' } else { c }).collect())
}

/// A path on another computer, or a device: looking at one makes this computer contact that
/// address (and, on Windows, sign in to it), so it's refused before anything touches it. Two
/// leading slashes or backslashes in any mix (`\\server\x`, `//server/x`, `\\?\UNC\`, `\\.\`), or
/// anything but a plain drive on Windows; the folders that mount other computers elsewhere.
pub fn network_or_device(path: &str) -> bool {
    use std::path::{Component, Prefix};
    let slash = |c: char| c == '/' || c == '\\';
    let start: Vec<char> = path.chars().take(2).collect();
    let low = path.to_ascii_lowercase();
    start.len() == 2 && start.iter().all(|c| slash(*c))
        || low.starts_with("\\??")
        || Path::new(path).components().any(|c| matches!(c, Component::Prefix(p) if !matches!(p.kind(), Prefix::Disk(_))))
        || low.starts_with('/') && low.split('/').find(|p| !p.is_empty() && *p != ".").is_some_and(|p| ["net", "dev", "proc", "network"].contains(&p))
}

/// A folder to add, exactly as it's asked about and then used: absolute, shown in full, nothing
/// hidden in it, and not read differently by the route (sys::clean_path trims what's typed).
pub fn folder(dir: &str) -> Result<String, String> {
    let bad = |why: &str| Err(format!("That folder can't be used here: {why}."));
    if network_or_device(dir) {
        return bad("only one on this computer's own drives can be");
    }
    if dir.is_empty() || !Path::new(dir).is_absolute() || Path::new(dir).components().any(|c| c == std::path::Component::ParentDir) {
        return bad("give its full path, with no ..");
    }
    if dir.chars().count() > MAX_PATH {
        return bad("its path is too long to show the person");
    }
    if dir.chars().any(|c| hidden(c) || c == '"' || (c.is_whitespace() && c != ' ')) || dir.contains("  ") || crate::sys::clean_path(dir) != dir {
        return bad("its path has characters that can't be shown plainly");
    }
    Ok(dir.to_string())
}

/// A folder as it really is on disk (links followed), for `folder` and the route: what was typed
/// is checked before anything looks at it, and where it leads is checked again.
pub fn resolve_folder(dir: &str) -> Result<String, String> {
    if network_or_device(dir) {
        return folder(dir);
    }
    let typed = folder(&crate::sys::clean_path(dir))?;
    let p = crate::sys::canonical(Path::new(&typed)).map_err(|_| "That folder isn't there.".to_string())?;
    if !p.is_dir() {
        return Err("That folder isn't there.".into());
    }
    folder(p.to_str().ok_or("That folder's name can't be read.")?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_show_what_they_are() {
        assert_eq!(quoted("  Bob  "), "\"Bob\"");
        assert_eq!(quoted("a\u{202e}b\u{200b}c\u{feff}\u{e0041}\"d\ne\u{a0}\u{3000}f"), "\"abcd e f\"");
        assert_eq!(quoted(&" ".repeat(80)), "\"\"");
        // spaces can't push the end out of sight, and a cut says so
        assert_eq!(quoted(&format!("Bob{}Owner", " ".repeat(100))), "\"Bob Owner\"");
        let q = quoted(&"x".repeat(61));
        assert!(q.contains("… (61 characters in all)"), "{q}");
        assert_eq!(quoted(&"x".repeat(60)), format!("\"{}\"", "x".repeat(60)));
        for c in ['\u{ad}', '\u{200d}', '\u{2066}', '\u{3164}', '\u{fe0f}', '\u{7f}', '\u{85}'] {
            assert!(hidden(c), "{:x}", c as u32);
        }
        assert!(!"Zoë Жук 猫 -_.".chars().any(hidden));
    }

    #[test]
    fn lists_name_each_once_and_count_the_rest() {
        assert_eq!(listed(["a", "b", "a"]), "\"a\", \"b\"");
        let same = vec!["a"; 50];
        assert_eq!(listed(same.into_iter().chain(["z"])), "\"a\", \"z\"", "copies can't hide one");
        let many: Vec<String> = (0..25).map(|i| format!("s{i}")).collect();
        let l = listed(many.iter().map(String::as_str));
        assert!(l.contains("\"s19\"") && !l.contains("\"s20\"") && l.ends_with("and 5 more"), "{l}");
    }

    #[test]
    fn questions_and_folders() {
        assert_eq!(question("a\u{202e}b").unwrap(), "a\u{fffd}b");
        assert!(question(&"x".repeat(MAX + 1)).is_err());
        let root = if cfg!(windows) { "C:\\" } else { "/" };
        assert!(folder(&format!("{root}hlds")).is_ok());
        for bad in ["", "hlds", "../x", &format!("{root}{}", "x".repeat(400)), &format!("{root}a\u{202e}b"), &format!("{root}x "), &format!("{root}x/"), &format!("{root}a   b"), &format!("{root}a\"b")] {
            assert!(folder(bad).is_err(), "{bad:?}");
        }
        assert!(resolve_folder("/no/such/folder/here").is_err());
        // another computer's, or a device: refused as typed, without looking
        for bad in [
            r"\\192.0.2.1\share", "//192.0.2.1/share", r"\/192.0.2.1/share", r"/\192.0.2.1\share", r"\\?\UNC\192.0.2.1\share", r"\\?\C:\x", r"\\.\pipe\x", r"\??\UNC\x",
            "\"\\\\192.0.2.1\\share\"", " //192.0.2.1/share ", "/net/192.0.2.1/x", "/NET/x", "/./net/x", "/dev/null", "///x",
        ] {
            let at = std::time::Instant::now();
            assert!(resolve_folder(bad).is_err() && folder(bad).is_err(), "{bad}");
            assert!(at.elapsed() < std::time::Duration::from_millis(500), "{bad} was looked for");
        }
        assert!(network_or_device(r"\\x") && network_or_device("/\\x") && !network_or_device("/networks/x") && !network_or_device("/home/net") && !network_or_device(r"C:\hlds"));
        assert!(folder(&format!("{root}a/../net/x")).is_err());
        let d = std::env::temp_dir();
        assert_eq!(resolve_folder(&format!(" {}/ ", d.display())).unwrap(), crate::sys::canonical(&d).unwrap().to_str().unwrap());
    }

    #[test]
    fn a_send_names_the_modes_it_changes() {
        let seen = serde_json::json!({"servers": [
            {"id": "a", "name": "Mine", "classes": [{"name": "scout", "state": "missing"}, {"name": "old", "state": "gone"}], "modes": [{"id": "classic", "name": "Classic", "on": ["scout"], "has": ["tank"]}, {"id": "zp", "name": "Zombie Plague", "on": ["scout"], "has": ["old"]}]},
            {"id": "b", "name": "Other", "classes": [], "modes": [{"id": "classic", "name": "Classic", "on": ["scout"], "has": []}]}
        ]});
        assert_eq!(mode_changes(&seen, "classes", &["a"], &["Scout"], &["tank"], true), ["turned on in \"Classic\", \"Zombie Plague\" on \"Mine\"", "taken out of \"Classic\", \"Zombie Plague\" on \"Mine\""]);
        assert_eq!(mode_changes(&seen, "classes", &["b"], &["scout"], &[], false), Vec::<String>::new());
        assert_eq!(mode_changes(&Value::Null, "classes", &["b"], &["scout"], &[], true).len(), 1, "which ones couldn't be read: said so");
    }
}
