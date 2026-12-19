/*
	gm_trail - the plan trail: where to go for your part of your team's plan, drawn on the floor for you

	When the bots' plan for the round is picked (Tactics on, a plan for the map; a Career night: the
	caller's or the one you picked as captain), you see the way to your part of it: short dashes on the
	floor in your team's color from where you stand to your spot, a marker at the spot, and a line in
	chat: "Plan: Split B, you: B apartments". A wait in the plan is said too ("wait here till 1:30").
	When the plan changes mid-round (the caller's finish, a rotation, the bomb down) the trail follows.

	The way is the bot brain's (ls_plan trail <player> -> ls_plan_trail, cs_bot_ls_plans.cpp TrailAnswer):
	the nav's shortest way through the stops still ahead, from your feet, asked about once a second.
	Drawn with temporary entities sent to you alone (nothing on the client is changed), at most
	TRAIL_DASHES dashes and the marker a second. It shows until you get to your spot (and again when
	the plan or your part of it changes, till you're there), or you're dead; with gm_trail_until set,
	also only that many seconds into the round (a change after that shows it again for a while).

	A Career night on a map the bots have no plans for (no bot nav yet, no bomb sites they can find):
	said once in chat, "No tactic trail on this map: bots don't know it yet." (the app's Match night
	page says it too), instead of nothing; and with a bot brain from before the trail (no
	ls_plan_trail to ask), "No tactic trail in this game: its bot brain is older than the trail."

	  gm_trail 0         the trail for people who haven't chosen: off by default, on in Career nights and
	                     Practice (gamemodes.sma: base.cfg 0, practice.cfg and a Career night 1), or the
	                     app's switch (the Bots page's row, Career's and the overlay's)
	  gm_trail_explicit  1: gm_trail is someone's choice (a saved setting: the app's switch, the menu),
	                     0: it's the game's default (gamemodes.sma sets it with the configs)
	  gm_trail_until 0   seconds into the round it's shown at most (0: till you're at your spot)
	  /trail             on or off for you, kept for you (data/vault/gm_trail.vault); "trail" in the
	                     console is the same, for a key (bind t trail)
	  gm_trail_say 1     the plan line in chat ("Plan: ..., you: ..."); Practice's executes turn it off for
	                     the map (gm_practice says it with the way to the spot); every map starts at 1
	  trail_info()       native: a person's plan, part and place now (gm_practice's hint and HUD)
	  gm_trail_debug 1   logs each answer, and asks for the first bot of each side as if it were a person
	                     (a bench check: the brain's answer for a person in its place)

	Whichever switch was touched last counts: gm_trail's last change by someone (gm_trail_explicit 1) is
	kept with its time, and a /trail from before it gives way to it (the app's or the overlay's switch on
	your own game wins over an old /trail; a /trail after it wins over the switch). A change that's only
	the game's default (a Career night turning it on, Quick play off again) isn't anyone's choice: it's
	what people get who haven't chosen, and every /trail still counts.
*/

#include <amxmodx>
#include <fakemeta>
#include <nvault>
#include <ls_cmd>
#include <ls_lang>

#define PLUGIN  "GM Trail"
#define VERSION "1.0"
#define AUTHOR  "Loner-Strike"

#define MAX_POINTS   40
#define TRAIL_DASHES 18
#define DASH_EVERY   64.0
#define DASH_LONG    28.0
#define TASK_TICK    7300
#define TASK_DEFAULT 7301

new g_pOn, g_pExplicit, g_pUntil, g_pDebug, g_pVer, g_pAnswer, g_pSay
new g_Vault = INVALID_HANDLE
new g_Beam

