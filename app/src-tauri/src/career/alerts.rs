//! Career's desktop notifications (user decision 2026-12-10): which Career moments notify, and
//! how (careernotify.rs shows them, the Settings page sets them). Only what a moment is and
//! what to do with it lives here, so it's all testable without a window.
//!
//! - **Moments** come from the career itself (`moments`): each has a stable id, so one seen
//!   before never notifies again (careernotify keeps the seen ids beside the career). Real
//!   time's reminders (30 minutes before a match night and at its time) come from
//!   `pace::reminder` and go through the same rules.
//! - **Kinds**, each with its own switch; a kind not switched follows the career's Living world
//!   preset (`default_on`): Focused only match nights and messages waiting for an answer;
//!   Standard (quiet) adds a simulated night finished, poaching and transfer offers and the World
//!   Finals; Full everything.
//! - **Controls**: a master switch, quiet hours (held, then sent together after), "only when
//!   Loner-Strike is in the background" (on by default: what you see in the app never
//!   notifies), batching (several at once become one: "3 new messages in #basementheroes"),
//!   and never while the game runs (held for after).
//! - A moment carries the page it opens (`open`, deeplink.rs's career form): the night, the
//!   message's channel, the offer.

use super::save::Career;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;

/// Every kind, in the Settings page's order
pub const KINDS: &[&str] = &["night", "sim", "message", "scrim", "transfer", "results", "taunt", "cup", "worlds", "milestone"];
/// The kinds each Living world preset turns on (a kind switched by hand wins). Standard stays
/// quiet (the user's word, 2026-12-10): match nights and what needs your answer (messages, poaching
/// and transfer offers), a simulated night finished and the World Cyber Gathering; nothing else unless asked.
const FOCUSED: &[&str] = &["night", "message"];
const STANDARD: &[&str] = &["night", "sim", "message", "transfer", "worlds"];

/// A held moment is dropped after this long (a match night's reminder sooner: at its time)
pub const KEEP: u64 = 24 * 3600;
/// Batching: a burst is collected this long after its newest moment...
pub const SETTLE: u64 = 40;
/// ...but never held longer than this
pub const MAX_HOLD: u64 = 120;
/// Unbatched, at most this many at once (the rest become one summary)
pub const BURST: usize = 4;
/// Batched, more notifications than this become one
pub const MANY: usize = 3;
/// Own pace's gentle nudge: after this long without playing
pub const IDLE: u64 = 3 * 24 * 3600;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    /// the master switch
    pub on: bool,
    /// kinds switched by hand (the rest follow the preset)
    pub kinds: BTreeMap<String, bool>,
    /// quiet hours, minutes after local midnight (from > to runs past midnight)
    pub quiet_on: bool,
    pub quiet_from: u32,
    pub quiet_to: u32,
    pub background_only: bool,
    pub batch: bool,
    /// own pace: "your next night is ready" after a long time without playing
    pub idle_nudge: bool,
    /// keep running in the tray / menu bar while a Real time career is on (never at login)
    pub tray: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { on: true, kinds: BTreeMap::new(), quiet_on: false, quiet_from: 23 * 60, quiet_to: 8 * 60, background_only: true, batch: true, idle_nudge: false, tray: false }
    }
}

impl Settings {
    /// The settings as they're kept: only known kinds, minutes inside a day
    pub fn clean(mut self) -> Self {
        self.kinds.retain(|k, _| KINDS.contains(&k.as_str()));
        self.quiet_from %= 1440;
        self.quiet_to %= 1440;
        self
    }
}

/// Whether a preset turns a kind on (an unknown preset reads as Standard, events.rs's default)
pub fn default_on(preset: &str, kind: &str) -> bool {
    match preset {
        "focused" => FOCUSED.contains(&kind),
        "full" => KINDS.contains(&kind),
        _ => STANDARD.contains(&kind),
    }
}

/// Whether a kind notifies for a career with this preset (the master switch included)
pub fn wanted(s: &Settings, preset: &str, kind: &str) -> bool {
    s.on && s.kinds.get(kind).copied().unwrap_or_else(|| default_on(preset, kind))
}

/// Whether a local minute of the day is inside quiet hours
pub fn quiet(s: &Settings, minute: u32) -> bool {
    if !s.quiet_on || s.quiet_from == s.quiet_to {
        return false;
    }
    let (f, t, m) = (s.quiet_from % 1440, s.quiet_to % 1440, minute % 1440);
    if f < t {
        m >= f && m < t
    } else {
        m >= f || m < t
    }
}

/// Something in a career worth a notification
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Moment {
    /// stable: the same thing always has the same id
    pub id: String,
    pub kind: String,
    pub career: String,
    /// what batches together (a channel, the league's results), and how the batch names it
    pub group: String,
    pub label: String,
    pub title: String,
    pub body: String,
    /// the page it opens (deeplink.rs: career:<id>:<page>[:<arg>])
    pub open: String,
    /// dropped when still held after this (unix seconds)
    pub until: u64,
}

