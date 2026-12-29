/*
	gm_zchase - zombie bots chase the way Hide and Seek: Chase's seekers do (Zombie Plague 4.3 and 5.0, Zombie Escape)

	The brain plays the zombies (gm_zpbots tells it who is one; cs_bot_ls_zombie.cpp: packs, leaps, the run). This
	takes a zombie bot off its brain for a moment where a player would do better than a walk, through gm_botnav's
	routes, and gives it back:
	  - a jump (gm_zchase_jumps): the way to the human it's after is a lot shorter over a jump link the zombie knows -
	    a gap, a long or a count jump the map's walk doesn't have (maps/<map>.jmp: the nav pack's, or found in the game
	    with botnav_jump_find 1). Which links a zombie knows is gm_botnav's rule by its skill (botnav_jumps 1): the good
	    ones every link and the hard kinds, the weaker only those they've seen a human take, and none over a fall that
	    kills. Routed to the landing, then its brain's again;
	  - a cut-off (gm_zchase_cut): three or more after one running human, the nearest stays on his heels and one more -
	    two when the second-nearest is skill 3 - runs to where he's going (his way a second and a half on), and
	    is its brain's again once it sees him close or gets there. Only zombies within 1500 of him answer: a horde doesn't
	    all funnel to one spot. Zombie Escape leaves it off: its zombies come along the escape route behind the humans;
	  - the climb cap (gm_zchase_climb): no more than that many zombies on one ladder going up after a human; the next at
	    its foot goes another way when there is one (gm_botnav's route with no ladders), or waits by the foot a moment -
	    a line of them up one ladder is a line shot off it.
	gm_botnav does the moving (and its care for the mode: botnav_care, botnav_jumps in the mode's config).

	  - a boost (gm_zchase_stack): a human camping up on a crate or a ledge no route reaches, 64-125 above the floor
	    beside it - too high for one zombie's jump, not for two: one crouches against it, another jumps onto its head,
	    the first stands up, and the one on top jumps up onto the human's spot, as zombie players do. Only keys -
	    crouch, jump, forward - and the game's own movement; both back to their brains after it, or after 20 s.
	gm_botnav does the moving (and its care for the mode: botnav_care, botnav_jumps in the mode's config).

	Cvars: gm_zchase 1, gm_zchase_jumps 1, gm_zchase_jumpers 2 (zombies on their way over jumps after one human at once),
	gm_zchase_cut 1, gm_zchase_climb 2 (0 no cap), gm_zchase_stack 1, gm_zchase_debug 0 (each one sent, and a count a
	round)
*/

#include <amxmodx>
#include <fakemeta>

#define PLUGIN  "GM Zombie Chase"
#define VERSION "1.0"
#define AUTHOR  "Loner-Strike"

native zp_get_user_zombie(id)
native zp_core_is_zombie(id)
native people_get(id, const key[])

native botnav_has_mesh()
native botnav_path_to(id, const Float:target[3], flags = 0)
native botnav_stop(id)
native botnav_status(id)
native botnav_set_fight(id, Float:radius)
native botnav_area_at(const Float:pos[3])
native Float:botnav_jump_plan(id, const Float:goal[3], Float:land[3], Float:takeoff[3])
native botnav_ladder_at(const Float:pos[3])
native botnav_ladder_info(ent, Float:foot[3], Float:top[3])
native botnav_hold(id, duck = 1)
native botnav_on_mesh(const Float:pos[3])

#define BN_IDLE    0
#define BN_PENDING 1
#define BN_MOVING  2
#define BN_ARRIVED 3
#define BN_FAILED  4
#define BN_SAFE    16

enum { ZP_NONE, ZP_43, ZP_50 }
enum { M_BRAIN, M_JUMP, M_CUT, M_AROUND, M_WAIT, M_BASE, M_CLIMB, M_HUNT }
new const MODE_NAMES[][] = { "brain", "jump", "cut-off", "round the ladder", "waits at the ladder", "boost base", "boost climber", "after them (stood still)" }

