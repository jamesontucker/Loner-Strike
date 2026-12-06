/*
	gm_botbuild - bots that play Base Builder (Base Builder mode only)

	Base Builder's builders move the map's blocks into a base while the zombies wait behind
	the barrier; then the zombies are let out and try to get in. CZ bots don't know any of
	that. This plugin does the building and tells Loner-Strike's bot brain what was built;
	the brain plays the rest (holding the base, fighting, the zombies' rush).

	The base (once a map, from the bot navigation mesh, gm_botnav):
	  - grows pockets of the mesh from many starting areas, each time taking in the next area
	    that leaves the fewest ways out (rooms, corridor ends, dead ends), never on the zombies'
	    side of the barrier, never the spawn itself (its way out stays open) and never a huge
	    open area
	  - each way out is an opening: where two areas meet, trimmed to the walls either side.
	    One a block can't close (a drop from above, a ledge, too wide) is an opening to hold.
	  - small and thick, as good players build: room for the builders who share it and no
	    more, little wall to close (about a dozen blocks); scores each pocket (openings, how
	    wide, how far from the builders' spawn and from the zombies) and keeps the three best;
	    each round takes one of them, the best most often
	  - Base spots (the map's hints file, maps/<map>.lsh: "base x y z" lines, placed in the app's
	    Nav fixer or Map editor) replace all that: a pocket grown round each marked place, rounds
	    going from one to another. A spot no base can be built at is left out, the log says which
	    and why; none left (or no file, or bot_ls_hints 0): the bots pick, as above

	Building (each human bot, while the build time lasts):
	  - one opening keeps a door a player wide in its middle: Base Builder puts every builder
	    back at the spawn when the prep time starts, so the way back in must stay open; the
	    other openings get walled up to a jump's height or the ceiling, each block next to
	    what's there (from the wall's ends and the door's frame), so a wall closes up rather
	    than spreading; blocks left once every wall is up make an inner layer behind the
	    opening the zombies reach first
	  - each base has a sealer, its best builder: it stays at the walls, takes the blocks the
	    others fetch from them at the base and puts them in; the others fetch (a worker the
	    opening that needs most, a helper the one a teammate is working on), the free block
	    that's quickest to fetch and carry there - only one with a place left along that wall
	    (the door, what's up and what teammates are bringing kept out of it; a short gap
	    between wall that's up takes a thin block stood in front of it) - walks to it (gm_botnav), takes it when it
	    sees any face of it from close by, and carries it in front of it into the base
	    (through the door when it's outside) - held the way Base Builder holds a block someone
	    is moving (its own, see-through, not solid). Every block a bot puts in is its own, as
	    Base Builder keeps a moved block its mover's: nobody else moves it (no stealing)
	  - at the opening the block is turned first when that lies it much longer along the wall
	    (Base Builder's rotate key: only blocks the map's set-up gives turned twins), put in
	    the lowest place along the wall, a little off for the sloppy ones, and let go of where
	    it is when nobody stands there - never in the door's gap (one dropped there goes
	    back where it came from)
	  - fewer wasted trips: a block that can't be carried in is tried another way, put in from
	    close by, or left where it is still its own to come back for; one for a wall that
	    filled meanwhile goes to the nearest that didn't
	  - the walls are checked (the sealing pass): a crouching player's box pushed through each
	    opening, floor to a jump's height; where it gets through, the wall is short whatever
	    was planned, and near the end the gaps come first. Base Builder locks every block when
	    the prep time starts, so this is the build's end, not the prep
	  - a big team (gm_botbuild_split human bots or more) builds two bases, half each
	  - workers mean to place 5-8 blocks, helpers 3-5, the lazy 0-2 and then hang about in the
	    base - but workers and most helpers keep on while a wall of theirs is short; never
	    more than Base Builder's own limit a player (bb_move_max_block); carrying stops a
	    moment before the build time ends (a block going into the wall goes in)
	  - the log says what came of it at prep and at the release: trips, blocks put in, what
	    was lost and why, each base's walls shut or not and whether its door is open

	Then (prep time and the fight, the brain's part):
	  - every built block (anyone's) is told to the brain as a wall (ls_mode wall): paths
	    don't go through a walled-up opening, and go through a gap where one is left - the
	    builders stay in, the zombies come at the door and the gaps
	  - the door can't be closed (nothing moves after the build time), so it's a defended
	    entrance: each base's best builders hold it from just inside the gap, pinned (the
	    brain's exact defend: no going out after the zombies; the newbies and lazy hold it
	    looser), walked back to after the prep's move to the spawn and whenever pushed off it;
	    the medic stays in the middle, the rest defend spots behind the other openings
	  - a breach (zombies inside the base): the builders (not the door's) fall back away from
	    them, the nearest with a frost grenade freezes the hole (ls_bot throw, urgent); zombies
	    piling into the door are frozen by a holder who has one; clear again, back to the spots
	  - each builder takes a class for its job (Base Builder's classes, bb_bot_class), uses
	    its power when it makes sense ("moc") and shops when the fight starts and now and then
	    after (bb_bot_buy, its own nuggets, no reserve kept: once it can afford it, as people
	    do): a frost grenade first, kept for a breach; zombies shop for health.
	    (This Base Builder's blocks don't break, so there's nothing for anyone to repair)
	  - each zombie bot goes for an opening: mostly the weakest (a gap, the door, a low wall),
	    some the nearest, and packs up at it; at a wall it can't get through it hacks at it
	    and jumps now and then. Zombies carry the brain's zombie role (ls_mode role zombie)
	  - a builder killed comes back a zombie (Base Builder) and plays as one

	Needs: gm_botnav and a navigation mesh for the map (without one nothing happens), Base
	Builder (TURBO), and Loner-Strike's game DLL for the brain's part (ls_mode_ver 5 for walls;
	a pinned door and a frost thrown mid-fight need the DLL that has them - an older one plays
	them looser).

	Cvars: gm_botbuild 1 (on), gm_botbuild_split 6 (this many human bots or more: two bases),
	gm_botbuild_debug 0 (1: what each bot does, in the server log)
	Server command: gm_botbuild_info - the bases and each bot's job
*/

#include <amxmodx>
#include <fakemeta>

#pragma dynamic 16384

#define PLUGIN  "GM Bot Build"
#define VERSION "1.0"
#define AUTHOR  "Loner-Strike"

// Base Builder's teams
#define USER_ZOMBIE 1
#define USER_HUMAN  2

#define MAX_AREAS  6144
#define MAX_ADJ    65536
#define MAX_BLK    400
#define MAX_CAND   8                                   // (Base spots: up to this many)
#define MAX_AUTO   3                                   // (the bots' own picks)
#define MAX_SPOT   16
#define SPOT_TRIES 4
#define MAX_REG    28
#define MAX_OPEN   7                                   // a pocket's openings (6 at most) and an inner layer
#define POCKET_OPEN 6
#define CELLS      40
#define CELL       16.0
#define DOOR_W     52.0
#define MAX_ACT    2
#define SEED_MAX   320
#define SEEDS_PER_TICK 24

#define TICK       0.2
#define TASK_TICK  48720
#define TASK_PLAN  48721
#define TASK_SHOP  48800
#define TASK_CHECK 48722
#define TASK_WATCH 48723

// what became of the blocks fetched this round (gm_botbuild_info, the log at prep)
enum { ST_TRIP, ST_TAKEN, ST_PLACED, ST_HANDED, ST_REACH, ST_WAY, ST_FULL, ST_BLOCKED, ST_STOLEN, ST_LATE, ST_COUNT }
new g_Stat[ST_COUNT]

// what a builder bot is doing (T_WAIT: the base's sealer at the wall, a teammate's block on its way)
enum { T_NONE, T_FETCH, T_CARRY, T_PLACE, T_LOITER, T_WAIT }
// what kind of builder (per bot, for the map)
enum { S_WORKER, S_HELPER, S_LAZY }
// a block
enum { B_FREE, B_TAKEN, B_PLACED, B_BAD }

native bb_build()
native bb_prep()
native bb_game()
native bb_get_nugget(id)
// (Loner-Strike's Base Builder: bots pick a class and shop without the menus)
native bb_bot_class(id, class, level = 1)
// (...and the classes the bot has bought, as a player buys them over time: bb_bot_unlock)
native bb_bot_unlock(id, class)
// gm_people (optional): who the bot is - how good, and a regular or a drifter
native people_get(id, const key[])
native bb_bot_buy(id, item)

native botnav_has_mesh()
native botnav_path_to(id, Float:target[3], flags = 0)
native botnav_stop(id)
native botnav_status(id)
native botnav_area_count()
native botnav_area(index, Float:center[3])
native botnav_area_at(Float:pos[3])
native botnav_flood(slot, Float:origin[3])
native Float:botnav_flood_dist(slot, area)
native botnav_area_box(index, Float:lo[3], Float:hi[3])
native botnav_area_link(index, n)

#define BN_ARRIVED 3
#define BN_FAILED  4

new g_pOn, g_pDebug, g_pBuildTime, g_pSplit
new bool:g_Brain, bool:g_Walls, bool:g_Shop

// ---- the mesh, as this plugin uses it --------------------------------------------------------
new g_AN
new Float:g_X0[MAX_AREAS], Float:g_Y0[MAX_AREAS], Float:g_X1[MAX_AREAS], Float:g_Y1[MAX_AREAS], Float:g_Z[MAX_AREAS]
new g_AdjFirst[MAX_AREAS + 1], g_Adj[MAX_ADJ], g_Deg[MAX_AREAS]
new Float:g_DH[MAX_AREAS], Float:g_DZ[MAX_AREAS]     // walking distance from the builders' / zombies' spawn
new bool:g_ZSide[MAX_AREAS]
new g_Mark[MAX_AREAS], g_Stamp
new g_InBase[MAX_AREAS]                                // bit k: in candidate base k

// ---- the base candidates (once a map) --------------------------------------------------------
new g_Plan                                             // 0 not yet, 1 working, 2 done, -1 no mesh / nothing found
new g_SeedAt, g_SeedStep
new g_CandN
new Float:g_CandScore[MAX_CAND]
new g_RegN[MAX_CAND], g_Reg[MAX_CAND][MAX_REG]
new Float:g_Center[MAX_CAND][3]
new g_OpN[MAX_CAND]
new g_OpAxis[MAX_CAND][MAX_OPEN]                       // 0: the wall runs along x (the opening is at y = line), 1: along y
new Float:g_OpLine[MAX_CAND][MAX_OPEN], Float:g_OpA0[MAX_CAND][MAX_OPEN], Float:g_OpA1[MAX_CAND][MAX_OPEN]
new Float:g_OpZ[MAX_CAND][MAX_OPEN], Float:g_OpTop[MAX_CAND][MAX_OPEN]
new g_OpIn[MAX_CAND][MAX_OPEN]                         // +1 / -1: the inside is that way across the line
new bool:g_OpWall[MAX_CAND][MAX_OPEN]                  // a block can close it
new g_OpN0[MAX_CAND]                                   // its own openings (an inner layer comes after)
new bool:g_OpInner[MAX_CAND][MAX_OPEN]                 // a second layer right behind an opening's wall
new Float:g_OpOutD[MAX_CAND][MAX_OPEN]                 // the builders' walk from spawn to just outside it

// the map's Base spots (maps/<map>.lsh): the places marked for bases
new g_SpotN, g_SpotAt
new g_SpotNo[MAX_SPOT]                                 // its number (the file's first "base" line is 1)
new Float:g_Spot[MAX_SPOT][3], g_SpotArea[MAX_SPOT]
new bool:g_Marked                                      // the candidates are Base spots
new g_CandSpot[MAX_CAND], g_LastSpot = -1

// a pocket being grown (planning)
new g_TmpN, g_Tmp[MAX_REG]

// ---- this round ------------------------------------------------------------------------------
// (one base, or two for a big team: each slot its candidate base and its own builders; g_S is
// the slot being worked on - a bot's own while it builds)
new g_ActN, g_Act[MAX_ACT] = { -1, -1 }, g_S
new Float:g_H[MAX_ACT][MAX_OPEN][CELLS]                // built height over the floor (-1: the door)
new g_Cells[MAX_ACT][MAX_OPEN]
new g_DoorOp[MAX_ACT] = { -1, -1 }
new g_Workers[MAX_ACT][MAX_OPEN]
new g_DoorBots[MAX_ACT]                                // builders told to hold the door this round
new g_Sealer[MAX_ACT]                                  // the builder who stays at the walls and places (the others fetch)
new g_Inner[MAX_ACT] = { -1, -1 }                      // the opening the inner layer thickens (-1 none)
new bool:g_Sealed[MAX_ACT][MAX_OPEN]                   // the last check found no way through (the door aside)
new Float:g_BreachAt[MAX_ACT][3], Float:g_BreachUntil[MAX_ACT], Float:g_FrostAt[MAX_ACT]
new Float:g_BuildEnd
new bool:g_Building

new g_BN
new g_BEnt[MAX_BLK], g_BState[MAX_BLK], g_BBy[MAX_BLK]
new Float:g_BSize[MAX_BLK][3], Float:g_BOff[MAX_BLK][3], Float:g_BHome[MAX_BLK][3], Float:g_BFetch[MAX_BLK][3]
new g_BTurns[MAX_BLK], Float:g_BTurn[MAX_BLK][4][3]   // its shapes, turned 0-3 times

// ---- each bot --------------------------------------------------------------------------------
new g_Style[33], g_Quota[33], g_Task[33], g_TBlk[33], g_TOp[33], g_TLeg[33]
new Float:g_TUntil[33], Float:g_TAt[33], Float:g_NextJob[33], Float:g_Jit[33]
new Float:g_TWork[33][3], Float:g_TDoor[33][3]
new Float:g_PFrom[33][3], Float:g_PTo[33][3]
new Float:g_PlanS[33], Float:g_PlanA[33]               // where along its opening the block it's bringing goes, and how long it is
new g_Bought[33]                                       // shop items bought this round (bits)
new bool:g_SlotFront                                   // find_slot's last place is in front of the wall (a gap shorter than the block)
new Float:g_GapAt
new g_ZTarget[33], Float:g_ZUntil[33], bool:g_ZBash[33], Float:g_ZAt[33][3]
new bool:g_Told[33]
new g_BotBase[33]                                      // its base's slot this round
new bool:g_DoorHold[33]                                // one of its base's door holders
new g_Class[33] = { -1, ... }, bool:g_ClassDoor[33]    // the class it picked, and for which job
new g_Retry[33], g_Placed[33]                          // ways tried with the block it carries; blocks it put in this round
new bool:g_FellBack[33]
new Float:g_Post[33][3]                                // where it holds (prep and the fight)
new Float:g_NextPower[33], Float:g_ReleaseAt

public plugin_init()
{
	register_plugin(PLUGIN, VERSION, AUTHOR)
	g_pOn = register_cvar("gm_botbuild", "1")
	g_pDebug = register_cvar("gm_botbuild_debug", "0")
	// (this many human bots or more build two bases)
	g_pSplit = register_cvar("gm_botbuild_split", "6")
	register_forward(FM_PlayerPostThink, "fw_postthink", 1)
	register_forward(FM_CmdStart, "fw_cmdstart")
	register_event("HLTV", "ev_newround", "a", "1=0", "2=0")
	register_srvcmd("gm_botbuild_info", "cmd_info")
	for (new id = 1; id <= 32; id++)
		g_Style[id] = -1
}

public plugin_natives()
{
	set_native_filter("native_filter")
}

public native_filter(const name[], index, trap)
{
	return (!trap && equal(name, "people_", 7)) ? PLUGIN_HANDLED : PLUGIN_CONTINUE
}

public plugin_precache()
{
	precache_sound("items/gunpickup2.wav")
	precache_sound("items/ammopickup2.wav")
}

public plugin_cfg()
{
	g_pBuildTime = get_cvar_pointer("bb_build_time")
	g_Brain = cvar_exists("ls_mode_ver") != 0
	g_Walls = g_Brain && get_cvar_num("ls_mode_ver") >= 5
	// (classes and the shop need Loner-Strike's Base Builder, with bb_bot_class / bb_bot_buy)
	g_Shop = cvar_exists("bb_bot_weapon_min") != 0
	if (g_Brain)
		server_cmd("ls_mode set basebuilder")
	// (gm_botnav reads the mesh in its plugin_cfg: work the base out a moment later)
	set_task(1.5, "task_plan", TASK_PLAN)
	set_task(TICK, "task_tick", TASK_TICK, _, _, "b")
}

public plugin_end()
{
	if (g_Brain)
		server_cmd("ls_mode reset all")
}

public client_putinserver(id)
{
	g_Style[id] = -1
	g_Class[id] = -1
	reset_bot(id)
}

public client_disconnected(id)
{
	drop_block(id, false)
	reset_bot(id)
}

reset_bot(id)
{
	g_Task[id] = T_NONE
	g_TBlk[id] = -1
	g_TOp[id] = -1
	g_NextJob[id] = 0.0
	g_ZTarget[id] = -1
	g_ZUntil[id] = 0.0
	g_ZBash[id] = false
	g_Told[id] = false
	g_DoorHold[id] = false
	g_NextPower[id] = 0.0
	g_Retry[id] = 0
	g_Placed[id] = 0
	g_FellBack[id] = false
	g_Bought[id] = 0
	g_PlanS[id] = g_PlanA[id] = 0.0
}

