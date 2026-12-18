//! The deck's content checks: every event and chatter parses, has its words and can fire, none comes
//! back before its gap, and every answer does what the page says it does.

use super::super::new_career;
use super::super::save::{Career, Line, Night, Outcome, Round};
use super::*;
use std::collections::{BTreeMap, BTreeSet};

fn words(ns: &str) -> Value {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../ui/src/locales/en");
    serde_json::from_str(&std::fs::read_to_string(dir.join(format!("{ns}.json"))).unwrap()).unwrap()
}

/// Placeholders in a text ({{name}})
fn holes(t: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = t;
    while let Some(i) = rest.find("{{") {
        let Some(j) = rest[i..].find("}}") else { break };
        out.push(rest[i + 2..i + j].trim().to_string());
        rest = &rest[i + j + 2..];
    }
    out
}

fn texts_in(v: &Value) -> Vec<String> {
    match v {
        Value::String(s) => vec![s.clone()],
        Value::Object(m) => m.values().flat_map(texts_in).collect(),
        Value::Array(a) => a.iter().flat_map(texts_in).collect(),
        _ => vec![],
    }
}

#[test]
fn the_deck_parses_and_is_the_approved_size() {
    let d = build(include_str!("deck.json")).expect("deck.json parses");
    assert_eq!(d.events.len(), deck().events.len());
    // (CAREER-PLAN.md: about 150 decision events, with the era's own)
    assert!(d.events.len() >= 150, "{} events", d.events.len());
    assert!(d.chatter.len() >= 100, "{} chatter", d.chatter.len());
    let mut ids = BTreeSet::new();
    for e in &d.events {
        assert!(ids.insert(e.spec.id.clone()), "{} twice", e.spec.id);
        assert!(story::choices(&e.spec.id).len() == e.choices.len() || !story::choices(&e.spec.id).is_empty(), "{}", e.spec.id);
    }
    for era in ["ringerNeeded", "disputeFiled", "flashBug", "rosterLock", "pingComplaint", "newConfig", "cafeClosing", "lanMoney"] {
        assert!(ids.contains(era), "the era's {era}");
    }
    let mut chats = BTreeSet::new();
    for c in &d.chatter {
        assert!(chats.insert(c.spec.id.clone()), "chatter {} twice", c.spec.id);
    }
}