#define THINK 0.2
#define EVALS 3                 // zombies looked at a think for a jump (a route search or two each)
#define JUMP_GAIN 250.0         // a jump's walk saved, at least, to be worth it...
#define JUMP_SHARE 0.25         // ...and this share of the walk without it
#define TAKEOFF_NEAR 700.0      // and its takeoff this near
#define CUT_NEAR 1500.0         // zombies that answer a cut-off: this near the runner
#define CUT_RUN 150.0           // a runner: at least this fast

new g_zp, g_pOn, g_pJumps, g_pCut, g_pClimb, g_pDebug, g_pJumpers
new g_Mode[33], Float:g_Until[33], Float:g_Next[33], g_Target[33], g_Lad[33]
new Float:g_CutNext[33]
new g_Stat[8]
new Float:g_StillAt[33], Float:g_StillPos[33][3]
// (a boost: the human up there, the floor spot under his ledge's edge where the base crouches, which way the edge is,
// the pair, the step, when it began; per human, not again before)
new g_StHuman, Float:g_StSpot[3], Float:g_StDir[2], Float:g_StTop, g_StBase, g_StClimb, g_StStep, Float:g_StAt, Float:g_StStepAt
new Float:g_StNext[33], g_pStack, g_StDone, g_StTried
new Float:g_HighSince[33], Float:g_HighPos[33][3]

public plugin_natives()
{
	set_native_filter("native_filter")
}

public native_filter(const name[], index, trap)
{
	return trap ? PLUGIN_CONTINUE : PLUGIN_HANDLED
}

public plugin_init()
{
	register_plugin(PLUGIN, VERSION, AUTHOR)
	g_pOn = register_cvar("gm_zchase", "1")
	g_pJumps = register_cvar("gm_zchase_jumps", "1")
	g_pCut = register_cvar("gm_zchase_cut", "1")
	g_pClimb = register_cvar("gm_zchase_climb", "2")
	g_pDebug = register_cvar("gm_zchase_debug", "0")
	g_pJumpers = register_cvar("gm_zchase_jumpers", "2")
	g_pStack = register_cvar("gm_zchase_stack", "1")
	register_forward(FM_CmdStart, "fw_cmdstart", 1)
	register_event("HLTV", "ev_new_round", "a", "1=0", "2=0")
}

public plugin_cfg()
{
	if (LibraryExists("zp50_core", LibType_Library))
		g_zp = ZP_50
	else if (get_cvar_pointer("zp_delay"))
		g_zp = ZP_43
	if (g_zp == ZP_NONE || !LibraryExists("gm_botnav", LibType_Library))
	{
		log_amx("no Zombie Plague or no gm_botnav: nothing to do")
		return
	}
	set_task(THINK, "task_think", 0, _, _, "b")
}

public ev_new_round()
{
	if (get_pcvar_num(g_pDebug) && (g_Stat[M_JUMP] || g_Stat[M_CUT] || g_Stat[M_AROUND] || g_Stat[M_WAIT] || g_StTried || g_Stat[M_HUNT]))
		log_amx("[zchase] round: %d jumps, %d cut-offs, %d round a ladder, %d waits at one, %d boosts tried, %d up, %d after standing still", g_Stat[M_JUMP], g_Stat[M_CUT], g_Stat[M_AROUND], g_Stat[M_WAIT], g_StTried, g_StDone, g_Stat[M_HUNT])
	arrayset(g_Stat, 0, sizeof g_Stat)
	g_StTried = g_StDone = 0
	stack_end("new round")
	arrayset(g_StNext, 0, sizeof g_StNext)
	arrayset(g_HighSince, 0, sizeof g_HighSince)
	for (new id = 1; id <= 32; id++)
	{
		g_Mode[id] = M_BRAIN
		g_Next[id] = 0.0
		g_CutNext[id] = 0.0
		g_StillAt[id] = 0.0
	}
}

public client_disconnected(id)
{
	g_Mode[id] = M_BRAIN
}

bool:is_zombie(id)
{
	return (g_zp == ZP_50 ? zp_core_is_zombie(id) : zp_get_user_zombie(id)) != 0
}

