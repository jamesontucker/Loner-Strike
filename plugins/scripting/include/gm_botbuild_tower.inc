/*
	gm_botbuild_tower.inc - the bot builders' tower (a base style, 2.0.1)

	As people build one in Base Builder: a platform of the map's blocks stacked higher than anyone jumps (96-136),
	a narrow stair of blocks up one side, the builders on top shooting down. It's built as a saved base the bots
	made up for the round (slot TW_I): gm_botbuild_bases.inc's rebuild puts the blocks in, the builders go up by its
	way (each step jumped), and on top it holds them in, as a saved base that's shut does.

	The zombies get at it the ways people do: up the stair (the shown way, as a hard door's: the balance's tries,
	the builders shooting them as they come one at a time), and boosted - one stands at the tower's foot, another
	jumps on its head and from there onto the top (TW_B). Only when a zombie really stands there; nothing a person
	can't do. A tower's top is never higher than a boost reaches (136).

	Rules: gm_botbuild_doors "tower" (every base a tower) or its share of "mixed".
*/

#define TW_TOP_LO   88.0                               // (higher than a crouched jump with room to spare; street's 90-high blocks make one in one)
#define TW_TOP_HI   140.0                              // (two of street's 70-high crates; over 135 no boost reaches the top - the stair does)
#define TW_BOOST_HI 135.0                              // (standing on another's head and jumping crouched: 72 + 45 + 18)
#define TW_RISE     58.0                               // (a stair's step: a jump, crouched in the air over 44 - castle's and inferno's
                                                       // blocks are 48 high, street's 56)
#define TW_MAXB     40

new g_TwRetry[33]                                       // a builder's new spots picked, one held where another stood
new g_TwSlot = -1                                      // the round slot building a tower (-1 none)
new Float:g_TwTop, Float:g_TwFloor, bool:g_TwBoostOk, Float:g_TwBoost[3]
// (each builder's spot on top, a player's room apart: piled where the way comes up, the brain moved the one standing
// in another 36-108 aside - off the edge: 4 of 5 falls with it held still and no zombie near)
#define TW_CELLS 36
new Float:g_TwCell[TW_CELLS][3], g_TwCellN, g_TwCellOf[33] = { -1, ... }, bool:g_TwWalk[33], Float:g_TwWalkUntil[33]
new g_TwHelper, Float:g_TwHelperAt, g_TwFalls, bool:g_TwOn[33], Float:g_TwOnAt[33], g_TwOnSt[33], Float:g_TwOnV[33], Float:g_TwOnZ[33], Float:g_TwOnHp[33]

// the round's free blocks, at home
new g_TwE[MAX_BLK], Float:g_TwSz[MAX_BLK][3], Float:g_TwC[MAX_BLK][3], g_TwN
// (how far apart a platform's blocks go, each way: their box's size, or for a round block - aztec's barrels, solid in
// a circle inside their box - its solid's width, so the circles touch and no player's box fits between them)
new Float:g_TwPit[MAX_BLK][2]
new g_TwStairFrom                                       // (the record's first stair block: before it, the platform's)
// (why a place didn't do, for the log: the floor, something in the way, the stair's, its foot, the blocks, the way up)
new g_TwWhy[6], g_TwKinds, g_TwNeed, g_TwFew

new g_TwOwned, g_TwOwner, g_TwOwnedEnt
tw_collect()
{
	g_TwN = 0
	g_TwOwned = 0
	new ent = -1, Float:lo[3], Float:hi[3]
	while ((ent = engfunc(EngFunc_FindEntityByString, ent, "classname", "func_wall")) > 0 && g_TwN < MAX_BLK)
	{
		// (only the free ones: a block someone has is out of the bots' reach this round, collect_blocks)
		if (!is_block(ent) || pev(ent, pev_iuser3) || !sb_model(ent))
			continue
		if (pev(ent, pev_iuser1))
		{
			g_TwOwned++
			g_TwOwner = pev(ent, pev_iuser1)
			g_TwOwnedEnt = ent
			if (g_TwOwned <= 3)
			{
				new o = g_TwOwner, Float:c[3]
				pev(ent, pev_absmin, lo)
				pev(ent, pev_absmax, hi)
				for (new j = 0; j < 3; j++)
					c[j] = (lo[j] + hi[j]) * 0.5
				new Float:org[3]
				pev(ent, pev_origin, org)
				log_amx("[botbuild] tower: block %d owned at the build's start by %d (%s, team %d, alive %d, bot %d), mover %d, lock %d, at %.0f %.0f %.0f, origin %.0f %.0f %.0f",
					ent, o, o >= 1 && o <= MaxClients && is_user_connected(o) ? "connected" : "gone", o >= 1 && o <= MaxClients ? get_user_team(o) : -1,
					o >= 1 && o <= MaxClients ? is_user_alive(o) : 0, o >= 1 && o <= MaxClients ? is_user_bot(o) : 0, pev(ent, pev_iuser3), pev(ent, pev_iuser4),
					c[0], c[1], c[2], org[0], org[1], org[2])
			}
			continue
		}
		pev(ent, pev_absmin, lo)
		pev(ent, pev_absmax, hi)
		new bool:ok = true
		for (new j = 0; j < 3; j++)
		{
			// (the engine's box is a unit bigger each way)
			g_TwSz[g_TwN][j] = hi[j] - lo[j] - 2.0
			g_TwC[g_TwN][j] = (lo[j] + hi[j]) * 0.5
			if (g_TwSz[g_TwN][j] < 16.0 || g_TwSz[g_TwN][j] > 200.0)
				ok = false
		}
		if (!ok || !tw_pitch(ent, lo, hi, g_TwPit[g_TwN]) || !tw_standable(ent, lo, hi))
			continue
		g_TwE[g_TwN++] = ent
	}
}

// Whether a player stands on top of the block across it: his standing box let down on it alone, at its middle and half
// way to each edge, lands on its top (a ring or an arch - aztec's 130 blocks - dropped him to the floor through its middle)
bool:tw_standable(ent, const Float:lo[3], const Float:hi[3])
{
	new Float:a[3], Float:b[3], Float:f, tr = create_tr2(), bool:ok = true
	new Float:cx = (lo[0] + hi[0]) * 0.5, Float:cy = (lo[1] + hi[1]) * 0.5
	new Float:hx = (hi[0] - lo[0]) * 0.25, Float:hy = (hi[1] - lo[1]) * 0.25
	for (new k = 0; k < 5 && ok; k++)
	{
		a[0] = cx + (k == 1 ? hx : k == 2 ? -hx : 0.0)
		a[1] = cy + (k == 3 ? hy : k == 4 ? -hy : 0.0)
		a[2] = hi[2] + 40.0
		b[0] = a[0]; b[1] = a[1]; b[2] = hi[2] + 20.0
		engfunc(EngFunc_TraceModel, a, b, HULL_HUMAN, ent, tr)
		get_tr2(tr, TR_flFraction, f)
		// (the box's feet are 36 under its middle: landing within 10 of the top)
		ok = f < 1.0 && a[2] - 20.0 * f - 36.0 >= hi[2] - 10.0
	}
	free_tr2(tr)
	return ok
}

// A block's solid width each way, down its whole height (9 by 9 lines through it): its box's size for a box, less for a
// barrel. false: next to nothing solid in it
bool:tw_pitch(ent, const Float:lo[3], const Float:hi[3], Float:pit[2])
{
	new Float:a[3], Float:b[3], Float:f, tr = create_tr2(), bool:col[9][9], hits
	for (new gx = 0; gx < 9; gx++)
		for (new gy = 0; gy < 9; gy++)
		{
			// (3 in from the engine's box, which is a unit bigger than the block each way: a box's own edge is solid)
			a[0] = lo[0] + 3.0 + (hi[0] - lo[0] - 6.0) * gx / 8.0
			a[1] = lo[1] + 3.0 + (hi[1] - lo[1] - 6.0) * gy / 8.0
			a[2] = hi[2] + 4.0
			b[0] = a[0]; b[1] = a[1]; b[2] = lo[2] - 4.0
			engfunc(EngFunc_TraceModel, a, b, HULL_POINT, ent, tr)
			get_tr2(tr, TR_flFraction, f)
			col[gx][gy] = f < 1.0
			if (col[gx][gy])
				hits++
		}
	free_tr2(tr)
	if (hits < 9)
		return false
	// (the solid's width through the middle row and column, a grid step either side short of nothing)
	for (new ax = 0; ax < 2; ax++)
	{
		new first = -1, last = -1
		for (new g = 0; g < 9; g++)
			if (ax == 0 ? col[g][4] : col[4][g])
			{
				if (first < 0)
					first = g
				last = g
			}
		// (each solid line stands for its grid step's width: all nine, the block's own size)
		new Float:size = hi[ax] - lo[ax] - 2.0, Float:step = (hi[ax] - lo[ax] - 6.0) / 8.0
		pit[ax] = first < 0 ? size : floatmin(size, (last - first + 1) * step + 4.0)
	}
	return true
}