/// The deep link to a career page (deeplink.rs checks the same form)
pub fn open(career: &str, page: &str, arg: &str) -> String {
    if arg.is_empty() {
        format!("career:{career}:{page}")
    } else {
        format!("career:{career}:{page}:{arg}")
    }
}

/// The clan channel's IRC name (LockerTab.tsx's `#` + slug of the clan's name)
pub fn chan_name(c: &Career, chan: &str) -> String {
    if chan == "#clan" {
        let mut s = String::from("#");
        let mut dash = false;
        for ch in c.clan.name.to_lowercase().chars() {
            if ch.is_ascii_alphanumeric() {
                if dash && s.len() > 1 {
                    s.push('-');
                }
                dash = false;
                s.push(ch);
            } else {
                dash = true;
            }
        }
        return if s.len() > 1 { s } else { "#clan".into() };
    }
    if chan.starts_with('#') {
        return chan.into();
    }
    c.player(chan).map(|p| p.name.clone()).unwrap_or_else(|| chan.into())
}

/// A channel as a deep link's argument (letters, digits, - _ and a leading #, nothing else)
fn chan_arg(chan: &str) -> String {
    chan.chars().filter(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '#')).take(40).collect()
}

fn title(c: &Career) -> String {
    crate::i18n::Msg::new("career.notify.title", "{{clan}}: Career").arg("clan", &c.clan.name).en()
}

