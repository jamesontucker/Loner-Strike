/*
	gm_race - Racing (the "race" mode)

	A race on kart and race maps: to the finish, or laps of a circuit, a finish order and a HUD.
	  - the course: read from the map by the bot brain ("ls_mode race on" writes maps/<map>.lsr):
	    the start where the vehicles stand (else the spawns), the finish the trigger furthest along
	    (else the furthest point), checkpoints about every 700 units; a course that comes back to
	    the start another way is a circuit, raced in laps (gm_race_laps);
	  - through every checkpoint in order (they're on the HUD as "checkpoint 4/12"); a skipped one
	    has to be gone back for;
	  - the finish order in chat as people cross the line, with their times; frags for it (3 for
	    the winner, 2 for second, 1 for the rest who finish);
	  - the round ends once everyone still in it has finished, or gm_race_wait seconds after the
	    winner (the clock runs out: the order so far);
	  - no fights unless gm_race_pvp 1 (a trap or a fall still hurts, a kart's bump doesn't); someone who dies is
	    back (race.cfg: mp_forcerespawn) with the checkpoints they got through.
	The bots race themselves (the brain: at the wheel if there are vehicles, on foot if not).

	say /race: the standings.
	The server log gets each racer's result when a round ends (for the regression gate,
	scripts/race-gate.py): "Name<uid><id><TEAM>" triggered "race_result" (checkpoints "N") (of "M")
	(lap "L") (laps "K") (place "P") (time "T"), checkpoints counted over every lap, place 0 for
	not finished; then World triggered "race_round" (racers "R") (finished "F") (checkpoints "M") (laps "K").
	Cvars: gm_race 1, gm_race_laps 3, gm_race_pvp 0, gm_race_wait 30, gm_race_debug 0
*/

#include <amxmodx>
#include <ls_lang>
#include <fakemeta>
#include <hamsandwich>

#define PLUGIN  "GM Race"
#define VERSION "1.0"
#define AUTHOR  "Loner-Strike"

#define MAX_CP 64
#define TASK_TICK 6300
#define TASK_HUD 6301
#define TASK_READ 6302
#define TASK_END 6303

new g_pOn, g_pLaps, g_pPvp, g_pWait, g_pDebug
new bool:g_brain

new Float:g_cp[MAX_CP][4]	// x y z reach
new g_cps
new bool:g_loop
new g_laps = 1

new g_next[33], g_lap[33], g_place[33]
new Float:g_time[33]
new g_finishers
new Float:g_startAt
new bool:g_racing, bool:g_ended
new bool:g_raced[33], bool:g_logged
new g_hud

public plugin_init()
{
	ls_register_dictionaries()
	register_plugin(PLUGIN, VERSION, AUTHOR)
	g_pOn = register_cvar("gm_race", "1")
	g_pLaps = register_cvar("gm_race_laps", "3")
	g_pPvp = register_cvar("gm_race_pvp", "0")
	g_pWait = register_cvar("gm_race_wait", "30")
	g_pDebug = register_cvar("gm_race_debug", "0")
	register_cvar("gm_race_version", VERSION, FCVAR_SERVER | FCVAR_SPONLY)
	register_event("HLTV", "ev_new_round", "a", "1=0", "2=0")
	register_logevent("ev_round_start", 2, "1=Round_Start")
	register_logevent("ev_round_end", 2, "1=Round_End")
	// (RegisterHamPlayer: Condition Zero bots are another class, a "player" hook misses them, and
	// "no fights" kept only the bots from hurting people)
	RegisterHamPlayer(Ham_TakeDamage, "fw_takedamage")
	register_clcmd("say /race", "cmd_race")
	register_clcmd("say_team /race", "cmd_race")
	g_hud = CreateHudSyncObj()
}

public plugin_cfg()
{
	new ver = get_cvar_pointer("ls_mode_ver")
	g_brain = ver && get_pcvar_num(ver) >= 6
	brain("race on")
	set_task(1.5, "task_read", TASK_READ)
	set_task(0.1, "task_tick", TASK_TICK, _, _, "b")
	set_task(0.5, "task_hud", TASK_HUD, _, _, "b")
}

public plugin_end()
{
	brain("race off")
}

brain(const what[])
{
	if (g_brain)
		server_cmd("ls_mode %s", what)
}

dbg(const fmt[], any:...)
{
	if (!get_pcvar_num(g_pDebug))
		return
	new line[192]
	vformat(line, charsmax(line), fmt, 2)
	log_amx("%s", line)
}