skill_of(id)
{
	if (!LibraryExists("gm_people", LibType_Library))
		return 2
	new s = people_get(id, "skill")
	return s < 0 ? 2 : clamp(s, 0, 3)
}

bool:sees(id, const Float:at[3])
{
	new Float:eye[3], Float:o[3], Float:to[3], Float:frac
	pev(id, pev_origin, o)
	pev(id, pev_view_ofs, eye)
	eye[0] += o[0]; eye[1] += o[1]; eye[2] += o[2]
	to = at
	to[2] += 17.0
	engfunc(EngFunc_TraceLine, eye, to, IGNORE_MONSTERS, id, 0)
	get_tr2(0, TR_flFraction, frac)
	return frac >= 1.0
}

// The nearest living human (0 none), and how far
nearest_human(id, &Float:dist)
{
	new Float:me[3], Float:p[3], best
	pev(id, pev_origin, me)
	dist = 999999.0
	for (new h = 1; h <= MaxClients; h++)
	{
		if (h == id || !is_user_alive(h) || is_zombie(h))
			continue
		pev(h, pev_origin, p)
		new Float:d = get_distance_f(me, p)
		if (d < dist)
		{
			dist = d
			best = h
		}
	}
	return best
}

// Back to its brain
release(id, const why[])
{
	if (g_Mode[id] == M_BRAIN)
		return
	if (get_pcvar_num(g_pDebug))
		log_amx("[zchase] %d back to its brain (%s: %s)", id, MODE_NAMES[g_Mode[id]], why)
	if (g_Mode[id] == M_WAIT)
		server_cmd("ls_mode goal_clear %d go_hold", id)
	else
		botnav_stop(id)
	botnav_set_fight(id, 0.0)
	// (after a jump: its brain's chase a while before another - a horde sent over every gap was every zombie at once on
	// the humans' ledge, where people come at a holdout one or two at a time)
	g_Next[id] = get_gametime() + (g_Mode[id] == M_JUMP || g_Mode[id] == M_CUT ? random_float(6.0, 9.0) : 1.0)
	g_Mode[id] = M_BRAIN
}

send(id, mode, const Float:to[3], flags, Float:secs, Float:fight)
{
	g_Mode[id] = mode
	g_Until[id] = get_gametime() + secs
	g_Stat[mode]++
	botnav_set_fight(id, fight)
	// (a zombie sent after someone: gm_botnav BN_CHASE, 64 - jump links that save less are worth it on a chase)
	botnav_path_to(id, to, flags | 64)
}

public task_think()
{
	if (!get_pcvar_num(g_pOn) || !botnav_has_mesh())
		return
	new Float:now = get_gametime()
	static rr
	new evals
	rr = (rr + 1) % 32
	for (new k = 0; k < 32; k++)
	{
		new id = (rr + k) % 32 + 1
		if (!is_user_connected(id))
			continue
		if (!is_user_alive(id) || !is_user_bot(id) || !is_zombie(id))
		{
			if (g_Mode[id] != M_BRAIN)
				release(id, "not a zombie bot alive")
			continue
		}
		if (g_Mode[id] == M_BASE || g_Mode[id] == M_CLIMB)
			continue
		if (g_Mode[id] != M_BRAIN)
		{
			watch(id, now)
			continue
		}
		if (stood_still(id, now))
			continue
		if (now < g_Next[id] || evals >= EVALS)
			continue
		g_Next[id] = now + random_float(1.5, 2.5)
		evals++
		if (climb_cap(id))
			continue
		jump_check(id)
	}
	if (get_pcvar_num(g_pCut))
		cut_offs(now)
	if (get_pcvar_num(g_pStack))
		stacks(now)
}

/* ---- a boost: two zombies, one on the other's head, up to a human camping where no route goes ---- */

