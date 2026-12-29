// gm_botbuild's safety layer (included by gm_botbuild.sma, after its globals)
//
// Builders never shut themselves or anyone else out or in:
//  - gates: a way out of a base that's the only way to somewhere (a room or a whole end of the map the
//    builders reach only through the base) stays one a player walks through while someone is out there or
//    on the way there; fetching out there stops 35 s before the end, so the gate closes in time. The build's
//    last seconds don't count: the prep puts everyone back at the spawn
//  - a block is let go of only where nobody near it is shut in (a player's box tried every way from where
//    they stand, standing and crouched) and where the door still lets a player through (its way walked, a
//    step at a time, with the block there); else it waits for them to move, or that stretch is left
//  - builders that get nowhere for a few seconds: the block in their way, if it's theirs or their teammate's
//    (Base Builder lets teammates move each other's), is taken up again and put in properly; another bot's
//    is fetched by its owner; else a way round, and after that back to the spawn
//  - blocks that can't go into a wall aren't left lying about: set down on the floor out of everyone's way,
//    or back where they came from (near a base, in a passage, in the air); at the build's end every one not
//    in a wall goes back, so none stands about the bases in the fight
//  - the log's shape and safety lines (report_shape, report_safety): what came of it, for sims and owners

#define GATES      32
#define GATE_FREE  (1 << 30)                           // (a way past the base no block closes: a drop, a ledge)
#define LOW_WALK   18.0                                // a wall no higher than this is walked over (a step)
#define GATE_LATE  35.0                                // fetching out past a gate stops this long before the end
#define GATE_LAST  10.0                                // the build's last seconds: gates close whoever's out there

new g_GateOf[MAX_AREAS]                                // 0: got to without going through a base; n: gated region n
new g_GateN, g_GateM[GATES][MAX_ACT]                   // the openings (bits) of each base the region's next to
new g_GateUse[MAX_ACT]                                 // each base's openings next to a gated region (bits)
new g_GateStep                                         // 0 none / done, 1 the walk from the spawn next, 2 the regions next
new g_GQ[MAX_AREAS], g_GSeen[MAX_AREAS], g_GStamp, g_GMask
new g_GateSaid[MAX_ACT]                                // (the log: openings kept walkable this round, said once)

// each placed block's place in its wall: the base, the opening, along it, its bottom over the opening's floor
new g_BSl[MAX_BLK] = { -1, ... }, g_BOp[MAX_BLK] = { -1, ... }, Float:g_BSt[MAX_BLK], Float:g_BAl[MAX_BLK], Float:g_BBot[MAX_BLK]

// a builder getting nowhere
new Float:g_SkAt[33][3], Float:g_SkSince[33], Float:g_SkNext[33], g_SkTries[33]

// ---- gates ---------------------------------------------------------------------------------------------

// The build starts: where the builders get without going through any of the bases, worked out over the next
// two ticks (a walk over the whole mesh each: a few ms)
gates_start()
{
	g_GateN = 0
	g_GateStep = 0
	arrayset(g_GateOf, 0, MAX_AREAS)
	arrayset(g_GateUse, 0, MAX_ACT)
	arrayset(g_GateSaid, 0, MAX_ACT)
	g_GMask = 0
	for (new s = 0; s < g_ActN; s++)
		if (g_Act[s] >= 0 && g_Act[s] < 31 && !g_Plot[g_Act[s]] && !sb_is(g_Act[s]))
			g_GMask |= 1 << g_Act[s]
	if (g_GMask && g_AN > 0)
		g_GateStep = 1
}

gates_tick()
{
	if (!g_GateStep)
		return
	if (g_GateStep == 1)
	{
		g_GateStep = 0
		new sa = botnav_area_at(g_HSpawn)
		if (sa < 0 || sa >= g_AN || (g_InBase[sa] & g_GMask))
			return
		g_GStamp++
		new head, tail
		g_GQ[tail++] = sa
		g_GSeen[sa] = g_GStamp
		while (head < tail)
		{
			new a = g_GQ[head++]
			for (new i = g_AdjFirst[a]; i < g_AdjFirst[a + 1]; i++)
			{
				new b = g_Adj[i]
				if (g_GSeen[b] == g_GStamp || (g_InBase[b] & g_GMask) || g_ZSide[b])
					continue
				g_GSeen[b] = g_GStamp
				g_GQ[tail++] = b
			}
		}
		g_GateStep = 2
		return
	}
	// what's left, that the builders get to only through a base: each piece of it a region, and the base's
	// openings it's next to
	g_GateStep = 0
	for (new a0 = 0; a0 < g_AN && g_GateN < GATES; a0++)
	{
		if (g_GSeen[a0] == g_GStamp || g_GateOf[a0] || (g_InBase[a0] & g_GMask) || g_ZSide[a0] || g_DH[a0] < 0.0)
			continue
		new r = g_GateN++
		arrayset(g_GateM[r], 0, MAX_ACT)
		new head, tail
		g_GQ[tail++] = a0
		g_GateOf[a0] = r + 1
		while (head < tail)
		{
			new x = g_GQ[head++]
			for (new i = g_AdjFirst[x]; i < g_AdjFirst[x + 1]; i++)
			{
				new y = g_Adj[i]
				if (g_InBase[y] & g_GMask)
				{
					for (new s = 0; s < g_ActN; s++)
						if (g_Act[s] >= 0 && g_Act[s] < 31 && (g_InBase[y] & (1 << g_Act[s])))
							g_GateM[r][s] |= edge_opening(s, y, x)
					continue
				}
				if (g_GSeen[y] == g_GStamp || g_GateOf[y] || g_ZSide[y])
					continue
				g_GateOf[y] = r + 1
				g_GQ[tail++] = y
			}
		}
		for (new s = 0; s < g_ActN; s++)
			g_GateUse[s] |= g_GateM[r][s] & ~GATE_FREE
	}
	// (a door that opens onto a place got to only through the base: the way in is another opening - the
	// sims should never see this)
	for (new s = 0; s < g_ActN; s++)
		for (new r = 0; r < g_GateN; r++)
			if (g_DoorOp[s] >= 0 && (g_GateM[r][s] & (1 << g_DoorOp[s])))
				log_amx("[botbuild] base %d: its door opens onto a dead end (gated region %d)", g_Act[s], r + 1)
	if (g_GateN)
	{
		new list[64], n
		for (new s = 0; s < g_ActN && n < charsmax(list) - 12; s++)
			if (g_GateUse[s])
				n += formatex(list[n], charsmax(list) - n, " base %d:%x", g_Act[s], g_GateUse[s])
		if (!n)
			copy(list, charsmax(list), " none next to a walled opening")
		dbg("gates: %d region(s) got to only through a base;%s", g_GateN, list)
	}
}

