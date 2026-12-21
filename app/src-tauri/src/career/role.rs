//! Your role (CAREER-PLAN.md 9.3): three separate things.
//!
//! 1. **Running the clan**: always you. Captain (you play) or Coach (you don't: your
//!    five are bots, the bench in your place, and you watch or skip the nights).
//! 2. **Your starting position**: entry, AWPer, lurker, support or anchor; it can change between
//!    nights. The brain gives you a group of that kind in each plan (bot_ls_you_kind) and fills the
//!    rest with bots.
//! 3. **Who calls**: you, or one of your four as the in-game leader. A bot caller picks how plans
//!    finish, tells you your spot at the start of each round ("Mara: you hold bombsite b") and
//!    calls the rotation on CT. You can suggest a plan in chat ("how about rush b": he may say no,
//!    by how much he trusts you) or overrule him ("lets do rush b": it wins, and he remembers).
//!
//! The record: each round, whether you went where he sent you (gm_scrim's "you", from the brain's ls_you:
//! yes as soon as you're on your part - at its end or a hold, or on its way there, a long part's doors
//! included - no only when you had 20 s from his call, alive, and weren't; a call a CT rotation took over
//! before then, or one you died before, isn't judged; a call said again in the round is the one call),
//! and the night's suggestions, the ones taken, and overrules. After the night the caller reacts:
//! sent somewhere and ignored three times or more, he's annoyed (-1) and says so; followed in most
//! rounds (at least five judged), he's pleased (+1); two overrules or more, he remembers (-1).
//!
//! State: the career's extra "role" {kind, pos, caller} ("player", world::YOU_POS, "you" by default).

use super::save::{Career, Night, Outcome};
use serde_json::{json, Value};

pub const KINDS: &[&str] = &["player", "coach"];
pub const POSITIONS: &[&str] = &["entry", "awp", "support", "lurk", "anchor"];

fn get(c: &Career) -> Value {
    c.extra.get("role").cloned().unwrap_or_else(|| json!({}))
}

/// "player" (Captain) or "coach" (Coach)
pub fn kind(c: &Career) -> String {
    get(c)["kind"].as_str().filter(|k| KINDS.contains(k)).unwrap_or("player").to_string()
}

pub fn pos(c: &Career) -> String {
    get(c)["pos"].as_str().filter(|k| POSITIONS.contains(k)).unwrap_or(super::world::YOU_POS).to_string()
}

/// How well one of yours calls (teamwork and nerve): New career's "bot" caller is the best of the five,
/// and so is the one who takes over from a caller gone to the bench
pub fn call_score(p: &super::save::Player) -> u32 {
    p.stats.teamwork as u32 + p.stats.nerve as u32
}

/// One who can be the bot caller: a bot of your five. Not the bench, and never a co-op friend's
/// player, a person on a co-op night: gm_scrim, gm_tactics and the brain take a bot caller only
/// (STAB-C2 / CALL-1)
pub fn can_call(c: &Career, p: &super::save::Player) -> bool {
    p.clan == c.clan.id && !p.bench && !super::coop::is_human(p)
}

/// The best caller among your five's bots (never the bench, nor a friend's player); None with nobody
pub fn best_caller(c: &Career) -> Option<String> {
    c.players.iter().filter(|p| can_call(c, p)).max_by_key(|p| call_score(p)).map(|p| p.id.clone())
}

/// Whether the bot caller saved isn't one who can call any more (mend_caller would hand it over)
pub fn needs_mend(c: &Career) -> bool {
    get(c)["caller"].as_str().is_some_and(|id| id != "you" && !c.player(id).is_some_and(|p| can_call(c, p)))
}