new bool:g_On[33]
new g_ChoseAt[33]              // when they last said /trail (0: never, or before gm_trail last changed)
new g_DefaultAt                  // when gm_trail last changed
new bool:g_DefaultReady
new g_Pts[33][MAX_POINTS][3]
new g_NPts[33]
new g_Spot[33][3]
new bool:g_Has[33]               // a trail to draw
new Float:g_AskedAt[33]
new g_SeenVer[33]
new g_Said[33][160]              // the plan line last said to them
new g_SaidWait[33][24]
new g_State[33][8]
new Float:g_ShowUntil[33]
new bool:g_Reached[33]           // got to their spot of this plan part (hidden till it changes)
// a Career night without plans: rounds a person on the trail got no plan, whether any plan was seen
// on this map, whether it was said
new g_NoPlanRounds, bool:g_PlanSeen, bool:g_NoPlanSaid, bool:g_NoPlanThisRound
// what a person's part of the plan is now, for trail_info (kept while they're dead, cleared each round)
new g_IPlan[33][48], g_IPart[33][48], g_IPlace[33][48]
new g_Pending                    // asked, the answer comes with the next frame (a brain without ls_cmd)
new g_Next = 1                   // round robin
new Float:g_RoundAt
new bool:g_Frozen = true

public plugin_natives()
{
	register_native("trail_info", "n_trail_info")
}

// trail_info(id, plan[], plen, part[], partlen, place[], placelen): -1 the trail is off for them,
// 0 no part of a plan for them yet this round, 1 plan, part ("" when the plan names none) and place
public n_trail_info(plugin, params)
{
	new id = get_param(1)
	if (id < 1 || id > MaxClients || !is_user_connected(id))
		return 0
	if (!g_On[id])
		return -1
	set_string(2, g_IPlan[id], get_param(3))
	set_string(4, g_IPart[id], get_param(5))
	set_string(6, g_IPlace[id], get_param(7))
	return g_IPlan[id][0] ? 1 : 0
}

public plugin_init()
{
	register_plugin(PLUGIN, VERSION, AUTHOR)
	ls_register_dictionaries()
	g_pOn = register_cvar("gm_trail", "0")
	g_pSay = register_cvar("gm_trail_say", "1")
	// (each map starts with the plan line said; Practice's executes turn it off for theirs)
	set_pcvar_num(g_pSay, 1)
	g_pExplicit = register_cvar("gm_trail_explicit", "0")
	g_pUntil = register_cvar("gm_trail_until", "0")
	g_pDebug = register_cvar("gm_trail_debug", "0")
	register_clcmd("say /trail", "cmd_trail")
	register_clcmd("say_team /trail", "cmd_trail")
	register_clcmd("trail", "cmd_trail")
	register_logevent("ev_round_start", 2, "1=Round_Start")
	register_event("HLTV", "ev_new_round", "a", "1=0", "2=0")
	hook_cvar_change(g_pOn, "on_default")
	hook_cvar_change(g_pExplicit, "on_default")
	set_task(0.1, "task_tick", TASK_TICK, _, _, "b")
}

public plugin_precache()
{
	g_Beam = precache_model("sprites/laserbeam.spr")
}

public plugin_cfg()
{
	g_pVer = get_cvar_pointer("ls_trail_ver")
	g_pAnswer = get_cvar_pointer("ls_plan_trail")
	g_Vault = nvault_open("gm_trail")
	set_task(5.0, "task_default")
}

public plugin_end()
{
	if (g_Vault != INVALID_HANDLE)
		nvault_close(g_Vault)
}

// ---- on or off, per player ----------------------------------------------------------------

// How a player is kept: a person by their Steam ID (or a Reunion VALVE_ ID), else by name
vault_key(id, out[], len)
{
	get_user_authid(id, out, len)
	if ((equal(out, "STEAM_", 6) && !equal(out, "STEAM_ID_", 9)) || (equal(out, "VALVE_", 6) && !equal(out, "VALVE_ID_", 9)))
		return
	new name[32]
	get_user_name(id, name, charsmax(name))
	formatex(out, len, "h:%s", name)
}

public client_putinserver(id)
{
	clear_trail(id)
	g_Said[id][0] = 0
	g_SaidWait[id][0] = 0
	g_SeenVer[id] = -1
	g_On[id] = get_pcvar_num(g_pOn) != 0
	g_ChoseAt[id] = 0
	if (is_user_bot(id) || g_Vault == INVALID_HANDLE)
		return
	new key[48], val[8], ts
	vault_key(id, key, charsmax(key))
	// (their own /trail counts when it's newer than the last change of gm_trail)
	if (nvault_lookup(g_Vault, key, val, charsmax(val), ts) && ts >= g_DefaultAt)
	{
		g_On[id] = str_to_num(val) != 0
		g_ChoseAt[id] = ts
	}
}

