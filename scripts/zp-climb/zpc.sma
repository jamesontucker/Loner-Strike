/*
	zpc - test-server helper for the Zombie Plague climb tests (never shipped, never on a real server).

	The stand-in person (scripts/career-night-tests/standin.py) never moves itself; this puts it at a climb
	spot each round (a crate top, a roof, a ledge, a hole or vent), keeps it human and alive (no infection,
	no damage), and logs what the bots do about it to addons/amxmodx/logs/zpc.log:

	  ZPC round <n> <map> spot <k> <x y z> c<crouched>        the person is put there (feet at z)
	  ZPC turn <t>                                            the round's first zombie turned
	  ZPC reach <t> <zombie> <how> <dist> <dz>                 a zombie got to it (a knife swing that hit, or in reach)
	  ZPC z <t> <zombie> <dist> <dist2d> <dz> <vis> <x y z>    each zombie bot each second
	  ZPC h <t> <human> <x y z> <roof> <floor>                 each human bot each second (roof: a ceiling within 160
	                                                          over its head; floor: how far down the ground is 64 out,
	                                                          the lowest of 8 directions - high ground shows as a drop)
	  ZPC end <t>                                             the round ended

	zpc_spots "x y z c;x y z c;..."   the spots, one per round in turn (c 1: crouched - a vent, a hole)
	zpc_on 1                          put the person at a spot each round
	zpc_endafter 10                   end the round this long after the first zombie gets to it (0 never)
	zpc_allzombie 0                   1: at the turn every bot turns, the person is the one human left (the climb test alone)
*/

#include <amxmodx>
#include <fakemeta>
#include <hamsandwich>

// (ZP 4.3, or ZP 5.0 with ZP5 defined - Zombie Escape runs on 5.0: amxxpc zpc.sma ZP5=1)
#if defined ZP5
native zp_core_is_zombie(id)
native zp_core_infect(id, attacker = 0)
native zp_core_cure(id, attacker = 0)
#define zp_get_user_zombie(%1) zp_core_is_zombie(%1)
#define zp_infect_user(%1,%2,%3,%4) zp_core_infect(%1, %2)
#define zp_disinfect_user(%1,%2) zp_core_cure(%1, 0)
#else
native zp_get_user_zombie(id)
native zp_infect_user(id, infector = 0, silent = 0, rewards = 0)
native zp_disinfect_user(id, silent = 0)
#endif

#define ZP_PLUGIN_HANDLED 97
#define MAXSPOTS 32

new g_on, g_spotsCv, g_endAfter, g_anyReach, g_allZombie
new Float:g_spot[MAXSPOTS][3], g_spotCrouch[MAXSPOTS], g_spots
new g_round, g_cur = -1
new Float:g_roundAt, Float:g_turnAt
new g_reached[33]
new g_log[64]

public plugin_init()
{
	register_plugin("zpc test helper", "1.0", "Loner-Strike tests")
	g_on = register_cvar("zpc_on", "1")
	g_spotsCv = register_cvar("zpc_spots", "")
	g_endAfter = register_cvar("zpc_endafter", "10")
	g_allZombie = register_cvar("zpc_allzombie", "0")
	register_srvcmd("zpc_put", "cmd_put")
	register_srvcmd("zpc_where", "cmd_where")
	register_logevent("ev_round_start", 2, "1=Round_Start")
	register_logevent("ev_round_end", 2, "1=Round_End")
	RegisterHam(Ham_TraceAttack, "player", "fw_trace", 0)
	RegisterHam(Ham_TakeDamage, "player", "fw_damage", 0)
	get_localinfo("amxx_logs", g_log, charsmax(g_log))
	format(g_log, charsmax(g_log), "zpc.log")
	set_task(1.0, "tick", 7001, _, _, "b")
	set_task(0.2, "near_tick", 7002, _, _, "b")
}

person()
{
	for (new i = 1; i <= get_maxplayers(); i++)
		if (is_user_connected(i) && !is_user_bot(i) && !is_user_hltv(i))
			return i
	return 0
}

read_spots()
{
	new s[1024], part[64], rest[1024]
	get_pcvar_string(g_spotsCv, s, charsmax(s))
	g_spots = 0
	while (s[0] && g_spots < MAXSPOTS)
	{
		strtok(s, part, charsmax(part), rest, charsmax(rest), ';')
		new a[16], b[16], c[16], d[8]
		parse(part, a, charsmax(a), b, charsmax(b), c, charsmax(c), d, charsmax(d))
		if (a[0])
		{
			g_spot[g_spots][0] = str_to_float(a)
			g_spot[g_spots][1] = str_to_float(b)
			g_spot[g_spots][2] = str_to_float(c)
			g_spotCrouch[g_spots] = str_to_num(d)
			g_spots++
		}
		copy(s, charsmax(s), rest)
	}
}

