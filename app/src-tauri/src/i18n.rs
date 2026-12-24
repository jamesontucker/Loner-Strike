//! Messages the app shows people, with a key the panel can translate (docs/TRANSLATING.md).
//!
//! The app keeps speaking US English: every reply still has the English text in `error`
//! (or whichever field), which is what the log, the MCP tools and an older panel read. A
//! message made with `Msg` adds `error_key` and `error_args` beside it; the panel looks the
//! key up in its "server" namespace (app/ui/src/locales/<lang>/server.json) and fills in the
//! values, falling back to the English text when a language doesn't have it yet.
//!
//!   Msg::new("phone.portBusy", "Another program is using port {{port}}.").arg("port", PHONE_PORT)
//!   Msg::plural("doctor.copied", "Copied {{count}} file.", "Copied {{count}} files.").count(n)
//!
//! A plural message has its English one and other forms; the key goes to server.json as
//! `key_one` / `key_other` (translators add the forms their language needs, `_few`,
//! `_many`...), `count` goes in the args as a number, and the panel picks the form.
//!
//! The key and the English text are both string literals right in the call, so
//! `scripts/i18n-rust.py` can collect them into the English server.json (`--check` in CI-like
//! runs fails when that file is out of date). Values are plain text: never English words
//! that would need translating themselves.
//!
//! Most code passes messages around as `String` (`Msg::new(..).en()` drops in where a
//! `format!` was), so the key would be lost on the way to the reply. `annotate` gets it back:
//! the panel's replies go through it (diagnostics::log_errors), and each message field whose
//! text matches one of the templates in the English server.json (compiled in) gets
//! `<field>_key` and `<field>_args` beside it. Fields: error, message, note, warning,
//! detail, label, reason, hint, why, summary, title, help, text, tip, about, fix, how, desc,
//! headline, caption, line (strings, at any depth) and notes, warnings, errors, hints, tips,
//! reasons, problems, lines, insights (lists of strings: `<field>_keys` / `<field>_args`, one
//! entry per item, null where none matched). The middleware only reads small replies (64 KB):
//! a route with a bigger reply calls `annotate` on it itself.
use regex::Regex;
use serde_json::{json, Map, Value};
use std::fmt;
use std::sync::OnceLock;

#[derive(Clone, Debug, PartialEq)]
pub struct Msg {
    key: &'static str,
    template: &'static str,
    /// a plural message's English for a count of 1 (`template` is the other form)
    one: Option<&'static str>,
    count: Option<i64>,
    args: Vec<(&'static str, String)>,
}

impl Msg {
    pub const fn new(key: &'static str, en: &'static str) -> Self {
        Msg { key, template: en, one: None, count: None, args: Vec::new() }
    }
    /// A message with a count: English for one and for more (or none). Give the count with
    /// `.count(n)`; it fills {{count}}.
    pub const fn plural(key: &'static str, one: &'static str, other: &'static str) -> Self {
        Msg { key, template: other, one: Some(one), count: None, args: Vec::new() }
    }
    /// The count of a plural message ({{count}}, and which form).
    pub fn count(mut self, n: impl TryInto<i64> + fmt::Display + Copy) -> Self {
        self.args.push(("count", n.to_string()));
        self.count = n.try_into().ok();
        self
    }
    /// A value for a {{name}} placeholder.
    pub fn arg(mut self, name: &'static str, value: impl fmt::Display) -> Self {
        self.args.push((name, value.to_string()));
        self
    }
    /// The English text with the values filled in.
    pub fn en(&self) -> String {
        let mut s = match (self.one, self.count) {
            (Some(one), Some(1)) => one.to_string(),
            _ => self.template.to_string(),
        };
        for (k, v) in &self.args {
            s = s.replace(&format!("{{{{{k}}}}}"), v);
        }
        s
    }
    fn args_json(&self) -> Value {
        Value::Object(self.args.iter().map(|(k, v)| (k.to_string(), arg_value(k, v))).collect::<Map<_, _>>())
    }
    /// `{"error": English, "error_key": key, "error_args": {...}}`
    pub fn error_json(&self) -> Value {
        let mut v = json!({});
        self.put(&mut v, "error");
        v
    }
    /// Adds `field`, `field_key` and `field_args` to a reply object.
    pub fn put(&self, reply: &mut Value, field: &str) {
        if let Some(o) = reply.as_object_mut() {
            o.insert(field.to_string(), Value::String(self.en()));
            o.insert(format!("{field}_key"), Value::String(self.key.to_string()));
            o.insert(format!("{field}_args"), self.args_json());
        }
    }
}

impl fmt::Display for Msg {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.en())
    }
}

