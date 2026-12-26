/*
	bbt - bench-only Base Builder test helper (bb201). Never shipped.

	bbt_bunker <variant> <cx> <cy> <floorz>: a person's bunker of cloned map blocks round (cx, cy):
	  a 4x4 ring of 64-cubes two high (128), a roof of slabs at 128-152, the way in on the +y side's
	  cell right of the middle. Variants:
	    door   - the cell open floor to roof (control: walk in)
	    tunnel - the cell's lower cube gone (0-64 open: crouch) and a two-cell corridor out of it, lidded at 64
	    sill   - a 32 sill in the cell (two 32-cubes), open above it to the roof (jump in)
	    sillc  - a 32 sill and a 32 lid at 96-128 (jump, then crouch: 32-96 open)
	    tower  - no ring: the person on a 3-cube stair (32, 64, 96 steps) platform
	    gap    - no ring: the person on a 128 column of two 64-cubes; the stair goes up a second column 96 away (+x),
	             so the only way onto the person's is a jump across the gap (allmodes201)
	bbt_clear: removes them.  bbt_put: the person (first non-bot) to the bunker's middle, god, CT.
	Logs to bbt.log: zombie positions near the bunker every 0.5 s, and each zombie that gets inside.
*/
#include <amxmodx>
#include <fakemeta>
#include <hamsandwich>
#include <cstrike>

#define MAXB 128
new g_Ent[MAXB], g_N, Float:g_Org[MAXB][3]
new Float:g_C[3], bool:g_Have, g_Var[16]
new Float:g_In[33], g_InCount, g_Ins[33]
new Float:g_Start
new g_pAllZ

public plugin_init()
{
	register_plugin("bbt", "1", "bench")
	register_srvcmd("bbt_bunker", "cmd_bunker")
	register_srvcmd("bbt_clear", "cmd_clear")
	register_srvcmd("bbt_put", "cmd_put")
	register_srvcmd("bbt_stat", "cmd_stat")
	register_srvcmd("bbt_probe", "cmd_probe")
	register_srvcmd("bbt_next", "cmd_next")
	register_srvcmd("bbt_hull", "cmd_hull")
	register_srvcmd("bbt_sweep", "cmd_sweep")
	register_logevent("ev_round_start", 2, "1=Round_Start")
	g_pAllZ = register_cvar("bbt_allz", "0")
	set_task(0.5, "tick", 7001, _, _, "b")
}

person()
{
	for (new i = 1; i <= MaxClients; i++)
		if (is_user_connected(i) && !is_user_bot(i) && !is_user_hltv(i))
			return i
	return 0
}

// a clone of a map block model with its box centred at c
block(const model[], Float:cx, Float:cy, Float:cz)
{
	if (g_N >= MAXB)
		return 0
	new ent = engfunc(EngFunc_CreateNamedEntity, engfunc(EngFunc_AllocString, "func_wall"))
	if (!ent)
		return 0
	set_pev(ent, pev_model, model)
	dllfunc(DLLFunc_Spawn, ent)
	new Float:mn[3], Float:mx[3], Float:o[3]
	pev(ent, pev_mins, mn)
	pev(ent, pev_maxs, mx)
	o[0] = cx - (mn[0] + mx[0]) * 0.5
	o[1] = cy - (mn[1] + mx[1]) * 0.5
	o[2] = cz - (mn[2] + mx[2]) * 0.5
	engfunc(EngFunc_SetOrigin, ent, o)
	g_Org[g_N] = o
	new who = person()
	set_pev(ent, pev_iuser1, who ? who : 1)
	g_Ent[g_N++] = ent
	return ent
}

public cmd_clear()
{
	for (new i = 0; i < g_N; i++)
		if (pev_valid(g_Ent[i]))
			engfunc(EngFunc_RemoveEntity, g_Ent[i])
	g_N = 0
	g_Have = false
	return PLUGIN_HANDLED
}

new const CUBE64[] = "*89"
new const CUBE32[] = "*1"
new const SLAB[] = "*125"