stock dbg(const fmt[], any:...)
{
	if (!get_pcvar_num(g_pDebug))
		return
	new msg[192]
	vformat(msg, charsmax(msg), fmt, 2)
	log_amx("[botbuild] %s", msg)
}

// ===========================================================================
// Small helpers
// ===========================================================================

Float:dist2d(const Float:a[3], const Float:b[3])
{
	return floatsqroot((a[0] - b[0]) * (a[0] - b[0]) + (a[1] - b[1]) * (a[1] - b[1]))
}

Float:area_size(a)
{
	return (g_X1[a] - g_X0[a]) * (g_Y1[a] - g_Y0[a])
}

bool:human_bot(id)
{
	return is_user_alive(id) && is_user_bot(id) && get_user_team(id) == USER_HUMAN
}

vec_copy(const Float:src[3], Float:dst[3])
{
	dst[0] = src[0]; dst[1] = src[1]; dst[2] = src[2]
}

// where a block's middle is now
block_center(b, Float:c[3])
{
	new Float:o[3]
	pev(g_BEnt[b], pev_origin, o)
	c[0] = o[0] + g_BOff[b][0]; c[1] = o[1] + g_BOff[b][1]; c[2] = o[2] + g_BOff[b][2]
}

// a block's middle put there
set_block_center(b, const Float:c[3])
{
	new Float:o[3]
	o[0] = c[0] - g_BOff[b][0]; o[1] = c[1] - g_BOff[b][1]; o[2] = c[2] - g_BOff[b][2]
	engfunc(EngFunc_SetOrigin, g_BEnt[b], o)
}

// a spot across an opening: "along" its line, "across" from it (+ inside), on its floor
op_point(o, Float:along, Float:across, Float:out[3])
{
	new k = g_Act[g_S]
	if (g_OpAxis[k][o] == 0)
	{
		out[0] = along
		out[1] = g_OpLine[k][o] + g_OpIn[k][o] * across
	}
	else
	{
		out[0] = g_OpLine[k][o] + g_OpIn[k][o] * across
		out[1] = along
	}
	out[2] = g_OpZ[k][o] + 8.0
}

Float:op_mid(o)
{
	return (g_OpA0[g_Act[g_S]][o] + g_OpA1[g_Act[g_S]][o]) * 0.5
}

bool:in_base(id)
{
	if (g_Act[g_S] < 0)
		return false
	new Float:p[3]
	pev(id, pev_origin, p)
	new a = botnav_area_at(p)
	return a >= 0 && a < g_AN && (g_InBase[a] & (1 << g_Act[g_S]))
}

// anyone alive standing in this box
bool:box_taken(const Float:lo[3], const Float:hi[3])
{
	new Float:pl[3], Float:ph[3]
	for (new p = 1; p <= MaxClients; p++)
	{
		if (!is_user_alive(p))
			continue
		pev(p, pev_absmin, pl)
		pev(p, pev_absmax, ph)
		if (pl[0] < hi[0] && ph[0] > lo[0] && pl[1] < hi[1] && ph[1] > lo[1] && pl[2] < hi[2] && ph[2] > lo[2])
			return true
	}
	return false
}

bool:sees(id, const Float:at[3], ent)
{
	new Float:eye[3], Float:ofs[3]
	pev(id, pev_origin, eye)
	pev(id, pev_view_ofs, ofs)
	eye[2] += ofs[2]
	new tr = create_tr2()
	engfunc(EngFunc_TraceLine, eye, at, IGNORE_MONSTERS, id, tr)
	new Float:f
	get_tr2(tr, TR_flFraction, f)
	new hit = get_tr2(tr, TR_pHit)
	free_tr2(tr)
	return f >= 0.98 || hit == ent
}

// ===========================================================================
// The mesh and the base candidates (once a map, spread over a few ticks)
// ===========================================================================

public task_plan()
{
	if (g_Plan == 0)
	{
		if (!botnav_has_mesh() || !load_mesh())
		{
			g_Plan = -1
			log_amx("[botbuild] no bot navigation for this map: bots play Base Builder without building")
			return
		}
		g_Plan = 1
		g_SeedAt = 0
		g_SeedStep = max(1, g_AN / SEED_MAX)
		g_CandN = 0
		g_SpotAt = 0
		read_spots()
		if (g_SpotN)
		{
			set_task(0.05, "task_plan", TASK_PLAN)
			return
		}
	}
	if (g_Plan != 1)
		return
	// the Base spots first (one a tick); the bots' own picks only when there are none to use
	if (g_SpotAt < g_SpotN)
	{
		try_spot(g_SpotAt++)
		if (g_SpotAt >= g_SpotN)
		{
			g_Marked = g_CandN > 0
			if (g_Marked)
				g_SeedAt = g_AN
			else
				log_amx("[botbuild] none of the map's Base spots can be used: bots pick their own places")
		}
		set_task(0.05, "task_plan", TASK_PLAN)
		return
	}
	new done
	while (g_SeedAt < g_AN && done < SEEDS_PER_TICK)
	{
		try_seed(g_SeedAt)
		g_SeedAt += g_SeedStep
		done++
	}
	if (g_SeedAt < g_AN)
	{
		set_task(0.05, "task_plan", TASK_PLAN)
		return
	}
	g_Plan = g_CandN > 0 ? 2 : -1
	for (new k = 0; k < g_CandN; k++)
	{
		for (new r = 0; r < g_RegN[k]; r++)
			g_InBase[g_Reg[k][r]] |= 1 << k
		if (g_Marked)
			log_amx("[botbuild] base %d at %.0f %.0f %.0f, Base spot %d: %d areas, %d openings, score %.1f", k, g_Center[k][0], g_Center[k][1], g_Center[k][2],
				g_CandSpot[k], g_RegN[k], g_OpN[k], g_CandScore[k])
		else
			log_amx("[botbuild] base %d at %.0f %.0f %.0f: %d areas, %d openings, score %.1f", k, g_Center[k][0], g_Center[k][1], g_Center[k][2],
				g_RegN[k], g_OpN[k], g_CandScore[k])
	}
	if (g_Plan < 0)
		log_amx("[botbuild] no place to build a base found on this map")
}

bool:load_mesh()
{
	g_AN = min(botnav_area_count(), MAX_AREAS)
	if (g_AN <= 0)
		return false
	new Float:lo[3], Float:hi[3], Float:c[3]
	// both ways of every link (a drop into the base is a way in too)
	new n = 0
	for (new a = 0; a < g_AN; a++)
	{
		botnav_area_box(a, lo, hi)
		g_X0[a] = lo[0]; g_Y0[a] = lo[1]; g_X1[a] = hi[0]; g_Y1[a] = hi[1]
		botnav_area(a, c)
		g_Z[a] = c[2]
		g_Mark[a] = 0
		g_InBase[a] = 0
	}
	// (counting first: links out plus links in)
	arrayset(g_Deg, 0, MAX_AREAS)
	for (new a = 0; a < g_AN; a++)
	{
		new exits = botnav_area(a, c) >> 8
		for (new i = 0; i < exits; i++)
		{
			new b = botnav_area_link(a, i)
			if (b < 0 || b >= g_AN || b == a)
				continue
			g_Deg[a]++
			g_Deg[b]++
		}
	}
	for (new a = 0; a < g_AN; a++)
	{
		g_AdjFirst[a] = n
		n += g_Deg[a]
		if (n > MAX_ADJ)
			return false
		g_Deg[a] = g_AdjFirst[a]
	}
	g_AdjFirst[g_AN] = n
	for (new a = 0; a < g_AN; a++)
	{
		new exits = botnav_area(a, c) >> 8
		for (new i = 0; i < exits; i++)
		{
			new b = botnav_area_link(a, i)
			if (b < 0 || b >= g_AN || b == a)
				continue
			g_Adj[g_Deg[a]++] = b
			g_Adj[g_Deg[b]++] = a
		}
	}

	// walking distances from the builders' spawn and from the zombies'
	new Float:hs[3], Float:zs[3]
	if (!spawn_spot("info_player_start", hs) || !spawn_spot("info_player_deathmatch", zs))
		return false
	botnav_flood(0, hs)
	botnav_flood(1, zs)
	for (new a = 0; a < g_AN; a++)
	{
		g_DH[a] = botnav_flood_dist(0, a)
		g_DZ[a] = botnav_flood_dist(1, a)
	}
	// the zombies' side: no nearer the zombies than the barrier is (the mesh goes through it:
	// it was learned with the barrier open), or nearer them than the builders without one
	new Float:bar = -1.0
	new barrier = engfunc(EngFunc_FindEntityByString, -1, "targetname", "barrier")
	if (barrier > 0)
	{
		new Float:bl[3], Float:bh[3], Float:bc[3]
		pev(barrier, pev_absmin, bl)
		pev(barrier, pev_absmax, bh)
		bc[0] = (bl[0] + bh[0]) * 0.5; bc[1] = (bl[1] + bh[1]) * 0.5; bc[2] = bl[2] + 16.0
		new ba = botnav_area_at(bc)
		if (ba >= 0 && ba < g_AN)
			bar = g_DZ[ba]
	}
	for (new a = 0; a < g_AN; a++)
	{
		if (g_DZ[a] < 0.0)
			g_ZSide[a] = false
		else if (bar >= 0.0)
			g_ZSide[a] = g_DZ[a] <= bar + 48.0
		else
			g_ZSide[a] = g_DH[a] < 0.0 || g_DZ[a] < g_DH[a]
	}
	return true
}

bool:spawn_spot(const classname[], Float:out[3])
{
	new ent = engfunc(EngFunc_FindEntityByString, -1, "classname", classname)
	if (ent <= 0)
		return false
	pev(ent, pev_origin, out)
	return true
}

// how much room a base needs: the builders who share it (a big team splits into two camps).
// Good bases are small: a tight box everyone fits in, walled thick, beats a big one with gaps
Float:room_needed()
{
	new n
	for (new p = 1; p <= MaxClients; p++)
		if (is_user_connected(p) && get_user_team(p) == USER_HUMAN)
			n++
	if (n >= get_pcvar_num(g_pSplit))
		n = (n + 1) / 2
	return floatclamp(float(max(n, 3)) * 5000.0, 16000.0, 60000.0)
}

// (not the spawn itself: a base there walls the spawn's way out, which servers don't allow)
bool:seed_ok(a)
{
	return g_DH[a] >= 160.0 && !g_ZSide[a]
}

try_seed(s)
{
	if (!seed_ok(s) || g_DH[s] > 3500.0)
		return
	new Float:need = room_needed()
	if (area_size(s) > need)
		return
	// grow: each time the next area that leaves the fewest ways out
	g_Stamp++
	g_TmpN = 1
	g_Tmp[0] = s
	g_Mark[s] = g_Stamp
	new Float:size = area_size(s)
	while (g_TmpN < MAX_REG && size < need)
	{
		new best = -1, bestVal = 99999, Float:bestSize = 0.0
		for (new r = 0; r < g_TmpN; r++)
		{
			new a = g_Tmp[r]
			for (new i = g_AdjFirst[a]; i < g_AdjFirst[a + 1]; i++)
			{
				new b = g_Adj[i]
				if (g_Mark[b] == g_Stamp || !seed_ok(b) || floatabs(g_Z[b] - g_Z[s]) > 72.0 || area_size(b) > need * 0.8)
					continue
				new into, out
				for (new j = g_AdjFirst[b]; j < g_AdjFirst[b + 1]; j++)
				{
					if (g_Mark[g_Adj[j]] == g_Stamp)
						into++
					else
						out++
				}
				new val = out - into
				if (val < bestVal || (val == bestVal && area_size(b) > bestSize))
				{
					best = b
					bestVal = val
					bestSize = area_size(b)
				}
			}
		}
		if (best < 0)
			break
		g_Mark[best] = g_Stamp
		g_Tmp[g_TmpN++] = best
		size += area_size(best)
	}
	score_pocket(s, size, need)
}

// The openings of the pocket in g_Tmp, worked out into candidate slot k (or only counted for
// the score when k is -1): where it meets the areas around it
new g_ON, g_OAxis[MAX_OPEN * 2], g_OIn[MAX_OPEN * 2], bool:g_OWall[MAX_OPEN * 2]
new Float:g_OLine[MAX_OPEN * 2], Float:g_OA0[MAX_OPEN * 2], Float:g_OA1[MAX_OPEN * 2], Float:g_OZ[MAX_OPEN * 2], Float:g_OOut[MAX_OPEN * 2]

bool:pocket_openings()
{
	g_ON = 0
	for (new r = 0; r < g_TmpN; r++)
	{
		new a = g_Tmp[r]
		for (new i = g_AdjFirst[a]; i < g_AdjFirst[a + 1]; i++)
		{
			new b = g_Adj[i]
			if (g_Mark[b] == g_Stamp)
				continue
			new axis, inw, Float:line, Float:o0, Float:o1, bool:wall = true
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
			{
				// (not side by side: a jump or a drop - held, not walled)
				wall = false
				axis = 0; inw = g_Y0[a] > g_Y0[b] ? 1 : -1; line = (g_Y0[a] + g_Y1[a]) * 0.5
				o0 = (g_X0[a] + g_X1[a]) * 0.5 - 32.0; o1 = o0 + 64.0
			}
			if (o1 - o0 < 16.0 || floatabs(g_Z[b] - g_Z[a]) > 48.0)
				wall = false
			if (o1 - o0 < 16.0)
				o1 = o0 + 32.0
			// the same opening again (another area along the same doorway): one opening
			new merged = -1
			for (new o = 0; o < g_ON; o++)
			{
				if (g_OAxis[o] == axis && g_OIn[o] == inw && floatabs(g_OLine[o] - line) <= 4.0 && o0 <= g_OA1[o] + 8.0 && o1 >= g_OA0[o] - 8.0)
				{
					merged = o
					break
				}
			}
			if (merged >= 0)
			{
				g_OA0[merged] = floatmin(g_OA0[merged], o0)
				g_OA1[merged] = floatmax(g_OA1[merged], o1)
				g_OWall[merged] = g_OWall[merged] && wall
				if (g_DH[b] >= 0.0 && g_DH[b] < g_OOut[merged])
					g_OOut[merged] = g_DH[b]
				continue
			}
			if (g_ON >= sizeof g_OAxis)
				return false
			g_OAxis[g_ON] = axis; g_OIn[g_ON] = inw; g_OLine[g_ON] = line
			g_OA0[g_ON] = o0; g_OA1[g_ON] = o1; g_OWall[g_ON] = wall
			g_OZ[g_ON] = g_Z[a]
			g_OOut[g_ON] = g_DH[b] >= 0.0 ? g_DH[b] : 99999.0
			g_ON++
		}
	}
	for (new o = 0; o < g_ON; o++)
		if (g_OA1[o] - g_OA0[o] > 512.0)
			g_OWall[o] = false
	return g_ON > 0 && g_ON <= POCKET_OPEN
}

score_pocket(s, Float:size, Float:need)
{
	if (!pocket_openings())
		return
	new Float:score = pocket_score(size, need)
	score += g_DH[s] / 1000.0
	if (g_DZ[s] >= 0.0)
		score += floatmax(0.0, 1500.0 - g_DZ[s]) / 500.0

	new Float:c[3]
	pocket_center(c)
	// the three best, each its own place
	new slot = -1
	for (new k = 0; k < g_CandN; k++)
	{
		if (dist2d(c, g_Center[k]) < 300.0 && floatabs(c[2] - g_Center[k][2]) < 100.0)
		{
			if (score < g_CandScore[k])
				slot = k
			else
				return
			break
		}
	}
	if (slot < 0)
	{
		if (g_CandN < MAX_AUTO)
			slot = g_CandN++
		else
		{
			new worst = 0
			for (new k = 1; k < g_CandN; k++)
				if (g_CandScore[k] > g_CandScore[worst])
					worst = k
			if (score >= g_CandScore[worst])
				return
			slot = worst
		}
	}
	keep_pocket(slot, score)
}

// How good the pocket in g_Tmp is to wall up (less is better): its openings, how much wall
Float:pocket_score(Float:size, Float:need)
{
	new Float:score = float(g_ON)
	new held, Float:wall
	for (new o = 0; o < g_ON; o++)
	{
		if (g_OWall[o])
		{
			score += (g_OA1[o] - g_OA0[o]) / 96.0
			wall += g_OA1[o] - g_OA0[o]
		}
		else
		{
			score += 4.0
			held++
		}
	}
	// (more wall than a box of about a dozen blocks closes: the walls come out thin or short)
	if (wall > 480.0)
		score += (wall - 480.0) / 48.0
	if (held > 1)
		score += 4.0
	if (size < need * 0.6)
		score += 2.0
	// (every way out held, none built: not much of a Base Builder base)
	if (held == g_ON)
		score += 3.0
	// (nor one whose only wall is its doorway: the door takes it all and nothing gets built -
	// bb_aztec's best pockets were a single 24-50 unit doorway, 0 blocks a round)
	else if (wall < DOOR_W + 3.0 * CELL)
		score += 6.0
	return score
}