// Whether a block is solid right across its top - a box, as a tower's blocks must be. aztec's chamfered and odd-shaped
// blocks fill their engine box in places only: towers of them had a third of the top with nothing under a builder's
// feet, and builders fell through them to the floor inside (lines down onto them: 1 in 25 hit some, 10-14 others)
stock bool:tw_full(ent, const Float:lo[3], const Float:hi[3])
{
	new hits, Float:a[3], Float:b[3], Float:f, tr = create_tr2()
	for (new gx = 0; gx < 5; gx++)
		for (new gy = 0; gy < 5; gy++)
		{
			a[0] = lo[0] + 3.0 + (hi[0] - lo[0] - 6.0) * gx / 4.0
			a[1] = lo[1] + 3.0 + (hi[1] - lo[1] - 6.0) * gy / 4.0
			a[2] = hi[2] + 8.0
			b[0] = a[0]; b[1] = a[1]; b[2] = hi[2] - 6.0
			engfunc(EngFunc_TraceModel, a, b, HULL_POINT, ent, tr)
			get_tr2(tr, TR_flFraction, f)
			if (f < 1.0)
				hits++
		}
	free_tr2(tr)
	return hits >= 23
}

bool:tw_same(a, b)
{
	for (new j = 0; j < 3; j++)
		if (floatabs(g_TwSz[a][j] - g_TwSz[b][j]) > 3.0)
			return false
	return floatabs(g_TwPit[a][0] - g_TwPit[b][0]) <= 6.0 && floatabs(g_TwPit[a][1] - g_TwPit[b][1]) <= 6.0
}

// How many free blocks are like block a (taken ones aside)
tw_count(a, const bool:taken[])
{
	new n
	for (new b = 0; b < g_TwN; b++)
		if (!taken[b] && tw_same(a, b))
			n++
	return n
}

// A box clear of the world and the map's blocks (looked at with a crouching player's box over it)
bool:tw_clear(const Float:lo[3], const Float:hi[3])
{
	new Float:p[3], Float:f
	for (new Float:x = lo[0] + 16.0; x <= hi[0] - 15.0; x += 30.0)
		for (new Float:y = lo[1] + 16.0; y <= hi[1] - 15.0; y += 30.0)
			for (new Float:z = lo[2] + 18.5; z <= hi[2] - 17.5; z += 34.0)
			{
				p[0] = x; p[1] = y; p[2] = z
				if (!sf_hull(p, p, f))
				{
					if (!g_TwWhy[1])
					{
						engfunc(EngFunc_TraceHull, p, p, IGNORE_MONSTERS, HULL_HEAD, 0, 0)
						new hit = get_tr2(0, TR_pHit), cls[32]
						if (hit > 0)
							pev(hit, pev_classname, cls, charsmax(cls))
						log_amx("[botbuild] tower room: at %.0f %.0f %.0f %s (%d)", p[0], p[1], p[2], hit > 0 ? cls : "the world", hit)
					}
					return false
				}
			}
	return true
}

// The floor under a box's footprint is level at z (each corner and the middle within 6)
bool:tw_floor(const Float:lo[3], const Float:hi[3], &Float:z, bool:adjust = false)
{
	new Float:a[3], Float:b[3], Float:f
	// (the platform: built from the highest of its floor's corners, 40 over to 80 under the base's)
	if (adjust)
	{
		new Float:top = -99999.0
		for (new c = 0; c < 5; c++)
		{
			a[0] = c == 4 ? (lo[0] + hi[0]) * 0.5 : (c & 1) ? hi[0] - 4.0 : lo[0] + 4.0
			a[1] = c == 4 ? (lo[1] + hi[1]) * 0.5 : (c & 2) ? hi[1] - 4.0 : lo[1] + 4.0
			a[2] = z + 40.0
			vec_copy(a, b)
			b[2] = z - 80.0
			engfunc(EngFunc_TraceLine, a, b, IGNORE_MONSTERS, 0, 0)
			get_tr2(0, TR_flFraction, f)
			if (f < 1.0 && !get_tr2(0, TR_StartSolid))
				top = floatmax(top, a[2] - 120.0 * f)
		}
		// (a floor a little off the base's: inferno's bases are on streets that rise and fall - the way up is checked
		// from where the builders are, tw_path_ok)
		if (top > -99999.0)
			z = top
	}
	for (new c = 0; c < 5; c++)
	{
		a[0] = c == 4 ? (lo[0] + hi[0]) * 0.5 : (c & 1) ? hi[0] - 4.0 : lo[0] + 4.0
		a[1] = c == 4 ? (lo[1] + hi[1]) * 0.5 : (c & 2) ? hi[1] - 4.0 : lo[1] + 4.0
		a[2] = z + 30.0
		vec_copy(a, b)
		b[2] = z - 60.0
		engfunc(EngFunc_TraceLine, a, b, IGNORE_MONSTERS, 0, 0)
		get_tr2(0, TR_flFraction, f)
		// (a little lower is all right - blocks stay where they're put, and the stair's first step is that much higher: still
		// a jump; higher, the bottom blocks would be in the floor. inferno's streets were 7 off level everywhere)
		new Float:dz = a[2] - 90.0 * f - z
		if (f >= 1.0 || dz > 6.0 || dz < -36.0)
		{
			if (!g_TwWhy[0] && !g_TwWhy[1])
				log_amx("[botbuild] tower floor: at %.0f %.0f the floor is %.0f, not %.0f (%s)", a[0], a[1], a[2] - 90.0 * f, z, f >= 1.0 ? "none within 60" : get_tr2(0, TR_StartSolid) ? "started in something" : "another height")
			return false
		}
	}
	return true
}

// One more block for the tower record: the nearest free one like type block a, at center c
bool:tw_put(i, a, bool:taken[], const Float:c[3])
{
	new best = -1, Float:bd = 999999.0
	for (new b = 0; b < g_TwN; b++)
		if (!taken[b] && tw_same(a, b))
		{
			new Float:d = get_distance_f(g_TwC[b], c)
			if (d < bd)
			{
				bd = d
				best = b
			}
		}
	if (best < 0 || g_SbBN[i] >= SB_BLK)
		return false
	taken[best] = true
	new t = g_SbBN[i]++
	g_SbM[i][t] = g_SbS[i][t] = sb_model(g_TwE[best])
	vec_copy(c, g_SbAt[i][t])
	vec_copy(g_TwSz[best], g_SbSz[i][t])
	return true
}

tw_add(i, const Float:p[3], f)
{
	new n = g_SbPN[i]
	if (n >= SB_PATH)
		return
	vec_copy(p, g_SbP[i][n])
	g_SbPF[i][n] = f
	g_SbPN[i]++
}