public cmd_bunker()
{
	cmd_clear()
	read_argv(1, g_Var, charsmax(g_Var))
	new s[16]
	read_argv(2, s, charsmax(s)); g_C[0] = str_to_float(s)
	read_argv(3, s, charsmax(s)); g_C[1] = str_to_float(s)
	read_argv(4, s, charsmax(s)); g_C[2] = str_to_float(s)
	new Float:x0 = g_C[0] - 128.0, Float:y0 = g_C[1] - 128.0, Float:z = g_C[2]
	if (equal(g_Var, "gap"))
	{
		// the person's column, and 96 off it (+x, 160 between middles) the zombies' column with the stair up it
		new Float:fx = g_C[0] + 160.0
		block(CUBE64, g_C[0], g_C[1], z + 32.0)
		block(CUBE64, g_C[0], g_C[1], z + 96.0)
		block(CUBE64, fx, g_C[1], z + 32.0)
		block(CUBE64, fx, g_C[1], z + 96.0)
		block(CUBE32, fx + 48.0, g_C[1] - 16.0, z + 80.0)
		block(CUBE32, fx + 48.0, g_C[1] - 16.0, z + 48.0)
		block(CUBE32, fx + 48.0, g_C[1] - 16.0, z + 16.0)
		block(CUBE32, fx + 48.0, g_C[1] - 48.0, z + 48.0)
		block(CUBE32, fx + 48.0, g_C[1] - 48.0, z + 16.0)
		block(CUBE32, fx + 48.0, g_C[1] - 80.0, z + 16.0)
		g_Have = true
		g_InCount = 0
		arrayset(g_Ins, 0, sizeof g_Ins)
		g_Start = get_gametime()
		log_to_file("bbt.log", "bunker gap at %.0f %.0f %.0f: %d blocks", g_C[0], g_C[1], z, g_N)
		return PLUGIN_HANDLED
	}
	if (equal(g_Var, "tower"))
	{
		// a 64x64 platform two cubes high (128 top) reached by 32-cube stairs (32, 64, 96)
		block(CUBE64, g_C[0], g_C[1], z + 32.0)
		block(CUBE64, g_C[0], g_C[1], z + 96.0)
		block(CUBE32, g_C[0] + 48.0, g_C[1] - 16.0, z + 80.0)
		block(CUBE32, g_C[0] + 48.0, g_C[1] - 16.0, z + 48.0)
		block(CUBE32, g_C[0] + 48.0, g_C[1] - 16.0, z + 16.0)
		block(CUBE32, g_C[0] + 48.0, g_C[1] - 48.0, z + 48.0)
		block(CUBE32, g_C[0] + 48.0, g_C[1] - 48.0, z + 16.0)
		block(CUBE32, g_C[0] + 48.0, g_C[1] - 80.0, z + 16.0)
		g_Have = true
		g_InCount = 0
		arrayset(g_Ins, 0, sizeof g_Ins)
		g_Start = get_gametime()
		log_to_file("bbt.log", "bunker tower at %.0f %.0f %.0f: %d blocks", g_C[0], g_C[1], z, g_N)
		return PLUGIN_HANDLED
	}
	new bool:tall = equal(g_Var, "stair2") != 0
	if (equal(g_Var, "turn"))
	{
		// a crouch tunnel with a turn: out of the ring +y one cell, then +x two cells, its mouth facing +x
		static const WC[][2] = { {1,4}, {1,5}, {2,5}, {3,5}, {4,5}, {4,3} }
		for (new i = 0; i < sizeof WC; i++)
		{
			block(CUBE64, x0 + WC[i][0] * 64.0 + 32.0, y0 + WC[i][1] * 64.0 + 32.0, z + 32.0)
			block(CUBE64, x0 + WC[i][0] * 64.0 + 32.0, y0 + WC[i][1] * 64.0 + 32.0, z + 96.0)
		}
		static const LC[][2] = { {2,4}, {3,4}, {4,4} }
		for (new i = 0; i < sizeof LC; i++)
			block(CUBE64, x0 + LC[i][0] * 64.0 + 32.0, y0 + LC[i][1] * 64.0 + 32.0, z + 96.0)
	}
	if (tall)
	{
		// two 32 steps up to a 64 sill: ground, 32 (outside, row 4), 64 (the cell), a drop of 64 inside
		new Float:px = x0 + 2 * 64.0 + 32.0, Float:py = y0 + 4 * 64.0 + 32.0
		block(CUBE32, px - 16.0, py - 16.0, z + 16.0)
		block(CUBE32, px + 16.0, py - 16.0, z + 16.0)
		block(CUBE32, px - 16.0, py + 16.0, z + 16.0)
		block(CUBE32, px + 16.0, py + 16.0, z + 16.0)
	}
	// the way in: column 2, row 3 (x0+128..192, y0+192..256)
	for (new cx = 0; cx < 4; cx++)
		for (new cy = 0; cy < 4; cy++)
		{
			if (cx > 0 && cx < 3 && cy > 0 && cy < 3)
				continue
			new Float:px = x0 + cx * 64.0 + 32.0, Float:py = y0 + cy * 64.0 + 32.0
			if (cx == 2 && cy == 3)
			{
				if (equal(g_Var, "door"))
					continue
				if (tall)
				{
					block(CUBE64, px, py, z + 32.0)
					continue
				}
				if (equal(g_Var, "tunnel") || equal(g_Var, "turn"))
				{
					block(CUBE64, px, py, z + 96.0)
					continue
				}
				// sill: two 32-cubes side by side, 32 deep at the cell's outer half... and inner half
				block(CUBE32, px - 16.0, py - 16.0, z + 16.0)
				block(CUBE32, px + 16.0, py - 16.0, z + 16.0)
				block(CUBE32, px - 16.0, py + 16.0, z + 16.0)
				block(CUBE32, px + 16.0, py + 16.0, z + 16.0)
				if (equal(g_Var, "sillc"))
				{
					block(CUBE32, px - 16.0, py - 16.0, z + 112.0)
					block(CUBE32, px + 16.0, py - 16.0, z + 112.0)
					block(CUBE32, px - 16.0, py + 16.0, z + 112.0)
					block(CUBE32, px + 16.0, py + 16.0, z + 112.0)
				}
				continue
			}
			block(CUBE64, px, py, z + 32.0)
			block(CUBE64, px, py, z + 96.0)
			if (tall)
				block(CUBE64, px, py, z + 160.0)
		}
	if (equal(g_Var, "tunnel"))
	{
		// a corridor two cells out (+y), its sides two high, lidded at 64-128
		for (new r = 4; r < 6; r++)
		{
			new Float:py = y0 + r * 64.0 + 32.0
			block(CUBE64, x0 + 1 * 64.0 + 32.0, py, z + 32.0)
			block(CUBE64, x0 + 1 * 64.0 + 32.0, py, z + 96.0)
			block(CUBE64, x0 + 3 * 64.0 + 32.0, py, z + 32.0)
			block(CUBE64, x0 + 3 * 64.0 + 32.0, py, z + 96.0)
			block(CUBE64, x0 + 2 * 64.0 + 32.0, py, z + 96.0)
		}
	}
	// the roof: two slabs (400 x 168) over the ring
	block(SLAB, g_C[0], g_C[1] - 84.0, z + (tall ? 204.0 : 140.0))
	block(SLAB, g_C[0], g_C[1] + 84.0, z + (tall ? 204.0 : 140.0))
	g_Have = true
	g_InCount = 0
	arrayset(g_Ins, 0, sizeof g_Ins)
	g_Start = get_gametime()
	log_to_file("bbt.log", "bunker %s at %.0f %.0f %.0f: %d blocks", g_Var, g_C[0], g_C[1], z, g_N)
	return PLUGIN_HANDLED
}

