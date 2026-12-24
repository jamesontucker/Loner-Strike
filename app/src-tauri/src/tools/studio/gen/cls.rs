//! Class Studio's nodes (docs/CLASSES.md §3): Set Class, Get Class, Class Is, Use Ability, Reset
//! Ability Cooldown and Open Class Menu here; the events On Class Chosen and On Ability Used are gen.rs EVENTS
//! rows (gm_classes' `lsc_on_chosen(id, c)` and `lsc_on_ability(id, c, slot)` forwards, the class
//! filtered by name like the weapon events).
//!
//! Everything goes through callfunc into gm_classes.amxx (`api_get`, `api_class`, `api_set`,
//! `api_use`, `api_reset_cd`, `api_open`): no native, so a mode using these loads where gm_classes isn't
//! running and the calls just do nothing (Done / Ran no, Get Class empty). Class names reach the
//! plugin only as small letters, digits, _ (and spaces between names for Class Is), quoted.
//!
//! A child of gen.rs (like p5.rs): gen.rs calls `pure_value` for the values, `is_action`/`action`
//! in node_code, `helpers` for the stocks; graph.rs calls `problems`. Nothing here is written into
//! a plugin with none of these nodes.

use super::*;
use crate::tools::studio::graph::Problem;

/// The event nodes (their handlers are gen.rs EVENTS rows).
pub(crate) const EVENT_KINDS: [&str; 2] = ["cls.on_chosen", "cls.on_ability"];
/// The flow (action) nodes.
pub(crate) const ACTION_KINDS: [&str; 4] = [
    "cls.set",
    "cls.use_ability",
    "cls.reset_cooldown",
    "cls.menu",
];
/// The pure nodes.
pub(crate) const PURE_KINDS: [&str; 2] = ["cls.get", "cls.is"];

/// The plugin the calls go to.
pub(crate) const PLUGIN: &str = "gm_classes.amxx";

/// Every node kind of this block (its test covers them all).
pub(crate) fn kinds() -> Vec<&'static str> {
    EVENT_KINDS
        .iter()
        .chain(ACTION_KINDS.iter())
        .chain(PURE_KINDS.iter())
        .copied()
        .collect()
}

pub(super) fn is_action(kind: &str) -> bool {
    ACTION_KINDS.contains(&kind)
}

/// Any node of this block in the graph.
pub(crate) fn used(g: &Graph) -> bool {
    g.nodes.iter().any(|n| n.kind.starts_with("cls."))
}

/// A class name for a string literal: small letters, digits, _ (24 at most, gm_classes' rule).
pub(crate) fn class_text(s: &str) -> String {
    let t = s.trim().to_ascii_lowercase();
    let t = t.strip_prefix("lsc:").unwrap_or(&t);
    t.chars()
        .filter(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '_')
        .take(24)
        .collect()
}

/// Class Is' list: class names with one space between (each as `class_text`), 60 characters at most.
pub(crate) fn class_list_text(s: &str) -> String {
    let mut out = String::new();
    for w in s
        .split([' ', ',', '\t'])
        .map(class_text)
        .filter(|w| !w.is_empty())
    {
        if out.len() + w.len() + 1 > 60 {
            break;
        }
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(&w);
    }
    out
}

/// The class names a graph's nodes name (Set Class and Class Is settings, the events' filters):
/// for a mode package's classes and Class Studio's used-by.
pub fn classes_named(g: &Graph) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for n in g.nodes.iter().filter(|n| n.kind.starts_with("cls.")) {
        for k in ["class", "name"] {
            let Some(v) = n.params.get(k).and_then(Value::as_str) else {
                continue;
            };
            for w in v
                .split([' ', ',', '\t'])
                .map(class_text)
                .filter(|w| !w.is_empty())
            {
                if !out.contains(&w) {
                    out.push(w);
                }
            }
        }
    }
    out
}

/// The classes a graph's Set Class nodes hand out: their names (as `class_text`), or None when one
/// takes its class from a wire (any class, known only in the game). The mode's <mode>.classes.ini
/// names them on its also = line, so the game loads them for this mode even when the mode's own
/// list doesn't offer them (gm_classes loads only the classes something in the game hands out).
pub fn classes_set(g: &Graph) -> Option<Vec<String>> {
    let mut out: Vec<String> = Vec::new();
    for n in g.nodes.iter().filter(|n| n.kind == "cls.set") {
        if g.edges.iter().any(|e| e.to.node == n.id && e.to.pin == "class") {
            return None;
        }
        let w = n.params.get("class").and_then(Value::as_str).map(class_text).unwrap_or_default();
        if !w.is_empty() && !out.contains(&w) {
            out.push(w);
        }
    }
    Some(out)
}

