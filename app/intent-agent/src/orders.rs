//! What the model writes, checked and put into words the bots' chat (gm_botchat) reads.
//!
//!   answer = "none" | cmd (" ; " cmd), three at most
//!   cmd    = who ": " act [" " arg] [" @" when]
//!   who    = a bot's short name ("a+b" for two) | all | any | rest | 1..4 | you (nobody named)
//!
//! The training data is made from the same rules (~/loner-strike-sim/intent2: ls2.py, jail.py); a
//! name or place that isn't in the game, or an order that doesn't exist, drops the whole answer.

pub const WHOS: &[&str] = &["you", "all", "any", "rest", "1", "2", "3", "4"];
const SPOTS: &[&str] = &["a", "b", "site", "mid", "there", "me", "back", "flank", "bomb", "hostages", "in"];
const GUNS: &[&str] = &["gun", "awp", "ak", "m4", "deagle", "scout", "famas", "galil", "mp5", "shotgun", "para", "this"];

/// Jailbreak: the act, and gm_botchat's words for it. (What gets someone killed - "X is a rebel",
/// "kill the rebel" - is never the model's to say.)
const JAIL: &[(&str, &str)] = &[
    ("jb_open", "open the cells"), ("jb_out", "everyone out"), ("jb_cells", "go back to your cells"), ("jb_follow", "follow me"),
    ("jb_come", "come here"), ("jb_stay", "freeze"), ("jb_goto aim", "everyone go over there"), ("jb_goto pool", "everyone go to the pool"),
    ("jb_goto yard", "everyone go to the yard"), ("jb_lineup me", "line up"), ("jb_lineup wall", "get up against that wall"),
    ("jb_crouch", "get down"), ("jb_stand", "stand up"), ("jb_jump", "jump up and down"), ("jb_away", "face the wall"),
    ("jb_look", "look at me"), ("jb_up", "look up"), ("jb_down", "look down"), ("jb_drop", "drop your weapons"),
    ("jb_spin", "spin around"), ("jb_dance", "everybody dance"), ("jb_freeday", "it's a freeday"), ("jb_race", "race to over there"),
    ("jb_box", "you two box"), ("jb_simon", "let's play simon says"), ("jb_redlight", "let's play red light green light"),
    ("jb_hide", "let's play hide and seek"), ("jb_react jump", "last one to jump dies"), ("jb_react crouch", "last one to crouch dies"),
    ("jb_stop", "game over"), ("jb_cancel", "cancel"),
    ("jg_cover", "guards, cover the cells"), ("jg_follow", "guards, follow me"), ("jg_come", "guards, come here"),
    ("jg_stay", "guards, hold your position"), ("jg_holdfire", "guards, hold your fire"), ("jg_free", "guards, as you were"),
    ("jw_order", "warden, what do we do"), ("jw_repeat", "warden, repeat"), ("jw_rebels", "warden, how many rebels"),
    ("jw_left", "warden, how many left"), ("jw_lr", "warden, last request"), ("jw_freeday", "warden, can we have a freeday"),
    ("jw_open", "warden, open the cells"), ("jw_simon", "warden, let's play simon says"), ("jw_hide", "warden, let's play hide and seek"),
    ("jw_stop", "warden, stop"),
];