/// Every moment the career has now (careernotify notifies the ones it hasn't seen)
pub fn moments(c: &Career, now: u64) -> Vec<Moment> {
    let mut out = vec![];
    let t = title(c);
    let base = |kind: &str, id: String, group: &str, label: String, body: String, open: String| Moment { id, kind: kind.into(), career: c.id.clone(), group: group.into(), label, title: t.clone(), body, open, until: now + KEEP };
    // questions waiting in the Locker room: a poaching offer is an offer, a rival's taunt a taunt
    for (i, e) in c.events.iter().enumerate().filter(|(_, e)| e.answer.is_none()) {
        let who = c.player(&e.who).map(|p| p.name.clone()).unwrap_or_else(|| e.who.clone());
        let chan = chan_name(c, &e.chan);
        let id = format!("ev:{i}:{}:{}:{}", e.id, e.who, e.night);
        let to = open(&c.id, "locker", &chan_arg(&e.chan));
        let m = match e.id.as_str() {
            "poachOffer" => {
                // (transfers.rs's offer: "them" the clan's name, "from" its id)
                let from = e.args.get("them").and_then(|v| v.as_str()).map(String::from).filter(|f| !f.is_empty()).or_else(|| e.args.get("from").and_then(|v| v.as_str()).map(|f| c.clan_name(f))).unwrap_or_default();
                let body = if from.is_empty() {
                    crate::i18n::Msg::new("career.notify.poach", "Another clan wants {{who}}. Answer in the Locker room.").arg("who", &who).en()
                } else {
                    crate::i18n::Msg::new("career.notify.poachFrom", "{{from}} wants {{who}}. Answer in the Locker room.").arg("from", &from).arg("who", &who).en()
                };
                base("transfer", id, "transfer", chan, body, to)
            }
            "rivalTaunt" => base("taunt", id, "taunt", chan.clone(), crate::i18n::Msg::new("career.notify.taunt", "{{who}} is talking trash in {{chan}}.").arg("who", &who).arg("chan", &chan).en(), to),
            // (their best after they lost to you: U-021)
            "rivalSalty" => base("taunt", id, "taunt", chan.clone(), crate::i18n::Msg::new("career.notify.salty", "{{who}} is making excuses in {{chan}}.").arg("who", &who).arg("chan", &chan).en(), to),
            _ => {
                let body = if e.chan.starts_with('#') {
                    crate::i18n::Msg::new("career.notify.message", "{{who}} in {{chan}} wants an answer.").arg("who", &who).arg("chan", &chan).en()
                } else {
                    crate::i18n::Msg::new("career.notify.dm", "{{who}} sent you a private message.").arg("who", &who).en()
                };
                base("message", id, &format!("msg:{}", e.chan), chan, body, to)
            }
        };
        out.push(m);
    }
    // a rival's trash talk before a rivalry night, a kicked player's taunts (plain lines, no answer)
    for m in c.messages.iter().filter(|m| m.chan == "#find-a-scrim" && (m.key.starts_with("more.irc.derby") || m.key.starts_with("more.irc.grudge") || m.key.starts_with("kick.irc.taunt"))) {
        let who = c.player(&m.who).map(|p| p.name.clone()).unwrap_or_else(|| m.who.clone());
        out.push(base("taunt", format!("msg:{}", m.n), "taunt", "#find-a-scrim".into(), crate::i18n::Msg::new("career.notify.taunt", "{{who}} is talking trash in {{chan}}.").arg("who", &who).arg("chan", "#find-a-scrim").en(), open(&c.id, "locker", "#find-a-scrim")));
    }
    // nights: a scrim offered (the next night to play is a league week's scrim), one the bots
    // played on the hidden server that's finished
    if let Some(n) = c.next_night().filter(|n| n.kind == "scrim" && n.state == "next" && !n.extra.contains_key("practice")) {
        let vs = c.clan_name(&n.vs);
        out.push(base("scrim", format!("scrim:{}", n.id), "scrim", String::new(), crate::i18n::Msg::new("career.notify.scrim", "{{vs}} asked for a scrim on {{map}}. Play it, watch it, skip it or turn it down.").arg("vs", &vs).arg("map", &n.map).en(), open(&c.id, "night", &n.id)));
    }
    for n in c.nights.iter().filter(|n| n.state == "done" && n.result.as_ref().is_some_and(|o| o.how == "skip")) {
        let o = n.result.as_ref().expect("a result");
        let vs = c.clan_name(&n.vs);
        let body = crate::i18n::Msg::new("career.notify.sim", "Your bots finished the night vs {{vs}} on {{map}}: {{us}}-{{them}}.").arg("vs", &vs).arg("map", &o.map).arg("us", o.score[0]).arg("them", o.score[1]).en();
        out.push(base("sim", format!("sim:{}:{}", n.id, n.starts), "sim", String::new(), body, open(&c.id, "result", &n.id)));
    }
    // the league's other matches, once played
    if let Some(s) = c.league.as_ref() {
        let me = &c.clan.id;
        for (i, f) in s.fixtures.iter().enumerate().filter(|(_, f)| f.score.is_some() && &f.a != me && &f.b != me) {
            let sc = f.score.expect("a score");
            let body = crate::i18n::Msg::new("career.notify.result", "{{a}} {{sa}}-{{sb}} {{b}} on {{map}}.").arg("a", c.clan_name(&f.a)).arg("b", c.clan_name(&f.b)).arg("sa", sc[0]).arg("sb", sc[1]).arg("map", &f.map).en();
            out.push(base("results", format!("fx:{}:{}:{}:{i}", c.year, c.season, s.name), "results", String::new(), body, open(&c.id, "league", "")));
        }
        if s.ended == "champions" {
            out.push(base("milestone", format!("champ:{}:{}", c.year, c.season), "milestone", String::new(), crate::i18n::Msg::new("career.notify.champions", "Champions! {{clan}} won the {{season}}.").arg("clan", &c.clan.name).arg("season", &s.name).en(), open(&c.id, "league", "")));
        }
    }
    // a cup's invite
    if let Some(cup) = c.extra.get("cup").filter(|v| v["state"] == "offer") {
        let name = cup["name"].as_str().unwrap_or_default();
        let id = cup["id"].as_str().unwrap_or_default();
        out.push(base("cup", format!("cup:{id}"), "cup", String::new(), crate::i18n::Msg::new("career.notify.cup", "You're invited to the {{cup}} this weekend. Join it or let it go.").arg("cup", name).en(), open(&c.id, "m-cup", "")));
    }
    // the World Cyber Gathering
    if super::worlds::qualified(c) {
        out.push(base("worlds", format!("worlds:{}:{}", c.year, c.season), "worlds", String::new(), crate::i18n::Msg::new("career.notify.worlds", "{{clan}} qualified for the {{worldLan}} LAN!").arg("clan", &c.clan.name).arg("worldLan", super::world::lan_name(c)).en(), open(&c.id, "league", "")));
    }
    // earned trophies and looks (not the ones bought from the fund)
    for l in c.extra.get("looks").and_then(|v| v.as_array()).into_iter().flatten() {
        let kind = l["kind"].as_str().unwrap_or_default();
        if l["gone"].as_bool().unwrap_or(false) || matches!(kind, "jersey_patch" | "sponsor_patch" | "server_pack") {
            continue;
        }
        let id = l["id"].as_str().unwrap_or_default();
        let who = l["who"].as_str().and_then(|w| c.player(w)).map(|p| p.name.clone()).unwrap_or_default();
        // ({{what}} is one of the career.notify.what words, so the panel translates it too; a named
        // trophy is its own message)
        let trophy = (kind == "trophy").then(|| l["args"]["name"].as_str().or(l["args"]["vsName"].as_str())).flatten();
        let what = match kind {
            "trophy" => crate::i18n::Msg::new("career.notify.what.trophy", "a trophy").en(),
            "gun_engrave" => crate::i18n::Msg::new("career.notify.what.engrave", "an engraved gun").en(),
            "clutch_decal" => crate::i18n::Msg::new("career.notify.what.clutch", "a clutch decal").en(),
            "mvp_trim" => crate::i18n::Msg::new("career.notify.what.mvp", "the season's MVP trim").en(),
            "lan_gold" => crate::i18n::Msg::new("career.notify.what.lanGold", "LAN gold").en(),
            "lan_silver" => crate::i18n::Msg::new("career.notify.what.lanSilver", "LAN silver").en(),
            _ => crate::i18n::Msg::new("career.notify.what.award", "an award").en(),
        };
        let body = match (trophy, who.is_empty()) {
            (Some(n), true) => crate::i18n::Msg::new("career.notify.earnedTrophy", "Earned: a trophy ({{name}}). It's in the trophy cabinet.").arg("name", n).en(),
            (Some(n), false) => crate::i18n::Msg::new("career.notify.earnedTrophyBy", "{{who}} earned a trophy ({{name}}). It's in the trophy cabinet.").arg("who", &who).arg("name", n).en(),
            (None, true) => crate::i18n::Msg::new("career.notify.earned", "Earned: {{what}}. It's in the trophy cabinet.").arg("what", &what).en(),
            (None, false) => crate::i18n::Msg::new("career.notify.earnedBy", "{{who}} earned {{what}}. It's in the trophy cabinet.").arg("who", &who).arg("what", &what).en(),
        };
        out.push(base("milestone", format!("look:{id}"), "milestone", String::new(), body, open(&c.id, "m-cabinet", "")));
    }
    out
}