// The pocket in g_Tmp as candidate base slot
keep_pocket(slot, Float:score)
{
	new Float:c[3]
	pocket_center(c)
	g_CandScore[slot] = score
	vec_copy(c, g_Center[slot])
	g_RegN[slot] = g_TmpN
	for (new r = 0; r < g_TmpN; r++)
		g_Reg[slot][r] = g_Tmp[r]
	g_OpN[slot] = g_ON
	g_OpN0[slot] = g_ON
	for (new o = 0; o < g_ON; o++)
	{
		g_OpInner[slot][o] = false
		g_OpAxis[slot][o] = g_OAxis[o]; g_OpIn[slot][o] = g_OIn[o]; g_OpLine[slot][o] = g_OLine[o]
		g_OpA0[slot][o] = g_OA0[o]; g_OpA1[slot][o] = g_OA1[o]; g_OpZ[slot][o] = g_OZ[o]
		g_OpWall[slot][o] = g_OWall[o]; g_OpOutD[slot][o] = g_OOut[o]
		g_OpTop[slot][o] = 0.0
	}
}

// ---- Base spots ----------------------------------------------------------------------------

// The places marked for bases: the "base x y z" lines of the map's hints file (the bot brain
// reads the other kinds and skips these). Only read here; try_spot makes bases of them
read_spots()
{
	g_SpotN = 0
	new hints = get_cvar_pointer("bot_ls_hints")
	if (hints && get_pcvar_float(hints) <= 0.0)
		return
	new map[64], path[96]
	get_mapname(map, charsmax(map))
	formatex(path, charsmax(path), "maps/%s.lsh", map)
	// (the game's own files first, then wherever else it looks: cstrike_downloads and so on)
	new f = fopen(path, "rt")
	if (!f)
		f = fopen(path, "rt", true)
	if (!f)
		return
	new line[256], kind[16], at[3][24], no, bool:head, bool:rest
	for (new n = 0; n < 4096 && fgets(f, line, charsmax(line)) > 0; n++)
	{
		// (the rest of a line longer than this reads: a route's points)
		new bool:skip = rest
		new len = strlen(line)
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
		kind[0] = at[0][0] = at[1][0] = at[2][0] = 0
		parse(line, kind, charsmax(kind), at[0], charsmax(at[]), at[1], charsmax(at[]), at[2], charsmax(at[]))
		if (!equal(kind, "base"))
			continue
		no++
		if (g_SpotN >= MAX_SPOT)
		{
			log_amx("[botbuild] more than %d Base spots: the rest are left out", MAX_SPOT)
			break
		}
		new bool:ok = true
		for (new i = 0; i < 3; i++)
		{
			new end
			new Float:v = strtof(at[i], end)
			if (!end || at[i][end] || !(v > -16384.0 && v < 16384.0))
				ok = false
			g_Spot[g_SpotN][i] = v
		}
		if (!ok)
		{
			log_amx("[botbuild] Base spot %d left out: its line can't be read (%s)", no, line)
			continue
		}
		g_SpotNo[g_SpotN] = no
		g_SpotArea[g_SpotN] = spot_area(g_Spot[g_SpotN])
		g_SpotN++
	}
	fclose(f)
}

// The mesh area a Base spot is on, -1 none (botnav_area_at gives the nearest, however far)
spot_area(const Float:at[3])
{
	new Float:p[3], Float:lo[3], Float:hi[3]
	vec_copy(at, p)
	p[2] += 8.0
	new a = botnav_area_at(p)
	if (a < 0 || a >= g_AN)
		return -1
	botnav_area_box(a, lo, hi)
	if (at[0] < lo[0] - 48.0 || at[0] > hi[0] + 48.0 || at[1] < lo[1] - 48.0 || at[1] > hi[1] + 48.0 || at[2] < lo[2] - 64.0 || at[2] > hi[2] + 128.0)
		return -1
	return a
}

spot_out(i, const why[])
{
	log_amx("[botbuild] Base spot %d (%d %d %d) left out: %s", g_SpotNo[i], floatround(g_Spot[i][0]), floatround(g_Spot[i][1]), floatround(g_Spot[i][2]), why)
	return 0
}

// Another Base spot's place: never taken into this one's base
bool:other_spot(i, area)
{
	for (new j = 0; j < g_SpotN; j++)
		if (j != i && g_SpotArea[j] == area)
			return true
	return false
}

// A base round Base spot i: a pocket grown from the marked place (so it's always in it), as big
// as makes the best walls. Somebody chose the place, so how far it is from either spawn and how
// open it is don't count against it; only what makes a base impossible does
try_spot(i)
{
	new s = g_SpotArea[i]
	if (s < 0)
		return spot_out(i, "there's no bot navigation there")
	// (a mesh learned with the barrier shut: the zombies' side is what only they can walk to)
	if (g_ZSide[s] || (g_DH[s] < 0.0 && g_DZ[s] >= 0.0))
		return spot_out(i, "it's on the zombies' side")
	if (g_DH[s] < 0.0)
		return spot_out(i, "the builders can't walk there")
	if (!seed_ok(s))
		return spot_out(i, "it's the builders' spawn")
	for (new k = 0; k < g_CandN; k++)
	{
		for (new j = 0; j < i; j++)
		{
			if (g_SpotNo[j] != g_CandSpot[k])
				continue
			if (g_SpotArea[j] == s || (dist2d(g_Spot[i], g_Spot[j]) < 200.0 && floatabs(g_Spot[i][2] - g_Spot[j][2]) < 100.0))
				return spot_out(i, fmt("it's the same place as Base spot %d", g_SpotNo[j]))
		}
	}
	if (g_CandN >= MAX_CAND)
		return spot_out(i, fmt("%d are used at most", MAX_CAND))

	// the way it grows (as try_seed, a little freer)
	new Float:need = room_needed()
	new grown[MAX_REG], n = 1
	new Float:size = area_size(s)
	g_Stamp++
	g_Mark[s] = g_Stamp
	grown[0] = s
	while (n < MAX_REG && size < need * 1.5)
	{
		new best = -1, bestVal = 99999, Float:bestSize = 0.0
		for (new r = 0; r < n; r++)
		{
			new a = grown[r]
			for (new e = g_AdjFirst[a]; e < g_AdjFirst[a + 1]; e++)
			{
				new b = g_Adj[e]
				if (g_Mark[b] == g_Stamp || !seed_ok(b) || floatabs(g_Z[b] - g_Z[s]) > 128.0 || area_size(b) > need || g_InBase[b] || other_spot(i, b))
					continue
				new into, out
				for (new j = g_AdjFirst[b]; j < g_AdjFirst[b + 1]; j++)
				{
					if (g_Mark[g_Adj[j]] == g_Stamp)
						into++
					else
						out++
				}
				new val = out - into
				if (val < bestVal || (val == bestVal && area_size(b) > bestSize))
				{
					best = b
					bestVal = val
					bestSize = area_size(b)
				}
			}
		}
		if (best < 0)
			break
		g_Mark[best] = g_Stamp
		grown[n++] = best
		size += area_size(best)
	}
	// every size it had on the way is a base it could be: the best of them that blocks can close
	new Float:score[MAX_REG]
	size = 0.0
	for (new r = 0; r < n; r++)
	{
		size += area_size(grown[r])
		pocket_of(grown, r + 1)
		score[r] = -1.0
		if (!pocket_openings())
			continue
		score[r] = pocket_score(size, need)
		// (too small for the builders who share it)
		if (size < need * 0.6)
			score[r] += 6.0 * (1.0 - size / (need * 0.6))
	}
	for (new t = 0; t < SPOT_TRIES; t++)
	{
		new best = -1
		for (new r = 0; r < n; r++)
			if (score[r] >= 0.0 && (best < 0 || score[r] < score[best]))
				best = r
		if (best < 0)
			break
		pocket_of(grown, best + 1)
		pocket_openings()
		keep_pocket(g_CandN, score[best])
		// (its openings as they are in the map, not only in the mesh)
		g_S = 0
		g_Act[0] = g_CandN
		new walls, held
		for (new o = 0; o < g_OpN[g_CandN]; o++)
		{
			fit_opening(o)
			if (g_OpWall[g_CandN][o])
				walls++
			else
				held++
		}
		g_Act[0] = -1
		if (walls && walls >= held)
		{
			for (new r = 0; r <= best; r++)
				g_InBase[grown[r]] |= 1 << g_CandN
			g_CandSpot[g_CandN++] = g_SpotNo[i]
			return 1
		}
		score[best] = -1.0
	}
	return spot_out(i, "blocks can't close it off")
}

// The first n areas grown as the pocket in g_Tmp
pocket_of(const grown[MAX_REG], n)
{
	g_Stamp++
	g_TmpN = n
	for (new r = 0; r < n; r++)
	{
		g_Tmp[r] = grown[r]
		g_Mark[grown[r]] = g_Stamp
	}
}

pocket_center(Float:c[3])
{
	// (the biggest area's middle: always on the mesh, unlike the average of an L-shaped room)
	new best = g_Tmp[0]
	for (new r = 1; r < g_TmpN; r++)
		if (area_size(g_Tmp[r]) > area_size(best))
			best = g_Tmp[r]
	c[0] = (g_X0[best] + g_X1[best]) * 0.5
	c[1] = (g_Y0[best] + g_Y1[best]) * 0.5
	c[2] = g_Z[best]
}

// The opening as built: trimmed to the walls either side, its height (the ceiling, at most
// what no zombie jumps), the floor under it
fit_opening(o)
{
	new k = g_Act[g_S]
	new tr = create_tr2()
	new Float:mid = op_mid(o), Float:p[3], Float:q[3], Float:f
	// floor
	op_point(o, mid, -2.0, p)
	p[2] = g_OpZ[k][o] + 40.0
	q = p
	q[2] -= 120.0
	engfunc(EngFunc_TraceLine, p, q, IGNORE_MONSTERS, 0, tr)
	get_tr2(tr, TR_flFraction, f)
	if (f < 1.0)
		g_OpZ[k][o] = p[2] - 120.0 * f
	// ceiling
	op_point(o, mid, -2.0, p)
	p[2] = g_OpZ[k][o] + 8.0
	q = p
	q[2] += 200.0
	engfunc(EngFunc_TraceLine, p, q, IGNORE_MONSTERS, 0, tr)
	get_tr2(tr, TR_flFraction, f)
	g_OpTop[k][o] = floatmin(8.0 + 200.0 * f - 4.0, 112.0)
	// sides: along the line at waist height, from the middle out
	if (g_OpWall[k][o])
	{
		for (new side = -1; side <= 1; side += 2)
		{
			new Float:end = side < 0 ? g_OpA0[k][o] - 8.0 : g_OpA1[k][o] + 8.0
			op_point(o, mid, -4.0, p)
			op_point(o, end, -4.0, q)
			p[2] = q[2] = g_OpZ[k][o] + 36.0
			engfunc(EngFunc_TraceLine, p, q, IGNORE_MONSTERS, 0, tr)
			get_tr2(tr, TR_flFraction, f)
			if (f < 1.0)
			{
				new Float:at = mid + (end - mid) * f
				if (side < 0)
					g_OpA0[k][o] = floatmax(g_OpA0[k][o], at)
				else
					g_OpA1[k][o] = floatmin(g_OpA1[k][o], at)
			}
		}
		if (g_OpA1[k][o] - g_OpA0[k][o] < 24.0 || g_OpTop[k][o] < 40.0)
			g_OpWall[k][o] = false
	}
	free_tr2(tr)
}

// ===========================================================================
// Rounds
// ===========================================================================

public ev_newround()
{
	end_build()
	remove_task(TASK_WATCH)
	g_ActN = 0
	g_Act[0] = g_Act[1] = -1
	g_Building = false
	for (new id = 1; id <= 32; id++)
		reset_bot(id)
	if (g_Brain)
	{
		server_cmd("ls_mode reset")
		if (g_Walls)
			server_cmd("ls_mode wall_clear")
	}
}

// The human bots now, and how many
human_bots(list[32])
{
	new n
	for (new id = 1; id <= MaxClients; id++)
		if (is_user_connected(id) && is_user_bot(id) && get_user_team(id) == USER_HUMAN)
			list[n++] = id
	return n
}

public bb_start_build()
{
	if (!get_pcvar_num(g_pOn) || g_Plan != 2)
		return
	if (g_Brain)
	{
		server_cmd("ls_mode nobuy 1")
		server_cmd("ls_mode phase peace")
		if (g_Walls)
			server_cmd("ls_mode wall_clear")
	}
	// the base: the best one most rounds, now and then one of the others
	new order[MAX_CAND]
	for (new k = 0; k < g_CandN; k++)
		order[k] = k
	for (new i = 0; i < g_CandN; i++)
		for (new j = i + 1; j < g_CandN; j++)
			if (g_CandScore[order[j]] < g_CandScore[order[i]])
			{
				new t = order[i]; order[i] = order[j]; order[j] = t
			}
	new r = random_num(1, 100), first = 0
	if (g_CandN > 1 && r > 60)
		first = 1
	if (g_CandN > 2 && r > 85)
		first = 2
	// (Base spots: any of them, not the last round's again)
	if (g_Marked)
	{
		for (new i = g_CandN - 1; i > 0; i--)
		{
			new j = random(i + 1), t = order[i]
			order[i] = order[j]
			order[j] = t
		}
		first = g_CandN > 1 && order[0] == g_LastSpot ? 1 : 0
		g_LastSpot = order[first]
	}
	g_ActN = 1
	g_Act[0] = order[first]
	g_Act[1] = -1
	// a big team splits up: a second base (the best of the others, well away from the first),
	// each with its own builders, as a full pub ends up with two or three camps
	new bots[32]
	new nb = human_bots(bots)
	if (nb >= get_pcvar_num(g_pSplit) && g_CandN > 1)
	{
		for (new i = 0; i < g_CandN && g_ActN < 2; i++)
		{
			new k = order[i]
			if (k != g_Act[0] && (g_Marked || get_distance_f(g_Center[k], g_Center[g_Act[0]]) > 500.0))
				g_Act[g_ActN++] = k
		}
	}
	for (g_S = 0; g_S < g_ActN; g_S++)
	{
		start_slot()
		if (g_Marked)
			log_amx("[botbuild] building base %d, at Base spot %d", g_Act[g_S], g_CandSpot[g_Act[g_S]])
	}

	collect_blocks()
	new Float:secs = g_pBuildTime ? get_pcvar_float(g_pBuildTime) : 90.0
	g_BuildEnd = get_gametime() + secs
	g_Building = true
	// (the bots dealt out to the bases in turn, from a random start: about half each)
	new deal = random(2)
	for (new i = nb - 1; i > 0; i--)
	{
		new j = random(i + 1), t = bots[i]
		bots[i] = bots[j]
		bots[j] = t
	}
	for (new id = 1; id <= MaxClients; id++)
		reset_bot(id)
	for (new i = 0; i < nb; i++)
	{
		new id = bots[i]
		g_BotBase[id] = g_ActN > 1 ? (i + deal) % 2 : 0
		if (g_Style[id] < 0)
		{
			new s = random_num(1, 100)
			g_Style[id] = s <= 50 ? S_WORKER : s <= 80 ? S_HELPER : S_LAZY
		}
		// (what it means to put in: the lazy stop there, the others keep on while their base has
		// a gap - pick_job)
		g_Quota[id] = g_Style[id] == S_WORKER ? random_num(5, 8) : g_Style[id] == S_HELPER ? random_num(3, 5) : random_num(0, 2)
		g_Jit[id] = g_Style[id] == S_WORKER ? 3.0 : g_Style[id] == S_HELPER ? 6.0 : 12.0
		// (a moment to look around first, as people do)
		g_NextJob[id] = get_gametime() + random_float(1.0, 5.0)
	}
	// each base's sealer: its best builder (not a lazy one) stays at the walls - takes what the
	// others fetch and puts it in, fills the gaps and checks the walls at the end; the others fetch
	for (new sl = 0; sl < g_ActN; sl++)
	{
		g_Sealer[sl] = 0
		new Float:best = -1.0
		for (new i = 0; i < nb; i++)
		{
			new id = bots[i]
			if (g_BotBase[id] != sl || g_Style[id] == S_LAZY)
				continue
			new Float:v = float(bot_skill(id)) * 2.0 + (g_Style[id] == S_WORKER ? 2.0 : 0.0) + random_float(0.0, 1.5)
			if (v > best)
			{
				best = v
				g_Sealer[sl] = id
			}
		}
		// (only with someone to fetch for it)
		new mates
		for (new i = 0; i < nb; i++)
			if (g_BotBase[bots[i]] == sl && bots[i] != g_Sealer[sl] && g_Style[bots[i]] != S_LAZY)
				mates++
		if (!mates)
			g_Sealer[sl] = 0
		if (g_Sealer[sl])
		{
			g_Quota[g_Sealer[sl]] = 99
			g_Jit[g_Sealer[sl]] = 2.0
		}
	}
	arrayset(g_Stat, 0, ST_COUNT)
	remove_task(TASK_CHECK)
	set_task(2.0, "task_check", TASK_CHECK, _, _, "b")
	dbg("build: %d base(s) (%d, %d), %d builders, %d blocks, sealers %d %d", g_ActN, g_Act[0], g_Act[1], nb, g_BN, g_Sealer[0], g_Sealer[1])
}