/// A bot caller who isn't one of your five any more (benched by a lineup swap, a story, tryouts, a
/// rebuilt world; or gone from the clan): the best of the five calls instead, or you with nobody starting,
/// and the clan's channel says so - never a benched caller the night file then leaves out without a word.
/// Run when a career loads and before it's saved (save.rs). Whether it changed anything
pub fn mend_caller(c: &mut Career) -> bool {
    let id = get(c)["caller"].as_str().unwrap_or("you").to_string();
    if id == "you" {
        return false;
    }
    let me = c.clan.id.clone();
    // (a friend's player who's the caller, from before this check: he's one of the five, but a person)
    let friend = c.player(&id).is_some_and(|p| p.clan == me && !p.bench && super::coop::is_human(p));
    let was = c.player(&id).filter(|p| p.clan == me).map(|p| p.bench || super::coop::is_human(p));
    if was == Some(false) {
        return false;
    }
    let to = best_caller(c).unwrap_or_else(|| "you".to_string());
    let mut r = get(c);
    if !r.is_object() {
        r = json!({});
    }
    r["caller"] = json!(to);
    c.extra.insert("role".into(), r);
    let old = c.player(&id).map(|p| p.name.clone()).unwrap_or_default();
    // (said by the one who calls now; when it's you, by the old caller if he's still in the clan)
    if to != "you" {
        let key = if friend && was.is_some() { "role.irc.callerFriend" } else if was.is_some() { "role.irc.callerBenched" } else { "role.irc.callerLeft" };
        super::story::say(c, "#clan", &to, key, json!({"name": old}), "");
    } else if was.is_some() && !friend {
        super::story::say(c, "#clan", &id, "role.irc.callerBenchedYou", json!({}), "");
    }
    true
}

/// Who calls: "you", or the id of one of your five (a caller gone to the bench or from the clan: the best
/// of the five, as mend_caller saves it)
pub fn caller(c: &Career) -> String {
    let id = get(c)["caller"].as_str().unwrap_or("you").to_string();
    if id == "you" || c.player(&id).is_some_and(|p| can_call(c, p)) {
        id
    } else {
        best_caller(c).unwrap_or_else(|| "you".into())
    }
}

pub fn coach(c: &Career) -> bool {
    kind(c) == "coach"
}

/// Sets what's given (each checked); the caller must be one of yours
pub fn set(c: &mut Career, kind: Option<&str>, pos: Option<&str>, caller: Option<&str>) -> Result<(), String> {
    let mut r = get(c);
    if !r.is_object() {
        r = json!({});
    }
    if let Some(k) = kind {
        if !KINDS.contains(&k) {
            return Err(crate::i18n::Msg::new("career.badRole", "That isn't a role.").en());
        }
        r["kind"] = json!(k);
    }
    if let Some(p) = pos {
        if !POSITIONS.contains(&p) {
            return Err(crate::i18n::Msg::new("career.badPosition", "That isn't a position.").en());
        }
        // (one AWPer a team, the same player every round: taking the AWP, yours swaps to your old
        // spot, as a lineup swap does; K-30)
        let old = super::role::pos(c);
        if p == "awp" && old != "awp" {
            let me = c.clan.id.clone();
            if let Some(q) = c.players.iter_mut().find(|q| q.clan == me && !q.bench && q.pos == "awp") {
                q.pos = old;
            }
        }
        r["pos"] = json!(p);
    }
    if let Some(who) = caller {
        if who != "you" && !c.player(who).is_some_and(|p| p.clan == c.clan.id) {
            return Err(crate::i18n::Msg::new("career.badCaller", "The caller has to be one of your players.").en());
        }
        // (the caller plays: one on the bench can't call tonight; K-30)
        if who != "you" && c.player(who).is_some_and(|p| p.bench) {
            return Err(crate::i18n::Msg::new("career.benchCaller", "The caller has to be one of your five: someone on the bench doesn't play.").en());
        }
        if who != "you" && c.player(who).is_some_and(super::coop::is_human) {
            return Err(crate::i18n::Msg::new("career.friendCaller", "A friend plays that player in co-op, and the bot caller is a bot: pick one of your bots, or call yourself.").en());
        }
        r["caller"] = json!(who);
    }
    c.extra.insert("role".into(), r);
    // (the Coach doesn't play, so the clan needs a fifth: Tryouts open when it's short; K-05)
    if kind == Some("coach") && super::tryouts::signed(c) < super::tryouts::need(c) && !super::tryouts::open(c) {
        super::tryouts::reopen(c);
    }
    Ok(())
}