// Which outer opening of slot s's base the mesh's step from base area a to area b goes through (a bit), the
// way pocket_openings found them; GATE_FREE: none a block closes (a jump, a drop, a wide or held one)
edge_opening(s, a, b)
{
	new k = g_Act[s], axis, inw, Float:line, Float:o0, Float:o1
	if (floatabs(g_X1[a] - g_X0[b]) <= 2.0)
	{
		axis = 1; line = g_X1[a]; inw = -1; o0 = floatmax(g_Y0[a], g_Y0[b]); o1 = floatmin(g_Y1[a], g_Y1[b])
	}
	else if (floatabs(g_X0[a] - g_X1[b]) <= 2.0)
	{
		axis = 1; line = g_X0[a]; inw = 1; o0 = floatmax(g_Y0[a], g_Y0[b]); o1 = floatmin(g_Y1[a], g_Y1[b])
	}
	else if (floatabs(g_Y1[a] - g_Y0[b]) <= 2.0)
	{
		axis = 0; line = g_Y1[a]; inw = -1; o0 = floatmax(g_X0[a], g_X0[b]); o1 = floatmin(g_X1[a], g_X1[b])
	}
	else if (floatabs(g_Y0[a] - g_Y1[b]) <= 2.0)
	{
		axis = 0; line = g_Y0[a]; inw = 1; o0 = floatmax(g_X0[a], g_X0[b]); o1 = floatmin(g_X1[a], g_X1[b])
	}
	else
		return GATE_FREE
	if (o1 - o0 < 16.0 || floatabs(g_Z[b] - g_Z[a]) > 48.0)
		return GATE_FREE
	for (new o = 0; o < g_OpN0[k]; o++)
		if (g_OpWall[k][o] && g_OpAxis[k][o] == axis && g_OpIn[k][o] == inw && floatabs(g_OpLine[k][o] - line) <= 6.0
			&& o0 <= g_OpA1[k][o] + 8.0 && o1 >= g_OpA0[k][o] - 8.0)
			return 1 << o
	return GATE_FREE
}

// The outer opening an opening of slot s's base belongs to (an inner layer's: the one it's behind)
outer_of(s, o)
{
	new k = g_Act[s]
	if (k < 0 || !g_OpInner[k][o])
		return o
	for (new q = 0; q < g_OpN0[k]; q++)
		if (g_InnerOf[s][q] == o)
			return q
	return o
}

// Whether cells h[] (as they'll be, a block st..st+along along it, its top that high) still leave a player
// a way through: three cells side by side (48 units) no higher than a step, or the door
bool:walk_left(const Float:h[], cells, Float:st, Float:along, Float:top)
{
	new run
	for (new c = 0; c < cells; c++)
	{
		new Float:v = h[c], Float:mid = c * CELL + CELL * 0.5
		if (v >= 0.0 && along > 0.0 && mid >= st && mid <= st + along)
			v = floatmax(v, top)
		if (v < 0.0 || v <= LOW_WALK)
		{
			if (++run >= 3)
				return true
		}
		else
			run = 0
	}
	return false
}

// Whether opening o of slot s still lets a player walk through - a block st..st+along along it with its top that
// high, if along > 0, and what teammates are putting in right now counted in (but not `skip`'s)
bool:op_walkable(s, o, Float:st = 0.0, Float:along = 0.0, Float:top = 0.0, skip = 0)
{
	new k = g_Act[s]
	if (k < 0 || !g_OpWall[k][o] || o == g_DoorOp[s])
		return true
	new cells = g_Cells[s][o], Float:h[CELLS]
	for (new c = 0; c < cells; c++)
		h[c] = g_H[s][o][c]
	for (new p = 1; p <= MaxClients; p++)
	{
		if (p == skip || g_Task[p] != T_PLACE || g_TOp[p] != o || g_BotBase[p] != s || !human_bot(p))
			continue
		for (new c = 0; c < cells; c++)
		{
			new Float:mid = c * CELL + CELL * 0.5
			if (h[c] >= 0.0 && mid >= g_PlanS[p] && mid <= g_PlanS[p] + g_PlanA[p])
				h[c] = floatmax(h[c], g_PlanTop[p])
		}
	}
	return walk_left(h, cells, st, along, top)
}