/// A pure node's output, or None for other kinds.
pub(super) fn pure_value(gen: &Gen, node: &str, n: &Node, def: &'static NodeDef) -> Option<String> {
    if !PURE_KINDS.contains(&def.kind.as_str()) {
        return None;
    }
    let p = gen.need(node, "player", "player");
    Some(match def.kind.as_str() {
        "cls.get" => format!("lsg_lsc_of({p})"),
        "cls.is" => {
            let list = if gen.v.data_source(node, "class").is_some() {
                gen.need(node, "class", "text")
            } else {
                pawn_str(&class_list_text(gen.text(n, def, "class")))
            };
            format!("lsg_lsc_is({p}, {list})")
        }
        _ => "0".into(),
    })
}

/// The node's code (inside its function), before Then.
#[allow(clippy::too_many_arguments)]
pub(super) fn action(
    gen: &Gen,
    id: &str,
    n: &Node,
    def: &'static NodeDef,
    b: &mut Out,
    inp: &dyn Fn(&str, &str) -> String,
    exit: &dyn Fn(&str) -> String,
    err: &dyn Fn(&str) -> String,
) {
    let debug = gen.debug;
    let p = inp("player", "player");
    let checked = |b: &mut Out, call: String, pin: Option<&str>, why: &str, ok: &str| {
        // (the result into the node's output, where Gen::output reads it, when something does)
        let kept = pin.is_some_and(|x| ours::wired_out(gen, id, x));
        if !kept && !debug {
            b.line(format!("\t{call}"));
            return;
        }
        b.line(format!("\tnew r = {call} ? 1 : 0"));
        if kept {
            b.line(format!("\tg_lsgOut[{}] = r", gen.index(id)));
        }
        if debug {
            b.line(format!(
                "\tif (!r)\n\t\t{}\n\telse\n\t{}",
                err(why),
                exit(ok)
            ));
        }
    };
    match def.kind.as_str() {
        "cls.set" => {
            let class = if gen.v.data_source(id, "class").is_some() {
                inp("class", "text")
            } else {
                pawn_str(&class_text(gen.text(n, def, "class")))
            };
            checked(b, format!("lsg_lsc_set({p}, {class})"), Some("done"), "Not set: gm_classes isn't running, that player isn't in the game, or there's no class of that name.", "set");
        }
        "cls.use_ability" => {
            let slot = gen
                .choice(n, def, "slot")
                .parse::<i64>()
                .unwrap_or(1)
                .clamp(1, crate::tools::classes::MAX_ABILITIES as i64);
            checked(b, format!("lsg_lsc_call(\"api_use\", {p}, {slot})"), Some("ran"), "Didn't run: cooling down, out of uses, no such ability, or gm_classes isn't running.", "used");
        }
        "cls.reset_cooldown" => {
            let slot = gen
                .choice(n, def, "slot")
                .parse::<i64>()
                .unwrap_or(0)
                .clamp(0, crate::tools::classes::MAX_ABILITIES as i64);
            checked(
                b,
                format!("lsg_lsc_call(\"api_reset_cd\", {p}, {slot})"),
                None,
                "Not reset: that player isn't in the game, or gm_classes isn't running.",
                "reset",
            );
        }
        "cls.menu" => {
            checked(
                b,
                format!("lsg_lsc_open({p})"),
                Some("opened"),
                "Not opened: a bot or nobody, the mode has no classes to pick, or gm_classes isn't running.",
                "opened",
            );
        }
        _ => {}
    }
}

/// The stocks (only stocks: unused ones aren't compiled).
pub(super) fn helpers(g: &Graph, o: &mut Out) {
    if used(g) {
        o.line(PAWN);
    }
}

const PAWN: &str = r#"// ---- player classes (Class Studio): gm_classes through callfunc, nothing when it isn't running ----
#define LSG_LSC "gm_classes.amxx"

// a class's name by its number (empty for none). (Its own body: a stock that returns another
// stock's text fails at run time.)
stock lsg_lsc_name(c)
{
	new name[32], disp[32]
	if (c >= 0 && callfunc_begin("api_class", LSG_LSC) == 1)
	{
		callfunc_push_int(c)
		callfunc_push_array(name, 32, true)
		callfunc_push_array(disp, 32, true)
		if (!callfunc_end())
			name[0] = 0
	}
	return name
}