put(id, const Float:feet[3], crouch)
{
	new Float:o[3]
	o[0] = feet[0]; o[1] = feet[1]
	o[2] = feet[2] + (crouch ? 18.0 : 36.0) + 1.0
	if (crouch)
	{
		set_pev(id, pev_flags, pev(id, pev_flags) | FL_DUCKING)
		engfunc(EngFunc_SetSize, id, Float:{-16.0, -16.0, -18.0}, Float:{16.0, 16.0, 18.0})
		set_pev(id, pev_view_ofs, Float:{0.0, 0.0, 12.0})
	}
	else
	{
		set_pev(id, pev_flags, pev(id, pev_flags) & ~FL_DUCKING)
		engfunc(EngFunc_SetSize, id, Float:{-16.0, -16.0, -36.0}, Float:{16.0, 16.0, 36.0})
		set_pev(id, pev_view_ofs, Float:{0.0, 0.0, 17.0})
	}
	engfunc(EngFunc_SetOrigin, id, o)
	set_pev(id, pev_velocity, Float:{0.0, 0.0, 0.0})
	set_pev(id, pev_flags, pev(id, pev_flags) | FL_ONGROUND)
	set_pev(id, pev_takedamage, DAMAGE_NO)
}

public cmd_put()
{
	new a[16], b[16], c[16], d[8]
	read_argv(1, a, charsmax(a)); read_argv(2, b, charsmax(b)); read_argv(3, c, charsmax(c)); read_argv(4, d, charsmax(d))
	new id = person()
	if (!id || !is_user_alive(id))
	{
		server_print("zpc_put: no person alive")
		return PLUGIN_HANDLED
	}
	new Float:f[3]
	f[0] = str_to_float(a); f[1] = str_to_float(b); f[2] = str_to_float(c)
	put(id, f, str_to_num(d))
	server_print("zpc_put: done")
	return PLUGIN_HANDLED
}

public cmd_where()
{
	new id = person()
	if (!id)
		return PLUGIN_HANDLED
	new Float:o[3]
	pev(id, pev_origin, o)
	server_print("zpc_where: %.0f %.0f %.0f alive %d zombie %d", o[0], o[1], o[2], is_user_alive(id), zp_get_user_zombie(id))
	return PLUGIN_HANDLED
}

public ev_round_start()
{
	g_round++
	g_roundAt = get_gametime()
	g_turnAt = 0.0
	arrayset(g_reached, 0, sizeof g_reached)
	g_anyReach = 0
	remove_task(7005)
	read_spots()
	g_cur = -1
	if (!get_pcvar_num(g_on) || !g_spots)
		return
	g_cur = (g_round - 1) % g_spots
	set_task(0.3, "place", 7003)
}

public place()
{
	new id = person()
	if (g_cur < 0 || !id || !is_user_alive(id))
		return
	put(id, g_spot[g_cur], g_spotCrouch[g_cur])
	new map[32]
	get_mapname(map, charsmax(map))
	log_to_file(g_log, "ZPC round %d %s spot %d %.0f %.0f %.0f c%d", g_round, map, g_cur, g_spot[g_cur][0], g_spot[g_cur][1], g_spot[g_cur][2], g_spotCrouch[g_cur])
}

public ev_round_end()
{
	log_to_file(g_log, "ZPC end %.1f", g_roundAt > 0.0 ? get_gametime() - g_roundAt : 0.0)
}

// (the first zombie: if it's the person, a bot turns instead and the person is made human again)
#if defined ZP5
public zp_fw_gamemodes_start(gamemode)
#else
public zp_round_started(gamemode, id)
#endif
{
	g_turnAt = get_gametime()
	log_to_file(g_log, "ZPC turn %.1f mode %d", g_turnAt - g_roundAt, gamemode)
	set_task(0.1, "unturn_person", 7004)
}

