/*
 * ls_navspawns.inc - random spawn points from the bots' navigation file (maps/<map>.nav)
 * for maps without a configs/csdm/<map>.spawns.cfg. Used by gm_deathmatch (CSDM, CSDM FFA)
 * and Gun Game; a copy sits next to gungame.sma (mods/gungame/.../scripting), since mods
 * compile before these includes are installed. Keep the two the same
 * (scripts/mod-files-check.py checks it).
 *
 * A nav the bots learned can hold islands: areas on rooftops, behind clip walls or out in
 * the void that are not joined to the map anyone plays on. So only the areas in the region
 * the map's own spawns (info_player_start, info_player_deathmatch) sit in count: reachable
 * from a spawn and back again, over the nav's links and the map's ladders (a nav file keeps
 * no ladder links: they're made again on load). A link counts only where a player's body gets
 * through (ns_link_ok): the nav is learned with traces that go through the map's invisible
 * walls (player clip), so on cs_assault it runs on past the fences to the street, and spots
 * out there left players and bots stuck behind the wall. Crouch, jump and precise areas and small
 * ones are left out, and each spot has to stand on a floor with room for a player (a hull
 * trace). ns_spot_ok() is the same check, for the moment someone is put there.
 *
 *   navspawn_load(map)          picks up to NS_PICK spots into g_NsSpot, returns how many
 *   ns_spot_ok(origin, hull, ignore)  a player fits here, inside the world, over a floor
 */

#if defined _ls_navspawns_included
	#endinput
#endif
#define _ls_navspawns_included

#include <fakemeta>

#define NS_MAX_AREAS  9216
#define NS_MAX_CONNS  49152
#define NS_MAX_IDMAP  32768
#define NS_MAX_SEEDS  64
#define NS_LAD_SLOTS  4096
#define NS_LAD_GROUPS 256
#define NS_CANDIDATES 2048
#define NS_PICK       64

#define NS_CROUCH  0x01
#define NS_JUMP    0x02
#define NS_PRECISE 0x04

// a link's bits above its area index: traced (ns_link_ok), and a body gets through
#define NS_LINK_TRIED 0x10000
#define NS_LINK_OK    0x20000

new g_NsN, g_NsConnN
new g_NsFlags[NS_MAX_AREAS], g_NsFirst[NS_MAX_AREAS + 1], g_NsRFirst[NS_MAX_AREAS + 1]
new Float:g_NsX0[NS_MAX_AREAS], Float:g_NsX1[NS_MAX_AREAS]
new Float:g_NsY0[NS_MAX_AREAS], Float:g_NsY1[NS_MAX_AREAS], Float:g_NsZ[NS_MAX_AREAS]
new g_NsConn[NS_MAX_CONNS], g_NsRConn[NS_MAX_CONNS]
new g_NsIdMap[NS_MAX_IDMAP]
new g_NsMark[NS_MAX_AREAS], g_NsQueue[NS_MAX_AREAS]
new g_NsSeed[NS_MAX_SEEDS], g_NsSeeds
new g_NsLad[NS_LAD_SLOTS], g_NsLadStart[NS_LAD_GROUPS + 1], g_NsLadders
new Float:g_NsCand[NS_CANDIDATES][3], Float:g_NsNear[NS_CANDIDATES]
new Float:g_NsSpot[NS_PICK][3]

stock ns_u8(f)
{
	new v
	fread(f, v, BLOCK_BYTE)
	return v & 0xFF
}

stock ns_u16(f)
{
	new v
	fread(f, v, BLOCK_SHORT)
	return v & 0xFFFF
}

stock ns_u32(f)
{
	new v
	fread(f, v, BLOCK_INT)
	return v
}

stock Float:ns_float(f)
{
	new v
	fread(f, v, BLOCK_INT)
	return Float:v
}

stock ns_skip(f, bytes)
{
	if (bytes > 0)
		fseek(f, bytes, SEEK_CUR)
}

