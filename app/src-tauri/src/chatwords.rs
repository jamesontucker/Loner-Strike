//! The host's own words for chat commands ("/guns" for "/weapons"), per game or server.
//!
//! <data>/chatwords.ini, one command a line: `weapons = guns, buy`. gm_extras.amxx turns a
//! line starting with one of the words (after / or !) into the command before any plugin sees
//! it, and reads the file again when it changes, so a save works at once. The command's own
//! word always keeps working. No file: no words.
//!
//! Commands that are taken: plugins/configs/gamemodes/chatcmds.ini, which the plugin reads
//! too. Ones that are always there ([*]) are refused here; ones a mode's plugin has are
//! allowed (the page says so): there, the mode's own command runs.

use crate::i18n::Msg;
use crate::panel_api::from_panel;
use crate::server::Shared;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::get;
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::Path;

const FILE: &str = "chatwords.ini";
/// The plugin's list of taken commands; there once the game has the plugin that reads FILE
const SHIPPED: &str = "addons/amxmodx/configs/gamemodes/chatcmds.ini";
const CHATCMDS: &str = include_str!("../../../plugins/configs/gamemodes/chatcmds.ini");
const MAX_CHARS: usize = 16;
/// bytes: what the plugin keeps of a word
const MAX_BYTES: usize = 31;
const MAX_WORDS: usize = 5;

/// The commands on the page, in order (what each does: serverExtras:chatWords.what.<id>).
pub const COMMANDS: &[&str] = &[
    "weapons", "use", "class", "abilities", "help", "welcome", "rtv", "nominate", "rtm", "votekick", "voteban", "report", "vip", "donate", "gm", "q", // everywhere
    "guns", "shop", "squad", "heal", "gear", "vote", "ready", "notready", "score", "pause", "unpause", "jb", "w", "lr", "race", "zpmenu", "pbgun", "cp", "gc", // in modes
];

/// Words per command.
pub type Words = BTreeMap<String, Vec<String>>;

/// A mode's commands in chatcmds.ini
#[derive(Debug, PartialEq)]
struct ModeWords {
    id: &'static str,
    name: &'static str,
    words: Vec<&'static str>,
}

/// chatcmds.ini: the commands that are always there, and each mode's.
fn taken() -> (Vec<&'static str>, Vec<ModeWords>) {
    let mut always = Vec::new();
    let mut modes: Vec<ModeWords> = Vec::new();
    // which list the lines are for: None before the first heading, Some(None) always
    let mut at: Option<Option<usize>> = None;
    for line in CHATCMDS.lines().map(str::trim) {
        if line.is_empty() || line.starts_with(';') {
            continue;
        }
        if let Some(head) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            if head == "*" {
                at = Some(None);
                continue;
            }
            let mut p = head.splitn(3, ' ');
            let (_plugin, id, name) = (p.next(), p.next().unwrap_or(""), p.next().unwrap_or(""));
            let i = modes.iter().position(|m| m.id == id).unwrap_or_else(|| {
                modes.push(ModeWords { id, name, words: Vec::new() });
                modes.len() - 1
            });
            at = Some(Some(i));
            continue;
        }
        match at {
            Some(None) => always.extend(line.split_whitespace()),
            Some(Some(i)) => modes[i].words.extend(line.split_whitespace()),
            None => {}
        }
    }
    (always, modes)
}

/// A word as it's kept: no / or ! before it, lowercase.
fn tidy(word: &str) -> String {
    word.trim().trim_start_matches(['/', '!']).to_lowercase()
}

/// Letters, digits and _, in alphabets the game can draw (docs/notes/I18N-SCRIPTS.md): Latin,
/// Greek, Cyrillic, Chinese, Japanese and Korean.
fn letters(word: &str) -> bool {
    let drawn = |c: char| matches!(c as u32, 0..=0x52F | 0x1E00..=0x1FFF | 0x3040..=0x9FFF | 0xAC00..=0xD7A3);
    !word.is_empty() && word.chars().all(|c| (c.is_alphanumeric() || c == '_') && drawn(c))
}

fn short(word: &str) -> bool {
    word.chars().count() <= MAX_CHARS && word.len() <= MAX_BYTES
}

fn valid_command(cmd: &str) -> bool {
    !cmd.is_empty() && cmd.len() <= MAX_BYTES && cmd.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_')
}

/// The words in a file, as the plugin reads it: anything it would skip is left out (bad or
/// taken words, one used before). Commands the page doesn't list (a mod's, added by hand) stay.
pub fn parse(text: &str) -> Words {
    let (always, _) = taken();
    let mut out = Words::new();
    let mut used: Vec<String> = Vec::new();
    for line in text.trim_start_matches('\u{feff}').lines().map(str::trim) {
        if line.starts_with(';') || line.starts_with('#') {
            continue;
        }
        let Some((cmd, list)) = line.split_once('=') else { continue };
        let cmd = tidy(cmd);
        if !valid_command(&cmd) {
            continue;
        }
        for word in list.split(',').map(tidy) {
            if !letters(&word) || !short(&word) || word == cmd || always.contains(&word.as_str()) || used.contains(&word) {
                continue;
            }
            used.push(word.clone());
            out.entry(cmd.clone()).or_default().push(word);
        }
    }
    out
}

