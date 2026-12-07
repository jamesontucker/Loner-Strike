//! Nodes that ask Loner-Strike's own plugins: the custom weapon nodes (Weapon Studio,
//! gm_customweapons) and Bot Say (gm_botchat). Like the class nodes (cls.rs) everything goes
//! through callfunc: no native, so a mode using these loads where the plugin isn't running and
//! the calls just do nothing (the yes/no outputs say no, Get Held Custom Weapon is empty).
//! The event On Custom Weapon Bought is a gen.rs EVENTS row, with the other weapon events.
//!
//! A weapon's name reaches the plugin only as small letters, digits and _, quoted, or as a text
//! value the plugin looks up. Bot Say's text is always an argument of "%s", never a format;
//! gm_botchat's `api_say` cleans it (codes, commands, length) and limits how often.
//!
//! gen.rs calls `pure_value` for the values, `is_action`/`action` in node_code, `helpers` for the
//! stocks; graph.rs calls `problems`. Nothing here is written into a plugin with none of these.

use super::*;
use crate::tools::studio::graph::Problem;

/// The flow (action) nodes.
pub(crate) const ACTION_KINDS: [&str; 3] = ["wpn.take", "wpn.menu", "bot.say"];
/// The pure nodes.
pub(crate) const PURE_KINDS: [&str; 3] = ["wpn.held", "wpn.is_holding", "wpn.has"];

/// Every node kind of this block (its test covers them all).
pub(crate) fn kinds() -> Vec<&'static str> {
    ACTION_KINDS.iter().chain(PURE_KINDS.iter()).copied().collect()
}

pub(super) fn is_action(kind: &str) -> bool {
    ACTION_KINDS.contains(&kind)
}

/// Is something wired to this output?
pub(super) fn wired_out(gen: &Gen, node: &str, pin: &str) -> bool {
    gen.v.out_edges.contains_key(&(node.to_string(), pin.to_string()))
}

/// A custom weapon's name for a string literal (without `lsw:`): small letters, digits, _.
pub(crate) fn weapon_text(s: &str) -> String {
    let t = s.trim().to_ascii_lowercase();
    let t = t.strip_prefix("lsw:").unwrap_or(&t);
    t.chars().filter(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '_').take(24).collect()
}

/// The Weapon input: what's wired in, or the setting's weapon.
fn weapon(gen: &Gen, node: &str, n: &Node) -> String {
    if gen.v.data_source(node, "weapon").is_some() {
        return gen.need(node, "weapon", "text");
    }
    pawn_str(&weapon_text(n.params.get("weapon").and_then(Value::as_str).unwrap_or("")))
}

/// A pure node's output, or None for other kinds.
pub(super) fn pure_value(gen: &Gen, node: &str, n: &Node, def: &'static NodeDef) -> Option<String> {
    if !PURE_KINDS.contains(&def.kind.as_str()) {
        return None;
    }
    let p = gen.need(node, "player", "player");
    Some(match def.kind.as_str() {
        "wpn.held" => format!("lsg_cw_held({p})"),
        "wpn.is_holding" => format!("lsg_cw_holding({p}, {})", weapon(gen, node, n)),
        _ => format!("lsg_cw_call(\"api_has\", {p}, {})", weapon(gen, node, n)),
    })
}

