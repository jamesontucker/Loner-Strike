//! What the bots type at the end of a Career night and while a teammate clutches (game feel
//! moments 3 and 6): template banks picked by each bot's personality (people.rs traits warmth,
//! temper from nerve, ego from aim), the result and the night's salty level. Authentic pub chat
//! of the era (US English): banter and a little salt, never slurs.
//!
//! The lines are picked before the night, so each bot gets one line for a win and one for a loss
//! (`leave=<bot>|<won>|<lost>|<second>|<quit>`); the plugin types the one that fits the result.
//! AI Conversation may replace these later: `Hook` is where it plugs in (not wired yet).

use super::super::save::{Career, Player};

/// A personality as the banks read it
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mood {
    /// -1 cold, 0 neutral, 1 warm
    pub warmth: i8,
    /// a short fuse (low nerve)
    pub hot: bool,
    /// thinks he carries (high aim)
    pub ego: bool,
}

pub fn mood(p: &Player) -> Mood {
    let warmth = p.traits.split_whitespace().find_map(|t| t.strip_prefix("warmth=")).map(|w| match w {
        "warm" => 1,
        "cold" => -1,
        _ => 0,
    });
    Mood { warmth: warmth.unwrap_or(0), hot: super::super::night::temper(p.stats.nerve) == "tilty", ego: p.stats.aim >= 78 }
}

/// A seeded pick: the same night and bot give the same line
fn pick<'a>(bank: &[&'a str], seed: &str, salt: &str) -> &'a str {
    let mut h: u32 = 2166136261;
    for b in seed.bytes().chain(salt.bytes()) {
        h = (h ^ b as u32).wrapping_mul(16777619);
    }
    h ^= h >> 15;
    bank[h as usize % bank.len()]
}

const GG_KIND: &[&str] = &["gg wp", "gg all", "ggs", "gg wp all, fun one", "gg :)", "gg, good games"];
const GG_WON_WARM: &[&str] = &["gg wp, close one", "ggs guys, that was fun", "gg! nice games all", "gg wp, rematch anytime"];
const GG_LOST_WARM: &[&str] = &["gg wp, you earned it", "gg, well played", "ggs, we'll get you next time", "gg wp, good luck in the playoffs"];
const GG_WON_EGO: &[&str] = &["gg, carried", "gg ez", "gg no re", "too easy, gg"];
const GG_WON_COLD: &[&str] = &["gg", "gg.", "k gg"];
const GG_LOST_COLD: &[&str] = &["gg", "gg.", "gg i guess"];
const SALTY_LOST: &[&str] = &["gg nice luck", "lag was insane tonight", "whatever, gg", "gg ez... for them", "that awp is so broken", "gg, our server next time"];
const SALTY_LOST_HOT: &[&str] = &["this server is trash", "unreal. gg", "how was that not a hs", "i'm done, gg", "reg is garbage tonight"];
const SALTY_WON: &[&str] = &["ez", "gg ez no re", "sit", "get good", "u mad?"];
const SECOND_WON: &[&str] = &["see you in the playoffs", "same time next week?", "post the demo on the forum", "screenshot that scoreboard", "who's up for a pub after?"];
const SECOND_LOST: &[&str] = &["need to practice that b site", "rematch next week?", "my mouse died round 12 btw", "we'll get you on nuke", "gonna watch the demo"];
const SECOND_RIVAL: &[&str] = &["see you on the forum", "this isn't over", "enjoy it while it lasts", "check our site tomorrow"];
const QUIT_KIND: &[&str] = &["Quit: gg", "Quit: Leaving", "Quit: sleep", "Quit: brb food", "Quit: work tomorrow", "Quit: mom needs the phone line", "Quit: Connection reset by peer", "Quit: Ping timeout", "Quit: school in 6 hours", "Quit: off to #pickup"];
const QUIT_SALTY: &[&str] = &["Quit: rigged", "Quit: uninstalling", "Quit: server sucks", "Quit: whatever", "Quit: ragequit.exe"];
// ("{left}": the plugin puts in how many the clutcher still faces, so "1 left" is never said with 3 alive)
const DEAD_DURING: &[&str] = &["come on {n}", "u got this", "he's low!!", "plz plz plz", "{left} left, go go", "{n} clutch it", "don't peek"];
const DEAD_WON: &[&str] = &["OMG {n}", "WHAT A CLUTCH", "hahaha {n}!!", "nice nice nice", "sick", "{n} is a god"];
const DEAD_LOST: &[&str] = &["nt", "unlucky", "so close", "nt {n}", "ahh"];
const DEAD_LOST_SALTY: &[&str] = &["how do you miss that", "ugh", "why'd he peek", "lol"];

/// The night's salt: "off" kind lines only, "light" a little, "on" full banter with rival callbacks
#[derive(Clone, Copy, PartialEq)]
pub enum Salt {
    Off,
    Light,
    On,
}