/// The file's text.
pub fn render(words: &Words) -> String {
    let mut text = String::from("; Your own words for chat commands. Saved by Loner-Strike (Rotation & extras, Chat commands).\r\n; command = word, another word\r\n");
    for (cmd, list) in words.iter().filter(|(_, l)| !l.is_empty()) {
        text.push_str(&format!("{cmd} = {}\r\n", list.join(", ")));
    }
    text
}

/// Checks and tidies what was typed. The message says which word and why.
pub fn check(words: &Words) -> Result<Words, String> {
    let (always, _) = taken();
    let mut out = Words::new();
    let mut used: Vec<String> = Vec::new();
    for (cmd, list) in words {
        let cmd = tidy(cmd);
        if !valid_command(&cmd) {
            return Err(Msg::new("chatwords.unknownCommand", "There's no chat command like that.").en());
        }
        for word in list.iter().map(|w| tidy(w)).filter(|w| !w.is_empty()) {
            if !letters(&word) {
                return Err(Msg::new("chatwords.lettersOnly", "\"{{word}}\" can only have letters and digits the game can show.").arg("word", &word).en());
            }
            if !short(&word) {
                return Err(Msg::new("chatwords.tooLong", "\"{{word}}\" is too long.").arg("word", &word).en());
            }
            if word == cmd || always.contains(&word.as_str()) {
                return Err(Msg::new("chatwords.taken", "/{{word}} is already a command.").arg("word", &word).en());
            }
            if used.contains(&word) {
                return Err(Msg::new("chatwords.twice", "/{{word}} is there twice.").arg("word", &word).en());
            }
            used.push(word.clone());
            let l = out.entry(cmd.clone()).or_default();
            l.push(word);
            if l.len() > MAX_WORDS {
                return Err(Msg::new("chatwords.tooMany", "A command can have up to {{max}} words.").arg("max", MAX_WORDS).en());
            }
        }
    }
    Ok(out)
}

fn read(data: &Path) -> Words {
    parse(&crate::sys::read_game_text(&data.join(FILE)).unwrap_or_default())
}

fn listing(data: &Path, game_dir: &Path) -> Value {
    let words = read(data);
    let (always, modes) = taken();
    let mut commands: Vec<Value> = COMMANDS.iter().map(|id| json!({"id": id, "words": words.get(*id).cloned().unwrap_or_default()})).collect();
    commands.extend(words.iter().filter(|(id, _)| !COMMANDS.contains(&id.as_str())).map(|(id, w)| json!({"id": id, "words": w, "other": true})));
    json!({
        "commands": commands,
        "taken": always,
        "modes": modes.iter().map(|m| json!({"id": m.id, "name": m.name, "words": m.words})).collect::<Vec<_>>(),
        "max": MAX_CHARS,
        "max_bytes": MAX_BYTES,
        "max_words": MAX_WORDS,
        "plugin": game_dir.join(SHIPPED).exists(),
    })
}

/// Saves the words (none: the file goes).
fn save(data: &Path, words: &Words) -> Result<(), String> {
    let path = data.join(FILE);
    let failed = |e: std::io::Error| Msg::new("chatwords.couldntSave", "Couldn't save the chat commands ({{reason}}).").arg("reason", &e).en();
    if words.values().all(|l| l.is_empty()) {
        return match std::fs::remove_file(&path) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(failed(e)),
            _ => Ok(()),
        };
    }
    // UTF-8, as chat is
    crate::sys::write_atomic(&path, render(words).as_bytes()).map_err(failed)
}

#[derive(Deserialize)]
struct Save {
    /// every command's words (a command that isn't here has none)
    #[serde(default)]
    words: Option<Words>,
    /// no words at all
    #[serde(default)]
    reset: bool,
}

type Reply = (StatusCode, Json<Value>);

fn bad(msg: impl Into<String>) -> Reply {
    (StatusCode::BAD_REQUEST, Json(json!({"error": msg.into()})))
}

async fn api_get(State(st): State<Shared>) -> Reply {
    let Some(g) = st.game() else { return bad(Msg::new("admins.noGameFound", "No game found.").en()) };
    match tokio::task::spawn_blocking(move || listing(&g.data, &g.dir)).await {
        Ok(v) => (StatusCode::OK, Json(v)),
        Err(_) => bad(Msg::new("modevote.couldntReadTheList", "Couldn't read the list.").en()),
    }
}