/// The node's code (inside its function), before Then.
#[allow(clippy::too_many_arguments)]
pub(super) fn action(gen: &Gen, id: &str, n: &Node, def: &'static NodeDef, b: &mut Out, inp: &dyn Fn(&str, &str) -> String, exit: &dyn Fn(&str) -> String, err: &dyn Fn(&str) -> String) {
    let (call, pin, why, ok) = match def.kind.as_str() {
        "wpn.take" => (
            format!("lsg_cw_call(\"api_take\", {}, {})", inp("player", "player"), weapon(gen, id, n)),
            "done",
            "Not taken: that player is dead or doesn't have it, or gm_customweapons isn't running.",
            "taken",
        ),
        "wpn.menu" => (
            format!("lsg_cw_menu({})", inp("player", "player")),
            "opened",
            "Not opened: a bot or nobody, the mode offers them no custom weapons, or gm_customweapons isn't running.",
            "opened",
        ),
        _ => {
            let team = if gen.choice(n, def, "chat") == "team" { 1 } else { 0 };
            let args = text_args(gen, &inp("text", "text"), gen.input(id, "value"));
            (
                format!("lsg_bot_say({}, {team}, {args})", inp("bot", "player")),
                "said",
                "Not said: not a bot, no text, bot chat is off, or too many lines at once.",
                "said",
            )
        }
    };
    // (the result into the node's output, where Gen::output reads it, when something does)
    let kept = wired_out(gen, id, pin);
    if !kept && !gen.debug {
        b.line(format!("\t{call}"));
        return;
    }
    b.line(format!("\tnew r = {call} ? 1 : 0"));
    if kept {
        b.line(format!("\tg_lsgOut[{}] = r", gen.index(id)));
    }
    if gen.debug {
        b.line(format!("\tif (!r)\n\t\t{}\n\telse\n\t{}", err(why), exit(ok)));
    }
}

/// The stocks (only stocks: unused ones aren't compiled).
pub(super) fn helpers(g: &Graph, o: &mut Out) {
    if g.nodes.iter().any(|n| n.kind != "bot.say" && kinds().contains(&n.kind.as_str())) {
        o.line(WEAPONS_PAWN);
    }
    if g.nodes.iter().any(|n| n.kind == "bot.say") {
        o.line(SAY_PAWN);
    }
}

const WEAPONS_PAWN: &str = r#"// ---- custom weapons (Weapon Studio): gm_customweapons through callfunc, nothing when it isn't running ----
#define LSG_LSW "gm_customweapons.amxx"

// Get Held Custom Weapon: its name, empty for none
stock lsg_cw_held(id)
{
	new name[32]
	if (lsg_ok(id) && callfunc_begin("api_held", LSG_LSW) == 1)
	{
		callfunc_push_int(id)
		callfunc_push_array(name, 32, true)
		if (!callfunc_end())
			name[0] = 0
	}
	return name
}

// Is Holding Custom Weapon: 1 when that one is in their hands (no name: any). (Its own body: a
// stock that uses another stock's text fails at run time.)
stock lsg_cw_holding(id, const name[])
{
	new held[32]
	if (!lsg_ok(id) || callfunc_begin("api_held", LSG_LSW) != 1)
		return 0
	callfunc_push_int(id)
	callfunc_push_array(held, 32, true)
	if (!callfunc_end() || !held[0])
		return 0
	if (!name[0])
		return 1
	return equali(held, name[equali(name, "lsw:", 4) ? 4 : 0]) ? 1 : 0
}

// api_has / api_take (a player and a weapon's name): 1 yes, 0 no or it couldn't be called
stock lsg_cw_call(const func[], id, const name[])
{
	if (!name[0] || !lsg_ok(id) || callfunc_begin(func, LSG_LSW) != 1)
		return 0
	callfunc_push_int(id)
	callfunc_push_str(name, false)
	return callfunc_end()
}

// Open Weapons Menu: 1 when it opened (people only, where the mode offers them something)
stock lsg_cw_menu(id)
{
	if (!lsg_ok(id) || is_user_bot(id) || callfunc_begin("api_offered_count", LSG_LSW) != 1)
		return 0
	callfunc_push_int(id)
	if (callfunc_end() < 1 || callfunc_begin("api_menu", LSG_LSW) != 1)
		return 0
	callfunc_push_int(id)
	callfunc_end()
	return 1
}
"#;