public unturn_person()
{
	new id = person()
	if (id && is_user_alive(id) && get_pcvar_num(g_allZombie))
		set_task(0.4, "all_turn", 7006)
	if (!id || !is_user_alive(id) || !zp_get_user_zombie(id))
		return
	new bots[32], n
	for (new i = 1; i <= get_maxplayers(); i++)
		if (i != id && is_user_alive(i) && is_user_bot(i) && !zp_get_user_zombie(i))
			bots[n++] = i
	if (n)
		zp_infect_user(bots[random(n)], 0, 1, 0)
	zp_disinfect_user(id, 1)
	log_to_file(g_log, "ZPC swap (the person was the first zombie)")
	if (g_cur >= 0)
		set_task(0.3, "place", 7003)
}

// (every bot turns; one within 600 of the person is moved to a spawn 900+ off it first, so each chase starts from afar - the
// humans' holdouts can be at the person's spot)
public all_turn()
{
	new id = person()
	new Float:p[3], Float:o[3], spawns[64], ns
	pev(id, pev_origin, p)
	new ent = -1
	while ((ent = engfunc(EngFunc_FindEntityByString, ent, "classname", "info_player_deathmatch")) > 0 && ns < 64)
		spawns[ns++] = ent
	ent = -1
	while ((ent = engfunc(EngFunc_FindEntityByString, ent, "classname", "info_player_start")) > 0 && ns < 64)
		spawns[ns++] = ent
	new next = random(max(ns, 1)), moved
	for (new i = 1; i <= get_maxplayers(); i++)
	{
		if (i == id || !is_user_alive(i) || !is_user_bot(i))
			continue
		pev(i, pev_origin, o)
		if (get_distance_f(o, p) < 600.0)
		{
			for (new k = 0; k < ns; k++)
			{
				new sp = spawns[(next + k) % ns]
				new Float:so[3]
				pev(sp, pev_origin, so)
				if (get_distance_f(so, p) > 900.0)
				{
					so[2] += 1.0
					engfunc(EngFunc_SetOrigin, i, so)
					set_pev(i, pev_velocity, Float:{0.0, 0.0, 0.0})
					next = (next + k + 1) % ns
					moved++
					break
				}
			}
		}
		if (!zp_get_user_zombie(i))
			zp_infect_user(i, 0, 1, 0)
	}
	log_to_file(g_log, "ZPC allzombie (%d moved off)", moved)
}

#if defined ZP5
public zp_fw_core_infect_pre(id, infector)
#else
public zp_user_infect_attempt(id, infector, nemesis)
#endif
{
	if (id == person())
#if defined ZP5
		return PLUGIN_HANDLED
#else
		return ZP_PLUGIN_HANDLED
#endif
	return PLUGIN_CONTINUE
}

public fw_damage(victim, inflictor, attacker, Float:damage, bits)
{
	if (victim == person())
		return HAM_SUPERCEDE
	return HAM_IGNORED
}

public fw_trace(victim, attacker, Float:damage, Float:dir[3], tr, bits)
{
	if (victim != person() || attacker < 1 || attacker > 32 || !is_user_bot(attacker) || !zp_get_user_zombie(attacker))
		return HAM_IGNORED
	reached(attacker, "hit")
	return HAM_SUPERCEDE
}

// (a zombie got to it: "hit" - its knife connected, from wherever it stood (under a crate's edge too); "near" - up at the
// person's own level, within a knife's reach. Each logged once a zombie; the round ends a while after the first "near",
// or longer after the first "hit" with none up there)
reached(z, const how[])
{
	if (g_turnAt <= 0.0)
		return
	new bit = how[0] == 'h' ? 1 : 2
	if (g_reached[z] & bit)
		return
	g_reached[z] |= bit
	new id = person()
	new Float:a[3], Float:b[3]
	pev(id, pev_origin, a)
	pev(z, pev_origin, b)
	log_to_file(g_log, "ZPC reach %.1f %d %s %.0f %.0f", get_gametime() - g_turnAt, z, how, get_distance_f(a, b), b[2] - a[2])
	new Float:after = get_pcvar_float(g_endAfter)
	if (after <= 0.0)
		return
	if (bit == 2 && !(g_anyReach & 2))
	{
		remove_task(7005)
		set_task(after, "end_round", 7005)
	}
	else if (!g_anyReach)
		set_task(after + 20.0, "end_round", 7005)
	g_anyReach |= bit
}

public end_round()
{
	server_cmd("endround")
}