/// Orders with nothing after them, in gm_botchat's words.
const PLAIN: &[(&str, &str)] = &[
    ("release", "nvm"), ("follow", "follow me"), ("hold", "wait here"), ("come", "come here"), ("jump", "jump"), ("crouch", "crouch"),
    ("givebomb", "give me the bomb"), ("defuse", "go defuse"), ("circle", "circle around me"), ("dance", "dance"), ("look", "look at me"),
    ("lineup", "line up"), ("sayhi", "say hi"), ("shooteach", "shoot each other"), ("crazy", "do something crazy"), ("pair", "stick together"),
    ("trade", "trade me"), ("boost", "boost me"), ("guard", "cover me while i plant"), ("duel", "knife fight me"), ("hideseek", "hide and seek"),
    ("bow", "bow to the mvp"), ("gunpile", "throw your guns on the floor"), ("teach", "teach me a spot"), ("knife", "rush in with your knife"),
    ("q_money", "how much money?"), ("q_gun", "what gun?"), ("q_hp", "hp?"), ("q_left", "how many left?"), ("q_seen", "where are they?"),
    ("q_where", "where are you?"), ("q_bomb", "wheres the bomb?"), ("q_kills", "how many kills you got?"), ("q_armor", "you got armor?"),
    ("q_theirs", "what do they have?"), ("q_sure", "you sure?"), ("q_nades", "got any grenades?"),
    // the everyday and the fun ones (gm_botchat_casual.inc)
    ("p_quiet", "be quiet"), ("p_hurry", "hurry up"), ("p_space", "spread out"), ("p_holdfire", "hold your fire"), ("p_openfire", "weapons free"),
    ("p_survive", "save your gun"), ("p_killhim", "kill him"), ("p_leavehim", "leave him to me"), ("p_clutch", "let me clutch"),
    ("p_knifehim", "knife him"), ("p_silencer", "silencer on"), ("p_nosilencer", "silencer off"), ("p_buyarmor", "buy armor"),
    ("p_buykit", "buy a kit"), ("p_noawp", "no awps"), ("p_pistol", "switch to your pistol"), ("p_rifle", "switch to your rifle"),
    ("p_sniper", "use your awp"), ("p_primary", "take out your gun"), ("p_waitflash", "wait for my flash"), ("p_behind", "stay behind me"),
    ("p_leavebomb", "leave the bomb"), ("p_noplant", "dont plant yet"), ("p_move", "get out of my way"), ("p_lead", "you go first"),
    ("p_watch", "watch that"), ("p_pickup", "pick up that gun"), ("p_getbomb", "pick up the bomb"), ("p_guardbomb", "guard the bomb"),
    ("p_copy", "copy me"), ("p_statue", "be a statue"), ("p_vip", "be my bodyguards"), ("p_surround", "surround him"), ("p_chase", "chase me"),
    ("p_runaway", "run away from me"), ("p_march", "march with me"), ("p_moonwalk", "moonwalk"), ("p_tower", "make a tower"),
    ("p_lights", "flashlights on"), ("p_nolights", "flashlights off"), ("p_disco", "disco"), ("p_tbag", "teabag him"), ("p_nadeparty", "nade party"),
    ("p_redgame", "lets play red light green light"), ("p_statues", "play statues"), ("p_strat", "give us a dumb strat"), ("p_wall", "make a wall"),
    ("p_waitgo", "wait for my go"), ("p_hurt", "he is low"), ("p_stopdef", "he is defusing"), ("p_turn", "behind you"), ("p_attend", "listen up"),
    ("p_rate", "rate my shot"), ("p_keepnades", "save your nades"), ("p_hostages", "get the hostages"), ("p_rotate", "rotate"), ("p_whofollows", "whos following me"),
    ("p_shut", "stop talking"), ("p_talk", "you can talk again"),
];

/// A bot's short name: its longest run of letters ("~*Leek*~" leek, "Wei99" wei).
pub fn short_names(bots: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for b in bots.split('|') {
        let low = b.to_lowercase();
        // (the first of the longest)
        let mut best = "";
        for p in low.split(|c: char| !c.is_alphabetic()) {
            if p.chars().count() > best.chars().count() {
                best = p;
            }
        }
        if best.chars().count() >= 2 && !WHOS.contains(&best) && !out.iter().any(|x| x == best) {
            out.push(best.to_string());
        }
    }
    out
}

/// The question as the model was trained on it. What stays the same comes first (it's kept from
/// one line to the next).
pub fn prompt(names: &[String], places: &[String], side: &str, said: &str) -> String {
    format!("bots: {}\nplaces: {}\nside: {side}\nsaid: {said}\norders:", names.join(", "), places.join(", "))
}