// A jump from feet z0 at a to feet z1 at b (b on its top): up in the air, over, down
tw_jump(i, const Float:a[3], const Float:b[3], Float:z0, Float:z1)
{
	// (feet up: a jump lifts them 45, tucked in the air 18 more - over 44 it's crouched from the top of the jump on,
	// its origin 18 over its feet then, not 36)
	static const Float:UP[] = { 12.0, 22.5, 31.0, 37.5, 42.0, 45.0 }
	new bool:tuck = z1 - z0 > 44.0
	new Float:p[3], Float:peak = floatmax(z0, z1) + (tuck ? 4.0 : 8.0)
	for (new u = 0; u < sizeof UP; u++)
	{
		new Float:t = (u + 1.0) / (sizeof UP + 2.0)
		p[0] = a[0] + (b[0] - a[0]) * t * 0.5
		p[1] = a[1] + (b[1] - a[1]) * t * 0.5
		if (tuck && u >= 3)
		{
			p[2] = floatmin(z0 + UP[u] + 18.0 * (u - 2) / 3.0, peak) + 18.5
			tw_add(i, p, 1)
		}
		else
		{
			p[2] = floatmin(z0 + UP[u], peak) + 36.5
			tw_add(i, p, 0)
		}
	}
	for (new u = 1; u <= 3; u++)
	{
		new Float:t = 0.5 + u / 6.0
		p[0] = a[0] + (b[0] - a[0]) * t
		p[1] = a[1] + (b[1] - a[1]) * t
		p[2] = peak + (tuck ? 18.5 : 36.5)
		tw_add(i, p, tuck ? 1 : 0)
	}
	vec_copy(b, p)
	p[2] = z1 + 36.5
	tw_add(i, p, 6)
}

tw_walk(i, const Float:a[3], const Float:b[3], Float:z)
{
	new Float:l = dist2d(a, b), Float:p[3]
	for (new Float:t = 0.0; t < l; t += 11.0)
	{
		p[0] = a[0] + (b[0] - a[0]) * t / l
		p[1] = a[1] + (b[1] - a[1]) * t / l
		p[2] = z + 36.5
		tw_add(i, p, 6)
	}
}

// Every step of path i a standing player gets along
bool:tw_path_ok(i)
{
	new Float:f
	for (new w = 1; w < g_SbPN[i]; w++)
	{
		// (crouched to standing or back: each point on its own)
		new bool:d0 = (g_SbPF[i][w - 1] & 1) != 0, bool:d1 = (g_SbPF[i][w] & 1) != 0
		if (d0 != d1)
		{
			if (!sf_hull(g_SbP[i][w], g_SbP[i][w], f, d1 ? HULL_HEAD : HULL_HUMAN))
				return false
			continue
		}
		if (!sf_hull(g_SbP[i][w - 1], g_SbP[i][w], f, d1 ? HULL_HEAD : HULL_HUMAN) || f < 1.0)
			return false
	}
	return g_SbPN[i] >= 4
}

// The tower for base k this round, as saved base TW_I (false: no room, no blocks for one here)
// A tower at one of the bases (first the one drawn): the biggest top first wherever it fits, then smaller - but never a
// top with fewer spots than builders (street's 116 by 106 top for 8: piled on it, the brain set them off the edge).
// The base it's at (-1 none)
tw_plan(const ks[], nk, nb)
{
	tw_collect()
	arrayset(g_TwWhy, 0, sizeof g_TwWhy)
	g_TwKinds = g_TwFew = 0
	g_TwNeed = nb
	static const Float:SIDES[] = { 170.0, 128.0, 100.0 }
	new Float:want = nb <= 3 ? 100.0 : nb <= 5 ? 128.0 : 170.0
	for (new t = 0; t < sizeof SIDES; t++)
		for (new j = 0; j < nk; j++)
			if (SIDES[t] <= want + 1.0 && tw_plan_side(ks[j], SIDES[t]))
				return ks[j]
	log_amx("[botbuild] no tower (%d owned at the build's start, the last by %d)", g_TwOwned, g_TwOwner)
	// (the free blocks' kinds, for the log)
	new txt[512], n
	for (new p = 0; p < g_TwN && n < 480; p++)
	{
		new bool:seen
		for (new q = 0; q < p && !seen; q++)
			seen = tw_same(p, q)
		if (seen)
			continue
		static bool:none[MAX_BLK]
		n += formatex(txt[n], charsmax(txt) - n, " %.0fx%.0fx%.0f(%.0fx%.0f):%d", g_TwSz[p][0], g_TwSz[p][1], g_TwSz[p][2], g_TwPit[p][0], g_TwPit[p][1], tw_count(p, none))
	}
	log_amx("[botbuild] no tower: free kinds%s", txt)
	if (g_TwOwnedEnt)
		set_task(2.0, "tw_owner_later", 48790)
	log_amx("[botbuild] no tower (%d builders, %d free blocks, %d platform-and-stair kinds tried at %d bases; floor %d, in the way %d, stair %d, foot %d, blocks %d, way %d, too few spots %d)",
		nb, g_TwN, g_TwKinds, nk, g_TwWhy[0], g_TwWhy[1], g_TwWhy[2], g_TwWhy[3], g_TwWhy[4], g_TwWhy[5], g_TwFew)
	return -1
}

bool:tw_plan_side(k, Float:side)
{
	static bool:taken[MAX_BLK]
	new Float:z = g_Center[k][2]
	static const DX[] = { 1, -1, 0, 0 }, DY[] = { 0, 0, 1, -1 }
	// the platform's blocks: the kind that takes fewest with a stair from another kind, nearest to here
	for (new p = 0; p < g_TwN; p++)
	{
		new bool:seen
		for (new q = 0; q < p && !seen; q++)
			seen = tw_same(p, q)
		if (seen || g_TwSz[p][2] < 32.0)
			continue
		new layers = floatround(TW_TOP_LO / g_TwSz[p][2], floatround_ceil)
		new Float:top = layers * g_TwSz[p][2]
		if (top > TW_TOP_HI)
			continue
		new cols = floatround(side / g_TwPit[p][0], floatround_ceil), rows = floatround(side / g_TwPit[p][1], floatround_ceil)
		new need = cols * rows * layers
		if (need > TW_MAXB - 3 || need > g_TwN)
			continue
		arrayset(taken, false, MAX_BLK)
		if (tw_count(p, taken) < need)
			continue
		for (new s = 0; s < g_TwN; s++)
		{
			new bool:seen2
			for (new q = 0; q < s && !seen2; q++)
				seen2 = tw_same(s, q)
			if (seen2 || g_TwSz[s][2] > TW_RISE || g_TwSz[s][2] < 16.0 || g_TwSz[s][0] < 32.0 || g_TwSz[s][1] < 32.0 || g_TwSz[s][0] > 96.0 || g_TwSz[s][1] > 96.0)
				continue
			// (a stair's blocks solid across their whole box: a tread narrower than its box - aztec's small round blocks -
			// let a zombie that came down on its edge fall through to the floor, 1 in 3 jumps up the stair)
			if (g_TwPit[s][0] < g_TwSz[s][0] - 4.0 || g_TwPit[s][1] < g_TwSz[s][1] - 4.0)
				continue
			new steps = floatround(top / g_TwSz[s][2], floatround_ceil) - 1
			// (a stair one step taller than the top when that overtops it by a little: off its last step onto the top is a
			// step down, no jump. The last jump up onto a top - 28 onto aztec's chamfered 130s - from a tread with no
			// room for a run was missed 49 times in 58, nobody shooting)
			if (steps >= 1 && (steps + 1) * g_TwSz[s][2] - top <= 12.0)
				steps++
			if (steps < 1 || top - steps * g_TwSz[s][2] > TW_RISE)
				continue
			new sneed = steps * (steps + 1) / 2
			if (need + sneed > TW_MAXB || (tw_same(p, s) ? tw_count(p, taken) < need + sneed : tw_count(s, taken) < sneed))
				continue
			// where: the base's middle and round it out to 160, nearest first, the stair out of each side
			g_TwKinds++
			for (new r = 0; r <= 4; r++)
				for (new o = 0; o < 81; o++)
				{
					new ox = o % 9 - 4, oy = o / 9 - 4
					if (max(abs(ox), abs(oy)) != r)
						continue
					for (new d = 0; d < 4; d++)
						if (tw_try(k, p, s, cols, rows, layers, steps, z, ox * 40.0, oy * 40.0, DX[d], DY[d], taken))
							return true
				}
		}
	}
	return false
}

