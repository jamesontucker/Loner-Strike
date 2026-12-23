//! How much life happens around the clan (CAREER-PLAN.md additions, design rules 2026-12-09).
//!
//! - **Frequency**: Few / Normal / Lots (default Normal, leaning light). Relaxed careers halve it.
//! - **Kinds**, each can be turned off: drama, life, accuse, gear, transfer.
//! - **One decision a week at most**: anything that asks you something goes through `may_ask`;
//!   most weeks nothing does. These questions never block a night: unanswered ones take their
//!   default when you start the next night (more.rs). (The story's own Locker room questions do
//!   hold the next night until answered: story::holding.)
//! - **Bad luck is never stacked**: after a broken PC, a real-life absence or a cheating claim,
//!   no other bad thing for `COOLDOWN` weeks.
//! - **Short seasons** (length.rs): each week's chance is raised by 8/6 and the quiet after a bad
//!   thing is two weeks, so a season has about as much going on as a normal one.
//!
//! State: career extra "living" {freq, off: [kinds], asked: week, bad: week, world, features}
//! (not "events": that is the career's own list of Locker room questions, save.rs Career.events,
//! and a flattened extra with the same name would overwrite it in the view and the save).

use super::save::Career;
use serde_json::{json, Value};

pub const FREQS: &[&str] = &["few", "normal", "lots"];
pub const KINDS: &[&str] = &["drama", "life", "accuse", "gear", "transfer"];
/// Weeks of quiet after any bad event
pub const COOLDOWN: u32 = 3;

fn st(c: &Career) -> Value {
    c.extra.get("living").cloned().unwrap_or_else(|| json!({}))
}

fn st_mut(c: &mut Career) -> &mut Value {
    let v = c.extra.entry("living").or_insert_with(|| json!({}));
    if !v.is_object() {
        *v = json!({});
    }
    v
}

pub fn freq(c: &Career) -> &'static str {
    match st(c)["freq"].as_str() {
        Some("few") => "few",
        Some("lots") => "lots",
        _ => "normal",
    }
}

pub fn on(c: &Career, kind: &str) -> bool {
    let feat = match kind {
        "drama" => "news",
        "accuse" => "claims",
        "transfer" => "transfers",
        k => k,
    };
    if FEATURES.contains(&feat) && !feature(c, feat) {
        return false;
    }
    !st(c)["off"].as_array().is_some_and(|a| a.iter().any(|k| k.as_str() == Some(kind)))
}

/// Whether a kind was switched off by hand (whatever the preset says)
pub fn switched_off(c: &Career, kind: &str) -> bool {
    st(c)["off"].as_array().is_some_and(|a| a.iter().any(|k| k.as_str() == Some(kind)))
}

/// Sets the frequency and which kinds are on
pub fn set(c: &mut Career, freq: &str, off: &[String]) -> Result<(), String> {
    if !FREQS.contains(&freq) {
        return Err(crate::i18n::Msg::new("career.badFreq", "That isn't one of the event settings.").en());
    }
    let off: Vec<&str> = off.iter().map(|s| s.as_str()).filter(|k| KINDS.contains(k)).collect();
    let s = st_mut(c);
    s["freq"] = json!(freq);
    s["off"] = json!(off);
    Ok(())
}

/// The share (0-100) a "Normal" chance becomes for this career: Few a half, Lots 1.6x, Relaxed half
/// again
pub fn scale(c: &Career, normal_pct: u32) -> u32 {
    let f = match freq(c) {
        "few" => 50,
        "lots" => 160,
        _ => 100,
    };
    let r = if super::consequences::level(c) == "relaxed" { 50 } else { 100 };
    let w = super::length::per_week(c, 100) as u32;
    (normal_pct * f / 100 * r / 100 * w / 100).min(95)
}

/// A seeded number for this career, week and key (the same save gives the same week)
pub fn roll(c: &Career, key: &str) -> u32 {
    let mut h: u32 = 2166136261;
    for b in c.seed().bytes().chain(c.id.bytes()).chain(c.year.to_le_bytes()).chain(c.season.bytes()).chain(c.week.to_le_bytes()).chain(key.bytes()) {
        h = (h ^ b as u32).wrapping_mul(16777619);
    }
    h ^= h >> 13;
    h = h.wrapping_mul(2246822519);
    h ^ (h >> 16)
}