#[derive(Debug, Clone, PartialEq)]
pub struct Cmd {
    pub who: String,
    pub act: String,
    pub arg: String,
    pub when: String,
}

/// The commands in an answer: empty for "none", None when it isn't one.
pub fn parse(answer: &str) -> Option<Vec<Cmd>> {
    let a = answer.trim().to_lowercase();
    if a == "none" {
        return Some(Vec::new());
    }
    let mut out = Vec::new();
    for c in a.split(" ; ") {
        let (who, rest) = c.trim().split_once(": ")?;
        let (body, when) = rest.split_once(" @").unwrap_or((rest, ""));
        let (act, arg) = body.trim().split_once(' ').unwrap_or((body.trim(), ""));
        if who.is_empty() || who.contains(' ') || act.is_empty() {
            return None;
        }
        out.push(Cmd { who: who.into(), act: act.into(), arg: arg.trim().into(), when: when.trim().into() });
    }
    (out.len() <= 3).then_some(out)
}

/// Whether someone on this side can give that order ("t", "ct", "jail warden", "jail guard", "jail prisoner").
fn allowed(side: &str, act: &str) -> bool {
    match act.split('_').next() {
        Some("jb") => side == "jail warden",
        Some("jg") => side == "jail warden" || side == "jail guard",
        Some("jw") => side == "jail prisoner" || side == "jail guard",
        _ => (side != "jail warden" && side != "jail guard") || act == "unknown",
    }
}