// maps/<map>.lsr, from the brain: "loop laps count", then "x y z reach" a line
public task_read()
{
	new map[64], path[96], line[96]
	get_mapname(map, charsmax(map))
	formatex(path, charsmax(path), "maps/%s.lsr", map)
	new f = fopen(path, "rt")
	if (!f)
	{
		if (g_brain)
			set_task(2.0, "task_read", TASK_READ)
		return
	}
	g_cps = 0
	new header = 0
	while (!feof(f))
	{
		fgets(f, line, charsmax(line))
		trim(line)
		if (!line[0] || line[0] == '/')
			continue
		new a[16], b[16], c[16], d[16]
		parse(line, a, charsmax(a), b, charsmax(b), c, charsmax(c), d, charsmax(d))
		if (!header)
		{
			g_loop = str_to_num(a) != 0
			header = 1
			continue
		}
		if (g_cps >= MAX_CP)
			break
		g_cp[g_cps][0] = str_to_float(a)
		g_cp[g_cps][1] = str_to_float(b)
		g_cp[g_cps][2] = str_to_float(c)
		g_cp[g_cps][3] = str_to_float(d)
		g_cps++
	}
	fclose(f)
	g_laps = g_loop ? max(1, get_pcvar_num(g_pLaps)) : 1
	dbg("race: %s course, %d checkpoints, %d lap(s)", g_loop ? "a circuit" : "a one-way", g_cps, g_laps)
}

public ev_new_round()
{
	remove_task(TASK_END)
	// (a round that ended without its Round_End line - a restart, a map change's last round - logged now)
	log_results()
	g_racing = false
	g_ended = false
	g_logged = false
	g_finishers = 0
	for (new i = 1; i <= 32; i++)
	{
		g_raced[i] = false
		g_next[i] = 0
		g_lap[i] = 0
		g_place[i] = 0
		g_time[i] = 0.0
	}
	if (get_pcvar_num(g_pOn))
		brain("race on")
	if (g_cps)
		g_laps = g_loop ? max(1, get_pcvar_num(g_pLaps)) : 1
}

public ev_round_start()
{
	g_racing = get_pcvar_num(g_pOn) != 0
	g_logged = false
	g_startAt = get_gametime()
	// rams that hurt and vehicles that wreck only in a race with fights (a bump in a plain race is a bump)
	set_cvar_num("mp_ls_vehicles", get_pcvar_num(g_pPvp) ? 1 : 0)
	if (g_racing && g_cps)
	{
		ls_happened("race_on_start", g_laps, g_cps)
		set_hudmessage(80, 255, 80, -1.0, 0.3, 0, 0.0, 2.0, 0.1, 0.5, -1)
		ShowSyncHudMsg(0, g_hud, "GO!")
	}
}

// No fights in a race (gm_race_pvp 0): a hit from another player does nothing; the map still hurts
public fw_takedamage(victim, inflictor, attacker, Float:damage, bits)
{
	if (!get_pcvar_num(g_pOn) || get_pcvar_num(g_pPvp))
		return HAM_IGNORED
	if (attacker >= 1 && attacker <= 32 && attacker != victim && is_user_connected(attacker))
		return HAM_SUPERCEDE
	// (a kart that bumps someone - another racer at its side, its own driver bounced off it: a bump, not a death.
	// The game crushes for 150 whoever a vehicle can't push, with the vehicle for the attacker, so bots and people
	// died two at a time where karts met on he_kart-race. A trap's crush still kills)
	if ((bits & DMG_CRUSH) && inflictor > MaxClients && pev_valid(inflictor))
	{
		new cls[16]
		pev(inflictor, pev_classname, cls, charsmax(cls))
		if (equal(cls, "func_vehicle"))
			return HAM_SUPERCEDE
	}
	return HAM_IGNORED
}

bool:through(id, cp)
{
	new Float:o[3]
	pev(id, pev_origin, o)
	new Float:dx = o[0] - g_cp[cp][0], Float:dy = o[1] - g_cp[cp][1], Float:dz = o[2] - g_cp[cp][2]
	return dx * dx + dy * dy < g_cp[cp][3] * g_cp[cp][3] && floatabs(dz) < 220.0
}