bool:tw_try(k, p, s, cols, rows, layers, steps, Float:z, Float:ox, Float:oy, idx, idy, bool:taken[])
{
	new Float:dx = float(idx), Float:dy = float(idy)
	new i = TW_I, Float:lo[3], Float:hi[3], Float:c[3]
	new Float:w = cols * g_TwPit[p][0], Float:l = rows * g_TwPit[p][1], Float:top = layers * g_TwSz[p][2]
	new Float:cx = g_Center[k][0] + ox, Float:cy = g_Center[k][1] + oy
	lo[0] = cx - w * 0.5; lo[1] = cy - l * 0.5; lo[2] = z
	hi[0] = cx + w * 0.5; hi[1] = cy + l * 0.5; hi[2] = z + top + 80.0
	if (!tw_floor(lo, hi, z, true))
	{
		g_TwWhy[0]++
		return false
	}
	lo[2] = z
	hi[2] = z + top + 80.0
	if (!tw_clear(lo, hi))
	{
		g_TwWhy[1]++
		return false
	}
	// the stair: one block wide, out from the middle of a side, the highest next to the platform
	new Float:sl = idx ? g_TwSz[s][0] : g_TwSz[s][1], Float:sw = idx ? g_TwSz[s][1] : g_TwSz[s][0], Float:sh = g_TwSz[s][2]
	// (a step over a plain jump's worth - a crouch-jump's - wants a tread a run fits on: on street's 56 crates a crate's
	// length long, builders stood at the top's face and jumped from a stand, 60 up, and came back down. People build such a
	// stair with long treads, or lower steps)
	if ((sh > 46.0 || top - steps * sh > 46.0) && sl < 64.0)
	{
		g_TwWhy[5]++
		return false
	}
	new Float:edge = idx ? w * 0.5 : l * 0.5
	new Float:slo[3], Float:shi[3]
	for (new j = 1; j <= steps; j++)
	{
		new Float:along = edge + (steps - j) * sl + sl * 0.5
		c[0] = cx + dx * along; c[1] = cy + dy * along
		slo[0] = c[0] - (idx ? sl : sw) * 0.5; slo[1] = c[1] - (idx ? sw : sl) * 0.5; slo[2] = z
		shi[0] = c[0] + (idx ? sl : sw) * 0.5; shi[1] = c[1] + (idx ? sw : sl) * 0.5; shi[2] = z + j * sh + 80.0
		if (!tw_floor(slo, shi, z) || !tw_clear(slo, shi))
		{
			g_TwWhy[2]++
			return false
		}
	}
	// (room to walk up to it, and round the foot)
	new Float:outer = edge + steps * sl
	c[0] = cx + dx * (outer + 48.0); c[1] = cy + dy * (outer + 48.0); c[2] = z + 37.0
	new Float:f
	if (!sf_hull(c, c, f, HULL_HUMAN))
	{
		g_TwWhy[3]++
		return false
	}
	// the record
	arrayset(taken, false, MAX_BLK)
	g_SbBN[i] = 0
	for (new L = 0; L < layers; L++)
		for (new a = 0; a < cols; a++)
			for (new b = 0; b < rows; b++)
			{
				c[0] = lo[0] + (a + 0.5) * g_TwPit[p][0]
				c[1] = lo[1] + (b + 0.5) * g_TwPit[p][1]
				c[2] = z + (L + 0.5) * g_TwSz[p][2]
				if (!tw_put(i, p, taken, c))
				{
					g_TwWhy[4]++
					return false
				}
			}
	g_TwStairFrom = g_SbBN[i]
	for (new j = 1; j <= steps; j++)
	{
		new Float:along = edge + (steps - j) * sl + sl * 0.5
		for (new L = 0; L < j; L++)
		{
			c[0] = cx + dx * along; c[1] = cy + dy * along; c[2] = z + (L + 0.5) * sh
			if (!tw_put(i, s, taken, c))
			{
				g_TwWhy[4]++
				return false
			}
		}
	}
	// the way up: to the stair's foot, each step jumped, across the top to the middle
	g_SbPN[i] = 0
	new Float:a[3], Float:b[3], Float:feet = z
	a[0] = cx + dx * (outer + 70.0); a[1] = cy + dy * (outer + 70.0)
	b[0] = cx + dx * (outer + 14.0); b[1] = cy + dy * (outer + 14.0)
	tw_walk(i, a, b, z)
	for (new j = 1; j <= steps; j++)
	{
		new Float:along = edge + (steps - j) * sl + sl * 0.5
		vec_copy(b, a)
		b[0] = cx + dx * along; b[1] = cy + dy * along
		tw_jump(i, a, b, feet, z + j * sh)
		feet = z + j * sh
	}
	vec_copy(b, a)
	b[0] = cx + dx * (edge - 26.0); b[1] = cy + dy * (edge - 26.0)
	if (feet >= z + top - 1.0)
		tw_walk(i, a, b, z + top)
	else
		tw_jump(i, a, b, feet, z + top)
	// (a step in from the edge and no further: from there each goes to its own spot on top, tw_cells)
	vec_copy(b, a)
	b[0] = cx + dx * (edge - 40.0); b[1] = cy + dy * (edge - 40.0)
	tw_walk(i, a, b, z + top)
	if (!tw_path_ok(i))
	{
		g_TwWhy[5]++
		g_SbPN[i] = 0
		return false
	}
	// what the rest of the saved bases' code reads
	copy(g_SbName[i], SB_NAME - 1, "tower")
	g_SbOurs[i] = true
	g_SbGone[i] = g_SbPlay[i] = false
	g_SbIn[i][0] = cx; g_SbIn[i][1] = cy; g_SbIn[i][2] = z + top
	g_SbRoom[i] = true
	// (on top is anywhere a player stands on it - his middle up to half his width past its edge: one at the stair's head, on
	// the top's edge, was "out", sent round again, and walked off)
	// (and only on its level: a player's middle stood on the top is 18 over it crouched, 36 standing - from 24 under it the
	// stair's last step, beside the top, counted as on it once the edge did)
	g_SbLo[i][0] = lo[0] - 10.0; g_SbLo[i][1] = lo[1] - 10.0; g_SbLo[i][2] = z + top + 10.0
	g_SbHi[i][0] = hi[0] + 10.0; g_SbHi[i][1] = hi[1] + 10.0; g_SbHi[i][2] = z + top + 60.0
	g_SbWayN[i] = 0
	g_SbOpN[i] = 1
	g_SbOp[i][0][0] = cx + dx * edge; g_SbOp[i][0][1] = cy + dy * edge; g_SbOp[i][0][2] = z + top
	g_SbAx[i][0] = idx ? 1 : 0
	g_SbDir[i][0] = idx ? -idx : -idy
	g_SbHalf[i][0] = sw * 0.5
	g_SbSeal[i][0] = 46.0
	g_TwTop = z + top
	g_TwFloor = z
	tw_cells(i, b)
	if (g_TwCellN < g_TwNeed)
	{
		g_TwFew++
		g_SbPN[i] = 0
		return false
	}
	tw_boost_plan(cx, cy, w, l, z, top, idx, idy)
	log_amx("[botbuild] base %d this round: a tower, %.0f high, %.0f by %.0f (%d blocks, %d steps of %.0f; platform blocks %.0fx%.0f solid %.0fx%.0f, steps %.0fx%.0f solid %.0fx%.0f)%s",
		k, top, w, l, g_SbBN[i], steps, sh, g_TwSz[p][0], g_TwSz[p][1], g_TwPit[p][0], g_TwPit[p][1], g_TwSz[s][0], g_TwSz[s][1], g_TwPit[s][0], g_TwPit[s][1],
		g_TwBoostOk ? "" : ", no side to boost up")
	return true
}