// Where a human stands high with no way up for a zombie: on the ground, no area of the mesh on his level, and floor
// 64-125 below him just past an edge of what he's on (the spot under it the base crouches on, on the mesh). 0 none
bool:high_spot(h, Float:spot[3], Float:dir[2], &Float:top)
{
	new Float:p[3], Float:a[3], Float:b[3], Float:frac, Float:end[3]
	pev(h, pev_origin, p)
	if (!(pev(h, pev_flags) & FL_ONGROUND) || botnav_on_mesh(p))
		return false
	new Float:feet = p[2] - ((pev(h, pev_flags) & FL_DUCKING) ? 18.0 : 36.0)
	new Float:bestD = 999.0
	for (new k = 0; k < 8; k++)
	{
		new Float:dx = floatcos(float(k) * 45.0, degrees), Float:dy = floatsin(float(k) * 45.0, degrees)
		// (out from him until there's no floor at his level: the edge; the base stands 20 past it)
		new Float:edge = -1.0
		for (new Float:r = 16.0; r <= 96.0; r += 8.0)
		{
			a[0] = p[0] + dx * r; a[1] = p[1] + dy * r; a[2] = feet + 8.0
			b = a; b[2] = feet - 8.0
			engfunc(EngFunc_TraceLine, a, b, IGNORE_MONSTERS, h, 0)
			get_tr2(0, TR_flFraction, frac)
			if (frac >= 1.0)
			{
				edge = r
				break
			}
		}
		if (edge < 0.0)
			continue
		a[0] = p[0] + dx * (edge + 20.0); a[1] = p[1] + dy * (edge + 20.0); a[2] = feet + 8.0
		b = a; b[2] = feet - 160.0
		engfunc(EngFunc_TraceHull, a, b, IGNORE_MONSTERS, HULL_HUMAN, h, 0)
		get_tr2(0, TR_flFraction, frac)
		if (frac >= 1.0 || get_tr2(0, TR_StartSolid))
			continue
		get_tr2(0, TR_vecEndPos, end)
		new Float:d = feet - (end[2] - 36.0)
		if (d < 64.0 || d > 125.0 || !botnav_on_mesh(end))
			continue
		if (d < bestD)
		{
			bestD = d
			spot = end
			dir[0] = -dx; dir[1] = -dy
			top = feet
		}
	}
	return bestD < 999.0
}

stacks(Float:now)
{
	if (g_StHuman)
	{
		stack_run(now)
		return
	}
	for (new h = 1; h <= MaxClients; h++)
	{
		if (!is_user_alive(h) || is_zombie(h) || now < g_StNext[h])
			continue
		new Float:p[3]
		pev(h, pev_origin, p)
		// (camping: on the same spot 3 s)
		if (g_HighSince[h] <= 0.0 || get_distance_f(p, g_HighPos[h]) > 48.0)
		{
			g_HighSince[h] = now
			g_HighPos[h] = p
			continue
		}
		if (now - g_HighSince[h] < 3.0)
			continue
		g_StNext[h] = now + 2.0
		new Float:spot[3], Float:dir[2], Float:top
		if (!high_spot(h, spot, dir, top))
			continue
		// (two zombie bots on their brains near enough: the nearest the base, the next the climber)
		new z1, z2, Float:d1 = 900.0, Float:d2 = 900.0, Float:o[3]
		for (new z = 1; z <= MaxClients; z++)
		{
			if (!is_user_alive(z) || !is_user_bot(z) || !is_zombie(z) || g_Mode[z] != M_BRAIN || pev(z, pev_movetype) == MOVETYPE_FLY)
				continue
			pev(z, pev_origin, o)
			new Float:d = get_distance_f(o, spot)
			if (d < d1)
			{
				z2 = z1; d2 = d1
				z1 = z; d1 = d
			}
			else if (d < d2)
			{
				z2 = z; d2 = d
			}
		}
		if (!z1 || !z2)
			continue
		g_StHuman = h
		g_StSpot = spot
		g_StDir = dir
		g_StTop = top
		g_StBase = z1
		g_StClimb = z2
		g_StStep = 0
		g_StAt = g_StStepAt = now
		g_StTried++
		g_Mode[z1] = M_BASE
		g_Mode[z2] = M_CLIMB
		g_Target[z1] = g_Target[z2] = h
		botnav_set_fight(z1, 0.0)
		botnav_set_fight(z2, 0.0)
		botnav_path_to(z1, spot, BN_SAFE | 64)
		new Float:back[3]
		back = spot
		back[0] -= dir[0] * 70.0; back[1] -= dir[1] * 70.0
		botnav_path_to(z2, back, BN_SAFE | 64)
		if (get_pcvar_num(g_pDebug))
			log_amx("[zchase] boost: %d crouches at %.0f %.0f %.0f under %d (%.0f up), %d climbs", z1, spot[0], spot[1], spot[2], h, top - (spot[2] - 36.0), z2)
		return
	}
}

