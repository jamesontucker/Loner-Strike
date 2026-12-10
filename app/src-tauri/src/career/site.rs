//! Clan websites, the league forum and the news feed (CAREER-PLAN.md additions, item 2): things to
//! read and enjoy, never chores. Invented names only.
//!
//! - **Your site**: posts that write themselves after big nights (a clanmate's voice), your own
//!   welcome post, a shoutbox rivals sign (a vandal line after you beat a rival, Drama on), a
//!   visitor counter that grows with reputation and crowds. **Customizer** (a few fun minutes):
//!   theme, colors (from the logo or custom), who poses in the banner (or your own picture), title,
//!   slogan, sidebar blocks and their order, a MIDI joke toggle, the counter style. The clan logo is
//!   always used (banner, tab icon, 88x31 button, avatars when on).
//! - **Rival sites**: generated from their colors and history, no state.
//! - **League forum**: threads from what happened (claims, feuds, derbies, cups), replies by name.
//! - **News feed** (fragwire.net): your results, the week's upsets and streaks, transfers, cups.
//!
//! State: career extra "site" {posts, shouts, custom, visits}, "forum" [threads], "news" [items].

use super::save::{Career, Night, Outcome};
use serde_json::{json, Map, Value};

pub const THEMES: &[&str] = &["camo", "chrome", "inferno", "plasma", "desert", "carbon"];
pub const BLOCKS: &[&str] = &["nextMatch", "shoutbox", "server", "poll", "sponsors", "online"];
pub const COUNTERS: &[&str] = &["lcd", "odometer", "flames", "hidden"];
const MAX_POSTS: usize = 20;
const MAX_SHOUTS: usize = 12;
const MAX_THREADS: usize = 10;
const MAX_NEWS: usize = 20;

fn when(c: &Career) -> Value {
    json!({"year": c.year, "season": c.season, "week": c.week})
}

fn push(c: &mut Career, path: &[&str], item: Value, max: usize) {
    let mut v = c.extra.entry(path[0]).or_insert_with(|| if path.len() > 1 { json!({}) } else { json!([]) });
    for p in &path[1..] {
        if !v.is_object() {
            *v = json!({});
        }
        v = v.as_object_mut().unwrap().entry(p.to_string()).or_insert_with(|| json!([]));
    }
    if !v.is_array() {
        *v = json!([]);
    }
    let a = v.as_array_mut().unwrap();
    a.push(item);
    let n = a.len();
    if n > max {
        a.drain(..n - max);
    }
}

pub fn post(c: &mut Career, by: &str, key: &str, args: Value) {
    let item = json!({"by": by, "key": key, "args": args, "when": when(c)});
    push(c, &["site", "posts"], item, MAX_POSTS);
}

pub fn shout(c: &mut Career, who: &str, key: &str, args: Value, vandal: bool) {
    let item = json!({"who": who, "key": key, "args": args, "vandal": vandal, "when": when(c)});
    push(c, &["site", "shouts"], item, MAX_SHOUTS);
}

pub fn news(c: &mut Career, key: &str, args: Value) {
    let item = json!({"key": key, "args": args, "when": when(c)});
    push(c, &["news"], item, MAX_NEWS);
}

/// A forum thread (or a reply to one with the same id)
pub fn forum(c: &mut Career, id: &str, by: &str, key: &str, args: Value) {
    let w = when(c);
    let threads = c.extra.entry("forum").or_insert_with(|| json!([]));
    if !threads.is_array() {
        *threads = json!([]);
    }
    let a = threads.as_array_mut().unwrap();
    if let Some(t) = a.iter_mut().find(|t| t["id"] == json!(id)) {
        if let Some(p) = t["posts"].as_array_mut() {
            p.push(json!({"who": by, "key": key, "args": args, "when": w}));
        }
        return;
    }
    a.push(json!({"id": id, "title": format!("{key}.title"), "args": args.clone(), "posts": [{"who": by, "key": key, "args": args, "when": w}]}));
    let n = a.len();
    if n > MAX_THREADS {
        a.drain(..n - MAX_THREADS);
    }
}

/// Deletes a post or a shoutbox line of yours (the page asks first)
pub fn delete(c: &mut Career, what: &str, index: usize) -> Result<(), String> {
    let list = match what {
        "post" => "posts",
        "shout" => "shouts",
        _ => return Err(crate::i18n::Msg::new("career.badSiteItem", "That isn't on your site.").en()),
    };
    let a = c.extra.get_mut("site").and_then(|s| s.get_mut(list)).and_then(|v| v.as_array_mut()).ok_or_else(|| crate::i18n::Msg::new("career.badSiteItem", "That isn't on your site.").en())?;
    if index >= a.len() {
        return Err(crate::i18n::Msg::new("career.badSiteItem", "That isn't on your site.").en());
    }
    a.remove(index);
    Ok(())
}