/// Real time's reminder as a moment (pace::reminder's night and minutes before: 30 or 0)
pub fn reminder(c: &Career, night: &str, mins: u64, now: u64) -> Option<Moment> {
    let n = c.night(night)?;
    let vs = c.clan_name(&n.vs);
    let at = super::pace::at(n).unwrap_or(now);
    let (body, until) = if mins == super::pace::REMIND_BLOCKED {
        (crate::i18n::Msg::new("career.remindBlocked", "{{clan}}: the night vs {{vs}} stopped and comes first. Go on with it; the next match night gets a new time.").arg("clan", &c.clan.name).arg("vs", &vs).en(), now + super::pace::GRACE)
    } else if mins > 0 {
        (crate::i18n::Msg::new("career.remindSoon", "{{clan}}: the match night vs {{vs}} starts in 30 minutes.").arg("clan", &c.clan.name).arg("vs", &vs).en(), at)
    } else {
        (crate::i18n::Msg::new("career.remindNow", "{{clan}}: the match night vs {{vs}} is on now. Start it within 15 minutes, or it's a forfeit.").arg("clan", &c.clan.name).arg("vs", &vs).en(), at + super::pace::GRACE)
    };
    // (by the night's uid: a night id comes round again next season, calendar.rs)
    Some(Moment { id: format!("remind:{}:{}", super::calendar::uid(c, n), mins), kind: "night".into(), career: c.id.clone(), group: format!("night:{}", n.id), label: String::new(), title: title(c), body, open: open(&c.id, "night", &n.id), until })
}

/// Own pace's gentle nudge: the next night has waited a long time (once per night)
pub fn idle(c: &Career, now: u64) -> Option<Moment> {
    if super::pace::realtime(c) || c.played == 0 || now < c.played + IDLE {
        return None;
    }
    let n = c.next_night().filter(|n| n.state == "next")?;
    let vs = c.clan_name(&n.vs);
    Some(Moment {
        id: format!("idle:{}:{}", n.id, c.played),
        kind: "night".into(),
        career: c.id.clone(),
        group: "idle".into(),
        label: String::new(),
        title: title(c),
        body: crate::i18n::Msg::new("career.notify.idle", "Your next night is ready: {{vs}} on {{map}}, whenever you are.").arg("vs", &vs).arg("map", &n.map).en(),
        open: open(&c.id, "night", &n.id),
        until: now + KEEP,
    })
}

/// One notification to show
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Notice {
    pub title: String,
    pub body: String,
    pub open: String,
    /// the moments in it
    pub ids: Vec<String>,
}

fn one(m: &Moment) -> Notice {
    Notice { title: m.title.clone(), body: m.body.clone(), open: m.open.clone(), ids: vec![m.id.clone()] }
}

/// A summary of several moments of one group
fn summary(ms: &[&Moment]) -> Notice {
    let first = ms[0];
    let n = ms.len();
    let body = match first.kind.as_str() {
        "message" => crate::i18n::Msg::plural("career.notify.manyMessages", "{{count}} new message in {{chan}}.", "{{count}} new messages in {{chan}}.").count(n).arg("chan", &first.label).en(),
        "results" => crate::i18n::Msg::plural("career.notify.manyResults", "{{count}} league result came in.", "{{count}} league results came in.").count(n).en(),
        "sim" => crate::i18n::Msg::plural("career.notify.manySims", "Your bots finished {{count}} night.", "Your bots finished {{count}} nights.").count(n).en(),
        "taunt" => crate::i18n::Msg::plural("career.notify.manyTaunts", "{{count}} rival is talking trash.", "{{count}} rivals are talking trash.").count(n).en(),
        "milestone" => crate::i18n::Msg::plural("career.notify.manyAwards", "{{count}} new trophy or award.", "{{count}} new trophies and awards.").count(n).en(),
        _ => crate::i18n::Msg::plural("career.notify.many", "{{count}} new thing in your career.", "{{count}} new things in your career.").count(n).en(),
    };
    // (the same page for all, else the group's natural page: the first's)
    Notice { title: first.title.clone(), body, open: first.open.clone(), ids: ms.iter().map(|m| m.id.clone()).collect() }
}