// How good a player the bot is (gm_people: 0 newbie - 3 pro; 1 without it), and who it is
// (0 regular, 1 drifter, 2 admin, 3 clan, 4 mostly afk)
bot_skill(id)
{
	if (LibraryExists("gm_people", LibType_Library))
	{
		new v = people_get(id, "skill")
		if (v >= 0)
			return clamp(v, 0, 3)
	}
	return 1
}

bot_role(id)
{
	if (LibraryExists("gm_people", LibType_Library))
	{
		new v = people_get(id, "role")
		if (v >= 0)
			return v
	}
	return 1
}

// A base for this round, in slot g_S: its openings fitted, its door, its wall plan
start_slot()
{
	new k = g_Act[g_S]
	g_OpN[k] = g_OpN0[k]
	for (new o = 0; o < g_OpN[k]; o++)
	{
		fit_opening(o)
		g_Workers[g_S][o] = 0
		g_Sealed[g_S][o] = false
	}
	g_BreachUntil[g_S] = 0.0
	g_FrostAt[g_S] = 0.0
	// the door: the walled opening nearest the builders' spawn keeps a gap a player wide
	g_DoorOp[g_S] = -1
	for (new o = 0; o < g_OpN[k]; o++)
		if (g_OpWall[k][o] && (g_DoorOp[g_S] < 0 || g_OpOutD[k][o] < g_OpOutD[k][g_DoorOp[g_S]]))
			g_DoorOp[g_S] = o
	for (new o = 0; o < g_OpN[k]; o++)
	{
		g_Cells[g_S][o] = g_OpWall[k][o] ? min(CELLS, floatround((g_OpA1[k][o] - g_OpA0[k][o]) / CELL, floatround_ceil)) : 0
		for (new c = 0; c < g_Cells[g_S][o]; c++)
			g_H[g_S][o][c] = 0.0
	}
	g_DoorBots[g_S] = 0
	if (g_DoorOp[g_S] >= 0)
	{
		// (in the middle, or a little off it - people don't measure)
		new o = g_DoorOp[g_S]
		new Float:w = g_OpA1[k][o] - g_OpA0[k][o]
		new Float:dc = w * 0.5 + random_float(-0.2, 0.2) * floatmax(0.0, w - DOOR_W - 32.0)
		for (new c = 0; c < g_Cells[g_S][o]; c++)
		{
			new Float:c0 = c * CELL, Float:c1 = c0 + CELL
			if (c1 > dc - DOOR_W * 0.5 && c0 < dc + DOOR_W * 0.5)
				g_H[g_S][o][c] = -1.0
		}
	}
	// the inner layer: blocks left once every wall is up thicken the one the zombies reach first
	// (not the door's), right behind it
	g_Inner[g_S] = -1
	new Float:nearest = 999999.0, src = -1
	for (new o = 0; o < g_OpN[k]; o++)
	{
		if (!g_OpWall[k][o] || o == g_DoorOp[g_S])
			continue
		new Float:p[3]
		op_point(o, op_mid(o), -64.0, p)
		new a = botnav_area_at(p)
		new Float:dz = (a >= 0 && a < g_AN && g_DZ[a] >= 0.0) ? g_DZ[a] : 99999.0
		if (dz < nearest)
		{
			nearest = dz
			src = o
		}
	}
	if (src >= 0 && g_OpN[k] < MAX_OPEN)
	{
		new n = g_OpN[k]++
		g_OpAxis[k][n] = g_OpAxis[k][src]; g_OpIn[k][n] = g_OpIn[k][src]; g_OpLine[k][n] = g_OpLine[k][src]
		g_OpA0[k][n] = g_OpA0[k][src]; g_OpA1[k][n] = g_OpA1[k][src]; g_OpZ[k][n] = g_OpZ[k][src]
		g_OpTop[k][n] = g_OpTop[k][src]; g_OpWall[k][n] = true; g_OpOutD[k][n] = g_OpOutD[k][src]
		g_OpInner[k][n] = true
		g_Cells[g_S][n] = g_Cells[g_S][src]
		for (new c = 0; c < g_Cells[g_S][n]; c++)
			g_H[g_S][n][c] = 0.0
		g_Workers[g_S][n] = 0
		g_Sealed[g_S][n] = false
		g_Inner[g_S] = n
	}
}

// Every outer wall of this base up (nothing left to put in but the inner layer)
bool:outer_done()
{
	new k = g_Act[g_S]
	for (new o = 0; o < g_OpN[k]; o++)
		if (!g_OpInner[k][o] && op_need(o))
			return false
	return true
}

public bb_start_prep()
{
	end_build()
	if (!g_ActN)
		return
	tell_walls()
	report_build("prep")
	// (Base Builder put every builder back at the spawn: in to their spots now - the door's
	// holders picked first, the best of each base's builders)
	pick_door_holders()
	for (new id = 1; id <= MaxClients; id++)
		if (human_bot(id))
			set_task(random_float(0.2, 1.5), "task_defend", id)
}

public bb_start_release()
{
	if (g_Brain)
		server_cmd("ls_mode phase fight")
	g_ReleaseAt = get_gametime()
	if (!g_ActN)
		return
	tell_walls()
	report_build("release")
	set_task(12.0, "task_watch", TASK_WATCH)
	set_task(40.0, "task_watch", TASK_WATCH)
	for (new id = 1; id <= MaxClients; id++)
	{
		if (!is_user_alive(id) || !is_user_bot(id))
			continue
		if (get_user_team(id) == USER_ZOMBIE)
			zombie_spawned(id)
		else if (!g_Told[id])
			task_defend(id)
		// (the shop opens with the fight: what each would get, a moment apart)
		remove_task(id + TASK_SHOP)
		set_task(random_float(1.0, 6.0), "task_shop", id + TASK_SHOP)
	}
}

public bb_spawned(id, first)
{
	#pragma unused first
	if (!is_user_bot(id))
		return
	// (killed while building, or put back at the spawn: whatever it was doing is off)
	g_S = g_BotBase[id]
	drop_block(id, false)
	if (g_TBlk[id] >= 0 || g_TOp[id] >= 0)
		give_up(id, false)
	g_Task[id] = T_NONE
	g_DoorHold[id] = false
	// (what it had bought died with it)
	g_Bought[id] = 0
	if (!g_Brain)
		return
	// (its goals from before are off too: Base Builder swaps the teams, and a builder's defend
	// at the base outranked the go_hold it got as a zombie - zombies stood in the builders' spots)
	server_cmd("ls_mode goal_clear %d", id)
	if (get_user_team(id) == USER_ZOMBIE)
	{
		server_cmd("ls_mode role %d zombie", id)
		if (bb_game())
		{
			zombie_spawned(id)
			remove_task(id + TASK_SHOP)
			set_task(random_float(1.0, 4.0), "task_shop", id + TASK_SHOP)
		}
	}
	else
	{
		server_cmd("ls_mode role %d -", id)
		if (g_ActN && (bb_prep() || bb_game()))
			set_task(random_float(0.3, 1.2), "task_defend", id)
	}
}

// Where the door's holders are, in the server log (for sims: how well they hold)
public task_watch()
{
	if (!bb_game())
		return
	new Float:at[3], name[32]
	for (new id = 1; id <= MaxClients; id++)
	{
		if (!human_bot(id) || !g_DoorHold[id])
			continue
		g_S = g_BotBase[id] < g_ActN ? g_BotBase[id] : 0
		pev(id, pev_origin, at)
		new a = botnav_area_at(at)
		get_user_name(id, name, charsmax(name))
		log_amx("[botbuild] door holder %s: %.0f from its spot, %s the base", name, get_distance_f(at, g_Post[id]),
			(a >= 0 && a < g_AN && (g_InBase[a] & (1 << g_Act[g_S]))) ? "in" : "out of")
	}
}

// Every block someone built (anyone's: a person's base counts too) is a wall for the brain
tell_walls()
{
	if (!g_Walls)
		return
	new ent = -1, told
	while ((ent = engfunc(EngFunc_FindEntityByString, ent, "classname", "func_wall")) > 0 && told < 160)
	{
		if (!is_block(ent) || !pev(ent, pev_iuser1))
			continue
		server_cmd("ls_mode wall %d 0", ent)
		told++
	}
	dbg("%d walls told", told)
}

bool:is_block(ent)
{
	new target[32]
	pev(ent, pev_targetname, target, charsmax(target))
	return containi(target, "ignore") == -1 && !equal(target, "barrier") && !equal(target, "JUMP")
}

// The map's blocks this round (Base Builder put them all back at the round's start)
collect_blocks()
{
	g_BN = 0
	new ent = -1
	new Float:mins[3], Float:maxs[3], Float:o[3]
	while ((ent = engfunc(EngFunc_FindEntityByString, ent, "classname", "func_wall")) > 0 && g_BN < MAX_BLK)
	{
		if (!is_block(ent) || pev(ent, pev_iuser1) || pev(ent, pev_iuser3))
			continue
		pev(ent, pev_mins, mins)
		pev(ent, pev_maxs, maxs)
		new b = g_BN
		new bool:ok = true
		for (new i = 0; i < 3; i++)
		{
			g_BSize[b][i] = maxs[i] - mins[i]
			g_BOff[b][i] = (mins[i] + maxs[i]) * 0.5
			if (g_BSize[b][i] < 8.0 || g_BSize[b][i] > 320.0)
				ok = false
		}
		if (!ok)
			continue
		// its turned shapes (Base Builder's rotate: each twin points at the next)
		vec_copy(g_BSize[b], g_BTurn[b][0])
		g_BTurns[b] = 1
		new twin = pev(ent, pev_team)
		while (g_BTurns[b] < 4 && twin > MaxClients && twin != ent && pev_valid(twin))
		{
			pev(twin, pev_mins, mins)
			pev(twin, pev_maxs, maxs)
			for (new i = 0; i < 3; i++)
				g_BTurn[b][g_BTurns[b]][i] = maxs[i] - mins[i]
			g_BTurns[b]++
			twin = pev(twin, pev_team)
		}
		pev(ent, pev_origin, o)
		vec_copy(o, g_BHome[b])
		g_BEnt[b] = ent
		g_BState[b] = B_FREE
		g_BBy[b] = 0
		// where to stand to take it
		if (!fetch_spot(b))
			continue
		g_BN++
	}
}

// ===========================================================================
// Building
// ===========================================================================

public task_tick()
{
	if (!get_pcvar_num(g_pOn))
		return
	new Float:now = get_gametime()
	if (g_Building && now > g_BuildEnd - 1.5)
		end_build()
	if (g_ActN && g_Brain && bb_game())
		breach_tick(now)
	for (new id = 1; id <= MaxClients; id++)
	{
		if (!is_user_alive(id) || !is_user_bot(id))
			continue
		if (g_Building && get_user_team(id) == USER_HUMAN)
		{
			// (one that came in after the build started builds at the first base)
			if (g_BotBase[id] >= g_ActN)
				g_BotBase[id] = 0
			g_S = g_BotBase[id]
			build_tick(id, now)
		}
		else if (g_ActN && get_user_team(id) == USER_ZOMBIE && g_Brain && bb_game())
			zombie_tick(id, now)
		else if (g_ActN && get_user_team(id) == USER_HUMAN && bb_game())
			power_tick(id, now)
	}
}

build_tick(id, Float:now)
{
	switch (g_Task[id])
	{
		case T_NONE:
		{
			if (now >= g_NextJob[id])
				pick_job(id, now)
		}
		case T_FETCH: fetch_tick(id, now)
		case T_CARRY: carry_tick(id, now)
		case T_PLACE: place_tick(id, now)
		case T_LOITER:
		{
			// (the lazy and the finished hang about in the base: the brain has them; one who
			// called it a day too soon comes back to a wall the check found short)
			if (now >= g_NextJob[id] && g_Style[id] != S_LAZY && g_BuildEnd - now > 15.0 && g_Placed[id] < max_blocks(id) && !outer_done())
			{
				g_Task[id] = T_NONE
				g_Quota[id] = max(g_Quota[id], 1)
			}
		}
		case T_WAIT:
		{
			// (nothing came: off to fetch one itself)
			if (now > g_TUntil[id])
			{
				g_Task[id] = T_NONE
				g_NextJob[id] = now
				botnav_stop(id)
			}
		}
	}
}

// Whether anything is left to build at an opening (and how much)
op_need(o)
{
	new k = g_Act[g_S], n
	for (new c = 0; c < g_Cells[g_S][o]; c++)
		if (g_H[g_S][o][c] >= 0.0 && g_H[g_S][o][c] < g_OpTop[k][o])
			n++
	return n
}

pick_job(id, Float:now)
{
	new k = g_Act[g_S]
	new bool:sealer = g_Sealer[g_S] == id
	// (enough: the lazy at what they meant to do; the others keep on while a wall of theirs is
	// short, a helper now and then calling it a day; Base Builder's own limit of blocks a player
	// moves; and nothing new started that can't be finished)
	new bool:enough = g_Quota[id] <= 0 && (g_Style[id] == S_LAZY || outer_done() || (g_Style[id] == S_HELPER && random_num(1, 100) <= 35))
	if (enough || g_Placed[id] >= max_blocks(id) || now > g_BuildEnd - 8.0)
	{
		loiter(id)
		return
	}
	// the opening: a worker the one needing most (for the workers on it already), a helper
	// the one a teammate works at; the inner layer only once every wall is up; near the end,
	// a gap first (the walls are checked for those - task_check)
	new best = -1, Float:bestVal = 0.0
	new bool:late = g_BuildEnd - now < 40.0
	new bool:outer = !outer_done()
	new Float:me[3]
	pev(id, pev_origin, me)
	if (g_Style[id] == S_HELPER && !late)
	{
		new Float:near = 99999.0
		for (new p = 1; p <= MaxClients; p++)
		{
			if (p == id || !is_user_alive(p) || get_user_team(p) != USER_HUMAN || g_BotBase[p] != g_BotBase[id] || g_TOp[p] < 0 || g_Task[p] == T_NONE
				|| !op_need(g_TOp[p]) || (outer && g_OpInner[k][g_TOp[p]]))
				continue
			new Float:pp[3]
			pev(p, pev_origin, pp)
			new Float:d = dist2d(me, pp)
			if (d < near)
			{
				near = d
				best = g_TOp[p]
			}
		}
	}
	// (each opening's worth now: a worker the one needing most, near the end a gap first)
	new Float:val[MAX_OPEN]
	for (new o = 0; o < g_OpN[k]; o++)
	{
		val[o] = -1.0
		new need = op_need(o)
		if (!need || (outer && g_OpInner[k][o]))
			continue
		val[o] = float(need) / float(1 + g_Workers[g_S][o]) + random_float(0.0, 2.0)
		if (late && op_gap(o, 0) >= 0)
			val[o] += 6.0
	}
	if (best < 0)
	{
		for (new o = 0; o < g_OpN[k]; o++)
			if (val[o] > bestVal)
			{
				bestVal = val[o]
				best = o
			}
	}
	if (best < 0)
	{
		loiter(id)
		return
	}
	// the sealer stays at the walls while a block's on its way to it (taken off the one carrying
	// it there - start_place)
	if (sealer && g_BuildEnd - now > 12.0 && block_coming(id))
	{
		wait_at_wall(id, best, now)
		return
	}
	// the block: quickest to fetch and carry there (one of the few quickest); free, or one of its
	// own it left somewhere; the sealer looks near the base first. Only one with a place left
	// along that wall - the door, what's up and what teammates are bringing kept out of it -
	// else the next opening (nobody fetches a block with nowhere to put it)
	new b = -1, Float:slotS, Float:slotBase, Float:bcost
	for (new tries = 0; tries < MAX_OPEN && best >= 0 && b < 0; tries++)
	{
		new Float:target[3]
		op_point(best, op_mid(best), 0.0, target)
		// (only blocks with a place along it - a short one for a short gap: worked out once per
		// length, the blocks come in a few sizes)
		new pick[6] = { -1, -1, -1, -1, -1, -1 }, Float:cost[6] = { 999999.0, 999999.0, 999999.0, 999999.0, 999999.0, 999999.0 }
		new Float:lens[8], bool:lensOk[8], nl
		new Float:c[3]
		for (new bb = 0; bb < g_BN; bb++)
		{
			if (g_BState[bb] != B_FREE || !pev_valid(g_BEnt[bb]) || pev(g_BEnt[bb], pev_iuser3) || !block_fits(bb, best))
				continue
			new owner = pev(g_BEnt[bb], pev_iuser1)
			if (owner && owner != id)
				continue
			new Float:len = turn_along(bb, best), li = -1
			for (new q = 0; q < nl && li < 0; q++)
				if (floatabs(lens[q] - len) < 1.0)
					li = q
			if (li < 0)
			{
				new Float:ts, Float:tb
				li = nl < sizeof lens ? nl++ : sizeof lens - 1
				lens[li] = len
				lensOk[li] = find_slot(id, bb, best, ts, tb)
			}
			if (!lensOk[li])
				continue
			block_center(bb, c)
			new Float:v = dist2d(me, g_BFetch[bb]) + dist2d(c, target) * (sealer ? 2.0 : 1.2)
			for (new i = 0; i < 6; i++)
			{
				if (v < cost[i])
				{
					for (new j = 5; j > i; j--)
					{
						cost[j] = cost[j - 1]
						pick[j] = pick[j - 1]
					}
					cost[i] = v
					pick[i] = bb
					break
				}
			}
		}
		// (late, or the careful sealer, the quickest; else one of the few quickest)
		new nok = pick[2] >= 0 ? 3 : pick[1] >= 0 ? 2 : pick[0] >= 0 ? 1 : 0
		if (nok)
		{
			new i = (late || sealer) ? 0 : random(nok)
			find_slot(id, pick[i], best, slotS, slotBase)
			b = pick[i]
			bcost = cost[i]
			break
		}
		dbg("%d: no block with a place at opening %d (%d needing)", id, best, op_need(best))
		// (none: the next opening by worth)
		val[best] = -1.0
		best = -1
		bestVal = 0.0
		for (new o = 0; o < g_OpN[k]; o++)
			if (val[o] > bestVal)
			{
				bestVal = val[o]
				best = o
			}
	}
	if (b < 0)
	{
		loiter(id)
		return
	}
	// (too far to get there and back in time: not worth it)
	if (bcost / 230.0 + 6.0 > g_BuildEnd - now)
	{
		loiter(id)
		return
	}
	g_PlanS[id] = slotS
	g_PlanA[id] = turn_along(b, best)
	g_BState[b] = B_TAKEN
	g_BBy[b] = id
	g_TBlk[id] = b
	g_TOp[id] = best
	g_Workers[g_S][best]++
	g_Task[id] = T_FETCH
	g_TAt[id] = now
	g_TUntil[id] = now + 18.0
	g_Retry[id] = 0
	g_Stat[ST_TRIP]++
	botnav_path_to(id, g_BFetch[b])
	dbg("%d: fetch block %d for opening %d", id, g_BEnt[b], best)
}