// Where a zombie stands to boost another up: by the middle of a side with no stair, room round it
tw_boost_plan(Float:cx, Float:cy, Float:w, Float:l, Float:z, Float:top, sdx, sdy)
{
	static const DX[] = { 1, -1, 0, 0 }, DY[] = { 0, 0, 1, -1 }
	new i = TW_B, Float:f, Float:at[3], Float:p[3]
	g_TwBoostOk = false
	g_SbPN[i] = 0
	if (top > TW_BOOST_HI)
		return
	for (new d = 0; d < 4 && !g_TwBoostOk; d++)
	{
		if (DX[d] == sdx && DY[d] == sdy)
			continue
		new Float:fx = float(DX[d]), Float:fy = float(DY[d])
		new Float:edge = DX[d] ? w * 0.5 : l * 0.5
		at[0] = cx + fx * (edge + 17.0); at[1] = cy + fy * (edge + 17.0); at[2] = z + 37.0
		vec_copy(at, p)
		p[0] += fx * 60.0; p[1] += fy * 60.0
		if (!sf_hull(at, at, f, HULL_HUMAN) || !sf_hull(at, p, f, HULL_HUMAN) || f < 1.0)
			continue
		// the way: up to it, onto its head, up onto the top
		g_SbPN[i] = 0
		new Float:a[3], Float:b[3]
		a[0] = at[0] + fx * 70.0; a[1] = at[1] + fy * 70.0
		b[0] = at[0] + fx * 30.0; b[1] = at[1] + fy * 30.0
		tw_walk(i, a, b, z)
		vec_copy(b, a)
		b[0] = at[0]; b[1] = at[1]
		// (onto its head while it's crouched, 36 up - no jump reaches a standing player's head; then it stands, 72 up,
		// as people boost: sb_rp_keys waits on it for that, tw_helper_cmd stands it up)
		tw_jump(i, a, b, z, z + 36.0)
		new Float:up[3]
		vec_copy(b, up)
		up[2] = z + 72.0 + 36.5
		tw_add(i, up, 2)
		vec_copy(b, a)
		b[0] = cx + fx * (edge - 26.0); b[1] = cy + fy * (edge - 26.0)
		tw_jump(i, a, b, z + 72.0, z + top)
		if (!tw_path_ok(i))
		{
			g_SbPN[i] = 0
			continue
		}
		vec_copy(at, g_TwBoost)
		g_TwBoost[2] = z
		for (new j = 0; j < 3; j++)
		{
			g_SbLo[i][j] = g_SbLo[TW_I][j]
			g_SbHi[i][j] = g_SbHi[TW_I][j]
		}
		g_SbRoom[i] = true
		g_TwBoostOk = true
	}
}

// The round's start: no tower yet
tw_reset()
{
	g_TwCellN = 0
	arrayset(g_TwCellOf, -1, sizeof g_TwCellOf)
	arrayset(g_TwWalk, false, sizeof g_TwWalk)
	arrayset(g_TwRetry, 0, sizeof g_TwRetry)
	g_TwSlot = -1
	g_TwHelper = 0
	g_TwFalls = 0
	g_SbBN[TW_I] = g_SbPN[TW_I] = g_SbPN[TW_B] = 0
	g_SbOpN[TW_I] = 0
	arrayset(g_TwOn, false, sizeof g_TwOn)
}

// The zombies at a tower, twice a second in the fight: one at the foot of a side stands still for another
// to jump on, and that one goes up by its head (the boost's way, a try as the stair's)
tw_tick(Float:now)
{
	if (g_TwSlot < 0 || g_TwSlot >= g_ActN || !(bb_game() || bb_prep()))
		return
	if (!bb_game())
		return
	tw_falls(now)
	if (!g_TwBoostOk || g_SbPN[TW_B] < 4)
		return
	new Float:p[3]
	// (the helper: the nearest zombie about, sent to stand there)
	if (g_TwHelper && (!is_user_alive(g_TwHelper) || get_user_team(g_TwHelper) != USER_ZOMBIE || g_RpBase[g_TwHelper] >= 0 || now > g_TwHelperAt + 25.0))
		g_TwHelper = 0
	if (!g_TwHelper)
	{
		new Float:bd = 500.0
		for (new z = 1; z <= MaxClients; z++)
		{
			if (!is_user_alive(z) || !is_user_bot(z) || get_user_team(z) != USER_ZOMBIE || g_RpBase[z] >= 0)
				continue
			pev(z, pev_origin, p)
			new Float:d = dist2d(p, g_TwBoost)
			if (d < bd)
			{
				bd = d
				g_TwHelper = z
			}
		}
		if (!g_TwHelper)
			return
		g_TwHelperAt = now
		dbg("tower: zombie %d goes to stand for a boost", g_TwHelper)
	}
	server_cmd("ls_mode goal %d go_hold %.0f %.0f %.0f 0 95 3 8", g_TwHelper, g_TwBoost[0], g_TwBoost[1], g_TwBoost[2])
	g_ZUntil[g_TwHelper] = floatmax(g_ZUntil[g_TwHelper], now + 2.0)
	pev(g_TwHelper, pev_origin, p)
	new Float:v[3]
	pev(g_TwHelper, pev_velocity, v)
	if (dist2d(p, g_TwBoost) > 14.0 || !(pev(g_TwHelper, pev_flags) & FL_ONGROUND) || !(pev(g_TwHelper, pev_flags) & FL_DUCKING)
		|| floatsqroot(v[0] * v[0] + v[1] * v[1]) > 30.0)
	{
		if (get_pcvar_num(g_pDebug) >= 2)
			dbg("tower: helper %d not ready: %.0f from its spot, ground %d, ducked %d, speed %.0f", g_TwHelper, dist2d(p, g_TwBoost), (pev(g_TwHelper, pev_flags) & FL_ONGROUND) != 0,
				(pev(g_TwHelper, pev_flags) & FL_DUCKING) != 0, floatsqroot(v[0] * v[0] + v[1] * v[1]))
		return
	}
	// (a climber: another zombie close by, its turn)
	if (sb_taken(g_TwSlot))
		return
	for (new z = 1; z <= MaxClients; z++)
	{
		if (z == g_TwHelper || !is_user_alive(z) || !is_user_bot(z) || get_user_team(z) != USER_ZOMBIE || g_RpBase[z] >= 0 || now < g_RpNext[z])
			continue
		pev(z, pev_origin, p)
		if (dist2d(p, g_SbP[TW_B][0]) > 90.0 || !(pev(z, pev_flags) & FL_ONGROUND))
			continue
		tw_replay(z, g_TwSlot, TW_B, tw_chance(z))
		dbg("tower: zombie %d goes up on %d's head", z, g_TwHelper)
		return
	}
	// (one more to where a climber starts, when nobody's there yet: the rest keep to the stair. Sending one in four of
	// those about every half second took aztec's zombies off its stair - 7 up it against 15 boosted, few tries at it)
	for (new z = 1; z <= MaxClients; z++)
	{
		if (z == g_TwHelper || !is_user_alive(z) || get_user_team(z) != USER_ZOMBIE)
			continue
		pev(z, pev_origin, p)
		if (dist2d(p, g_SbP[TW_B][0]) < 90.0)
			return
	}
	for (new z = 1; z <= MaxClients; z++)
	{
		if (z == g_TwHelper || !is_user_alive(z) || !is_user_bot(z) || get_user_team(z) != USER_ZOMBIE || g_RpBase[z] >= 0)
			continue
		pev(z, pev_origin, p)
		if (dist2d(p, g_TwBoost) < 300.0)
		{
			server_cmd("ls_mode goal %d go_hold %.0f %.0f %.0f 0 80 4 40", z, g_SbP[TW_B][0][0], g_SbP[TW_B][0][1], g_TwFloor)
			g_ZUntil[z] = floatmax(g_ZUntil[z], now + 3.0)
			return
		}
	}
}

// A zombie's chance up a tower (its stair or a boost): the balance's tries, as a hard door's, and more - a stair's steps
// take no knack, only getting past the builders' shots
tw_chance(id)
{
	return min(95, 55 + get_pcvar_num(g_pZTry) + bot_skill(id) * 6)
}

// Builders that drop off the top in the fight without being killed off it (the log)
// Whether every block of the tower's stair is there (Base Builder takes a dead builder's blocks away)
tw_stair_whole()
{
	new i = sb_idx(g_TwSlot)
	if (g_TwSlot < 0 || i < 0)
		return 0
	for (new t = g_TwStairFrom; t < g_SbBN[i]; t++)
		if (!sb_placed(g_TwSlot, t))
			return 0
	return 1
}