// a player's class number (-1 none, or gm_classes isn't running)
stock lsg_lsc_num(id)
{
	if (!lsg_ok(id) || callfunc_begin("api_get", LSG_LSC) != 1)
		return -1
	callfunc_push_int(id)
	return callfunc_end()
}

// Get Class: the player's class name, empty for none
stock lsg_lsc_of(id)
{
	new name[32], disp[32], c = lsg_lsc_num(id)
	if (c >= 0 && callfunc_begin("api_class", LSG_LSC) == 1)
	{
		callfunc_push_int(c)
		callfunc_push_array(name, 32, true)
		callfunc_push_array(disp, 32, true)
		if (!callfunc_end())
			name[0] = 0
	}
	return name
}

// Class Is: 1 when the player's class is one of list (names, a space between)
stock lsg_lsc_is(id, const list[])
{
	new name[32], disp[32], w[32], rest[64], c = lsg_lsc_num(id)
	if (c < 0 || !list[0] || callfunc_begin("api_class", LSG_LSC) != 1)
		return 0
	callfunc_push_int(c)
	callfunc_push_array(name, 32, true)
	callfunc_push_array(disp, 32, true)
	if (!callfunc_end() || !name[0])
		return 0
	copy(rest, charsmax(rest), list)
	while (rest[0])
	{
		strtok(rest, w, charsmax(w), rest, charsmax(rest), ' ')
		if (w[0] && equali(w, name))
			return 1
	}
	return 0
}

// Set Class: 1 when gm_classes applied it ("" takes the class away)
stock lsg_lsc_set(id, const name[])
{
	if (!lsg_ok(id) || callfunc_begin("api_set", LSG_LSC) != 1)
		return 0
	callfunc_push_int(id)
	callfunc_push_str(name, false)
	return callfunc_end()
}

// Open Class Menu: 1 when it opened (people only)
stock lsg_lsc_open(id)
{
	if (!lsg_ok(id) || is_user_bot(id) || callfunc_begin("api_open", LSG_LSC) != 1)
		return 0
	callfunc_push_int(id)
	return callfunc_end()
}

// api_use / api_reset_cd (a player and a slot): what it returned, 0 when it couldn't be called
stock lsg_lsc_call(const func[], id, slot)
{
	if (!lsg_ok(id) || callfunc_begin(func, LSG_LSC) != 1)
		return 0
	callfunc_push_int(id)
	callfunc_push_int(slot)
	return callfunc_end()
}
"#;

fn problem(level: &'static str, node: &str, msg: &str) -> Problem {
    Problem {
        level,
        node: Some(node.to_string()),
        pin: None,
        edge: None,
        message: msg.into(),
    }
}