/// Moments ready to show, as notifications: batched (by career and group; too many become one),
/// or each its own (a burst beyond `BURST` summed up)
pub fn notices(ms: &[Moment], batch: bool) -> Vec<Notice> {
    if ms.is_empty() {
        return vec![];
    }
    if !batch {
        let mut out: Vec<Notice> = ms.iter().take(BURST).map(one).collect();
        if ms.len() > BURST {
            let rest: Vec<&Moment> = ms[BURST..].iter().collect();
            let mut s = everything(&rest);
            s.body = crate::i18n::Msg::plural("career.notify.andMore", "And {{count}} more in your career.", "And {{count}} more in your career.").count(rest.len()).en();
            out.push(s);
        }
        return out;
    }
    let mut groups: Vec<(String, Vec<&Moment>)> = vec![];
    for m in ms {
        let key = format!("{}|{}", m.career, m.group);
        match groups.iter_mut().find(|(k, _)| *k == key) {
            Some((_, v)) => v.push(m),
            None => groups.push((key, vec![m])),
        }
    }
    if groups.len() > MANY {
        return vec![everything(&ms.iter().collect::<Vec<_>>())];
    }
    groups.into_iter().map(|(_, v)| if v.len() == 1 { one(v[0]) } else { summary(&v) }).collect()
}

/// Everything at once as one notification (the Career page of the first career)
fn everything(ms: &[&Moment]) -> Notice {
    let first = ms[0];
    let same_career = ms.iter().all(|m| m.career == first.career);
    let open = if same_career { open(&first.career, "week", "") } else { "career:".to_string() + &first.career + ":week" };
    let title = if same_career { first.title.clone() } else { crate::i18n::Msg::new("career.notify.titleAll", "Loner-Strike Career").en() };
    Notice { title, body: crate::i18n::Msg::plural("career.notify.many", "{{count}} new thing in your career.", "{{count}} new things in your career.").count(ms.len()).en(), open, ids: ms.iter().map(|m| m.id.clone()).collect() }
}

/// Where the person is right now, for the held moments
#[derive(Clone, Copy, Debug, Default)]
pub struct Now {
    pub at: u64,
    /// the local minute of the day (quiet hours)
    pub minute: u32,
    pub in_game: bool,
    /// Loner-Strike's window is in front
    pub focused: bool,
}

/// What happened to the moments in a step: shown (as notices), dropped because you were in the
/// app, or still held (in the game, quiet hours, a burst settling)
#[derive(Debug, Default)]
pub struct Step {
    pub shown: Vec<Notice>,
    pub seen_in_app: Vec<String>,
    pub expired: Vec<String>,
}

/// Moments waiting to be shown, with when each arrived
#[derive(Debug, Default, Clone)]
pub struct Queue {
    pub held: Vec<(Moment, u64)>,
}

impl Queue {
    pub fn push(&mut self, m: Moment, at: u64) {
        if !self.held.iter().any(|(h, _)| h.id == m.id) {
            self.held.push((m, at));
        }
    }

    /// One step: what's due now goes out, the rest waits
    pub fn step(&mut self, s: &Settings, now: Now) -> Step {
        let mut out = Step::default();
        let (keep, gone): (Vec<_>, Vec<_>) = std::mem::take(&mut self.held).into_iter().partition(|(m, _)| m.until > now.at);
        out.expired = gone.into_iter().map(|(m, _)| m.id).collect();
        self.held = keep;
        if self.held.is_empty() {
            return out;
        }
        // switched off meanwhile: nothing more from what was held
        if !s.on {
            out.expired.extend(self.held.drain(..).map(|(m, _)| m.id));
            return out;
        }
        // in the game or quiet hours: held for after
        if now.in_game || quiet(s, now.minute) {
            return out;
        }
        // you're looking at the app: it shows there, no notification
        if now.focused && s.background_only {
            out.seen_in_app = self.held.drain(..).map(|(m, _)| m.id).collect();
            return out;
        }
        // a burst settles first (a match night's reminder never waits)
        if s.batch && !self.held.iter().any(|(m, _)| m.kind == "night") {
            let newest = self.held.iter().map(|(_, a)| *a).max().unwrap_or(0);
            let oldest = self.held.iter().map(|(_, a)| *a).min().unwrap_or(0);
            if now.at < newest + SETTLE && now.at < oldest + MAX_HOLD {
                return out;
            }
        }
        let ms: Vec<Moment> = self.held.drain(..).map(|(m, _)| m).collect();
        out.shown = notices(&ms, s.batch);
        out
    }
}

/// The settings for the page and agents: the switches as they stand for a preset too
pub fn view(s: &Settings, preset: &str) -> Value {
    json!({
        "settings": s,
        "preset": preset,
        "kinds": KINDS.iter().map(|k| json!({"id": k, "on": wanted(&Settings { on: true, ..s.clone() }, preset, k), "preset": default_on(preset, k), "set": s.kinds.contains_key(*k)})).collect::<Vec<_>>(),
    })
}