fn clean(s: &str, max: usize) -> String {
    s.chars().filter(|c| !c.is_control() || *c == '\n').take(max).collect::<String>().trim().to_string()
}

/// The customizer: only known values kept, texts cleaned and capped
pub fn set_custom(c: &mut Career, v: &Value) -> Result<(), String> {
    let mut m = Map::new();
    let theme = v["theme"].as_str().filter(|t| THEMES.contains(t)).unwrap_or("camo");
    m.insert("theme".into(), json!(theme));
    let hex = |x: &Value| x.as_str().filter(|s| s.len() == 7 && s.starts_with('#') && s[1..].chars().all(|c| c.is_ascii_hexdigit())).map(String::from);
    m.insert("fromLogo".into(), json!(v["fromLogo"].as_bool().unwrap_or(true)));
    let colors: Vec<String> = v["colors"].as_array().map(|a| a.iter().filter_map(hex).take(3).collect()).unwrap_or_default();
    m.insert("colors".into(), json!(colors));
    let me = c.clan.id.clone();
    let poses: Vec<String> = v["poses"].as_array().map(|a| a.iter().filter_map(|x| x.as_str()).filter(|id| *id == "you" || c.player(id).is_some_and(|p| p.clan == me)).take(5).map(String::from).collect()).unwrap_or_default();
    m.insert("poses".into(), json!(poses));
    // (your own banner picture: a file name in the career's folder, set by the upload route)
    if let Some(img) = v["image"].as_str().filter(|s| s.is_empty() || (s.len() < 64 && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '_' || c == '-'))) {
        m.insert("image".into(), json!(img));
    }
    m.insert("title".into(), json!(clean(v["title"].as_str().unwrap_or(""), 32)));
    m.insert("slogan".into(), json!(clean(v["slogan"].as_str().unwrap_or(""), 48)));
    let mut blocks: Vec<Value> = Vec::new();
    for b in v["blocks"].as_array().cloned().unwrap_or_default() {
        if let (Some(id), on) = (b["id"].as_str().filter(|i| BLOCKS.contains(i)), b["on"].as_bool().unwrap_or(true)) {
            if !blocks.iter().any(|x| x["id"] == json!(id)) {
                blocks.push(json!({"id": id, "on": on}));
            }
        }
    }
    for id in BLOCKS {
        if !blocks.iter().any(|x| x["id"] == json!(id)) {
            blocks.push(json!({"id": id, "on": *id != "online"}));
        }
    }
    m.insert("blocks".into(), json!(blocks));
    m.insert("welcome".into(), json!(clean(v["welcome"].as_str().unwrap_or(""), 600)));
    m.insert("midi".into(), json!(v["midi"].as_bool().unwrap_or(false)));
    m.insert("logoAvatars".into(), json!(v["logoAvatars"].as_bool().unwrap_or(true)));
    m.insert("counter".into(), json!(v["counter"].as_str().filter(|x| COUNTERS.contains(x)).unwrap_or("lcd")));
    let s = c.extra.entry("site").or_insert_with(|| json!({}));
    if !s.is_object() {
        *s = json!({});
    }
    s["custom"] = Value::Object(m);
    Ok(())
}

/// The visitor counter: grows with nights, crowds and reputation
pub fn visits(c: &Career) -> u64 {
    let crowds: u64 = c.nights.iter().filter_map(|n| n.extra.get("viewers").and_then(|v| v.as_u64())).sum();
    300 + c.nights.iter().filter(|n| n.state == "done").count() as u64 * 37 + crowds / 3 + super::rep::rep(c) as u64 * 20
}

