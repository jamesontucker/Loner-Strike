//! Powers (Apply Power...), map hints, and the Jailbreak, Racing and Zombie Escape nodes too.
//!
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
pub(crate) const ACTION_KINDS: [&str; 6] = ["wpn.take", "wpn.menu", "bot.say", "power.apply", "power.clear", "jail.order"];
/// The pure nodes.
pub(crate) const PURE_KINDS: [&str; 11] = ["wpn.held", "wpn.is_holding", "wpn.has", "power.has", "hint.nearest", "hint.random", "hint.all", "jail.warden", "jail.is_rebel", "race.place", "ze.is_zombie"];
/// The Jailbreak, Racing and Zombie Escape events (gen.rs EVENTS rows).
pub(crate) const EVENT_KINDS: [&str; 18] = [
    "jail.on_warden", "jail.on_order", "jail.on_rebel", "jail.on_freekill", "jail.on_lr_start", "jail.on_lr_end", "jail.on_cells", "race.on_start", "race.on_checkpoint", "race.on_lap", "race.on_finish", "race.on_end",
    "ze.on_first", "ze.on_infected", "ze.on_button", "ze.on_escape", "ze.on_escaped", "ze.on_end",
];
/// Whose rules a mode with these nodes plays by: the nodes' prefix, that mode's id, what people call
/// it. Its plugins and settings are loaded with the mode's own (studio/mod.rs register_mode).
pub(crate) const RULES: [(&str, &str, &str); 3] = [("jail.", "jailbreak", "Jailbreak"), ("race.", "race", "Racing"), ("ze.", "ze", "Zombie Escape")];
/// The map hints' kinds (tools/hints.rs KINDS without routes), as `lsg_hints` numbers them.
const HINT_KINDS: [&str; 8] = ["camp", "sniper", "hold", "use", "base", "jump", "duck", "avoid"];

/// The built-in mode whose rules this graph uses (the first, when it's more: the checks refuse that).
pub(crate) fn rules(g: &Graph) -> Option<&'static str> {
    RULES.iter().find(|(p, _, _)| g.nodes.iter().any(|n| n.kind.starts_with(p))).map(|r| r.1)
}

/// Every node kind of this block (its test covers them all).
pub(crate) fn kinds() -> Vec<&'static str> {
    ACTION_KINDS.iter().chain(PURE_KINDS.iter()).chain(EVENT_KINDS.iter()).copied().collect()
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
pub(super) fn pure_value(gen: &Gen, node: &str, n: &Node, def: &'static NodeDef, pin: &str) -> Option<String> {
    if !PURE_KINDS.contains(&def.kind.as_str()) {
        return None;
    }
    if def.kind.starts_with("hint.") {
        let kind = HINT_KINDS.iter().position(|k| *k == gen.choice(n, def, "kind")).unwrap_or(0);
        let of = format!("{kind}, {}", team_lit(gen.choice(n, def, "team")));
        let one = match def.kind.as_str() {
            "hint.all" => return Some(format!("lsg_hint_all({of})")),
            "hint.nearest" => format!("lsg_hint_near({of}, {})", gen.need(node, "pos", "vector")),
            _ => format!("lsg_hint_rand({of})"),
        };
        return Some(match pin {
            "found" => format!("({one} >= 0 ? 1 : 0)"),
            "yaw" => format!("lsg_hint_yaw({one})"),
            _ => format!("lsg_hint_pos({one})"),
        });
    }
    if def.kind == "jail.warden" {
        return Some("lsg_rule(\"gm_jail.amxx\", \"api_warden\", 0, 0)".into());
    }
    let p = gen.need(node, "player", "player");
    Some(match def.kind.as_str() {
        "power.has" => format!("lsg_power_has({p}, {})", pawn_str(gen.choice(n, def, "power"))),
        "jail.is_rebel" => format!("lsg_rule(\"gm_jail.amxx\", \"api_rebel\", {p}, 0)"),
        "ze.is_zombie" => format!("lsg_rule(\"gm_ze.amxx\", \"api_zombie\", {p}, 0)"),
        "race.place" => {
            let what = match pin {
                "lap" => 1,
                "checkpoint" => 2,
                _ => 0,
            };
            format!("float(lsg_rule(\"gm_race.amxx\", \"api_race\", {p}, {what}))")
        }
        "wpn.held" => format!("lsg_cw_held({p})"),
        "wpn.is_holding" => format!("lsg_cw_holding({p}, {})", weapon(gen, node, n)),
        _ => format!("lsg_cw_call(\"api_has\", {p}, {})", weapon(gen, node, n)),
    })
}