/// Whether something with a Normal chance of `normal_pct` happens this week (kind on, scaled)
pub fn happens(c: &Career, kind: &str, key: &str, normal_pct: u32) -> bool {
    on(c, kind) && roll(c, key) % 100 < scale(c, normal_pct)
}

/// A week number that keeps counting across seasons (for cooldowns)
pub fn abs_week(c: &Career) -> u32 {
    let half = if c.season.eq_ignore_ascii_case("fall") { 1 } else { 0 };
    (c.year.saturating_sub(2000) * 2 + half) * 40 + c.week
}

/// No question asked yet this week (at most one a week)
pub fn may_ask(c: &Career) -> bool {
    st(c)["asked"].as_u64().is_none_or(|w| (w as u32) < abs_week(c))
}

pub fn asked(c: &mut Career) {
    let w = abs_week(c);
    st_mut(c)["asked"] = json!(w);
}

/// No bad luck in the last `COOLDOWN` weeks
pub fn bad_ok(c: &Career) -> bool {
    st(c)["bad"].as_u64().is_none_or(|w| abs_week(c) >= w as u32 + cooldown(c))
}

/// The weeks of quiet after a bad thing (two in a short season)
pub fn cooldown(c: &Career) -> u32 {
    super::length::span(c, COOLDOWN)
}

pub fn bad(c: &mut Career) {
    let w = abs_week(c);
    st_mut(c)["bad"] = json!(w);
}

pub fn view(c: &Career) -> Value {
    json!({"freq": freq(c), "off": KINDS.iter().filter(|k| !on(c, k)).collect::<Vec<_>>(), "kinds": KINDS, "freqs": FREQS, "cooldown": cooldown(c)})
}

/// Living world (user, v6 review): extras behind one setting. Focused = core only, Standard (the
/// default) = light extras, Full = everything; each feature can be switched on its own after.
pub const PRESETS: &[&str] = &["focused", "standard", "full"];
/// (careerux: "site" is your clan site and the league forums, on at every level, Focused too: the
/// Browser always has them; "news" is fragwire.net and the forum's drama threads, from Lively up)
pub const FEATURES: &[&str] = &["site", "news", "hltv", "cups", "burnout", "claims", "life", "gear", "transfers", "pickup"];
const STANDARD: &[&str] = &["site", "news", "hltv", "cups", "burnout"];
/// what Focused keeps: the clan site and the league forums
const FOCUSED: &[&str] = &["site"];

pub fn preset(c: &Career) -> &'static str {
    match st(c)["world"].as_str() {
        Some("focused") => "focused",
        Some("full") => "full",
        // ("lively" is Standard's name on screen: the saved id stays "standard")
        _ => "standard",
    }
}

/// Whether a Living world feature is on (its own switch, else the preset)
pub fn feature(c: &Career, f: &str) -> bool {
    if let Some(v) = st(c)["features"].get(f).and_then(|v| v.as_bool()) {
        return v;
    }
    // (a save from before news split off the site: its own "site" switch off covered the news too)
    if f == "news" && st(c)["features"].get("site").and_then(|v| v.as_bool()) == Some(false) {
        return false;
    }
    match preset(c) {
        "focused" => FOCUSED.contains(&f),
        "full" => true,
        _ => STANDARD.contains(&f),
    }
}

/// Sets the preset (clearing per-feature switches) and then any switches given
pub fn set_world(c: &mut Career, preset: &str, features: &serde_json::Map<String, Value>) -> Result<(), String> {
    // (the screen calls the middle level Lively; its saved id is still "standard")
    let preset = if preset == "lively" { "standard" } else { preset };
    if !PRESETS.contains(&preset) {
        return Err(crate::i18n::Msg::new("career.badWorld", "That isn't one of the Living world settings.").en());
    }
    let f: serde_json::Map<String, Value> = features.iter().filter(|(k, v)| FEATURES.contains(&k.as_str()) && v.is_boolean()).map(|(k, v)| (k.clone(), v.clone())).collect();
    let s = st_mut(c);
    s["world"] = json!(preset);
    s["features"] = Value::Object(f);
    Ok(())
}

