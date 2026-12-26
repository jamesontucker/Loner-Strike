//! The coach during and after a night (CAREER-PLAN.md 2.7 and the overlay's Career view; v5
//! mockup 12-result's "Coach's notes" map):
//!
//! - **Half-time notes**: when the night so far (career_live.json: your game or the hidden server)
//!   has a whole first half, the coach reads that half (coach::half_notes: the money, deaths and
//!   where, trades, their sites, your plans) and keeps three notes on the night (extra "half"),
//!   once. The overlay, the phone page and the match page show them for the second half.
//! - **His own words**: with AI Conversation on, `POST /api/career/:id/coach-say {night, half}` has
//!   the local model say each note in a line, from the note's plain facts and nothing else; the
//!   written note stays as it is when the model isn't up, is slow, or writes something filtered.
//! - **The coach's map**: `GET /api/career/:id/coach-map/:night`: the map picture's frame, every
//!   death and kill of the night, and a pin for each note about a place, in the picture's
//!   pixels (the page draws them over `/api/tools/overview/<map>/preview.png?style=game&orient=north&marks=bomb,rescue&background=black`: the live map's look, not the green).

use super::save::{Career, Night, Note};
use super::{blocking, coach, err, forbidden, load, load_open, night, ok, ours, save, Reply, Shared, LOCK};
use crate::panel_api::from_panel;
use axum::extract::{Path as UrlPath, State};
use axum::http::HeaderMap;
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};

/// Where a night's half-time notes are kept (the night's extra)
pub const KEY: &str = "half";

/// The night's half-time notes once its first half is in (true: new ones were made). `live` is
/// career_live.json's text, `id` the night's match id.
pub fn take(st: &Shared, c: &mut Career, n: &Night, live: &str, id: &str) -> bool {
    if done(n, id) {
        return false;
    }
    let map = night::parse_live(live, id).and_then(|v| v["map"].as_str().map(String::from)).unwrap_or_else(|| n.map.clone());
    let nav = st.game().and_then(|g| super::coach_nav(&g, &map));
    let places = |p: [i32; 3]| crate::tools::health::place_at(nav.as_ref(), [p[0] as f32, p[1] as f32, p[2] as f32]);
    take_with(c, n, live, id, &places)
}

/// Whether this try of the night has its half-time notes already
fn done(n: &Night, id: &str) -> bool {
    n.extra.get(KEY).is_some_and(|h| h["match"].as_str() == Some(id))
}

/// `take` with the map's place names given
pub fn take_with(c: &mut Career, n: &Night, live: &str, id: &str, places: coach::Places) -> bool {
    if done(n, id) {
        return false;
    }
    let Some(v) = night::parse_live(live, id) else { return false };
    let max = v["maxrounds"].as_u64().unwrap_or(n.maxrounds as u64).max(2) as usize;
    let half = max / 2;
    let Some(mut o) = night::parse_so_far(live, id, c, n) else { return false };
    if o.resumed_at > 0 {
        if let Some(before) = &n.so_far {
            o = night::merge(before, &o, o.resumed_at);
        }
    }
    // (the whole first half, and not the night's end: a scrim that plays all its rounds has a half too)
    if o.log.len() < half || o.log.len() >= max {
        return false;
    }
    let notes = coach::half_notes(&o, half, &ours(c, n), places, None);
    let first: Vec<_> = o.log.iter().take(half).collect();
    let score = [first.iter().filter(|r| r.w == 0).count(), first.iter().filter(|r| r.w == 1).count()];
    if let Some(nn) = c.night_mut(&n.id) {
        nn.extra.insert(KEY.into(), json!({"match": id, "round": half, "score": score, "map": o.map, "notes": notes}));
        return true;
    }
    false
}

/// A night's half-time notes (none before its first half is in)
pub fn notes_of(n: &Night) -> Vec<Note> {
    n.extra.get(KEY).and_then(|h| serde_json::from_value(h["notes"].clone()).ok()).unwrap_or_default()
}

/// The language words kept from before are in (a note's `said_lang`; none: English)
fn said_lang(l: &str) -> &str {
    if l.is_empty() {
        "en"
    } else {
        l
    }
}

/// Whether words the coach said before, in `lang`, show now: only in the language he speaks now
/// (the app's, when the model writes it). Otherwise the written note goes, in the app's language.
fn said_fits(lang: &str, now: Option<&str>) -> bool {
    now.is_some_and(|n| crate::smartchat::lang::code(said_lang(lang)) == crate::smartchat::lang::code(n))
}