/// The night file's lines: the caller (a bot of yours in tonight's five) and your position (when you
/// play), and how much he trusts you (0-100: how he feels about you and his teamwork)
pub fn ini_lines(c: &Career, n: &Night, home: &[&super::save::Player], you_play: bool) -> Vec<String> {
    let mut out = Vec::new();
    if n.kind == "tryout" {
        return out;
    }
    let who = caller(c);
    // (a bot caller who isn't in tonight's five: the best caller of them calls tonight, never no caller)
    // (a bot of tonight's: never a co-op friend's player, a person tonight; STAB-C2)
    let bots = || home.iter().filter(|p| !super::coop::is_human(p));
    let p = bots().find(|p| p.id == who).or_else(|| if who == "you" { None } else { bots().max_by_key(|p| call_score(p)) });
    if let Some(p) = p {
        out.push(format!("caller={}", super::clan::game_name(c, p)));
        let trust = (50 + p.feel as i32 * 8 + (p.stats.teamwork as i32 - 60) / 2).clamp(5, 95);
        out.push(format!("trust={trust}"));
    }
    if you_play {
        out.push(format!("youpos={}", pos(c)));
    }
    out
}

/// What the night's record says about the calls: (sent and judged, went, overruled, suggested, taken)
pub fn record(o: &Outcome) -> (u32, u32, u32, u32, u32) {
    let judged: Vec<i8> = o.log.iter().filter_map(|r| r.you.as_ref().map(|y| y.0)).filter(|w| *w >= 0).collect();
    let went = judged.iter().filter(|w| **w == 1).count() as u32;
    (judged.len() as u32, went, o.calls[2], o.calls[0], o.calls[1])
}

/// After a night you played with a bot caller: how he takes it (feel, a memory, a line in #clan)
pub fn after_night(c: &mut Career, n: &Night, o: &Outcome) {
    let who = caller(c);
    if who == "you" || !o.teams[0].iter().any(|l| l.id == who) {
        return;
    }
    let (judged, went, overruled, _, _) = record(o);
    let ignored = judged - went;
    let mut feel = 0i8;
    let args = json!({"went": went, "judged": judged, "ignored": ignored, "overruled": overruled});
    if ignored >= 3 {
        feel -= 1;
        super::story::remember(c, &who, "memories.ignoredCalls", args.clone(), -1, &n.id);
        super::story::say(c, "#clan", &who, "role.irc.ignored", args.clone(), &n.id);
    } else if judged >= 5 && went * 10 >= judged * 7 {
        feel += 1;
        super::story::remember(c, &who, "memories.followedCalls", args.clone(), 1, &n.id);
        super::story::say(c, "#clan", &who, "role.irc.followed", args.clone(), &n.id);
    }
    if overruled >= 2 {
        feel -= 1;
        super::story::remember(c, &who, "memories.overruled", args.clone(), -1, &n.id);
        super::story::say(c, "#clan", &who, "role.irc.overruled", args.clone(), &n.id);
    }
    if let Some(p) = c.player_mut(&who) {
        p.feel = (p.feel + feel).clamp(-5, 5);
    }
}

/// A call from the phone or the overlay during your night, as the host's words to the bots
/// (gm_extras' file channel, the same path Play voice takes): a suggestion the caller may turn
/// down, or a call that wins (gm_tactics)
pub fn call_line(how: &str, plan: &str) -> Result<String, String> {
    let plan: String = plan.chars().filter(|ch| ch.is_alphanumeric() || matches!(ch, ' ' | '-' | ',')).take(40).collect();
    let plan = plan.trim();
    if plan.is_empty() {
        return Err(crate::i18n::Msg::new("career.noPlanName", "Which plan?").en());
    }
    match how {
        "suggest" => Ok(format!("ask host how about {plan}")),
        "call" => Ok(format!("ask host lets do {plan}")),
        _ => Err(crate::i18n::Msg::new("career.badCall", "That isn't a way to call a plan.").en()),
    }
}