tw_falls(Float:now)
{
	// (debug 3: each tower block still solid where a player stands on it, every 3 s in the fight - one turned up not
	// there to a zombie on the stair mid-fight)
	static Float:probeAt
	if (get_pcvar_num(g_pDebug) >= 3 && bb_game() && now >= probeAt && g_TwSlot >= 0)
	{
		probeAt = now + 3.0
		new i = sb_idx(g_TwSlot)
		for (new t = 0; i >= 0 && t < g_SbBN[i]; t++)
		{
			new b = g_SbB[g_TwSlot][t]
			if (b < 0 || !pev_valid(g_BEnt[b]))
				continue
			new e = g_BEnt[b], Float:lo[3], Float:hi[3], Float:a[3], Float:c[3], Float:f, Float:tm
			pev(e, pev_absmin, lo)
			pev(e, pev_absmax, hi)
			a[0] = (lo[0] + hi[0]) * 0.5; a[1] = (lo[1] + hi[1]) * 0.5; a[2] = hi[2] + 40.0
			c[0] = a[0]; c[1] = a[1]; c[2] = hi[2] + 20.0
			engfunc(EngFunc_TraceHull, a, c, IGNORE_MONSTERS, HULL_HUMAN, 0, 0)
			get_tr2(0, TR_flFraction, f)
			new hit = get_tr2(0, TR_pHit), tr = create_tr2()
			engfunc(EngFunc_TraceModel, a, c, HULL_HUMAN, e, tr)
			get_tr2(tr, TR_flFraction, tm)
			free_tr2(tr)
			// (the world's trace misses it where its own model says it's there: unlinked from the world's solid list)
			if (f >= 1.0 && tm < 1.0 && hit != e)
			{
				// (and through its middle sideways, at mid height, by the world: does it stop there)
				new Float:m0[3], Float:m1[3], Float:fm
				m0[0] = lo[0] - 20.0; m0[1] = (lo[1] + hi[1]) * 0.5; m0[2] = (lo[2] + hi[2]) * 0.5
				m1[0] = hi[0] + 20.0; m1[1] = m0[1]; m1[2] = m0[2]
				engfunc(EngFunc_TraceLine, m0, m1, IGNORE_MONSTERS, 0, 0)
				get_tr2(0, TR_flFraction, fm)
				log_amx("[botbuild] tower block %d (ent %d) in the fight: its model's there but the world's trace %s (solid %d, movetype %d, owner %d, mover %d, state %d); a line through its middle %s (%d)",
					t, e, f >= 1.0 ? "goes through" : "hits something else", pev(e, pev_solid), pev(e, pev_movetype), pev(e, pev_iuser1), pev(e, pev_iuser3), g_BState[b],
					fm < 1.0 ? "stops" : "goes through", get_tr2(0, TR_pHit))
			}
		}
	}
	new Float:p[3]
	for (new id = 1; id <= MaxClients; id++)
	{
		if (!is_user_alive(id) || !human_bot(id) || g_BotBase[id] != g_TwSlot)
		{
			g_TwOn[id] = false
			continue
		}
		pev(id, pev_origin, p)
		// (on it, or still up after it - its edge, the stair's top: where it was last up counts, not the last tick in
		// the top's box, a minute before)
		if (sb_in(TW_I, p) || (g_TwOn[id] && p[2] >= g_TwFloor + 60.0))
		{
			new Float:v[3]
			pev(id, pev_velocity, v)
			g_TwOn[id] = true
			g_TwOnAt[id] = now
			g_TwOnSt[id] = botnav_status(id)
			pev(id, pev_health, g_TwOnHp[id])
			g_TwOnV[id] = floatsqroot(v[0] * v[0] + v[1] * v[1])
			// (the nearest zombie then: one on the top with it, a push)
			g_TwOnZ[id] = 9999.0
			for (new z = 1; z <= MaxClients; z++)
				if (is_user_alive(z) && get_user_team(z) == USER_ZOMBIE)
				{
					new Float:q[3]
					pev(z, pev_origin, q)
					g_TwOnZ[id] = floatmin(g_TwOnZ[id], get_distance_f(p, q))
				}
		}
		// (down on the floor: one on the stair's top steps is coming or going, not fallen)
		else if (g_TwOn[id] && p[2] < g_TwFloor + 60.0 && (pev(id, pev_flags) & FL_ONGROUND))
		{
			// (before the fight a builder goes down the stair for blocks: not a fall)
			if (!bb_game())
			{
				g_TwOn[id] = false
				continue
			}
			g_TwOn[id] = false
			g_TwFalls++
			// (hit as it went: a zombie's knife or a shot knocks a player back - knocked off)
			new Float:hp
			pev(id, pev_health, hp)
			log_amx("[botbuild] tower: builder %d fell off at %.0f %.0f %.0f (%d this round; on top %.1f s before: held %d, moving %.0f, nearest zombie %.0f, way %d, hurt %.0f) - %s",
				id, p[0], p[1], p[2], g_TwFalls, now - g_TwOnAt[id], g_TwOnSt[id] == BN_HOLD, g_TwOnV[id], g_TwOnZ[id], g_RpBase[id], g_TwOnHp[id] - hp,
				g_TwOnHp[id] - hp > 0.5 ? "knocked off" : g_TwOnZ[id] < 150.0 ? "a zombie by it" : "by itself")
		}
	}
}

// sb_replay on another of the slot's ways (the boost's)
tw_replay(id, s, i, chance)
{
	sb_rp_start(id, s, i, chance)
	g_RpTries[s][0]++
}

// The builders on top stay there: held still (they turn and shoot), as people on a tower stand - the brain walked
// them off its edge to the mesh's floor below the moment the fight started (aztec: 9 off in the first 25 s)
tw_hold()
{
	static Float:last[33][3], bool:seen[33]
	new Float:p[3]
	for (new id = 1; id <= MaxClients; id++)
	{
		if (!is_user_alive(id) || !human_bot(id) || g_BotBase[id] != g_TwSlot || g_RpBase[id] >= 0)
		{
			seen[id] = false
			continue
		}
		pev(id, pev_origin, p)
		// (the log: put somewhere else in a tick, not walked - the brain's "out of a stack", a teleport)
		if (seen[id] && sb_in(TW_I, last[id]) && get_distance_f(p, last[id]) > 40.0)
		{
			new Float:q[3], Float:nd = 9999.0, nb
			for (new o = 1; o <= MaxClients; o++)
				if (o != id && is_user_alive(o))
				{
					pev(o, pev_origin, q)
					if (get_distance_f(last[id], q) < nd)
					{
						nd = get_distance_f(last[id], q)
						nb = o
					}
				}
			log_amx("[botbuild] tower: builder %d put %.0f away in a tick, from %.0f %.0f %.0f to %.0f %.0f %.0f (held %d, walking %d; nearest player %d at %.0f, solid %d)",
				id, get_distance_f(p, last[id]), last[id][0], last[id][1], last[id][2], p[0], p[1], p[2], botnav_status(id) == BN_HOLD, g_TwWalk[id], nb, nd,
				nb ? pev(nb, pev_solid) : 0)
		}
		vec_copy(p, last[id])
		seen[id] = true
		if (!sb_in(TW_I, p) || !(pev(id, pev_flags) & FL_ONGROUND))
			continue
		new c = tw_cell(id, p)
		if (c >= 0 && dist2d(p, g_TwCell[c]) > 10.0 && get_gametime() < g_TwWalkUntil[id])
		{
			if (!g_TwWalk[id])
			{
				botnav_stop(id)
				g_TwWalk[id] = true
			}
			continue
		}
		g_TwWalk[id] = false
		// (never held in the stair head's lane - the next one up jumped into it and stopped on the top step, 9 times in 10
		// rounds: another spot, and the time to walk to it)
		if (tw_in_lane(p) && g_TwRetry[id] < 6)
		{
			g_TwRetry[id]++
			g_TwCellOf[id] = -1
			g_TwWalkUntil[id] = get_gametime() + 3.0
			if (botnav_status(id) == BN_HOLD)
				botnav_stop(id)
			continue
		}
		if (botnav_status(id) != BN_HOLD)
		{
			// (not held on top of another: two held in one place, the brain set one aside, off the edge - its walk
			// ran out where another stood. Another spot, twice; then held there, still not solid till the fight)
			if (tw_crowded(id, p) && g_TwRetry[id] < 2)
			{
				g_TwRetry[id]++
				g_TwCellOf[id] = -1
				continue
			}
			botnav_hold(id, 0)
		}
	}
}

