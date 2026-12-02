//! Messages the app shows people, with a key the panel can translate (docs/TRANSLATING.md).
//!
//! The app keeps speaking US English: every reply still has the English text in `error`
//! (or whichever field), which is what the log, the MCP tools and an older panel read. A
//! message made with `Msg` adds `error_key` and `error_args` beside it; the panel looks the
//! key up in its "server" namespace (app/ui/src/locales/<lang>/server.json) and fills in the
//! values, falling back to the English text when a language doesn't have it yet.
//!
//!   Msg::new("phone.portBusy", "Another program is using port {{port}}.").arg("port", PHONE_PORT)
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
//! detail, label, reason (strings, at any depth) and notes, warnings, errors (lists of
//! strings: `<field>_keys` / `<field>_args`, one entry per item, null where none matched).
use regex::Regex;
use serde_json::{json, Map, Value};
use std::fmt;
use std::sync::OnceLock;

#[derive(Clone, Debug, PartialEq)]
pub struct Msg {
    key: &'static str,
    template: &'static str,
    args: Vec<(&'static str, String)>,
}

impl Msg {
    pub const fn new(key: &'static str, en: &'static str) -> Self {
        Msg { key, template: en, args: Vec::new() }
    }
    /// A value for a {{name}} placeholder.
    pub fn arg(mut self, name: &'static str, value: impl fmt::Display) -> Self {
        self.args.push((name, value.to_string()));
        self
    }
    /// The English text with the values filled in.
    pub fn en(&self) -> String {
        let mut s = self.template.to_string();
        for (k, v) in &self.args {
            s = s.replace(&format!("{{{{{k}}}}}"), v);
        }
        s
    }
    fn args_json(&self) -> Value {
        Value::Object(self.args.iter().map(|(k, v)| (k.to_string(), Value::String(v.clone()))).collect::<Map<_, _>>())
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

// ---- keys back from English text -----------------------------------------------------

const CATALOG: &str = include_str!("../../ui/src/locales/en/server.json");
const FIELDS: [&str; 7] = ["error", "message", "note", "warning", "detail", "label", "reason"];
const LISTS: [&str; 3] = ["notes", "warnings", "errors"];

struct Template {
    key: String,
    /// the longest piece of fixed text, to rule most templates out without the regex
    hint: String,
    /// letters outside the placeholders: the most specific template wins
    letters: usize,
    re: Regex,
    names: Vec<String>,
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
                // a template that's mostly placeholders would match anything
                (letters >= 8).then(|| Regex::new(&pat).ok().map(|re| Template { key, hint, letters, re, names })).flatten()
            })
            .collect();
        out.sort_by(|a, b| b.letters.cmp(&a.letters));
        out
    })
}

/// The key and values of a message in English, when it's one of the templates.
fn recognize(text: &str) -> Option<(&'static str, Value)> {
    if !text.contains(' ') {
        return None;
    }
    let t = templates().iter().find(|t| text.contains(t.hint.as_str()) && t.re.is_match(text))?;
    let c = t.re.captures(text)?;
    let mut args = Map::new();
    for (i, n) in t.names.iter().enumerate() {
        if let Some(m) = c.get(i + 1) {
            args.entry(n.clone()).or_insert_with(|| Value::String(m.as_str().to_string()));
        }
    }
    Some((t.key.as_str(), Value::Object(args)))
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