async fn api_set(State(st): State<Shared>, headers: HeaderMap, Json(req): Json<Save>) -> Reply {
    if !from_panel(&headers) {
        return (StatusCode::FORBIDDEN, Json(json!({"error": "forbidden"})));
    }
    let Some(g) = st.game() else { return bad(Msg::new("admins.noGameFound", "No game found.").en()) };
    let r = tokio::task::spawn_blocking(move || -> Result<Value, String> {
        let words = match (req.reset, req.words) {
            (true, _) => Words::new(),
            (false, Some(w)) => check(&w)?,
            (false, None) => return Err(Msg::new("chatwords.unknownCommand", "There's no chat command like that.").en()),
        };
        crate::safety::before("Settings", if req.reset { "Reset the chat commands" } else { "Changed the chat commands" }, &g.data.join(FILE));
        save(&g.data, &words)?;
        Ok(listing(&g.data, &g.dir))
    })
    .await
    .unwrap_or_else(|_| Err(Msg::new("modevote.couldntSaveList", "Couldn't save the list.").en()));
    match r {
        Ok(v) => (StatusCode::OK, Json(v)),
        Err(e) => bad(e),
    }
}

pub fn routes() -> Router<Shared> {
    Router::new().route("/api/chatwords", get(api_get).post(api_set))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(list: &[(&str, &[&str])]) -> Words {
        list.iter().map(|(c, w)| (c.to_string(), w.iter().map(|x| x.to_string()).collect())).collect()
    }

    #[test]
    fn reads_the_shipped_list_of_commands() {
        let (always, modes) = taken();
        assert!(always.contains(&"weapons") && always.contains(&"rtv") && !always.contains(&"guns"));
        let dm = modes.iter().find(|m| m.id == "csdm").unwrap();
        assert_eq!((dm.name, dm.words.as_slice()), ("Deathmatch", ["guns"].as_slice()));
        // (two plugins of one mode are one entry)
        assert_eq!(modes.iter().filter(|m| m.id == "br").count(), 1);
        for w in always.iter().copied().chain(modes.iter().flat_map(|m| m.words.iter().copied())) {
            assert!(valid_command(w), "{w}");
        }
        // every command on the page is in it, so none can be given to another by accident
        for c in COMMANDS {
            assert!(always.contains(c) || modes.iter().any(|m| m.words.contains(c)), "{c}");
        }
    }

    #[test]
    fn files_are_read_as_the_plugin_reads_them() {
        let w = parse("\u{feff}; a comment\r\n  Weapons = Guns , /arms,rtv, bad word, guns\r\nclass=arms,!pick\r\nno equals\r\n=x\r\nshop = a;quit, \u{43e}\u{440}\u{443}\u{436}\u{438}\u{435}\r\nsomemod = sm\r\n");
        assert_eq!(w, words(&[("weapons", &["guns", "arms"]), ("class", &["pick"]), ("shop", &["\u{43e}\u{440}\u{443}\u{436}\u{438}\u{435}"]), ("somemod", &["sm"])]));
        assert_eq!(parse(&render(&w)), w);
        assert!(parse("").is_empty());
    }

    #[test]
    fn words_are_tidied_and_clashes_refused() {
        assert_eq!(check(&words(&[("weapons", &[" /Guns ", "", "!buy"])])).unwrap(), words(&[("weapons", &["guns", "buy"])]));
        assert!(check(&words(&[("weapons", &["rtv"])])).unwrap_err().contains("already a command"));
        assert!(check(&words(&[("shop", &["shop"])])).unwrap_err().contains("already a command"));
        assert!(check(&words(&[("weapons", &["arms"]), ("shop", &["Arms"])])).unwrap_err().contains("twice"));
        for w in ["a b", "a;quit", "a\"b", "\u{1F52B}", "a\nb", "\u{639}\u{631}\u{628}"] {
            assert!(check(&words(&[("weapons", &[w])])).unwrap_err().contains("letters"), "{w}");
        }
        assert!(check(&words(&[("weapons", &["abcdefghijklmnopq"])])).unwrap_err().contains("long"));
        // 12 three-byte letters are over the plugin's 31 bytes
        assert!(check(&words(&[("weapons", &["\u{6b66}".repeat(12).as_str()])])).unwrap_err().contains("long"));
        assert!(check(&words(&[("weapons", &["a", "b", "c", "d", "e", "f"])])).is_err());
        assert!(check(&words(&[("../x", &["a"])])).is_err());
    }

    #[test]
    fn saves_lists_and_resets() {
        let game = std::env::temp_dir().join(format!("ls-chatwords-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&game);
        let data = game.join("addons/amxmodx/data/gamemodes");
        std::fs::create_dir_all(&data).unwrap();
        save(&data, &words(&[("weapons", &["guns", "\u{e9}p\u{e9}e"]), ("somemod", &["sm"])])).unwrap();
        let v = listing(&data, &game);
        let row = |id: &str| v["commands"].as_array().unwrap().iter().find(|c| c["id"] == id).cloned().unwrap();
        assert_eq!(row("weapons")["words"], json!(["guns", "\u{e9}p\u{e9}e"]));
        assert_eq!(row("shop")["words"], json!([]));
        assert_eq!(row("somemod")["other"], json!(true));
        assert_eq!(v["plugin"], json!(false));
        save(&data, &Words::new()).unwrap();
        assert!(!data.join(FILE).exists());
        save(&data, &Words::new()).unwrap();
        let _ = std::fs::remove_dir_all(&game);
    }
}