public task_tick()
{
	if (!g_racing || !g_cps || g_ended)
		return
	new players = 0, done = 0
	for (new id = 1; id <= 32; id++)
	{
		if (!is_user_alive(id))
			continue
		players++
		g_raced[id] = true
		if (g_place[id])
		{
			done++
			continue
		}
		while (!g_place[id] && through(id, g_next[id]))
		{
			g_next[id]++
			ls_happened("race_on_checkpoint", id, g_next[id])
			if (g_next[id] >= g_cps)
			{
				g_next[id] = 0
				g_lap[id]++
				ls_happened("race_on_lap", id, g_lap[id])
				if (g_lap[id] >= g_laps)
					finish(id)
				else
					client_print(id, print_center, "%L", id, "RC_LAP_OF", g_lap[id] + 1, g_laps)
			}
		}
		if (g_place[id])
			done++
	}
	// everyone still in it over the line: the race is over
	if (players && done == players)
		end_race("everyone finished")
}

finish(id)
{
	g_place[id] = ++g_finishers
	g_time[id] = get_gametime() - g_startAt
	new name[32], t[16]
	get_user_name(id, name, charsmax(name))
	fmt_time(g_time[id], t, charsmax(t))
	new ps[16]
	for (new p = 1; p <= MaxClients; p++)
	{
		if (!is_user_connected(p) || is_user_bot(p))
			continue
		place_str(p, g_place[id], ps, charsmax(ps))
		client_print(p, print_chat, "[%L] %L", p, "RC_TAG", p, "RC_FINISHED", name, ps, t)
	}
	new frags = g_place[id] == 1 ? 3 : g_place[id] == 2 ? 2 : 1
	set_pev(id, pev_frags, float(pev(id, pev_frags) + frags))
	ls_happened("race_on_finish", id, g_place[id], fmt("%.2f", g_time[id]))
	dbg("race: %s finished %d (%s)", name, g_place[id], t)
	if (g_place[id] == 1)
	{
		new wait = get_pcvar_num(g_pWait)
		if (wait > 0)
			set_task(float(wait), "task_end", TASK_END)
	}
}

public task_end()
{
	end_race("the winner's wait is over")
}

end_race(const why[])
{
	if (g_ended)
		return
	g_ended = true
	g_racing = false
	new first = 0
	for (new id = 1; id <= 32; id++)
		if (g_place[id] == 1)
			first = id
	ls_happened("race_on_end", first)
	dbg("race: over (%s)", why)
	if (first)
	{
		new name[32]
		get_user_name(first, name, charsmax(name))
		set_hudmessage(255, 220, 60, -1.0, 0.25, 0, 0.0, 5.0, 0.1, 0.5, -1)
		ShowSyncHudMsg(0, g_hud, "%L", LANG_PLAYER, "RC_WINS", name)
		server_cmd("endround %s", get_user_team(first) == 1 ? "T" : "CT")
	}
	else
		server_cmd("endround draw")
}

public ev_round_end()
{
	log_results()
}

// Each racer's result in the server log, once a round: checkpoints through (over every lap), the lap
// they were on, their place and time (0: not finished)
log_results()
{
	if (g_logged || !g_cps || g_startAt <= 0.0)
		return
	g_logged = true
	new racers = 0
	for (new id = 1; id <= MaxClients; id++)
	{
		if (!g_raced[id] || !is_user_connected(id))
			continue
		racers++
		new name[32], auth[36], team[16]
		get_user_name(id, name, charsmax(name))
		get_user_authid(id, auth, charsmax(auth))
		get_user_team(id, team, charsmax(team))
		new through = g_place[id] ? g_laps * g_cps : g_lap[id] * g_cps + g_next[id]
		log_message("^"%s<%d><%s><%s>^" triggered ^"race_result^" (checkpoints ^"%d^") (of ^"%d^") (lap ^"%d^") (laps ^"%d^") (place ^"%d^") (time ^"%.1f^")",
			name, get_user_userid(id), auth, team, through, g_laps * g_cps, min(g_lap[id] + 1, g_laps), g_laps, g_place[id], g_place[id] ? g_time[id] : 0.0)
	}
	if (racers)
		log_message("World triggered ^"race_round^" (racers ^"%d^") (finished ^"%d^") (checkpoints ^"%d^") (laps ^"%d^")", racers, g_finishers, g_laps * g_cps, g_laps)
}

// how far along: laps, checkpoints, and how near the next one
Float:progress(id)
{
	if (g_place[id])
		return 1000000.0 - float(g_place[id])
	new Float:o[3]
	pev(id, pev_origin, o)
	new n = g_next[id]
	new Float:d = floatsqroot((o[0] - g_cp[n][0]) * (o[0] - g_cp[n][0]) + (o[1] - g_cp[n][1]) * (o[1] - g_cp[n][1]))
	return float(g_lap[id] * g_cps + n) * 10000.0 - floatmin(d, 9999.0)
}