#[test]
fn every_event_is_whole_and_its_consequences_are_sound() {
    let lr = words("lockerroom");
    let career = words("career");
    for e in &deck().events {
        let s = &e.spec;
        let id = s.id.as_str();
        assert!(KINDS.contains(&s.kind.as_str()), "{id} kind {}", s.kind);
        assert!(!s.after.is_empty() && s.after.iter().all(|a| AFTER.contains(&a.as_str())), "{id} after");
        assert!(s.years.is_none_or(|(a, b)| (2003..=2007).contains(&a) && a <= b && b <= 2007), "{id} years");
        assert!(SELECTORS.contains(&s.who.as_str()) || npc(&s.who).is_some(), "{id} who {}", s.who);
        assert!(s.with.as_ref().is_none_or(|w| SELECTORS[..23].contains(&w.as_str())), "{id} with: one of your clan's");
        assert!(CHANS.contains(&s.chan.as_str()), "{id} chan");
        assert!((1..=100).contains(&s.chance) && s.gap >= 1 && ["", "season", "career"].contains(&s.once.as_str()), "{id} chance, gap, once");
        assert!((2..=4).contains(&e.choices.len()) && s.default < e.choices.len(), "{id} choices and default");
        assert!(s.uses.iter().all(|u| ARGS.contains(&u.as_str())), "{id} uses");
        let system = s.who == "server" || npc(&s.who).is_some();
        let foreign = ["theirStar", "rival", "kicked"].contains(&s.who.as_str());
        for (k, (ch, spec)) in e.choices.iter().zip(&s.choices).enumerate() {
            assert!((-3..=3).contains(&ch.feel) && (-3..=3).contains(&ch.morale) && (-3..=3).contains(&ch.weight), "{id}.{k} ranges");
            assert!((-2..=2).contains(&ch.team) && (-3..=3).contains(&ch.heat) && (-3..=3).contains(&ch.rep) && ch.fund.abs() <= 150, "{id}.{k} ranges");
            if let Some((r, _, _)) = spec.other.as_ref() {
                assert!(ch.other.is_some(), "{id}.{k} other role {r} isn't one of ROLES");
                assert!(r != "with" || s.with.is_some(), "{id}.{k}: other \"with\" needs `with`");
            }
            assert!(!system || (ch.feel == 0 && ch.morale == 0 && ch.weight == 0 && !ch.sit_out && !ch.start && spec.talk.is_none()), "{id}.{k}: a system voice has nobody to feel or remember");
            assert!(!foreign || (!ch.sit_out && !ch.start && spec.talk.is_none() && ch.morale == 0), "{id}.{k}: someone from another clan");
            if let Some(t) = &spec.talk {
                assert!(TALK.contains(&t.kind.as_str()) && t.w != 0 && !t.note.is_empty() && t.note.len() <= 60, "{id}.{k} talk");
            }
        }
        // the words
        let allowed: BTreeSet<String> = s.uses.iter().cloned().chain(["name", "g"].map(String::from)).chain(s.args.keys().cloned()).chain(if s.with.is_some() { vec!["withName".to_string(), "wg".to_string()] } else { vec![] }).collect();
        let (w, mem, ctx) = if s.text == "old" {
            (&career["events"][id], &career["memories"][id], lr["ctx"][id].clone())
        } else {
            (&lr["ev"][id], &lr["mem"][id], lr["ev"][id]["context"].clone())
        };
        assert!(ctx.as_str().is_some_and(|t| t.len() > 30), "{id}: a context line for a new player");
        let says = w["say"].as_object().unwrap_or_else(|| panic!("{id}: say"));
        assert_eq!(says.keys().filter(|k| !k.ends_with("_f")).count(), s.say, "{id} say lines");
        let chs = w["choices"].as_object().unwrap_or_else(|| panic!("{id}: choices"));
        assert_eq!(chs.len(), e.choices.len(), "{id} choices' words");
        for (k, spec) in s.choices.iter().enumerate() {
            let cw = &chs[&k.to_string()];
            assert!(cw["label"].is_string() && cw["reply"].is_string(), "{id}.{k} label and reply");
            assert_eq!(cw["hint"].is_string(), spec.hint, "{id}.{k} hint");
            if spec.mem != 0 || spec.talk.is_some() {
                assert!(mem[k.to_string()].is_string(), "{id}.{k}: what they remember");
            }
            if spec.other.as_ref().is_some_and(|o| o.2 != 0) {
                assert!(mem[format!("other{k}")].is_string(), "{id}.{k}: what the other one remembers");
            }
            if spec.fund != 0 {
                let label = cw["label"].as_str().unwrap();
                let n = spec.fund.abs().to_string();
                let says_it = label.contains(&format!("${n}")) || ["cost", "pay"].iter().any(|a| label.contains(&format!("{{{{{a}}}}}")) && s.args.get(*a).and_then(|v| v.as_i64()) == Some(spec.fund.abs() as i64));
                assert!(says_it, "{id}.{k}: the label says the money ({label})");
            }
        }
        if s.text != "old" {
            for t in texts_in(w).iter().chain(texts_in(mem).iter()) {
                for h in holes(t) {
                    assert!(allowed.contains(&h), "{id}: {{{{{h}}}}} isn't one of its values ({t})");
                }
            }
        }
    }
    // no words without an event or a chatter
    for (k, _) in lr["ev"].as_object().unwrap() {
        assert!(get(k).is_some_and(|e| e.spec.text != "old"), "lockerroom ev.{k} has no event");
    }
    for (k, _) in lr["chat"].as_object().unwrap() {
        assert!(deck().chatter.iter().any(|c| &c.spec.id == k), "lockerroom chat.{k} has no chatter");
    }
}

#[test]
fn every_chatter_is_whole() {
    let lr = words("lockerroom");
    for ch in &deck().chatter {
        let s = &ch.spec;
        assert!(!s.after.is_empty() && s.after.iter().all(|a| AFTER.contains(&a.as_str())), "{}", s.id);
        assert!((2..=4).contains(&s.speakers.len()) || s.speakers.len() == 1, "{} speakers", s.id);
        assert!(s.speakers.iter().all(|x| SELECTORS.contains(&x.as_str()) || npc(x).is_some()), "{} speakers", s.id);
        assert!(["", "#clan", "#find-a-scrim", "#league"].contains(&s.chan.as_str()), "{} chan", s.id);
        let lines = lr["chat"][&s.id].as_object().unwrap_or_else(|| panic!("chat.{}", s.id));
        assert_eq!(lines.len(), s.speakers.len(), "{}: a line per speaker", s.id);
        let allowed: BTreeSet<String> = s.uses.iter().cloned().chain(["name", "g"].map(String::from)).collect();
        for t in texts_in(&lr["chat"][&s.id]) {
            for h in holes(&t) {
                assert!(allowed.contains(&h), "chat.{}: {{{{{h}}}}}", s.id);
            }
        }
    }
}