// (up at its level, in a knife's reach: within 64 of the person, within 24 of its height - a crouched one is 18 off - nothing
// in between)
public near_tick()
{
	new id = person()
	if (!id || !is_user_alive(id) || g_turnAt <= 0.0)
		return
	new Float:a[3], Float:b[3]
	pev(id, pev_origin, a)
	for (new z = 1; z <= get_maxplayers(); z++)
	{
		if (z == id || (g_reached[z] & 2) || !is_user_alive(z) || !is_user_bot(z) || !zp_get_user_zombie(z))
			continue
		pev(z, pev_origin, b)
		if (get_distance_f(a, b) < 64.0 && floatabs(b[2] - a[2]) < 24.0 && clear(z, id))
			reached(z, "near")
	}
}

clear(from, to)
{
	new Float:a[3], Float:b[3], Float:v[3]
	pev(from, pev_origin, a); pev(from, pev_view_ofs, v)
	a[0] += v[0]; a[1] += v[1]; a[2] += v[2]
	pev(to, pev_origin, b)
	new tr = create_tr2()
	engfunc(EngFunc_TraceLine, a, b, IGNORE_MONSTERS, from, tr)
	new Float:f
	get_tr2(tr, TR_flFraction, f)
	free_tr2(tr)
	return f >= 0.99
}

Float:trace_down(const Float:from[3], Float:len)
{
	new Float:to[3]
	to[0] = from[0]; to[1] = from[1]; to[2] = from[2] - len
	new tr = create_tr2()
	engfunc(EngFunc_TraceLine, from, to, IGNORE_MONSTERS, 0, tr)
	new Float:f
	get_tr2(tr, TR_flFraction, f)
	free_tr2(tr)
	return f * len
}

public tick()
{
	if (g_turnAt <= 0.0)
		return
	new Float:t = get_gametime() - g_turnAt
	new id = person()
	new Float:p[3], Float:o[3]
	if (id && is_user_alive(id))
	{
		pev(id, pev_origin, p)
		// (kept where it was put: nothing moves it but a push from a body)
		if (g_cur >= 0)
		{
			new Float:want[3]
			want[0] = g_spot[g_cur][0]; want[1] = g_spot[g_cur][1]; want[2] = g_spot[g_cur][2] + (g_spotCrouch[g_cur] ? 19.0 : 37.0)
			if (get_distance_f(p, want) > 24.0)
				put(id, g_spot[g_cur], g_spotCrouch[g_cur])
		}
		set_pev(id, pev_takedamage, DAMAGE_NO)
	}
	for (new i = 1; i <= get_maxplayers(); i++)
	{
		if (i == id || !is_user_alive(i) || !is_user_bot(i))
			continue
		pev(i, pev_origin, o)
		if (zp_get_user_zombie(i))
		{
			if (id && is_user_alive(id))
				log_to_file(g_log, "ZPC z %.0f %d %.0f %.0f %.0f %d %.0f %.0f %.0f", t, i, get_distance_f(o, p),
					floatsqroot((o[0] - p[0]) * (o[0] - p[0]) + (o[1] - p[1]) * (o[1] - p[1])), o[2] - p[2], clear(i, id), o[0], o[1], o[2])
		}
		else
		{
			// (a ceiling close over its head: inside a building or under something)
			new Float:up[3], Float:hd[3]
			hd[0] = o[0]; hd[1] = o[1]; hd[2] = o[2] + 20.0
			up[0] = o[0]; up[1] = o[1]; up[2] = o[2] + 180.0
			new tr = create_tr2()
			engfunc(EngFunc_TraceLine, hd, up, IGNORE_MONSTERS, i, tr)
			new Float:f
			get_tr2(tr, TR_flFraction, f)
			new hit = get_tr2(tr, TR_pHit)
			free_tr2(tr)
			new roof = f < 1.0 && (hit <= 0 || hit > 32)
			// (how far the ground falls away a step out: on a crate or a ledge, a long way somewhere round it)
			new Float:drop = 0.0
			for (new k = 0; k < 8; k++)
			{
				new Float:ang = k * 45.0 * 3.14159 / 180.0, Float:q[3]
				q[0] = o[0] + 56.0 * floatcos(ang); q[1] = o[1] + 56.0 * floatsin(ang); q[2] = o[2]
				if (engfunc(EngFunc_PointContents, q) == CONTENTS_SOLID)
					continue
				new Float:d = trace_down(q, 400.0) - 36.0
				if (d > drop)
					drop = d
			}
			log_to_file(g_log, "ZPC h %.0f %d %.0f %.0f %.0f %d %.0f", t, i, o[0], o[1], o[2], roof, drop)
		}
	}
}