#[cfg(test)]
mod tests {
    use super::super::save::{Event, Message, Night, Outcome};
    use super::*;

    fn career() -> Career {
        let mut c = super::super::new_career("nt1", "cstrike", 1);
        c.events.clear();
        c.messages.clear();
        c.extra.remove("looks");
        c
    }

    fn kinds(ms: &[Moment]) -> Vec<&str> {
        ms.iter().map(|m| m.kind.as_str()).collect()
    }

    #[test]
    fn presets_decide_until_a_kind_is_switched() {
        let s = Settings::default();
        // Focused: match nights and messages waiting for an answer; Standard (quiet) adds a
        // simulated night finished, transfer offers (they need an answer) and the World Cyber Gathering; Full everything
        for k in KINDS {
            assert_eq!(wanted(&s, "focused", k), ["night", "message"].contains(k), "focused {k}");
            assert_eq!(wanted(&s, "standard", k), ["night", "sim", "message", "transfer", "worlds"].contains(k), "standard {k}");
            assert!(wanted(&s, "full", k), "full {k}");
        }
        // (an older career with no preset reads as Standard)
        assert!(wanted(&s, "", "sim") && !wanted(&s, "", "cup") && !wanted(&s, "", "taunt"));
        let mut s2 = s.clone();
        s2.kinds.insert("taunt".into(), true);
        s2.kinds.insert("message".into(), false);
        assert!(wanted(&s2, "focused", "taunt") && !wanted(&s2, "full", "message"));
        // the master switch beats everything
        let off = Settings { on: false, ..s2 };
        assert!(KINDS.iter().all(|k| !wanted(&off, "full", k)));
        // unknown kinds aren't kept
        let mut s3 = Settings::default();
        s3.kinds.insert("spam".into(), true);
        s3.quiet_from = 1500;
        let s3 = s3.clean();
        assert!(s3.kinds.is_empty() && s3.quiet_from == 60);
    }

    #[test]
    fn which_moments_a_career_has() {
        let mut c = career();
        assert!(moments(&c, 100).iter().all(|m| m.kind != "message"), "nothing asked yet");
        // a question in #clan, a private one, a poaching offer, a rival's taunt
        for (id, who, chan) in [("afterWin", "leek", "#clan"), ("scrimWorst", "nap", "nap"), ("poachOffer", "celery", "celery"), ("rivalTaunt", "mustard", "#find-a-scrim")] {
            c.events.push(Event { id: id.into(), who: who.into(), chan: chan.into(), ..Default::default() });
        }
        c.events.push(Event { id: "afterLoss".into(), who: "leek".into(), chan: "#clan".into(), answer: Some(0), ..Default::default() });
        let ms = moments(&c, 100);
        let ks = kinds(&ms);
        assert_eq!(ks.iter().filter(|k| **k == "message").count(), 2, "{ks:?}");
        assert!(ks.contains(&"transfer") && ks.contains(&"taunt"));
        let m = ms.iter().find(|m| m.kind == "message").unwrap();
        assert_eq!(m.open, "career:nt1:locker:#clan");
        assert_eq!(m.label, chan_name(&c, "#clan"));
        assert!(m.label.starts_with('#') && !m.label.contains(' '));
        // the ids stay the same (seen once, never again)
        assert_eq!(moments(&c, 100).iter().map(|m| m.id.clone()).collect::<Vec<_>>(), moments(&c, 999).iter().map(|m| m.id.clone()).collect::<Vec<_>>());
        // a night the bots played, a scrim offered, a cup, the World Cyber Gathering, a trophy
        c.nights = vec![
            Night { id: "w1".into(), kind: "match".into(), vs: c.others[0].id.clone(), state: "done".into(), result: Some(Outcome { score: [16, 9], map: "de_dust2".into(), how: "skip".into(), ..Default::default() }), ..Default::default() },
            Night { id: "w2".into(), kind: "match".into(), state: "done".into(), result: Some(Outcome { how: "play".into(), ..Default::default() }), ..Default::default() },
            Night { id: "s3".into(), kind: "scrim".into(), vs: c.others[1].id.clone(), map: "de_nuke".into(), state: "next".into(), ..Default::default() },
        ];
        c.extra.insert("cup".into(), json!({"id": "c1", "name": "Nightshift Open", "state": "offer"}));
        c.extra.insert("looks".into(), json!([{"id": "cup_c0", "kind": "trophy", "args": {"name": "Caffeine Clash"}}, {"id": "jerseys", "kind": "jersey_patch"}, {"id": "sp", "kind": "sponsor_patch", "gone": true}]));
        let ms = moments(&c, 100);
        let ks = kinds(&ms);
        assert_eq!(ks.iter().filter(|k| **k == "sim").count(), 1, "only the skipped night: {ks:?}");
        assert!(ks.contains(&"scrim") && ks.contains(&"cup"));
        assert_eq!(ks.iter().filter(|k| **k == "milestone").count(), 1, "a trophy, not the jerseys bought");
        let sim = ms.iter().find(|m| m.kind == "sim").unwrap();
        assert!(sim.body.contains("16-9") && sim.open == "career:nt1:result:w1");
        assert_eq!(ms.iter().find(|m| m.kind == "scrim").unwrap().open, "career:nt1:night:s3");
        // a practice scrim isn't an offer
        c.nights[2].extra.insert("practice".into(), json!("spar"));
        assert!(!kinds(&moments(&c, 100)).contains(&"scrim"));
        // a rivalry night's trash talk line
        c.messages.push(Message { n: 7, chan: "#find-a-scrim".into(), who: "mustard".into(), key: "more.irc.derby.1".into(), ..Default::default() });
        c.messages.push(Message { n: 8, chan: "#clan".into(), who: "leek".into(), key: "irc.start.2".into(), ..Default::default() });
        assert_eq!(kinds(&moments(&c, 100)).iter().filter(|k| **k == "taunt").count(), 2);
    }