/// Code that still passes errors around as String keeps working (English only).
impl From<Msg> for String {
    fn from(m: Msg) -> String {
        m.en()
    }
}

/// An argument as JSON: `count` as a number (the panel picks plural forms by it), the rest text.
fn arg_value(name: &str, v: &str) -> Value {
    match (name, v.parse::<i64>()) {
        ("count", Ok(n)) => json!(n),
        _ => Value::String(v.to_string()),
    }
}

// ---- keys back from English text -----------------------------------------------------

const CATALOG: &str = include_str!("../../ui/src/locales/en/server.json");
const FIELDS: [&str; 21] = [
    "error", "message", "note", "warning", "detail", "label", "reason", "hint", "why", "summary", "title", "help", "text", "tip", "about", "fix", "how", "desc",
    "headline", "caption", "line",
];
const LISTS: [&str; 9] = ["notes", "warnings", "errors", "hints", "tips", "reasons", "problems", "lines", "insights"];
/// longer text than any message (a file's contents, a whole log) isn't looked at
const MAX_TEXT: usize = 4000;

struct Template {
    key: String,
    /// the longest piece of fixed text, to rule most templates out without the regex
    hint: String,
    /// letters outside the placeholders: the most specific template wins
    letters: usize,
    re: Regex,
    names: Vec<String>,
    /// a plural's one form without {{count}} ("Saved: {{names}} is a named bot now"): count 1
    one: bool,
}

fn templates() -> &'static [Template] {
    static T: OnceLock<Vec<Template>> = OnceLock::new();
    T.get_or_init(|| {
        let mut flat = vec![];
        fn walk(v: &Value, pre: &str, out: &mut Vec<(String, String)>) {
            match v {
                Value::Object(o) => o.iter().for_each(|(k, v)| walk(v, &if pre.is_empty() { k.clone() } else { format!("{pre}.{k}") }, out)),
                Value::String(s) => out.push((pre.to_string(), s.clone())),
                _ => {}
            }
        }
        walk(&serde_json::from_str(CATALOG).unwrap_or(Value::Null), "", &mut flat);
        let ph = Regex::new(r"\{\{(\w+)\}\}").unwrap();
        let plural = Regex::new(r"_(zero|one|two|few|many|other)$").unwrap();
        let mut out: Vec<Template> = flat
            .into_iter()
            .filter_map(|(key, en)| {
                let (mut pat, mut names, mut last, mut hint) = (String::from("^"), vec![], 0, String::new());
                for c in ph.captures_iter(&en) {
                    let m = c.get(0).unwrap();
                    let lit = &en[last..m.start()];
                    if lit.len() > hint.len() {
                        hint = lit.to_string();
                    }
                    pat += &regex::escape(lit);
                    pat += "([\\s\\S]*?)";
                    names.push(c[1].to_string());
                    last = m.end();
                }
                let lit = &en[last..];
                if lit.len() > hint.len() {
                    hint = lit.to_string();
                }
                pat += &regex::escape(lit);
                pat += "$";
                let letters = ph.replace_all(&en, "").chars().filter(|c| c.is_alphabetic()).count();
                let one = key.ends_with("_one") && !names.iter().any(|n| n == "count");
                // a plural message's forms (key_one, key_other) are one key to the panel
                let key = plural.replace(&key, "").into_owned();
                // a template that's mostly placeholders would match anything
                (letters >= 8).then(|| Regex::new(&pat).ok().map(|re| Template { key, hint, letters, re, names, one })).flatten()
            })
            .collect();
        out.sort_by(|a, b| b.letters.cmp(&a.letters));
        out
    })
}