// The way through outer opening o of slot s: it and the inner layer behind it, a block going into one of them
// (placeO, -1 none)
bool:way_open(s, o, placeO, Float:st, Float:along, Float:top, skip)
{
	new inn = g_InnerOf[s][o]
	if (!op_walkable(s, o, placeO == o ? st : 0.0, placeO == o ? along : 0.0, top, skip))
		return false
	return inn < 0 || op_walkable(s, inn, placeO == inn ? st : 0.0, placeO == inn ? along : 0.0, top, skip)
}

// Whether gated region r still has a way back to the base and the spawn: an opening of any base by it that
// lets a player through (but `notS`'s opening `notO`, -1 none: the one being asked about), or one no block closes
bool:region_open(r, notS, notO, skip)
{
	for (new s = 0; s < g_ActN; s++)
	{
		new bits = g_GateM[r][s]
		if (bits & GATE_FREE)
			return true
		for (new o = 0; o < MAX_OPEN && bits; o++)
		{
			if (!(bits & (1 << o)))
				continue
			bits &= ~(1 << o)
			if (s == notS && o == notO)
				continue
			if (way_open(s, o, -1, 0.0, 0.0, 0.0, skip))
				return true
		}
	}
	return false
}

// The gated region a player's in (0 none), or where it's off to fetch a block
gate_at(p, bool:going = false)
{
	new Float:at[3]
	if (going && g_TBlk[p] >= 0 && g_Task[p] == T_FETCH)
		vec_copy(g_BFetch[g_TBlk[p]], at)
	else
		pev(p, pev_origin, at)
	new a = botnav_area_at(at)
	return a >= 0 && a < g_AN ? g_GateOf[a] : 0
}

// Someone out past opening o of this base (g_S) whose only way back is through it: it must stay walkable
// (find_slot). Bots idling out there are called in
bool:gate_guard(id, o)
{
	new s = g_S, outer = outer_of(s, o)
	if (!g_GateN || !(g_GateUse[s] & (1 << outer)) || g_BuildEnd - get_gametime() < GATE_LAST)
		return false
	// (shut already - too narrow for anyone, or walled up before they went: nothing to keep)
	if (!way_open(s, outer, -1, 0.0, 0.0, 0.0, id))
		return false
	new bool:guard
	for (new p = 1; p <= MaxClients; p++)
	{
		if (!is_user_alive(p) || get_user_team(p) != USER_HUMAN)
			continue
		for (new t = 0; t < 2; t++)
		{
			new r = gate_at(p, t == 1)
			if (!r || !(g_GateM[r - 1][s] & (1 << outer)) || region_open(r - 1, s, outer, id))
				continue
			guard = true
			if (p != id)
				come_in(p)
			if (!(g_GateSaid[s] & (1 << outer)))
			{
				g_GateSaid[s] |= 1 << outer
				g_Stat[ST_HELD]++
				dbg("base %d: opening %d kept walkable, %d is out past it (its only way back)", g_Act[s], outer, p)
			}
			break
		}
	}
	return guard
}

// Who'd be shut out past a gate by this block going in (opening o of this base, st..st+along, top that high): 0 nobody
gate_cuts(id, o, Float:st, Float:along, Float:top)
{
	new s = g_S, outer = outer_of(s, o)
	if (!g_GateN || !(g_GateUse[s] & (1 << outer)) || g_BuildEnd - get_gametime() < GATE_LAST)
		return 0
	if (way_open(s, outer, o, st, along, top, id) || !way_open(s, outer, -1, 0.0, 0.0, 0.0, id))
		return 0
	for (new p = 1; p <= MaxClients; p++)
	{
		if (!is_user_alive(p) || get_user_team(p) != USER_HUMAN)
			continue
		for (new t = 0; t < 2; t++)
		{
			new r = gate_at(p, t == 1)
			if (r && (g_GateM[r - 1][s] & (1 << outer)) && !region_open(r - 1, s, outer, id))
				return p
		}
	}
	return 0
}

// A block whose fetch spot is out past one of this base's gates (true: not worth it this late)
bool:gate_fetch_late(b, Float:now)
{
	if (!g_GateN || g_BuildEnd - now > GATE_LATE)
		return false
	new a = botnav_area_at(g_BFetch[b])
	if (a < 0 || a >= g_AN || !g_GateOf[a])
		return false
	return (g_GateM[g_GateOf[a] - 1][g_S] & ~GATE_FREE) != 0
}