public client_disconnected(id)
{
	clear_trail(id)
}

public cmd_trail(id)
{
	if (!is_user_connected(id) || is_user_bot(id))
		return PLUGIN_HANDLED
	g_On[id] = !g_On[id]
	g_ChoseAt[id] = get_systime()
	if (g_Vault != INVALID_HANDLE)
	{
		new key[48]
		vault_key(id, key, charsmax(key))
		nvault_set(g_Vault, key, g_On[id] ? "1" : "0")
	}
	client_print(id, print_chat, "%L", id, g_On[id] ? "TRAIL_ON" : "TRAIL_OFF")
	if (g_On[id])
	{
		// (shown again now, for a while, even late in the round)
		g_Said[id][0] = 0
		g_SeenVer[id] = -1
		g_Reached[id] = false
		g_ShowUntil[id] = get_gametime() + 15.0
	}
	else
		clear_trail(id)
	return PLUGIN_HANDLED
}

// gm_trail's last change by someone (the app's switch, the overlay's), kept with its time: a /trail from
// before it gives way, one after it counts; a change that's only the game's default moves nobody's. Looked at once the map's configs have run (a restart's cvar is the
// default for a moment), then on each change.
public task_default()
{
	g_DefaultReady = true
	check_default()
}

// (looked at a moment later: the configs set gm_trail and gm_trail_explicit one after the other)
public on_default(pcvar, const old[], const now[])
{
	if (!g_DefaultReady)
		return
	remove_task(TASK_DEFAULT)
	set_task(0.5, "task_check_default", TASK_DEFAULT)
}

public task_check_default()
{
	check_default()
}

check_default()
{
	new on = get_pcvar_num(g_pOn) != 0
	if (g_Vault == INVALID_HANDLE)
		return
	new val[8], ts
	new bool:had = bool:nvault_lookup(g_Vault, "_default", val, charsmax(val), ts)
	if (had)
		g_DefaultAt = ts
	// the game's default, not anyone's choice: people who haven't chosen get it; nobody's /trail
	// gives way to it, and it isn't kept as the switch's last change
	if (!get_pcvar_num(g_pExplicit))
	{
		for (new i = 1; i <= MaxClients; i++)
			if (is_user_connected(i) && !is_user_bot(i) && !chose_since_switch(i) && g_On[i] != bool:on)
				set_on(i, bool:on)
		return
	}
	if (had && (str_to_num(val) != 0) == bool:on)
		return
	nvault_set(g_Vault, "_default", on ? "1" : "0")
	g_DefaultAt = get_systime()
	for (new i = 1; i <= MaxClients; i++)
	{
		if (!is_user_connected(i) || is_user_bot(i) || g_ChoseAt[i] >= g_DefaultAt)
			continue
		set_on(i, bool:on)
	}
}

// a /trail of their own since the switch was last changed by someone
bool:chose_since_switch(id)
{
	return g_ChoseAt[id] != 0 && g_ChoseAt[id] >= g_DefaultAt
}

set_on(i, bool:on)
{
	g_On[i] = on
	if (!on)
		clear_trail(i)
	else
	{
		g_SeenVer[i] = -1
		g_ShowUntil[i] = get_gametime() + 15.0
	}
}

// ---- the round ----------------------------------------------------------------------------

public ev_new_round()
{
	g_Frozen = true
	for (new i = 1; i <= MaxClients; i++)
	{
		clear_trail(i)
		g_Said[i][0] = 0
		g_SaidWait[i][0] = 0
		g_ShowUntil[i] = 0.0
		g_Reached[i] = false
		g_IPlan[i][0] = g_IPart[i][0] = g_IPlace[i][0] = 0
	}
	// (a round a person on the trail had no plan 3 s in: counted as the next one starts)
	if (g_NoPlanThisRound)
		g_NoPlanRounds++
	g_NoPlanThisRound = false
}

public ev_round_start()
{
	g_Frozen = false
	g_RoundAt = get_gametime()
	remove_task(TASK_TICK + 1)
	set_task(6.0, "task_no_plan_check", TASK_TICK + 1)
}