// The boost's steps: 0 both on their way, 1 the base crouched there and the climber running onto its head, 2 on it:
// the base stands up, 3 the climber jumps for the ledge
stack_run(Float:now)
{
	new h = g_StHuman, b = g_StBase, c = g_StClimb
	if (!is_user_alive(h) || is_zombie(h) || !is_user_alive(b) || !is_user_alive(c) || !is_zombie(b) || !is_zombie(c))
	{
		stack_end("someone's gone")
		return
	}
	if (now - g_StAt > 20.0)
	{
		stack_end("20 s")
		return
	}
	new Float:hp[3], Float:bp[3], Float:cp[3]
	pev(h, pev_origin, hp)
	pev(b, pev_origin, bp)
	pev(c, pev_origin, cp)
	// (he's moved off it: off)
	if (get_distance_f(hp, g_HighPos[h]) > 96.0)
	{
		stack_end("he moved")
		return
	}
	switch (g_StStep)
	{
		case 0:
		{
			new Float:db = floatsqroot((bp[0] - g_StSpot[0]) * (bp[0] - g_StSpot[0]) + (bp[1] - g_StSpot[1]) * (bp[1] - g_StSpot[1]))
			if (db < 24.0 && floatabs(bp[2] - g_StSpot[2]) < 40.0)
			{
				botnav_hold(b, 1)
				botnav_stop(c)
				g_StStep = 1
				g_StStepAt = now
			}
			else if (now - g_StStepAt > 12.0 || botnav_status(b) == BN_FAILED)
				stack_end("the base didn't get there")
		}
		case 1:
		{
			// (on its head: the base stands)
			if (pev(c, pev_groundentity) == b)
			{
				botnav_hold(b, 0)
				g_StStep = 2
				g_StStepAt = now
			}
			else if (now - g_StStepAt > 6.0)
				stack_end("the climber didn't get on")
		}
		case 2:
		{
			if (now - g_StStepAt > 0.35)
			{
				g_StStep = 3
				g_StStepAt = now
			}
		}
		case 3:
		{
			new Float:feet = cp[2] - ((pev(c, pev_flags) & FL_DUCKING) ? 18.0 : 36.0)
			if ((pev(c, pev_flags) & FL_ONGROUND) && pev(c, pev_groundentity) != b && feet > g_StTop - 12.0)
			{
				g_StDone++
				stack_end("up")
			}
			else if (now - g_StStepAt > 2.0)
				stack_end("missed the ledge")
		}
	}
}

stack_end(const why[])
{
	if (!g_StHuman)
		return
	if (get_pcvar_num(g_pDebug))
		log_amx("[zchase] boost for %d ends: %s (step %d)", g_StHuman, why, g_StStep)
	g_StNext[g_StHuman] = get_gametime() + (equal(why, "up") ? 4.0 : 15.0)
	new b = g_StBase, c = g_StClimb
	g_StHuman = 0
	g_StBase = g_StClimb = 0
	if (b && is_user_connected(b))
	{
		g_Mode[b] = M_JUMP
		release(b, why)
	}
	if (c && is_user_connected(c))
	{
		g_Mode[c] = M_JUMP
		release(c, why)
	}
}