// A bot hanging about out past a gate: in to its base
come_in(p)
{
	static Float:last[33]
	new Float:now = get_gametime()
	if (!human_bot(p) || (g_Task[p] != T_LOITER && g_Task[p] != T_NONE && g_Task[p] != T_WAIT) || now - last[p] < 3.0)
		return
	last[p] = now
	new was = g_S
	g_S = g_BotBase[p] < g_ActN ? g_BotBase[p] : 0
	if (g_Act[g_S] >= 0)
	{
		new Float:c[3]
		vec_copy(g_Center[g_Act[g_S]], c)
		if (g_Brain)
			server_cmd("ls_mode goal_clear %d", p)
		go_to(p, c)
		g_NextJob[p] = now + 2.0
	}
	g_S = was
}

// ---- letting go of a block -----------------------------------------------------------------------------

// Why block b can't be let go of at `to` now (opening o, -1 none; st..st+along along it, its top that high):
// 0 it can, 1 it shuts in someone near it, 2 it shuts the door, 3 it shuts the way back for someone out past a
// gate. `who`: who
place_unsafe(id, b, o, const Float:to[3], Float:st, Float:along, Float:top, &who)
{
	who = 0
	if (o >= 0 && (who = gate_cuts(id, o, st, along, top)) > 0)
		return 3
	return place_traps(b, to, who)
}

// Whether block b at `to` shuts in someone close to it (1) or shuts the door (2) - the block made solid there a
// moment, and only if it wasn't so without it (not this block's doing)
place_traps(b, const Float:to[3], &who)
{
	new ent = g_BEnt[b], Float:lo[3], Float:hi[3], Float:p[3], near[32], n
	for (new j = 0; j < 3; j++)
	{
		lo[j] = to[j] - g_BSize[b][j] * 0.5
		hi[j] = to[j] + g_BSize[b][j] * 0.5
	}
	for (new h = 1; h <= MaxClients; h++)
	{
		if (!is_user_alive(h) || get_user_team(h) != USER_HUMAN)
			continue
		pev(h, pev_origin, p)
		if (sb_box_dist(p, lo, hi) < 112.0 && p[2] > lo[2] - 100.0 && p[2] < hi[2] + 100.0)
			near[n++] = h
	}
	new bool:door, bool:way
	new o = g_DoorOp[g_S]
	// (a door with a way in over or under its blocks - a hard, jump or crawl door: the walk up to it, not its gap)
	if (o >= 0 && g_Act[g_S] >= 0 && !sb_is(g_Act[g_S]))
	{
		way = sb_shown(g_Act[g_S])
		new Float:m[3]
		op_point(o, door_mid(), 0.0, m)
		m[2] = to[2]
		door = sb_box_dist(m, lo, hi) < 170.0
	}
	if (!n && !door)
		return 0
	new Float:old[3], was = pev(ent, pev_solid), mt = pev(ent, pev_movetype), res
	block_center(b, old)
	set_pev(ent, pev_solid, SOLID_BSP)
	set_pev(ent, pev_movetype, MOVETYPE_PUSH)
	set_block_center(b, to)
	for (new x = 0; x < n && !res; x++)
		if (!escapes(near[x]))
		{
			res = 1
			who = near[x]
		}
	if (!res && door)
	{
		blocks_off()
		if (way ? !door_front_lane() : (!door_open() || !door_reach()))
			res = 2
		blocks_on()
	}
	set_pev(ent, pev_solid, was)
	set_pev(ent, pev_movetype, mt)
	set_block_center(b, old)
	// (shut in, or the door shut, as it is: not this block's doing)
	if (res == 1 && !escapes(who))
		res = 0
	else if (res == 2)
	{
		blocks_off()
		if (way ? !door_front_lane() : (!door_open() || !door_reach()))
			res = 0
		blocks_on()
	}
	return res
}

// Whether a player can get away from where they stand: a player's box moved 96 one of 8 ways, standing or
// crouched, from the ground or a step up
bool:escapes(h)
{
	new Float:feet = feet_of(h), Float:p[3], Float:a[3], Float:q[3], Float:f
	pev(h, pev_origin, p)
	for (new t = 0; t < 2; t++)
	{
		new hull = t ? HULL_HEAD : HULL_HUMAN
		for (new up = 0; up < 2; up++)
		{
			a[0] = p[0]
			a[1] = p[1]
			a[2] = feet + (t ? 18.0 : 36.0) + 1.0 + (up ? 18.0 : 0.0)
			if (!sf_hull(a, a, f, hull))
				continue
			for (new d = 0; d < 8; d++)
			{
				q[0] = a[0] + floatcos(d * 0.7854) * 96.0
				q[1] = a[1] + floatsin(d * 0.7854) * 96.0
				q[2] = a[2]
				if (sf_hull(a, q, f, hull) && f >= 0.99)
					return true
			}
		}
	}
	return false
}

// ---- blocks that don't go into a wall --------------------------------------------------------------------