place_of(id)
{
	new Float:mine = progress(id), place = 1
	for (new o = 1; o <= 32; o++)
		if (o != id && is_user_alive(o) && progress(o) > mine)
			place++
	return place
}

public task_hud()
{
	if (!g_cps || !get_pcvar_num(g_pOn))
		return
	new alive = 0
	for (new id = 1; id <= 32; id++)
		if (is_user_alive(id))
			alive++
	for (new id = 1; id <= 32; id++)
	{
		if (!is_user_connected(id) || is_user_bot(id) || !is_user_alive(id))
			continue
		set_hudmessage(120, 200, 255, 0.02, 0.2, 0, 0.0, 0.6, 0.0, 0.0, -1)
		if (g_place[id])
		{
			new t[16], ps[16]
			fmt_time(g_time[id], t, charsmax(t))
			place_str(id, g_place[id], ps, charsmax(ps))
			ShowSyncHudMsg(id, g_hud, "%L", id, "RC_HUD_FINISHED", ps, t)
		}
		else if (g_laps > 1)
			ShowSyncHudMsg(id, g_hud, "%L", id, "RC_HUD_LAPS", g_lap[id] + 1, g_laps, g_next[id], g_cps, place_of(id), alive)
		else
			ShowSyncHudMsg(id, g_hud, "%L", id, "RC_HUD", g_next[id], g_cps, place_of(id), alive)
	}
}

public cmd_race(id)
{
	if (!g_cps)
	{
		client_print(id, print_chat, "[%L] %L", id, "RC_TAG", id, "RC_NO_COURSE")
		return PLUGIN_CONTINUE
	}
	new order[32], n = 0
	for (new o = 1; o <= 32; o++)
		if (is_user_alive(o))
			order[n++] = o
	// (by how far along: a few swaps, it's 32 at most)
	for (new i = 0; i < n; i++)
		for (new j = i + 1; j < n; j++)
			if (progress(order[j]) > progress(order[i]))
			{
				new t = order[i]
				order[i] = order[j]
				order[j] = t
			}
	for (new i = 0; i < n && i < 5; i++)
	{
		new name[32]
		get_user_name(order[i], name, charsmax(name))
		if (g_place[order[i]])
		{
			new t[16]
			fmt_time(g_time[order[i]], t, charsmax(t))
			client_print(id, print_chat, "[%L] %L", id, "RC_TAG", id, "RC_STAND_DONE", i + 1, name, t)
		}
		else
			client_print(id, print_chat, "[%L] %L", id, "RC_TAG", id, "RC_STAND", i + 1, name, g_lap[order[i]] + 1, g_next[order[i]], g_cps)
	}
	return PLUGIN_CONTINUE
}

fmt_time(Float:secs, out[], len)
{
	new m = floatround(secs, floatround_floor) / 60
	new Float:s = secs - float(m * 60)
	formatex(out, len, "%d:%s%.1f", m, s < 10.0 ? "0" : "", s)
}

// 1st, 2nd... for a player: a language with its own way sets RC_PLACE ("%d." etc.)
place_str(id, n, out[], len)
{
	new f[16]
	if (ls_lookup(f, charsmax(f), "RC_PLACE", id) && f[0] && !equal(f, "-"))
	{
		formatex(out, len, f, n)
		return
	}
	new s[3]
	if (n % 100 >= 11 && n % 100 <= 13)
		copy(s, charsmax(s), "th")
	else if (n % 10 == 1)
		copy(s, charsmax(s), "st")
	else if (n % 10 == 2)
		copy(s, charsmax(s), "nd")
	else if (n % 10 == 3)
		copy(s, charsmax(s), "rd")
	else
		copy(s, charsmax(s), "th")
	formatex(out, len, "%d%s", n, s)
}

/* ---- Game Mode Studio's Racing nodes (callfunc, no native needed; events: ls_happened.inc) ---- */
#include <ls_happened>

// a player's race: 0 their place, 1 the lap they're on (from 1), 2 checkpoints through this lap. 0: not racing
public api_race(id, what)
{
	if (id < 1 || id > MaxClients || !is_user_connected(id) || !g_cps || (!g_racing && !g_place[id]))
		return 0
	if (what == 1)
		return min(g_lap[id] + 1, g_laps)
	if (what == 2)
		return g_place[id] ? g_cps : g_next[id]
	return g_place[id] ? g_place[id] : is_user_alive(id) ? place_of(id) : 0
}