#[test]
fn every_effect_and_first_slice_question_has_its_words() {
    let lr = words("lockerroom");
    let all = Choice { feel: 2, morale: -1, weight: 1, other: Some(("with", -1, 0)), fund: -5, sit_out: true, start: true, team: 1, heat: -1, rep: 1 };
    let mut keys: Vec<String> = effects(&all, true).iter().map(|x| x["k"].as_str().unwrap().to_string()).collect();
    keys.extend(["feelUp", "feelDown", "moraleUp", "otherUp", "teamDown", "fundIn", "heatUp", "repDown", "remembersBad"].map(String::from));
    for k in keys.into_iter().filter(|k| k != "hint") {
        assert!(lr["fx"][&k].is_string(), "fx.{k}");
        assert!(lr["fx"][format!("{k}Big")].is_string() || !k.starts_with("feel"), "fx.{k}Big");
    }
    for id in ["scrimStar", "scrimWorst", "move", "poach", "afterWin", "afterLoss", "rivalTaunt", "rivalSalty", "cheat"].iter().chain(super::super::more::OURS) {
        assert!(lr["ctx"][id].is_string(), "ctx.{id}");
    }
    assert!(lr["noAnswer"].is_string() && lr["noAnswerAll"].is_string());
}

// ---- the fuzz: random careers after random nights -----------------------------------------------

struct Rng(u64);

impl Rng {
    fn n(&mut self, m: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % m.max(1)
    }
    fn r(&mut self, lo: i64, hi: i64) -> i64 {
        lo + self.n((hi - lo + 1) as u64) as i64
    }
}

/// Moves a career to a random but possible state: the year and week, the table, the fund,
/// everyone's mood and form, the bench, rivalries, a grudge, a streak
fn shake(c: &mut Career, r: &mut Rng) {
    c.fund = r.r(-60, 420) as i32;
    c.extra.insert("rep".into(), json!(r.r(0, 100)));
    if let Some(s) = c.league.as_mut() {
        s.division = super::super::ladder::DIVISIONS[r.n(4) as usize].to_string();
        for f in s.fixtures.iter_mut() {
            f.score = (f.week < c.week && r.n(10) < 9).then(|| [r.n(17) as u32, r.n(17) as u32]);
        }
    }
    let me = c.clan.id.clone();
    let others: Vec<String> = c.others.iter().map(|o| o.id.clone()).collect();
    for p in c.players.iter_mut() {
        if p.clan == me {
            p.morale = r.r(-5, 5) as i8;
            p.feel = r.r(-5, 5) as i8;
            p.extra.insert("form".into(), json!([r.r(40, 170) as f64 / 100.0]));
            p.extra.insert("benchRun".into(), json!(r.r(0, 4)));
            p.bench = false;
            // (who they are, as other clans' and made players are: any position, other numbers)
            p.pos = super::super::role::POSITIONS[r.n(5) as usize].to_string();
            let shift = |v: u8, r: &mut Rng| (v as i64 + r.r(-15, 15)).clamp(20, 99) as u8;
            p.stats.aim = shift(p.stats.aim, r);
            p.stats.reflexes = shift(p.stats.reflexes, r);
            p.stats.nerve = shift(p.stats.nerve, r);
            p.stats.teamwork = shift(p.stats.teamwork, r);
            p.stats.aggression = shift(p.stats.aggression, r);
            p.memories.truncate(r.n(5) as usize);
        }
        p.extra.remove("grudge");
    }
    // the bench: none, one or two
    let ours: Vec<String> = c.players.iter().filter(|p| p.clan == me).map(|p| p.id.clone()).collect();
    for id in ours.iter().take(r.n(3) as usize) {
        c.player_mut(id).unwrap().bench = true;
    }
    // who calls: you, or one of your bots
    let caller = if r.n(2) == 0 { "you".to_string() } else { ours[r.n(ours.len() as u64) as usize].clone() };
    let _ = super::super::role::set(c, None, None, Some(&caller));
    // rivalries and a grudge
    let mut rivals = Map::new();
    for o in others.iter().take(r.n(4) as usize) {
        rivals.insert(o.clone(), json!({"heat": r.r(0, 100), "w": r.r(0, 5), "l": r.r(0, 5), "streak": 0, "peak": 50, "moments": []}));
    }
    c.extra.insert("rivals".into(), Value::Object(rivals));
    if r.n(3) == 0 {
        if let Some(p) = c.players.iter_mut().filter(|p| p.clan != me).nth(r.n(6) as usize) {
            p.extra.insert("grudge".into(), json!({"clan": me}));
        }
    }
    // the streak: the last few match nights' results
    let run = r.r(-5, 5);
    let mut k = 0;
    for n in c.nights.iter_mut().filter(|n| n.kind == "match") {
        n.state = "next".into();
        n.result = None;
    }
    for n in c.nights.iter_mut().filter(|n| n.kind == "match").take(run.unsigned_abs() as usize + r.n(2) as usize) {
        k += 1;
        let win = if k == 1 && r.n(2) == 0 { run < 0 } else { run > 0 };
        n.state = "done".into();
        n.result = Some(Outcome { score: if win { [16, 10] } else { [10, 16] }, ..Default::default() });
    }
}