// Where a stray block (one a bot couldn't get into a wall) may be left: set down on the floor under it, away
// from every base and its door, and not across a passage (a player gets past it one side or the other). False:
// it goes back where it came from instead (moved there now when true)
bool:stray_ok(id, b)
{
	new Float:c[3], Float:m[3]
	block_center(b, c)
	new was = g_S
	for (new s = 0; s < g_ActN; s++)
	{
		new k = g_Act[s]
		if (k < 0)
			continue
		if (dist2d(c, g_Center[k]) < 360.0 && floatabs(c[2] - g_Center[k][2]) < 200.0)
		{
			g_S = was
			return false
		}
		g_S = s
		if (g_DoorOp[s] >= 0 && !sb_is(k))
		{
			op_point(g_DoorOp[s], door_mid(), 0.0, m)
			if (dist2d(c, m) < 260.0)
			{
				g_S = was
				return false
			}
		}
	}
	g_S = was
	new Float:rest, inside
	if (!support_under(id, b, c, rest, inside) || inside >= 5 || c[2] - g_BSize[b][2] * 0.5 - rest > 96.0)
		return false
	new Float:at[3], Float:lo[3], Float:hi[3]
	vec_copy(c, at)
	at[2] = rest + g_BSize[b][2] * 0.5 + 0.5
	for (new j = 0; j < 3; j++)
	{
		lo[j] = at[j] - g_BSize[b][j] * 0.5 - 2.0
		hi[j] = at[j] + g_BSize[b][j] * 0.5 + 2.0
	}
	if (box_taken(lo, hi))
		return false
	// (a player past it, one side or the other, along the way the bot was going)
	new Float:me[3], Float:f
	pev(id, pev_origin, me)
	new ax = floatabs(at[0] - me[0]) >= floatabs(at[1] - me[1]) ? 0 : 1
	new Float:hf = g_BSize[b][ax] * 0.5 + 40.0, Float:hr = g_BSize[b][1 - ax] * 0.5 + 24.0
	new ent = g_BEnt[b], sol = pev(ent, pev_solid), mt = pev(ent, pev_movetype)
	set_pev(ent, pev_solid, SOLID_BSP)
	set_pev(ent, pev_movetype, MOVETYPE_PUSH)
	set_block_center(b, at)
	new bool:past
	for (new side = -1; side <= 1 && !past; side += 2)
	{
		new Float:p[3], Float:q[3]
		p[ax] = at[ax] - hf
		q[ax] = at[ax] + hf
		p[1 - ax] = q[1 - ax] = at[1 - ax] + side * hr
		p[2] = q[2] = rest + 37.0
		past = sf_hull(p, q, f, HULL_HUMAN) && f >= 0.99
	}
	set_pev(ent, pev_solid, sol)
	set_pev(ent, pev_movetype, mt)
	if (!past)
	{
		set_block_center(b, c)
		return false
	}
	return true
}

// The build's over: every bot's block lying about outside the walls back where it came from (nobody moved it,
// as Base Builder sees it: it takes them away at the prep)
strays_home()
{
	new n
	for (new b = 0; b < g_BN; b++)
	{
		new ent = g_BEnt[b]
		if (g_BState[b] != B_FREE || !pev_valid(ent) || pev(ent, pev_iuser3))
			continue
		new who = pev(ent, pev_iuser1)
		if (who < 1 || who > MaxClients || !is_user_connected(who) || !is_user_bot(who))
			continue
		engfunc(EngFunc_SetOrigin, ent, g_BHome[b])
		set_pev(ent, pev_iuser1, 0)
		set_pev(ent, pev_iuser2, 0)
		n++
	}
	g_Stat[ST_HOME] += n
	if (n)
		dbg("%d block(s) left lying about back where they came from", n)
}

// ---- where each block went, and taking one up again ------------------------------------------------------

// A block just put into opening o of this base (g_S), st..st+along along it (bridge: over a dip, front: stood
// in front of a gap)
note_placed(b, o, Float:st, Float:along, bool:bridge, bool:front)
{
	g_BSl[b] = o >= 0 ? g_S : -1
	g_BOp[b] = o
	g_BSt[b] = st
	g_BAl[b] = along
	new Float:c[3]
	block_center(b, c)
	g_BBot[b] = o >= 0 && g_Act[g_S] >= 0 ? c[2] - g_BSize[b][2] * 0.5 - g_OpZ[g_Act[g_S]][o] : 0.0
	if (o < 0)
		return
	if (bridge)
		g_Stat[ST_BRIDGE]++
	else if (front)
		g_Stat[ST_FRONT]++
	else
		g_Stat[ST_LEVEL]++
	new k = g_Act[g_S]
	if (k >= 0 && (st < -8.0 || st + along > g_OpA1[k][o] - g_OpA0[k][o] + 8.0))
		g_Stat[ST_BURIED]++
}

// A placed block taken up again: its wall is lower there by it (to its bottom), for the plans
lift(b)
{
	new s = g_BSl[b], o = g_BOp[b]
	g_BSl[b] = g_BOp[b] = -1
	if (s < 0 || s >= g_ActN || o < 0 || g_Act[s] < 0)
		return
	for (new c = 0; c < g_Cells[s][o]; c++)
	{
		new Float:mid = c * CELL + CELL * 0.5
		if (g_H[s][o][c] >= 0.0 && mid >= g_BSt[b] && mid <= g_BSt[b] + g_BAl[b])
			g_H[s][o][c] = floatmin(g_H[s][o][c], floatmax(0.0, g_BBot[b]))
	}
	g_Sealed[s][o] = false
}

// ---- builders getting nowhere ------------------------------------------------------------------------------

stuck_reset(id)
{
	pev(id, pev_origin, g_SkAt[id])
	g_SkSince[id] = get_gametime()
}