// the person up on a column (tower, gap): put on its top, and "in" is up there
bool:raised()
{
	return equal(g_Var, "tower") || equal(g_Var, "gap")
}

public cmd_put()
{
	new who = person()
	if (!who || !g_Have)
		return PLUGIN_HANDLED
	if (cs_get_user_team(who) != CS_TEAM_CT)
		cs_set_user_team(who, CS_TEAM_CT)
	if (!is_user_alive(who))
		ExecuteHamB(Ham_CS_RoundRespawn, who)
	new Float:o[3]
	o = g_C
	if (raised())
		o[2] += 128.0
	o[2] += 37.0
	set_pev(who, pev_origin, o)
	set_pev(who, pev_velocity, Float:{ 0.0, 0.0, 0.0 })
	set_pev(who, pev_takedamage, DAMAGE_NO)
	set_pev(who, pev_flags, pev(who, pev_flags) | FL_ONGROUND)
	return PLUGIN_HANDLED
}

public cmd_stat()
{
	server_print("[bbt] %s: %d zombies got in since %.0f", g_Var, g_InCount, g_Start)
	log_to_file("bbt.log", "stat %s: %d got in", g_Var, g_InCount)
	return PLUGIN_HANDLED
}

public tick()
{
	if (!g_Have)
		return
	new who = person()
	// (Base Builder puts every func_wall back at a round's start: ours go back where they were, the person's)
	for (new i = 0; i < g_N; i++)
	{
		if (!pev_valid(g_Ent[i]))
			continue
		new Float:o[3]
		pev(g_Ent[i], pev_origin, o)
		if (floatabs(o[0] - g_Org[i][0]) + floatabs(o[1] - g_Org[i][1]) + floatabs(o[2] - g_Org[i][2]) > 0.5)
			engfunc(EngFunc_SetOrigin, g_Ent[i], g_Org[i])
		if (who && pev(g_Ent[i], pev_iuser1) != who)
			set_pev(g_Ent[i], pev_iuser1, who)
		set_pev(g_Ent[i], pev_rendermode, kRenderNormal)
		set_pev(g_Ent[i], pev_renderamt, 255.0)
	}
	// (keep the person in, alive, a builder)
	if (who && is_user_alive(who))
	{
		new Float:p[3]
		pev(who, pev_origin, p)
		set_pev(who, pev_takedamage, DAMAGE_NO)
		// (the stand-in sends no moves, so the game never puts it on the ground: a person standing is)
		set_pev(who, pev_flags, pev(who, pev_flags) | FL_ONGROUND)
		new Float:want = g_C[2] + (raised() ? 128.0 : 0.0) + 37.0
		if (floatabs(p[0] - g_C[0]) > 40.0 || floatabs(p[1] - g_C[1]) > 40.0 || floatabs(p[2] - want) > 40.0 || cs_get_user_team(who) != CS_TEAM_CT)
			cmd_put()
	}
	else if (who && is_user_connected(who))
		cmd_put()
	static n
	n++
	new Float:now = get_gametime()
	for (new id = 1; id <= MaxClients; id++)
	{
		if (!is_user_alive(id) || !is_user_bot(id) || get_user_team(id) != 1)
			continue
		new Float:o[3]
		pev(id, pev_origin, o)
		new Float:dx = o[0] - g_C[0], Float:dy = o[1] - g_C[1]
		new Float:d = floatsqroot(dx * dx + dy * dy)
		new bool:inside = raised() ? (floatabs(dx) < 40.0 && floatabs(dy) < 40.0 && o[2] > g_C[2] + 100.0)
			: (floatabs(dx) < 64.0 && floatabs(dy) < 64.0 && o[2] < g_C[2] + 80.0)
		if (inside && now - g_In[id] > 10.0)
		{
			g_InCount++
			g_Ins[id]++
			log_to_file("bbt.log", "IN %d (%n) at %.0f %.0f %.0f t%.1f total %d", id, id, o[0], o[1], o[2], now - g_Start, g_InCount)
		}
		if (inside)
			g_In[id] = now
		if (d < 420.0)
			log_to_file("bbt.log", "Z %d %.0f %.0f %.0f d%.0f fl%d btn%d v%.0f", id, o[0], o[1], o[2], d, pev(id, pev_flags) & (FL_ONGROUND | FL_DUCKING), pev(id, pev_button), vlen(id))
	}
}

