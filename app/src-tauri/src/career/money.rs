//! The clan fund week to week (CAREER-PLAN.md 2.10, Slice 6): one number with clear uses.
//!
//! - **In**: members chip in each match week ($2 each who's at least content), and from Main up a
//!   sponsor (a LAN café, then a headset brand, then a hardware brand) who pays each week.
//! - **The sponsor wants results** (`share`): its $10 / $20 / $40 (Main / Premier / Invite) is the
//!   pay at an even record. Each win of your last four league matches adds 10%, each loss takes
//!   10%, and your reputation moves it a step (Shady -20%, Respected +10%, Famous +20%), between a
//!   floor and 150% (`SponsorRule`: Relaxed 75%, Standard and Hardcore 50%). A losing run of
//!   league matches makes it pull out for the rest of the season (`pull_after`: Unknown or Shady
//!   four, Respected six, Famous eight; Hardcore three / five / six; never on Relaxed). Three league
//!   wins in a row after that bring a local sponsor (rep.rs local_name: a small business from the
//!   clan's country) at half the pay for the rest of the season (`comeback`); the division's
//!   sponsor signs again at the season's turn (ladder.rs). The page shows the share and the risk.
//! - **Out**: your server ($8 a week) and Vent ($2). Off, or when the fund can't pay, they're gone
//!   for the week: no server and the most aggressive starter complains about the ping (his morale
//!   -1); no Vent and the clan types its calls (every starter's morale -1). That's all they do: no
//!   ping or teamwork change in the match, only what morale does there (nerve and a little aim).
//! - **By itself**: spare change and small donations, +$2 to +$5 a match week (`drift`, the same
//!   for a career and week every time), its own line in the ledger. Without it a five-member clan
//!   in Open nets exactly $0 a week (chip-ins $10, server and Vent $10) and the fund never moves
//!   (C-024).
//! - **Hardcore** pays the bills first, from what's in the fund, and the chip-ins come after (rent
//!   paid up front): a fund spent to nothing misses its server and Vent that week, and too many
//!   unpaid weeks in a season end the clan (consequences.rs `Hard`; S-06). Every other level
//!   counts the chip-ins first, as before.
//! - Prize money and entry fees come with the season (ladder.rs); jerseys and dues with the
//!   Locker room (story.rs), each answer that moves the fund its own ledger line (deck.rs).
//!
//! Every week's lines are kept (the last 12) for the page. In a short season every weekly amount
//! is raised by 8/6 (length.rs `per_week`), so a season's money in and out adds up the same.

use super::save::Career;
use serde_json::{json, Value};

pub const SERVER: i32 = 8;
pub const VENT: i32 = 2;
pub const CHIP_IN: i32 = 2;
/// The fund's weekly drift: +DRIFT.0 to +DRIFT.1 dollars, by itself
pub const DRIFT: (i32, i32) = (2, 5);

/// This week's spare change and small donations: $2-5, from the career's seed and the week
pub fn drift(c: &Career) -> i32 {
    DRIFT.0 + (super::events::roll(c, "fundDrift") % (DRIFT.1 - DRIFT.0 + 1) as u32) as i32
}

/// The sponsor and what it pays a week, by division
pub fn sponsor(division: &str) -> Option<(&'static str, i32)> {
    match division {
        "main" => Some(("lanCafe", 10)),
        "premier" => Some(("headsets", 20)),
        "invite" => Some(("hardware", 40)),
        _ => None,
    }
}

/// How a division sponsor reacts to results, by Consequences level (review item 4)
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SponsorRule {
    /// the least it pays, in percent of its pay at an even record
    pub floor: i32,
    /// the most it pays, in percent
    pub cap: i32,
    /// league losses in a row that make it pull out (None: it never does)
    pub drop_after: Option<usize>,
}

/// League matches the sponsor looks at (the last ones of this season)
pub const SPONSOR_FORM: usize = 4;
/// What each win (or loss) of those moves the pay, in percent
pub const SPONSOR_STEP: i32 = 10;
/// League wins in a row, after the sponsor pulled out, that bring a local one for the rest of the
/// season (`comeback`)
pub const COMEBACK_WINS: usize = 3;
/// What that local sponsor pays, in percent of the division sponsor's pay at an even record
pub const COMEBACK_PCT: i32 = 50;