// Each tick of a builder on its way somewhere: 4 s within 40 units of the same place, walking, is stuck
stuck_tick(id, Float:now)
{
	new t = g_Task[id]
	if ((t != T_FETCH && t != T_CARRY && t != T_WAIT && t != T_LOITER) || botnav_status(id) != BN_MOVING || now < g_SkNext[id])
	{
		stuck_reset(id)
		return
	}
	new Float:me[3]
	pev(id, pev_origin, me)
	if (get_distance_f(me, g_SkAt[id]) > 40.0)
	{
		stuck_reset(id)
		g_SkTries[id] = 0
		return
	}
	if (now - g_SkSince[id] < 4.0)
		return
	stuck_reset(id)
	g_SkNext[id] = now + 1.0
	g_Stat[ST_STUCK]++
	new b = block_in_way(id, me)
	if (b >= 0)
	{
		// (a wall of the base where it's meant to be, and the bot not shut in by it: the way through it is the
		// door, not the wall taken down - the mesh doesn't know the walls)
		if (g_BState[b] == B_PLACED && g_BOp[b] >= 0 && g_BSl[b] == g_S && !blocks_door(b) && escapes(id) && stuck_door(id))
		{
			g_Stat[ST_ROUND]++
			dbg("stuck: builder %d at %.0f %.0f %.0f against the wall (block %d): round by the door", id, me[0], me[1], me[2], g_BEnt[b])
			return
		}
		new owner = pev(g_BEnt[b], pev_iuser1)
		if (owner == id || (owner > 0 && owner == g_Mate[id] && is_user_alive(owner)))
		{
			if (retake(id, b))
			{
				g_Stat[ST_FREED]++
				log_amx("[botbuild] stuck: builder %d at %.0f %.0f %.0f, its %s block %d in the way: taken up to put in again", id, me[0], me[1], me[2],
					owner == id ? "own" : "teammate's", g_BEnt[b])
				return
			}
		}
		else if (owner > 0 && human_bot(owner) && g_BotBase[owner] == g_BotBase[id] && retake_by(owner, b))
		{
			g_Stat[ST_FREED]++
			log_amx("[botbuild] stuck: builder %d at %.0f %.0f %.0f, %d's block %d in the way: %d moves it", id, me[0], me[1], me[2], owner, g_BEnt[b], owner)
			return
		}
	}
	// (nothing of the team's to move: round it, twice; then back to the spawn - Base Builder's own way out)
	if (++g_SkTries[id] < 3)
	{
		g_Stat[ST_ROUND]++
		stuck_round(id, me)
		return
	}
	g_SkTries[id] = 0
	g_Stat[ST_RESPAWN]++
	log_amx("[botbuild] stuck: builder %d at %.0f %.0f %.0f got nowhere (%s), back to the spawn", id, me[0], me[1], me[2], b >= 0 ? "a person's block in the way" : "no block of the team's in the way")
	drop_stray(id)
	if (g_TBlk[id] >= 0 || g_TOp[id] >= 0)
		give_up(id, false)
	ExecuteHamB(Ham_CS_RoundRespawn, id)
}

// The placed block (anyone's) right in a builder's way: what its box hits going on toward where it's headed,
// else one it's up against on that side (-1 none). Not a saved base's or a hard door's: those stand where
// they were meant to (put in by their own plan, no wall record)
block_in_way(id, const Float:me[3])
{
	new Float:to[3], Float:q[3], Float:f, Float:dir[2]
	vec_copy(g_Step[id], to)
	new Float:d = floatmax(1.0, dist2d(me, to))
	dir[0] = (to[0] - me[0]) / d
	dir[1] = (to[1] - me[1]) / d
	for (new up = 0; up < 2; up++)
	{
		new Float:a[3]
		vec_copy(me, a)
		a[2] += up ? 18.0 : 1.0
		q[0] = a[0] + dir[0] * 64.0
		q[1] = a[1] + dir[1] * 64.0
		q[2] = a[2]
		engfunc(EngFunc_TraceHull, a, q, IGNORE_MONSTERS, HULL_HUMAN, id, 0)
		get_tr2(0, TR_flFraction, f)
		new hit = get_tr2(0, TR_pHit)
		if (f < 1.0 && hit > MaxClients)
		{
			new b = block_of(hit)
			if (b >= 0 && pev(hit, pev_iuser1) && !pev(hit, pev_iuser3) && movable(b))
				return b
		}
	}
	new best = -1, Float:near = 24.0, Float:lo[3], Float:hi[3], Float:c[3]
	for (new b = 0; b < g_BN; b++)
	{
		new ent = g_BEnt[b]
		if (!movable(b) || !pev_valid(ent) || !pev(ent, pev_iuser1) || pev(ent, pev_iuser3))
			continue
		pev(ent, pev_absmin, lo)
		pev(ent, pev_absmax, hi)
		new Float:bd = sb_box_dist(me, lo, hi) - 16.0
		if (bd >= near || me[2] < lo[2] - 40.0 || me[2] > hi[2] + 40.0)
			continue
		block_center(b, c)
		if ((c[0] - me[0]) * dir[0] + (c[1] - me[1]) * dir[1] <= 0.0)
			continue
		near = bd
		best = b
	}
	return best
}