// A Career night where the bots have no plans for this map: said once, plainly (two rounds without a
// plan, and none ever on this map: a playbook's "no plan" round or the knife round alone isn't it)
public task_no_plan_check()
{
	// (a bot brain from before the trail: it can't be asked; said at the first live round)
	if (!g_pAnswer || !g_pVer)
	{
		if (!g_NoPlanSaid && career_night())
			say_no_trail("TRAIL_NO_BRAIN")
		return
	}
	if (g_NoPlanSaid || g_PlanSeen || g_NoPlanRounds < 1 || !g_NoPlanThisRound || !career_night())
		return
	say_no_trail("TRAIL_NO_PLANS")
}

say_no_trail(const key[])
{
	for (new i = 1; i <= MaxClients; i++)
	{
		if (!is_user_connected(i) || is_user_bot(i) || !g_On[i] || get_user_team(i) < 1 || get_user_team(i) > 2)
			continue
		client_print(i, print_chat, "%L", i, key)
		g_NoPlanSaid = true
	}
	if (g_NoPlanSaid)
		log_amx("[trail] no trail tonight (%s): said so", key)
}

bool:career_night()
{
	new p = get_cvar_pointer("gm_scrim_career")
	return p && get_pcvar_num(p) != 0
}

clear_trail(id)
{
	g_Has[id] = false
	g_NPts[id] = 0
	g_State[id][0] = 0
}

// Whether it's shown to them now: till they're at their spot (and after a change, till they're
// there again), within gm_trail_until when it's set
bool:showing(id)
{
	if (!g_On[id] || !g_Has[id] || equal(g_State[id], "there"))
		return false
	if (g_Reached[id] && get_gametime() > g_ShowUntil[id])
		return false
	return in_window(id)
}

// Within the time it's shown: freeze time, the round's first gm_trail_until seconds, a while after a change
bool:in_window(id)
{
	new Float:until = get_pcvar_float(g_pUntil)
	if (g_Frozen || until <= 0.0)
		return true
	new Float:now = get_gametime()
	return now - g_RoundAt <= until || now <= g_ShowUntil[id]
}

// ---- asking the brain ---------------------------------------------------------------------

bool:wanted(id)
{
	if (!is_user_connected(id) || !is_user_alive(id))
		return false
	if (is_user_bot(id))
		return get_pcvar_num(g_pDebug) != 0 && first_bot_of_team(id)
	return g_On[id]
}

bool:first_bot_of_team(id)
{
	new team = get_user_team(id)
	for (new i = 1; i < id; i++)
		if (is_user_connected(i) && is_user_bot(i) && is_user_alive(i) && get_user_team(i) == team)
			return false
	return true
}

public task_tick()
{
	if (!g_pAnswer || !g_pVer)
		return
	// (the last question's answer, when it came a frame later)
	if (g_Pending)
	{
		read_answer(g_Pending)
		g_Pending = 0
	}
	new Float:now = get_gametime()
	new ver = get_pcvar_num(g_pVer)
	// one question a tick: whoever's due (a second since the last, or something changed)
	for (new n = 0; n < MaxClients; n++)
	{
		new id = g_Next
		g_Next = g_Next % MaxClients + 1
		if (!wanted(id))
		{
			if (g_Has[id] && !is_user_bot(id))
				clear_trail(id)
			continue
		}
		// (nothing new for them: asked a second ago, or past the time it's shown - a change still shows)
		if (g_SeenVer[id] == ver && (now - g_AskedAt[id] < 1.0 || (!is_user_bot(id) && (!in_window(id) || (g_Reached[id] && now > g_ShowUntil[id])))))
			continue
		g_AskedAt[id] = now
		if (ls_brain_now("ls_plan trail %d%s", id, is_user_bot(id) ? " person" : ""))
			read_answer(id)
		else
			g_Pending = id
		break
	}
	// draw: each one's trail once a second, when its answer came
}