/// Words a message takes as its {{what}} ("That {{what}} couldn't be read."): every key with
/// a `what` part in its path (caps.what.demo), by its English text. annotate puts the word's
/// key beside the value (what_key), so the panel shows the word translated too.
fn words() -> &'static std::collections::HashMap<String, String> {
    static W: OnceLock<std::collections::HashMap<String, String>> = OnceLock::new();
    W.get_or_init(|| {
        fn walk(v: &Value, pre: &str, out: &mut std::collections::HashMap<String, String>) {
            match v {
                Value::Object(o) => o.iter().for_each(|(k, v)| walk(v, &if pre.is_empty() { k.clone() } else { format!("{pre}.{k}") }, out)),
                Value::String(s) if pre.split('.').rev().nth(1) == Some("what") => {
                    out.entry(s.clone()).or_insert_with(|| pre.to_string());
                }
                _ => {}
            }
        }
        let mut out = std::collections::HashMap::new();
        walk(&serde_json::from_str(CATALOG).unwrap_or(Value::Null), "", &mut out);
        out
    })
}

/// The key and values of an English message, when it's one of the templates: for replies
/// whose messages sit in fields `annotate` doesn't look at, or that are too big for it (the
/// Studio's and Creature Studio's problems, Plugin Studio's plain words). 1.2.
pub fn key_of(text: &str) -> Option<(&'static str, Value)> {
    recognize(text)
}

/// Serializes `text` under `field`, with `<field>_key` and `<field>_args` beside it when it's
/// one of the templates (for a hand-written Serialize).
pub fn put_text<M: serde::ser::SerializeMap>(m: &mut M, field: &'static str, text: &str) -> Result<(), M::Error> {
    m.serialize_entry(field, text)?;
    if let Some((key, args)) = recognize(text) {
        m.serialize_entry(&format!("{field}_key"), key)?;
        m.serialize_entry(&format!("{field}_args"), &args)?;
    }
    Ok(())
}

/// The key and values of a message in English, when it's one of the templates.
fn recognize(text: &str) -> Option<(&'static str, Value)> {
    if !text.contains(' ') || text.len() > MAX_TEXT {
        return None;
    }
    let Some(t) = templates().iter().find(|t| text.contains(t.hint.as_str()) && t.re.is_match(text)) else {
        return for_game(text);
    };
    let c = t.re.captures(text)?;
    let mut args = Map::new();
    for (i, n) in t.names.iter().enumerate() {
        if let Some(m) = c.get(i + 1) {
            args.entry(n.clone()).or_insert_with(|| arg_value(n, m.as_str()));
            // a message inside a message ("Not saved: {{text}}" with a check's text): its own
            // key beside it, which the panel translates first
            if n == "text" {
                if let Some((k, a)) = recognize(m.as_str()) {
                    args.insert("text_key".into(), json!(k));
                    args.insert("text_args".into(), a);
                }
            }
            // a list of what uses something ("the mode zm, your class Tank"): each item's key
            // beside it in users_list, which the panel translates and joins its own way
            if n == "users" {
                let items: Vec<Value> = m
                    .as_str()
                    .split(", ")
                    .map(|it| match user_item(it) {
                        Some((k, a)) => json!({"text": it, "key": k, "args": a}),
                        None => json!({"text": it}),
                    })
                    .collect();
                if items.iter().any(|i| i.get("key").is_some()) {
                    args.insert("users_list".into(), Value::Array(items));
                }
            }
        }
    }
    if t.one {
        args.entry("count").or_insert(json!(1));
    }
    if let Some(k) = args.get("what").and_then(|w| w.as_str()).and_then(|w| words().get(w)) {
        let k = k.clone();
        args.insert("what_key".into(), json!(k));
        args.insert("what_args".into(), json!({}));
    }
    Some((t.key.as_str(), Value::Object(args)))
}