// A builder up against its base's wall: on its way again by the door - out of it to a block outside, in by it
// with one, or to just inside or outside it (false: nothing to go round by)
bool:stuck_door(id)
{
	new o = g_DoorOp[g_S], k = g_Act[g_S]
	if (o < 0 || k < 0 || sb_is(k))
		return false
	new bool:inside = in_base(id)
	if (g_Task[id] == T_FETCH)
	{
		if (!inside || g_TLeg[id] != 0)
			return false
		op_point(o, door_mid(), 40.0, g_TDoor[id])
		g_TLeg[id] = 1
	}
	else if (g_Task[id] == T_CARRY)
	{
		if (inside || g_TLeg[id] == 1)
			return false
		op_point(o, door_mid(), 48.0, g_TDoor[id])
		g_TLeg[id] = 1
	}
	else
	{
		new Float:p[3]
		op_point(o, door_mid(), inside ? 40.0 : -72.0, p)
		go_to(id, p)
		return true
	}
	g_TUntil[id] += 4.0
	go_to(id, g_TDoor[id])
	return true
}

// A block in one of slot s's walls, where its plan put it
bool:own_wall(b, s)
{
	return g_BState[b] == B_PLACED && g_BSl[b] == s && g_BOp[b] >= 0
}

// A block of the bots' own walls, or one lying about: what a stuck builder may move
bool:movable(b)
{
	return g_BState[b] == B_FREE || (g_BState[b] == B_PLACED && g_BOp[b] >= 0)
}

block_of(ent)
{
	for (new b = 0; b < g_BN; b++)
		if (g_BEnt[b] == ent)
			return b
	return -1
}

// A way round: the clear stretch most the way it wants to go (as detour does in the prep)
stuck_round(id, const Float:me[3])
{
	new Float:q[3], Float:best[3], Float:bestV = -9.0, Float:f
	new Float:yaw = floatatan2(g_Step[id][1] - me[1], g_Step[id][0] - me[0], radian)
	for (new d = 0; d < 12; d++)
	{
		new Float:a = yaw + d * 0.5236
		q[0] = me[0] + floatcos(a) * 130.0
		q[1] = me[1] + floatsin(a) * 130.0
		q[2] = me[2] + 10.0
		engfunc(EngFunc_TraceHull, me, q, IGNORE_MONSTERS, HULL_HUMAN, id, 0)
		get_tr2(0, TR_flFraction, f)
		if (get_tr2(0, TR_StartSolid) || f < 0.5)
			continue
		new Float:v = floatcos(d * 0.5236) * 0.4 + f * 0.8 + random_float(0.0, 1.2)
		if (v > bestV)
		{
			bestV = v
			best[0] = me[0] + floatcos(a) * 130.0 * f
			best[1] = me[1] + floatsin(a) * 130.0 * f
			best[2] = me[2] - 28.0
		}
	}
	if (bestV > -8.0)
		botnav_path_to(id, best)
	// (and its way on from there, a moment later: the task's own walk picks it up again)
	dbg("stuck: builder %d at %.0f %.0f %.0f, nothing of the team's in the way: round it", id, me[0], me[1], me[2])
}

// The builder takes up block b (its own or its teammate's, placed) to put it in properly: what it carries let
// go of first. True: it has it
bool:retake(id, b)
{
	if (g_Task[id] == T_PLACE)
		return false
	if (g_Task[id] == T_CARRY)
		drop_stray(id)
	if (g_TBlk[id] >= 0 || g_TOp[id] >= 0)
		give_up(id, false)
	new k = g_Act[g_S]
	if (k < 0)
		return false
	// (back into the wall it came from, if that still needs it; else the opening needing most)
	new o = g_BOp[b] >= 0 && g_BSl[b] == g_S && op_need(g_BOp[b]) ? g_BOp[b] : -1
	if (o < 0)
	{
		new most
		for (new q = 0; q < g_OpN[k]; q++)
			if (op_need(q) > most && (!g_OpInner[k][q] || outer_done()))
			{
				most = op_need(q)
				o = q
			}
	}
	if (g_BState[b] == B_PLACED && g_Placed[id] > 0 && pev(g_BEnt[b], pev_iuser1) == id)
		g_Placed[id]--
	g_BState[b] = B_TAKEN
	g_BBy[b] = id
	g_TBlk[id] = b
	g_TOp[id] = o
	if (o < 0)
	{
		// (nowhere left for it: out of the way, back where it came from)
		lift(b)
		engfunc(EngFunc_SetOrigin, g_BEnt[b], g_BHome[b])
		set_pev(g_BEnt[b], pev_iuser1, 0)
		set_pev(g_BEnt[b], pev_iuser2, 0)
		g_BState[b] = B_FREE
		g_BBy[b] = 0
		fetch_spot(b)
		g_TBlk[id] = -1
		g_Task[id] = T_NONE
		g_NextJob[id] = get_gametime() + 0.5
		g_Stat[ST_HOME]++
		return true
	}
	g_Workers[g_S][o]++
	new Float:ts, Float:tb
	g_PlanS[id] = 0.0
	g_PlanA[id] = turn_along(b, o)
	g_PlanTop[id] = g_OpTop[k][o]
	if (find_slot(id, b, o, ts, tb))
	{
		g_PlanS[id] = ts
		g_PlanTop[id] = tb + turn_tall(b, o)
	}
	g_Retry[id] = 0
	grab(id, b)
	return true
}