// The climber's keys: at the base, run onto its head with a crouch-jump; on it, wait for it to stand; then a crouch-jump
// forward at the ledge. Only keys - the game moves it
public fw_cmdstart(id, uc, seed)
{
	if (!g_StHuman || id != g_StClimb || g_StStep < 1 || !is_user_alive(id))
		return FMRES_IGNORED
	new Float:o[3], Float:t[3], Float:ang[3]
	pev(id, pev_origin, o)
	new buttons = get_uc(uc, UC_Buttons) & ~(IN_JUMP | IN_DUCK | IN_FORWARD | IN_BACK | IN_MOVELEFT | IN_MOVERIGHT | IN_ATTACK | IN_ATTACK2)
	new Float:fwd = 0.0
	new bool:ground = (pev(id, pev_flags) & FL_ONGROUND) != 0
	if (g_StStep == 1)
	{
		pev(g_StBase, pev_origin, t)
		new Float:dx = t[0] - o[0], Float:dy = t[1] - o[1], Float:d = floatsqroot(dx * dx + dy * dy)
		ang[1] = floatatan2(dy, dx, degrees)
		fwd = d > 6.0 ? 250.0 : 0.0
		// (a step out from it: the jump, crouched in the air, onto its head)
		if (ground && d < 52.0 && pev(id, pev_groundentity) != g_StBase)
			buttons |= IN_JUMP
		if (!ground)
			buttons |= IN_DUCK
	}
	else if (g_StStep == 2)
	{
		ang[1] = floatatan2(g_StDir[1], g_StDir[0], degrees)
		buttons |= IN_DUCK
	}
	else
	{
		// (up: at the ledge, jump and crouch in the air)
		ang[1] = floatatan2(g_StDir[1], g_StDir[0], degrees)
		fwd = 250.0
		if (ground && pev(id, pev_groundentity) == g_StBase)
			buttons |= IN_JUMP
		if (!ground)
			buttons |= IN_DUCK
	}
	if (fwd > 0.0)
		buttons |= IN_FORWARD
	set_uc(uc, UC_ViewAngles, ang)
	set_uc(uc, UC_ForwardMove, fwd)
	set_uc(uc, UC_SideMove, 0.0)
	set_uc(uc, UC_Buttons, buttons)
	set_pev(id, pev_v_angle, ang)
	set_pev(id, pev_angles, ang)
	return FMRES_IGNORED
}

// A zombie of ours on its way: back to its brain when it's done, or a human's right there
watch(id, Float:now)
{
	new st = botnav_status(id)
	if (now >= g_Until[id])
	{
		release(id, "time up")
		return
	}
	if (g_Mode[id] == M_WAIT)
	{
		// (room on the ladder now: up it)
		if (g_Lad[id] && climbers(g_Lad[id], id) < get_pcvar_num(g_pClimb))
			release(id, "room on the ladder")
		return
	}
	if (st == BN_ARRIVED || st == BN_IDLE)
	{
		release(id, "there")
		return
	}
	if (st == BN_FAILED)
	{
		// (round the ladder with no way round: waits at its foot instead)
		if (g_Mode[id] == M_AROUND && g_Lad[id])
		{
			wait_at(id, now)
			return
		}
		release(id, "no way")
		return
	}
	new Float:d, h = nearest_human(id, d)
	if (!h)
	{
		release(id, "nobody left")
		return
	}
	// (a human within a claw's reach or two, in sight: the brain's fight)
	new Float:p[3]
	pev(h, pev_origin, p)
	new Float:near = g_Mode[id] == M_CUT ? 500.0 : 160.0
	if (d < near && sees(id, p))
		release(id, "a human in sight")
	// (the cut-off's runner gone)
	else if (g_Mode[id] == M_CUT && (!is_user_alive(g_Target[id]) || is_zombie(g_Target[id])))
		release(id, "its runner's gone")
}