    #[test]
    fn real_time_reminders_and_own_pace_nudge() {
        let mut c = career();
        c.nights = vec![Night { id: "w1".into(), kind: "match".into(), vs: c.others[0].id.clone(), map: "de_inferno".into(), state: "next".into(), ..Default::default() }];
        c.nights[0].extra.insert("at".into(), json!(10_000));
        let soon = reminder(&c, "w1", 30, 8_200).unwrap();
        assert!(soon.body.contains("30 minutes") && soon.until == 10_000 && soon.kind == "night");
        let on = reminder(&c, "w1", 0, 10_000).unwrap();
        assert_eq!(on.until, 10_000 + super::super::pace::GRACE);
        assert_ne!(soon.id, on.id);
        // next season's w1 is another night: another reminder (R-009's root, calendar.rs)
        let mut next = c.clone();
        next.extra.insert("calendar".into(), json!(2));
        assert_eq!(reminder(&next, "w1", 30, 8_200).unwrap().id, "remind:w1_c2:30");
        assert_eq!(soon.id, "remind:w1:30");
        // own pace: nothing until a long time without playing, then once for that night
        c.played = 1_000;
        assert!(idle(&c, 1_000 + IDLE - 1).is_none());
        let m = idle(&c, 1_000 + IDLE).unwrap();
        assert_eq!(m.open, "career:nt1:night:w1");
        assert_eq!(m.id, idle(&c, 1_000 + IDLE * 3).unwrap().id, "the same nudge, not a new one each day");
    }

    #[test]
    fn quiet_hours_across_midnight_and_inside_a_day() {
        let mut s = Settings { quiet_on: true, quiet_from: 23 * 60, quiet_to: 8 * 60, ..Default::default() };
        assert!(quiet(&s, 23 * 60) && quiet(&s, 2 * 60) && quiet(&s, 8 * 60 - 1));
        assert!(!quiet(&s, 8 * 60) && !quiet(&s, 12 * 60) && !quiet(&s, 23 * 60 - 1));
        s.quiet_from = 13 * 60;
        s.quiet_to = 14 * 60;
        assert!(quiet(&s, 13 * 60 + 30) && !quiet(&s, 14 * 60) && !quiet(&s, 12 * 60));
        s.quiet_on = false;
        assert!(!quiet(&s, 13 * 60 + 30));
        // (the same start and end: no quiet hours)
        assert!(!quiet(&Settings { quiet_on: true, quiet_from: 60, quiet_to: 60, ..Default::default() }, 60));
    }

    fn m(id: &str, kind: &str, group: &str, label: &str) -> Moment {
        Moment { id: id.into(), kind: kind.into(), career: "c1".into(), group: group.into(), label: label.into(), title: "Basement Heroes: Career".into(), body: format!("body {id}"), open: format!("career:c1:locker:{id}"), until: 10_000 }
    }

    #[test]
    fn batching_makes_one_of_several() {
        let ms = vec![m("a", "message", "msg:#clan", "#basementheroes"), m("b", "message", "msg:#clan", "#basementheroes"), m("c", "message", "msg:#clan", "#basementheroes")];
        let n = notices(&ms, true);
        assert_eq!(n.len(), 1);
        assert_eq!(n[0].body, "3 new messages in #basementheroes.");
        assert_eq!(n[0].ids.len(), 3);
        // two groups: two notifications; a single one keeps its own words
        let ms2 = vec![ms[0].clone(), ms[1].clone(), m("r", "results", "results", "")];
        let n2 = notices(&ms2, true);
        assert_eq!(n2.len(), 2);
        assert_eq!(n2[1].body, "body r");
        // many groups: one for everything, opening the career's week
        let ms3: Vec<Moment> = (0..5).map(|i| m(&format!("x{i}"), "cup", &format!("g{i}"), "")).collect();
        let n3 = notices(&ms3, true);
        assert_eq!(n3.len(), 1);
        assert_eq!(n3[0].body, "5 new things in your career.");
        assert_eq!(n3[0].open, "career:c1:week");
        // batching off: each its own, a flood capped with a summary
        let n4 = notices(&ms3, false);
        assert_eq!(n4.len(), BURST + 1);
        assert_eq!(n4[BURST].body, "And 1 more in your career.");
        assert_eq!(notices(&ms, false).len(), 3);
    }