/// The Problems checks: a class name the game can hold (Set Class, Class Is, the events' filter).
pub(crate) fn problems(g: &Graph, v: &View, p: &mut Vec<Problem>) {
    for n in g.nodes.iter().filter(|n| n.kind.starts_with("cls.")) {
        let wired = |pin: &str| v.data_source(&n.id, pin).is_some();
        for (k, list) in [("class", n.kind == "cls.is"), ("name", false)] {
            if k == "class" && wired("class") {
                continue;
            }
            let Some(s) = n.params.get(k).and_then(Value::as_str) else {
                continue;
            };
            let s = s.trim();
            if s.is_empty() {
                continue;
            }
            let fine = if list {
                class_list_text(s)
                    == s.split_whitespace()
                        .collect::<Vec<_>>()
                        .join(" ")
                        .to_ascii_lowercase()
            } else {
                class_text(s) == s.to_ascii_lowercase()
            };
            if !fine {
                p.push(problem("error", &n.id, &crate::i18n::Msg::new("studio.gen.className", "A class's name is small letters, digits and _ (24 at most), as Class Studio names it (like medic).").en()));
            }
        }
        if n.kind == "cls.set"
            && !wired("class")
            && n.params
                .get("class")
                .and_then(Value::as_str)
                .is_none_or(|s| s.trim().is_empty())
        {
            p.push(problem("warning", &n.id, &crate::i18n::Msg::new("studio.gen.noClassNamed", "No class named: Set Class takes the player's class away. Name one (like medic) to give it.").en()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::*;
    use super::*;
    use crate::tools::studio::graph::{parse, registry, validate};
    use serde_json::json;

    /// One graph with every class node: the events wired to the actions and values.
    fn every() -> String {
        json!({
            "schema": crate::tools::studio::graph::SCHEMA, "version": crate::tools::studio::graph::VERSION,
            "mode": {"id": "cls_every", "name": "Classes"}, "variables": [], "comments": [],
            "nodes": [
                {"id": "c", "type": "cls.on_chosen", "pos": {"x": 0, "y": 0}, "params": {"name": "medic"}},
                {"id": "a", "type": "cls.on_ability", "pos": {"x": 0, "y": 300}, "params": {"name": ""}},
                {"id": "s", "type": "cls.set", "pos": {"x": 300, "y": 0}, "params": {"class": "tank"}},
                {"id": "u", "type": "cls.use_ability", "pos": {"x": 600, "y": 0}, "params": {"slot": "2"}},
                {"id": "r", "type": "cls.reset_cooldown", "pos": {"x": 300, "y": 300}, "params": {"slot": "0"}},
                {"id": "m", "type": "cls.menu", "pos": {"x": 1200, "y": 0}, "params": {}},
                {"id": "g", "type": "cls.get", "pos": {"x": 300, "y": 500}, "params": {}},
                {"id": "i", "type": "cls.is", "pos": {"x": 300, "y": 600}, "params": {"class": "medic tank"}},
                {"id": "p", "type": "debug.print", "pos": {"x": 900, "y": 0}, "params": {"text": "x", "chat": false}},
                {"id": "q", "type": "debug.print", "pos": {"x": 600, "y": 300}, "params": {"text": "y", "chat": false}},
                {"id": "w", "type": "debug.print", "pos": {"x": 900, "y": 300}, "params": {"text": "z", "chat": false}}
            ],
            "edges": [
                {"id": "e1", "from": {"node": "c", "pin": "then"}, "to": {"node": "s", "pin": "exec"}},
                {"id": "e2", "from": {"node": "c", "pin": "player"}, "to": {"node": "s", "pin": "player"}},
                {"id": "e3", "from": {"node": "s", "pin": "then"}, "to": {"node": "u", "pin": "exec"}},
                {"id": "e4", "from": {"node": "c", "pin": "player"}, "to": {"node": "u", "pin": "player"}},
                {"id": "e5", "from": {"node": "u", "pin": "then"}, "to": {"node": "p", "pin": "exec"}},
                {"id": "e6", "from": {"node": "u", "pin": "ran"}, "to": {"node": "p", "pin": "value"}},
                {"id": "e15", "from": {"node": "p", "pin": "then"}, "to": {"node": "m", "pin": "exec"}},
                {"id": "e16", "from": {"node": "c", "pin": "player"}, "to": {"node": "m", "pin": "player"}},
                {"id": "e7", "from": {"node": "a", "pin": "then"}, "to": {"node": "r", "pin": "exec"}},
                {"id": "e8", "from": {"node": "a", "pin": "player"}, "to": {"node": "r", "pin": "player"}},
                {"id": "e9", "from": {"node": "r", "pin": "then"}, "to": {"node": "q", "pin": "exec"}},
                {"id": "e10", "from": {"node": "a", "pin": "player"}, "to": {"node": "g", "pin": "player"}},
                {"id": "e11", "from": {"node": "g", "pin": "out"}, "to": {"node": "q", "pin": "value"}},
                {"id": "e12", "from": {"node": "q", "pin": "then"}, "to": {"node": "w", "pin": "exec"}},
                {"id": "e13", "from": {"node": "a", "pin": "player"}, "to": {"node": "i", "pin": "player"}},
                {"id": "e14", "from": {"node": "i", "pin": "out"}, "to": {"node": "w", "pin": "value"}}
            ]
        })
        .to_string()
    }

    /// Every class node checks clean, every flow node is in the plugin (release and debug), the
    /// forwards have gm_classes' exact signatures, and every call is a callfunc into gm_classes.
    #[test]
    fn every_class_node_generates() {
        let g = parse(&every()).unwrap();
        let probs = validate(&g);
        assert!(!probs.iter().any(|p| p.level == "error"), "{probs:#?}");
        let used: BTreeSet<&str> = g.nodes.iter().map(|n| n.kind.as_str()).collect();
        for k in kinds() {
            assert!(used.contains(k), "the test graph lacks {k}");
            assert!(
                registry().get(k).is_some(),
                "{k} isn't in nodes.json (run make_nodes.py)"
            );
        }
        for debug in [false, true] {
            let r = generate(&g, debug);
            let s = &r.source;
            for n in g.nodes.iter().filter(|n| {
                let d = registry().get(&n.kind).unwrap();
                !d.pure && !d.reroute
            }) {
                assert!(
                    r.spans.iter().any(|x| x.node == n.id),
                    "{} isn't in the plugin",
                    n.id
                );
            }
            // gm_classes' forwards, exactly as CreateMultiForward makes them (FP_CELL each)
            assert!(s.contains("public lsc_on_chosen(id, c)\n{"), "{s}");
            assert!(s.contains("public lsc_on_ability(id, c, slot)\n{"));
            // the chosen filter is by name; the ability event with no name runs for any class
            let h = &s[s.find("public lsc_on_chosen(id, c)").unwrap()..];
            let h = &h[..h.find("\n}\n").unwrap()];
            assert!(
                h.contains("copy(cname, charsmax(cname), lsg_lsc_name(c))")
                    && h.contains("if (equal(cname, \"medic\"))"),
                "{h}"
            );
            let h = &s[s.find("public lsc_on_ability(id, c, slot)").unwrap()..];
            let h = &h[..h.find("\n}\n").unwrap()];
            assert!(!h.contains("equal(cname"), "{h}");
            assert!(h.contains("_:float(slot)"), "{h}");
            // callfunc only: no native, no include
            assert!(s.contains("#define LSG_LSC \"gm_classes.amxx\""));
            assert!(!s.contains("ls_classes.inc") && !s.contains("native lsc_"));
            for f in ["\"api_get\"", "\"api_class\"", "\"api_set\""] {
                assert!(s.contains(&format!("callfunc_begin({f}, LSG_LSC)")), "{f}");
            }
            assert!(s.contains("lsg_lsc_set(") && s.contains(", \"tank\")"));
            assert!(s.contains("lsg_lsc_call(\"api_use\", ") && s.contains(", 2)"));
            assert!(s.contains("callfunc_begin(\"api_open\", LSG_LSC)") && s.contains("\tlsg_lsc_open(") || debug);
            // Ran is wired (Print reads it): the call's result is kept where it's read
            let u = r.spans.iter().find(|x| x.node == "u").unwrap();
            let body: Vec<&str> = s.lines().skip(u.from - 1).take(u.to + 1 - u.from).collect();
            assert!(body.iter().any(|l| l.trim_start().starts_with("g_lsgOut[") && l.ends_with("] = r")), "{body:#?}");
            assert!(s.contains("lsg_lsc_call(\"api_reset_cd\", ") && s.contains(", 0)"));
            assert!(
                s.contains("lsg_lsc_of(")
                    && s.contains("lsg_lsc_is(")
                    && s.contains("\"medic tank\")")
            );
        }
    }

    /// Nothing of this block is written into a plugin with none of its nodes.
    #[test]
    fn other_modes_dont_change() {
        let g = parse(super::super::tests::EVERY_NODE_3).unwrap();
        let s = generate(&g, false).source;
        assert!(
            !s.contains("lsg_lsc_") && !s.contains("lsc_on_"),
            "a class helper leaked into every_node_3"
        );
    }

    /// Graph text naming a class only ever becomes a quoted class name (small letters, digits, _);
    /// the checks refuse anything else.
    #[test]
    fn class_names_are_cleaned() {
        assert_eq!(class_text("Medic"), "medic");
        assert_eq!(class_text("lsc:gb7_tank"), "gb7_tank");
        assert_eq!(class_text("x\"); server_cmd(\"quit"), "xserver_cmdquit");
        assert_eq!(class_list_text("medic, Tank  scout"), "medic tank scout");
        let mut v: Value = serde_json::from_str(&every()).unwrap();
        for n in v["nodes"].as_array_mut().unwrap() {
            if n["type"] == "cls.set" {
                n["params"]["class"] = json!("x\"); server_cmd(\"quit");
            }
        }
        let g = parse(&v.to_string()).unwrap();
        assert!(validate(&g)
            .iter()
            .any(|p| p.level == "error" && p.message.contains("small letters, digits and _")));
        let s = generate(&g, false).source;
        assert!(!s.contains("server_cmd(\"quit"));
        assert_eq!(
            classes_named(&parse(&every()).unwrap()),
            vec!["medic", "tank"]
        );
    }
}