/// League losses in a row before the sponsor pulls out: a better name buys time, it doesn't
/// buy loyalty (Unknown or Shady 4, Respected 6, Famous 8; Hardcore 3 / 5 / 6; Relaxed never)
pub fn pull_after(c: &Career) -> Option<usize> {
    let hard = super::consequences::level(c) == "hardcore";
    match (super::consequences::level(c), super::rep::word(c)) {
        ("relaxed", _) => None,
        (_, "famous") => Some(if hard { 6 } else { 8 }),
        (_, "respected") => Some(if hard { 5 } else { 6 }),
        _ => Some(if hard { 3 } else { 4 }),
    }
}

pub fn sponsor_rule(c: &Career) -> SponsorRule {
    let floor = if super::consequences::level(c) == "relaxed" { 75 } else { 50 };
    SponsorRule { floor, cap: 150, drop_after: pull_after(c) }
}

/// This season's league matches of yours with a result, in order: 1 a win, -1 a loss, 0 a tie
fn league_results(c: &Career) -> Vec<i8> {
    c.nights.iter().filter(|n| n.kind == "match" && n.state == "done").filter_map(|n| n.result.as_ref()).map(|o| (o.score[0] as i64 - o.score[1] as i64).signum() as i8).collect()
}

/// The last four league matches: (wins, losses)
pub fn sponsor_form(c: &Career) -> (i32, i32) {
    let r = league_results(c);
    let last = &r[r.len().saturating_sub(SPONSOR_FORM)..];
    (last.iter().filter(|x| **x > 0).count() as i32, last.iter().filter(|x| **x < 0).count() as i32)
}

/// League matches lost in a row, the latest last
pub fn losing_run(c: &Career) -> usize {
    league_results(c).iter().rev().take_while(|x| **x < 0).count()
}

/// The reputation's step in the sponsor's pay, in percent
pub fn rep_step(c: &Career) -> i32 {
    match super::rep::word(c) {
        "shady" => -20,
        "respected" => 10,
        "famous" => 20,
        _ => 0,
    }
}

/// What the sponsor pays now, in percent of its pay at an even record
pub fn share(c: &Career) -> i32 {
    let (w, l) = sponsor_form(c);
    let r = sponsor_rule(c);
    (100 + SPONSOR_STEP * (w - l) + rep_step(c)).clamp(r.floor, r.cap)
}

/// The division's sponsor pulled out this season (career extra "sponsorGone" {who, season, year})
pub fn sponsor_gone(c: &Career) -> bool {
    c.extra.get("sponsorGone").is_some_and(|g| g["season"].as_str() == Some(c.season.as_str()) && g["year"].as_u64() == Some(c.year as u64))
}

/// The division's sponsor paying you now (who, its pay at an even record): none in Open, none
/// after it pulled out this season
pub fn current_sponsor(c: &Career) -> Option<(&'static str, i32)> {
    let div = c.league.as_ref().map(|s| s.division.clone()).filter(|d| !d.is_empty()).unwrap_or_else(|| "open".into());
    sponsor(&div).filter(|_| !sponsor_gone(c))
}

/// A losing run this long, and the reputation under Respected: the sponsor pulls out
pub fn pulls_out(c: &Career) -> bool {
    sponsor_rule(c).drop_after.is_some_and(|n| losing_run(c) >= n)
}

/// The sponsor for the page: who, what it pays a week now and why, how close it is to pulling out
/// (None in Open and after it pulled out: `gone_view`)
pub fn sponsor_view(c: &Career) -> Option<Value> {
    let (who, base) = current_sponsor(c)?;
    let r = sponsor_rule(c);
    let (w, l) = sponsor_form(c);
    let pct = share(c);
    let at_risk = r.drop_after.is_some_and(|n| losing_run(c) + 1 >= n);
    Some(json!({"who": who, "pays": super::length::per_week(c, (base * pct + 50) / 100), "base": super::length::per_week(c, base), "pct": pct, "floor": r.floor, "cap": r.cap,
        "wins": w, "losses": l, "repStep": rep_step(c), "run": losing_run(c), "dropAfter": r.drop_after, "atRisk": at_risk}))
}