// How many blocks Base Builder lets this player move in a build (bb_move_max_block, more for
// its VIPs: bots are plain players)
max_blocks(id)
{
	#pragma unused id
	static pMax
	if (!pMax)
		pMax = get_cvar_pointer("bb_move_max_block")
	return pMax ? get_pcvar_num(pMax) : 25
}

// A teammate of its base carrying a block in (or on its way to one), with time to get here
bool:block_coming(id)
{
	for (new p = 1; p <= MaxClients; p++)
		if (p != id && human_bot(p) && g_BotBase[p] == g_BotBase[id] && (g_Task[p] == T_CARRY || (g_Task[p] == T_FETCH && get_gametime() - g_TAt[p] > 3.0)))
			return true
	return false
}

// The sealer at the wall it'll fill, a few seconds, for the block coming
wait_at_wall(id, o, Float:now)
{
	new k = g_Act[g_S]
	new Float:along = op_mid(o) + random_float(-0.25, 0.25) * (g_OpA1[k][o] - g_OpA0[k][o])
	op_point(o, along, (g_OpInner[k][o] ? 96.0 : 64.0) + 30.0, g_TWork[id])
	new a = botnav_area_at(g_TWork[id])
	if (a < 0 || a >= g_AN || !(g_InBase[a] & (1 << k)))
		vec_copy(g_Center[k], g_TWork[id])
	g_Task[id] = T_WAIT
	g_TLeg[id] = o
	g_TUntil[id] = now + random_float(4.0, 7.0)
	botnav_path_to(id, g_TWork[id])
}

// A block that can go into this opening the way it lies (blocks aren't turned)
bool:block_fits(b, o)
{
	return best_turn(b, o) >= 0
}

// The way round a block best goes into an opening: how many of Base Builder's turns (its
// rotate key: only blocks the map's set-up gives turned shapes to turn) - the longest along
// the wall that isn't too thick or too flat; -1 none fits
best_turn(b, o)
{
	new axis = g_OpAxis[g_Act[g_S]][o]
	new best = -1, Float:bestAlong = 0.0
	for (new r = 0; r < g_BTurns[b]; r++)
	{
		new Float:along = g_BTurn[b][r][axis == 0 ? 0 : 1], Float:depth = g_BTurn[b][r][axis == 0 ? 1 : 0]
		if (along < 24.0 || depth > 128.0 || g_BTurn[b][r][2] < 16.0)
			continue
		// (a turn only when it's clearly better: people don't fiddle for a few units)
		if (best < 0 || along > bestAlong + 16.0)
		{
			best = r
			bestAlong = along
		}
	}
	return best
}

// One turn of the block, as Base Builder's rotate key does it (the shape of the turned twin
// the map's set-up points it at), its middle kept where it is
turn_block(b)
{
	new ent = g_BEnt[b]
	new twin = pev(ent, pev_team)
	if (twin <= MaxClients || !pev_valid(twin))
		return
	new Float:c[3], Float:mins[3], Float:maxs[3], Float:v[3]
	block_center(b, c)
	pev(twin, pev_mins, mins)
	pev(twin, pev_maxs, maxs)
	set_pev(ent, pev_mins, mins)
	set_pev(ent, pev_maxs, maxs)
	set_pev(ent, pev_modelindex, pev(twin, pev_modelindex))
	set_pev(ent, pev_team, pev(twin, pev_team))
	pev(twin, pev_vuser1, v)
	set_pev(ent, pev_vuser1, v)
	for (new i = 0; i < 3; i++)
	{
		g_BSize[b][i] = maxs[i] - mins[i]
		g_BOff[b][i] = (mins[i] + maxs[i]) * 0.5
	}
	set_block_center(b, c)
}

loiter(id)
{
	g_Task[id] = T_LOITER
	g_NextJob[id] = get_gametime() + random_float(8.0, 14.0)
	botnav_stop(id)
	if (g_Brain && g_Act[g_S] >= 0)
	{
		new Float:c[3]
		vec_copy(g_Center[g_Act[g_S]], c)
		server_cmd("ls_mode goal %d go_hold %.0f %.0f %.0f 0 70 0 160", id, c[0], c[1], c[2])
	}
}

give_up(id, bool:bad)
{
	new b = g_TBlk[id]
	// (one dropped on the way is placed, or back home and free, already)
	if (b >= 0 && g_BState[b] == B_TAKEN)
	{
		g_BState[b] = bad ? B_BAD : B_FREE
		g_BBy[b] = 0
	}
	if (g_TOp[id] >= 0 && g_Workers[g_S][g_TOp[id]] > 0)
		g_Workers[g_S][g_TOp[id]]--
	g_TBlk[id] = -1
	g_TOp[id] = -1
	g_Task[id] = T_NONE
	g_NextJob[id] = get_gametime() + random_float(0.5, 2.0)
	botnav_stop(id)
}

fetch_tick(id, Float:now)
{
	new b = g_TBlk[id]
	new ent = g_BEnt[b]
	// (someone else took it)
	if (!pev_valid(ent) || (pev(ent, pev_iuser1) && pev(ent, pev_iuser1) != id) || pev(ent, pev_iuser3))
	{
		g_Stat[ST_STOLEN]++
		give_up(id, false)
		return
	}
	new Float:me[3], Float:c[3]
	pev(id, pev_origin, me)
	block_center(b, c)
	new Float:d = get_distance_f(me, c)
	new st = botnav_status(id)
	// (taken from where it's seen, as a player aims at any face of it: its middle, its top, the
	// side facing it; or right by it)
	if ((d < 320.0 && sees_block(id, b, c)) || (st == BN_ARRIVED && (d < 240.0 || dist2d(me, c) < 160.0)))
	{
		grab(id, b)
		return
	}
	if (st == BN_FAILED || now > g_TUntil[id] || st == BN_ARRIVED)
	{
		dbg("%d: block %d out of reach", id, ent)
		g_Stat[ST_REACH]++
		give_up(id, true)
	}
}

bool:sees_block(id, b, const Float:c[3])
{
	new ent = g_BEnt[b]
	if (sees(id, c, ent))
		return true
	new Float:p[3], Float:me[3]
	vec_copy(c, p)
	p[2] += g_BSize[b][2] * 0.5 - 2.0
	if (sees(id, p, ent))
		return true
	pev(id, pev_origin, me)
	new Float:d = floatmax(1.0, dist2d(me, c))
	vec_copy(c, p)
	p[0] += (me[0] - c[0]) / d * (g_BSize[b][0] * 0.5 - 2.0)
	p[1] += (me[1] - c[1]) / d * (g_BSize[b][1] * 0.5 - 2.0)
	return sees(id, p, ent)
}

// Taken the way Base Builder takes a block someone moves: theirs, see-through, not solid
grab(id, b)
{
	new ent = g_BEnt[b]
	set_pev(ent, pev_iuser1, id)
	set_pev(ent, pev_iuser3, id)
	set_pev(ent, pev_movetype, MOVETYPE_FLY)
	set_pev(ent, pev_solid, SOLID_NOT)
	new Float:color[3]
	color[0] = random_float(0.0, 255.0); color[1] = random_float(0.0, 255.0); color[2] = random_float(0.0, 255.0)
	set_pev(ent, pev_renderfx, kRenderFxPulseFast)
	set_pev(ent, pev_rendermode, kRenderTransColor)
	set_pev(ent, pev_rendercolor, color)
	set_pev(ent, pev_vuser2, color)
	set_pev(ent, pev_renderamt, 200.0)
	emit_sound(id, CHAN_ITEM, "items/gunpickup2.wav", 0.6, ATTN_NORM, 0, PITCH_NORM)
	g_Task[id] = T_CARRY
	g_TAt[id] = get_gametime()
	g_TUntil[id] = get_gametime() + 25.0
	g_Stat[ST_TAKEN]++
	plan_carry(id, b)
}

// Where it'll stand to put the block in (inside, behind the opening), and the way in
plan_carry(id, b)
{
	new o = g_TOp[id], k = g_Act[g_S]
	new axis = g_OpAxis[k][o]
	new Float:depth = g_BSize[b][axis == 0 ? 1 : 0]
	new Float:along = op_mid(o) + random_float(-0.3, 0.3) * (g_OpA1[k][o] - g_OpA0[k][o])
	// (behind where it goes: the inner layer stands a block's depth further in)
	op_point(o, along, (g_OpInner[k][o] ? depth * 1.5 + 32.0 : depth * 0.5) + 60.0, g_TWork[id])
	new a = botnav_area_at(g_TWork[id])
	if (a < 0 || !(g_InBase[a] & (1 << k)))
		op_point(o, along, 40.0, g_TWork[id])
	g_TLeg[id] = 2
	if (!in_base(id) && g_DoorOp[g_S] >= 0 && o != g_DoorOp[g_S])
	{
		// (outside: in by the door, not through the wall being built)
		op_point(g_DoorOp[g_S], door_mid(), 48.0, g_TDoor[id])
		g_TLeg[id] = 1
		botnav_path_to(id, g_TDoor[id])
	}
	else
		botnav_path_to(id, g_TWork[id])
}

Float:door_mid()
{
	new o = g_DoorOp[g_S], c0 = -1, c1 = -1
	for (new c = 0; c < g_Cells[g_S][o]; c++)
		if (g_H[g_S][o][c] < 0.0)
		{
			if (c0 < 0)
				c0 = c
			c1 = c
		}
	if (c0 < 0)
		return op_mid(o)
	return g_OpA0[g_Act[g_S]][o] + (c0 + c1 + 1) * CELL * 0.5
}

carry_tick(id, Float:now)
{
	new Float:me[3]
	pev(id, pev_origin, me)
	new st = botnav_status(id)
	new Float:leg[3]
	if (g_TLeg[id] == 1)
		vec_copy(g_TDoor[id], leg)
	else
		vec_copy(g_TWork[id], leg)
	if (dist2d(me, leg) < 48.0 || st == BN_ARRIVED || (st == BN_FAILED && g_TLeg[id] == 1))
	{
		if (g_TLeg[id] == 1)
		{
			g_TLeg[id] = 2
			botnav_path_to(id, g_TWork[id])
			return
		}
		start_place(id)
		return
	}
	if (st == BN_FAILED || now > g_TUntil[id])
	{
		// (close to where it goes: put in from here; else another way there, twice)
		if (dist2d(me, g_TWork[id]) < 200.0 && in_base(id))
		{
			start_place(id)
			return
		}
		if (++g_Retry[id] <= 2 && now < g_TUntil[id] + 6.0)
		{
			g_TUntil[id] = floatmax(g_TUntil[id], now + 8.0)
			if (g_TLeg[id] == 1)
				botnav_path_to(id, g_TDoor[id])
			else
				botnav_path_to(id, g_TWork[id])
			return
		}
		// (couldn't get it there: let go of it where it is, as people do - still its own, to
		// come back for)
		dbg("%d: dropped block %d on the way", id, g_BEnt[g_TBlk[id]])
		g_Stat[ST_WAY]++
		drop_stray(id)
		give_up(id, false)
	}
}

// The lowest place along the opening's wall a block this long fits (never over the door), next
// to what's built (a wall closes up from its sides, rather than blocks spread along it); a
// fetcher by the base's sealer hands it the block instead
// Where along an opening a block goes - turned the way it'd be put in - as a careful player
// sees it: on what's there, beside the wall's end or the door's frame, never in the door, and
// not where a teammate is already bringing one (false: nowhere left for it)
bool:find_slot(id, b, o, &Float:bestS, &Float:bestBase)
{
	new k = g_Act[g_S]
	new r = best_turn(b, o)
	if (r < 0)
		return false
	new axis = g_OpAxis[k][o]
	new Float:along = g_BTurn[b][r][axis == 0 ? 0 : 1]
	new Float:width = g_OpA1[k][o] - g_OpA0[k][o]
	new cells = g_Cells[g_S][o]
	// (the wall as it'll be: the cells a teammate's block is on its way to count as full)
	new Float:h[CELLS]
	for (new c = 0; c < cells; c++)
		h[c] = g_H[g_S][o][c]
	for (new p = 1; p <= MaxClients; p++)
	{
		if (p == id || g_TOp[p] != o || g_BotBase[p] != g_S || (g_Task[p] != T_FETCH && g_Task[p] != T_CARRY))
			continue
		for (new c = 0; c < cells; c++)
		{
			new Float:c0 = c * CELL
			if (h[c] >= 0.0 && c0 + CELL > g_PlanS[p] + 2.0 && c0 < g_PlanS[p] + g_PlanA[p] - 2.0)
				h[c] = g_OpTop[k][o]
		}
	}
	// the door, as a stretch along the opening
	new Float:d0 = 99999.0, Float:d1 = -99999.0
	for (new c = 0; c < cells; c++)
		if (h[c] < 0.0)
		{
			d0 = floatmin(d0, c * CELL)
			d1 = floatmax(d1, (c + 1) * CELL)
		}
	new Float:bestScore = 999999.0
	for (new i = 0; i <= cells; i++)
	{
		// (each cell's start, and the block put flush with the far end)
		new Float:st = i < cells ? i * CELL : width - along
		if (st + along > d0 && st < d1)
			continue
		new Float:base = 0.0, covered, needing
		for (new c = 0; c < cells; c++)
		{
			new Float:c0 = c * CELL
			if (c0 < st - 2.0 || c0 + CELL > st + along + 2.0)
				continue
			covered++
			base = floatmax(base, h[c])
			if (h[c] < g_OpTop[k][o])
				needing++
		}
		if (!covered || !needing || base >= g_OpTop[k][o])
			continue
		new Float:score = base * 2.0 - needing * 4.0 + (covered - needing) * 10.0
		// (beside the wall's end, the door's frame or a block already at this height: the wall
		// grows from there)
		new l = floatround(st / CELL, floatround_floor) - 1, rr = floatround((st + along) / CELL, floatround_ceil)
		new bool:leftOk = st <= 4.0 || (l >= 0 && l < cells && (h[l] < 0.0 || h[l] > base + 8.0))
		new bool:rightOk = st + along >= width - 4.0 || (rr >= 0 && rr < cells && (h[rr] < 0.0 || h[rr] > base + 8.0))
		if (leftOk || rightOk)
			score -= 8.0
		if (leftOk && rightOk)
			score -= 4.0
		if (score < bestScore)
		{
			bestScore = score
			bestS = st
			bestBase = base
		}
	}
	g_SlotFront = false
	if (bestScore < 999999.0)
		return true
	// a gap shorter than the block, between wall that's up: the block in front of it, on the floor,
	// over the gap and the wall either side (as people stop a hole they can't fit a block into)
	// (a thin one only: the wall check's box runs 48 out from the line, and a block further out
	// than that isn't in the way of it)
	new bool:found
	for (new c = 0; c < cells && g_BTurn[b][r][axis == 0 ? 1 : 0] <= 44.0; )
	{
		if (h[c] < 0.0 || h[c] >= g_OpTop[k][o])
		{
			c++
			continue
		}
		new e = c
		while (e + 1 < cells && h[e + 1] >= 0.0 && h[e + 1] < g_OpTop[k][o])
			e++
		new Float:g0 = c * CELL, Float:g1 = (e + 1) * CELL
		if (g1 - g0 <= along)
		{
			new Float:st = floatclamp((g0 + g1) * 0.5 - along * 0.5, 0.0, floatmax(0.0, width - along))
			if (!(st + along > d0 && st < d1) && st <= g0 + 2.0 && st + along >= g1 - 2.0)
			{
				bestS = st
				bestBase = 0.0
				found = true
				break
			}
		}
		c = e + 1
	}
	g_SlotFront = found
	return found
}