// The owner of block b (a bot of the same base, another than the one stuck) moves it: from where it is if it
// sees it, else it goes for it like any block. True: it's on it
bool:retake_by(owner, b)
{
	if (g_Task[owner] == T_PLACE || !is_user_alive(owner))
		return false
	new was = g_S
	g_S = g_BotBase[owner] < g_ActN ? g_BotBase[owner] : 0
	new Float:c[3], Float:me[3]
	block_center(b, c)
	pev(owner, pev_origin, me)
	new bool:ok
	if (get_distance_f(me, c) < 800.0 && sees_block(owner, b, c))
		ok = retake(owner, b)
	else if (fetch_seen(b, me))
	{
		if (g_Task[owner] == T_CARRY)
			drop_stray(owner)
		if (g_TBlk[owner] >= 0 || g_TOp[owner] >= 0)
			give_up(owner, false)
		new k = g_Act[g_S], o = g_BOp[b] >= 0 && g_BSl[b] == g_S ? g_BOp[b] : -1
		if (k >= 0 && o >= 0)
		{
			g_BState[b] = B_TAKEN
			g_BBy[b] = owner
			g_TBlk[owner] = b
			g_TOp[owner] = o
			g_Workers[g_S][o]++
			g_PlanS[owner] = 0.0
			g_PlanA[owner] = turn_along(b, o)
			g_PlanTop[owner] = g_OpTop[k][o]
			g_Task[owner] = T_FETCH
			g_TLeg[owner] = 0
			g_TAt[owner] = get_gametime()
			g_TUntil[owner] = get_gametime() + 18.0
			go_to(owner, g_BFetch[b])
			ok = true
		}
	}
	g_S = was
	return ok
}

// ---- the log: what the walls came to, and how safe the build was -----------------------------------------

// Each base's walls as they stand (prep): per outer opening, the real top of the wall at each cell (a look down
// just outside its line), and from those how even its top line is (units a cell between neighbors), how many
// cells are still under a jump's height, how many stretches it changes height along (steps of 16 or more)
report_shape(const when[])
{
	new Float:p[3], Float:q[3], Float:f, Float:tops[CELLS]
	// (blocks nobody moved aren't there in the fight)
	blocks_off()
	for (g_S = 0; g_S < g_ActN; g_S++)
	{
		new k = g_Act[g_S]
		if (k < 0 || sb_is(k))
			continue
		new walls, cells, low, steps, pairs, Float:rough
		for (new o = 0; o < g_OpN0[k]; o++)
		{
			if (!g_OpWall[k][o])
				continue
			walls++
			new n = g_Cells[g_S][o]
			for (new c = 0; c < n; c++)
			{
				if (g_H[g_S][o][c] < 0.0)
				{
					tops[c] = -1.0
					continue
				}
				op_point(o, g_OpA0[k][o] + (c + 0.5) * CELL, -8.0, p)
				vec_copy(p, q)
				// (from over the wall's top line - just under the ceiling where that's lower)
				p[2] = g_OpZ[k][o] + g_OpTop[k][o] + (g_OpTop[k][o] < WALL_TOP - 1.0 ? 2.0 : 40.0)
				q[2] = g_OpZ[k][o] + 1.0
				engfunc(EngFunc_TraceLine, p, q, IGNORE_MONSTERS, 0, 0)
				get_tr2(0, TR_flFraction, f)
				tops[c] = get_tr2(0, TR_StartSolid) ? g_OpTop[k][o] : floatmax(0.0, p[2] + (q[2] - p[2]) * f - g_OpZ[k][o])
				cells++
				if (tops[c] < 63.0)
					low++
			}
			for (new c = 1; c < n; c++)
			{
				if (tops[c] < 0.0 || tops[c - 1] < 0.0)
					continue
				new Float:dz = floatabs(floatmin(tops[c], g_OpTop[k][o]) - floatmin(tops[c - 1], g_OpTop[k][o]))
				rough += dz
				pairs++
				if (dz >= 16.0)
					steps++
			}
		}
		log_amx("[botbuild] %s: base %d shape: %d walls, %d cells, %d under a jump, %d steps along the tops, top line off by %.1f a cell",
			when, k, walls, cells, low, steps, pairs ? rough / float(pairs) : 0.0)
	}
	blocks_on()
}

// The build's blocks and safety, one line (prep)
report_safety(const when[])
{
	log_amx("[botbuild] %s: blocks laid %d level, %d over a dip, %d in front of a gap, %d buried past a wall's end; safety: %d way(s) kept for someone out past them, %d block(s) held back (shut someone in), %d (the door), %d stuck, %d freed by moving a block, %d sent round, %d back to the spawn, %d stray block(s) taken home",
		when, g_Stat[ST_LEVEL], g_Stat[ST_BRIDGE], g_Stat[ST_FRONT], g_Stat[ST_BURIED], g_Stat[ST_HELD], g_Stat[ST_TRAP], g_Stat[ST_DOORSHUT],
		g_Stat[ST_STUCK], g_Stat[ST_FREED], g_Stat[ST_ROUND], g_Stat[ST_RESPAWN], g_Stat[ST_HOME])
}