/// League matches won in a row, the latest last
pub fn winning_run(c: &Career) -> usize {
    league_results(c).iter().rev().take_while(|x| **x > 0).count()
}

/// The local sponsor that backs you after the division's pulled out, this season (career extra
/// "comebackSponsor" {who: a rep.rs local_name, the regional name as written (an older key in older
/// saves), pays, season, year}): (who, its pay)
pub fn comeback(c: &Career) -> Option<(String, i32)> {
    let s = c.extra.get("comebackSponsor")?;
    (s["season"].as_str() == Some(c.season.as_str()) && s["year"].as_u64() == Some(c.year as u64)).then(|| (s["who"].as_str().unwrap_or("").to_string(), s["pays"].as_i64().unwrap_or(0) as i32))
}

/// The sponsor that pulled out this season, for the page: {who, run, winRun, winsNeeded,
/// comeback: {who, pays} once a local one backs you} (None while one pays)
pub fn gone_view(c: &Career) -> Option<Value> {
    let mut v = sponsor_gone(c).then(|| c.extra.get("sponsorGone").cloned()).flatten()?;
    v["winRun"] = json!(winning_run(c));
    v["winsNeeded"] = json!(COMEBACK_WINS);
    v["comeback"] = json!(comeback(c).map(|(who, pays)| json!({"who": who, "pays": super::length::per_week(c, pays)})));
    Some(v)
}

/// Whether the clan keeps its server and Vent (both on unless turned off)
pub fn wants(c: &Career, what: &str) -> bool {
    c.extra.get("keep").and_then(|k| k.get(what)).and_then(|v| v.as_bool()).unwrap_or(true)
}

pub fn set_wants(c: &mut Career, what: &str, on: bool) {
    let k = c.extra.entry("keep").or_insert_with(|| json!({}));
    k[what] = json!(on);
}

/// A match week's money: chip-ins and the sponsor in, the server and Vent out (each only if the
/// fund has it then); what went without hits morale. Returns the week's lines.
pub fn week(c: &mut Career, night: &str) -> Vec<Value> {
    let mut lines = Vec::new();
    // (Hardcore: the server and Vent first, from what's in the fund, the chip-ins after; S-06)
    if super::consequences::bills_first(c) {
        bills(c, night, &mut lines);
        income(c, &mut lines);
    } else {
        income(c, &mut lines);
        bills(c, night, &mut lines);
    }
    // (spare change and small donations: the fund moves a little by itself, after the bills so it
    // never decides whether they're paid; C-024)
    let d = drift(c);
    c.fund += d;
    lines.push(json!({"key": "money.drift", "amount": d}));
    let entry = json!({"week": c.week, "season": c.season, "year": c.year, "night": night, "lines": lines.clone(), "fund": c.fund});
    let ledger = c.extra.entry("ledger").or_insert_with(|| json!([]));
    if let Some(a) = ledger.as_array_mut() {
        a.push(entry);
        let n = a.len();
        if n > 12 {
            a.drain(..n - 12);
        }
    }
    lines
}