read_answer(id)
{
	static ans[1400]
	get_pcvar_string(g_pAnswer, ans, charsmax(ans))
	// "<player> <ver> <state> ..."
	new part[24], at = argparse(ans, 0, part, charsmax(part))
	if (at < 0 || str_to_num(part) != id)
		return
	at = argparse(ans, at, part, charsmax(part))
	if (at < 0)
		return
	g_SeenVer[id] = str_to_num(part)
	new st[8]
	at = argparse(ans, at, st, charsmax(st))
	if (at < 0)
		return
	if (get_pcvar_num(g_pDebug))
		log_amx("[trail] %s %d: %.160s", is_user_bot(id) ? "bot" : "person", id, ans)
	if (equal(st, "none"))
	{
		clear_trail(id)
		// (a person on the trail, 3 s into a live round, and the side has no plan)
		new why[12]
		argparse(ans, at, why, charsmax(why))
		if (!is_user_bot(id) && equal(why, "noplan") && !g_Frozen && get_gametime() - g_RoundAt >= 3.0)
			g_NoPlanThisRound = true
		return
	}
	g_PlanSeen = true
	// "<stop>/<stops> <wait> <value>|<plan>|<part>|<place>|<spot>|<points>": the value runs into the
	// first bar ("0|2-2-1 B|..."), so it's what's before it - argparse would take "0|2-2-1" for the
	// value, every field after it would be one off and the last bar never found: nothing said, nothing
	// drawn (what the bench's logged answers never showed)
	new stops[12], wait[4], value[12]
	at = argparse(ans, at, stops, charsmax(stops))
	at = at >= 0 ? argparse(ans, at, wait, charsmax(wait)) : -1
	new bar = at >= 0 ? contain(ans[at], "|") : -1
	if (bar < 0)
		return
	copy(value, min(bar, charsmax(value)), ans[at])
	trim(value)
	new fields[4][96], pos = at + bar + 1
	for (new f = 0; f < 4; f++)
	{
		new len = contain(ans[pos], "|")
		if (len < 0)
			return
		copy(fields[f], min(len, charsmax(fields[])), ans[pos])
		pos += len + 1
	}
	// the points
	new n, num[12], xyz[3], k
	new p = pos
	while (n < MAX_POINTS && (p = argparse(ans, p, num, charsmax(num))) >= 0)
	{
		xyz[k++] = str_to_num(num)
		if (k == 3)
		{
			g_Pts[id][n][0] = xyz[0]
			g_Pts[id][n][1] = xyz[1]
			g_Pts[id][n][2] = xyz[2]
			n++
			k = 0
		}
	}
	g_NPts[id] = n
	new sp[3][12]
	parse(fields[3], sp[0], charsmax(sp[]), sp[1], charsmax(sp[]), sp[2], charsmax(sp[]))
	for (new c = 0; c < 3; c++)
		g_Spot[id][c] = str_to_num(sp[c])
	copy(g_State[id], charsmax(g_State[]), st)
	g_Has[id] = n > 0
	if (is_user_bot(id))
		return
	copy(g_IPlan[id], charsmax(g_IPlan[]), fields[0])
	copy(g_IPart[id], charsmax(g_IPart[]), fields[1])
	g_IPlace[id][0] = 0
	if (fields[2][0] && !equal(fields[2], "-"))
		pretty_place(fields[2], g_IPlace[id], charsmax(g_IPlace[]))
	say_plan(id, fields[0], fields[1], fields[2], st)
	say_wait(id, st, wait[0], str_to_float(value))
	// (at their spot: hidden from now on, till the plan or their part changes - say_plan)
	if (equal(st, "there") && !g_Reached[id])
	{
		g_Reached[id] = true
		g_ShowUntil[id] = 0.0
		if (get_pcvar_num(g_pDebug))
			log_amx("[trail] person %d at the spot: hidden", id)
	}
	draw(id)
}