// A player (hull: HULL_HUMAN or HULL_HEAD) fits at origin, which is in open space inside
// the world (not solid, sky, slime or lava) with a floor under it
stock bool:ns_spot_ok(const Float:origin[3], hull, ignore)
{
	new c = engfunc(EngFunc_PointContents, origin)
	if (c != CONTENTS_EMPTY && c != CONTENTS_WATER)
		return false
	new tr = create_tr2()
	engfunc(EngFunc_TraceHull, origin, origin, 0, hull, ignore, tr)
	new bool:ok = !get_tr2(tr, TR_StartSolid) && !get_tr2(tr, TR_AllSolid) && get_tr2(tr, TR_InOpen)
	if (ok)
	{
		// a floor within reach below (over the void, or a leak out of the map, there's none)
		new Float:down[3], Float:frac
		down[0] = origin[0]
		down[1] = origin[1]
		down[2] = origin[2] - 160.0
		engfunc(EngFunc_TraceHull, origin, down, IGNORE_MONSTERS, hull, ignore, tr)
		get_tr2(tr, TR_flFraction, frac)
		ok = frac < 1.0
		if (ok)
		{
			new Float:floorAt[3]
			get_tr2(tr, TR_vecEndPos, floorAt)
			floorAt[2] -= 40.0
			ok = engfunc(EngFunc_PointContents, floorAt) != CONTENTS_SKY
		}
	}
	free_tr2(tr)
	return ok
}

// The area a spawn entity stands in (or the closest one within 300 units), -1 none
stock ns_area_at(const Float:o[3])
{
	new best = -1, Float:bestDz = 120.0
	for (new a = 0; a < g_NsN; a++)
	{
		if (o[0] < g_NsX0[a] - 1.0 || o[0] > g_NsX1[a] + 1.0 || o[1] < g_NsY0[a] - 1.0 || o[1] > g_NsY1[a] + 1.0)
			continue
		new Float:dz = o[2] - g_NsZ[a]
		if (dz >= -20.0 && dz < bestDz)
		{
			bestDz = dz
			best = a
		}
	}
	if (best != -1)
		return best
	new Float:bestD = 300.0 * 300.0
	for (new a = 0; a < g_NsN; a++)
	{
		new Float:dx = (g_NsX0[a] + g_NsX1[a]) / 2.0 - o[0]
		new Float:dy = (g_NsY0[a] + g_NsY1[a]) / 2.0 - o[1]
		new Float:dz = g_NsZ[a] + 36.0 - o[2]
		new Float:d = dx * dx + dy * dy + dz * dz
		if (d < bestD)
		{
			bestD = d
			best = a
		}
	}
	return best
}

stock ns_add_seeds(const classname[])
{
	new ent = -1, Float:o[3]
	while ((ent = engfunc(EngFunc_FindEntityByString, ent, "classname", classname)) > 0)
	{
		pev(ent, pev_origin, o)
		new a = ns_area_at(o)
		if (a == -1 || g_NsSeeds >= NS_MAX_SEEDS)
			continue
		new dup
		for (new i = 0; i < g_NsSeeds; i++)
			if (g_NsSeed[i] == a)
				dup = 1
		if (!dup)
			g_NsSeed[g_NsSeeds++] = a
	}
}

// Ladders join every area at their foot and their top (all the areas they touch)
stock ns_ladders()
{
	g_NsLadders = 0
	g_NsLadStart[0] = 0
	new ent = -1, Float:lo[3], Float:hi[3], slots
	while ((ent = engfunc(EngFunc_FindEntityByString, ent, "classname", "func_ladder")) > 0 && g_NsLadders < NS_LAD_GROUPS)
	{
		pev(ent, pev_absmin, lo)
		pev(ent, pev_absmax, hi)
		for (new a = 0; a < g_NsN && slots < NS_LAD_SLOTS; a++)
		{
			if (g_NsX1[a] < lo[0] - 48.0 || g_NsX0[a] > hi[0] + 48.0 || g_NsY1[a] < lo[1] - 48.0 || g_NsY0[a] > hi[1] + 48.0)
				continue
			if (g_NsZ[a] < lo[2] - 48.0 || g_NsZ[a] > hi[2] + 48.0)
				continue
			g_NsLad[slots++] = a
		}
		g_NsLadStart[++g_NsLadders] = slots
	}
}