pub fn view(c: &Career) -> Value {
    // (each of your players' calling read and style, as the brain will play him calling: together.rs)
    let reads: serde_json::Map<String, Value> = c.players.iter().filter(|p| p.clan == c.clan.id).map(|p| (p.id.clone(), super::together::calling(c, p))).collect();
    json!({"kind": kind(c), "pos": pos(c), "caller": caller(c), "kinds": KINDS, "positions": POSITIONS, "reads": reads})
}

#[cfg(test)]
mod tests {
    use super::super::save::{Line, Round};
    use super::*;

    fn career() -> Career {
        super::super::new_career("c-1", "cstrike", 1)
    }

    #[test]
    fn taking_the_awp_swaps_with_your_awper_and_the_bench_doesnt_call() {
        // (K-30: "You · AWPer" next to "Sable · AWPer")
        let mut c = career();
        let me = c.clan.id.clone();
        let awper = c.players.iter().find(|p| p.clan == me && !p.bench && p.pos == "awp").map(|p| p.id.clone());
        let was = pos(&c);
        set(&mut c, None, Some("awp"), None).unwrap();
        assert_eq!(pos(&c), "awp");
        assert_eq!(c.players.iter().filter(|p| p.clan == me && !p.bench && p.pos == "awp").count(), 0, "one AWPer");
        if let Some(a) = awper {
            assert_eq!(c.player(&a).unwrap().pos, was, "your AWPer takes your old spot");
        }
        let bench = c.players.iter().find(|p| p.clan == me && p.bench).map(|p| p.id.clone()).unwrap();
        assert!(set(&mut c, None, None, Some(&bench)).is_err());
    }

    #[test]
    fn calls_from_the_phone_are_the_hosts_words() {
        assert_eq!(call_line("suggest", "Rush B").unwrap(), "ask host how about Rush B");
        assert_eq!(call_line("call", "Pick, then A").unwrap(), "ask host lets do Pick, then A");
        assert_eq!(call_line("call", "x\"; quit").unwrap(), "ask host lets do x quit", "nothing that could end the line");
        assert!(call_line("call", "  ").is_err());
        assert!(call_line("yell", "Rush B").is_err());
    }

    #[test]
    fn defaults_and_checks() {
        let mut c = career();
        assert_eq!((kind(&c).as_str(), pos(&c).as_str(), caller(&c).as_str()), ("player", "anchor", "you"));
        set(&mut c, Some("coach"), Some("awp"), Some("celery")).unwrap();
        assert!(coach(&c));
        assert_eq!((pos(&c).as_str(), caller(&c).as_str()), ("awp", "celery"));
        assert!(set(&mut c, Some("boss"), None, None).is_err());
        assert!(set(&mut c, None, Some("sniper"), None).is_err());
        assert!(set(&mut c, None, None, Some("lawnchair")).is_err(), "not yours");
        // a caller who left isn't the caller anymore: the best of the five calls, saved and said in #clan
        c.player_mut("celery").unwrap().clan = super::super::people::LEFT.into();
        let best = best_caller(&c).unwrap();
        assert!(best != "celery" && caller(&c) == best);
        assert!(mend_caller(&mut c));
        assert_eq!(get(&c)["caller"], json!(best));
        assert_eq!(c.messages.last().map(|m| (m.who.as_str(), m.key.as_str())), Some((best.as_str(), "role.irc.callerLeft")));
        assert!(!mend_caller(&mut c), "once");
        // the page's calling read for each of yours, the same words the brain's numbers make
        let v = view(&c);
        let me = c.clan.id.clone();
        for p in c.players.iter().filter(|p| p.clan == me) {
            assert_eq!(v["reads"][&p.id], super::super::together::calling(&c, p), "{}", p.id);
        }
        assert!(v["reads"].get("lawnchair").is_none(), "yours only");
    }