/// After a night: a post on your site for matches and cups, a vandal in the shoutbox after you
/// beat a rival (Drama on), and the news feed's line
pub fn after_night(c: &mut Career, n: &Night, o: &Outcome) {
    if !matches!(n.kind.as_str(), "match" | "cup" | "lan") {
        return;
    }
    let (us, them) = (o.score[0], o.score[1]);
    let vs = c.clan_name(&n.vs);
    let won = us > them;
    let by = super::story::voice(c, "celery", "lead");
    let star = o.teams[0].iter().filter(|l| !l.id.is_empty()).max_by_key(|l| l.k).map(|l| l.name.clone()).unwrap_or_default();
    let key = if won { "more.site.post.won" } else if us < them { "more.site.post.lost" } else { "more.site.post.tied" };
    post(c, &by, key, json!({"us": us, "them": them, "vs": vs, "map": o.map, "star": star, "viewers": n.extra.get("viewers").cloned().unwrap_or(json!(0))}));
    let lab = super::rivalry::label(c, &n.vs);
    if won && !lab.is_empty() && super::events::on(c, "drama") {
        if let Some(t) = c.players.iter().filter(|p| p.clan == n.vs).max_by_key(|p| p.stats.aggression).map(|p| p.id.clone()) {
            let i = super::events::roll(c, &format!("vandal/{}", n.id)) % 3;
            shout(c, &t, &format!("more.site.vandal.{i}"), json!({"tag": c.clan.tag}), true);
        }
    }
    let me = c.clan.name.clone();
    news(c, if lab.is_empty() { "more.news.result" } else { "more.news.derby" }, json!({"a": me, "b": vs, "us": us, "them": them, "map": o.map}));
}

/// A rival's generated site: theme from its id, its rivalry with you, its looks
pub fn rival_site(c: &Career, clan: &str) -> Value {
    let h = clan.bytes().fold(7u32, |h, b| h.wrapping_mul(31) ^ b as u32);
    json!({"clan": clan, "name": c.clan_name(clan), "theme": THEMES[h as usize % THEMES.len()], "counter": COUNTERS[h as usize % 3], "rivalry": super::rivalry::heat(c, clan), "label": super::rivalry::label(c, clan), "looks": super::looks::rival(c, clan)})
}

pub fn view(c: &Career) -> Value {
    let s = c.extra.get("site").cloned().unwrap_or_else(|| json!({}));
    json!({"posts": s["posts"], "shouts": s["shouts"], "custom": s["custom"], "visits": visits(c), "themes": THEMES, "blocks": BLOCKS, "counters": COUNTERS,
        "forum": c.extra.get("forum").cloned().unwrap_or(json!([])), "news": c.extra.get("news").cloned().unwrap_or(json!([])),
        "rivalSites": c.others.iter().map(|o| rival_site(c, &o.id)).collect::<Vec<_>>()})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn posts_shouts_forum_news_and_the_customizer() {
        let mut c = crate::career::new_career("site1", "cstrike", 1);
        let vs = c.others.first().unwrap().id.clone();
        super::super::rivalry::add(&mut c, &vs, 50, "");
        let n = Night { id: "w2".into(), kind: "match".into(), vs: vs.clone(), ..Default::default() };
        let o = Outcome { score: [16, 11], map: "de_dust2".into(), ..Default::default() };
        after_night(&mut c, &n, &o);
        let v = view(&c);
        assert_eq!(v["posts"].as_array().unwrap().len(), 1);
        assert_eq!(v["shouts"][0]["vandal"], json!(true));
        assert_eq!(v["news"][0]["key"], json!("more.news.derby"));
        forum(&mut c, "claim1", "x", "more.forum.claim.0", json!({}));
        forum(&mut c, "claim1", "y", "more.forum.claim.1", json!({}));
        assert_eq!(view(&c)["forum"][0]["posts"].as_array().unwrap().len(), 2);
        delete(&mut c, "shout", 0).unwrap();
        assert!(delete(&mut c, "shout", 5).is_err());
        // customizer: junk dropped, blocks completed, texts capped
        set_custom(&mut c, &json!({"theme": "neon", "colors": ["#1d3466", "red", "#zzzzzz"], "poses": ["you", "ghost"], "title": "x".repeat(80), "blocks": [{"id": "poll", "on": false}, {"id": "evil"}], "counter": "flames", "midi": true, "image": "../../etc"})).unwrap();
        let cu = &view(&c)["custom"];
        assert_eq!(cu["theme"], json!("camo"));
        assert_eq!(cu["colors"], json!(["#1d3466"]));
        assert_eq!(cu["poses"], json!(["you"]));
        assert_eq!(cu["title"].as_str().unwrap().len(), 32);
        assert_eq!(cu["blocks"][0], json!({"id": "poll", "on": false}));
        assert_eq!(cu["blocks"].as_array().unwrap().len(), BLOCKS.len());
        assert!(cu.get("image").is_none());
        assert_eq!(cu["counter"], json!("flames"));
        assert!(visits(&c) > 300);
    }
}