// A zombie its brain has left standing 8 s with humans alive - after a teleport its brain stopped planning (ze_dustwood_lb:
// zombies stood 30-180 s against a wall where the zombies' teleports come out, every round): routed after the nearest
// human from where it is now, 8 s, then its brain's again; the next try only after another 8 s still
bool:stood_still(id, Float:now)
{
	new Float:o[3], Float:ms
	pev(id, pev_origin, o)
	pev(id, pev_maxspeed, ms)
	if ((pev(id, pev_flags) & FL_FROZEN) || ms < 50.0 || pev(id, pev_movetype) == MOVETYPE_FLY
		|| g_StillAt[id] <= 0.0 || get_distance_f(o, g_StillPos[id]) > 48.0)
	{
		g_StillAt[id] = now
		g_StillPos[id] = o
		return false
	}
	if (now - g_StillAt[id] < 8.0)
		return false
	new Float:d, h = nearest_human(id, d)
	if (!h)
		return false
	new Float:p[3]
	pev(h, pev_origin, p)
	p[2] -= 36.0
	g_Target[id] = h
	g_StillAt[id] = now
	if (get_pcvar_num(g_pDebug))
		log_amx("[zchase] %d stood still 8 s at %.0f %.0f %.0f: after %d, %.0f away", id, o[0], o[1], o[2], h, d)
	send(id, M_HUNT, p, BN_SAFE, 8.0, 160.0)
	return true
}

// The way to the nearest human a lot shorter over a jump link it knows: routed to its landing
jump_check(id)
{
	if (!get_pcvar_num(g_pJumps))
		return
	new Float:d, h = nearest_human(id, d)
	if (!h || d > 3000.0)
		return
	// (by its skill: the weakest keep to the walk; and no more than gm_zchase_jumpers on their way over jumps after one human)
	new skill = skill_of(id)
	if (skill <= 0)
		return
	new busy
	for (new z = 1; z <= MaxClients; z++)
		if (z != id && g_Mode[z] == M_JUMP && g_Target[z] == h)
			busy++
	if (busy >= get_pcvar_num(g_pJumpers))
		return
	new Float:p[3], Float:land[3], Float:off[3], Float:me[3]
	pev(h, pev_origin, p)
	p[2] -= 36.0
	new Float:gain = botnav_jump_plan(id, p, land, off)
	if (gain < (skill == 1 ? 1.6 * JUMP_GAIN : JUMP_GAIN))
		return
	pev(id, pev_origin, me)
	if (get_distance_f(me, off) > TAKEOFF_NEAR)
		return
	// (the walk it saves a fair share of the walk there, unless there's none: d is as the crow flies - the walk's longer)
	if (gain < 9999.0 && gain < JUMP_SHARE * (d + gain))
		return
	g_Target[id] = h
	if (get_pcvar_num(g_pDebug))
		log_amx("[zchase] %d jumps for %d: %.0f saved, takeoff %.0f %.0f %.0f, landing %.0f %.0f %.0f", id, h, gain, off[0], off[1], off[2], land[0], land[1], land[2])
	send(id, M_JUMP, land, 0, 10.0, 0.0)
}

// Zombies going up a ladder (on it) after a human, the one asking aside
climbers(lad, id)
{
	new n, Float:o[3]
	for (new z = 1; z <= MaxClients; z++)
	{
		if (z == id || !is_user_alive(z) || pev(z, pev_movetype) != MOVETYPE_FLY || !is_zombie(z))
			continue
		pev(z, pev_origin, o)
		if (botnav_ladder_at(o) == lad)
			n++
	}
	return n
}

// At a ladder's foot with the ladder full of zombies already, the human it's after up there: another way, or a wait
bool:climb_cap(id)
{
	new cap = get_pcvar_num(g_pClimb)
	if (cap <= 0 || pev(id, pev_movetype) == MOVETYPE_FLY)
		return false
	new Float:me[3]
	pev(id, pev_origin, me)
	new lad = botnav_ladder_at(me)
	if (!lad || climbers(lad, id) < cap)
		return false
	new Float:d, h = nearest_human(id, d)
	if (!h)
		return false
	new Float:p[3], Float:foot[3], Float:top[3]
	pev(h, pev_origin, p)
	if (!botnav_ladder_info(lad, foot, top) || p[2] < me[2] + 96.0 || floatabs(me[2] - 36.0 - foot[2]) > 40.0)
		return false
	g_Lad[id] = lad
	g_Target[id] = h
	p[2] -= 36.0
	if (get_pcvar_num(g_pDebug))
		log_amx("[zchase] %d: %d on the ladder at %.0f %.0f already, goes another way to %d", id, climbers(lad, id), foot[0], foot[1], h)
	send(id, M_AROUND, p, BN_SAFE, 8.0, 400.0)
	return true
}