/// One command in gm_botchat's words; None when it isn't a real order here. "unknown" (an order
/// bots have no way to do) is "?".
fn words(c: &Cmd, names: &[String], places: &[String], side: &str) -> Option<String> {
    let is_name = |n: &str| names.iter().any(|x| x == n);
    let is_place = |p: &str| SPOTS.contains(&p) || places.iter().any(|x| x == p);
    let one_of = |v: &str, all: &[&str]| all.contains(&v);
    let (act, arg) = (c.act.as_str(), c.arg.as_str());
    if !allowed(side, act) || !(WHOS.contains(&c.who.as_str()) || c.who.split('+').all(is_name)) {
        return None;
    }
    if act == "unknown" {
        return arg.is_empty().then(|| "?".into());
    }
    let who = c.who.replace('+', ", ");
    if act.starts_with('j') && act.as_bytes().get(2) == Some(&b'_') {
        let key = format!("{act} {arg}");
        let s = JAIL.iter().find(|(k, _)| *k == key.trim())?.1;
        if WHOS.contains(&c.who.as_str()) || act.starts_with("jw_") {
            return Some(s.into());
        }
        return Some(format!("{who}, {}", s.replace("everyone ", "").replace("guards, ", "")));
    }
    let place = match arg {
        "back" | "in" => "",
        "me" => "to me",
        "site" => "the bomb site",
        p => p,
    };
    let mut s: String = match act {
        "goto" | "rush" | "walk" if is_place(arg) => match (arg, act) {
            ("back", _) => "fall back".into(),
            ("flank", _) => "watch flank".into(),
            ("in", _) => "rush".into(),
            ("bomb", _) => "go defuse".into(),
            (_, "goto") => format!("go {place}"),
            // ("rush b" alone, from a CT, is the Ts rushing it)
            (_, "rush") => format!("go rush {place}"),
            _ => format!("go {place} slow"),
        },
        "flash" | "smoke" | "nade" if arg.is_empty() || is_place(arg) => {
            if !place.is_empty() && arg != "me" {
                format!("{act} {place}")
            } else if act == "nade" {
                "nade them".into()
            } else {
                format!("{act} for me")
            }
        }
        "plant" if one_of(arg, &["", "a", "b", "site", "here"]) => format!("plant {}", if arg == "site" { "" } else { arg }).trim().into(),
        "fake" if one_of(arg, &["a", "b"]) => format!("fake {arg}"),
        "spray" if one_of(arg, &["", "there"]) => "spray that wall".into(),
        "buycall" => match arg {
            "eco" => "eco".into(),
            "force" => "force".into(),
            "full" => "full buy".into(),
            _ => return None,
        },
        "buyfor" if arg.is_empty() || one_of(arg, GUNS) => match arg {
            "" | "gun" => "buy me a gun".into(),
            g => format!("buy me {g}"),
        },
        "drop" if arg.is_empty() || one_of(arg, GUNS) => match arg {
            "" | "gun" | "this" => "drop me a gun".into(),
            g => format!("drop me {g}"),
        },
        "buy" => match arg {
            "flash" => "buy flashes".into(),
            "smoke" => "buy a smoke".into(),
            "nade" => "buy a grenade".into(),
            "nades" => "buy grenades".into(),
            _ => return None,
        },
        "doit" => match arg {
            "sky" => "shoot at the sky",
            "up" => "look up",
            "down" => "look down",
            "toss" => "throw your gun in the air",
            "spin" => "spin around",
            "knife" => "take your knife out",
            "reload" => "reload",
            _ => return None,
        }
        .into(),
        "buygun" if one_of(arg, GUNS) => format!("buy {}", if matches!(arg, "gun" | "this") { "a gun" } else { arg }),
        "p_protect" if is_name(arg) => format!("protect {arg}"),
        "p_copy" if is_name(arg) => format!("copy {arg}"),
        "conga" if arg.is_empty() || arg == "me" || is_name(arg) => "conga line".into(),
        "shoot" if one_of(arg, &["", "there", "wall"]) => "shoot that".into(),
        "shoot" if is_name(arg) => format!("shoot {arg}"),
        "rule" => match arg {
            "pistol" => "pistols only",
            "awp" => "awp only",
            "deagle" => "deagle only",
            "knife" => "knives only",
            "scout" => "scouts only",
            "shotgun" => "shotguns only",
            _ => return None,
        }
        .into(),
        "race" if arg.is_empty() => "race me".into(),
        "race" if is_place(arg) => format!("race me to {place}"),
        "roast" if is_name(arg) || arg == "me" => format!("roast {arg}"),
        "praise" if is_name(arg) || arg == "me" => format!("say something nice about {arg}"),
        "q_whohas" if one_of(arg, &GUNS[1..11]) || one_of(arg, &["flash", "smoke", "nade", "kit"]) => format!("who has {arg}?"),
        "info" => {
            let (n, w) = arg.split_once(' ')?;
            if !one_of(n, &["1", "2", "3", "4", "5", "they", "awp"]) || !is_place(w) {
                return None;
            }
            if n == "they" { format!("they are {w}") } else { format!("{n} {w}") }
        }
        _ if arg.is_empty() => PLAIN.iter().find(|(k, _)| *k == act)?.1.into(),
        _ => return None,
    };
    match c.when.as_str() {
        "" | "after" => {}
        "next" => s += " next round",
        "go" => s += " when i say",
        "till_plant" => s += " till the bomb is planted",
        "till_stop" => s += " till i say stop",
        "arrive" => s += " when we get there",
        w => {
            if let Some(p) = w.strip_prefix("arrive ") {
                if !is_place(p) {
                    return None;
                }
                s += &format!(" when we get to {p}");
            } else {
                let n: u32 = w.strip_suffix('s')?.parse().ok()?;
                if !(5..=600).contains(&n) {
                    return None;
                }
                s += &format!(" for {n} seconds");
            }
        }
    }
    if act.starts_with("q_") || matches!(act, "info" | "buycall" | "rule") {
        return Some(if WHOS.contains(&c.who.as_str()) { s } else { format!("{}, {s}", c.who.split('+').next().unwrap_or("")) });
    }
    if act == "conga" && !arg.is_empty() && arg != "me" {
        return Some(format!("{arg}, {s}"));
    }
    Some(match c.who.as_str() {
        "you" => s,
        // ("everyone, go b when i say": the order's kept for later, and an "everyone" left over isn't talk)
        "all" if c.when == "go" || c.when.starts_with("arrive") => format!("everyone {s}"),
        "all" => format!("everyone, {s}"),
        "any" => format!("someone {s}"),
        "rest" => format!("everyone else {s}"),
        "1" => format!("one of you {s}"),
        "2" => format!("two of you {s}"),
        "3" => format!("three of you {s}"),
        "4" => format!("four of you {s}"),
        _ => format!("{who}, {s}"),
    })
}