    #[test]
    fn the_night_file_names_the_caller_and_your_spot() {
        let mut c = career();
        set(&mut c, None, Some("entry"), Some("celery")).unwrap();
        let n = c.nights[0].clone();
        let five: Vec<&super::super::save::Player> = c.players.iter().filter(|p| p.clan == c.clan.id && !p.bench).collect();
        let lines = ini_lines(&c, &n, &five, true);
        assert!(lines.contains(&"caller=[aSc]Mara".to_string()), "{lines:?}");
        assert!(lines.iter().any(|l| l.starts_with("trust=")));
        assert!(lines.contains(&"youpos=entry".to_string()));
        assert!(!ini_lines(&c, &n, &five, false).iter().any(|l| l.starts_with("youpos")), "watching: no spot");
        let owned: Vec<super::super::save::Player> = five.iter().map(|p| (*p).clone()).collect();
        set(&mut c, None, None, Some("you")).unwrap();
        let five: Vec<&super::super::save::Player> = owned.iter().collect();
        assert!(!ini_lines(&c, &n, &five, true).iter().any(|l| l.starts_with("caller")));
    }

    #[test]
    fn the_caller_reacts_to_the_record() {
        let mut c = career();
        set(&mut c, None, None, Some("celery")).unwrap();
        let n = c.nights[0].clone();
        let mut o = Outcome { teams: [vec![Line { id: "celery".into(), ..Default::default() }], vec![]], ..Default::default() };
        o.log = (0..8).map(|i| Round { you: Some((if i < 4 { 0 } else { 1 }, "BombsiteB".into())), ..Default::default() }).collect();
        o.calls = [1, 0, 2];
        assert_eq!(record(&o), (8, 4, 2, 1, 0));
        let before = c.player("celery").unwrap().feel;
        after_night(&mut c, &n, &o);
        assert_eq!(c.player("celery").unwrap().feel, (before - 2).clamp(-5, 5), "ignored four times and overruled twice");
        assert!(c.messages.iter().any(|m| m.key == "role.irc.ignored"));
        assert!(c.messages.iter().any(|m| m.key == "role.irc.overruled"));
        // followed: pleased
        let mut good = o.clone();
        good.log = (0..8).map(|_| Round { you: Some((1, "BombsiteB".into())), ..Default::default() }).collect();
        good.calls = [0, 0, 0];
        let before = c.player("celery").unwrap().feel;
        after_night(&mut c, &n, &good);
        assert_eq!(c.player("celery").unwrap().feel, (before + 1).clamp(-5, 5));
    }

    #[test]
    fn one_slip_on_a_night_of_followed_calls_is_no_grudge() {
        // (2026-12-18 dust2 night: twelve calls; the six T rounds on long A were judged 0 by distance to the site
        // and counted as ignored - "you ignored my calls 7 times". Judged on the way, the night's record is one
        // round he stood in spawn while sent to B, and calls a rotation took over aren't judged at all)
        let mut c = career();
        set(&mut c, None, None, Some("celery")).unwrap();
        let n = c.nights[0].clone();
        let mut o = Outcome { teams: [vec![Line { id: "celery".into(), ..Default::default() }], vec![]], ..Default::default() };
        let went = [1, 1, -1, 0, 1, 1, 1, 1, 1, 1, 1, 1];
        o.log = went.iter().map(|w| Round { you: Some((*w, if *w < 0 { String::new() } else { "BombsiteB".into() })), ..Default::default() }).collect();
        assert_eq!(record(&o).0, 11, "an overtaken call isn't judged");
        let before = c.player("celery").unwrap().feel;
        after_night(&mut c, &n, &o);
        assert!(!c.messages.iter().any(|m| m.key == "role.irc.ignored"));
        assert!(c.messages.iter().any(|m| m.key == "role.irc.followed"), "ten of eleven: he's pleased");
        assert_eq!(c.player("celery").unwrap().feel, (before + 1).clamp(-5, 5));
        // real repeated ignoring still shows: three calls not taken
        let mut c = career();
        set(&mut c, None, None, Some("celery")).unwrap();
        o.log = [0, 1, 0, 1, 0, 1].iter().map(|w| Round { you: Some((*w, "BombsiteA".into())), ..Default::default() }).collect();
        after_night(&mut c, &n, &o);
        assert!(c.messages.iter().any(|m| m.key == "role.irc.ignored"));
    }
}