// A nav place as people write it: "BombsiteB" -> "Bombsite B", "LongA" -> "Long A", "CTSpawn" ->
// "CT spawn", "UpperTunnel" -> "Upper tunnel", "Tunnels2" -> "Tunnels 2". A capital starts a new
// word after a small letter or a digit, or when it starts a capitalized word after capitals
// ("CTSpawn": CT | Spawn). Words after the first are in small letters unless they're all capitals
// or one letter (CT, A, B).
pretty_place(const place[], out[], len)
{
	new n, word
	for (new i = 0; place[i] && n < len - 1; i++)
	{
		new c = place[i], p = i > 0 ? place[i - 1] : 0, nx = place[i + 1]
		new bool:up = c >= 'A' && c <= 'Z', bool:pup = p >= 'A' && p <= 'Z'
		new bool:plow = p >= 'a' && p <= 'z', bool:pdig = p >= '0' && p <= '9'
		new bool:dig = c >= '0' && c <= '9', bool:nlow = nx >= 'a' && nx <= 'z'
		// (a small word glued on in small letters before the next capital: "TopofMid" -> "Top of mid",
		// "BackoftheSite" -> "Back of the site"; only after three letters, so "Roof" stays whole)
		// (or right after one split off like that: "the" after "of")
		new glued = (plow && (word >= 3 || (word > 0 && word == glued_len(place, i - word)))) ? glued_word(place[i]) : 0
		if (i > 0 && p != ' ' && n < len - 2 && (glued || (up && (plow || pdig || (pup && nlow))) || (dig && !pdig)))
		{
			out[n++] = ' '
			word = 0
		}
		out[n++] = c
		word = c == ' ' ? 0 : word + 1
	}
	out[n] = 0
	// (words after the first: "Spawn" -> "spawn"; "CT", "A", "2" stay)
	new start = 0
	for (new i = 0; i <= n; i++)
	{
		if (out[i] && out[i] != ' ')
			continue
		if (start > 0 && i - start > 1 && out[start] >= 'A' && out[start] <= 'Z')
		{
			new bool:caps = true
			for (new k = start + 1; k < i; k++)
				if (out[k] >= 'a' && out[k] <= 'z')
					caps = false
			if (!caps)
				out[start] = out[start] - 'A' + 'a'
		}
		start = i + 1
	}
}

// How long the glued word split off at place[from] was (0: none there)
glued_len(const place[], from)
{
	return from > 0 ? glued_word(place[from]) : 0
}

// "of" or "the" in small letters right before a capital (or another of them): its length, else 0
glued_word(const at[])
{
	static const SMALL[][] = { "of", "the" }
	for (new k = 0; k < sizeof SMALL; k++)
	{
		new l = strlen(SMALL[k])
		if (strncmp(at, SMALL[k], l) != 0)
			continue
		new nx = at[l]
		if (nx >= 'A' && nx <= 'Z')
			return l
		if (glued_word(at[l]))
			return l
	}
	return 0
}

// The plan's line, said once a plan (and again when the plan or their part changes)
say_plan(id, const plan[], const part[], const place[], const st[])
{
	new where[96]
	if (part[0])
	{
		// ("Best spawns: up mid" is the playbook's note on who takes the part: the part is the rest)
		copy(where, charsmax(where), part)
		if (equali(where, "Best spawns: ", 13))
			copy(where, charsmax(where), part[13])
		// (the part's own name, and where it ends when that's a place of its own: the caller names the
		// end place and the night is judged by it, so the line says both; N-04)
		if (place[0] && !equal(place, "-"))
		{
			new at[48]
			pretty_place(place, at, charsmax(at))
			if (at[0] && containi(where, at) == -1)
				format(where, charsmax(where), "%s (%s)", where, at)
		}
	}
	else if (place[0] && !equal(place, "-"))
		pretty_place(place, where, charsmax(where))
	new key[160]
	formatex(key, charsmax(key), "%s|%s|%s", plan, where, equal(st, "rotate") ? "r" : "")
	if (equal(key, g_Said[id]))
		return
	new bool:first = g_Said[id][0] == 0
	copy(g_Said[id], charsmax(g_Said[]), key)
	g_SaidWait[id][0] = 0
	// (a new plan or part: shown till they're at the new spot)
	g_Reached[id] = false
	if (!first)
		g_ShowUntil[id] = get_gametime() + 15.0
	if (!g_On[id] || !get_pcvar_num(g_pSay))
		return
	if (equal(st, "rotate"))
	{
		new site[64]
		pretty_place(place, site, charsmax(site))
		client_print(id, print_chat, "%L", id, "TRAIL_ROTATE", site[0] ? site : where)
	}
	else if (where[0])
		client_print(id, print_chat, "%L", id, "TRAIL_PLAN", plan, where)
	else
		client_print(id, print_chat, "%L", id, "TRAIL_PLAN_ONLY", plan)
}