fn line(id: &str, name: &str, r: &mut Rng) -> Line {
    let d = r.n(24) as u32;
    Line { id: id.into(), name: name.into(), bot: (id != "you") as u8, k: r.n(32) as u32, d, ok: r.n(7) as u32, od: r.n(7) as u32, clutch: (r.n(4) == 0) as u32 * r.n(3) as u32, tk: (r.n(6) == 0) as u32, k5: (r.n(12) == 0) as u32, hs: r.n(12) as u32, rounds: 26, ..Default::default() }
}

/// A random night of yours and how it went
fn night_of(c: &Career, r: &mut Rng) -> (Night, Outcome) {
    let kind = ["match", "match", "match", "scrim", "cup", "lan"][r.n(6) as usize];
    let vs = c.others[r.n(c.others.len() as u64) as usize].id.clone();
    let n = Night { id: format!("w{}-{}", c.week, r.n(1000)), kind: kind.into(), vs: vs.clone(), map: "de_dust2".into(), ..Default::default() };
    let (us, them) = match r.n(5) {
        0 => (16, r.n(15) as u32),
        1 => (r.n(15) as u32, 16),
        2 => (19, 15),
        3 => (16, 14),
        _ => (r.n(17) as u32, r.n(17) as u32),
    };
    let me = c.clan.id.clone();
    let mut ours: Vec<Line> = c.players.iter().filter(|p| p.clan == me && !p.bench).map(|p| line(&p.id, &p.name, r)).collect();
    if r.n(2) == 0 {
        ours.truncate(4);
        ours.push(line("you", "Player", r));
    }
    let theirs: Vec<Line> = c.players.iter().filter(|p| p.clan == vs).map(|p| line(&p.id, &p.name, r)).collect();
    // the rounds in an order: sometimes the comeback (their first five, then ours)
    let mut log: Vec<Round> = Vec::new();
    let comeback = us > them && r.n(3) == 0 && them >= 5;
    let (mut a, mut b) = (us, them);
    while a + b > 0 {
        let ours_now = if comeback && log.len() < 5 { false } else if b == 0 { true } else if a == 0 { false } else { r.n(2) == 0 };
        if ours_now {
            a -= 1;
        } else {
            b -= 1;
        }
        log.push(Round { w: if ours_now { 0 } else { 1 }, side: "T".into(), ..Default::default() });
    }
    let o = Outcome { score: [us, them], rounds: us + them, overtime: us + them > 30, map: "de_dust2".into(), teams: [ours, theirs], log, ..Default::default() };
    (n, o)
}

fn random_world(seed: u64) -> (Career, Night, Outcome) {
    let mut c = new_career(&format!("c-fz{seed}"), "cstrike", 1);
    let mut r = Rng(seed.wrapping_mul(2654435761).wrapping_add(88172645463325252));
    c.year = 2003 + r.n(5) as u32;
    c.season = if r.n(2) == 0 { "spring" } else { "fall" }.into();
    c.week = 1 + r.n(9) as u32;
    events::set_world(&mut c, "full", &Map::new()).unwrap();
    shake(&mut c, &mut r);
    let (n, o) = night_of(&c, &mut r);
    (c, n, o)
}

/// Every event and every chatter can really happen: across random careers and nights, each one's
/// conditions are true at least once (and someone fits it)
#[test]
fn every_event_and_chatter_can_fire() {
    let mut fired: BTreeMap<String, u32> = BTreeMap::new();
    let mut chat: BTreeMap<String, u32> = BTreeMap::new();
    for seed in 0..5000u64 {
        let (c, n, o) = random_world(seed);
        let f = facts(&c, &n, &o);
        for e in &deck().events {
            if eligible(&c, &n, &o, e, &f, &[]).is_some() {
                *fired.entry(e.spec.id.clone()).or_default() += 1;
            }
        }
        for ch in &deck().chatter {
            if chat_ok(&c, &n, &o, ch, &f).is_some() {
                *chat.entry(ch.spec.id.clone()).or_default() += 1;
            }
        }
    }
    let never: Vec<&str> = deck().events.iter().map(|e| e.spec.id.as_str()).filter(|id| !fired.contains_key(*id)).collect();
    assert!(never.is_empty(), "events that never fire: {never:?}");
    let never: Vec<&str> = deck().chatter.iter().map(|e| e.spec.id.as_str()).filter(|id| !chat.contains_key(*id)).collect();
    assert!(never.is_empty(), "chatter that never fires: {never:?}");
}