/// The key and values of one item of a `{{users}}` list ("the mode {{name}}"): the
/// `tools.users.*` templates, short enough that `templates()` leaves them out.
fn user_item(text: &str) -> Option<(String, Value)> {
    static T: OnceLock<Vec<(String, Regex, Vec<String>)>> = OnceLock::new();
    let t = T.get_or_init(|| {
        let cat: Value = serde_json::from_str(CATALOG).unwrap_or(Value::Null);
        let ph = Regex::new(r"\{\{(\w+)\}\}").unwrap();
        let mut out = vec![];
        if let Some(o) = cat.pointer("/tools/users").and_then(|v| v.as_object()) {
            for (k, v) in o {
                let Some(en) = v.as_str() else { continue };
                let (mut pat, mut names, mut last) = (String::from("^"), vec![], 0);
                for c in ph.captures_iter(en) {
                    let m = c.get(0).unwrap();
                    pat += &regex::escape(&en[last..m.start()]);
                    pat += "(.+?)";
                    names.push(c[1].to_string());
                    last = m.end();
                }
                pat += &regex::escape(&en[last..]);
                pat += "$";
                if let Ok(re) = Regex::new(&pat) {
                    out.push((format!("tools.users.{k}"), re, names));
                }
            }
        }
        // the most specific first: "your class {{name}}" before a looser one
        out.sort_by_key(|(_, re, _)| std::cmp::Reverse(re.as_str().len()));
        out
    });
    t.iter().find_map(|(k, re, names)| {
        let c = re.captures(text)?;
        let args: Map<String, Value> = names.iter().enumerate().filter_map(|(i, n)| Some((n.clone(), json!(c.get(i + 1)?.as_str())))).collect();
        Some((k.clone(), Value::Object(args)))
    })
}

/// Setup's notes start with the game they're about ("Condition Zero: Kept your changes
/// to ..."): the note's own key and values go in `note_key` / `note_args`, inside
/// `setup.noteForGame` ("{{game}}: {{note}}"), and the panel translates both.
fn for_game(text: &str) -> Option<(&'static str, Value)> {
    // (a game's name can have ": " in it: "Counter-Strike: Condition Zero")
    let (game, note) = crate::setup::GAMES.iter().find_map(|(_, name)| Some((*name, text.strip_prefix(name)?.strip_prefix(": ")?)))?;
    let (key, args) = recognize(note)?;
    Some(("setup.noteForGame", json!({"game": game, "note": note, "note_key": key, "note_args": args})))
}