// Within 40 of the stair's last stretch on top - its head, where the next one up comes over the edge
bool:tw_in_lane(const Float:p[3])
{
	new n = g_SbPN[TW_I]
	for (new w = max(0, n - 16); w < n; w++)
		if (dist2d(p, g_SbP[TW_I][w]) < 40.0 && g_SbP[TW_I][w][2] > g_TwTop - 40.0)
			return true
	return false
}

// Somebody else stands where this one is
bool:tw_crowded(id, const Float:p[3])
{
	new Float:q[3]
	for (new o = 1; o <= MaxClients; o++)
		if (o != id && is_user_alive(o))
		{
			pev(o, pev_origin, q)
			if (dist2d(p, q) < 30.0 && floatabs(p[2] - q[2]) < 60.0)
				return true
		}
	return false
}

// The spots on top: a grid a player's room apart, 20 in from the edges, none where the way comes up
tw_cells(i, const Float:land[3])
{
	g_TwCellN = 0
	// (32 apart: shoulder to shoulder, the brain's "in another" takes them 24 or closer)
	for (new Float:x = g_SbLo[i][0] + 14.0; x <= g_SbHi[i][0] - 14.0 && g_TwCellN < TW_CELLS; x += 32.0)
		for (new Float:y = g_SbLo[i][1] + 14.0; y <= g_SbHi[i][1] - 14.0 && g_TwCellN < TW_CELLS; y += 32.0)
		{
			new Float:c[3]
			c[0] = x; c[1] = y; c[2] = g_TwTop
			// (none in the stair head's lane: the next one up jumps through there)
			if (dist2d(c, land) < 26.0 || tw_in_lane(c))
				continue
			vec_copy(c, g_TwCell[g_TwCellN++])
		}
}

// A builder's spot on top (-1: none left): its own, else the nearest nobody has
// Its spot on the tower's top (false none): where to walk to once it's up
bool:tw_cell_spot(id, const Float:p[3], Float:out[3])
{
	new c = tw_cell(id, p)
	if (c < 0)
		return false
	vec_copy(g_TwCell[c], out)
	return true
}

tw_cell(id, const Float:p[3])
{
	if (g_TwCellOf[id] >= 0)
		return g_TwCellOf[id]
	new best = -1, Float:bd = 9999.0
	for (new c = 0; c < g_TwCellN; c++)
	{
		new bool:had
		for (new o = 1; o <= MaxClients && !had; o++)
			had = o != id && g_TwCellOf[o] == c && is_user_alive(o)
		if (had || !tw_floored(c) || tw_crowded(id, g_TwCell[c]))
			continue
		// (a way there past nobody standing: one walked into another the brain set one of them aside, off the edge)
		new Float:d = dist2d(p, g_TwCell[c])
		for (new o = 1; o <= MaxClients; o++)
		{
			if (o == id || !is_user_alive(o))
				continue
			new Float:q[3]
			pev(o, pev_origin, q)
			q[2] = p[2]
			new Float:a[3], Float:b[3]
			vec_copy(p, a)
			vec_copy(g_TwCell[c], b)
			b[2] = p[2]
			if (sb_seg_dist(q, a, b) < 34.0)
				d += 500.0
		}
		if (d < bd)
		{
			bd = d
			best = c
		}
	}
	g_TwCellOf[id] = best
	g_TwWalkUntil[id] = get_gametime() + 4.0
	return best
}

// fw_cmdstart's part: a builder on top walking to its spot (true: it moves it)
bool:tw_cmd(id, uc)
{
	if (!g_TwWalk[id] || g_TwCellOf[id] < 0 || g_TwSlot < 0)
		return false
	new Float:me[3], Float:va[3]
	pev(id, pev_origin, me)
	new c = g_TwCellOf[id]
	get_uc(uc, UC_ViewAngles, va)
	va[1] = floatatan2(g_TwCell[c][1] - me[1], g_TwCell[c][0] - me[0], degrees)
	set_uc(uc, UC_ViewAngles, va)
	new Float:d = dist2d(me, g_TwCell[c])
	// (no walking into a hole in the top - a block short of it: another spot)
	new Float:a[3], Float:b[3], Float:f
	a[0] = me[0] + floatcos(va[1], degrees) * 24.0
	a[1] = me[1] + floatsin(va[1], degrees) * 24.0
	a[2] = me[2]
	vec_copy(a, b)
	b[2] -= 60.0
	engfunc(EngFunc_TraceHull, a, b, IGNORE_MONSTERS, HULL_HEAD, id, 0)
	get_tr2(0, TR_flFraction, f)
	if (!get_tr2(0, TR_StartSolid) && (f >= 1.0 || f * 60.0 > ((pev(id, pev_flags) & FL_DUCKING) ? 0.0 : 18.0) + 16.0))
	{
		g_TwCellOf[id] = -1
		g_TwWalk[id] = false
		set_uc(uc, UC_ForwardMove, 0.0)
		set_uc(uc, UC_SideMove, 0.0)
		set_uc(uc, UC_Buttons, get_uc(uc, UC_Buttons) & ~(IN_JUMP | IN_FORWARD | IN_BACK | IN_MOVELEFT | IN_MOVERIGHT | IN_DUCK))
		return true
	}
	set_uc(uc, UC_ForwardMove, d > 24.0 ? 150.0 : 70.0)
	set_uc(uc, UC_SideMove, 0.0)
	set_uc(uc, UC_Buttons, (get_uc(uc, UC_Buttons) & ~(IN_JUMP | IN_BACK | IN_MOVELEFT | IN_MOVERIGHT | IN_DUCK)) | IN_FORWARD)
	return true
}

bool:tw_on(id)
{
	new Float:p[3]
	pev(id, pev_origin, p)
	return g_TwSlot >= 0 && sb_in(TW_I, p)
}