/// The week's money in: chip-ins, the division's sponsor, a local one
fn income(c: &mut Career, lines: &mut Vec<Value>) {
    let me = c.clan.id.clone();
    let div = c.league.as_ref().map(|s| s.division.clone()).filter(|d| !d.is_empty()).unwrap_or_else(|| "open".into());
    let payers = c.players.iter().filter(|p| p.clan == me && p.morale >= 0).count() as i32;
    if payers > 0 {
        let each = super::length::per_week(c, CHIP_IN);
        c.fund += payers * each;
        lines.push(json!({"key": "money.chipIn", "amount": payers * each, "count": payers}));
    }
    // (the division's sponsor: its pay moved by your results and reputation; a losing run can make
    // it pull out for the rest of the season, said in the ledger the week it does)
    // (pulled out: three league wins in a row and a local one backs you for the rest of the season,
    // at half the division sponsor's pay, said in the league news)
    if let Some((_, base)) = sponsor(&div).filter(|_| sponsor_gone(c)) {
        if comeback(c).is_none() && winning_run(c) >= COMEBACK_WINS {
            // (a name from the clan's home country, the same for this career and season: rep.rs)
            let who = super::rep::local_name(c, &format!("comeback/{}/{}", c.season, c.year));
            c.extra.insert("comebackSponsor".into(), json!({"who": who, "pays": (base * COMEBACK_PCT + 50) / 100, "season": c.season, "year": c.year}));
            let (clan, week) = (c.clan.name.clone(), c.week);
            if let Some(s) = c.league.as_mut() {
                s.news.push(super::season::News { week, key: "news.comebackLocal".into(), args: json!({"sponsor": super::rep::local_display(&who), "clan": clan}).as_object().cloned().unwrap_or_default() });
            }
            super::looks::sync_sponsor(c);
        }
        if let Some((who, pays)) = comeback(c) {
            let pay = super::length::per_week(c, pays);
            c.fund += pay;
            lines.push(json!({"key": "money.sponsor", "amount": pay, "who": who}));
        }
    }
    if let Some((who, base)) = sponsor(&div).filter(|_| !sponsor_gone(c)) {
        if pulls_out(c) {
            let run = losing_run(c);
            c.extra.insert("sponsorGone".into(), json!({"who": who, "season": c.season, "year": c.year, "run": run}));
            lines.push(json!({"key": "money.sponsorGone", "amount": 0, "who": who, "count": run}));
            super::looks::sync_sponsor(c);
        } else {
            let pay = super::length::per_week(c, (base * share(c) + 50) / 100);
            c.fund += pay;
            lines.push(json!({"key": "money.sponsor", "amount": pay, "who": who}));
        }
    }
    // (a local sponsor drawn by your crowds, below Main: rep.rs)
    if let Some((who, pay)) = super::rep::local_pay(c) {
        lines.push(json!({"key": "money.sponsor", "amount": pay, "who": who}));
    }
}

/// The week's bills: the server and Vent you keep, each only if the fund has it then; what went
/// without hits morale
fn bills(c: &mut Career, night: &str, lines: &mut Vec<Value>) {
    let me = c.clan.id.clone();
    for (what, cost) in [("server", SERVER), ("vent", VENT)] {
        let cost = super::length::per_week(c, cost);
        let wanted = wants(c, what);
        if wanted && c.fund >= cost {
            c.fund -= cost;
            lines.push(json!({"key": format!("money.{what}"), "amount": -cost}));
            continue;
        }
        lines.push(json!({"key": format!("money.no_{what}"), "amount": 0, "broke": wanted}));
        let ours: Vec<String> = c.players.iter().filter(|p| p.clan == me && !p.bench).map(|p| p.id.clone()).collect();
        match what {
            // (someone complains about the ping on their server)
            "server" => {
                if let Some(id) = ours.iter().max_by_key(|id| c.player(id).map(|p| p.stats.aggression).unwrap_or(0)) {
                    let id = id.clone();
                    if let Some(p) = c.player_mut(&id) {
                        p.morale = (p.morale - 1).clamp(-5, 5);
                    }
                    super::story::say(c, "#clan", &id, "irc.noServer", json!({}), night);
                }
            }
            // (typing the calls)
            _ => {
                for id in &ours {
                    if let Some(p) = c.player_mut(id) {
                        p.morale = (p.morale - 1).clamp(-5, 5);
                    }
                }
                if let Some(id) = ours.first() {
                    let id = id.clone();
                    super::story::say(c, "#clan", &id, "irc.noVent", json!({}), night);
                }
            }
        }
    }
}

/// One spend or income outside the week's money (gear, a cup, a transfer), in the ledger
/// One money move outside the week's bills (a cup, gear, a Locker room spend, the season's prize
/// and entry fee, the World Cyber Gathering): its own entry, stamped with the week and season it's in
pub fn ledger(c: &mut Career, line: Value) {
    ledger_lines(c, vec![line]);
}