// How long a block lies along an opening, turned the way it'd go in
Float:turn_along(b, o)
{
	new r = best_turn(b, o)
	return r < 0 ? 0.0 : g_BTurn[b][r][g_OpAxis[g_Act[g_S]][o] == 0 ? 0 : 1]
}

// A block lying in or right by the door's gap (dropped there, it shuts the builders out)
bool:blocks_door(b)
{
	new o = g_DoorOp[g_S]
	if (o < 0 || !pev_valid(g_BEnt[b]))
		return false
	new k = g_Act[g_S]
	new Float:c[3]
	block_center(b, c)
	if (floatabs(c[2] - (g_OpZ[k][o] + g_BSize[b][2] * 0.5)) > 96.0)
		return false
	new axis = g_OpAxis[k][o]
	new Float:along = axis == 0 ? c[0] : c[1]
	new Float:across = ((axis == 0 ? c[1] : c[0]) - g_OpLine[k][o]) * g_OpIn[k][o]
	new Float:ha = g_BSize[b][axis == 0 ? 0 : 1] * 0.5, Float:hd = g_BSize[b][axis == 0 ? 1 : 0] * 0.5
	new Float:mid = door_mid()
	return along + ha > mid - DOOR_W * 0.5 - 12.0 && along - ha < mid + DOOR_W * 0.5 + 12.0
		&& across + hd > -120.0 && across - hd < 140.0
}

start_place(id)
{
	new b = g_TBlk[id], o = g_TOp[id], k = g_Act[g_S]
	botnav_stop(id)
	if (hand_over(id))
		return
	new Float:bestS, Float:bestBase
	if (!op_need(o) || !find_slot(id, b, o, bestS, bestBase))
	{
		// (filled up meanwhile: another opening with a place for it - the nearest - or the inner
		// layer once the walls are up; else it goes back where it came from)
		new other = -1, Float:near = 999999.0, Float:me[3], Float:p[3], Float:ts, Float:tb, Float:otherS
		new bool:outer = !outer_done()
		pev(id, pev_origin, me)
		for (new q = 0; q < g_OpN[k]; q++)
		{
			if (q == o || !op_need(q) || (outer && g_OpInner[k][q]) || !find_slot(id, b, q, ts, tb))
				continue
			op_point(q, op_mid(q), 0.0, p)
			new Float:d = dist2d(me, p)
			if (d < near)
			{
				near = d
				other = q
				otherS = ts
			}
		}
		if (other < 0)
		{
			g_Stat[ST_FULL]++
			drop_stray(id)
			give_up(id, false)
			return
		}
		g_Workers[g_S][o]--
		g_Workers[g_S][other]++
		g_TOp[id] = other
		g_PlanS[id] = otherS
		g_PlanA[id] = turn_along(b, other)
		plan_carry(id, b)
		return
	}
	// (then turned to lie along the wall, the rotate key pressed once or twice)
	new turns = best_turn(b, o)
	if (turns > 0)
	{
		for (new t = 0; t < turns; t++)
			turn_block(b)
		vec_copy(g_BSize[b], g_BTurn[b][0])
		g_BTurns[b] = 1
	}
	new axis = g_OpAxis[k][o]
	new Float:along = g_BSize[b][axis == 0 ? 0 : 1], Float:depth = g_BSize[b][axis == 0 ? 1 : 0], Float:tall = g_BSize[b][2]
	new cells = g_Cells[g_S][o]
	// the door, as a stretch along the opening
	new Float:d0 = 99999.0, Float:d1 = -99999.0
	for (new c = 0; c < cells; c++)
		if (g_H[g_S][o][c] < 0.0)
		{
			d0 = floatmin(d0, c * CELL)
			d1 = floatmax(d1, (c + 1) * CELL)
		}
	// sloppy hands
	new Float:j = g_Jit[id]
	new Float:s = bestS + random_float(-j, j)
	// (never into the door, though: that's the way back in)
	if (d1 > d0)
	{
		if (bestS + along <= d0)
			s = floatmin(s, d0 - along)
		else
			s = floatmax(s, d1)
	}
	// (the outer wall on the line, outside it; the inner layer right behind it; a block stopping
	// a short gap a block's depth further out - or in, for the inner layer)
	new bool:front = g_SlotFront
	new Float:across = (g_OpInner[k][o] ? depth * 0.5 + 1.0 : -depth * 0.5) + random_float(-j, j) * 0.5
	if (front)
		across += g_OpInner[k][o] ? depth : -depth
	new Float:z = g_OpZ[k][o] + bestBase + random_float(0.0, j * 0.5) + tall * 0.5
	new Float:to[3]
	op_point(o, g_OpA0[k][o] + s + along * 0.5, across, to)
	to[2] = z
	// the wall as it'll be: the cells it covers rise to its top (if it sits on what's there)
	for (new c = 0; c < cells; c++)
	{
		new Float:c0 = c * CELL
		if (c0 < s - 1.0 || c0 + CELL > s + along + 1.0 || g_H[g_S][o][c] < 0.0)
			continue
		if (front || z - tall * 0.5 - g_OpZ[k][o] <= g_H[g_S][o][c] + 4.0)
			g_H[g_S][o][c] = floatmax(g_H[g_S][o][c], z + tall * 0.5 - g_OpZ[k][o])
	}
	block_center(b, g_PFrom[id])
	vec_copy(to, g_PTo[id])
	g_Task[id] = T_PLACE
	g_TAt[id] = get_gametime()
}

// A fetcher at the base hands its block to the base's sealer when it's close and free: the
// sealer takes it from there and puts it in (true: handed over)
bool:hand_over(id)
{
	new sl = g_Sealer[g_S], b = g_TBlk[id]
	if (!sl || sl == id || !human_bot(sl) || g_BotBase[sl] != g_BotBase[id] || b < 0)
		return false
	if (g_Task[sl] != T_WAIT && g_Task[sl] != T_LOITER && g_Task[sl] != T_NONE)
		return false
	if (g_Placed[sl] >= max_blocks(sl) || g_BuildEnd - get_gametime() < 5.0)
		return false
	new Float:me[3], Float:at[3]
	pev(id, pev_origin, me)
	pev(sl, pev_origin, at)
	if (get_distance_f(me, at) > 300.0)
		return false
	new o = g_TOp[id]
	if (!op_need(o) && g_Task[sl] == T_WAIT && op_need(g_TLeg[sl]))
	{
		g_Workers[g_S][o]--
		o = g_TLeg[sl]
		g_Workers[g_S][o]++
	}
	new ent = g_BEnt[b], Float:now = get_gametime()
	set_pev(ent, pev_iuser1, sl)
	set_pev(ent, pev_iuser3, sl)
	g_BBy[b] = sl
	g_TBlk[sl] = b
	g_TOp[sl] = o
	// (the place it was bringing it to is the sealer's now)
	g_PlanS[sl] = o == g_TOp[id] ? g_PlanS[id] : 0.0
	g_PlanA[sl] = o == g_TOp[id] ? g_PlanA[id] : 0.0
	g_Task[sl] = T_CARRY
	g_TAt[sl] = now
	g_TUntil[sl] = now + 10.0
	g_Retry[sl] = 0
	plan_carry(sl, b)
	g_TBlk[id] = -1
	g_TOp[id] = -1
	g_Task[id] = T_NONE
	g_Quota[id]--
	g_NextJob[id] = now + random_float(0.3, 1.2)
	g_Stat[ST_HANDED]++
	emit_sound(sl, CHAN_ITEM, "items/gunpickup2.wav", 0.5, ATTN_NORM, 0, PITCH_NORM)
	dbg("%d: handed block %d to %d", id, ent, sl)
	return true
}

place_tick(id, Float:now)
{
	new b = g_TBlk[id]
	if (now - g_TAt[id] < 0.6)
		return
	new Float:lo[3], Float:hi[3]
	for (new i = 0; i < 3; i++)
	{
		lo[i] = g_PTo[id][i] - g_BSize[b][i] * 0.5 - 2.0
		hi[i] = g_PTo[id][i] + g_BSize[b][i] * 0.5 + 2.0
	}
	if (box_taken(lo, hi))
	{
		// (someone in the way: wait for them to move, then let go of it where it is)
		if (now - g_TAt[id] < 6.0)
			return
		g_Stat[ST_BLOCKED]++
		undo_cells(id)
		drop_stray(id)
		give_up(id, false)
		return
	}
	set_block_center(b, g_PTo[id])
	settle(b, id)
	g_BState[b] = B_PLACED
	g_Quota[id]--
	g_Placed[id]++
	g_Stat[ST_PLACED]++
	if (g_TOp[id] >= 0 && g_Workers[g_S][g_TOp[id]] > 0)
		g_Workers[g_S][g_TOp[id]]--
	g_TBlk[id] = -1
	g_TOp[id] = -1
	g_Task[id] = T_NONE
	g_NextJob[id] = now + random_float(0.5, 2.5)
	dbg("%d: placed block %d", id, g_BEnt[b])
}

// The block it's putting in, put in now (false: someone's in the way)
bool:finish_place(id)
{
	new b = g_TBlk[id]
	if (b < 0 || !pev_valid(g_BEnt[b]))
		return false
	new Float:lo[3], Float:hi[3]
	for (new i = 0; i < 3; i++)
	{
		lo[i] = g_PTo[id][i] - g_BSize[b][i] * 0.5 - 2.0
		hi[i] = g_PTo[id][i] + g_BSize[b][i] * 0.5 + 2.0
	}
	if (box_taken(lo, hi))
		return false
	set_block_center(b, g_PTo[id])
	settle(b, id)
	g_BState[b] = B_PLACED
	g_Placed[id]++
	g_Stat[ST_PLACED]++
	return true
}

// A place it didn't get to put the block: the wall there as it was (the next check sees it
// anyway - task_check - this only keeps the plan honest meanwhile)
undo_cells(id)
{
	new o = g_TOp[id], k = g_Act[g_S], b = g_TBlk[id]
	if (o < 0 || b < 0)
		return
	new axis = g_OpAxis[k][o]
	new Float:along = g_BSize[b][axis == 0 ? 0 : 1]
	new Float:mid = (g_OpAxis[k][o] == 0 ? g_PTo[id][0] : g_PTo[id][1]) - g_OpA0[k][o]
	new Float:bottom = g_PTo[id][2] - g_BSize[b][2] * 0.5 - g_OpZ[k][o]
	for (new c = 0; c < g_Cells[g_S][o]; c++)
	{
		new Float:c0 = c * CELL
		if (c0 < mid - along * 0.5 - 1.0 || c0 + CELL > mid + along * 0.5 + 1.0 || g_H[g_S][o][c] < 0.0)
			continue
		g_H[g_S][o][c] = floatmin(g_H[g_S][o][c], floatmax(0.0, bottom))
	}
}

// Let go: solid again where it is, as Base Builder leaves a block someone dropped
settle(b, id)
{
	new ent = g_BEnt[b]
	set_pev(ent, pev_rendermode, kRenderNormal)
	set_pev(ent, pev_renderfx, kRenderFxNone)
	set_pev(ent, pev_iuser3, 0)
	set_pev(ent, pev_iuser2, id)
	set_pev(ent, pev_movetype, MOVETYPE_PUSH)
	set_pev(ent, pev_solid, SOLID_BSP)
	new Float:o[3]
	pev(ent, pev_origin, o)
	engfunc(EngFunc_SetOrigin, ent, o)
	emit_sound(id, CHAN_ITEM, "items/ammopickup2.wav", 0.5, ATTN_NORM, 0, PITCH_NORM)
}

// The block it carries let go of: where it is (here), or back where it came from (unowned
// again) when that's on someone
drop_block(id, bool:here)
{
	if (id < 1 || id > 32)
		return
	new b = g_TBlk[id]
	if (b < 0 || (g_Task[id] != T_CARRY && g_Task[id] != T_PLACE) || !pev_valid(g_BEnt[b]))
		return
	new Float:c[3], Float:lo[3], Float:hi[3]
	block_center(b, c)
	for (new i = 0; i < 3; i++)
	{
		lo[i] = c[i] - g_BSize[b][i] * 0.5 - 2.0
		hi[i] = c[i] + g_BSize[b][i] * 0.5 + 2.0
	}
	if (here && !box_taken(lo, hi) && !blocks_door(b))
	{
		settle(b, id)
		g_BState[b] = B_PLACED
	}
	else
	{
		engfunc(EngFunc_SetOrigin, g_BEnt[b], g_BHome[b])
		settle(b, id)
		set_pev(g_BEnt[b], pev_iuser1, 0)
		set_pev(g_BEnt[b], pev_iuser2, 0)
		g_BState[b] = B_FREE
	}
	g_Task[id] = T_NONE
}

// Let go of a block it couldn't get there: where it is, still its own (Base Builder keeps a
// dropped block the mover's), free again for it to fetch from where it lies now
drop_stray(id)
{
	new b = g_TBlk[id]
	if (b < 0 || (g_Task[id] != T_CARRY && g_Task[id] != T_PLACE) || !pev_valid(g_BEnt[b]))
		return
	new Float:c[3], Float:lo[3], Float:hi[3]
	block_center(b, c)
	for (new i = 0; i < 3; i++)
	{
		lo[i] = c[i] - g_BSize[b][i] * 0.5 - 2.0
		hi[i] = c[i] + g_BSize[b][i] * 0.5 + 2.0
	}
	if (box_taken(lo, hi) || blocks_door(b) || !fetch_spot(b))
	{
		drop_block(id, false)
		return
	}
	settle(b, id)
	g_BState[b] = B_FREE
	g_BBy[b] = 0
	g_Task[id] = T_NONE
}

// Where to stand to take a block: a mesh spot beside it, on the builders' side
bool:fetch_spot(b)
{
	new Float:c[3], Float:p[3]
	block_center(b, c)
	new Float:reach = floatmax(g_BSize[b][0], g_BSize[b][1]) * 0.5 + 40.0
	for (new d = 0; d < 8; d++)
	{
		new Float:ang = d * 45.0 * 3.14159265 / 180.0
		p[0] = c[0] + floatcos(ang) * reach
		p[1] = c[1] + floatsin(ang) * reach
		p[2] = c[2] - g_BSize[b][2] * 0.5 + 16.0
		new a = botnav_area_at(p)
		if (a >= 0 && a < g_AN && g_DH[a] >= 0.0 && !g_ZSide[a])
		{
			p[2] = g_Z[a] + 8.0
			vec_copy(p, g_BFetch[b])
			return true
		}
	}
	return false
}

// The build time's over (or nearly): nothing carried any more
end_build()
{
	if (!g_Building)
		return
	g_Building = false
	remove_task(TASK_CHECK)
	for (new id = 1; id <= 32; id++)
	{
		// (one going into the wall goes in; one still carried is let go where it is)
		if (g_Task[id] == T_PLACE && is_user_connected(id) && finish_place(id))
		{
		}
		else if (g_Task[id] == T_CARRY || g_Task[id] == T_PLACE)
		{
			g_Stat[ST_LATE]++
			drop_block(id, true)
		}
		if (g_Task[id] != T_NONE && is_user_connected(id) && is_user_bot(id))
			botnav_stop(id)
		g_Task[id] = T_NONE
		g_TBlk[id] = -1
		g_TOp[id] = -1
	}
}

// The block in front of the one carrying it, each frame (followed smoothly, as a held block
// trails the view a little)
public fw_postthink(id)
{
	if (id < 1 || id > 32 || (g_Task[id] != T_CARRY && g_Task[id] != T_PLACE) || !is_user_alive(id))
		return FMRES_IGNORED
	new b = g_TBlk[id]
	if (b < 0 || !pev_valid(g_BEnt[b]))
		return FMRES_IGNORED
	new Float:c[3], Float:want[3]
	block_center(b, c)
	if (g_Task[id] == T_PLACE)
	{
		new Float:t = floatmin(1.0, (get_gametime() - g_TAt[id]) / 0.5)
		for (new i = 0; i < 3; i++)
			want[i] = g_PFrom[id][i] + (g_PTo[id][i] - g_PFrom[id][i]) * t
		set_block_center(b, want)
		return FMRES_IGNORED
	}
	new Float:eye[3], Float:ofs[3], Float:ang[3]
	pev(id, pev_origin, eye)
	pev(id, pev_view_ofs, ofs)
	pev(id, pev_v_angle, ang)
	eye[2] += ofs[2]
	new Float:yaw = ang[1] * 3.14159265 / 180.0
	new Float:reach = floatmax(g_BSize[b][0], g_BSize[b][1]) * 0.5 + 44.0
	want[0] = eye[0] + floatcos(yaw) * reach
	want[1] = eye[1] + floatsin(yaw) * reach
	want[2] = eye[2] - 6.0
	// (pulled in from afar when taken, then kept up with)
	new Float:rate = get_gametime() - g_TAt[id] < 0.8 ? 0.12 : 0.35
	for (new i = 0; i < 3; i++)
		c[i] += (want[i] - c[i]) * rate
	set_block_center(b, c)
	return FMRES_IGNORED
}