/// The node's code (inside its function), before Then.
#[allow(clippy::too_many_arguments)]
pub(super) fn action(gen: &Gen, id: &str, n: &Node, def: &'static NodeDef, b: &mut Out, inp: &dyn Fn(&str, &str) -> String, exit: &dyn Fn(&str) -> String, err: &dyn Fn(&str) -> String) {
    if def.kind == "power.clear" {
        let which = gen.choice(n, def, "power");
        b.line(format!("\tlsg_power_end({}, {})", inp("player", "player"), pawn_str(if which == "all" { "" } else { which })));
        let e = exit("cleared");
        if !e.is_empty() {
            b.line(e);
        }
        return;
    }
    let (call, pin, why, ok) = match def.kind.as_str() {
        "power.apply" => {
            let by = if gen.v.data_source(id, "by").is_some() { inp("by", "player") } else { "0".into() };
            (
                format!("lsg_power({}, {}, {}, {}, {by})", inp("player", "player"), pawn_str(gen.choice(n, def, "power")), inp("secs", "number"), inp("strength", "number")),
                "done",
                "Not applied: that player isn't alive, or gm_classes isn't running.",
                "applied",
            )
        }
        "jail.order" => {
            let what = pawn_str(gen.choice(n, def, "order"));
            let at = if gen.v.data_source(id, "pos").is_some() { inp("pos", "vector") } else { "-1".into() };
            (
                format!("lsg_jail_order({what}, {at})"),
                "done",
                "Not given: no round going, a last request, no warden, or Jailbreak isn't running.",
                "given",
            )
        }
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
    let has = |f: &dyn Fn(&str) -> bool| g.nodes.iter().any(|n| f(n.kind.as_str()));
    if has(&|k| k.starts_with("wpn.") && kinds().contains(&k)) {
        o.line(WEAPONS_PAWN);
    }
    if has(&|k| k.starts_with("power.")) {
        o.line(POWER_PAWN);
    }
    if has(&|k| k.starts_with("hint.")) {
        o.line(HINT_PAWN);
    }
    if has(&|k| ["jail.warden", "jail.is_rebel", "race.place", "ze.is_zombie"].contains(&k)) {
        o.line(RULE_PAWN);
    }
    if has(&|k| k == "jail.order") {
        o.line(ORDER_PAWN);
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

const POWER_PAWN: &str = r#"// ---- powers: gm_classes runs them (a custom weapon's are gm_customweapons'), nothing when it isn't running ----
stock lsg_power(id, const kind[], Float:secs, Float:strength, by)
{
	if (!lsg_ok(id) || callfunc_begin("api_power", "gm_classes.amxx") != 1)
		return 0
	callfunc_push_int(id)
	callfunc_push_str(kind, false)
	callfunc_push_float(secs)
	callfunc_push_float(strength)
	callfunc_push_int(lsg_ok(by) ? by : 0)
	return callfunc_end()
}

stock lsg_power_ask(const file[], const func[], id, const kind[])
{
	if (!lsg_ok(id) || callfunc_begin(func, file) != 1)
		return 0
	callfunc_push_int(id)
	callfunc_push_str(kind, false)
	return callfunc_end()
}

stock lsg_power_has(id, const kind[])
	return (lsg_power_ask("gm_classes.amxx", "api_power_has", id, kind) || lsg_power_ask("gm_customweapons.amxx", "api_power_has", id, kind)) ? 1 : 0

stock lsg_power_end(id, const kind[])
{
	lsg_power_ask("gm_classes.amxx", "api_power_end", id, kind)
	lsg_power_ask("gm_customweapons.amxx", "api_power_end", id, kind)
}
"#;

const HINT_PAWN: &str = r#"// ---- map hints (maps/<map>.lsh), read the first time they're asked for; no file: none ----
#define LSG_HINTS 512
stock g_lsgHn = -1, g_lsgHk[LSG_HINTS], g_lsgHt[LSG_HINTS], Float:g_lsgHp[LSG_HINTS][4]

stock lsg_hints()
{
	if (g_lsgHn >= 0)
		return
	g_lsgHn = 0
	static const KINDS[][] = { "camp", "sniper", "hold", "use", "base", "jump", "duck", "avoid" }
	new map[64], line[256], kind[16], x[3][24], bool:head, bool:rest
	get_mapname(map, charsmax(map))
	new f = fopen(fmt("maps/%s.lsh", map), "rt")
	if (!f)
		f = fopen(fmt("maps/%s.lsh", map), "rt", true)
	if (!f)
		return
	for (new n = 0; n < 4096 && g_lsgHn < LSG_HINTS && fgets(f, line, charsmax(line)) > 0; n++)
	{
		// (the rest of a line too long to read: a route's)
		new bool:skip = rest, len = strlen(line)
		rest = len > 0 && line[len - 1] != '^n'
		if (skip)
			continue
		replace_string(line, charsmax(line), "^t", " ")
		trim(line)
		if (!line[0] || (line[0] == '/' && line[1] == '/'))
			continue
		if (!head)
		{
			if (!equal(line, "lsh ", 4))
				break
			head = true
			continue
		}
		new at = contain(line, " note=")
		if (at >= 0)
			line[at] = 0
		kind[0] = x[0][0] = x[1][0] = x[2][0] = 0
		parse(line, kind, charsmax(kind), x[0], charsmax(x[]), x[1], charsmax(x[]), x[2], charsmax(x[]))
		if (!x[2][0])
			continue
		for (new k = 0; k < sizeof KINDS; k++)
		{
			if (!equal(kind, KINDS[k]))
				continue
			for (new i = 0; i < 3; i++)
				g_lsgHp[g_lsgHn][i] = str_to_float(x[i])
			at = contain(line, " yaw=")
			g_lsgHp[g_lsgHn][3] = at >= 0 ? str_to_float(line[at + 5]) : 0.0
			g_lsgHk[g_lsgHn] = k
			g_lsgHt[g_lsgHn++] = contain(line, " team=ct") >= 0 ? 2 : contain(line, " team=t") >= 0 ? 1 : 0
			break
		}
	}
	fclose(f)
}

// is hint h of this kind, for this team (0: any)?
stock bool:lsg_hint_is(h, kind, team)
	return g_lsgHk[h] == kind && (!team || !g_lsgHt[h] || g_lsgHt[h] == team)

// the closest one's number, or -1
stock lsg_hint_near(kind, team, pos)
{
	lsg_hints()
	new Float:o[3], Float:p[3], Float:best, pick = -1
	lsg_vto(pos, o)
	for (new h = 0; h < g_lsgHn; h++)
	{
		if (!lsg_hint_is(h, kind, team))
			continue
		for (new i = 0; i < 3; i++)
			p[i] = g_lsgHp[h][i]
		new Float:d = get_distance_f(o, p)
		if (pick < 0 || d < best)
		{
			best = d
			pick = h
		}
	}
	return pick
}

stock lsg_hint_rand(kind, team)
{
	lsg_hints()
	new n, pick = -1
	for (new h = 0; h < g_lsgHn; h++)
		if (lsg_hint_is(h, kind, team) && random_num(1, ++n) == 1)
			pick = h
	return pick
}

stock lsg_hint_pos(h)
	return h < 0 ? lsg_vec(0.0, 0.0, 0.0) : lsg_vec(g_lsgHp[h][0], g_lsgHp[h][1], g_lsgHp[h][2])

stock Float:lsg_hint_yaw(h)
	return h < 0 ? 0.0 : g_lsgHp[h][3]

stock lsg_hint_all(kind, team)
{
	lsg_hints()
	new a = lsg_atmp()
	for (new h = 0; h < g_lsgHn; h++)
		if (lsg_hint_is(h, kind, team))
			lsg_apushv(a, lsg_hint_pos(h))
	return a
}
"#;

const RULE_PAWN: &str = r#"// ---- Jailbreak, Racing, Zombie Escape: their plugin's answer, 0 when it isn't running ----
stock lsg_rule(const file[], const func[], a, b)
{
	if (callfunc_begin(func, file) != 1)
		return 0
	callfunc_push_int(a)
	callfunc_push_int(b)
	return callfunc_end()
}
"#;

const ORDER_PAWN: &str = r#"// ---- Give Order (Jailbreak): gm_jail through callfunc ----
stock lsg_jail_order(const what[], pos)
{
	new Float:at[3]
	if (pos >= 0)
		lsg_vto(pos, at)
	if (callfunc_begin("api_order", "gm_jail.amxx") != 1)
		return 0
	callfunc_push_str(what, false)
	callfunc_push_array(_:at, 3, false)
	callfunc_push_int(pos >= 0 ? 1 : 0)
	return callfunc_end()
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
    // one built-in mode's rules at a time
    let with: Vec<&(&str, &str, &str)> = RULES.iter().filter(|(pre, _, _)| g.nodes.iter().any(|n| n.kind.starts_with(pre))).collect();
    if let [first, .., _] = with.as_slice() {
        for n in g.nodes.iter().filter(|n| with.iter().any(|r| r.0 != first.0 && n.kind.starts_with(r.0))) {
            p.push(Problem { level: "error", node: Some(n.id.clone()), pin: None, edge: None, message: crate::i18n::Msg::new("studio.gen.oneRulesOnly", "This mode already plays by {{rules}}'s rules: Jailbreak, Racing and Zombie Escape nodes can't be in one mode.").arg("rules", first.2).en() });
        }
    }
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
            ("warning", crate::i18n::Msg::new("studio.gen.noWeaponPicked", "No weapon picked: this does nothing until you pick one of your custom weapons, or wire a name in."))
        } else if weapon_text(s) != s {
            ("error", crate::i18n::Msg::new("studio.gen.weaponName", "A custom weapon's name is small letters, digits and _ (24 at most), as Weapon Studio names it (like plasma_rifle)."))
        } else {
            continue;
        };
        p.push(Problem { level, node: Some(n.id.clone()), pin: None, edge: None, message: message.en() });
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
            node("pa", "power.apply", json!({"power": "burn", "secs": 4, "strength": 8})),
            print("p4"),
            node("pc", "power.clear", json!({"power": "all"})),
            node("ph", "power.has", json!({"power": "burn"})),
            print("p5"),
            node("hn", "hint.nearest", json!({"kind": "sniper", "team": "ct"})),
            node("hr", "hint.random", json!({"kind": "base"})),
            node("ha", "hint.all", json!({})),
            print("p6"),
            print("p7"),
            node("al", "array.length", json!({"of": "vector"})),
            print("p8"),
        ];
        let wires = [
            ("e.then", "t.exec"), ("t.then", "p1.exec"), ("p1.then", "m.exec"), ("m.then", "p2.exec"), ("p2.then", "s.exec"), ("s.then", "p3.exec"), ("p3.then", "s2.exec"),
            ("e.player", "t.player"), ("e.player", "m.player"), ("e.player", "s.bot"), ("e.player", "s2.bot"), ("e.player", "h.player"), ("e.player", "i.player"), ("e.player", "a.player"),
            ("t.done", "p1.value"), ("i.out", "p2.value"), ("a.out", "p3.value"), ("h.out", "s.value"), ("e.price", "f.a0"), ("f.out", "s2.text"),
            ("s2.then", "pa.exec"), ("pa.then", "p4.exec"), ("p4.then", "pc.exec"), ("pc.then", "p5.exec"), ("p5.then", "p6.exec"), ("p6.then", "p7.exec"), ("p7.then", "p8.exec"),
            ("e.player", "pa.player"), ("e.player", "pa.by"), ("e.player", "pc.player"), ("e.player", "ph.player"), ("pa.done", "p4.value"), ("ph.out", "p5.value"), ("hr.out", "hn.pos"), ("hn.out", "p6.value"), ("hn.yaw", "p7.value"),
            ("ha.out", "al.array"), ("al.out", "p8.value"),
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
        for k in kinds().into_iter().filter(|k| rules_prefix(k).is_none()) {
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
            assert!(s.contains(if debug { "lsg_power(lsi0, \"burn\", lsi1, lsi2, lsi3)" } else { "\"burn\", 4.0, 8.0, ctx[" }) && s.contains(if debug { "lsg_power_end(lsi0" } else { "lsg_power_end(ctx[" }) && s.contains("lsg_power_has(ctx["), "{s}");
            assert!(s.contains("lsg_hint_pos(lsg_hint_near(1, 2, lsg_hint_pos(lsg_hint_rand(4, 0))))"), "{s}");
            assert!(s.contains("lsg_hint_all(0, 0)"), "{s}");
            assert!(!s.contains("native lsw_") && !s.contains("native botchat_"));
        }
    }

    fn rules_prefix(k: &str) -> Option<&'static str> {
        RULES.iter().map(|r| r.0).find(|p| k.starts_with(p))
    }

    /// Every Jailbreak, Racing and Zombie Escape node, a graph for each: checks clean, is in the
    /// plugin with its event's own public, and says whose rules the mode plays by.
    #[test]
    fn every_rules_node_generates() {
        for (prefix, mode, _) in RULES {
            let mut nodes = vec![json!({"id": "v", "type": "vec.make", "pos": {"x": 0, "y": 0}, "params": {}}), json!({"id": "pl", "type": "event.player_spawned", "pos": {"x": 0, "y": 0}, "params": {}})];
            let mut edges: Vec<Value> = Vec::new();
            let mut last = ("pl".to_string(), "then".to_string());
            let wire = |edges: &mut Vec<Value>, a: &str, ap: &str, b: &str, bp: &str| {
                let id = format!("w{}", edges.len());
                edges.push(json!({"id": id, "from": {"node": a, "pin": ap}, "to": {"node": b, "pin": bp}}));
            };
            for (i, d) in registry().nodes.iter().filter(|d| d.kind.starts_with(prefix)).enumerate() {
                assert!(kinds().contains(&d.kind.as_str()), "{}", d.kind);
                let id = format!("n{i}");
                nodes.push(json!({"id": id, "type": d.kind, "pos": {"x": 0, "y": 0}, "params": {}}));
                if d.inputs.iter().any(|p| p.id == "player") {
                    wire(&mut edges, "pl", "player", &id, "player");
                }
                if d.inputs.iter().any(|p| p.id == "pos") {
                    wire(&mut edges, "v", "out", &id, "pos");
                }
                if d.inputs.iter().any(|p| p.ty == "exec") {
                    wire(&mut edges, &last.0, &last.1, &id, "exec");
                    last = (id.clone(), "then".to_string());
                }
                for o in d.outputs.iter().filter(|o| o.ty != "exec") {
                    let show = format!("s{i}_{}", o.id);
                    nodes.push(json!({"id": show, "type": "debug.print", "pos": {"x": 0, "y": 0}, "params": {"text": "x", "chat": false}}));
                    wire(&mut edges, &id, &o.id, &show, "value");
                    if d.event {
                        wire(&mut edges, &id, "then", &show, "exec");
                        break;
                    }
                    wire(&mut edges, &last.0, &last.1, &show, "exec");
                    last = (show, "then".to_string());
                }
            }
            let v = json!({"schema": crate::tools::studio::graph::SCHEMA, "version": crate::tools::studio::graph::VERSION, "mode": {"id": "rules_every", "name": "Rules"}, "variables": [], "comments": [], "nodes": nodes, "edges": edges});
            let g = parse(&v.to_string()).unwrap();
            let probs = validate(&g);
            assert!(!probs.iter().any(|p| p.level == "error"), "{prefix}: {probs:#?}");
            assert_eq!(rules(&g), Some(mode));
            for debug in [false, true] {
                let s = generate(&g, debug).source;
                for k in EVENT_KINDS.iter().filter(|k| k.starts_with(prefix)) {
                    let public = k.replace("jail.", "jb_").replace("race.", "race_").replace("ze.", "ze_");
                    assert!(s.contains(&format!("public {public}(a, b, const s[])\n{{")), "{k}");
                }
            }
            // another mode's rules in the same graph: refused
            let mut v2 = v.clone();
            let other = if prefix == "race." { "ze.on_end" } else { "race.on_end" };
            v2["nodes"].as_array_mut().unwrap().push(json!({"id": "other", "type": other, "pos": {"x": 0, "y": 0}, "params": {}}));
            assert!(validate(&parse(&v2.to_string()).unwrap()).iter().any(|p| p.level == "error" && p.message.contains("can't be in one mode")));
        }
        assert_eq!(rules(&parse(&every().to_string()).unwrap()), None);
    }

    /// Nothing of this block is written into a plugin with none of its nodes.
    #[test]
    fn other_modes_dont_change() {
        let g = parse(super::super::tests::EVERY_NODE_3).unwrap();
        let s = generate(&g, false).source;
        assert!(!s.contains("lsg_cw_") && !s.contains("lsg_bot_say") && !s.contains("LSG_LSW") && !s.contains("lsg_power") && !s.contains("lsg_hint_") && !s.contains("lsg_rule("));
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