// A crouched player (HULL_HEAD) gets along from (x0 y0 z0) to (x1 y1 z1), heights at the floor: tried
// a step up, a jump and a crouch-jump over the floor too (a curb, a crate's lip, a nav floor a
// few units off). Only the map's own walls count: a door or other brush entity in the way is
// open in play.
stock bool:ns_walk(const Float:a[3], const Float:b[3])
{
	static const Float:LIFT[] = { 2.0, 20.0, 38.0, 56.0 }
	new Float:s[3], Float:e[3], Float:frac, bool:ok
	new tr = create_tr2()
	for (new i = 0; i < sizeof LIFT && !ok; i++)
	{
		s[0] = a[0], s[1] = a[1], s[2] = a[2] + 18.0 + LIFT[i]
		e[0] = b[0], e[1] = b[1], e[2] = b[2] + 18.0 + LIFT[i]
		engfunc(EngFunc_TraceHull, s, e, IGNORE_MONSTERS, HULL_HEAD, 0, tr)
		if (get_tr2(tr, TR_StartSolid) || get_tr2(tr, TR_AllSolid))
			continue
		get_tr2(tr, TR_flFraction, frac)
		ok = frac >= 1.0 || get_tr2(tr, TR_pHit) > 0
	}
	free_tr2(tr)
	return ok
}

// The middle of the side areas a and b share (or the corner nearest b), just inside a
stock ns_edge_point(a, b, Float:out[3])
{
	new Float:x = (floatmax(g_NsX0[a], g_NsX0[b]) + floatmin(g_NsX1[a], g_NsX1[b])) / 2.0
	new Float:y = (floatmax(g_NsY0[a], g_NsY0[b]) + floatmin(g_NsY1[a], g_NsY1[b])) / 2.0
	x = floatclamp(x, g_NsX0[a], g_NsX1[a])
	y = floatclamp(y, g_NsY0[a], g_NsY1[a])
	// 16 units in, toward the middle (a body standing in a, not in the wall beside it)
	new Float:cx = (g_NsX0[a] + g_NsX1[a]) / 2.0, Float:cy = (g_NsY0[a] + g_NsY1[a]) / 2.0
	out[0] = x + floatclamp(cx - x, -16.0, 16.0)
	out[1] = y + floatclamp(cy - y, -16.0, 16.0)
	out[2] = g_NsZ[a]
}

// A player's body walks the nav's link from area a to area b: a's middle, the side they share,
// b's middle (an area can reach past an invisible wall: its middle is out there)
stock bool:ns_link_walk(a, b)
{
	new Float:ma[3], Float:mb[3], Float:pa[3], Float:pb[3]
	ma[0] = (g_NsX0[a] + g_NsX1[a]) / 2.0, ma[1] = (g_NsY0[a] + g_NsY1[a]) / 2.0, ma[2] = g_NsZ[a]
	mb[0] = (g_NsX0[b] + g_NsX1[b]) / 2.0, mb[1] = (g_NsY0[b] + g_NsY1[b]) / 2.0, mb[2] = g_NsZ[b]
	ns_edge_point(a, b, pa)
	ns_edge_point(b, a, pb)
	// across the side at the higher floor of the two
	new Float:z = floatmax(pa[2], pb[2])
	pa[2] = z
	pb[2] = z
	if (!ns_walk(pa, pb))
		return false
	pa[2] = g_NsZ[a]
	pb[2] = g_NsZ[b]
	return ns_walk(ma, pa) && ns_walk(pb, mb)
}