    #[test]
    fn held_in_the_game_and_in_quiet_hours_then_sent_together() {
        let s = Settings { quiet_on: true, quiet_from: 23 * 60, quiet_to: 8 * 60, ..Default::default() };
        let mut q = Queue::default();
        q.push(m("a", "message", "msg:#clan", "#bh"), 100);
        q.push(m("a", "message", "msg:#clan", "#bh"), 101);
        assert_eq!(q.held.len(), 1, "the same moment once");
        q.push(m("b", "message", "msg:#clan", "#bh"), 110);
        // in the game: held
        let st = q.step(&s, Now { at: 500, minute: 12 * 60, in_game: true, focused: false });
        assert!(st.shown.is_empty() && q.held.len() == 2);
        // quiet hours: held
        let st = q.step(&s, Now { at: 600, minute: 2 * 60, in_game: false, focused: false });
        assert!(st.shown.is_empty() && q.held.len() == 2);
        // out of the game, after quiet hours: one notification for both
        let st = q.step(&s, Now { at: 700, minute: 9 * 60, in_game: false, focused: false });
        assert_eq!(st.shown.len(), 1);
        assert_eq!(st.shown[0].body, "2 new messages in #bh.");
        assert!(q.held.is_empty());
    }

    #[test]
    fn a_burst_settles_and_the_app_in_front_shows_it_instead() {
        let s = Settings::default();
        let mut q = Queue::default();
        q.push(m("a", "message", "msg:#clan", "#bh"), 100);
        // (just arrived: waits for more)
        assert!(q.step(&s, Now { at: 110, ..Default::default() }).shown.is_empty());
        q.push(m("b", "message", "msg:#clan", "#bh"), 130);
        assert!(q.step(&s, Now { at: 150, ..Default::default() }).shown.is_empty());
        // (settled)
        assert_eq!(q.step(&s, Now { at: 130 + SETTLE, ..Default::default() }).shown.len(), 1);
        // never held past MAX_HOLD, even if more keep coming
        q.push(m("c", "cup", "cup", ""), 1000);
        q.push(m("d", "cup", "cup2", ""), 1000 + MAX_HOLD - 5);
        assert_eq!(q.step(&s, Now { at: 1000 + MAX_HOLD, ..Default::default() }).shown.len(), 2);
        // a match night's reminder goes at once
        let mut r = m("n", "night", "night:w1", "");
        r.until = 5000;
        q.push(r, 2000);
        assert_eq!(q.step(&s, Now { at: 2001, ..Default::default() }).shown.len(), 1);
        // the app in front: no notification (only-in-the-background is on by default)
        q.push(m("e", "message", "msg:#clan", "#bh"), 3000);
        let st = q.step(&s, Now { at: 3000 + SETTLE, focused: true, ..Default::default() });
        assert!(st.shown.is_empty() && st.seen_in_app == vec!["e".to_string()]);
        // ...unless that's switched off
        let anywhere = Settings { background_only: false, ..Default::default() };
        q.push(m("f", "message", "msg:#clan", "#bh"), 3000);
        assert_eq!(q.step(&anywhere, Now { at: 3000 + SETTLE, focused: true, ..Default::default() }).shown.len(), 1);
    }

    #[test]
    fn held_too_long_or_switched_off_is_dropped() {
        let mut q = Queue::default();
        let mut r = m("n", "night", "night:w1", "");
        r.until = 1000;
        q.push(r, 100);
        q.push(m("a", "message", "msg:#clan", "#bh"), 100);
        // a reminder for a night that's started is stale after the game
        let st = q.step(&Settings::default(), Now { at: 1500, in_game: true, ..Default::default() });
        assert_eq!(st.expired, vec!["n".to_string()]);
        assert_eq!(q.held.len(), 1);
        let st = q.step(&Settings { on: false, ..Default::default() }, Now { at: 1600, ..Default::default() });
        assert!(st.shown.is_empty() && q.held.is_empty() && st.expired == vec!["a".to_string()]);
    }

    #[test]
    fn the_view_names_each_kind_and_its_preset() {
        let mut s = Settings::default();
        s.kinds.insert("taunt".into(), true);
        let v = view(&s, "focused");
        let k = |id: &str| v["kinds"].as_array().unwrap().iter().find(|x| x["id"] == id).cloned().unwrap();
        assert_eq!(k("taunt")["on"], true);
        assert_eq!(k("taunt")["set"], true);
        assert_eq!(k("cup")["on"], false);
        assert_eq!(k("cup")["preset"], false);
        assert_eq!(v["settings"]["backgroundOnly"], true);
        assert_eq!(v["settings"]["tray"], false, "keep running is off until chosen");
    }
}