/// Adds the keys of the messages in a reply (see the top of this file). true if it did.
pub fn annotate(v: &mut Value) -> bool {
    let mut changed = false;
    match v {
        Value::Object(o) => {
            let mut add = vec![];
            for (k, val) in o.iter() {
                if o.contains_key(&format!("{k}_key")) || o.contains_key(&format!("{k}_keys")) {
                    continue;
                }
                if FIELDS.contains(&k.as_str()) {
                    if let Some((key, args)) = val.as_str().and_then(recognize) {
                        add.push((format!("{k}_key"), json!(key)));
                        add.push((format!("{k}_args"), args));
                    }
                } else if LISTS.contains(&k.as_str()) {
                    if let Some(items) = val.as_array().filter(|a| a.iter().all(|x| x.is_string())) {
                        let found: Vec<Option<(&str, Value)>> = items.iter().map(|x| x.as_str().and_then(recognize)).collect();
                        if found.iter().any(|f| f.is_some()) {
                            add.push((format!("{k}_keys"), Value::Array(found.iter().map(|f| f.as_ref().map_or(Value::Null, |(k, _)| json!(k))).collect())));
                            add.push((format!("{k}_args"), Value::Array(found.into_iter().map(|f| f.map_or(Value::Null, |(_, a)| a)).collect())));
                        }
                    }
                }
            }
            changed |= !add.is_empty();
            for (k, val) in add {
                o.insert(k, val);
            }
            for val in o.values_mut() {
                if val.is_object() || val.is_array() {
                    changed |= annotate(val);
                }
            }
        }
        Value::Array(a) => {
            for val in a.iter_mut() {
                if val.is_object() || val.is_array() {
                    changed |= annotate(val);
                }
            }
        }
        _ => {}
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_keys_in_replies() {
        let mut v = json!({"error": "Another program is using port 27015, maybe a second copy of Loner-Strike. Quit it, then turn Phone access off and on again.",
                           "steps": [{"label": "x", "detail": "Wait for setup to finish first."}],
                           "notes": ["nothing known here", "No game found."]});
        assert!(annotate(&mut v));
        assert_eq!(v["error_key"], "phone.portBusy");
        assert_eq!(v["error_args"]["port"], "27015");
        assert!(v["steps"][0]["detail_key"].is_string());
        assert!(v["steps"][0].get("label_key").is_none());
        assert_eq!(v["notes_keys"][0], Value::Null);
        assert!(v["notes_keys"][1].is_string());
        // a reply that already has its key keeps it
        let mut w = Msg::new("t.k", "Wait for setup to finish first.").error_json();
        assert!(!annotate(&mut w));
        assert_eq!(w["error_key"], "t.k");
    }

    #[test]
    fn plural_forms() {
        let m = |n: usize| Msg::plural("t.copied", "Copied {{count}} file.", "Copied {{count}} files.").count(n);
        assert_eq!(m(1).en(), "Copied 1 file.");
        assert_eq!(m(3).en(), "Copied 3 files.");
        assert_eq!(m(0).en(), "Copied 0 files.");
        let v = m(3).error_json();
        assert_eq!(v["error_key"], "t.copied");
        assert_eq!(v["error_args"]["count"], 3);
        // from English text: the base key (the forms are key_one / key_other), count a number
        // a one form without {{count}} still tells the panel the count
        let mut r = json!({"message": "Saved: Vex is a named bot now, exactly as you last played them. The game knows now."});
        assert!(annotate(&mut r));
        assert_eq!(r["message_key"], "tools.people.played.keepLive");
        assert_eq!(r["message_args"]["count"], 1);
        for (n, text) in [(1, "Copied 1 file into cstrike."), (4, "Copied 4 files into cstrike.")] {
            let mut r = json!({"message": text});
            assert!(annotate(&mut r));
            assert_eq!(r["message_key"], "tools.doctor.filesCopied");
            assert_eq!(r["message_args"]["count"], n);
            assert_eq!(r["message_args"]["game"], "cstrike");
        }
    }

    #[test]
    fn users_lists() {
        assert_eq!(user_item("the mode zm").map(|(k, a)| (k, a["name"].clone())), Some(("tools.users.mode".into(), json!("zm"))));
        assert_eq!(user_item("your class Tank Man").map(|(k, _)| k).as_deref(), Some("tools.users.yourClass"));
        assert!(user_item("something else").is_none());
    }

    #[test]
    fn setup_notes_for_a_game() {
        let text = format!("{}: Wait for setup to finish first.", crate::setup::game_name("czero"));
        let mut r = json!({"notes": [text]});
        assert!(annotate(&mut r));
        assert_eq!(r["notes_keys"][0], "setup.noteForGame");
        assert_eq!(r["notes_args"][0]["game"], crate::setup::game_name("czero"));
        assert_eq!(r["notes_args"][0]["note_key"], "prefs.setupRunning");
    }

    #[test]
    fn fills_values_and_keeps_the_key() {
        let m = Msg::new("t.port", "Port {{port}} is busy ({{port}}).").arg("port", 27015);
        assert_eq!(m.en(), "Port 27015 is busy (27015).");
        let v = m.error_json();
        assert_eq!(v["error"], "Port 27015 is busy (27015).");
        assert_eq!(v["error_key"], "t.port");
        assert_eq!(v["error_args"]["port"], "27015");
        let mut r = json!({"enabled": false});
        Msg::new("t.none", "Nothing.").put(&mut r, "error");
        assert_eq!(r["enabled"], false);
        assert_eq!(r["error_key"], "t.none");
        assert_eq!(String::from(Msg::new("t.none", "Nothing.")), "Nothing.");
    }
}