/// Seasons of nights with the real deck: no event comes back before its gap, a once-a-season one
/// once a season, at most two questions a night and one that isn't urgent, and a good spread
#[test]
fn no_event_comes_back_too_soon() {
    let mut c = new_career("c-fz-run", "cstrike", 1);
    events::set_world(&mut c, "full", &Map::new()).unwrap();
    events::set(&mut c, "lots", &[]).unwrap();
    let mut r = Rng(0x9e3779b97f4a7c15);
    let mut seen: BTreeMap<String, Vec<(u32, String)>> = BTreeMap::new();
    let mut total = 0;
    for step in 0..400u32 {
        let season = step / 8;
        c.year = 2003 + (season / 2).min(4);
        c.season = if season % 2 == 0 { "spring" } else { "fall" }.into();
        c.week = step % 8 + 1;
        shake(&mut c, &mut r);
        let (n, o) = night_of(&c, &mut r);
        let before = c.events.len();
        let asked = run(&mut c, &n, &o);
        assert_eq!(c.events.len() - before, asked.len());
        assert!(asked.len() <= 2, "{asked:?}");
        assert!(asked.iter().filter(|id| !get(id).unwrap().spec.urgent).count() <= 1, "{asked:?}");
        for id in &asked {
            seen.entry(id.clone()).or_default().push((events::abs_week(&c), format!("{}-{}", c.year, c.season)));
        }
        total += asked.len();
        // (answered at once, like a player would)
        for i in 0..c.events.len() {
            if c.events[i].answer.is_none() {
                let chs = story::choices(&c.events[i].id);
                let mut k = r.n(chs.len() as u64) as usize;
                // (what the fund can't pay is refused: the first one it can, like the page offers)
                if !affordable(&c, &chs[k]) {
                    k = chs.iter().position(|ch| affordable(&c, ch)).expect("one answer costs nothing");
                }
                story::answer(&mut c, i, k).unwrap();
            }
        }
    }
    for (id, when) in &seen {
        let e = get(id).unwrap();
        for w in when.windows(2) {
            assert!(w[1].0 >= w[0].0 + e.spec.gap, "{id} came back after {} weeks (gap {})", w[1].0 - w[0].0, e.spec.gap);
            assert!(e.spec.once != "season" || w[0].1 != w[1].1, "{id} twice in {}", w[0].1);
        }
        assert!(e.spec.once != "career" || when.len() == 1, "{id} more than once a career");
    }
    // (events about the same thing share their gap)
    let mut groups: BTreeMap<String, Vec<u32>> = BTreeMap::new();
    for (id, when) in &seen {
        let e = get(id).unwrap();
        if !e.spec.group.is_empty() {
            groups.entry(e.spec.group.clone()).or_default().extend(when.iter().map(|w| w.0));
        }
    }
    for (g, mut weeks) in groups {
        weeks.sort();
        let gap = deck().events.iter().filter(|e| e.spec.group == g).map(|e| e.spec.gap).min().unwrap_or(1);
        assert!(weeks.windows(2).all(|w| w[1] >= w[0] + gap), "group {g}: {weeks:?}");
    }
    // (a spread: many different ones, none taking over)
    assert!(seen.len() >= deck().events.len() / 3, "{} different of {}", seen.len(), deck().events.len());
    let most = seen.values().map(|v| v.len()).max().unwrap_or(0);
    assert!(most * 4 <= total.max(1), "one event took {most} of {total}");
}