const SAY_PAWN: &str = r#"// ---- Bot Say: gm_botchat through callfunc (it cleans the text and limits how often), nothing when it isn't running ----
stock lsg_bot_say(id, team, const form[], any:...)
{
	if (!lsg_ok(id) || !is_user_bot(id))
		return 0
	new msg[128]
	vformat(msg, charsmax(msg), form, 4)
	if (!msg[0] || callfunc_begin("api_say", "gm_botchat.amxx") != 1)
		return 0
	callfunc_push_int(id)
	callfunc_push_str(msg, false)
	callfunc_push_int(team)
	return callfunc_end()
}
"#;

/// The Problems checks: a weapon name the game can hold, and one named where it's needed.
pub(crate) fn problems(g: &Graph, v: &View, p: &mut Vec<Problem>) {
    for n in g.nodes.iter().filter(|n| matches!(n.kind.as_str(), "wpn.take" | "wpn.has" | "wpn.is_holding")) {
        if v.data_source(&n.id, "weapon").is_some() {
            continue;
        }
        let s = n.params.get("weapon").and_then(Value::as_str).unwrap_or("").trim().to_ascii_lowercase();
        let s = s.strip_prefix("lsw:").unwrap_or(&s);
        let (level, message) = if s.is_empty() {
            if n.kind == "wpn.is_holding" {
                continue;
            }
            ("warning", "No weapon picked: this does nothing until you pick one of your custom weapons, or wire a name in.")
        } else if weapon_text(s) != s {
            ("error", "A custom weapon's name is small letters, digits and _ (24 at most), as Weapon Studio names it (like plasma_rifle).")
        } else {
            continue;
        };
        p.push(Problem { level, node: Some(n.id.clone()), pin: None, edge: None, message: message.into() });
    }
}

#[cfg(test)]
mod tests {
    use super::super::*;
    use super::*;
    use crate::tools::studio::graph::{parse, registry, validate};
    use serde_json::json;

    /// One graph with every node of this block, the outputs read by Prints.
    fn every() -> Value {
        let node = |id: &str, kind: &str, params: Value| json!({"id": id, "type": kind, "pos": {"x": 0, "y": 0}, "params": params});
        let print = |id: &str| node(id, "debug.print", json!({"text": "x", "chat": false}));
        let nodes = vec![
            node("e", "wpn.on_bought", json!({"name": "plasma"})),
            node("t", "wpn.take", json!({"weapon": "lsw:plasma"})),
            print("p1"),
            node("m", "wpn.menu", json!({})),
            print("p2"),
            node("s", "bot.say", json!({"text": "nice 100%s", "chat": "team"})),
            print("p3"),
            node("s2", "bot.say", json!({})),
            node("f", "text.format", json!({"text": "I paid [0]"})),
            node("h", "wpn.held", json!({})),
            node("i", "wpn.is_holding", json!({"weapon": ""})),
            node("a", "wpn.has", json!({"weapon": "disc"})),
        ];
        let wires = [
            ("e.then", "t.exec"), ("t.then", "p1.exec"), ("p1.then", "m.exec"), ("m.then", "p2.exec"), ("p2.then", "s.exec"), ("s.then", "p3.exec"), ("p3.then", "s2.exec"),
            ("e.player", "t.player"), ("e.player", "m.player"), ("e.player", "s.bot"), ("e.player", "s2.bot"), ("e.player", "h.player"), ("e.player", "i.player"), ("e.player", "a.player"),
            ("t.done", "p1.value"), ("i.out", "p2.value"), ("a.out", "p3.value"), ("h.out", "s.value"), ("e.price", "f.a0"), ("f.out", "s2.text"),
        ];
        let edges: Vec<Value> = wires
            .iter()
            .enumerate()
            .map(|(k, (a, b))| {
                let (an, ap) = a.split_once('.').unwrap();
                let (bn, bp) = b.split_once('.').unwrap();
                json!({"id": format!("w{k}"), "from": {"node": an, "pin": ap}, "to": {"node": bn, "pin": bp}})
            })
            .collect();
        json!({
            "schema": crate::tools::studio::graph::SCHEMA, "version": crate::tools::studio::graph::VERSION,
            "mode": {"id": "ours_every", "name": "Ours"}, "variables": [], "comments": [], "nodes": nodes, "edges": edges
        })
    }

