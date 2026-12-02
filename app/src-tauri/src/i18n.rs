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
use serde_json::{json, Map, Value};
use std::fmt;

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

#[cfg(test)]
mod tests {
    use super::*;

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