// Link c (an index into g_NsConn, from area a): whether a body gets through, traced once (the
// answer is kept in the link's bits 16 and 17; the area index is in the low 16)
stock bool:ns_link_ok(a, c)
{
	new v = g_NsConn[c]
	if (v & NS_LINK_TRIED)
		return (v & NS_LINK_OK) != 0
	new bool:ok = ns_link_walk(a, v & 0xFFFF)
	g_NsConn[c] = v | NS_LINK_TRIED | (ok ? NS_LINK_OK : 0)
	return ok
}

// The link from area a to area b (its index in g_NsConn), -1 none
stock ns_conn_of(a, b)
{
	for (new c = g_NsFirst[a]; c < g_NsFirst[a + 1]; c++)
		if (g_NsConn[c] >= 0 && (g_NsConn[c] & 0xFFFF) == b)
			return c
	return -1
}

// Marks (with bit) every area reachable from the seeds: over the links forward, or backward
// (the areas the seeds can be reached from), and up and down ladders. With walk, only over
// the links a player's body gets through (ns_link_ok).
stock ns_flood(bit, bool:backward, bool:walk = false)
{
	new head, tail
	for (new i = 0; i < g_NsSeeds; i++)
	{
		if (!(g_NsMark[g_NsSeed[i]] & bit))
		{
			g_NsMark[g_NsSeed[i]] |= bit
			g_NsQueue[tail++] = g_NsSeed[i]
		}
	}
	for (;;)
	{
		while (head < tail)
		{
			new x = g_NsQueue[head++]
			new from = backward ? g_NsRFirst[x] : g_NsFirst[x]
			new to = backward ? g_NsRFirst[x + 1] : g_NsFirst[x + 1]
			for (new c = from; c < to; c++)
			{
				new y = backward ? g_NsRConn[c] : g_NsConn[c]
				if (y < 0)
					continue
				y &= 0xFFFF
				if (g_NsMark[y] & bit)
					continue
				// (backward: the link is y's, to x)
				if (walk)
				{
					// (backward: the link is y's, to x)
					new k = backward ? ns_conn_of(y, x) : c
					if (k < 0 || !ns_link_ok(backward ? y : x, k))
						continue
				}
				g_NsMark[y] |= bit
				g_NsQueue[tail++] = y
			}
		}
		new bool:more
		for (new l = 0; l < g_NsLadders; l++)
		{
			new on
			for (new s = g_NsLadStart[l]; s < g_NsLadStart[l + 1]; s++)
				if (g_NsMark[g_NsLad[s]] & bit)
					on = 1
			if (!on)
				continue
			for (new s = g_NsLadStart[l]; s < g_NsLadStart[l + 1]; s++)
			{
				new y = g_NsLad[s]
				if (!(g_NsMark[y] & bit))
				{
					g_NsMark[y] |= bit
					g_NsQueue[tail++] = y
					more = true
				}
			}
		}
		if (!more)
			break
	}
}