// Bots never use Base Builder's own grab (+use at a block): this plugin moves their blocks.
// A zombie at a wall it can't get through hacks at it, and jumps now and then
public fw_cmdstart(id, uc, seed)
{
	if (id < 1 || id > 32 || !is_user_bot(id) || !is_user_alive(id))
		return FMRES_IGNORED
	new buttons = get_uc(uc, UC_Buttons)
	if (g_Building && (buttons & IN_USE) && get_user_team(id) == USER_HUMAN)
	{
		set_uc(uc, UC_Buttons, buttons & ~IN_USE)
		return FMRES_IGNORED
	}
	if (g_ZBash[id] && get_user_team(id) == USER_ZOMBIE)
	{
		new Float:me[3]
		pev(id, pev_origin, me)
		if (dist2d(me, g_ZAt[id]) < 110.0)
		{
			if (random_num(1, 100) <= 18)
				buttons |= IN_ATTACK
			if (random_num(1, 400) == 1)
				buttons |= IN_JUMP
			set_uc(uc, UC_Buttons, buttons)
		}
	}
	return FMRES_IGNORED
}

// ===========================================================================
// The walls checked (the sealing pass): a crouching player's box pushed through each opening
// at the cells along it, from the floor to a jump's height. Where it goes through, the wall is
// short whatever was planned - the plan comes down to what's there, so the builders fill it
// (pick_job puts a gap first near the end). Base Builder locks every block when the prep time
// starts, so this is the build's last half minute, not the prep's
// ===========================================================================

public task_check()
{
	if (!g_Building)
		return
	new Float:left = g_BuildEnd - get_gametime()
	// (every few seconds early on, every two at the end)
	static n
	if (left > 45.0 && (++n % 3))
		return
	for (g_S = 0; g_S < g_ActN; g_S++)
		check_base()
}

// Each opening of base slot g_S checked; how many still have a way through (the door aside)
check_base()
{
	new k = g_Act[g_S], open
	for (new o = 0; o < g_OpN[k]; o++)
	{
		if (!g_OpWall[k][o])
			continue
		if (check_opening(o) > 0)
			open++
	}
	return open
}

// The gaps through one opening, in cells (0: shut but for the door); the plan lowered to them
check_opening(o)
{
	new k = g_Act[g_S], cells = g_Cells[g_S][o]
	if (!cells)
		return 0
	new bool:inner = g_OpInner[k][o]
	new tr = create_tr2()
	new Float:p[3], Float:q[3], gaps
	static const Float:LEVELS[] = { 0.0, 16.0, 32.0, 48.0 }
	// (centers and the lines between cells: a box 32 wide, two cells)
	for (new i = 1; i < cells * 2; i++)
	{
		new Float:along = g_OpA0[k][o] + i * CELL * 0.5
		new c0 = floatround((along - 16.0 - g_OpA0[k][o]) / CELL, floatround_floor)
		new c1 = floatround((along + 16.0 - g_OpA0[k][o]) / CELL, floatround_ceil) - 1
		c0 = max(c0, 0)
		c1 = min(c1, cells - 1)
		new bool:door
		for (new c = c0; c <= c1; c++)
			if (g_H[g_S][o][c] < 0.0)
				door = true
		if (door)
			continue
		for (new l = 0; l < sizeof LEVELS; l++)
		{
			if (LEVELS[l] + 36.0 > g_OpTop[k][o] + 8.0)
				break
			op_point(o, along, inner ? 4.0 : -48.0, p)
			op_point(o, along, inner ? 72.0 : 40.0, q)
			p[2] = q[2] = g_OpZ[k][o] + LEVELS[l] + 19.0
			engfunc(EngFunc_TraceHull, p, q, IGNORE_MONSTERS, HULL_HEAD, 0, tr)
			new Float:f
			get_tr2(tr, TR_flFraction, f)
			if (get_tr2(tr, TR_StartSolid) || get_tr2(tr, TR_AllSolid) || f < 1.0)
				continue
			// (through: the wall there is no higher than this)
			for (new c = c0; c <= c1; c++)
			{
				if (g_H[g_S][o][c] > LEVELS[l])
				{
					g_H[g_S][o][c] = LEVELS[l]
					gaps++
				}
				else if (g_H[g_S][o][c] < g_OpTop[k][o])
					gaps++
			}
			break
		}
	}
	free_tr2(tr)
	g_Sealed[g_S][o] = gaps == 0
	return gaps
}

// Whether a player still gets in by the door (a block knocked into it shuts the builders out)
bool:door_open()
{
	new o = g_DoorOp[g_S]
	if (o < 0)
		return false
	new k = g_Act[g_S]
	new Float:p[3], Float:q[3], Float:f
	op_point(o, door_mid(), -48.0, p)
	op_point(o, door_mid(), 48.0, q)
	p[2] = q[2] = g_OpZ[k][o] + 19.0
	new tr = create_tr2()
	engfunc(EngFunc_TraceHull, p, q, IGNORE_MONSTERS, HULL_HEAD, 0, tr)
	get_tr2(tr, TR_flFraction, f)
	new bool:ok = !get_tr2(tr, TR_StartSolid) && f >= 1.0
	free_tr2(tr)
	return ok
}

// What the build came to, in the server log: the blocks fetched and where they went, and each
// base's walls (for sims and server owners: gm_botbuild_info shows it too)
report_build(const when[])
{
	log_amx("[botbuild] %s: %d trips, %d blocks taken, %d put in (%d handed to a sealer); lost: %d out of reach, %d no way there, %d nowhere to go, %d someone in the way, %d taken by others, %d time up",
		when, g_Stat[ST_TRIP], g_Stat[ST_TAKEN], g_Stat[ST_PLACED], g_Stat[ST_HANDED], g_Stat[ST_REACH], g_Stat[ST_WAY], g_Stat[ST_FULL],
		g_Stat[ST_BLOCKED], g_Stat[ST_STOLEN], g_Stat[ST_LATE])
	for (g_S = 0; g_S < g_ActN; g_S++)
	{
		new k = g_Act[g_S], walls, shut, held, gaps
		for (new o = 0; o < g_OpN[k]; o++)
		{
			if (g_OpInner[k][o])
				continue
			if (!g_OpWall[k][o])
			{
				held++
				continue
			}
			walls++
			new gp = check_opening(o)
			// (the inner layer behind it counts: a way through both is a way in)
			if (gp && g_Inner[g_S] >= 0 && g_OpInner[k][g_Inner[g_S]] && same_line(o, g_Inner[g_S]) && !check_opening(g_Inner[g_S]))
				gp = 0
			if (gp)
				gaps += gp
			else
				shut++
		}
		log_amx("[botbuild] %s: base %d: %d of %d walled openings shut (%d cells open besides the door), %d held openings, door %s, inner layer %s",
			when, k, shut, walls, gaps, held, g_DoorOp[g_S] < 0 ? "none" : door_open() ? "open" : "SHUT",
			g_Inner[g_S] < 0 ? "none" : g_Sealed[g_S][g_Inner[g_S]] ? "up" : "partly")
	}
}

bool:same_line(a, b)
{
	new k = g_Act[g_S]
	return g_OpAxis[k][a] == g_OpAxis[k][b] && floatabs(g_OpLine[k][a] - g_OpLine[k][b]) < 2.0
}

// ===========================================================================
// Prep and the fight (the brain's part: where to be)
// ===========================================================================

// The door's holders, each base: its best builders (kills this map, a little luck), a third of
// them, one to three. The door can't be closed - nothing moves after the build time - so the
// best guns stand behind it
pick_door_holders()
{
	new bots[32]
	new nb = human_bots(bots)
	// (all cleared first: cleared inside the loop, the second base's pass undid the first's picks)
	for (new i = 0; i < nb; i++)
		g_DoorHold[bots[i]] = false
	for (new s = 0; s < g_ActN; s++)
	{
		g_DoorBots[s] = 0
		if (g_DoorOp[s] < 0)
			continue
		new list[32], Float:score[32], n
		for (new i = 0; i < nb; i++)
		{
			new id = bots[i]
			if (g_BotBase[id] != s)
				continue
			list[n] = id
			score[n] = get_user_frags(id) * 3.0 - get_user_deaths(id) + (g_Style[id] == S_LAZY ? -2.0 : 0.0) + random_float(0.0, 4.0)
			n++
		}
		new want = clamp(n / 3, 1, 3)
		for (new w = 0; w < want && w < n; w++)
		{
			new best = -1
			for (new i = 0; i < n; i++)
				if (!g_DoorHold[list[i]] && (best < 0 || score[i] > score[best]))
					best = i
			if (best < 0)
				break
			g_DoorHold[list[best]] = true
			g_DoorBots[s]++
		}
	}
}

// Base Builder's builder classes (humanSystem.inl's order)
enum { C_BUILDER, C_HEALER, C_ELECTRIC, C_SCIENTIST, C_HUNTER, C_SHOOTER, C_BULLDOZER, C_FIRE, C_ICE, C_AIMER,
	C_BOMBER, C_DEADMAN, C_SEEKER, C_MINER }

// A builder's spot: the door's holders right in the doorway's mouth (pinned: they hold it, they
// don't go out after the zombies), the medic in the middle, the rest behind the other openings
// (held ones and gaps first); while zombies are in, the rest fall back away from them. A class
// for the job
public task_defend(id)
{
	if (!human_bot(id) || !g_ActN || !g_Brain)
		return
	g_S = g_BotBase[id] < g_ActN ? g_BotBase[id] : 0
	new k = g_Act[g_S]
	new o = -1
	new bool:door = g_DoorHold[id] && g_DoorOp[g_S] >= 0
	new cls = (g_Told[id] && bb_game()) ? g_Class[id] : pick_class(id, door)
	new bool:breach = get_gametime() < g_BreachUntil[g_S]
	new Float:spot[3], prio = 85, Float:radius = 64.0, infl = -1
	g_FellBack[id] = false
	if (door)
	{
		o = g_DoorOp[g_S]
		// (just inside the gap, a step either side of its middle: where a zombie coming through
		// has to go past)
		op_point(o, door_mid() + random_float(-14.0, 14.0), random_float(48.0, 84.0), spot)
		prio = 95
		radius = 40.0
		// (how exactly it holds: the better and the regulars stand their ground, a newbie or
		// someone half afk drifts a little - a lazy one more: then it isn't pinned)
		infl = (3 - bot_skill(id)) * 7 + (g_Style[id] == S_LAZY ? 20 : 0) + (bot_role(id) == 4 ? 15 : 0)
	}
	else if (breach)
	{
		// (zombies in: away from them, to the far side - behind the inner layer if that's
		// where they came in - and from there they're shot as they come)
		new Float:away[3], Float:d
		for (new i = 0; i < 2; i++)
			away[i] = g_Center[k][i] - g_BreachAt[g_S][i]
		d = floatmax(1.0, floatsqroot(away[0] * away[0] + away[1] * away[1]))
		spot[0] = g_Center[k][0] + away[0] / d * 72.0
		spot[1] = g_Center[k][1] + away[1] / d * 72.0
		spot[2] = g_Center[k][2]
		prio = 92
		radius = 56.0
		g_FellBack[id] = true
	}
	else if (cls == C_HEALER)
	{
		// (the medic in the middle, where everyone gets to it)
		vec_copy(g_Center[k], spot)
		prio = 88
		radius = 56.0
	}
	else
	{
		new open[MAX_OPEN], n, any[MAX_OPEN], na
		for (new q = 0; q < g_OpN[k]; q++)
		{
			if (q == g_DoorOp[g_S] || g_OpInner[k][q])
				continue
			any[na++] = q
			if (!g_OpWall[k][q] || !g_Sealed[g_S][q])
				open[n++] = q
		}
		// (no other opening worth it: a second line behind the door)
		o = n ? open[random(n)] : na && random_num(1, 100) <= 50 ? any[random(na)] : g_DoorOp[g_S] >= 0 ? g_DoorOp[g_S] : random(g_OpN0[k])
		new Float:along = o == g_DoorOp[g_S] ? door_mid() : op_mid(o)
		along += random_float(-0.25, 0.25) * (g_OpA1[k][o] - g_OpA0[k][o])
		op_point(o, along, random_float(130.0, 230.0), spot)
	}
	new a = botnav_area_at(spot)
	if (a < 0 || a >= g_AN || !(g_InBase[a] & (1 << k)))
		vec_copy(g_Center[k], spot)
	vec_copy(spot, g_Post[id])
	if (infl >= 0)
		server_cmd("ls_mode goal %d defend %.0f %.0f %.0f 0 %d 0 %.0f %d", id, spot[0], spot[1], spot[2], prio, radius, infl)
	else
		server_cmd("ls_mode goal %d defend %.0f %.0f %.0f 0 %d 0 %.0f", id, spot[0], spot[1], spot[2], prio, radius)
	g_Told[id] = true
}

// A class for the job, as players pick them: a gun class or a pusher at the door, one medic
// a base, casters and stations at the walls; the lazy keep the plain builder or the miner.
// Mostly the one it had (people keep their class); never the seeker (its rocket takes the view)
pick_class(id, bool:door)
{
	if (!g_Shop)
		return g_Class[id]
	new want = -1
	new bool:keep = g_Class[id] >= 0 && g_ClassDoor[id] == door && random_num(1, 100) <= 75
	if (keep)
		want = g_Class[id]
	else if (door)
	{
		new r = random_num(1, 100)
		want = r <= 35 ? C_AIMER : r <= 65 ? C_DEADMAN : r <= 85 ? C_BULLDOZER : C_HUNTER
	}
	else if (g_Style[id] == S_LAZY && random_num(1, 100) <= 60)
		want = random_num(0, 1) ? C_BUILDER : C_MINER
	else
	{
		// (one medic a base: whoever's first without a job at the door)
		new bool:medic
		for (new p = 1; p <= MaxClients; p++)
			if (p != id && human_bot(p) && g_BotBase[p] == g_BotBase[id] && g_Class[p] == C_HEALER)
				medic = true
		if (!medic)
			want = C_HEALER
		else
		{
			static const WALL[] = { C_FIRE, C_ICE, C_ELECTRIC, C_SHOOTER, C_BOMBER, C_SCIENTIST, C_HUNTER }
			want = WALL[random(sizeof WALL)]
		}
	}
	// (only a class it has bought: the wanted one, else another of the same kind it has, else
	// the free builder)
	if (!owns_class(id, want))
	{
		static const DOOR[] = { C_AIMER, C_DEADMAN, C_BULLDOZER, C_HUNTER, C_SHOOTER }
		static const OTHER[] = { C_HEALER, C_FIRE, C_ICE, C_ELECTRIC, C_SHOOTER, C_BOMBER, C_SCIENTIST, C_HUNTER, C_MINER }
		new alt = -1, start = random(16)
		if (door)
		{
			for (new i = 0; i < sizeof DOOR && alt < 0; i++)
				if (owns_class(id, DOOR[(start + i) % sizeof DOOR]))
					alt = DOOR[(start + i) % sizeof DOOR]
		}
		for (new i = 0; i < sizeof OTHER && alt < 0; i++)
			if (owns_class(id, OTHER[(start + i) % sizeof OTHER]))
				alt = OTHER[(start + i) % sizeof OTHER]
		want = alt >= 0 ? alt : C_BUILDER
	}
	if (want != C_BUILDER)
		bb_bot_unlock(id, want)
	new bool:got = bb_bot_class(id, want, class_level(id, want)) != 0
	if (got)
	{
		g_Class[id] = want
		g_ClassDoor[id] = door
	}
	if (get_pcvar_num(g_pDebug))
	{
		new owned
		for (new c = C_BUILDER; c <= C_MINER; c++)
			if (owns_class(id, c))
				owned++
		new name[32]
		get_user_name(id, name, charsmax(name))
		dbg("class %s (skill %d, role %d): owns %d, picked %d level %d%s%s", name, people_get_safe(id, "skill"), people_get_safe(id, "role"),
			owned, want, class_level(id, want), door ? " (door)" : "", got ? "" : " REFUSED")
	}
	return g_Class[id]
}