/// The career as the page gets it (mod.rs view), its coach's notes without words he said in another
/// language than the one he speaks now (the app's, when AI Conversation's model writes it): the
/// written note shows instead, translated, and the page asks him again
pub fn hide_other_words(career: &mut Value) {
    hide_other_words_in(career, crate::smartchat::coach_lang().as_deref());
}

fn hide_other_words_in(career: &mut Value, now: Option<&str>) {
    let Some(nights) = career.get_mut("nights").and_then(Value::as_array_mut) else { return };
    for n in nights.iter_mut() {
        for list in ["/result/coach", "/half/notes"] {
            for x in n.pointer_mut(list).and_then(Value::as_array_mut).into_iter().flatten() {
                let fits = x.get("said").is_none() || said_fits(x["said_lang"].as_str().unwrap_or(""), now);
                if let (false, Some(o)) = (fits, x.as_object_mut()) {
                    o.remove("said");
                    o.remove("said_lang");
                }
            }
        }
    }
}

/// The coach says a note in his own words (AI Conversation), from its plain facts, in `lang`; None
/// without the model, when it's slow or its line was filtered
fn said(c: &Career, n: &Note, half: bool, lang: &str) -> Option<String> {
    if n.plain.is_empty() || !crate::smartchat::ready_for_talk() {
        return None;
    }
    let ask = match (half, n.kind.as_str()) {
        (true, "keep") => "half-time. what's working?",
        (true, "cost") => "half-time. what's killing us?",
        (true, _) => "half-time. what do we change?",
        (false, "keep") => "what did we do right tonight?",
        (false, "cost") => "what cost us tonight?",
        (false, _) => "what do we do next time?",
    };
    let r = crate::smartchat::reply::ReplyReq {
        bot: "Coach".into(),
        persona: "f".into(),
        mood: "normal".into(),
        kind: "reply".into(),
        message: ask.into(),
        human: "you".into(),
        context: json!({"place": if half { "the clan's voice chat at half-time" } else { "the clan's IRC channel, after a match" }, "clan": c.clan.name}).as_object().cloned().unwrap_or_default(),
        traits: "the clan's coach: plain, short, only what happened, one line".into(),
        relation: "clanmate".into(),
        events: vec![crate::smartchat::reply::plain(&n.plain, 160)],
        rude: false,
        lobby: "normal".into(),
        // (the coach answers in the app's language: coach_talks)
        lang: lang.to_string(),
        ..Default::default()
    }
    .tidy();
    crate::smartchat::reply_now(&r).map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub struct SayReq {
    night: String,
    /// the half-time notes (else the night's result)
    half: bool,
}

/// The coach's notes for a night (or its half) in his own words, when AI Conversation is on; each
/// note keeps its written words otherwise. Saved with the night, so it's asked once.
pub async fn api_say(State(st): State<Shared>, UrlPath(id): UrlPath<String>, headers: HeaderMap, Json(req): Json<SayReq>) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    let _ = st;
    blocking(move || {
        // (the model is asked outside the lock: a few seconds a note)
        let c = match load(&id) {
            Ok(c) => c,
            Err(e) => return err(e),
        };
        let Some(n) = c.night(&req.night).cloned() else { return err(crate::i18n::Msg::new("career.noSuchNight", "That night isn't in the career.").en()) };
        let notes = if req.half { notes_of(&n) } else { n.result.as_ref().map(|o| o.coach.clone()).unwrap_or_default() };
        // (words he said before only in the language he speaks now; none when the model is off or
        // doesn't write the app's language: each note keeps its written words, translated)
        let lang = crate::smartchat::coach_talks();
        let now = lang.as_deref();
        let words: Vec<Option<String>> = notes.iter().map(|x| x.said.clone().filter(|_| said_fits(&x.said_lang, now)).or_else(|| now.and_then(|l| said(&c, x, req.half, l)))).collect();
        let lang = lang.unwrap_or_default();
        let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut c = match load_open(&id) {
            Ok(c) => c,
            Err(e) => return err(e),
        };
        let Some(nn) = c.night_mut(&req.night) else { return err(crate::i18n::Msg::new("career.noSuchNight", "That night isn't in the career.").en()) };
        let said_any = words.iter().any(|w| w.is_some());
        if req.half {
            if let Some(h) = nn.extra.get_mut(KEY) {
                if let Some(list) = h["notes"].as_array_mut() {
                    for (x, w) in list.iter_mut().zip(&words) {
                        if let Some(w) = w {
                            x["said"] = json!(w);
                            x["said_lang"] = json!(lang);
                        }
                    }
                }
            }
        } else if let Some(o) = nn.result.as_mut() {
            for (x, w) in o.coach.iter_mut().zip(&words) {
                if w.is_some() {
                    x.said = w.clone();
                    x.said_lang = lang.clone();
                }
            }
        }
        if said_any {
            if let Err(e) = save::save_to(&save::dir(&c.id), &c) {
                return err(e);
            }
        }
        ok(json!({"ok": true, "said": words, "talk": crate::smartchat::ready_for_talk()}))
    })
    .await
}