// Reads maps/<map>.nav and picks spawn spots spread over the playable part of the map
// (farthest-point sampling). Returns how many (in g_NsSpot), 0 when there's no usable nav.
stock navspawn_load(const map[])
{
	new path[96]
	formatex(path, charsmax(path), "maps/%s.nav", map)
	new f = fopen(path, "rb", true)
	if (!f)
		return 0

	new version
	if (ns_u32(f) != 0xFEEDFACE || (version = ns_u32(f)) < 1 || version > 5)
	{
		fclose(f)
		return 0
	}
	if (version >= 4)
		ns_u32(f)                                    // bsp size
	if (version >= 5)
		for (new n = ns_u16(f); n > 0; n--)          // place names
			ns_skip(f, ns_u16(f))

	new areas = ns_u32(f)
	// an empty or broken file (a huge count reads as negative): nothing to pick from
	if (areas <= 0)
	{
		fclose(f)
		return 0
	}
	g_NsN = 0
	g_NsConnN = 0
	arrayset(g_NsIdMap, -1, NS_MAX_IDMAP)
	new Float:lo[3], Float:hi[3], bool:bad
	// (a broken or cut-short file: the counts in it are bounded and the end of the file stops the
	// read, as gm_botnav reads it - a count read as a billion would loop that long, the server frozen)
	for (new a = 0; a < areas && !feof(f) && !bad; a++)
	{
		new id = ns_u32(f)
		new flags = ns_u8(f)
		for (new i = 0; i < 3; i++) lo[i] = ns_float(f)
		for (new i = 0; i < 3; i++) hi[i] = ns_float(f)
		ns_skip(f, 8)                                // corner heights
		new bool:keep = g_NsN < NS_MAX_AREAS
		if (keep)
		{
			g_NsFlags[g_NsN] = flags
			g_NsX0[g_NsN] = floatmin(lo[0], hi[0])
			g_NsX1[g_NsN] = floatmax(lo[0], hi[0])
			g_NsY0[g_NsN] = floatmin(lo[1], hi[1])
			g_NsY1[g_NsN] = floatmax(lo[1], hi[1])
			g_NsZ[g_NsN] = floatmax(lo[2], hi[2])
			g_NsFirst[g_NsN] = g_NsConnN
		}
		for (new d = 0; d < 4 && !bad; d++)          // connections (area ids)
		{
			new n = ns_u32(f)
			if (n < 0 || n > 1024)
			{
				bad = true
				break
			}
			for (new c = n; c > 0; c--)
			{
				new to = ns_u32(f)
				if (keep && g_NsConnN < NS_MAX_CONNS)
					g_NsConn[g_NsConnN++] = to
			}
		}
		if (bad)
			break
		ns_skip(f, ns_u8(f) * (version == 1 ? 12 : 17))  // hiding spots
		ns_skip(f, ns_u8(f) * 14)                    // approach areas
		new enc = ns_u32(f)                          // encounter paths
		if (enc < 0 || enc > 20000)
		{
			bad = true
			break
		}
		for (new n = enc; n > 0; n--)
		{
			// (versions 1 and 2 wrote them longer, as gm_botnav reads them)
			ns_skip(f, version < 3 ? 32 : 10)
			ns_skip(f, ns_u8(f) * (version < 3 ? 16 : 5))
		}
		if (version >= 5)
			ns_u16(f)                                // place
		// (the file ended with areas still to come: it's cut short)
		if (feof(f) && a + 1 < areas)
		{
			bad = true
			break
		}
		if (keep)
		{
			if (id >= 0 && id < NS_MAX_IDMAP)
				g_NsIdMap[id] = g_NsN
			g_NsN++
		}
	}
	fclose(f)
	if (bad)
	{
		log_amx("Nav spawns for %s: maps/%s.nav is broken or cut short, so it isn't used", map, map)
		g_NsN = 0
		g_NsConnN = 0
		return 0
	}
	g_NsFirst[g_NsN] = g_NsConnN
	if (g_NsN < 4)
		return 0

	// links by area index, and the same links the other way round
	for (new c = 0; c < g_NsConnN; c++)
	{
		new id = g_NsConn[c]
		g_NsConn[c] = (id >= 0 && id < NS_MAX_IDMAP) ? g_NsIdMap[id] : -1
	}
	arrayset(g_NsRFirst, 0, NS_MAX_AREAS + 1)
	for (new c = 0; c < g_NsConnN; c++)
		if (g_NsConn[c] >= 0)
			g_NsRFirst[g_NsConn[c] + 1]++
	for (new a = 0; a < g_NsN; a++)
		g_NsRFirst[a + 1] += g_NsRFirst[a]
	for (new a = 0; a < g_NsN; a++)
		g_NsQueue[a] = g_NsRFirst[a]
	for (new a = 0; a < g_NsN; a++)
		for (new c = g_NsFirst[a]; c < g_NsFirst[a + 1]; c++)
			if (g_NsConn[c] >= 0)
				g_NsRConn[g_NsQueue[g_NsConn[c]]++] = a

	// the playable region: reachable from the map's spawns and back
	ns_ladders()
	g_NsSeeds = 0
	ns_add_seeds("info_player_start")
	ns_add_seeds("info_player_deathmatch")
	arrayset(g_NsMark, 0, NS_MAX_AREAS)
	new kept, linked
	if (g_NsSeeds)
	{
		// over the links a body gets through (bits 1, 2), and over every link (4, 8)
		ns_flood(1, false, true)
		ns_flood(2, true, true)
		ns_flood(4, false)
		ns_flood(8, true)
		for (new a = 0; a < g_NsN; a++)
		{
			if ((g_NsMark[a] & 3) == 3)
				kept++
			if ((g_NsMark[a] & 12) == 12)
				linked++
		}
		if (kept < 4 && linked >= 4)
		{
			// nothing a body gets to from the spawns (traces that misread the map): the links alone
			log_amx("Nav spawns for %s: no link from the map's spawns lets a player through, so the links alone count", map)
			for (new a = 0; a < g_NsN; a++)
				g_NsMark[a] = (g_NsMark[a] & 12) == 12 ? 3 : 0
			kept = linked
		}
	}
	if (kept < 4)
	{
		// no spawns on the mesh (or almost nothing joined to them): the old way, every area
		log_amx("Nav spawns for %s: the map's spawns aren't on its nav mesh, so every area counts", map)
		for (new a = 0; a < g_NsN; a++)
			g_NsMark[a] = 3
		kept = g_NsN
	}

	new stride = kept / NS_CANDIDATES + 1
	new count, k, rejected
	for (new a = 0; a < g_NsN; a++)
	{
		if ((g_NsMark[a] & 3) != 3)
			continue
		if (k++ % stride)
			continue
		if (g_NsFlags[a] & (NS_CROUCH | NS_JUMP | NS_PRECISE) || count >= NS_CANDIDATES)
			continue
		if (g_NsX1[a] - g_NsX0[a] < 32.0 || g_NsY1[a] - g_NsY0[a] < 32.0)
			continue
		// stand it on the floor at the area's middle (a sloped area's top can be in the air)
		new Float:o[3], Float:down[3], Float:frac
		o[0] = (g_NsX0[a] + g_NsX1[a]) / 2.0
		o[1] = (g_NsY0[a] + g_NsY1[a]) / 2.0
		o[2] = g_NsZ[a] + 37.0
		down = o
		down[2] -= 96.0
		engfunc(EngFunc_TraceLine, o, down, IGNORE_MONSTERS, 0, 0)
		get_tr2(0, TR_flFraction, frac)
		if (frac < 1.0)
			o[2] -= 96.0 * frac - 37.0
		if (frac >= 1.0 || !ns_spot_ok(o, HULL_HUMAN, 0))
		{
			rejected++
			continue
		}
		g_NsCand[count] = o
		count++
	}
	log_amx("Nav spawns for %s: %d areas, %d in the region the map's spawns are in (%d dropped as islands, %d behind walls a player can't get through), %d spots failed the floor/room check",
		map, g_NsN, kept, g_NsN - max(linked, kept), max(linked, kept) - kept, rejected)
	if (count < 4)
		return 0

	// Farthest-point sampling, so spawns cover the whole map rather than clumping
	new picked, pick = random(count)
	for (new i = 0; i < count; i++)
		g_NsNear[i] = 999999.0
	while (picked < NS_PICK && picked < count)
	{
		g_NsSpot[picked++] = g_NsCand[pick]
		new Float:far = -1.0, next = -1
		for (new i = 0; i < count; i++)
		{
			g_NsNear[i] = floatmin(g_NsNear[i], get_distance_f(g_NsCand[i], g_NsCand[pick]))
			if (g_NsNear[i] > far)
			{
				far = g_NsNear[i]
				next = i
			}
		}
		if (next == -1 || far < 64.0)
			break
		pick = next
	}
	return picked
}