// A wait at the stop they're at: said once
say_wait(id, const st[], wait, Float:value)
{
	if (!equal(st, "wait") || wait == '-' || !g_On[id])
		return
	new key[24]
	formatex(key, charsmax(key), "%c%d", wait, wait == 'u' ? floatround(value) : 0)
	if (equal(key, g_SaidWait[id]))
		return
	copy(g_SaidWait[id], charsmax(g_SaidWait[]), key)
	switch (wait)
	{
		case 'u':
		{
			// (seconds into the round -> what the round clock shows then)
			new left = floatround(get_cvar_float("mp_roundtime") * 60.0 - value)
			if (left < 0)
				left = 0
			client_print(id, print_chat, "%L", id, "TRAIL_WAIT_TILL", left / 60, left % 60)
		}
		case 's': client_print(id, print_chat, "%L", id, "TRAIL_WAIT_SECS", floatround(value))
		case 'm': client_print(id, print_chat, "%L", id, "TRAIL_WAIT_TEAM")
		case 'g': client_print(id, print_chat, "%L", id, "TRAIL_WAIT_GROUP")
	}
}

// ---- drawing ------------------------------------------------------------------------------

draw(id)
{
	if (!showing(id) || !is_user_alive(id))
		return
	new r, g, b
	if (get_user_team(id) == 1)
	{
		r = 255; g = 150; b = 50
	}
	else
	{
		r = 90; g = 170; b = 255
	}
	// dashes along the way: one every DASH_EVERY units, the first a little ahead of their feet,
	// dimmer further on
	new Float:along = 0.0, Float:next = 40.0
	new dashes
	for (new k = 0; k + 1 < g_NPts[id] && dashes < TRAIL_DASHES; k++)
	{
		new Float:a[3], Float:c[3]
		for (new j = 0; j < 3; j++)
		{
			a[j] = float(g_Pts[id][k][j])
			c[j] = float(g_Pts[id][k + 1][j])
		}
		new Float:len = get_distance_f(a, c)
		if (len < 1.0)
			continue
		while (next + DASH_LONG <= along + len && dashes < TRAIL_DASHES)
		{
			new Float:t0 = (next - along) / len, Float:t1 = (next + DASH_LONG - along) / len
			new from[3], to[3]
			for (new j = 0; j < 3; j++)
			{
				from[j] = floatround(a[j] + (c[j] - a[j]) * t0)
				to[j] = floatround(a[j] + (c[j] - a[j]) * t1)
			}
			from[2] += 3
			to[2] += 3
			beam(id, from, to, r, g, b, 150 - dashes * 5, 3)
			dashes++
			next += DASH_EVERY
		}
		along += len
	}
	// the spot: a short post and a cross on the floor
	new base[3], top[3], x0[3], x1[3]
	base = g_Spot[id]
	base[2] += 2
	top = base
	top[2] += 40
	beam(id, base, top, r, g, b, 170, 4)
	x0 = base
	x1 = base
	x0[0] -= 14
	x1[0] += 14
	beam(id, x0, x1, r, g, b, 170, 4)
	x0 = base
	x1 = base
	x0[1] -= 14
	x1[1] += 14
	beam(id, x0, x1, r, g, b, 170, 4)
}

beam(id, const from[3], const to[3], r, g, b, bright, width)
{
	message_begin(MSG_ONE_UNRELIABLE, SVC_TEMPENTITY, _, id)
	write_byte(TE_BEAMPOINTS)
	write_coord(from[0])
	write_coord(from[1])
	write_coord(from[2])
	write_coord(to[0])
	write_coord(to[1])
	write_coord(to[2])
	write_short(g_Beam)
	write_byte(0)        // start frame
	write_byte(0)        // frame rate
	write_byte(11)       // life: 1.1 s, till the next one
	write_byte(width)
	write_byte(0)        // noise
	write_byte(r)
	write_byte(g)
	write_byte(b)
	write_byte(bright > 40 ? bright : 40)
	write_byte(0)        // scroll
	message_end()
}