#[test]
fn an_answer_does_what_the_page_says() {
    let (mut c, n, o) = random_world(7);
    // (enough in the fund to pay it: what it can't pay is refused, U-014)
    c.fund = c.fund.max(15);
    let fund = c.fund;
    // the café's overnight session: money out, they like you more and remember it
    let e = get("cafeClosing").unwrap();
    let who = c.players.iter().find(|p| p.clan == c.clan.id).unwrap().clone();
    let pick = Pick { id: who.id.clone(), name: who.name.clone(), g: "m".into(), clan: c.clan.id.clone() };
    ask(&mut c, &n, &o, e, &pick, None);
    let i = c.events.len() - 1;
    let feel = c.player(&who.id).unwrap().feel;
    story::answer(&mut c, i, 0).unwrap();
    assert_eq!(c.fund, fund - 15);
    assert_eq!(c.player(&who.id).unwrap().feel, (feel + 2).clamp(-5, 5));
    assert!(c.player(&who.id).unwrap().memories.iter().any(|m| m.key == "lockerroom:mem.cafeClosing.0"));
    assert!(c.messages.iter().any(|m| m.key == "lockerroom:ev.cafeClosing.choices.0.reply" && m.who == who.id));
    // a server's question: the reputation and the rivalry
    let rep = super::super::rep::rep(&c);
    let heat = super::super::rivalry::heat(&c, &n.vs);
    let e = get("disputeFiled").unwrap();
    ask(&mut c, &n, &o, e, &Pick { id: "*".into(), name: String::new(), g: "m".into(), clan: String::new() }, None);
    let i = c.events.len() - 1;
    assert_eq!(c.events[i].chan, "#league");
    story::answer(&mut c, i, 1).unwrap();
    assert_eq!(super::super::rep::rep(&c), (rep - 4).clamp(0, 100));
    assert_eq!(super::super::rivalry::heat(&c, &n.vs), (heat + 10).min(100));
    // the whole clan's morale
    let before: Vec<i8> = c.players.iter().filter(|p| p.clan == c.clan.id).map(|p| p.morale).collect();
    let e = get("disputeFiled").unwrap();
    st_mut(&mut c).remove("disputeFiled");
    ask(&mut c, &n, &o, e, &Pick { id: "*".into(), name: String::new(), g: "m".into(), clan: String::new() }, None);
    let i = c.events.len() - 1;
    story::answer(&mut c, i, 1).unwrap();
    let after: Vec<i8> = c.players.iter().filter(|p| p.clan == c.clan.id).map(|p| p.morale).collect();
    assert!(after.iter().zip(&before).all(|(a, b)| *a == (*b + 1).clamp(-5, 5)), "{before:?} -> {after:?}");
}

#[test]
fn an_unanswered_question_takes_its_default_and_never_blocks() {
    let (mut c, n, o) = random_world(11);
    let me = c.clan.id.clone();
    let who = c.players.iter().find(|p| p.clan == c.clan.id).unwrap().clone();
    let e = get("newConfig").unwrap();
    ask(&mut c, &n, &o, e, &Pick { id: who.id.clone(), name: who.name.clone(), g: "m".into(), clan: me.clone() }, None);
    assert_eq!(story::waiting(&c), 1);
    super::super::more::default_answers(&mut c);
    assert_eq!(story::waiting(&c), 0);
    let ev = c.events.last().unwrap();
    assert_eq!(ev.answer, Some(e.spec.default));
    assert!(c.messages.iter().any(|m| m.key == "lockerroom:noAnswer"));
    // (the page knows the default and what each answer does)
    ask(&mut c, &n, &o, get("lanMoney").unwrap(), &Pick { id: who.id.clone(), name: who.name.clone(), g: "m".into(), clan: me.clone() }, None);
    let v = view(&c);
    let p = v["pending"].as_array().unwrap().last().unwrap().clone();
    assert_eq!(p["id"], "lanMoney");
    assert_eq!(p["default"], 1);
    assert_eq!(p["ctx"], "lockerroom:ev.lanMoney.context");
    assert_eq!(p["key"], "lockerroom:ev.lanMoney");
    assert_eq!(p["fx"][0][0], json!({"k": "teamUp"}));
    assert_eq!(p["fx"][0][1], json!({"k": "fundOut", "n": 60}));
}

#[test]
fn the_first_deck_still_reads_whats_true_in_the_clan() {
    // (Slice 4's test, on the data deck: Nap at the bottom of his morale is late; Ethan on the
    // bench wants a start; both change the next match, so both come at once)
    let mut c = new_career("c-deck", "cstrike", 1);
    c.week = 4;
    let n = Night { id: "w3".into(), kind: "match".into(), vs: "ns".into(), ..Default::default() };
    let mut o = Outcome { score: [16, 8], ..Default::default() };
    o.teams[0] = vec![Line { id: "leek".into(), name: "Leek".into(), k: 28, d: 8, ok: 4, rounds: 24, ..Default::default() }];
    for p in c.players.iter_mut() {
        p.morale = 0;
    }
    c.player_mut("nap").unwrap().morale = -3;
    c.player_mut("ethan").unwrap().morale = -1;
    run(&mut c, &n, &o);
    // (both change the next match, so both come first, in the deck's seeded order; Ethan's is the
    // first deck's "bench" or the people batch's "benchVsCold", both a start for him)
    let bench = |id: &str| id == "bench" || id == "benchVsCold";
    let late = c.events.iter().find(|e| e.id == "late").expect("late");
    assert_eq!((late.who.as_str(), late.chan.as_str()), ("nap", "nap"), "a private message");
    assert!(c.events.iter().any(|e| bench(&e.id) && e.who == "ethan"), "{:?}", c.events.iter().map(|e| &e.id).collect::<Vec<_>>());
    assert_eq!(c.events.len(), 2, "two at most, both about the next match");
    // not again within four weeks
    c.events.clear();
    c.week = 5;
    run(&mut c, &n, &o);
    assert!(!c.events.iter().any(|e| e.id == "late" || e.id == "bench"));
    // a promised start puts Ethan in and the coldest starter out
    c.events.clear();
    c.week = 9;
    c.player_mut("squishy").unwrap().extra.insert("form".into(), json!([0.3]));
    // (bench again after its gap; asked here directly: other urgent questions may take the night's two slots)
    let f = facts(&c, &n, &o);
    let ev = get("bench").unwrap();
    let (who, _) = eligible(&c, &n, &o, ev, &f, &[]).expect("bench can come again after four weeks");
    assert_eq!(who.id, "ethan");
    ask(&mut c, &n, &o, ev, &who, None);
    let i = c.events.len() - 1;
    story::answer(&mut c, i, 0).unwrap();
    assert!(!c.player("ethan").unwrap().bench);
    assert!(c.player("squishy").unwrap().bench);
}