    /// Every node checks clean and is in the plugin (release and debug), each through callfunc.
    #[test]
    fn every_custom_weapon_node_and_bot_say_generate() {
        let g = parse(&every().to_string()).unwrap();
        let probs = validate(&g);
        assert!(!probs.iter().any(|p| p.level == "error"), "{probs:#?}");
        for k in kinds() {
            assert!(g.nodes.iter().any(|n| n.kind == k), "the test graph lacks {k}");
            assert!(registry().get(k).is_some(), "{k} isn't in nodes.json (run make_nodes.py)");
        }
        for debug in [false, true] {
            let r = generate(&g, debug);
            let s = &r.source;
            for n in g.nodes.iter().filter(|n| !registry().get(&n.kind).unwrap().pure) {
                assert!(r.spans.iter().any(|x| x.node == n.id), "{} isn't in the plugin", n.id);
            }
            // gm_customweapons' forward, exactly as CreateMultiForward makes it; the price is its number
            assert!(s.contains("public lsw_ev_bought(const name[], w, owner, target, ent, const Float:pos[3], const Float:normal[3], Float:dmg)\n{"));
            assert!(s.contains("= _:dmg // price") && s.contains("if (equal(name, \"plasma\"))"));
            assert!(s.contains("lsg_cw_call(\"api_take\", ") && s.contains(", \"plasma\")"));
            assert!(s.contains("lsg_cw_call(\"api_has\", ") && s.contains(", \"disc\")"));
            // (a debug plugin keeps a node's inputs in locals first, for the watch values)
            assert!(s.contains("lsg_cw_held(ctx[") && s.contains("lsg_cw_holding(ctx[") && s.contains(if debug { "lsg_cw_menu(lsi" } else { "lsg_cw_menu(ctx[" }), "{s}");
            // Taken is wired: kept where it's read
            assert!(s.lines().any(|l| l.trim_start().starts_with("g_lsgOut[") && l.ends_with("] = r")), "{s}");
            // the text is an argument, never the format
            assert!(s.contains(if debug { "lsg_bot_say(lsi0, 1, \"%s %s\", lsi1, lsi2)" } else { ", 1, \"%s %s\", \"nice 100%s\", lsg_cw_held(" }), "{s}");
            assert!(s.contains(if debug { "lsg_bot_say(lsi0, 0, \"%s\", lsi1)" } else { ", 0, \"%s\", fmt(\"I paid %s\"" }), "{s}");
            assert!(!s.contains("native lsw_") && !s.contains("native botchat_"));
        }
    }

    /// Nothing of this block is written into a plugin with none of its nodes.
    #[test]
    fn other_modes_dont_change() {
        let g = parse(super::super::tests::EVERY_NODE_3).unwrap();
        let s = generate(&g, false).source;
        assert!(!s.contains("lsg_cw_") && !s.contains("lsg_bot_say") && !s.contains("LSG_LSW"));
    }

    /// A weapon's name only ever becomes a quoted name; the checks refuse anything else.
    #[test]
    fn weapon_names_are_cleaned() {
        assert_eq!(weapon_text("lsw:Plasma_2"), "plasma_2");
        assert_eq!(weapon_text("x\"); server_cmd(\"quit"), "xserver_cmdquit");
        let with = |w: &str| {
            let mut v = every();
            for n in v["nodes"].as_array_mut().unwrap() {
                if n["type"] == "wpn.take" {
                    n["params"]["weapon"] = json!(w);
                }
            }
            parse(&v.to_string()).unwrap()
        };
        let g = with("my gun!");
        assert!(validate(&g).iter().any(|p| p.level == "error" && p.message.contains("small letters, digits and _")));
        assert!(!generate(&with("x\"); server_cmd(\"quit"), false).source.contains("server_cmd(\"quit"));
        assert!(validate(&with("")).iter().any(|p| p.level == "warning" && p.message.contains("No weapon picked")));
    }
}