Float:vlen(id)
{
	new Float:v[3]
	pev(id, pev_velocity, v)
	return floatsqroot(v[0] * v[0] + v[1] * v[1])
}

public cmd_probe()
{
	for (new i = 0; i < g_N; i++)
	{
		new e = g_Ent[i], Float:a[3], Float:b[3], Float:o[3], m[16]
		pev(e, pev_absmin, a)
		pev(e, pev_absmax, b)
		pev(e, pev_origin, o)
		pev(e, pev_model, m, charsmax(m))
		log_to_file("bbt.log", "ent %d %s solid %d mt %d o %.0f %.0f %.0f abs %.0f %.0f %.0f - %.0f %.0f %.0f", e, m, pev(e, pev_solid), pev(e, pev_movetype), o[0], o[1], o[2], a[0], a[1], a[2], b[0], b[1], b[2])
	}
	new Float:s[3], Float:t[3], Float:f
	s[0] = g_C[0]; s[1] = g_C[1]; s[2] = g_C[2] + 300.0
	t = s; t[2] -= 600.0
	engfunc(EngFunc_TraceLine, s, t, IGNORE_MONSTERS, 0, 0)
	get_tr2(0, TR_flFraction, f)
	log_to_file("bbt.log", "down at middle from %.0f: hit z %.0f ent %d", s[2], s[2] - 600.0 * f, get_tr2(0, TR_pHit))
	return PLUGIN_HANDLED
}