/// The whole answer as one line for gm_botchat: "" for none or anything that isn't right, "?" for
/// an order bots can't do.
pub fn line(answer: &str, names: &[String], places: &[String], side: &str) -> String {
    let Some(mut cmds) = parse(answer) else { return String::new() };
    // ("the tunnel" where the map says "tunnels")
    let near = |p: &str| {
        let other = p.strip_suffix('s').map(String::from).unwrap_or_else(|| format!("{p}s"));
        if !places.iter().any(|x| x == p) && places.contains(&other) { other } else { p.to_string() }
    };
    for c in &mut cmds {
        if matches!(c.act.as_str(), "goto" | "rush" | "walk" | "flash" | "smoke" | "nade" | "race") {
            c.arg = near(&c.arg);
        } else if let Some((n, w)) = c.arg.clone().split_once(' ').filter(|_| c.act == "info") {
            c.arg = format!("{n} {}", near(w));
        }
        if let Some(p) = c.when.clone().strip_prefix("arrive ") {
            c.when = format!("arrive {}", near(p));
        }
    }
    let mut out = Vec::new();
    for c in &cmds {
        match words(c, names, places, side) {
            Some(w) => out.push(w),
            None => return String::new(),
        }
    }
    // (part of it can't be done: the rest is)
    if out.iter().any(|w| w != "?") {
        out.retain(|w| w != "?");
    } else {
        out.truncate(1);
    }
    // ("everyone, buy grenades. everyone, nade them" is said shorter: the second "everyone" isn't needed)
    out.join(". ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answers_become_lines() {
        let n = short_names("{SoB} Tank|~*Leek*~|Wei99|all|Иван");
        assert_eq!(n, ["tank", "leek", "wei", "иван"]);
        let p: Vec<String> = ["tunnels", "long"].iter().map(|s| s.to_string()).collect();
        let l = |a: &str| line(a, &n, &p, "t");
        assert_eq!(l("none"), "");
        assert_eq!(l("leek: jump"), "leek, jump");
        assert_eq!(l("you: follow ; any: flash site @arrive tunnels"), "follow me. someone flash the bomb site when we get to tunnels");
        assert_eq!(l("you: flash tunnel @arrive tunnel"), "flash tunnels when we get to tunnels");
        assert_eq!(l("tank+wei: goto b @30s"), "tank, wei, go b for 30 seconds");
        assert_eq!(l("all: conga leek"), "leek, conga line");
        assert_eq!(l("all: p_quiet"), "everyone, be quiet");
        assert_eq!(l("tank: p_copy leek"), "tank, copy leek");
        assert_eq!(l("tank: p_copy"), "tank, copy me");
        assert_eq!(l("all: goto b @go"), "everyone go b when i say");
        assert_eq!(l("you: unknown"), "?");
        assert_eq!(l("you: unknown ; you: jump"), "jump");
        // not here: a name, a place, an order, jail orders from someone who isn't the warden
        for bad in ["tomas: jump", "you: goto banana", "you: kys", "you: прыг", "all: jb_open", "you: jump a", "", "go b", "you: jump ; tomas: jump", "you: follow @700s"] {
            assert_eq!(l(bad), "", "{bad}");
        }
        assert_eq!(line("all: jb_lineup wall", &n, &p, "jail warden"), "get up against that wall");
        assert_eq!(line("all: jb_lineup wall", &n, &p, "jail prisoner"), "");
        assert_eq!(line("tank: jb_crouch", &n, &p, "jail warden"), "tank, get down");
        assert_eq!(line("all: follow", &n, &p, "jail warden"), "");
    }
}