#[test]
fn chatter_is_said_by_its_speakers() {
    let (mut c, n, o) = random_world(3);
    events::set(&mut c, "lots", &[]).unwrap();
    let f = facts(&c, &n, &o);
    let ch = deck().chatter.iter().find(|x| chat_ok(&c, &n, &o, x, &f).is_some()).expect("some chatter fits");
    let who = chat_ok(&c, &n, &o, ch, &f).unwrap();
    // (said for sure: the chance aside)
    let before = c.messages.len();
    for (i, p) in who.iter().enumerate() {
        story::say(&mut c, "#clan", &p.id, &format!("lockerroom:chat.{}.{i}", ch.spec.id), json!({"name": p.name}), &n.id);
    }
    assert_eq!(c.messages.len() - before, ch.spec.speakers.len());
    // a selector twice is the same person; two different ones are two people when there are
    if let [a, b, ..] = ch.spec.speakers.as_slice() {
        if a == b {
            assert_eq!(who[0], who[1]);
        }
    }
    // and through the deck: at most one conversation on Normal
    events::set(&mut c, "normal", &[]).unwrap();
    let said = chatter(&mut c, &n, &o, &f);
    assert!(said.len() <= 1);
}

#[test]
fn conditions_parse_and_hold() {
    assert_eq!(Cond::parse("fund<60").unwrap(), Cond { fact: "fund".into(), op: "<", value: 60 });
    assert_eq!(Cond::parse("!won").unwrap(), Cond { fact: "won".into(), op: "==", value: 0 });
    assert_eq!(Cond::parse("who.trait.lurker").unwrap().op, "!=");
    assert!(Cond::parse("who.morale<=-2").unwrap().holds(-3));
    assert!(Cond::parse("lock>=0").unwrap().holds(0));
    assert!(Cond::parse("nonsense>3").is_err());
    assert!(Cond::parse("who.pos.sniper").is_err());
    assert!(Cond::parse("fund<lots").is_err());
    // the night's facts
    let (c, n, mut o) = random_world(5);
    o.score = [16, 14];
    o.log = (0..30).map(|i| Round { w: if i < 5 { 1 } else if i < 21 { 0 } else { 1 }, ..Default::default() }).collect();
    let f = facts(&c, &n, &o);
    assert_eq!((f["won"], f["margin"], f["close"], f["comeback"]), (1, 2, 1, 1));
}

#[test]
fn a_choice_about_someone_else_reaches_them() {
    let (mut c, n, o) = random_world(13);
    let me = c.clan.id.clone();
    let ids: Vec<String> = c.players.iter().filter(|p| p.clan == me).map(|p| p.id.clone()).take(2).collect();
    let pick = |id: &str, c: &Career| {
        let p = c.player(id).unwrap();
        Pick { id: p.id.clone(), name: p.name.clone(), g: "m".into(), clan: p.clan.clone() }
    };
    let (a, b) = (pick(&ids[0], &c), pick(&ids[1], &c));
    // tkApology's first answer: the one who walked into the spray (`with`) likes you more and remembers it
    ask(&mut c, &n, &o, get("tkApology").unwrap(), &a, Some(&b));
    let i = c.events.len() - 1;
    assert_eq!(c.events[i].args["withId"], json!(b.id));
    assert_eq!(c.events[i].args["withName"], json!(b.name));
    let feel = c.player(&b.id).unwrap().feel;
    story::answer(&mut c, i, 0).unwrap();
    assert_eq!(c.player(&b.id).unwrap().feel, (feel + 1).clamp(-5, 5));
    assert!(c.player(&b.id).unwrap().memories.iter().any(|m| m.key == "lockerroom:mem.tkApology.other0"));
    // (and the page names them in what the answer does)
    ask(&mut c, &n, &o, get("tkApology").unwrap(), &a, Some(&b));
    let v = view(&c);
    let p = v["pending"].as_array().unwrap().last().unwrap().clone();
    assert!(p["fx"][2].as_array().unwrap().iter().any(|x| x["k"] == "otherDown" && x["who"] == json!(b.name)), "{p}");
}