/// Several moves of one moment as one entry (the season's turn: last season's prize, the new entry fee)
pub fn ledger_lines(c: &mut Career, lines: Vec<Value>) {
    let entry = json!({"week": c.week, "season": c.season, "year": c.year, "night": "", "lines": lines, "fund": c.fund});
    let ledger = c.extra.entry("ledger").or_insert_with(|| json!([]));
    if let Some(a) = ledger.as_array_mut() {
        a.push(entry);
        let n = a.len();
        if n > 12 {
            a.drain(..n - 12);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_week_in_and_out_and_going_without() {
        let mut c = super::super::new_career("c-money", "cstrike", 1);
        // (the week's drift: the same all through this test, c.week doesn't move)
        let d = drift(&c);
        assert!((2..=5).contains(&d), "{d}");
        // Open: five members chip in $2 (all content), no sponsor; server $8 and Vent $2 out; the drift in
        let fund = c.fund;
        let lines = week(&mut c, "w1");
        assert_eq!(c.fund, fund + 10 - 8 - 2 + d);
        assert_eq!(lines.len(), 4);
        assert_eq!(lines[3], json!({"key": "money.drift", "amount": d}), "its own line, last");
        // a sulking member doesn't pay
        c.player_mut("nap").unwrap().morale = -2;
        let fund = c.fund;
        week(&mut c, "w2");
        assert_eq!(c.fund, fund + 8 - 10 + d);
        // Vent turned off: no cost, everyone's morale -1, a line in the channel
        set_wants(&mut c, "vent", false);
        let leek = c.player("leek").unwrap().morale;
        let fund = c.fund;
        week(&mut c, "w3");
        assert_eq!(c.fund, fund + 8 - 8 + d);
        assert_eq!(c.player("leek").unwrap().morale, (leek - 1).clamp(-5, 5));
        assert!(c.messages.iter().any(|m| m.key == "irc.noVent"));
        // broke: the server goes too (not wanted off: broke); the drift comes after the bills
        set_wants(&mut c, "vent", true);
        c.fund = 0;
        for p in c.players.iter_mut() {
            p.morale = -3;
        }
        let lines = week(&mut c, "w4");
        assert!(lines.iter().any(|l| l["key"] == "money.no_server" && l["broke"] == true));
        assert!(lines.iter().any(|l| l["key"] == "money.no_vent" && l["broke"] == true));
        assert_eq!(c.fund, d);
        // Main: a sponsor
        c.league.as_mut().unwrap().division = "main".into();
        let lines = week(&mut c, "w5");
        assert!(lines.iter().any(|l| l["key"] == "money.sponsor" && l["amount"] == 10));
        assert_eq!(c.extra["ledger"].as_array().unwrap().len(), 5);
    }

    /// Review item 5: going without the server or Vent costs morale and nothing else (no stat, no
    /// teamwork, no ping in the match): the server one starter, the most aggressive; Vent every
    /// starter, not the bench
    #[test]
    fn going_without_is_morale_only() {
        let mut c = super::super::new_career("c-without", "cstrike", 1);
        let me = c.clan.id.clone();
        let bench = c.players.iter().find(|p| p.clan == me).unwrap().id.clone();
        c.player_mut(&bench).unwrap().bench = true;
        for p in c.players.iter_mut() {
            p.morale = 0;
        }
        let before: Vec<(String, super::super::save::Stats)> = c.players.iter().map(|p| (p.id.clone(), p.stats.clone())).collect();
        let starters: Vec<String> = c.players.iter().filter(|p| p.clan == me && !p.bench).map(|p| p.id.clone()).collect();
        let angry = starters.iter().max_by_key(|id| c.player(id).unwrap().stats.aggression).unwrap().clone();
        set_wants(&mut c, "server", false);
        week(&mut c, "w1");
        for id in &starters {
            assert_eq!(c.player(id).unwrap().morale, if *id == angry { -1 } else { 0 }, "{id}");
        }
        set_wants(&mut c, "server", true);
        set_wants(&mut c, "vent", false);
        week(&mut c, "w2");
        for id in &starters {
            assert_eq!(c.player(id).unwrap().morale, if *id == angry { -2 } else { -1 }, "{id}");
        }
        assert_eq!(c.player(&bench).unwrap().morale, 0, "the bench doesn't use Vent");
        for (id, st) in &before {
            assert_eq!(&c.player(id).unwrap().stats, st, "no stat moves: {id}");
        }
    }

    /// The first `n` league matches of the season played at a score (the sponsor reads them)
    fn played(c: &mut Career, scores: &[[u32; 2]]) {
        let ids: Vec<String> = c.nights.iter().filter(|n| n.kind == "match").map(|n| n.id.clone()).collect();
        for (id, sc) in ids.iter().zip(scores) {
            let n = c.night_mut(id).unwrap();
            n.state = "done".into();
            n.result = Some(super::super::save::Outcome { score: *sc, ..Default::default() });
        }
    }

    /// Review item 4: the sponsor's pay follows the last four league matches and the reputation,
    /// within the level's floor and 150%; before this it was the division's flat $10 / $20 / $40
    #[test]
    fn the_sponsor_pays_by_results_and_reputation() {
        let mut c = super::super::new_career("c-sponsor", "cstrike", 1);
        c.league.as_mut().unwrap().division = "main".into();
        assert_eq!((share(&c), super::super::rep::word(&c)), (100, "unknown"), "an even start");
        played(&mut c, &[[13, 5], [13, 7], [13, 11], [13, 2], [5, 13]]);
        // the last four: three wins and a loss
        assert_eq!(sponsor_form(&c), (3, 1));
        assert_eq!(share(&c), 120);
        let lines = week(&mut c, "w5");
        assert!(lines.iter().any(|l| l["key"] == "money.sponsor" && l["amount"] == 12), "{lines:?}");
        // a good name on top, up to 150%
        c.extra.insert("rep".into(), json!(75));
        assert_eq!(share(&c), 140);
        played(&mut c, &[[13, 5], [13, 5], [13, 5], [13, 5], [13, 5]]);
        assert_eq!(share(&c), 150, "capped");
        // a bad run and a shady name: the floor (Standard 50%, Relaxed 75%)
        c.extra.insert("rep".into(), json!(10));
        played(&mut c, &[[2, 13], [2, 13], [2, 13], [2, 13], [2, 13]]);
        assert_eq!(share(&c), 50);
        c.consequences = "relaxed".into();
        assert_eq!(share(&c), 75);
        // the page: what it pays now, from what
        c.consequences = "standard".into();
        c.extra.insert("rep".into(), json!(30));
        played(&mut c, &[[2, 13], [13, 5], [13, 5], [13, 5], [13, 5]]);
        let v = sponsor_view(&c).unwrap();
        assert_eq!((v["pct"].as_i64(), v["pays"].as_i64(), v["base"].as_i64()), (Some(140), Some(14), Some(10)));
        // Invite's at an even record is still $40
        c.league.as_mut().unwrap().division = "invite".into();
        played(&mut c, &[[13, 5], [2, 13], [13, 5], [2, 13], [13, 5], [2, 13]]);
        assert_eq!(sponsor_view(&c).unwrap()["pays"], 40);
    }

    /// Review item 4: a losing run makes the sponsor pull out for the rest of the season (Unknown
    /// four, Hardcore three, never on Relaxed; a better name buys time), and it signs again next
    /// season
    #[test]
    fn a_losing_run_loses_the_sponsor() {
        let base = {
            let mut c = super::super::new_career("c-sponsorgone", "cstrike", 1);
            c.league.as_mut().unwrap().division = "premier".into();
            c
        };
        let mut s = base.clone();
        played(&mut s, &[[13, 5], [2, 13], [2, 13], [2, 13]]);
        assert!(sponsor_view(&s).unwrap()["atRisk"] == true, "three down: one more and it goes");
        let lines = week(&mut s, "w4");
        assert!(lines.iter().any(|l| l["key"] == "money.sponsor"), "Standard: three isn't four");
        played(&mut s, &[[13, 5], [2, 13], [2, 13], [2, 13], [2, 13]]);
        let lines = week(&mut s, "w5");
        assert!(lines.iter().any(|l| l["key"] == "money.sponsorGone" && l["amount"] == 0), "{lines:?}");
        assert!(!lines.iter().any(|l| l["key"] == "money.sponsor"));
        assert!(sponsor_gone(&s) && current_sponsor(&s).is_none() && sponsor_view(&s).is_none());
        assert_eq!(gone_view(&s).unwrap()["who"], "headsets");
        // gone for the season, wins or not
        played(&mut s, &[[13, 5], [2, 13], [2, 13], [2, 13], [2, 13], [13, 2]]);
        let lines = week(&mut s, "w6");
        assert!(!lines.iter().any(|l| l["key"].as_str().unwrap_or("").starts_with("money.sponsor")));
        // the next season it's back (a sponsorGone kept from another season doesn't count)
        s.season = "summer".into();
        assert!(!sponsor_gone(&s) && current_sponsor(&s).is_some());
        // Hardcore: three
        let mut h = base.clone();
        h.consequences = "hardcore".into();
        played(&mut h, &[[13, 5], [2, 13], [2, 13], [2, 13]]);
        assert!(pulls_out(&h));
        // a better name buys time, not loyalty: Respected six (Hardcore five), Famous eight (six)
        let mut r = base.clone();
        r.extra.insert("rep".into(), json!(50));
        played(&mut r, &[[2, 13], [2, 13], [2, 13], [2, 13], [2, 13]]);
        assert!(!pulls_out(&r) && sponsor_view(&r).unwrap()["atRisk"] == true, "Respected: five down, one more");
        played(&mut r, &[[2, 13], [2, 13], [2, 13], [2, 13], [2, 13], [2, 13]]);
        assert!(pulls_out(&r), "Respected: six");
        r.consequences = "hardcore".into();
        assert_eq!(pull_after(&r), Some(5));
        r.extra.insert("rep".into(), json!(90));
        assert_eq!(pull_after(&r), Some(6));
        r.consequences = "standard".into();
        assert_eq!(pull_after(&r), Some(8));
        r.extra.insert("rep".into(), json!(10));
        assert_eq!(pull_after(&r), Some(4), "Shady as Unknown");
        // Relaxed never loses it
        let mut x = base.clone();
        x.consequences = "relaxed".into();
        played(&mut x, &[[2, 13], [2, 13], [2, 13], [2, 13], [2, 13], [2, 13]]);
        assert!(!pulls_out(&x) && pull_after(&x).is_none() && sponsor_view(&x).unwrap()["atRisk"] == false);
    }

    /// The owner's comeback: after the sponsor pulled out, three league wins in a row bring a local
    /// sponsor (rep.rs local_name) at half the division's pay for the rest of the season, with a
    /// news line; the division's signs again next season
    #[test]
    fn three_wins_bring_a_local_sponsor_back() {
        let mut c = super::super::new_career("c-comeback", "cstrike", 1);
        c.league.as_mut().unwrap().division = "premier".into();
        c.clan.region = "de".into();
        played(&mut c, &[[2, 13], [2, 13], [2, 13], [2, 13]]);
        week(&mut c, "w4");
        assert!(sponsor_gone(&c));
        // two wins: not yet
        played(&mut c, &[[2, 13], [2, 13], [2, 13], [2, 13], [13, 5], [13, 5]]);
        let lines = week(&mut c, "w6");
        assert!(comeback(&c).is_none() && !lines.iter().any(|l| l["key"] == "money.sponsor"));
        assert_eq!((gone_view(&c).unwrap()["winRun"].as_u64(), gone_view(&c).unwrap()["winsNeeded"].as_u64()), (Some(2), Some(3)));
        // the third: a local one, $10 a week (half of Premier's $20), and the news says who
        played(&mut c, &[[2, 13], [2, 13], [2, 13], [2, 13], [13, 5], [13, 5], [13, 5]]);
        let fund = c.fund;
        let lines = week(&mut c, "w7");
        let (who, pays) = comeback(&c).expect("a local sponsor");
        assert!(super::super::rep::local_names("de").contains(&who.as_str()) && pays == 10, "a German one: {who}");
        assert!(lines.iter().any(|l| l["key"] == "money.sponsor" && l["amount"] == 10 && l["who"] == who.as_str()), "{lines:?}");
        assert!(lines.iter().any(|l| l["key"] == "money.sponsor") && c.fund > fund - 20, "it pays the week it signs");
        assert!(c.league.as_ref().unwrap().news.iter().any(|n| n.key == "news.comebackLocal" && n.args["sponsor"] == who.as_str() && n.args["clan"] == c.clan.name.as_str()));
        assert_eq!(gone_view(&c).unwrap()["comeback"]["who"], who.as_str());
        // it stays for the season and signs only once
        let lines = week(&mut c, "w8");
        assert_eq!(lines.iter().filter(|l| l["key"] == "money.sponsor").count(), 1);
        assert_eq!(c.league.as_ref().unwrap().news.iter().filter(|n| n.key == "news.comebackLocal").count(), 1);
        // another season: gone (the division's signs again)
        c.season = "summer".into();
        assert!(comeback(&c).is_none() && current_sponsor(&c).is_some());
    }

    /// S-06: Hardcore pays the server and Vent from the fund first, the chip-ins after; Standard
    /// as before
    #[test]
    fn hardcore_pays_the_bills_before_the_chip_ins() {
        let mut s = super::super::new_career("c-money", "cstrike", 1);
        s.fund = 5;
        let mut h = s.clone();
        h.consequences = "hardcore".into();
        let d = drift(&s);
        let lines = week(&mut s, "w1");
        assert!(!lines.iter().any(|l| l["broke"] == true), "Standard: the chip-ins pay them");
        assert_eq!(s.fund, 5 + 10 - 10 + d);
        let lines = week(&mut h, "w1");
        assert_eq!(lines[0], json!({"key": "money.no_server", "amount": 0, "broke": true}), "Hardcore: $5 can't pay the $8 server");
        assert_eq!(lines[1]["key"], "money.vent", "but it pays the $2 Vent");
        assert_eq!(lines[2]["key"], "money.chipIn", "the chip-ins after");
        let sum: i64 = lines.iter().map(|l| l["amount"].as_i64().unwrap()).sum();
        assert_eq!(h.fund as i64, 5 + sum, "every move in the ledger");
        // a fund that holds the bills: paid, the same money as Standard's
        let mut r = super::super::new_career("c-money", "cstrike", 1);
        r.consequences = "hardcore".into();
        r.fund = 20;
        let lines = week(&mut r, "w1");
        assert!(!lines.iter().any(|l| l["broke"] == true));
        assert_eq!(r.fund, 20 + 10 - 10 + d);
    }

    /// C-024: the fund moves by itself, +$2 to +$5 a week, the same for a career and week every
    /// time, and not the same every week
    #[test]
    fn the_fund_drifts_a_little_each_week() {
        let mut c = super::super::new_career("c-drift", "cstrike", 1);
        let mut seen = std::collections::BTreeSet::new();
        for w in 1..=12 {
            c.week = w;
            let d = drift(&c);
            assert!((DRIFT.0..=DRIFT.1).contains(&d), "week {w}: {d}");
            assert_eq!(d, drift(&c.clone()), "week {w}: the same every time");
            seen.insert(d);
        }
        assert!(seen.len() > 1, "it changes week to week: {seen:?}");
        // (the Playwright fixtures' weeks, edited in by hand: role.json +5, realtime-noshow.json +3)
        for (id, d) in [("c-20430-1", 5), ("c-20430-6", 3)] {
            let mut f = super::super::new_career(id, "cstrike", 1_765_000_000);
            f.week = 2;
            assert_eq!(drift(&f), d, "{id}");
        }
        // a five-member Open clan no longer sits still: the week nets the drift
        c.week = 3;
        let fund = c.fund;
        week(&mut c, "w3");
        assert_eq!(c.fund - fund, drift(&c));
    }
}