// The classes a bot has bought (Base Builder sells each for thousands of nuggets): how many by
// who it is - a newbie the free builder and maybe one, an average player a few, a good one
// most, a pro nearly all; regulars, clan players and admins two more, someone mostly afk one
// less. The everyday classes come first, the door's gun and pusher classes (Aimer, Deadman,
// Bulldozer) last, so only the experienced have those. The same person owns the same ones
// every time (from its name); never the Seeker (its rocket takes over the view)
bool:owns_class(id, cls)
{
	if (cls == C_BUILDER)
		return true
	if (cls == C_SEEKER || cls < 0)
		return false
	new skill = 1, role = 1
	if (LibraryExists("gm_people", LibType_Library))
	{
		new v = people_get(id, "skill")
		if (v >= 0)
			skill = v
		v = people_get(id, "role")
		if (v >= 0)
			role = v
	}
	static const LO[] = { 0, 2, 5, 9 }, HI[] = { 1, 4, 8, 12 }
	skill = clamp(skill, 0, 3)
	new name[32], h = 104729
	get_user_name(id, name, charsmax(name))
	for (new i = 0; name[i]; i++)
		h = (h * 31 + name[i]) & 0xFFFFFF
	new count = LO[skill] + h % (HI[skill] - LO[skill] + 1)
	if (role == 0 || role == 2 || role == 3)
		count += 2
	else if (role == 4)
		count -= 1
	// (the order it bought them in: the usual order, each class nudged by up to two places)
	static const ORDER[] = { C_HEALER, C_SHOOTER, C_HUNTER, C_FIRE, C_ICE, C_ELECTRIC, C_MINER, C_SCIENTIST,
		C_BOMBER, C_BULLDOZER, C_AIMER, C_DEADMAN }
	new mine = -1
	for (new i = 0; i < sizeof ORDER; i++)
		if (ORDER[i] == cls)
			mine = i
	if (mine < 0)
		return false
	new Float:at = float(mine) + float((h / (mine + 3)) % 25) / 10.0
	new before
	for (new i = 0; i < sizeof ORDER; i++)
		if (i != mine && float(i) + float((h / (i + 3)) % 25) / 10.0 < at)
			before++
	return before < count
}

// How far a bot has got with a class, by who it is (gm_people): a newbie a few levels, an
// average player the low teens, a good one about twenty, a pro near the top; regulars, clan
// players and admins have played more (+4), someone mostly afk less. The same person gets the
// same level every time (from its name), each class a little different
class_level(id, cls)
{
	new skill = 1, role = 1
	if (LibraryExists("gm_people", LibType_Library))
	{
		new v = people_get(id, "skill")
		if (v >= 0)
			skill = v
		v = people_get(id, "role")
		if (v >= 0)
			role = v
	}
	static const LO[] = { 2, 8, 15, 22 }, HI[] = { 5, 14, 22, 30 }
	skill = clamp(skill, 0, 3)
	new name[32], h = cls * 7919
	get_user_name(id, name, charsmax(name))
	for (new i = 0; name[i]; i++)
		h = (h * 31 + name[i]) & 0xFFFFFF
	new level = LO[skill] + h % (HI[skill] - LO[skill] + 1)
	// (role: regular drifter admin clan afk)
	if (role == 0 || role == 2 || role == 3)
		level += 4
	else if (role == 4)
		level -= 2
	return clamp(level, 1, 30)
}

// Zombies inside a base (in through a gap, or past the door's holders): a breach. Its builders
// (not the door's) fall back away from them, and the nearest with a frost grenade freezes the
// hole. When it's been clear a while, back to their spots. Zombies piling into the door are
// frozen there by a holder who has one
breach_tick(Float:now)
{
	static Float:next
	if (now < next)
		return
	next = now + 0.5
	for (g_S = 0; g_S < g_ActN; g_S++)
	{
		new k = g_Act[g_S]
		new inside, atDoor, Float:zp[3], Float:hole[3], Float:doorOut[3]
		if (g_DoorOp[g_S] >= 0)
			op_point(g_DoorOp[g_S], door_mid(), -40.0, doorOut)
		for (new z = 1; z <= MaxClients; z++)
		{
			if (!is_user_alive(z) || get_user_team(z) != USER_ZOMBIE)
				continue
			pev(z, pev_origin, zp)
			new a = botnav_area_at(zp)
			if (a >= 0 && a < g_AN && (g_InBase[a] & (1 << k)))
			{
				if (!inside)
					vec_copy(zp, hole)
				inside++
			}
			else if (g_DoorOp[g_S] >= 0 && get_distance_f(zp, doorOut) < 150.0)
				atDoor++
		}
		new bool:was = now < g_BreachUntil[g_S]
		if (inside)
		{
			vec_copy(hole, g_BreachAt[g_S])
			g_BreachUntil[g_S] = now + 10.0
			if (!was)
			{
				log_amx("[botbuild] breach: base %d, %d zombie(s) in at %.0f %.0f %.0f", k, inside, hole[0], hole[1], hole[2])
				for (new id = 1; id <= MaxClients; id++)
					if (human_bot(id) && g_BotBase[id] == g_S && !g_DoorHold[id])
						set_task(random_float(0.2, 0.9), "task_defend", id)
			}
			frost_at(hole, now, false)
		}
		else if (was && now >= g_BreachUntil[g_S] - 0.5)
		{
			// (clear again: back to the spots)
			g_BreachUntil[g_S] = 0.0
			for (new id = 1; id <= MaxClients; id++)
				if (human_bot(id) && g_BotBase[id] == g_S && g_FellBack[id])
					set_task(random_float(0.5, 2.0), "task_defend", id)
		}
		if (atDoor >= 3)
			frost_at(doorOut, now, true)
	}
}

// A frost grenade into the hole (slot g_S's base): the nearest of its builders who has one and
// sees it, one a few seconds (door: only one holding the door)
frost_at(const Float:at[3], Float:now, bool:door)
{
	if (now < g_FrostAt[g_S])
		return
	new best, Float:near = 900.0, Float:me[3]
	for (new id = 1; id <= MaxClients; id++)
	{
		if (!human_bot(id) || g_BotBase[id] != g_S || (door && !g_DoorHold[id]) || !user_has_weapon(id, CSW_SMOKEGRENADE))
			continue
		pev(id, pev_origin, me)
		new Float:d = get_distance_f(me, at)
		if (d < 120.0 || d > near || !sees(id, at, id))
			continue
		near = d
		best = id
	}
	if (!best)
		return
	g_FrostAt[g_S] = now + random_float(6.0, 9.0)
	server_cmd("ls_bot %d throw smoke %.0f %.0f %.0f 1", best, at[0], at[1], at[2])
	dbg("%d: frost at %.0f %.0f %.0f%s", best, at[0], at[1], at[2], door ? " (the door)" : "")
}

// The class's power (Base Builder's "moc" bind), when it makes sense: the medic when someone
// near is hurt, a trap or a station at its spot once the zombies come, the rest at a zombie
// it sees close by. The power's own cooldown has the last word
power_tick(id, Float:now)
{
	if (now < g_NextPower[id])
		return
	// (a door holder carried off its spot - pushed, or after a zombie that got past - goes back
	// to it rather than on after them)
	if (g_DoorHold[id] && g_Told[id])
	{
		new Float:at[3]
		pev(id, pev_origin, at)
		if (now > g_TUntil[id] && get_distance_f(at, g_Post[id]) > 200.0 && !zombie_near(id, at, 300.0, true))
		{
			g_TUntil[id] = now + 6.0
			task_defend(id)
		}
	}
	if (g_Class[id] < 0)
	{
		g_NextPower[id] = now + random_float(1.5, 4.0)
		return
	}
	g_NextPower[id] = now + random_float(1.5, 4.0)
	new cls = g_Class[id]
	if (cls == C_BUILDER || cls == C_SEEKER)
		return
	new Float:me[3]
	pev(id, pev_origin, me)
	new bool:use
	switch (cls)
	{
		case C_HEALER:
		{
			for (new p = 1; p <= MaxClients && !use; p++)
			{
				if (!is_user_alive(p) || get_user_team(p) != USER_HUMAN)
					continue
				new Float:pp[3]
				pev(p, pev_origin, pp)
				use = get_distance_f(me, pp) < 300.0 && get_user_health(p) < 70
			}
		}
		// (put down at its spot a few seconds into the fight, or when zombies close in)
		case C_HUNTER, C_SHOOTER, C_ELECTRIC: use = (now - g_ReleaseAt > 4.0 && now - g_ReleaseAt < 12.0) || zombie_near(id, me, 1000.0, false)
		default: use = zombie_near(id, me, 650.0, true)
	}
	if (use)
		amxclient_cmd(id, "moc")
	// (low on health: the shop's +50 HP, if it can afford it)
	if (get_user_health(id) < 45 && random_num(1, 100) <= 50)
		buy(id, 0, 100)
}

bool:zombie_near(id, const Float:me[3], Float:range, bool:seen)
{
	new Float:zp[3]
	for (new z = 1; z <= MaxClients; z++)
	{
		if (!is_user_alive(z) || get_user_team(z) != USER_ZOMBIE)
			continue
		pev(z, pev_origin, zp)
		if (get_distance_f(me, zp) > range)
			continue
		if (!seen || sees(id, zp, z))
			return true
	}
	return false
}

// Shopping when the fight starts and now and then after, as players do once they have the
// nuggets: the door's guns more damage and no recoil, the others a frost or fire grenade;
// zombies more health and regeneration (some keep their nuggets for later)
public task_shop(taskid)
{
	new id = taskid - TASK_SHOP
	if (!g_Shop || !is_user_alive(id) || !is_user_bot(id) || !bb_game())
		return
	// (looked at again now and then through the fight, as people do once they've the nuggets)
	set_task(random_float(20.0, 35.0), "task_shop", taskid)
	if (random_num(1, 100) <= 25)
		return
	if (get_user_team(id) == USER_HUMAN)
	{
		// (a frost grenade first, kept for a breach - the most useful thing a builder buys;
		// the door's guns more damage and no recoil after it, the others maybe a fire grenade)
		new bool:frost = buy(id, 5, 340) != 0
		if (g_DoorHold[id])
		{
			buy(id, 2, frost ? 220 : 120)
			if (random_num(1, 100) <= 60)
				buy(id, 3, 150)
		}
		else if (random_num(1, 100) <= 40)
			buy(id, 4, 340)
	}
	else if (get_user_team(id) == USER_ZOMBIE)
	{
		buy(id, 0, 270)
		if (random_num(1, 100) <= 40)
			buy(id, 2, 400)
	}
}

// One item from the bot's team's shop, if it has the nuggets (the shop's own price and checks
// decide); each once a life but the health
buy(id, item, cost)
{
	if (!g_Shop || bb_get_nugget(id) < cost || (item && (g_Bought[id] & (1 << item))))
		return 0
	new had = bb_get_nugget(id), r = bb_bot_buy(id, item)
	if (r)
		g_Bought[id] |= 1 << item
	dbg("%d: shop item %d (%d nuggets before, %d after)%s", id, item, had, bb_get_nugget(id), r ? "" : " refused")
	return r
}

// A gap along an opening's wall a zombie gets through: its first cell (none: -1; an opening
// that can't be shut: 0), its middle along the line in g_GapAt; the door counts with door 1
op_gap(o, door = 1)
{
	new k = g_Act[g_S]
	g_GapAt = op_mid(o)
	if (!g_OpWall[k][o])
		return 0
	new run, best = -1
	for (new c = 0; c <= g_Cells[g_S][o]; c++)
	{
		new bool:open = c < g_Cells[g_S][o] && ((g_H[g_S][o][c] < 0.0 && door) || (g_H[g_S][o][c] >= 0.0 && g_H[g_S][o][c] < 48.0))
		if (open)
		{
			run++
			continue
		}
		if (run >= 3)
		{
			best = c - run
			g_GapAt = g_OpA0[k][o] + (c - run * 0.5) * CELL
			return best
		}
		run = 0
	}
	return best
}

zombie_spawned(id)
{
	g_ZTarget[id] = -1
	g_ZUntil[id] = 0.0
	g_ZBash[id] = false
}

// Each zombie its opening, of either base: the weakest mostly (a gap, an opening that can't be
// shut, the door - held by the best, so not the first pick - a low wall), some the nearest;
// through it when there's a way, at it when not
zombie_tick(id, Float:now)
{
	if (now < g_ZUntil[id])
		return
	g_ZUntil[id] = now + random_float(6.0, 12.0)
	new Float:me[3]
	pev(id, pev_origin, me)
	new bool:nearest = random_num(1, 100) <= 35
	new best = -1, bestS, Float:bestVal = 999999.0, Float:bestAlong, bool:bestWay
	for (g_S = 0; g_S < g_ActN; g_S++)
	{
		new k = g_Act[g_S]
		for (new o = 0; o < g_OpN[k]; o++)
		{
			// (the inner layer is the builders' own business: zombies go for openings as before)
			if (g_OpInner[k][o])
				continue
			new Float:along = op_mid(o), Float:weak, bool:way
			if (!g_OpWall[k][o])
			{
				weak = 0.0
				way = true
			}
			else if (op_gap(o, 0) >= 0)
			{
				along = g_GapAt
				weak = 0.1
				way = true
			}
			else if (o == g_DoorOp[g_S] && op_gap(o, 1) >= 0)
			{
				along = g_GapAt
				weak = 0.4 + 0.1 * g_DoorBots[g_S]
				way = true
			}
			else
			{
				new Float:low = 9999.0
				for (new c = 0; c < g_Cells[g_S][o]; c++)
					if (g_H[g_S][o][c] >= 0.0)
						low = floatmin(low, g_H[g_S][o][c])
				weak = 1.0 + low / floatmax(1.0, g_OpTop[k][o])
			}
			new Float:p[3]
			op_point(o, along, -64.0, p)
			new Float:d = get_distance_f(me, p)
			new Float:val = nearest ? d : weak * 3000.0 + d
			if (val < bestVal)
			{
				bestVal = val
				best = o
				bestS = g_S
				bestAlong = along
				bestWay = way
			}
		}
	}
	if (best < 0)
		return
	g_S = bestS
	new Float:spot[3]
	// (a way in: aimed just inside, the path goes through it; none: packed up outside it)
	op_point(best, bestAlong, bestWay ? 56.0 : -56.0, spot)
	g_ZTarget[id] = best
	g_ZBash[id] = !bestWay
	op_point(best, bestAlong, -24.0, g_ZAt[id])
	server_cmd("ls_mode goal %d go_hold %.0f %.0f %.0f 0 72 %.0f 96", id, spot[0], spot[1], spot[2], g_ZUntil[id] - now + 2.0)
}

// ===========================================================================

public cmd_info()
{
	static const TASKS[][] = { "-", "fetching", "carrying", "placing", "in the base", "at the wall" }
	static const STYLES[][] = { "worker", "helper", "lazy" }
	if (g_Plan != 2)
	{
		server_print("[botbuild] no base on this map (%s)", g_Plan < 0 ? "no mesh or no place found" : "working it out")
		return PLUGIN_HANDLED
	}
	if (g_Marked)
		server_print("[botbuild] the map's Base spots")
	for (new k = 0; k < g_CandN; k++)
		server_print("[botbuild] base %d%s at %.0f %.0f %.0f: %d areas, %d openings, score %.1f", k,
			k == g_Act[0] ? " (this round)" : k == g_Act[1] ? " (this round, second)" : "",
			g_Center[k][0], g_Center[k][1], g_Center[k][2], g_RegN[k], g_OpN[k], g_CandScore[k])
	for (g_S = 0; g_S < g_ActN; g_S++)
	{
		new k = g_Act[g_S]
		for (new o = 0; o < g_OpN[k]; o++)
			server_print("  base %d opening %d: %s%s, %.0f wide, %.0f high, %d cells to build, %d at it%s", k, o, g_OpWall[k][o] ? "wall" : "held",
				o == g_DoorOp[g_S] ? " (door)" : g_OpInner[k][o] ? " (inner layer)" : "", g_OpA1[k][o] - g_OpA0[k][o], g_OpTop[k][o], op_need(o),
				g_Workers[g_S][o], g_Sealed[g_S][o] ? ", shut" : "")
	}
	server_print("  blocks this round: %d trips, %d taken, %d put in (%d handed over); lost %d reach, %d way, %d nowhere, %d in the way, %d taken, %d time up",
		g_Stat[ST_TRIP], g_Stat[ST_TAKEN], g_Stat[ST_PLACED], g_Stat[ST_HANDED], g_Stat[ST_REACH], g_Stat[ST_WAY], g_Stat[ST_FULL],
		g_Stat[ST_BLOCKED], g_Stat[ST_STOLEN], g_Stat[ST_LATE])
	new name[32]
	for (new id = 1; id <= MaxClients; id++)
	{
		if (!is_user_connected(id) || !is_user_bot(id) || g_Style[id] < 0)
			continue
		get_user_name(id, name, charsmax(name))
		server_print("  %-20s %-7s %-12s base %d%s%s class %d, blocks left %d, put in %d", name, STYLES[g_Style[id]], TASKS[g_Task[id]],
			g_Act[g_BotBase[id]], g_DoorHold[id] ? " (door)" : "", g_Sealer[g_BotBase[id]] == id ? " (sealer)" : "", g_Class[id], g_Quota[id], g_Placed[id])
	}
	return PLUGIN_HANDLED
}

// gm_people's value, -1 without it (for the debug log)
people_get_safe(id, const key[])
{
	return LibraryExists("gm_people", LibType_Library) ? people_get(id, key) : -1
}