/// The coach's map for a night: the picture's frame, the night's deaths and kills, the notes'
/// pins, all in the picture's pixels (1024 x 768), and the picture's address
pub async fn api_map(State(st): State<Shared>, UrlPath((id, night_id)): UrlPath<(String, String)>, headers: HeaderMap) -> Reply {
    if !from_panel(&headers) {
        return forbidden();
    }
    blocking(move || {
        let c = match load(&id) {
            Ok(c) => c,
            Err(e) => return err(e),
        };
        let Some(n) = c.night(&night_id).cloned() else { return err(crate::i18n::Msg::new("career.noSuchNight", "That night isn't in the career.").en()) };
        let Some(o) = n.result.as_ref() else { return err(crate::i18n::Msg::new("career.noSuchNight", "That night isn't in the career.").en()) };
        let map = if o.map.is_empty() { n.map.clone() } else { o.map.clone() };
        let no_map = || err(crate::i18n::Msg::new("career.coachNoMap", "The coach's map needs the map in your game.").en());
        let Some(g) = st.game() else { return no_map() };
        let Some(mf) = crate::tools::mapinfo::locate(&g, &map) else { return no_map() };
        let opts = crate::tools::overview::coach_options();
        let frame = match crate::tools::overview::frame_for(&mf, &opts) {
            Ok(f) => f,
            Err(_) => return no_map(),
        };
        let px = |p: &Value| -> Value {
            let (x, y) = frame.to_pixel(p[0].as_f64().unwrap_or(0.0) as f32, p[1].as_f64().unwrap_or(0.0) as f32);
            json!([(x * 10.0).round() / 10.0, (y * 10.0).round() / 10.0])
        };
        let (dots, pins) = coach::map_points(o, &ours(&c, &n));
        let dots: Vec<Value> = dots.into_iter().map(|mut d| {
            d["fell"] = px(&d["fell"]);
            d["at"] = px(&d["at"]);
            d
        }).collect();
        let pins: Vec<Value> = pins.into_iter().map(|mut p| {
            p["at"] = px(&p["at"]);
            p
        }).collect();
        let picture = format!("/api/tools/overview/{map}/preview.png?{}", crate::tools::overview::COACH_QUERY);
        ok(json!({"ok": true, "map": map, "w": crate::tools::overview::WIDTH, "h": crate::tools::overview::HEIGHT, "picture": picture, "dots": dots, "pins": pins}))
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::super::new_career;
    use super::*;

    /// A night's live file after `rounds` rounds of an MR`max/2`
    fn live(id: &str, rounds: u32, max: u32) -> String {
        let log: Vec<Value> = (0..rounds).map(|i| json!({"w": if i % 3 == 0 { 1 } else { 0 }, "side": "CT", "buy": [0, 0]})).collect();
        let kills: Vec<Value> = (0..rounds).map(|i| json!([i, 20.0, "Kevin", "Vex", 0, 0, 0, 100, 50, 0, 0, "ak47"])).collect();
        json!({"id": id, "complete": 0, "map": "de_dust2", "rounds": rounds, "maxrounds": max, "half": if rounds >= max / 2 { 2 } else { 1 }, "score": [0, 0],
               "teams": [{"players": [{"name": "Vex", "bot": 1}, {"name": "Sable", "bot": 1}]}, {"players": [{"name": "Kevin", "bot": 1}]}], "log": log, "kills": kills})
        .to_string()
    }

    #[test]
    fn half_time_notes_come_once_the_first_half_is_in() {
        let none = |_: [i32; 3]| String::new();
        let mut c = new_career("c-half", "cstrike", 1);
        let n = c.night("w1").unwrap().clone();
        let id = night::match_id(&c, &n);
        // (the first half isn't over: nothing yet)
        assert!(!take_with(&mut c, &n, &live(&id, 10, 24), &id, &none));
        assert!(notes_of(c.night("w1").unwrap()).is_empty());
        // (the half is in: three notes at most, about rounds of the first half only)
        assert!(take_with(&mut c, &n, &live(&id, 13, 24), &id, &none));
        let n2 = c.night("w1").unwrap().clone();
        let notes = notes_of(&n2);
        assert!(!notes.is_empty() && notes.len() <= 3, "{notes:?}");
        assert!(notes.iter().all(|x| x.rounds.iter().all(|r| *r <= 12)), "{notes:?}");
        assert_eq!(n2.extra[KEY]["round"], 12);
        assert_eq!(n2.extra[KEY]["score"], json!([8, 4]));
        // (once: a later round doesn't make them again)
        assert!(!take_with(&mut c, &n2, &live(&id, 15, 24), &id, &none));
        // (another night's file is not this night's)
        let mut c2 = new_career("c-half2", "cstrike", 1);
        assert!(!take_with(&mut c2, &n, &live("other", 13, 24), &id, &none));
    }

    #[test]
    fn without_the_model_the_coach_keeps_his_written_words() {
        let c = new_career("c-said", "cstrike", 1);
        let n = Note { kind: "cost".into(), plain: "we lost 3 rounds 5v3".into(), ..Default::default() };
        // (AI Conversation isn't on in tests)
        assert_eq!(said(&c, &n, true, "en"), None);
        assert_eq!(said(&c, &Note::default(), false, "de"), None);
    }

    /// Words the coach said in one language never show in another: a German app whose model doesn't
    /// write German (Light) shows the written notes, translated, not English he said before; words
    /// from before 2.0.1 (no language kept) count as English
    #[test]
    fn the_coachs_words_show_only_in_the_language_he_speaks_now() {
        assert!(said_fits("de", Some("de")));
        assert!(said_fits("uk", Some("ua")));
        assert!(said_fits("", Some("en")));
        assert!(!said_fits("", Some("de")));
        assert!(!said_fits("en", Some("de")));
        assert!(!said_fits("en", None));
        assert!(!said_fits("de", None));
        let note = |said: Option<&str>, lang: &str| json!({"kind": "cost", "key": "coach.x", "args": {}, "rounds": [], "said": said, "said_lang": lang});
        let mut career = json!({"nights": [
            {"id": "w1", "result": {"coach": [note(Some("we lost the eco"), "en"), note(Some("wir haben den Eco verloren"), "de"), {"kind": "keep", "key": "coach.y", "args": {}, "rounds": []}]}},
            {"id": "w2", "half": {"notes": [note(Some("old words"), "")]}}
        ]});
        // (German now: the English words go, the German stay, a note without words stays as it is)
        let mut de = career.clone();
        hide_other_words_in(&mut de, Some("de"));
        let coach = &de["nights"][0]["result"]["coach"];
        assert!(coach[0].get("said").is_none() && coach[0].get("said_lang").is_none(), "{coach}");
        assert_eq!(coach[1]["said"], "wir haben den Eco verloren");
        assert_eq!(coach[2]["key"], "coach.y");
        assert!(de["nights"][1]["half"]["notes"][0].get("said").is_none());
        // (no model, or one that doesn't write the app's language: no words at all, the written notes)
        let mut off = career.clone();
        hide_other_words_in(&mut off, None);
        assert!(off["nights"][0]["result"]["coach"].as_array().unwrap().iter().all(|x| x.get("said").is_none()));
        // (English now: English words and words from before stay)
        hide_other_words_in(&mut career, Some("en"));
        assert_eq!(career["nights"][0]["result"]["coach"][0]["said"], "we lost the eco");
        assert!(career["nights"][0]["result"]["coach"][1].get("said").is_none());
        assert_eq!(career["nights"][1]["half"]["notes"][0]["said"], "old words");
        // (a note keeps its language in the career file, and one from before reads without it)
        let n: Note = serde_json::from_value(json!({"kind": "cost", "key": "k", "said": "x"})).unwrap();
        assert_eq!((n.said.as_deref(), n.said_lang.as_str()), (Some("x"), ""));
        let n2 = Note { said: Some("y".into()), said_lang: "de".into(), ..Default::default() };
        assert_eq!(serde_json::to_value(&n2).unwrap()["said_lang"], "de");
    }
}
