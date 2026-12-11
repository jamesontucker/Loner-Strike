//! The match report in the game's MOTD window (game feel moment 2): a 2005 stats-site page
//! (FragStats / Psychostats look) for one night, from the night's result (career_result.json) and
//! what gm_careerfeel saw (career_feel_result.json). Plain HTML with inline styles: no scripts,
//! no web fonts, fixed widths of about 720 px, because CS 1.6's MOTD browser is an old one.
//! Focused ("light"): the score, the ratings and the ladder only; Standard: the full report and
//! one quote; Full: two quotes.

use super::super::people::rating;
use super::super::save::{Career, Line, Night, Outcome};
use serde_json::Value;

/// What the page shows beyond the result
#[derive(Default)]
pub struct Extra {
    /// "light" short, "on" full
    pub level: String,
    pub quotes: usize,
    /// your place in the league before tonight and now (1-based; 0 unknown), and theirs
    pub ladder: Option<([u32; 2], [u32; 2])>,
    /// looks unlocked tonight: (what, who)
    pub looks: Vec<(String, String)>,
    /// career_feel_result.json (clutches, money, HLTV peak), when there is one
    pub feel: Option<Value>,
    pub title: String,
    pub when: String,
}

fn e(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn place(n: u32) -> String {
    match n {
        0 => "-".into(),
        n if n % 10 == 1 && n % 100 != 11 => format!("{n}st"),
        n if n % 10 == 2 && n % 100 != 12 => format!("{n}nd"),
        n if n % 10 == 3 && n % 100 != 13 => format!("{n}rd"),
        n => format!("{n}th"),
    }
}

/// A player's best clutch tonight ("1v3"), from the round log or the plugin's list
fn clutch_of(o: &Outcome, feel: Option<&Value>, l: &Line, team: usize) -> String {
    let mut best = 0u32;
    for r in &o.log {
        if r.clutch == l.name && r.w == team as i8 && r.vs > best {
            best = r.vs;
        }
    }
    if let Some(list) = feel.and_then(|f| f["clutches"].as_array()) {
        for c in list {
            if c["who"].as_str() == Some(l.name.as_str()) && c["won"].as_i64() == Some(1) {
                best = best.max(c["vs"].as_u64().unwrap_or(0) as u32);
            }
        }
    }
    if best == 0 {
        if l.clutch > 0 {
            "yes".into()
        } else {
            "&ndash;".into()
        }
    } else {
        format!("1v{best}")
    }
}

fn money_of(feel: Option<&Value>, l: &Line) -> Option<i64> {
    feel?["money"].as_array()?.iter().find(|m| m["who"].as_str() == Some(l.name.as_str()))?["earned"].as_i64()
}

fn dollars(n: i64) -> String {
    let s = n.abs().to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    format!("${out}")
}

/// One or two quotes: their best player on their forum, one of yours in the Locker room
fn quotes(o: &Outcome, us_tag: &str, n: usize) -> Vec<(String, String, String)> {
    let won = o.score[0] > o.score[1];
    let close = (o.score[0] as i64 - o.score[1] as i64).abs() <= 3;
    let star = |t: usize| o.teams[t].iter().max_by(|a, b| rating(a).total_cmp(&rating(b))).map(|l| l.name.clone());
    let mut out = Vec::new();
    if let Some(s) = star(1) {
        let line = match (won, close) {
            (true, true) => "one lucky round. see you in the playoffs",
            (true, false) => "off night. our server next time",
            (false, true) => "gg, that was a fight",
            (false, false) => "too easy, thanks for the practice",
        };
        out.push((s, "on their forum".to_string(), line.to_string()));
    }
    if let Some(s) = o.teams[0].iter().filter(|l| l.id != "you").max_by(|a, b| rating(a).total_cmp(&rating(b))).map(|l| l.name.clone()) {
        let line = match (won, close) {
            (true, true) => "told you B was free all night",
            (true, false) => "that's how we play every week",
            (false, true) => "two rounds. two rounds from it",
            (false, false) => "we watch the demo tomorrow. all of us",
        };
        out.push((s, "in the Locker room".to_string(), line.to_string()));
    }
    let _ = us_tag;
    out.truncate(n);
    out
}

/// The page
pub fn html(c: &Career, n: &Night, o: &Outcome, x: &Extra) -> String {
    let full = x.level != "light";
    let them = c.clan_name(&n.vs);
    let feel = x.feel.as_ref();
    let all: Vec<&Line> = o.teams.iter().flatten().collect();
    let mvp = all.iter().max_by(|a, b| rating(a).total_cmp(&rating(b))).map(|l| l.name.clone()).unwrap_or_default();
    let peak = feel.and_then(|f| f["hltv"]["peak"].as_u64()).unwrap_or(0);
    let mr = format!("MR{}", n.maxrounds / 2);
    let mut h = String::new();
    h.push_str("<html><head><title>Match report</title><style>table,td,div{font-family:Verdana,Tahoma,Arial,sans-serif;font-size:11px}</style></head><body bgcolor=\"#0b1220\" style=\"margin:0;padding:8px;background:#0b1220;color:#c9d3e0;font-family:Verdana,Tahoma,Arial,sans-serif;font-size:11px\">");
    h.push_str("<table width=\"720\" cellpadding=\"0\" cellspacing=\"0\" border=\"0\" style=\"border:1px solid #2c4a7a;background:#111b2e\">");
    // header bar
    h.push_str(&format!(
        "<tr><td style=\"background:#1f3a66;padding:5px 8px;color:#fff;font-weight:bold;font-size:11px\">{} <span style=\"font-weight:normal;color:#c9d3e0\">&middot; match report</span></td><td align=\"right\" style=\"background:#1f3a66;padding:5px 8px;color:#9fb4d4;font-size:10px\">stats by Loner-Strike</td></tr>",
        e(&x.title.to_uppercase())
    ));
    // the score
    h.push_str(&format!(
        "<tr><td colspan=\"2\" style=\"padding:10px 12px\"><table width=\"100%\" cellpadding=\"0\" cellspacing=\"0\"><tr><td width=\"40%\" style=\"color:#fff;font-weight:bold;font-size:14px\">{}</td><td width=\"20%\" align=\"center\" style=\"color:#ffc23c;font-weight:bold;font-size:24px\">{} : {}</td><td width=\"40%\" align=\"right\" style=\"color:#fff;font-weight:bold;font-size:14px\">{}</td></tr><tr><td colspan=\"3\" align=\"center\" style=\"color:#8d9bb0;font-size:10px;padding-top:3px\">{} &middot; {} {}{}</td></tr></table></td></tr>",
        e(&c.clan.name),
        o.score[0],
        o.score[1],
        e(&them),
        e(&o.map),
        mr,
        if x.when.is_empty() { String::new() } else { format!("&middot; {}", e(&x.when)) },
        if peak > 0 { format!(" &middot; HLTV peak {}", dollars(peak as i64).trim_start_matches('$')) } else { String::new() }
    ));
    // the table
    let th = |t: &str, align: &str| format!("<td align=\"{align}\" style=\"background:#22385c;color:#fff;font-weight:bold;padding:4px 6px\">{t}</td>");
    h.push_str("<tr><td colspan=\"2\" style=\"padding:0 8px 8px 8px\"><table width=\"704\" cellpadding=\"0\" cellspacing=\"1\" style=\"background:#0b1220\"><tr>");
    h.push_str(&th("Player", "left"));
    h.push_str(&th("Rating", "right"));
    h.push_str(&th("K", "right"));
    h.push_str(&th("D", "right"));
    if full {
        for (t, a) in [("Dmg/rnd", "right"), ("HS%", "right"), ("Entries", "right"), ("Clutch", "center"), ("Money", "right")] {
            h.push_str(&th(t, a));
        }
    }
    h.push_str("</tr>");
    for (team, lines) in o.teams.iter().enumerate() {
        let mut sorted: Vec<&Line> = lines.iter().collect();
        sorted.sort_by(|a, b| rating(b).total_cmp(&rating(a)));
        for l in sorted {
            let bg = if team == 0 { "#16233b" } else { "#131c2c" };
            let gold = l.name == mvp;
            let td = |v: String, align: &str| format!("<td align=\"{align}\" style=\"background:{bg};padding:3px 6px;color:{}\">{v}</td>", if gold { "#ffc23c" } else { "#c9d3e0" });
            h.push_str("<tr>");
            let mvp_tag = if gold && full { " <span style=\"background:#ffc23c;color:#1a1300;font-size:9px;padding:0 3px\">MVP</span>" } else { "" };
            h.push_str(&td(format!("{}{mvp_tag}", e(&l.name)), "left"));
            h.push_str(&td(format!("{:.2}", rating(l)), "right"));
            h.push_str(&td(l.k.to_string(), "right"));
            h.push_str(&td(l.d.to_string(), "right"));
            if full {
                let r = l.rounds.max(1);
                h.push_str(&td(format!("{}", l.dmg / r), "right"));
                h.push_str(&td(format!("{}", if l.k > 0 { l.hs * 100 / l.k } else { 0 }), "right"));
                h.push_str(&td(l.ok.to_string(), "right"));
                h.push_str(&td(clutch_of(o, feel, l, team), "center"));
                h.push_str(&td(money_of(feel, l).map(dollars).unwrap_or_else(|| "&ndash;".into()), "right"));
            }
            h.push_str("</tr>");
        }
    }
    h.push_str("</table></td></tr>");
    // ladder and looks
    let box_ = |title: &str, body: &str| format!("<td width=\"50%\" valign=\"top\" style=\"padding:0 4px\"><table width=\"100%\" cellpadding=\"5\" cellspacing=\"0\" style=\"border:1px solid #2c4a7a;background:#0f1a2c\"><tr><td style=\"color:#ffc23c;font-weight:bold;font-size:10px\">{title}</td></tr><tr><td style=\"color:#c9d3e0\">{body}</td></tr></table></td>");
    let ladder = match x.ladder {
        Some((us, th)) if us[0] > 0 || us[1] > 0 => {
            let arrow = if us[1] > 0 && us[0] > us[1] { format!(" <span style=\"color:#5fd35f\">&#9650;{}</span>", us[0] - us[1]) } else if us[1] > us[0] && us[0] > 0 { format!(" <span style=\"color:#e05a4a\">&#9660;{}</span>", us[1] - us[0]) } else { String::new() };
            let league = c.league.as_ref().map(|s| s.name.clone()).unwrap_or_default();
            format!("{}: <b>{}</b> &rarr; <b>{}</b>{arrow}<br>{}: {} &rarr; {}", e(&league), place(us[0]), place(us[1]), e(&them), place(th[0]), place(th[1]))
        }
        _ => "No table tonight.".into(),
    };
    h.push_str("<tr><td colspan=\"2\" style=\"padding:0 4px 8px 4px\"><table width=\"712\" cellpadding=\"0\" cellspacing=\"0\"><tr>");
    h.push_str(&box_("LADDER", &ladder));
    if full {
        let looks = if x.looks.is_empty() { "Nothing new tonight.".to_string() } else { x.looks.iter().map(|(w, who)| format!("{}: <b>{}</b>", e(w), e(who))).collect::<Vec<_>>().join("<br>") };
        h.push_str(&box_("LOOKS UNLOCKED", &looks));
    }
    h.push_str("</tr></table></td></tr>");
    if full && x.quotes > 0 {
        h.push_str("<tr><td colspan=\"2\" style=\"padding:6px 12px 10px 12px;border-top:1px dashed #2c4a7a\">");
        for (who, where_, line) in quotes(o, &c.clan.tag, x.quotes) {
            h.push_str(&format!("<div style=\"margin:2px 0\"><b style=\"color:#ffc23c\">{}</b> {}: &ldquo;{}&rdquo;</div>", e(&who), e(&where_), e(&line)));
        }
        h.push_str("</td></tr>");
    }
    h.push_str("</table></body></html>");
    h
}

/// The short text version (when the game can't open the link): a few lines
pub fn text(c: &Career, n: &Night, o: &Outcome) -> String {
    let mvp = o.teams.iter().flatten().max_by(|a, b| rating(a).total_cmp(&rating(b))).map(|l| format!("{} ({:.2})", l.name, rating(l))).unwrap_or_default();
    format!("{} {} - {} {}\n{}\nMVP: {mvp}", c.clan.name, o.score[0], o.score[1], c.clan_name(&n.vs), o.map)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn outcome() -> Outcome {
        let l = |name: &str, id: &str, k, d, hs, dmg, ok| Line { name: name.into(), id: id.into(), k, d, hs, dmg, ok, rounds: 30, ..Default::default() };
        Outcome {
            score: [16, 14],
            map: "de_dust2".into(),
            teams: [vec![l("[bH]Squishy", "squishy", 31, 17, 14, 2880, 4), l("[bH]You", "you", 24, 18, 12, 2430, 7)], vec![l("NS^lawnchair", "", 29, 19, 9, 2700, 5)]],
            log: vec![super::super::super::save::Round { w: 0, side: "CT".into(), clutch: "[bH]Squishy".into(), vs: 3, ..Default::default() }],
            ..Default::default()
        }
    }

    #[test]
    fn full_and_short_pages() {
        let c = crate::career::new_career("rep1", "cstrike", 1);
        let n = Night { id: "w6".into(), kind: "match".into(), vs: "ns".into(), maxrounds: 30, ..Default::default() };
        let o = outcome();
        let feel = serde_json::json!({"hltv": {"peak": 1284}, "money": [{"who": "[bH]Squishy", "earned": 41250}]});
        let x = Extra { level: "on".into(), quotes: 2, ladder: Some(([3, 2], [1, 1])), looks: vec![("Clutch decal".into(), "Squishy".into())], feel: Some(feel), title: "Lonernet Open".into(), when: "Sunday 9:00 pm".into() };
        let h = html(&c, &n, &o, &x);
        for want in ["16 : 14", "[bH]Squishy", "MVP", "1v3", "$41,250", "HLTV peak 1,284", "LOOKS UNLOCKED", "Clutch decal", "&#9650;1", "on their forum", "in the Locker room", "MR15"] {
            assert!(h.contains(want), "{want} missing");
        }
        assert!(!h.contains("<script") && !h.contains("@font-face"));
        let short = html(&c, &n, &o, &Extra { level: "light".into(), quotes: 2, ..Default::default() });
        assert!(short.contains("Rating") && !short.contains("Dmg/rnd") && !short.contains("on their forum"));
        assert!(text(&c, &n, &o).contains("16 - 14"));
        // one quote on Standard
        let one = html(&c, &n, &o, &Extra { level: "on".into(), quotes: 1, ..Default::default() });
        assert!(one.contains("on their forum") && !one.contains("in the Locker room"));
        // names are escaped
        let mut o2 = outcome();
        o2.teams[0][0].name = "<b>x".into();
        assert!(html(&c, &n, &o2, &x).contains("&lt;b&gt;x"));
    }
}