pub fn world_view(c: &Career) -> Value {
    json!({"preset": preset(c), "presets": PRESETS, "features": FEATURES.iter().map(|f| json!({"id": f, "on": feature(c, f)})).collect::<Vec<_>>()})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn focused_keeps_the_site_and_lively_is_standard() {
        let mut c = super::super::new_career("ev2", "cstrike", 1);
        // (careerux: the Browser's clan site and forums at every level; fragwire.net and drama from Lively up)
        assert!(feature(&c, "site") && feature(&c, "news") && on(&c, "drama"), "Standard: site, news, drama");
        set_world(&mut c, "focused", &serde_json::Map::new()).unwrap();
        assert!(feature(&c, "site") && !feature(&c, "news") && !on(&c, "drama") && !feature(&c, "hltv"), "Focused: the site and forums only");
        set_world(&mut c, "lively", &serde_json::Map::new()).unwrap();
        assert_eq!(preset(&c), "standard", "Lively is saved as standard");
        assert!(feature(&c, "news"));
        // an older save with the site switched off by hand: no news either
        let mut off = serde_json::Map::new();
        off.insert("site".into(), json!(false));
        set_world(&mut c, "standard", &off).unwrap();
        assert!(!feature(&c, "site") && !feature(&c, "news") && !on(&c, "drama"));
    }

    #[test]
    fn settings_scale_and_limits() {
        let mut c = super::super::new_career("ev1", "cstrike", 1);
        assert_eq!(freq(&c), "normal");
        assert_eq!(scale(&c, 20), 20);
        assert!(on(&c, "drama") && !on(&c, "life"), "Standard: the site yes, real life no");
        set_world(&mut c, "full", &serde_json::Map::new()).unwrap();
        assert!(on(&c, "life") && feature(&c, "pickup"));
        set(&mut c, "few", &["drama".into(), "nonsense".into()]).unwrap();
        assert_eq!(scale(&c, 20), 10);
        assert!(!on(&c, "drama") && on(&c, "life"));
        assert!(!happens(&c, "drama", "x", 95));
        c.consequences = "relaxed".into();
        assert_eq!(scale(&c, 20), 5);
        assert!(set(&mut c, "loud", &[]).is_err());
        // one question a week
        assert!(may_ask(&c));
        asked(&mut c);
        assert!(!may_ask(&c));
        c.week += 1;
        assert!(may_ask(&c));
        // bad luck cooldown
        bad(&mut c);
        assert!(!bad_ok(&c));
        c.week += COOLDOWN - 1;
        assert!(!bad_ok(&c));
        c.week += 1;
        assert!(bad_ok(&c));
    }
}

#[cfg(test)]
mod world_tests {
    use super::*;

    #[test]
    fn presets_and_switches() {
        let mut c = crate::career::new_career("ev2", "cstrike", 1);
        assert_eq!(preset(&c), "standard");
        assert!(feature(&c, "cups") && !feature(&c, "gear"));
        let mut m = serde_json::Map::new();
        m.insert("gear".into(), json!(true));
        m.insert("evil".into(), json!(true));
        set_world(&mut c, "focused", &m).unwrap();
        assert!(!feature(&c, "cups") && feature(&c, "gear") && !feature(&c, "evil"));
        assert!(set_world(&mut c, "max", &m).is_err());
    }
}

#[cfg(test)]
mod save_tests {
    use super::*;

    /// The settings live under their own extra key: the career's "events" (its Locker room
    /// questions) stay a list in the saved JSON, and the save loads back
    #[test]
    fn settings_never_shadow_the_question_list() {
        let mut c = crate::career::new_career("ev3", "cstrike", 1);
        set(&mut c, "lots", &["drama".into()]).unwrap();
        set_world(&mut c, "full", &serde_json::Map::new()).unwrap();
        let v = serde_json::to_value(&c).unwrap();
        assert!(v["events"].is_array(), "events is the question list");
        let back: Career = serde_json::from_value(v).unwrap();
        assert_eq!(freq(&back), "lots");
        assert_eq!(preset(&back), "full");
    }
}