/// C-019: with nobody on the bench, "late" isn't asked (its ringer answer benches the asker), and a
/// "sits out" answer elsewhere says the player still plays instead of promising the bench
#[test]
fn sitting_out_needs_a_bench() {
    let mut c = new_career("c-nobench", "cstrike", 1);
    c.week = 4;
    let me = c.clan.id.clone();
    for p in c.players.iter_mut().filter(|p| p.clan == me) {
        p.bench = false;
        p.morale = 0;
    }
    c.player_mut("nap").unwrap().morale = -3;
    let n = Night { id: "w3".into(), kind: "match".into(), vs: "ns".into(), ..Default::default() };
    let mut o = Outcome { score: [16, 8], ..Default::default() };
    o.teams[0] = vec![Line { id: "leek".into(), name: "Leek".into(), k: 28, d: 8, ok: 4, rounds: 24, ..Default::default() }];
    run(&mut c, &n, &o);
    assert!(!c.events.iter().any(|e| e.id == "late"), "{:?}", c.events.iter().map(|e| &e.id).collect::<Vec<_>>());
    c.events.clear();
    c.events.push(Event { id: "move".into(), who: "squishy".into(), chan: "squishy".into(), ..Default::default() });
    let v = view(&c);
    let fx = &v["pending"][0]["fx"][1];
    assert!(fx.as_array().unwrap().iter().any(|x| x["k"] == "sitOutNoBench"), "{v}");
    assert!(!fx.as_array().unwrap().iter().any(|x| x["k"] == "sitOut"), "{v}");
    // with a bench player it's the bench that plays
    c.player_mut("ethan").unwrap().bench = true;
    let v = view(&c);
    assert!(v["pending"][0]["fx"][1].as_array().unwrap().iter().any(|x| x["k"] == "sitOut"), "{v}");
}

/// C-020: questions asked after the night your season ended are marked `off` ("next season"
/// wording); while a match night is still to come they aren't
#[test]
fn questions_after_your_season_ends_say_next_season() {
    let mut c = new_career("c-seasonover", "cstrike", 1);
    let me = c.clan.id.clone();
    c.events.push(Event { id: "warmupRoutine".into(), who: "nap".into(), chan: "#clan".into(), night: "semi".into(), ..Default::default() });
    // a league week still to play: as it was
    assert!(season_left(&c));
    season_over_words(&mut c, "semi");
    assert!(c.events[0].args.get("off").is_none());
    // every match night played, the semifinal lost
    for n in c.nights.iter_mut().filter(|n| n.kind == "match") {
        n.state = "done".into();
    }
    let s = c.league.as_mut().unwrap();
    for f in s.fixtures.iter_mut() {
        f.score = Some([13, 5]);
    }
    s.fixtures.push(super::super::league::Fixture { week: 9, stage: "semi".into(), a: me.clone(), b: "x".into(), score: Some([8, 13]), ..Default::default() });
    assert!(!season_left(&c));
    season_over_words(&mut c, "semi");
    assert_eq!(c.events[0].args.get("off"), Some(&json!(true)));
    // a semifinal won: the final is still to come
    let s = c.league.as_mut().unwrap();
    s.fixtures.last_mut().unwrap().score = Some([13, 8]);
    assert!(season_left(&c));
}

/// C-024: a Locker room answer that spends the fund is a line in the fund's ledger, with its words
#[test]
fn fund_answers_are_in_the_ledger() {
    let mut c = new_career("c-ledger", "cstrike", 1);
    let k = story::choices("dues").iter().position(|x| x.fund < 0).expect("dues has a spend");
    let spend = story::choices("dues")[k].fund;
    c.events.push(Event { id: "dues".into(), who: "leek".into(), chan: "#clan".into(), ..Default::default() });
    let before = c.fund;
    story::answer(&mut c, 0, k).unwrap();
    assert_eq!(c.fund, before + spend);
    let l = c.extra["ledger"].as_array().unwrap().last().unwrap().clone();
    assert_eq!(l["lines"][0]["key"], "more.money.locker", "{l}");
    assert_eq!(l["lines"][0]["amount"], json!(spend));
    assert_eq!(l["lines"][0]["label"], json!(format!("{}.choices.{k}.label", story::ekey("dues"))));
    assert_eq!(l["fund"], json!(c.fund));
}
