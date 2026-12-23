//! The Team tab's swaps (mockup v5 07-team): click one of the clan, then another.
//!
//! - **A starter and the bench**: they trade places, and the one coming in takes the position the
//!   other played (the slot keeps its job, as on the stage), so the bench player gets that
//!   position's bot style tonight (night.rs) and the one going out keeps his old one on the bench.
//! - **Two starters**: they trade positions.
//! - **You and a starter** ("you"): your starting position (role.rs) and his trade.
//! - Two on the bench, someone not in the clan, or a night being played: refused.

use super::save::Career;

/// Swaps `a` and `b` (player ids, or "you")
pub fn swap(c: &mut Career, a: &str, b: &str) -> Result<(), String> {
    if a == b {
        return Err(crate::i18n::Msg::new("career.swapSame", "Pick two different people to swap.").en());
    }
    // (a night's teams are set when its game starts, warmup included, and stay till it ends: the
    // game was started with them, and half-time keeps them)
    if c.nights.iter().any(|n| n.state == "playing" || n.state == "simulating") {
        return Err(crate::i18n::Msg::new("career.lineupLocked", "Lineups lock once a night starts, warmup included: the game was started with these teams. Change it after this night ends, before you press Play on the next one.").en());
    }
    let me = c.clan.id.clone();
    let member = |id: &str| c.players.iter().find(|p| p.id == id && p.clan == me).map(|p| (p.bench, p.pos.clone()));
    if a == "you" || b == "you" {
        let other = if a == "you" { b } else { a };
        if super::role::coach(c) {
            return Err(crate::i18n::Msg::new("career.swapCoach", "You coach this clan: you don't have a position to swap.").en());
        }
        let Some((bench, his)) = member(other) else { return Err(crate::i18n::Msg::new("career.notMember", "That player isn't in your clan.").en()) };
        if bench {
            return Err(crate::i18n::Msg::new("career.swapYouBench", "You can only swap positions with one of the five.").en());
        }
        let mine = super::role::pos(c);
        super::role::set(c, None, Some(&his), None)?;
        c.player_mut(other).expect("member").pos = mine;
        return Ok(());
    }
    let (Some((ab, apos)), Some((bb, bpos))) = (member(a), member(b)) else { return Err(crate::i18n::Msg::new("career.notMember", "That player isn't in your clan.").en()) };
    if ab && bb {
        return Err(crate::i18n::Msg::new("career.swapBench", "Both are on the bench. Pick one of the five.").en());
    }
    // (a player banned by a cheating verdict can't come in until the season's turn: accuse.rs)
    if let Some(p) = [(a, ab), (b, bb)].iter().find(|(_, bench)| *bench).and_then(|(id, _)| c.player(id)).filter(|p| super::accuse::banned(p)) {
        return Err(crate::i18n::Msg::new("career.swapBanned", "{{name}} is banned for the rest of the season after the cheating claim, and can play again next season.").arg("name", &p.name).en());
    }
    let pa = c.player_mut(a).expect("member");
    pa.bench = bb;
    pa.pos = bpos;
    let pb = c.player_mut(b).expect("member");
    pb.bench = ab;
    pb.pos = apos;
    // (the caller swapped to the bench: the best of the five calls now, and says so in #clan; role.rs)
    super::role::mend_caller(c);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn career() -> Career {
        super::super::new_career("c-1", "cstrike", 1)
    }
    fn at(c: &Career, id: &str) -> (bool, String) {
        let p = c.player(id).unwrap();
        (p.bench, p.pos.clone())
    }

    #[test]
    fn the_bench_comes_in_and_takes_the_position() {
        let mut c = career();
        assert_eq!((at(&c, "leek"), at(&c, "ethan")), ((false, "entry".into()), (true, "support".into())));
        swap(&mut c, "ethan", "leek").unwrap();
        assert_eq!((at(&c, "leek"), at(&c, "ethan")), ((true, "support".into()), (false, "entry".into())));
        // tonight's five follow (night.rs lineup)
        let n = c.next_night().unwrap().clone();
        let [home, _] = super::super::night::lineup(&c, &n);
        assert!(home.iter().any(|p| p.id == "ethan") && !home.iter().any(|p| p.id == "leek"));
    }

    #[test]
    fn two_starters_trade_positions_and_you_trade_yours() {
        let mut c = career();
        swap(&mut c, "nap", "celery").unwrap();
        assert_eq!((at(&c, "nap"), at(&c, "celery")), ((false, "support".into()), (false, "awp".into())));
        assert_eq!(super::super::role::pos(&c), "anchor");
        swap(&mut c, "you", "celery").unwrap();
        assert_eq!((super::super::role::pos(&c).as_str(), at(&c, "celery").1.as_str()), ("awp", "anchor"));
    }

    #[test]
    fn the_caller_swapped_to_the_bench_hands_over_to_the_best_of_the_five() {
        let mut c = career();
        super::super::role::set(&mut c, None, None, Some("leek")).unwrap();
        let msgs = c.messages.len();
        swap(&mut c, "ethan", "leek").unwrap();
        let now = super::super::role::caller(&c);
        assert_ne!(now, "leek", "a benched caller doesn't call");
        assert_eq!(Some(now.clone()), super::super::role::best_caller(&c));
        assert_eq!(c.extra["role"]["caller"], serde_json::json!(now), "saved as the caller");
        let m = c.messages.last().filter(|_| c.messages.len() == msgs + 1).expect("#clan says so");
        assert_eq!((m.chan.as_str(), m.who.as_str(), m.key.as_str()), ("#clan", now.as_str(), "role.irc.callerBenched"));
        // tonight's night file names him
        let n = c.next_night().unwrap().clone();
        let [home, _] = super::super::night::lineup(&c, &n);
        let lines = super::super::role::ini_lines(&c, &n, &home, true);
        let name = super::super::clan::game_name(&c, c.player(&now).unwrap());
        assert!(lines.contains(&format!("caller={name}")), "{lines:?}");
    }

    #[test]
    fn a_caller_benched_any_other_way_is_mended_on_save_and_load() {
        let mut c = career();
        super::super::role::set(&mut c, None, None, Some("leek")).unwrap();
        // (a story or tryouts benches him: no swap, no mend at the time)
        c.player_mut("leek").unwrap().bench = true;
        c.player_mut("ethan").unwrap().bench = false;
        assert_ne!(super::super::role::caller(&c), "leek", "already not him for the night file");
        let d = std::env::temp_dir().join(format!("ls-career-callerbench-{}", std::process::id()));
        super::super::save::save_to(&d, &c).unwrap();
        let (back, _) = super::super::save::load_from(&d).unwrap();
        let _ = std::fs::remove_dir_all(&d);
        let now = back.extra["role"]["caller"].as_str().unwrap().to_string();
        assert!(now != "leek" && !back.player(&now).unwrap().bench, "saved with one of the five calling: {now}");
        assert!(back.messages.iter().any(|m| m.key == "role.irc.callerBenched" && m.who == now), "and #clan says so");
    }

    #[test]
    fn what_cant_be_swapped() {
        let mut c = career();
        assert!(swap(&mut c, "leek", "leek").is_err());
        assert!(swap(&mut c, "leek", "lawnchair").is_err(), "not yours");
        assert!(swap(&mut c, "you", "ethan").is_err(), "you swap with the five only");
        c.player_mut("nap").unwrap().bench = true;
        assert!(swap(&mut c, "nap", "ethan").is_err(), "two on the bench");
        c.player_mut("nap").unwrap().bench = false;
        super::super::role::set(&mut c, Some("coach"), None, None).unwrap();
        assert!(swap(&mut c, "you", "nap").is_err(), "a coach has no position");
        c.nights[0].state = "playing".into();
        assert!(swap(&mut c, "nap", "ethan").is_err(), "not during a night");
        assert_eq!(at(&c, "nap"), (false, "awp".into()), "nothing changed");
    }
}
