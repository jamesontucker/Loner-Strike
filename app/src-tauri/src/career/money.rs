//! The clan fund week to week (CAREER-PLAN.md 2.10, Slice 6): one number with clear uses.
//!
//! - **In**: members chip in each match week ($2 each who's at least content), and from Main up a
//!   sponsor (a LAN café, then a headset brand, then a hardware brand) who pays each week.
//! - **Out**: your server ($8 a week) and Vent ($2). Off, or when the fund can't pay, they're gone
//!   for the week: no server and someone complains about the ping (morale -1); no Vent and the
//!   clan types its calls (everyone's morale -1, so nerve and a little aim, people.rs).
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
    if let Some((who, pay)) = sponsor(&div) {
        let pay = super::length::per_week(c, pay);
        c.fund += pay;
        lines.push(json!({"key": "money.sponsor", "amount": pay, "who": who}));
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