wait_at(id, Float:now)
{
	new Float:foot[3], Float:top[3], Float:me[3]
	botnav_stop(id)
	g_Mode[id] = M_WAIT
	g_Stat[M_WAIT]++
	g_Until[id] = now + random_float(2.0, 3.5)
	pev(id, pev_origin, me)
	if (!botnav_ladder_info(g_Lad[id], foot, top))
		foot = me
	// (a little way off the foot, not under it)
	new Float:dx = me[0] - foot[0], Float:dy = me[1] - foot[1], Float:l = floatmax(1.0, floatsqroot(dx * dx + dy * dy))
	foot[0] += dx / l * 120.0
	foot[1] += dy / l * 120.0
	server_cmd("ls_mode goal %d go_hold %.0f %.0f %.0f 0 85 %.1f 96", id, foot[0], foot[1], foot[2], g_Until[id] - now + 1.0)
	if (get_pcvar_num(g_pDebug))
		log_amx("[zchase] %d waits by the ladder's foot (%d on it)", id, climbers(g_Lad[id], id))
}

// Three or more after one running human: the nearest on his heels, the next one (two from skill 2) to where he's going
cut_offs(Float:now)
{
	new Float:p[3], Float:v[3], Float:o[3]
	for (new h = 1; h <= MaxClients; h++)
	{
		if (!is_user_alive(h) || is_zombie(h) || now < g_CutNext[h])
			continue
		g_CutNext[h] = now + 1.5
		pev(h, pev_velocity, v)
		new Float:speed = floatsqroot(v[0] * v[0] + v[1] * v[1])
		if (speed < CUT_RUN || !(pev(h, pev_flags) & FL_ONGROUND))
			continue
		pev(h, pev_origin, p)
		// (his chasers: zombie bots near, he the human nearest each, in order of distance)
		new list[32], Float:dl[32], n
		for (new z = 1; z <= MaxClients; z++)
		{
			if (!is_user_alive(z) || !is_user_bot(z) || !is_zombie(z))
				continue
			new Float:dz, nh = nearest_human(z, dz)
			if (nh != h || dz > CUT_NEAR)
				continue
			new i = n++
			while (i > 0 && dl[i - 1] > dz)
			{
				list[i] = list[i - 1]
				dl[i] = dl[i - 1]
				i--
			}
			list[i] = z
			dl[i] = dz
		}
		if (n < 3)
			continue
		// (already one of ours on him: no more)
		new busy
		for (new i = 0; i < n; i++)
			if (g_Mode[list[i]] == M_CUT)
				busy++
		// (one, two from the best: the brain's pack already comes round from several sides)
		new want = (skill_of(list[1]) >= 3) ? 2 : 1
		if (busy >= want)
			continue
		// (where he's going: his way a second and a half on, on the mesh)
		new Float:ahead = floatclamp(speed * 1.5, 200.0, 450.0), Float:to[3]
		to[0] = p[0] + v[0] / speed * ahead
		to[1] = p[1] + v[1] / speed * ahead
		to[2] = p[2] - 36.0
		if (botnav_area_at(to) < 0)
			continue
		for (new i = 1; i < n && busy < want; i++)
		{
			new z = list[i]
			if (g_Mode[z] != M_BRAIN || pev(z, pev_movetype) == MOVETYPE_FLY || skill_of(z) <= 0 || now < g_Next[z])
				continue
			// (one already nearer where he's going than he is: the brain's own chase has it)
			pev(z, pev_origin, o)
			if (get_distance_f(o, to) < get_distance_f(p, to))
				continue
			g_Target[z] = h
			if (get_pcvar_num(g_pDebug))
				log_amx("[zchase] %d cuts %d off at %.0f %.0f %.0f (%d after him, %.0f away)", z, h, to[0], to[1], to[2], n, dl[i])
			send(z, M_CUT, to, 0, 4.0, 0.0)
			g_CutNext[h] = now + 4.0
			busy++
		}
	}
}