// A spot on top with the top under it (a tower not finished in the build time has holes: one held over one fell through)
// (correctness log at the release) How much of the tower's top has no floor: of its spots, the ones a block short under
tw_holes_note()
{
	if (g_TwSlot < 0 || !g_TwCellN)
		return
	new holes, unplaced, i = sb_idx(g_TwSlot), msg[400], len
	for (new c = 0; c < g_TwCellN; c++)
		if (!tw_floored(c))
		{
			holes++
			if (len < 340)
			{
				// (what's under it: the height a hull dropped from the top comes to)
				new Float:a[3], Float:b[3], Float:f
				vec_copy(g_TwCell[c], a)
				a[2] = g_TwTop + 37.0
				vec_copy(a, b)
				b[2] -= 400.0
				engfunc(EngFunc_TraceHull, a, b, IGNORE_MONSTERS, HULL_HUMAN, 0, 0)
				get_tr2(0, TR_flFraction, f)
				new hh = get_tr2(0, TR_pHit), Float:lf
				b[2] = g_TwTop - 20.0
				a[2] = g_TwTop + 10.0
				engfunc(EngFunc_TraceLine, a, b, IGNORE_MONSTERS, 0, 0)
				get_tr2(0, TR_flFraction, lf)
				len += formatex(msg[len], charsmax(msg) - len, " %.0f,%.0f%s%.0f[%d]L%.0f[%d]", g_TwCell[c][0], g_TwCell[c][1],
					get_tr2(0, TR_StartSolid) ? "(in solid)" : ":", 400.0 * f - 1.0, hh, 30.0 * lf, get_tr2(0, TR_pHit))
			}
		}
	new bl[700], bn
	for (new t = 0; i >= 0 && t < g_SbBN[i]; t++)
	{
		if (!sb_placed(g_TwSlot, t))
			unplaced++
		new b = g_SbB[g_TwSlot][t]
		if (holes && b >= 0 && pev_valid(g_BEnt[b]) && g_SbAt[i][t][2] > g_TwTop - 70.0 && bn < 660)
		{
			new Float:lo[3], Float:hi[3], e = g_BEnt[b]
			pev(e, pev_absmin, lo)
			pev(e, pev_absmax, hi)
			// (lines down over it, 5 by 5: how many hit it, how many anything)
			new hitIt, hitAny, Float:la[3], Float:lb[3], Float:lf
			for (new gx = 0; gx < 5; gx++)
				for (new gy = 0; gy < 5; gy++)
				{
					la[0] = lo[0] + 6.0 + (hi[0] - lo[0] - 12.0) * gx / 4.0
					la[1] = lo[1] + 6.0 + (hi[1] - lo[1] - 12.0) * gy / 4.0
					la[2] = hi[2] + 8.0
					lb[0] = la[0]; lb[1] = la[1]; lb[2] = hi[2] - 12.0
					engfunc(EngFunc_TraceLine, la, lb, IGNORE_MONSTERS, 0, 0)
					get_tr2(0, TR_flFraction, lf)
					if (lf < 1.0)
						hitAny++
					if (get_tr2(0, TR_pHit) == e)
						hitIt++
				}
			bn += formatex(bl[bn], charsmax(bl) - bn, " %d:%.0f,%.0f-%.0f,%.0f@%.0f s%d h%d/%d", e, lo[0], lo[1], hi[0], hi[1], hi[2], pev(e, pev_solid), hitIt, hitAny)
		}
	}
	if (holes)
		log_amx("[botbuild] tower top blocks (absmin-absmax xy @ top z, solid):%s", bl)
	// (debug 3: every block of the record where it is, and where the record has it)
	if (get_pcvar_num(g_pDebug) >= 3)
		for (new t = 0; i >= 0 && t < g_SbBN[i]; t++)
		{
			new b = g_SbB[g_TwSlot][t], Float:lo[3], Float:hi[3]
			if (b >= 0 && pev_valid(g_BEnt[b]))
			{
				pev(g_BEnt[b], pev_absmin, lo)
				pev(g_BEnt[b], pev_absmax, hi)
			}
			// (and whether a standing player let down on its middle lands on it, by the world's trace - everything solid)
			new Float:a[3], Float:c[3], Float:f
			a[0] = (lo[0] + hi[0]) * 0.5; a[1] = (lo[1] + hi[1]) * 0.5; a[2] = hi[2] + 40.0
			c[0] = a[0]; c[1] = a[1]; c[2] = hi[2] + 20.0
			engfunc(EngFunc_TraceHull, a, c, IGNORE_MONSTERS, HULL_HUMAN, 0, 0)
			get_tr2(0, TR_flFraction, f)
			new hit = get_tr2(0, TR_pHit)
			log_amx("[botbuild] tower block %d (ent %d, solid %d, rendermode %d): planned %.0f %.0f %.0f, is %.0f %.0f %.0f - %.0f %.0f %.0f (placed %d); a player let down on it lands %.0f over its top on %d",
				t, b >= 0 ? g_BEnt[b] : -1, b >= 0 && pev_valid(g_BEnt[b]) ? pev(g_BEnt[b], pev_solid) : -1, b >= 0 && pev_valid(g_BEnt[b]) ? pev(g_BEnt[b], pev_rendermode) : -1,
				g_SbAt[i][t][0], g_SbAt[i][t][1], g_SbAt[i][t][2], lo[0], lo[1], lo[2], hi[0], hi[1], hi[2], sb_placed(g_TwSlot, t), a[2] - 20.0 * f - 36.0 - hi[2], hit)
		}
	log_amx("[botbuild] tower top: %d of %d spots with no floor under them, %d of %d blocks not in place; top %.0f, box %.0f %.0f - %.0f %.0f; holes (drop):%s",
		holes, g_TwCellN, unplaced, i >= 0 ? g_SbBN[i] : 0, g_TwTop, g_SbLo[i][0], g_SbLo[i][1], g_SbHi[i][0], g_SbHi[i][1], msg)
}

bool:tw_floored(c)
{
	new Float:a[3], Float:b[3], Float:f
	vec_copy(g_TwCell[c], a)
	a[2] = g_TwTop + 37.0
	vec_copy(a, b)
	b[2] -= 8.0
	engfunc(EngFunc_TraceHull, a, b, IGNORE_MONSTERS, HULL_HUMAN, 0, 0)
	get_tr2(0, TR_flFraction, f)
	return f < 1.0 && !get_tr2(0, TR_StartSolid)
}

public tw_owner_later()
{
	if (pev_valid(g_TwOwnedEnt))
		log_amx("[botbuild] tower: block %d's owner 2 s on: %d (was %d)", g_TwOwnedEnt, pev(g_TwOwnedEnt, pev_iuser1), g_TwOwner)
}

// Whether the round slot is the tower's
bool:tw_slot(s)
{
	return g_TwSlot >= 0 && s == g_TwSlot
}

// A zombie up on the tower goes for the nearest builder there itself: the brain's hunt has no mesh up there, and walked
// it off the edge to the floor under the builders (aztec: zombies on top 17 times in 6 rounds, not one tower fell)
// The zombie standing for a boost: crouched at its spot till one is on its head, then up (it lifts him), as people boost
bool:tw_helper_cmd(id, uc)
{
	if (id != g_TwHelper || g_TwSlot < 0 || !bb_game() || !(pev(id, pev_flags) & FL_ONGROUND))
		return false
	new Float:p[3]
	pev(id, pev_origin, p)
	new Float:d = dist2d(p, g_TwBoost)
	if (d > 140.0)
		return false
	new bool:on
	for (new c = 1; c <= MaxClients && !on; c++)
		on = c != id && is_user_alive(c) && g_RpBase[c] == TW_B && pev(c, pev_groundentity) == id
	new b = get_uc(uc, UC_Buttons) & ~(IN_DUCK | IN_JUMP | IN_FORWARD | IN_BACK | IN_MOVELEFT | IN_MOVERIGHT | IN_ATTACK | IN_ATTACK2)
	// (the last of the way to its spot by its own keys, slower as it comes: the brain's hold stopped it 50 short, where the
	// way up doesn't go)
	new Float:fwd = 0.0
	if (d > 4.0 && !on)
	{
		new Float:va[3]
		get_uc(uc, UC_ViewAngles, va)
		va[0] = 0.0
		va[1] = floatatan2(g_TwBoost[1] - p[1], g_TwBoost[0] - p[0], degrees)
		set_uc(uc, UC_ViewAngles, va)
		set_pev(id, pev_v_angle, va)
		set_pev(id, pev_angles, va)
		fwd = floatclamp(d * 6.0, 40.0, 250.0)
		b |= IN_FORWARD
	}
	set_uc(uc, UC_ForwardMove, fwd)
	set_uc(uc, UC_SideMove, 0.0)
	// (crouched once it's there, till someone's on its head)
	set_uc(uc, UC_Buttons, on || d > 12.0 ? b : (b | IN_DUCK))
	return true
}

bool:tw_zcmd(id, uc)
{
	if (g_TwSlot < 0 || !bb_game() || g_RpBase[id] >= 0 || get_user_team(id) != USER_ZOMBIE)
		return false
	new Float:me[3], Float:p[3], Float:fl = g_TwFloor
	pev(id, pev_origin, me)
	if (!sb_in(TW_I, me) || me[2] < fl + 60.0)
		return false
	new best, Float:bd = 400.0
	for (new h = 1; h <= MaxClients; h++)
	{
		if (!is_user_alive(h) || get_user_team(h) != USER_HUMAN)
			continue
		pev(h, pev_origin, p)
		new Float:d = get_distance_f(me, p)
		if (d < bd && floatabs(p[2] - me[2]) < 60.0 && sees(id, p, h))
		{
			bd = d
			best = h
		}
	}
	if (!best)
		return false
	pev(best, pev_origin, p)
	new Float:va[3], Float:d2 = dist2d(me, p)
	va[0] = -floatatan2(p[2] - me[2], floatmax(d2, 1.0), degrees)
	va[1] = floatatan2(p[1] - me[1], p[0] - me[0], degrees)
	set_uc(uc, UC_ViewAngles, va)
	set_pev(id, pev_v_angle, va)
	va[0] /= -3.0
	set_pev(id, pev_angles, va)
	set_uc(uc, UC_ForwardMove, d2 > 36.0 ? 250.0 : 0.0)
	set_uc(uc, UC_SideMove, 0.0)
	new b = get_uc(uc, UC_Buttons) & ~(IN_BACK | IN_MOVELEFT | IN_MOVERIGHT | IN_JUMP | IN_ATTACK | IN_ATTACK2)
	if (d2 > 36.0)
		b |= IN_FORWARD
	if (bd < 70.0)
		b |= random_num(0, 3) ? IN_ATTACK : IN_ATTACK2
	set_uc(uc, UC_Buttons, b)
	return true
}