pub fn salt(level: &str) -> Salt {
    match level {
        "on" => Salt::On,
        "light" => Salt::Light,
        _ => Salt::Off,
    }
}

/// The gg line a bot types after a win or a loss
pub fn gg(m: Mood, won: bool, s: Salt, seed: &str) -> String {
    let roll = pick(&["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"], seed, "salt").parse::<u8>().unwrap_or(0);
    // how often the salty bank comes up: never, cold or hot ones sometimes, everyone with a reason
    let salty = match s {
        Salt::Off => false,
        Salt::Light => (m.hot || m.warmth < 0 || m.ego) && roll < 4,
        Salt::On => ((m.hot || m.warmth < 0 || m.ego) && roll < 7) || roll < 2,
    };
    let bank: &[&str] = match (won, salty) {
        (true, true) => SALTY_WON,
        (false, true) if m.hot => SALTY_LOST_HOT,
        (false, true) => SALTY_LOST,
        (true, false) if m.ego && s != Salt::Off => GG_WON_EGO,
        (true, false) if m.warmth > 0 => GG_WON_WARM,
        (true, false) if m.warmth < 0 => GG_WON_COLD,
        (false, false) if m.warmth > 0 => GG_LOST_WARM,
        (false, false) if m.warmth < 0 => GG_LOST_COLD,
        _ => GG_KIND,
    };
    pick(bank, seed, if won { "won" } else { "lost" }).to_string()
}

/// A second line (empty for the quiet ones on a Focused night)
pub fn second(m: Mood, won: bool, rival: bool, s: Salt, seed: &str) -> String {
    if s == Salt::Off && m.warmth <= 0 {
        return String::new();
    }
    if rival && s == Salt::On {
        return pick(SECOND_RIVAL, seed, "rival").to_string();
    }
    pick(if won { SECOND_WON } else { SECOND_LOST }, seed, "second").to_string()
}

pub fn quit(m: Mood, s: Salt, seed: &str) -> String {
    let salty = s != Salt::Off && (m.hot || (s == Salt::On && m.warmth < 0)) && pick(&["a", "b", "c"], seed, "q") == "a";
    pick(if salty { QUIT_SALTY } else { QUIT_KIND }, seed, "quit").to_string()
}

/// Dead chat while `clutcher` is last alive: during, after he wins it, after he loses it
pub fn dead(m: Mood, clutcher: &str, s: Salt, seed: &str) -> (String, String, String) {
    let n = |t: &str| t.replace("{n}", clutcher);
    let lost_bank = if s != Salt::Off && (m.hot || m.warmth < 0) { DEAD_LOST_SALTY } else { DEAD_LOST };
    (n(pick(DEAD_DURING, seed, "d")), n(pick(DEAD_WON, seed, "w")), n(pick(lost_bank, seed, "l")))
}

/// Where AI Conversation will plug in: given a bot and the moment, a line instead of the bank's
/// (None: the bank's line stays). Not wired yet: Career nights always use the banks.
#[allow(dead_code)]
pub type Hook = fn(c: &Career, bot: &Player, moment: &str) -> Option<String>;

/// A text value for career_feel.ini: no `|`, quotes or control characters, at most 120 bytes
pub fn clean(s: &str) -> String {
    let mut out: String = s.chars().filter(|ch| !matches!(ch, '|' | '"' | '\\') && !ch.is_control()).collect();
    while out.len() > 120 {
        out.pop();
    }
    out.trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn banks_follow_the_personality_and_the_salt() {
        let warm = Mood { warmth: 1, hot: false, ego: false };
        let hot = Mood { warmth: -1, hot: true, ego: true };
        for i in 0..40 {
            let seed = format!("m{i}");
            // kind nights: nobody salty
            let g = gg(hot, false, Salt::Off, &seed);
            assert!(!SALTY_LOST.contains(&g.as_str()) && !SALTY_LOST_HOT.contains(&g.as_str()), "{g}");
            // a warm bot is never salty, whatever the night
            let g = gg(warm, false, Salt::On, &seed);
            assert!(!SALTY_LOST_HOT.contains(&g.as_str()), "{g}");
            assert!(!quit(warm, Salt::On, &seed).contains("rigged"));
        }
        // with salt on, a hot-headed loser sometimes rages
        assert!((0..40).any(|i| SALTY_LOST_HOT.contains(&gg(hot, false, Salt::On, &format!("x{i}")).as_str())));
        let (d, w, l) = dead(warm, "[bH]Sable", Salt::Light, "s");
        assert!(!d.is_empty() && !w.is_empty() && !l.is_empty());
        assert!(DEAD_WON.iter().any(|x| x.replace("{n}", "[bH]Sable") == w));
        assert_eq!(clean("a|b\"c\nd"), "abcd");
        assert!(clean(&"x".repeat(200)).len() <= 120);
    }
}