new g_Next[64]
public cmd_next()
{
	read_args(g_Next, charsmax(g_Next))
	server_print("[bbt] next round: %s", g_Next)
	return PLUGIN_HANDLED
}

public ev_round_start()
{
	log_to_file("bbt.log", "round start")
	if (g_Next[0])
		set_task(1.0, "task_next")
	if (get_pcvar_num(g_pAllZ))
		set_task(0.6, "task_allz")
}

public task_next()
{
	server_cmd("bbt_bunker %s;bbt_put", g_Next)
	g_Next[0] = 0
}

public task_allz()
{
	for (new id = 1; id <= MaxClients; id++)
	{
		if (!is_user_connected(id) || !is_user_bot(id) || cs_get_user_team(id) == CS_TEAM_T)
			continue
		cs_set_user_team(id, CS_TEAM_T)
		ExecuteHamB(Ham_CS_RoundRespawn, id)
	}
}

public cmd_hull()
{
	new a[16], Float:p[3]
	for (new i = 0; i < 3; i++)
	{
		read_argv(i + 1, a, charsmax(a))
		p[i] = str_to_float(a)
	}
	read_argv(4, a, charsmax(a))
	new hull = str_to_num(a) ? HULL_HEAD : HULL_HUMAN
	engfunc(EngFunc_TraceHull, p, p, IGNORE_MONSTERS, hull, 0, 0)
	log_to_file("bbt.log", "hull %.0f %.0f %.0f %s: startsolid %d allsolid %d hit %d", p[0], p[1], p[2], hull == HULL_HEAD ? "duck" : "stand", get_tr2(0, TR_StartSolid), get_tr2(0, TR_AllSolid), get_tr2(0, TR_pHit))
	return PLUGIN_HANDLED
}

public cmd_sweep()
{
	new a[16], Float:p[3], Float:q[3]
	for (new i = 0; i < 3; i++)
	{
		read_argv(i + 1, a, charsmax(a)); p[i] = str_to_float(a)
		read_argv(i + 4, a, charsmax(a)); q[i] = str_to_float(a)
	}
	read_argv(7, a, charsmax(a))
	new hull = str_to_num(a) ? HULL_HEAD : HULL_HUMAN
	engfunc(EngFunc_TraceHull, p, q, IGNORE_MONSTERS, hull, 0, 0)
	new Float:e[3], Float:f
	get_tr2(0, TR_vecEndPos, e)
	get_tr2(0, TR_flFraction, f)
	log_to_file("bbt.log", "sweep %.0f %.0f %.0f -> %.0f %.0f %.0f %s: frac %.3f end %.1f %.1f %.1f hit %d", p[0], p[1], p[2], q[0], q[1], q[2], hull == HULL_HEAD ? "duck" : "stand", f, e[0], e[1], e[2], get_tr2(0, TR_pHit))
	return PLUGIN_HANDLED
}
