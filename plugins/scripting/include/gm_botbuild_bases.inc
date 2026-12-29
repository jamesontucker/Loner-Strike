/*
	gm_botbuild_bases.inc - saved bases (part of gm_botbuild; included once, after its globals)

	A person builds a good base once and saves it; the bots rebuild that base.

	What a block is called: its brush model in the map, "*N" (the number the map's compiler gave
	it: the same every round, every load, on Windows and Linux, as long as it's the same .bsp).
	The entity's number isn't kept (it moves with maxplayers and the plugins), and the maps'
	blocks have no targetname. Its size is kept too: a block that's another size in this map's
	version is left out. Its turned shape is the model it looks like (Base Builder's rotate swaps
	modelindex, never model). A copy (Base Builder's F) is the same model again.

	Files, one a map, plain text:
	  data/gamemodes/bases/<map>.txt   the player's own (the app's backups take data/gamemodes,
	                                   updates leave it alone)
	  data/bases/<map>.txt             ours, installed with the app (can't be changed in game)
	  data/gamemodes/bases_play/<map>.txt  on a hosted server: the bases its host saved in Play,
	                                   copied there by the app ("Bring my saved bases"); changed
	                                   in Play, not in game here

	  lsbase 1
	  base <name>
	  in x y z                         the floor inside, where the saver stood
	  room x0 y0 z0 x1 y1 z1           the inside (none: it never closed, so no sealing check)
	  way x y z duck                   the way in, from outside: floor points, 1: crouched to the next
	  open x y z axis in half seal     an opening; the first is the door (axis 0: the wall runs along x;
	                                   in: the inside's side of it, 1 or -1)
	  block N S x y z sx sy sz         block *N looking like *S, its middle, its size
	  step x y z f                     the way in as someone showed it, 20 a second (f: 1 crouched, 2 on the
	                                   ground, 4 on the map's own ground, not a block)
	  end
	A line that can't be read, or doesn't fit the map, is left out; a base with fewer than
	MIN_BLK blocks isn't kept.

	The way in: good bases are hard to get into, a crouched jump into a tight gap, so nobody's
	expected to walk in. One found by the feeling out below is used; else (or better) the saver
	shows it ("Show the bots how to get in"): what they did is kept step by step, and bots do just
	that, one at a time - the engine still stops them at walls and players. Builders nearly always
	make it; a zombie now and then, by its skill (zombie_try). A base nobody has shown the way into
	isn't built by bots. A builder still outside when the prep's about over is put inside.

	Which base the bots build: a saved one when there is one for the map (one near what the team
	can build, not the last again), else the map's Base spots, else the bots' own pick. A big
	team's second base: another saved one well away, else a Base spot or the bots' own pick.

	How: gm_botbuild's builders, their jobs from the saved list (sb_pick) instead of the wall
	plan - low blocks first, the ones by the door after the rest of the wall, high ones last.
	Never one in the way in, on a person's block, on a player, or that shuts a player in. A block
	a person took: another just like it, or it's left out. Once they're done (or time's running
	out) the base is felt out from inside with a crouching player's box, as when it was saved: a
	way out that isn't one of its openings becomes an opening of gm_botbuild's own, walled the
	usual way.

	Cvar: gm_botbuild_saved 1 (0: bots don't build saved bases)
	Say /bases (Base Builder's chat, admins and the player in Play); console ls_bases
	Server commands: gm_bases (the list), gm_bases_test (for sims: saves what stands round the
	first base being built, as "TEST")
*/

#define SBK        8                                   // gm_botbuild's candidate slots from here are saved bases
#define SB_MAX     16
#define TW_I        (SB_MAX - 1)                       // the round's tower, as a saved base
#define TW_B        (SB_MAX - 2)                       // its boost, a second way up
#define SB_SAVED    (SB_MAX - 2)                       // the saved bases people keep: the two slots above are the tower's
#define SB_ALL     (SB_MAX + MAX_ACT)                 // (after the saved ones: the hard doors of the bots' own bases, one a slot)
#define SB_BLK     64
#define SB_WAY     16
#define SB_OPEN    4
#define SB_MODELS  512
#define SB_NAME    28
#define MIN_BLK    3
#define SB_TASK    48727
#define SB_PATH    200                                 // (ten seconds)
#define SB_REC     400
#define SB_STEP    0.05

native bb_bot_clone(ent)

// ---- the map's blocks, as they were when it loaded
new bool:g_MOk[SB_MODELS], g_MIdx[SB_MODELS], g_MTeam[SB_MODELS]
new Float:g_MLo[SB_MODELS][3], Float:g_MHi[SB_MODELS][3], Float:g_MHome[SB_MODELS][3], Float:g_MVec[SB_MODELS][3]
new bool:g_SbNoClone

// ---- the saved bases
new bool:g_SbGone[SB_ALL]                              // deleted: out of the list at the round's end (it may be being built)
new g_SbN, g_SbName[SB_ALL][SB_NAME], bool:g_SbOurs[SB_ALL]
new bool:g_SbPlay[SB_ALL]                              // (one of ours: the host's, from Play)
new Float:g_SbIn[SB_ALL][3], Float:g_SbLo[SB_ALL][3], Float:g_SbHi[SB_ALL][3], bool:g_SbRoom[SB_ALL]
new g_SbWayN[SB_ALL], Float:g_SbWay[SB_ALL][SB_WAY][3], bool:g_SbDuck[SB_ALL][SB_WAY]
new g_SbOpN[SB_ALL], Float:g_SbOp[SB_ALL][SB_OPEN][3], g_SbAx[SB_ALL][SB_OPEN], g_SbDir[SB_ALL][SB_OPEN]
new Float:g_SbHalf[SB_ALL][SB_OPEN], Float:g_SbSeal[SB_ALL][SB_OPEN]
new g_SbBN[SB_ALL], g_SbM[SB_ALL][SB_BLK], g_SbS[SB_ALL][SB_BLK], Float:g_SbAt[SB_ALL][SB_BLK][3], Float:g_SbSz[SB_ALL][SB_BLK][3]
new g_SbPN[SB_ALL], Float:g_SbP[SB_ALL][SB_PATH][3], g_SbPF[SB_ALL][SB_PATH]
// showing the way in: who, into which base
new g_RecWho, g_RecIdx = -1, g_RecName[SB_NAME], g_RecN, Float:g_RecNext, Float:g_RecIn, bool:g_RecOut, Float:g_RecP[SB_REC][3], g_RecF[SB_REC]
// bots doing it
new g_RpBase[33] = { -1, ... }, g_RpSlot[33], Float:g_RpAt[33], g_RpMiss[33], Float:g_RpNext[33]
// (how far along the way it's got, and since when; the jump it took last (its first air point), when it left the ground,
// and since when it's stood waiting on a booster's head)
new g_RpW[33], Float:g_RpWAt[33], g_RpJumpW[33], Float:g_RpAirAt[33], Float:g_RpWaitAt[33]
// (missed it: back to its start by its keys, out of the next one's way, till then)
// (a zombie's go at a bot base's sill or crawl lid: rolled once as it comes to the door (z_chance), kept a while - made, it
// goes over or under by any means; not, it keeps off the jump and the crouch there till the next go)
new bool:g_ZDoorOk[33], Float:g_ZDoorUntil[33], bool:g_ZDoorNear[33], g_ZRolls[2], g_RpContested[33], Float:g_ZDoorMadeAt[33], Float:g_RpHeadAt[33], g_RpResync[33], g_RpBroken[33]
new Float:g_RpBackUntil[33], Float:g_RpBackTo[33][3], bool:g_RpTuck[33], g_RpKilled[MAX_ACT][2], Float:g_RpBackup[33], Float:g_RpRunupAt[33], bool:g_RpBalk[33]
new g_RpWho[MAX_ACT], g_RpFails[33], g_WayId          // whose turn it is of the builders; the bot way_step is for
new Float:g_RpTurn[MAX_ACT]                             // the next zombie's turn
new g_RpDone[MAX_ACT][2], g_RpTries[MAX_ACT][2]        // (the log) tries and successes: zombies, builders
new g_SbBad, bool:g_SbFull                             // lines left out of the player's own file; it had more than fit
new g_SbDir_[128], g_SbMap[64]
new g_pSaved, g_pHard, g_pZTry, g_pDoors
// each base's way in this round (DK_HARD unless drawn: a base made after the build's start keeps the hard door)
enum { DK_HARD, DK_PLAIN, DK_CRAWL, DK_JUMP, DK_TOWER }
new g_DoorKind[MAX_ACT]
new Float:g_KeepTo[33][2], Float:g_KeepBack[33]
new Float:g_SbAvoid[33][3], Float:g_SbAvoidAt[33], g_SbReapp[33]   // (a door block's carrier: the approach it couldn't make, and how many tries)          // (keep_in: a builder's step back onto its base's floor, by its keys)

// ---- this round
enum { I_TODO, I_SKIP }
new g_SbBase[MAX_ACT] = { -1, ... }, g_SbLast = -1, g_SbNext = -1
new g_SbOrd[MAX_ACT][SB_BLK], g_SbState[MAX_ACT][SB_BLK], g_SbTries[MAX_ACT][SB_BLK], g_SbB[MAX_ACT][SB_BLK]
new bool:g_SbCopy[MAX_ACT][SB_BLK]
new g_SbItem[33]
new Float:g_SbDoneAt[MAX_ACT], g_SbDone[MAX_ACT], g_SbTrap[MAX_ACT], g_SbWaits[MAX_ACT]
new bool:g_SbChecked[MAX_ACT], bool:g_SbFinal[MAX_ACT], g_SbLooks[MAX_ACT], bool:g_PersonSeen[MAX_ACT]

// ---- feeling out a base (one at a time)
#define SF_MAX   3000
#define SF_HASH  4096
#define SF_STEP  16.0
#define SF_TICK  80
#define SF_PATH  512
enum { SF_IDLE, SF_SAVE, SF_CHECK, SF_FINAL, SF_HELP }
new g_SfKind, g_SfSlot, g_SfWho, g_SfPass
new g_SfN, g_SfAt, Float:g_SfP[SF_MAX][3], g_SfPar[SF_MAX], g_SfIx[SF_MAX], g_SfIy[SF_MAX], g_SfNx[SF_MAX], g_SfHash[SF_HASH]
new g_SfEnd, g_SfPathN, g_SfPath[SF_PATH]
new Float:g_SfFrom[3]
new g_SfBoxN, Float:g_SfBLo[SB_BLK][3], Float:g_SfBHi[SB_BLK][3]
new g_TestPerson                                         // (gm_bases_test person: a bot taken for a person)
new g_SfOpN, g_SfOp0, Float:g_SfOp[SB_OPEN + 4][3], g_SfAx[SB_OPEN + 4], g_SfDir[SB_OPEN + 4], Float:g_SfHalf[SB_OPEN + 4], Float:g_SfSeal[SB_OPEN + 4]
// (how far each way along its wall an opening's seal runs from its middle: a wide gap found at two places is one)
new Float:g_SfLen[SB_OPEN + 4]
new bool:g_SfMark, Float:g_SfMarkAt[3]
// the base being saved
new g_SvBN, g_SvM[SB_BLK], g_SvS[SB_BLK], Float:g_SvAt[SB_BLK][3], Float:g_SvSz[SB_BLK][3], bool:g_SvMore, g_SvName[SB_NAME]
new g_SvWayN, Float:g_SvWay[SB_WAY][3], bool:g_SvDuck[SB_WAY]
new Float:g_Aside[33]                                 // (getting out of the next one's way until then)
new bool:g_Kept[33]                                  // (a builder bot that's in its base)
new bool:g_DoorMark[33], Float:g_DoorAt[33][3]
new g_MenuBase[33], g_MenuName[33][SB_NAME]

// ===========================================================================
// Start, and gm_botbuild's hooks that aren't about building
// ===========================================================================

sb_init()
{
	ls_register_dictionaries()
	g_pSaved = register_cvar("gm_botbuild_saved", "1")
	// (the bots' own bases: a door to crouch-jump through, 0: a plain gap)
	g_pHard = register_cvar("gm_botbuild_harddoor", "1")
	// (with it on, each base's way in is drawn as people build theirs: mixed (the default), or one kind every round -
	// hard (a sill to crouch-jump, a lid over it), plain (a gap), crawl (a lid at crouch height, no sill), jump (the sill
	// alone); or four weights in that order: plain hard crawl jump. The same base every round with the same hard door
	// was what people saw of the bots. On the Rules page)
	g_pDoors = register_cvar("gm_botbuild_doors", "mixed")
	// (how often of 100 a zombie bot makes a way in like that, the least skilled; 4 more a step of skill)
	g_pZTry = register_cvar("gm_botbuild_zombie_try", "5")
	register_clcmd("ls_bases", "cmd_bases")
	register_clcmd("ls_basename", "cmd_basename")
	register_clcmd("ls_helpbase", "cmd_helpbase")
	register_srvcmd("gm_bases", "cmd_bases_info")
	register_srvcmd("gm_bases_test", "cmd_bases_test")
	register_forward(FM_CmdStart, "sb_cmdstart")
	RegisterHam(Ham_Killed, "player", "sb_killed", 1, true)
	RegisterHam(Ham_TakeDamage, "player", "sb_hurt", 1, true)
	register_forward(FM_PlayerPreThink, "sb_prethink")
	register_forward(FM_PlayerPostThink, "sb_postthink", 1)
	register_forward(FM_StartFrame, "sb_startframe")
}

// (the natives an older Base Builder build doesn't have: bases are then built without copies)
bool:sb_native(const name[])
{
	if (!equal(name, "bb_bot_clone"))
		return false
	g_SbNoClone = true
	return true
}

sb_cfg()
{
	new ent = -1, n
	while ((ent = engfunc(EngFunc_FindEntityByString, ent, "classname", "func_wall")) > 0)
	{
		n = sb_model(ent)
		if (n <= 0 || g_MOk[n] || !is_block(ent))
			continue
		g_MOk[n] = true
		g_MIdx[n] = pev(ent, pev_modelindex)
		g_MTeam[n] = pev(ent, pev_team)
		pev(ent, pev_mins, g_MLo[n])
		pev(ent, pev_maxs, g_MHi[n])
		pev(ent, pev_vuser1, g_MVec[n])
		pev(ent, pev_origin, g_MHome[n])
		for (new i = 0; i < 3; i++)
			g_MHome[n][i] += (g_MLo[n][i] + g_MHi[n][i]) * 0.5
	}
	get_localinfo("amxx_datadir", g_SbDir_, charsmax(g_SbDir_))
	if (!g_SbDir_[0])
		copy(g_SbDir_, charsmax(g_SbDir_), "addons/amxmodx/data")
	get_mapname(g_SbMap, charsmax(g_SbMap))
	strtolower(g_SbMap)
	// (the map's name goes into a path: plain ones only)
	for (new i = 0; g_SbMap[i]; i++)
		if (!isalnum(g_SbMap[i]) && g_SbMap[i] != '_' && g_SbMap[i] != '-')
		{
			log_amx("[botbuild] saved bases are off: the map's name can't be a file's name")
			g_SbMap[0] = 0
			return
		}
	sb_load_all()
}

// The number N of a block's model "*N" (0: it has none)
sb_model(ent)
{
	new m[16]
	pev(ent, pev_model, m, charsmax(m))
	if (m[0] != '*')
		return 0
	new n = str_to_num(m[1])
	return n > 0 && n < SB_MODELS ? n : 0
}

// The model a block looks like now (another's when it's been turned)
sb_shape(ent)
{
	new m = sb_model(ent), idx = pev(ent, pev_modelindex)
	if (!m || (g_MOk[m] && g_MIdx[m] == idx))
		return m
	for (new n = 1; n < SB_MODELS; n++)
		if (g_MOk[n] && g_MIdx[n] == idx)
			return n
	return 0
}

// (the two candidate slots saved bases go in, SBK and SBK + 1 - not MAX_ACT's worth: with more bases at once
// that ran into HELPK, a person's base)
#define SB_SLOTS 2

bool:sb_is(k)
{
	return k >= SBK && k < SBK + SB_SLOTS
}

// The saved base in candidate slot k (-1 none)
sb_of(k)
{
	return k >= SBK && k < SBK + SB_SLOTS ? g_SbBase[k - SBK] : -1
}

// The base a slot's blocks to place and way in are kept under: the saved one, or its own hard door's
sb_idx(s)
{
	new i = sb_of(g_Act[s])
	return i >= 0 ? i : SB_MAX + s
}

bool:sb_bot(id)
{
	return g_ActN > 0 && g_BotBase[id] < g_ActN && sb_is(g_Act[g_BotBase[id]])
}

// ===========================================================================
// The files
// ===========================================================================

sb_path(out[], len, bool:ours, const ext[] = "txt")
{
	formatex(out, len, "%s/%sbases/%s.%s", g_SbDir_, ours ? "" : "gamemodes/", g_SbMap, ext)
}

sb_load_all()
{
	g_SbN = 0
	g_SbNext = g_SbLast = -1
	g_SbBad = 0
	g_SbFull = false
	if (!g_SbMap[0])
		return
	// (the player's own first: those are kept if there are more than fit; then the host's from Play)
	sb_load(false)
	sb_load(true, true)
	sb_load(true)
	if (g_SbN)
		log_amx("[botbuild] %d saved base(s) for %s", g_SbN, g_SbMap)
}

sb_load(bool:ours, bool:play = false)
{
	new path[192]
	if (play)
		formatex(path, charsmax(path), "%s/gamemodes/bases_play/%s.txt", g_SbDir_, g_SbMap)
	else
		sb_path(path, charsmax(path), ours)
	new f = fopen(path, "rt")
	if (!f)
		return
	new line[256], kind[12], a[8][20], bad, bool:head, bool:open, bool:rest
	for (new n = 0; n < 4096 && fgets(f, line, charsmax(line)) > 0; n++)
	{
		// (the rest of a line too long to be one of ours)
		new bool:skip = rest
		new len = strlen(line)
		rest = len > 0 && line[len - 1] != '^n' && !feof(f)
		if (skip)
			continue
		replace_string(line, charsmax(line), "^t", " ")
		trim(line)
		if (!line[0] || (line[0] == '/' && line[1] == '/'))
			continue
		if (!head)
		{
			if (!equal(line, "lsbase 1"))
			{
				log_amx("[botbuild] %s isn't a saved bases file this version can read: left alone", path)
				fclose(f)
				// (never written over)
				if (!ours)
					g_SbFull = true
				return
			}
			head = true
			continue
		}
		if (equal(line, "base", 4) && (!line[4] || line[4] == ' '))
		{
			if (open)
				sb_keep()
			open = false
			if (g_SbN >= SB_SAVED)
			{
				log_amx("[botbuild] more than %d saved bases: the rest of %s is left out", SB_SAVED, path)
				if (!ours)
					g_SbFull = true
				break
			}
			open = true
			copy(g_SbName[g_SbN], SB_NAME - 1, line[min(5, strlen(line))])
			sb_clean(g_SbName[g_SbN])
			if (!g_SbName[g_SbN][0])
				sb_new_name(g_SbName[g_SbN])
			// (an installed or Play base named like one listed before it gets a number: the menus find
			// a base by its name too, and the player's own, listed first, keep theirs)
			else if (ours)
				sb_unique_name(g_SbN)
			g_SbOurs[g_SbN] = ours
			g_SbPlay[g_SbN] = play
			g_SbGone[g_SbN] = false
			g_SbWayN[g_SbN] = g_SbOpN[g_SbN] = g_SbBN[g_SbN] = g_SbPN[g_SbN] = 0
			g_SbRoom[g_SbN] = false
			// (no place inside yet: sb_keep leaves it out)
			g_SbIn[g_SbN][0] = 99999.0
			continue
		}
		kind[0] = 0
		for (new i = 0; i < sizeof a; i++)
			a[i][0] = 0
		parse(line, kind, charsmax(kind), a[0], charsmax(a[]), a[1], charsmax(a[]), a[2], charsmax(a[]), a[3], charsmax(a[]),
			a[4], charsmax(a[]), a[5], charsmax(a[]), a[6], charsmax(a[]), a[7], charsmax(a[]))
		if (equal(kind, "end"))
		{
			if (open)
				sb_keep()
			open = false
			continue
		}
		if (!open || !sb_line(kind, a))
			bad++
	}
	fclose(f)
	if (open)
		sb_keep()
	if (bad)
	{
		log_amx("[botbuild] %s: %d line(s) left out (not readable, or not this map's blocks)", path, bad)
		if (!ours)
			g_SbBad = bad
	}
}

// One line of the base being read (false: left out)
bool:sb_line(const kind[], const a[8][20])
{
	new i = g_SbN, Float:v[8], n
	for (n = 0; n < 8 && a[n][0]; n++)
		if (!sb_num(a[n], v[n]))
			return false
	if (equal(kind, "in"))
	{
		if (n != 3)
			return false
		for (new j = 0; j < 3; j++)
			g_SbIn[i][j] = v[j]
		return true
	}
	if (equal(kind, "room"))
	{
		if (n != 6)
			return false
		for (new j = 0; j < 3; j++)
		{
			if (v[j + 3] - v[j] < 32.0 || v[j + 3] - v[j] > 2048.0)
				return false
			g_SbLo[i][j] = v[j]
			g_SbHi[i][j] = v[j + 3]
		}
		g_SbRoom[i] = true
		return true
	}
	if (equal(kind, "way"))
	{
		new w = g_SbWayN[i]
		if (n != 4 || w >= SB_WAY)
			return false
		for (new j = 0; j < 3; j++)
			g_SbWay[i][w][j] = v[j]
		g_SbDuck[i][w] = v[3] > 0.5
		g_SbWayN[i]++
		return true
	}
	if (equal(kind, "step"))
	{
		new w = g_SbPN[i]
		if (n != 4 || w >= SB_PATH)
			return false
		// (nobody moves further than that in a twentieth of a second)
		if (w)
			for (new j = 0; j < 3; j++)
				if (floatabs(v[j] - g_SbP[i][w - 1][j]) > 80.0)
					return false
		for (new j = 0; j < 3; j++)
			g_SbP[i][w][j] = v[j]
		g_SbPF[i][w] = floatround(v[3]) & 7
		g_SbPN[i]++
		return true
	}
	if (equal(kind, "open"))
	{
		new o = g_SbOpN[i]
		if (n != 7 || o >= SB_OPEN || (v[3] != 0.0 && v[3] != 1.0) || floatabs(v[4]) != 1.0)
			return false
		for (new j = 0; j < 3; j++)
			g_SbOp[i][o][j] = v[j]
		g_SbAx[i][o] = floatround(v[3])
		g_SbDir[i][o] = floatround(v[4])
		g_SbHalf[i][o] = floatclamp(v[5], 16.0, 96.0)
		g_SbSeal[i][o] = floatclamp(v[6], 16.0, 192.0)
		g_SbOpN[i]++
		return true
	}
	if (equal(kind, "block"))
	{
		new b = g_SbBN[i]
		if (n != 8 || b >= SB_BLK || !(v[0] >= 1.0 && v[0] < SB_MODELS) || !(v[1] >= 1.0 && v[1] < SB_MODELS))
			return false
		new m = floatround(v[0]), s = floatround(v[1])
		if (!g_MOk[m] || !g_MOk[s])
			return false
		for (new j = 0; j < 3; j++)
			if (floatabs(g_MHi[s][j] - g_MLo[s][j] - v[5 + j]) > 2.0)
				return false
		g_SbM[i][b] = m
		g_SbS[i][b] = s
		for (new j = 0; j < 3; j++)
		{
			g_SbAt[i][b][j] = v[2 + j]
			g_SbSz[i][b][j] = v[5 + j]
		}
		g_SbBN[i]++
		return true
	}
	return false
}

// A number, all of it, where a map can have something (false: it isn't)
bool:sb_num(const s[], &Float:v)
{
	new end
	v = strtof(s, end)
	return end > 0 && !s[end] && v > -8192.0 && v < 8192.0
}

// The base just read: kept when it can be used
sb_keep()
{
	new i = g_SbN, why[48]
	if (g_SbIn[i][0] > 90000.0)
		copy(why, charsmax(why), "no place inside")
	else if (g_SbBN[i] < MIN_BLK)
		copy(why, charsmax(why), "too few of its blocks are on this map")
	if (why[0])
	{
		log_amx("[botbuild] saved base ^"%s^" left out: %s", g_SbName[i], why)
		if (!g_SbOurs[i])
			g_SbBad++
		return
	}
	if (!g_SbRoom[i])
		sb_no_room(i)
	g_SbN++
}

sb_no_room(i)
{
	for (new j = 0; j < 3; j++)
	{
		g_SbLo[i][j] = g_SbIn[i][j] - (j == 2 ? 24.0 : 128.0)
		g_SbHi[i][j] = g_SbIn[i][j] + (j == 2 ? 96.0 : 128.0)
	}
}

// The player's own bases, written anew (true: it's on the disk). To a new file first, so a
// full disk doesn't lose the old one
bool:sb_write()
{
	new dir[160], path[192], part[192]
	formatex(dir, charsmax(dir), "%s/gamemodes", g_SbDir_)
	if (!dir_exists(dir))
		mkdir(dir)
	add(dir, charsmax(dir), "/bases")
	if (!dir_exists(dir))
		mkdir(dir)
	sb_path(path, charsmax(path), false)
	sb_path(part, charsmax(part), false, "part")
	new f = fopen(part, "wt")
	if (!f)
		return false
	fprintf(f, "lsbase 1^n// Loner-Strike: bases saved on %s (say /bases in Base Builder)^n", g_SbMap)
	for (new i = 0; i < g_SbN; i++)
	{
		if (g_SbOurs[i] || g_SbGone[i])
			continue
		fprintf(f, "base %s^n", g_SbName[i])
		fprintf(f, "in %.1f %.1f %.1f^n", g_SbIn[i][0], g_SbIn[i][1], g_SbIn[i][2])
		if (g_SbRoom[i])
			fprintf(f, "room %.1f %.1f %.1f %.1f %.1f %.1f^n", g_SbLo[i][0], g_SbLo[i][1], g_SbLo[i][2], g_SbHi[i][0], g_SbHi[i][1], g_SbHi[i][2])
		for (new w = 0; w < g_SbWayN[i]; w++)
			fprintf(f, "way %.1f %.1f %.1f %d^n", g_SbWay[i][w][0], g_SbWay[i][w][1], g_SbWay[i][w][2], g_SbDuck[i][w] ? 1 : 0)
		for (new w = 0; w < g_SbPN[i]; w++)
			fprintf(f, "step %.2f %.2f %.2f %d^n", g_SbP[i][w][0], g_SbP[i][w][1], g_SbP[i][w][2], g_SbPF[i][w])
		for (new o = 0; o < g_SbOpN[i]; o++)
			fprintf(f, "open %.1f %.1f %.1f %d %d %.1f %.1f^n", g_SbOp[i][o][0], g_SbOp[i][o][1], g_SbOp[i][o][2], g_SbAx[i][o], g_SbDir[i][o],
				g_SbHalf[i][o], g_SbSeal[i][o])
		for (new b = 0; b < g_SbBN[i]; b++)
			fprintf(f, "block %d %d %.2f %.2f %.2f %.1f %.1f %.1f^n", g_SbM[i][b], g_SbS[i][b], g_SbAt[i][b][0], g_SbAt[i][b][1], g_SbAt[i][b][2],
				g_SbSz[i][b][0], g_SbSz[i][b][1], g_SbSz[i][b][2])
		fputs(f, "end^n")
	}
	// (fclose can't say if the disk filled up: what's there is read back)
	fputs(f, "// all of it^n")
	fclose(f)
	new bool:whole, line[64]
	f = fopen(part, "rt")
	if (f)
	{
		while (fgets(f, line, charsmax(line)) > 0)
			whole = equal(line, "// all of it", 12) != 0
		fclose(f)
	}
	if (!whole)
	{
		delete_file(part)
		return false
	}
	if (file_exists(path))
	{
		// (lines this map's version doesn't have: the old file is kept beside it, not lost)
		if (g_SbBad)
		{
			new old[192]
			sb_path(old, charsmax(old), false, "old.txt")
			if (file_exists(old))
				delete_file(old)
			rename_file(path, old, 1)
			g_SbBad = 0
		}
		else
			delete_file(path)
	}
	return rename_file(part, path, 1) != 0
}

// A name safe to show, log and write: plain characters, one line
sb_clean(s[])
{
	new n
	for (new i = 0; s[i] && n < SB_NAME - 1; i++)
	{
		new c = s[i]
		if (c < 32 || c > 126 || c == '"' || c == '\' || c == '%' || c == ';' || c == '#' || c == '/')
			continue
		s[n++] = c
	}
	s[n] = 0
	trim(s)
}

sb_new_name(out[SB_NAME])
{
	for (new n = 1; n <= SB_MAX + 1; n++)
	{
		formatex(out, charsmax(out), "Base %d", n)
		new bool:had
		for (new i = 0; i < g_SbN; i++)
			if (equali(g_SbName[i], out))
				had = true
		if (!had)
			return
	}
}

// Base i's name made unlike every base before it: "Name (2)", "Name (3)" ...
sb_unique_name(i)
{
	new base[SB_NAME]
	copy(base, charsmax(base), g_SbName[i])
	for (new n = 2; n <= SB_ALL + 1 && sb_name_before(i); n++)
	{
		new suf[8]
		formatex(suf, charsmax(suf), " (%d)", n)
		copy(g_SbName[i], SB_NAME - 1 - strlen(suf), base)
		trim(g_SbName[i])
		add(g_SbName[i], SB_NAME - 1, suf)
	}
}

bool:sb_name_before(i)
{
	for (new j = 0; j < i; j++)
		if (equali(g_SbName[j], g_SbName[i]))
			return true
	return false
}

// Base i out of the list (the file isn't touched)
sb_remove(i)
{
	for (new j = i; j < g_SbN - 1; j++)
		sb_copy(j + 1, j)
	g_SbN--
	if (g_SbNext == i)
		g_SbNext = -1
	else if (g_SbNext > i)
		g_SbNext--
	g_SbLast = -1
}

sb_copy(from, to)
{
	copy(g_SbName[to], SB_NAME - 1, g_SbName[from])
	g_SbOurs[to] = g_SbOurs[from]
	g_SbPlay[to] = g_SbPlay[from]
	g_SbGone[to] = g_SbGone[from]
	g_SbRoom[to] = g_SbRoom[from]
	g_SbWayN[to] = g_SbWayN[from]
	g_SbOpN[to] = g_SbOpN[from]
	g_SbBN[to] = g_SbBN[from]
	g_SbIn[to] = g_SbIn[from]
	g_SbLo[to] = g_SbLo[from]
	g_SbHi[to] = g_SbHi[from]
	for (new w = 0; w < SB_WAY; w++)
	{
		vec_copy(g_SbWay[from][w], g_SbWay[to][w])
		g_SbDuck[to][w] = g_SbDuck[from][w]
	}
	g_SbPN[to] = g_SbPN[from]
	for (new w = 0; w < SB_PATH; w++)
	{
		vec_copy(g_SbP[from][w], g_SbP[to][w])
		g_SbPF[to][w] = g_SbPF[from][w]
	}
	for (new o = 0; o < SB_OPEN; o++)
	{
		vec_copy(g_SbOp[from][o], g_SbOp[to][o])
		g_SbAx[to][o] = g_SbAx[from][o]
		g_SbDir[to][o] = g_SbDir[from][o]
		g_SbHalf[to][o] = g_SbHalf[from][o]
		g_SbSeal[to][o] = g_SbSeal[from][o]
	}
	for (new b = 0; b < SB_BLK; b++)
	{
		g_SbM[to][b] = g_SbM[from][b]
		g_SbS[to][b] = g_SbS[from][b]
		vec_copy(g_SbAt[from][b], g_SbAt[to][b])
		vec_copy(g_SbSz[from][b], g_SbSz[to][b])
	}
}

// ===========================================================================
// Saving, in game
// ===========================================================================

bool:sb_can(id)
{
	return is_user_connected(id) && !is_user_bot(id) && ((get_user_flags(id) & (ADMIN_CFG | ADMIN_MAP)) || (id == 1 && !is_dedicated_server()))
}

// (for Base Builder's main menu and chat: callfunc)
public sb_can_cf(id)
{
	return sb_can(id) ? 1 : 0
}

public sb_menu_cf(id)
{
	cmd_bases(id)
	return 1
}

stock sb_say(id, const key[], any:...)
{
	new msg[190]
	// (the key's text in the player's language, what follows put in it)
	new text[160]
	if (!ls_lookup(text, charsmax(text), key, id))
	{
		if (id && id == g_TestPerson)
			log_amx("[botbuild] (to %n) %s: no text for it", id, key)
		return
	}
	vformat(msg, charsmax(msg), text, 3)
	client_print_color(id, print_team_default, "^4[BaseBuilder]^1 %s", msg)
	if (id && id == g_TestPerson)
		log_amx("[botbuild] (to %n) %s", id, msg)
}

public cmd_bases(id)
{
	if (!is_user_connected(id))
		return PLUGIN_HANDLED
	if (!sb_can(id))
	{
		sb_say(id, "BBS_NO_RIGHT")
		return PLUGIN_HANDLED
	}
	if (!g_SbMap[0])
	{
		sb_say(id, "BBS_CANT_WRITE")
		return PLUGIN_HANDLED
	}
	new menu = menu_create(fmt("\r[BaseBuilder]\y %L", id, "BBS_TITLE"), "sb_main_h")
	menu_additem(menu, fmt("%L \d[\r%d\d]", id, "BBS_SAVE_MINE", sb_collect(id, false)))
	menu_additem(menu, fmt("%L \d[\r%d\d]", id, "BBS_SAVE_NEAR", sb_collect(id, true)))
	menu_additem(menu, fmt("%L \d[\r%L\d]^n", id, "BBS_DOOR", id, g_DoorMark[id] ? "BBS_DOOR_SET" : "BBS_DOOR_AUTO"))
	menu_additem(menu, fmt("%L \d[\r%d\d]", id, "BBS_LIST", sb_count()))
	menu_setprop(menu, MPROP_EXITNAME, fmt("%L", id, "BBS_EXIT"))
	menu_display(id, menu)
	return PLUGIN_HANDLED
}

public sb_main_h(id, menu, item)
{
	menu_destroy(menu)
	if (item < 0 || !sb_can(id))
		return PLUGIN_HANDLED
	switch (item)
	{
		case 0, 1: sb_save(id, item == 1)
		case 2:
		{
			if (!g_DoorMark[id] && is_user_alive(id))
			{
				pev(id, pev_origin, g_DoorAt[id])
				g_DoorAt[id][2] = feet_of(id) + 18.0
				g_DoorMark[id] = true
			}
			else
				g_DoorMark[id] = false
			cmd_bases(id)
		}
		case 3: sb_list(id)
	}
	return PLUGIN_HANDLED
}

sb_count()
{
	new n
	for (new i = 0; i < g_SbN; i++)
		if (!g_SbGone[i])
			n++
	return n
}

sb_list(id)
{
	if (!sb_count())
	{
		sb_say(id, "BBS_NONE")
		return
	}
	new menu = menu_create(fmt("\r[BaseBuilder]\y %L", id, "BBS_LIST"), "sb_list_h")
	// (the item is the base's place in the list and its name: the name alone could be two bases',
	// and the place alone another base's once the list changes under the menu)
	for (new i = 0; i < g_SbN; i++)
		if (!g_SbGone[i])
			menu_additem(menu, fmt("%s \d[\r%d\d]%s", g_SbName[i], g_SbBN[i], i == g_SbNext ? " \y*" : ""), fmt("%d,%s", i, g_SbName[i]))
	menu_setprop(menu, MPROP_EXITNAME, fmt("%L", id, "BBS_EXIT"))
	menu_setprop(menu, MPROP_NEXTNAME, fmt("%L", id, "BBS_MORE"))
	menu_setprop(menu, MPROP_BACKNAME, fmt("%L", id, "BBS_BACK"))
	menu_display(id, menu)
}

public sb_list_h(id, menu, item)
{
	new info[SB_NAME + 8], access, cb
	if (item >= 0)
		menu_item_getinfo(menu, item, access, info, charsmax(info), _, _, cb)
	menu_destroy(menu)
	if (item < 0 || !sb_can(id))
		return PLUGIN_HANDLED
	new comma = contain(info, ",")
	if (comma < 0)
		return PLUGIN_HANDLED
	info[comma] = 0
	new i = str_to_num(info)
	// (the very base listed, or none: the list changed under the menu)
	if (0 <= i < g_SbN && !g_SbGone[i] && equal(g_SbName[i], info[comma + 1]))
		sb_one(id, i)
	return PLUGIN_HANDLED
}

sb_one(id, i)
{
	g_MenuBase[id] = i
	copy(g_MenuName[id], SB_NAME - 1, g_SbName[i])
	new menu = menu_create(fmt("\r[BaseBuilder]\y %s", g_SbName[i]), "sb_one_h")
	menu_additem(menu, fmt("%L", id, "BBS_NEXT"), "n")
	if (!g_SbOurs[i])
	{
		menu_additem(menu, fmt("%L \d[\r%L\d]", id, "BBS_SHOW", id, g_SbPN[i] ? "BBS_SHOWN" : sb_way(i) ? "BBS_WALKIN" : "BBS_NOT_SHOWN"), "s")
		menu_additem(menu, fmt("%L", id, "BBS_RENAME"), "r")
		menu_additem(menu, fmt("%L", id, "BBS_DELETE"), "d")
	}
	else
		menu_addtext(menu, fmt("\d%L", id, g_SbPlay[i] ? "BBS_PLAY" : "BBS_OURS"), 0)
	menu_setprop(menu, MPROP_EXITNAME, fmt("%L", id, "BBS_EXIT"))
	menu_display(id, menu)
}

// The base this player's menu is about, if the list hasn't changed under it (-1)
sb_mine(id)
{
	new i = g_MenuBase[id]
	return i >= 0 && i < g_SbN && !g_SbGone[i] && equal(g_SbName[i], g_MenuName[id]) ? i : -1
}

public sb_one_h(id, menu, item)
{
	new what[4], access, cb
	if (item >= 0)
		menu_item_getinfo(menu, item, access, what, charsmax(what), _, _, cb)
	menu_destroy(menu)
	new i = sb_mine(id)
	if (item < 0 || !sb_can(id) || i < 0)
		return PLUGIN_HANDLED
	switch (what[0])
	{
		case 'n':
		{
			if (!sb_way(i))
			{
				sb_say(id, "BBS_SHOW_FIRST")
				return PLUGIN_HANDLED
			}
			g_SbNext = i
			sb_say(id, "BBS_NEXT_SET", g_SbName[i])
		}
		case 's': sb_show(id, i)
		case 'r':
		{
			sb_say(id, "BBS_TYPE_NAME")
			client_cmd(id, "messagemode ls_basename")
		}
		case 'd':
		{
			new m = menu_create(fmt("\r[BaseBuilder]\y %L", id, "BBS_SURE", g_SbName[i]), "sb_del_h")
			menu_additem(m, fmt("%L", id, "BBS_KEEP"))
			menu_additem(m, fmt("\r%L", id, "BBS_DELETE"))
			menu_setprop(m, MPROP_EXIT, MEXIT_NEVER)
			menu_display(id, m)
		}
	}
	return PLUGIN_HANDLED
}

public sb_del_h(id, menu, item)
{
	menu_destroy(menu)
	new i = sb_mine(id)
	if (item != 1 || !sb_can(id) || i < 0 || g_SbOurs[i])
		return PLUGIN_HANDLED
	if (g_SbFull)
	{
		sb_say(id, "BBS_CANT_WRITE")
		return PLUGIN_HANDLED
	}
	g_SbGone[i] = true
	if (g_SbNext == i)
		g_SbNext = -1
	if (sb_write())
		sb_say(id, "BBS_DELETED", g_MenuName[id])
	else
	{
		g_SbGone[i] = false
		sb_say(id, "BBS_CANT_WRITE")
	}
	return PLUGIN_HANDLED
}

public cmd_basename(id)
{
	new i = sb_mine(id)
	if (!sb_can(id) || i < 0 || g_SbOurs[i])
		return PLUGIN_HANDLED
	// (only once from the menu that asked)
	g_MenuBase[id] = -1
	if (g_SbFull)
	{
		sb_say(id, "BBS_CANT_WRITE")
		return PLUGIN_HANDLED
	}
	new name[SB_NAME]
	read_args(name, charsmax(name))
	remove_quotes(name)
	sb_clean(name)
	if (!name[0])
		return PLUGIN_HANDLED
	for (new j = 0; j < g_SbN; j++)
		if (j != i && equali(g_SbName[j], name))
		{
			sb_say(id, "BBS_NAME_TAKEN", name)
			return PLUGIN_HANDLED
		}
	copy(g_SbName[i], SB_NAME - 1, name)
	if (sb_write())
		sb_say(id, "BBS_RENAMED", name)
	else
	{
		copy(g_SbName[i], SB_NAME - 1, g_MenuName[id])
		sb_say(id, "BBS_CANT_WRITE")
	}
	return PLUGIN_HANDLED
}

// The blocks to save, into g_Sv...: the player's own, or everyone's round them (how many)
sb_collect(id, bool:near)
{
	new Float:at[3]
	pev(id, pev_origin, at)
	return sb_collect_at(id, at, near)
}

sb_collect_at(id, const Float:at[3], bool:near)
{
	new ent = -1, Float:c[3], Float:lo[3], Float:hi[3], Float:dist[SB_BLK]
	// (while a base is being saved what it's made of stays; the menu's count may be that)
	if (g_SfKind == SF_SAVE)
		return g_SvBN
	g_SvBN = 0
	g_SvMore = false
	while ((ent = engfunc(EngFunc_FindEntityByString, ent, "classname", "func_wall")) > 0)
	{
		new owner = pev(ent, pev_iuser1)
		if (!owner || pev(ent, pev_iuser3) || !is_block(ent))
			continue
		if (!near && owner != id && pev(ent, pev_iuser2) != id)
			continue
		new m = sb_model(ent), s = sb_shape(ent)
		if (!m || !s || !g_MOk[m])
			continue
		pev(ent, pev_origin, c)
		for (new i = 0; i < 3; i++)
		{
			lo[i] = c[i] + g_MLo[s][i]
			hi[i] = c[i] + g_MHi[s][i]
			c[i] = (lo[i] + hi[i]) * 0.5
		}
		if (c[2] < -8000.0 || c[2] > 8000.0)
			continue
		// (only touched, not moved)
		if (s == m && get_distance_f(c, g_MHome[m]) < 8.0)
			continue
		new Float:d = sb_box_dist(at, lo, hi)
		if (d > (near ? 512.0 : 1000.0) || lo[2] - at[2] > 400.0 || at[2] - hi[2] > 400.0)
			continue
		// the nearest SB_BLK of them
		new w = g_SvBN
		if (w >= SB_BLK)
		{
			g_SvMore = true
			w = 0
			for (new b = 1; b < SB_BLK; b++)
				if (dist[b] > dist[w])
					w = b
			if (dist[w] <= d)
				continue
		}
		else
			g_SvBN++
		dist[w] = d
		g_SvM[w] = m
		g_SvS[w] = s
		vec_copy(c, g_SvAt[w])
		for (new i = 0; i < 3; i++)
			g_SvSz[w][i] = hi[i] - lo[i]
	}
	return g_SvBN
}

// How far a spot is from a box, along the ground
Float:sb_box_dist(const Float:p[3], const Float:lo[3], const Float:hi[3])
{
	new Float:dx = floatmax(0.0, floatmax(lo[0] - p[0], p[0] - hi[0]))
	new Float:dy = floatmax(0.0, floatmax(lo[1] - p[1], p[1] - hi[1]))
	return floatsqroot(dx * dx + dy * dy)
}

sb_save(id, bool:near)
{
	if (g_SbFull)
	{
		sb_say(id, "BBS_CANT_WRITE")
		return
	}
	if (g_SfKind == SF_SAVE)
	{
		sb_say(id, "BBS_LATER")
		return
	}
	if (!is_user_alive(id) || get_user_team(id) != USER_HUMAN || !(bb_build() || bb_prep() || bb_game()))
	{
		sb_say(id, "BBS_BUILDER")
		return
	}
	if (g_SbN >= SB_SAVED)
	{
		sb_say(id, "BBS_FULL", SB_SAVED)
		return
	}
	if (sb_collect(id, near) < MIN_BLK)
	{
		sb_say(id, "BBS_FEW", MIN_BLK)
		return
	}
	new Float:at[3]
	pev(id, pev_origin, at)
	at[2] = feet_of(id)
	g_SfMark = g_DoorMark[id]
	g_SfMarkAt = g_DoorAt[id]
	sb_new_name(g_SvName)
	if (!sb_save_at(id, at))
		sb_say(id, "BBS_INSIDE")
	else
		sb_say(id, "BBS_SAVING")
}

// What's collected, saved as seen from that floor spot (false: nowhere near it)
bool:sb_save_at(id, const Float:feet[3])
{
	new Float:near = 99999.0
	g_SfBoxN = g_SvBN
	for (new b = 0; b < g_SvBN; b++)
	{
		for (new i = 0; i < 3; i++)
		{
			g_SfBLo[b][i] = g_SvAt[b][i] - g_SvSz[b][i] * 0.5
			g_SfBHi[b][i] = g_SvAt[b][i] + g_SvSz[b][i] * 0.5
		}
		near = floatmin(near, sb_box_dist(feet, g_SfBLo[b], g_SfBHi[b]))
	}
	if (near > 300.0)
		return false
	g_SfOpN = g_SfOp0 = 0
	g_SvWayN = 0
	g_SfWho = id
	g_SfKind = SF_SAVE
	if (sf_start(feet))
		return true
	g_SfKind = SF_IDLE
	return false
}

// The base has been felt out: kept, and written
sb_saved(bool:closed)
{
	new id = g_SfWho
	new bool:who = id && is_user_connected(id)
	if (g_SfOpN && g_SvWayN < 2 && dist2d(g_SfFrom, g_SfOp[0]) < 40.0)
	{
		if (who)
			sb_say(id, "BBS_INSIDE")
		log_amx("[botbuild] base not saved: the saver stood in its door")
		return
	}
	// (no way in found, or too twisted a one: kept all the same - the saver shows it)
	if (!g_SfOpN || g_SvWayN < 2)
		g_SvWayN = g_SfOpN = 0
	if (g_SbN >= SB_SAVED)
		return
	dbg("felt out: %s, %d opening(s), %d points, way of %d", closed ? "shut" : "open", g_SfOpN, g_SfN, g_SvWayN)
	new i = g_SbN
	// (the player's own come first in the list, ours after: added at the end all the same)
	copy(g_SbName[i], SB_NAME - 1, g_SvName)
	g_SbOurs[i] = g_SbGone[i] = g_SbPlay[i] = false
	vec_copy(g_SfFrom, g_SbIn[i])
	g_SbRoom[i] = closed
	if (closed)
	{
		for (new j = 0; j < 3; j++)
		{
			g_SbLo[i][j] = 99999.0
			g_SbHi[i][j] = -99999.0
		}
		for (new p = 0; p < g_SfN; p++)
			for (new j = 0; j < 3; j++)
			{
				g_SbLo[i][j] = floatmin(g_SbLo[i][j], g_SfP[p][j] - (j == 2 ? 24.0 : 17.0))
				g_SbHi[i][j] = floatmax(g_SbHi[i][j], g_SfP[p][j] + (j == 2 ? 60.0 : 17.0))
			}
	}
	else
		sb_no_room(i)
	g_SbWayN[i] = g_SvWayN
	g_SbPN[i] = 0
	for (new w = 0; w < g_SvWayN; w++)
	{
		vec_copy(g_SvWay[w], g_SbWay[i][w])
		g_SbDuck[i][w] = g_SvDuck[w]
	}
	g_SbOpN[i] = min(g_SfOpN, SB_OPEN)
	for (new o = 0; o < g_SbOpN[i]; o++)
	{
		vec_copy(g_SfOp[o], g_SbOp[i][o])
		g_SbAx[i][o] = g_SfAx[o]
		g_SbDir[i][o] = g_SfDir[o]
		g_SbHalf[i][o] = g_SfHalf[o]
		g_SbSeal[i][o] = g_SfSeal[o]
	}
	g_SbBN[i] = g_SvBN
	for (new b = 0; b < g_SvBN; b++)
	{
		g_SbM[i][b] = g_SvM[b]
		g_SbS[i][b] = g_SvS[b]
		vec_copy(g_SvAt[b], g_SbAt[i][b])
		vec_copy(g_SvSz[b], g_SbSz[i][b])
	}
	g_SbN++
	if (!sb_write())
	{
		g_SbN--
		if (who)
			sb_say(id, "BBS_CANT_WRITE")
		log_amx("[botbuild] base not saved: the file can't be written")
		return
	}
	log_amx("[botbuild] base ^"%s^" saved: %d blocks, %d way(s) in%s", g_SbName[i], g_SbBN[i], g_SbOpN[i], closed ? "" : ", open besides")
	if (!who)
		return
	g_DoorMark[id] = false
	if (!sb_way(i))
	{
		sb_say(id, "BBS_SAVED_SHOW", g_SbName[i], g_SbBN[i])
		sb_say(id, "BBS_SAVED_SHOW2")
		return
	}
	sb_say(id, "BBS_SAVED", g_SbName[i], g_SbBN[i], g_SbOpN[i])
	if (g_SvMore)
		sb_say(id, "BBS_MORE_BLOCKS", SB_BLK)
	if (!closed)
		sb_say(id, "BBS_LEAKY")
}

// ===========================================================================
// Feeling out a base: from a floor spot inside, steps of SF_STEP with a crouching player's box
// (a step up, or a jump), until there's nowhere left (shut) or it's clearly out (open). Open:
// the tightest place by one of its blocks along the way out is an opening; that one shut, again
// ===========================================================================

bool:sf_hull(const Float:a[3], const Float:b[3], &Float:f, hull = HULL_HEAD)
{
	engfunc(EngFunc_TraceHull, a, b, IGNORE_MONSTERS, hull, 0, 0)
	get_tr2(0, TR_flFraction, f)
	return !get_tr2(0, TR_StartSolid) && !get_tr2(0, TR_AllSolid)
}

bool:sf_start(const Float:feet[3])
{
	vec_copy(feet, g_SfFrom)
	g_SfPass = 0
	blocks_off()
	new bool:ok = sf_again()
	blocks_on()
	if (!ok)
		return false
	remove_task(SB_TASK)
	set_task(0.05, "task_feel", SB_TASK, _, _, "b")
	return true
}

bool:sf_again()
{
	new Float:a[3], Float:b[3], Float:f
	vec_copy(g_SfFrom, a)
	a[2] += 19.0
	vec_copy(a, b)
	b[2] -= 80.0
	if (!sf_hull(a, b, f))
		return false
	a[2] -= 80.0 * f
	g_SfN = g_SfAt = 0
	arrayset(g_SfHash, -1, SF_HASH)
	sf_add(0, 0, a, -1)
	return true
}

sf_key(ix, iy)
{
	return ((ix * 73 + iy * 1931) & 0x7fffffff) % SF_HASH
}

sf_add(ix, iy, const Float:p[3], from)
{
	new n = g_SfN++, h = sf_key(ix, iy)
	vec_copy(p, g_SfP[n])
	g_SfIx[n] = ix
	g_SfIy[n] = iy
	g_SfPar[n] = from
	g_SfNx[n] = g_SfHash[h]
	g_SfHash[h] = n
}

bool:sf_had(ix, iy, Float:z)
{
	for (new n = g_SfHash[sf_key(ix, iy)]; n >= 0; n = g_SfNx[n])
		if (g_SfIx[n] == ix && g_SfIy[n] == iy && floatabs(g_SfP[n][2] - z) < 24.0)
			return true
	return false
}

// A player's way from point p over to there (its height in to[2]; false: none)
bool:sf_step(const Float:p[3], Float:to[3])
{
	new Float:a[3], Float:b[3], Float:f, Float:top = -1.0
	for (new t = 0; t < 2; t++)
	{
		// (up a step, or a crouched jump, as far as there's room overhead)
		new Float:up = t == 0 ? 18.0 : 56.0
		vec_copy(p, a)
		vec_copy(p, b)
		b[2] += up
		if (!sf_hull(a, b, f))
			return false
		up *= f
		if (t == 1 && up < top + 4.0)
			return false
		top = up
		a[2] = p[2] + up
		b[0] = to[0]
		b[1] = to[1]
		b[2] = a[2]
		if (!sf_hull(a, b, f) || f < 1.0)
			continue
		// (and down again - no further than it's a jump back up)
		a = b
		b[2] = p[2] - 60.0
		if (!sf_hull(a, b, f) || f >= 1.0)
			return false
		to[2] = a[2] + (b[2] - a[2]) * f
		return true
	}
	return false
}

public task_feel()
{
	// (blocks nobody's moved don't shut anything: they're taken away when the prep starts)
	blocks_off()
	feel_tick()
	blocks_on()
}

feel_tick()
{
	if (g_SfKind == SF_IDLE)
	{
		remove_task(SB_TASK)
		return
	}
	new Float:q[3], Float:d[3]
	for (new t = 0; t < SF_TICK; t++)
	{
		if (g_SfAt >= g_SfN)
		{
			sf_result(true)
			return
		}
		new n = g_SfAt++
		for (new w = 0; w < 4; w++)
		{
			new ix = g_SfIx[n] + (w == 0 ? 1 : w == 1 ? -1 : 0), iy = g_SfIy[n] + (w == 2 ? 1 : w == 3 ? -1 : 0)
			q[0] = g_SfFrom[0] + ix * SF_STEP
			q[1] = g_SfFrom[1] + iy * SF_STEP
			q[2] = g_SfP[n][2]
			if (sf_had(ix, iy, q[2]))
				continue
			new bool:shut
			for (new o = 0; o < g_SfOpN && !shut; o++)
			{
				vec_copy(g_SfOp[o], d)
				shut = sf_seal_dist(o, q) < g_SfSeal[o] && floatabs(q[2] - d[2] - 18.0) < 72.0
			}
			if (shut || !sf_step(g_SfP[n], q) || sf_had(ix, iy, q[2]))
				continue
			sf_add(ix, iy, q, n)
			// (out: at the builders' spawn, well clear of every block of it, or further than any base is big)
			if (g_SfN >= SF_MAX - 4 || sf_clear(q) || (g_AN > 0 && dist2d(q, g_HSpawn) < 120.0 && floatabs(q[2] - g_HSpawn[2]) < 90.0))
			{
				g_SfEnd = g_SfN - 1
				sf_result(false)
				return
			}
		}
	}
}

// Well clear of the base: a way off from the start and from all its blocks (on open ground every look
// ran to its limit, and saving a base took half a minute)
bool:sf_clear(const Float:p[3])
{
	if (dist2d(p, g_SfFrom) < 400.0)
		return false
	for (new b = 0; b < g_SfBoxN; b++)
		if (sb_box_dist(p, g_SfBLo[b], g_SfBHi[b]) < 220.0)
			return false
	return true
}

// The way from inside to point g_SfEnd (as much of it as fits, from the inside)
sf_way()
{
	new depth, n
	for (n = g_SfEnd; n >= 0; n = g_SfPar[n])
		depth++
	g_SfPathN = min(depth, SF_PATH)
	for (n = g_SfEnd; n >= 0; n = g_SfPar[n])
	{
		depth--
		if (depth < SF_PATH)
			g_SfPath[depth] = n
	}
}

// The tightest place by a block on that way: its index on it (-1 none), as opening o
sf_tightest(o)
{
	new best = -1, Float:bestV = 99999.0, Float:p[3], Float:q[3], Float:f
	for (new i = 2; i < g_SfPathN; i++)
	{
		vec_copy(g_SfP[g_SfPath[i]], p)
		new Float:near = 99999.0
		for (new b = 0; b < g_SfBoxN; b++)
			if (g_SfBLo[b][2] < p[2] + 72.0 && g_SfBHi[b][2] > p[2] - 24.0)
				near = floatmin(near, sb_box_dist(p, g_SfBLo[b], g_SfBHi[b]))
		if (near > 64.0)
			continue
		new s = g_SfPath[max(i - 3, 0)], e = g_SfPath[min(i + 3, g_SfPathN - 1)]
		// (going along x: the wall runs along y)
		new go = floatabs(g_SfP[e][0] - g_SfP[s][0]) >= floatabs(g_SfP[e][1] - g_SfP[s][1]) ? 0 : 1
		new side = 1 - go, Float:w[2]
		for (new l = 0; l < 2; l++)
		{
			vec_copy(p, q)
			q[side] += l ? 96.0 : -96.0
			engfunc(EngFunc_TraceLine, p, q, IGNORE_MONSTERS, 0, 0)
			get_tr2(0, TR_flFraction, f)
			w[l] = 96.0 * f
		}
		new Float:v = w[0] + w[1] + near * 0.25
		// (a place to crouch through is a door if anything is)
		vec_copy(p, q)
		q[2] += 18.0
		if (!sf_hull(q, q, f, HULL_HUMAN))
			v -= 30.0
		if (g_SfMark && g_SfKind == SF_SAVE && o == 0)
		{
			new Float:md = get_distance_f(p, g_SfMarkAt)
			if (md < 96.0)
				v = -1000.0 + md
		}
		if (v < bestV)
		{
			bestV = v
			best = i
			g_SfAx[o] = go == 0 ? 1 : 0
			g_SfDir[o] = g_SfP[s][go] >= g_SfP[e][go] ? 1 : -1
			g_SfHalf[o] = floatclamp((w[0] + w[1]) * 0.5, 16.0, 96.0)
			g_SfSeal[o] = g_SfHalf[o] + 20.0
			g_SfLen[o] = 0.0
			vec_copy(p, g_SfOp[o])
			g_SfOp[o][side] += (w[1] - w[0]) * 0.5
			g_SfOp[o][2] -= 18.0
		}
	}
	return best
}

// How far a point is from opening o's seal: from its middle, or the stretch along its wall either side
Float:sf_seal_dist(o, const Float:q[3])
{
	new al = g_SfAx[o] ? 1 : 0
	new Float:da = floatmax(0.0, floatabs(q[al] - g_SfOp[o][al]) - g_SfLen[o]), Float:dl = q[1 - al] - g_SfOp[o][1 - al]
	return floatsqroot(da * da + dl * dl)
}

sf_result(bool:shut)
{
	if (shut)
	{
		sf_done(true)
		return
	}
	new o = g_SfOpN
	sf_way()
	new at = o < sizeof g_SfOp ? sf_tightest(o) : -1
	if (at < 0 || ++g_SfPass > 10)
	{
		sf_done(false)
		return
	}
	// (right by one that's shut already: that one was wider than it looked. Or, helping, further along the
	// same wall's line with no more than a little between them: one wide gap found at both its ends - it
	// was listed twice)
	new bool:same
	for (new i = 0; i < o && !same; i++)
	{
		if (get_distance_f(g_SfOp[i], g_SfOp[o]) < 100.0)
		{
			same = true
			g_SfSeal[i] += 24.0
			if (g_SfSeal[i] > 180.0 || g_SfSeal[i] > dist2d(g_SfFrom, g_SfOp[i]) + 16.0)
			{
				sf_done(false)
				return
			}
			continue
		}
		// (only for help: a saved base keeps its openings as they're written down, no wider than 96 each way)
		new al = g_SfAx[i] ? 1 : 0
		if (g_SfKind != SF_HELP || g_SfAx[i] != g_SfAx[o] || floatabs(g_SfOp[i][1 - al] - g_SfOp[o][1 - al]) > 40.0 || floatabs(g_SfOp[i][2] - g_SfOp[o][2]) > 60.0
			|| floatabs(g_SfOp[i][al] - g_SfOp[o][al]) > g_SfHalf[i] + g_SfLen[i] + g_SfHalf[o] + 40.0)
			continue
		same = true
		new Float:lo = floatmin(g_SfOp[i][al] - g_SfLen[i] - g_SfHalf[i], g_SfOp[o][al] - g_SfHalf[o])
		new Float:hi = floatmax(g_SfOp[i][al] + g_SfLen[i] + g_SfHalf[i], g_SfOp[o][al] + g_SfHalf[o])
		new Float:half = (hi - lo) * 0.5
		g_SfOp[i][al] = (lo + hi) * 0.5
		g_SfLen[i] = floatmax(0.0, half + 20.0 - g_SfSeal[i])
		g_SfHalf[i] = half
		// (the seal over where it started: it's all one open place, not a base)
		if (sf_seal_dist(i, g_SfFrom) < g_SfSeal[i] - 8.0)
		{
			sf_done(false)
			return
		}
	}
	if (!same)
	{
		if (g_SfKind == SF_SAVE && o >= SB_OPEN)
		{
			sf_done(false)
			return
		}
		// (a wide one close by: no more of it shut off than leaves room round the start)
		new Float:off = dist2d(g_SfFrom, g_SfOp[o])
		g_SfSeal[o] = floatmin(g_SfSeal[o], floatmax(off - 24.0, 24.0))
		if (off < 40.0 && floatabs(g_SfFrom[2] - g_SfOp[o][2]) < 72.0)
		{
			// (standing in it)
			if (g_SfKind == SF_SAVE && o == 0)
				g_SfOpN = 1
			if (g_SfKind == SF_HELP && g_SfWho && is_user_connected(g_SfWho))
				sb_say(g_SfWho, "BBS_HELP_INSIDE")
			if (g_SfKind == SF_HELP)
				g_SfKind = SF_IDLE
			sf_done(false)
			return
		}
		if (g_SfKind == SF_SAVE && o == 0)
			sb_way_in(at)
		g_SfOpN++
		if (g_SfKind == SF_CHECK)
			sb_leak(o)
	}
	if (!sf_again())
		sf_done(false)
}

sf_done(bool:closed)
{
	new kind = g_SfKind, s = g_SfSlot
	g_SfKind = SF_IDLE
	remove_task(SB_TASK)
	switch (kind)
	{
		case SF_SAVE: sb_saved(closed)
		case SF_HELP: help_found(closed)
		case SF_CHECK: dbg("saved base, slot %d: felt out, %d opening(s) more, %s", s, g_SfOpN - g_SfOp0, closed ? "shut" : "still open")
		case SF_FINAL:
		{
			if (s < g_ActN && sb_of(g_Act[s]) < 0)
			{
				new at[96], n
				for (new o = g_SfOp0; o < g_SfOpN; o++)
					n += formatex(at[n], charsmax(at) - n, " (%.0f %.0f)", g_SfOp[o][0], g_SfOp[o][1])
				log_amx("[botbuild] base %d: %d opening(s) left besides its door%s%s", g_Act[s], g_SfOpN - g_SfOp0, at, closed ? "" : ", and not shut with those")
			}
			else if (s < g_ActN)
				log_amx("[botbuild] saved base ^"%s^": %d opening(s) left besides its own%s", g_SbName[sb_of(g_Act[s])], g_SfOpN - g_SfOp0,
					closed ? "" : ", and not shut with those")
			sb_next_final()
		}
	}
}

// The way in, from the way out found (at: the door's place on it): from a bit outside to where
// the saver stood, the corners only
sb_way_in(at)
{
	new i = min(at + 8, g_SfPathN - 1), Float:a[3], Float:b[3], Float:f
	g_SvWayN = 0
	while (i >= 0 && g_SvWayN < SB_WAY)
	{
		new w = g_SvWayN++
		vec_copy(g_SfP[g_SfPath[i]], g_SvWay[w])
		g_SvWay[w][2] -= 18.0
		g_SvDuck[w] = false
		if (i == 0)
			break
		// the furthest on that's straight from here
		new j = i - 1
		vec_copy(g_SfP[g_SfPath[i]], a)
		a[2] += 2.0
		for (new t = i - 2; t >= 0; t--)
		{
			vec_copy(g_SfP[g_SfPath[t]], b)
			b[2] += 2.0
			if (floatabs(b[2] - a[2]) > 18.0 || !sf_hull(a, b, f) || f < 1.0)
				break
			j = t
		}
		for (new t = i; t >= j && !g_SvDuck[w]; t--)
		{
			vec_copy(g_SfP[g_SfPath[t]], b)
			b[2] += 18.5
			g_SvDuck[w] = !sf_hull(b, b, f, HULL_HUMAN)
		}
		i = j
	}
	// (more corners than fit: no good)
	if (g_SvWayN >= SB_WAY && i > 0)
		g_SvWayN = 0
}

// ===========================================================================
// The bots: which base, and what's left of it
// ===========================================================================

sb_newround()
{
	if (g_SfKind != SF_IDLE)
	{
		if (g_SfKind == SF_SAVE && is_user_connected(g_SfWho))
			sb_say(g_SfWho, "BBS_ROUND_OVER")
		g_SfKind = SF_IDLE
		remove_task(SB_TASK)
	}
	for (new id = 1; id <= 32; id++)
	{
		g_SbItem[id] = -1
		g_DoorMark[id] = g_Kept[id] = false
	}
	g_RecWho = 0
	arrayset(g_SbBase, -1, MAX_ACT)
	for (new i = g_SbN - 1; i >= 0; i--)
		if (g_SbGone[i])
			sb_remove(i)
}

// Whether there's a way in they know
bool:sb_way(i)
{
	return g_SbOpN[i] > 0 && (g_SbPN[i] >= 4 || g_SbWayN[i] >= 2)
}

// Whether the bots can build base i here
bool:sb_usable(i)
{
	if (g_AN <= 0 || g_SbGone[i] || !sb_way(i))
		return false
	new Float:p[3]
	if (g_SbPN[i])
		vec_copy(g_SbP[i][0], p)
	else
		vec_copy(g_SbWay[i][0], p)
	p[2] += 8.0
	new a = botnav_area_at(p)
	return a >= 0 && a < g_AN && g_DH[a] >= 0.0 && !g_ZSide[a]
}

bool:sb_any()
{
	if (!get_pcvar_num(g_pSaved))
		return false
	for (new i = 0; i < g_SbN; i++)
		if (sb_usable(i))
			return true
	return false
}

// The saved bases for this round, in place of what start_build picked (order: its picks, n of
// them). nb: the builders, want: the bases they build (bases_wanted)
sb_take(nb, const order[], n, want)
{
	arrayset(g_SbBase, -1, MAX_ACT)
	if (!sb_any())
		return
	new bool:split = want > 1
	new each = max(1, (nb + want - 1) / want)
	new first = g_SbNext >= 0 && g_SbNext < g_SbN && sb_usable(g_SbNext) ? g_SbNext : sb_draw(each, g_SbLast, -1)
	if (first < 0)
		first = sb_draw(each, -1, -1)
	if (first < 0)
		return
	g_SbNext = -1
	g_SbLast = first
	g_SbBase[0] = first
	g_ActN = 1
	arrayset(g_Act, -1, MAX_ACT)
	g_Act[0] = SBK
	if (split)
	{
		new second = sb_draw(each, -1, first)
		if (second >= 0)
		{
			g_SbBase[1] = second
			g_Act[1] = SBK + 1
			g_ActN = 2
		}
		// (the rest the bots' own places, away from the saved ones and from each other)
		for (new i = 0; i < n && g_ActN < want; i++)
		{
			new k = order[i], bool:ok = get_distance_f(g_Center[k], g_SbIn[first]) > 500.0 && (second < 0 || get_distance_f(g_Center[k], g_SbIn[second]) > 500.0)
			for (new s = 0; s < g_ActN && ok; s++)
				if (!sb_is(g_Act[s]) && get_distance_f(g_Center[k], g_Center[g_Act[s]]) <= 350.0)
					ok = false
			if (ok)
				g_Act[g_ActN++] = k
		}
	}
	for (new s = 0; s < g_ActN; s++)
		if (sb_is(g_Act[s]))
			log_amx("[botbuild] building the saved base ^"%s^" (%d blocks), %d builders", g_SbName[g_SbBase[s]], g_SbBN[g_SbBase[s]], nb)
}

// One of the saved bases: the nearer its size to what this many build, the likelier (-1 none)
sb_draw(builders, not, awayFrom)
{
	new Float:w[SB_MAX], Float:all
	for (new i = 0; i < g_SbN; i++)
	{
		w[i] = 0.0
		if (i == not || !sb_usable(i) || (awayFrom >= 0 && (i == awayFrom || get_distance_f(g_SbIn[i], g_SbIn[awayFrom]) < 400.0)))
			continue
		new Float:want = builders * 5.0
		w[i] = 1.0 / (0.3 + floatabs(g_SbBN[i] - want) / want)
		all += w[i]
	}
	if (all <= 0.0)
		return -1
	new Float:r = random_float(0.0, all), last = -1
	for (new i = 0; i < g_SbN; i++)
	{
		if (w[i] <= 0.0)
			continue
		last = i
		r -= w[i]
		if (r <= 0.0)
			break
	}
	return last
}

// start_slot's part for a saved base: its openings as gm_botbuild keeps them (the door a gap all
// along; the others can't be shut, they're held)
bool:sb_slot()
{
	new k = g_Act[g_S], i = sb_of(k)
	if (i < 0)
		return false
	vec_copy(g_SbIn[i], g_Center[k])
	g_Plot[k] = false
	g_CandSpot[k] = 0
	g_RegN[k] = 0
	new Float:c[3]
	for (new a = 0; a < g_AN && g_RegN[k] < MAX_REG; a++)
	{
		c[0] = (g_X0[a] + g_X1[a]) * 0.5
		c[1] = (g_Y0[a] + g_Y1[a]) * 0.5
		c[2] = g_Z[a] + 36.0
		if (sb_inside(k, c))
			g_Reg[k][g_RegN[k]++] = a
	}
	g_OpN[k] = g_OpN0[k] = 0
	for (new o = 0; o < g_SbOpN[i]; o++)
	{
		sb_opening(k, g_SbOp[i][o], g_SbAx[i][o], g_SbDir[i][o], o == 0 ? floatmax(g_SbHalf[i][o], DOOR_W * 0.5) : g_SbHalf[i][o], o == 0)
		if (o > 0)
			continue
		for (new l = 0; l < g_Cells[g_S][0]; l++)
			g_H[g_S][0][l] = -1.0
	}
	g_DoorOp[g_S] = 0
	g_DoorBots[g_S] = 0
	g_BreachUntil[g_S] = 0.0
	g_FrostAt[g_S] = 0.0
	arrayset(g_InnerOf[g_S], -1, MAX_OPEN)
	g_SbDoneAt[g_S] = 0.0
	g_SbDone[g_S] = g_SbTrap[g_S] = g_SbWaits[g_S] = 0
	g_SbChecked[g_S] = g_SbFinal[g_S] = false
	return true
}

// One more opening of the base in candidate slot k (round slot g_S); its number
sb_opening(k, const Float:at[3], axis, dir, Float:half, bool:wall)
{
	new o = g_OpN[k]++
	// (a round's leak isn't one of the place's own openings)
	if (sb_is(k))
		g_OpN0[k] = g_OpN[k]
	new al = axis == 0 ? 0 : 1
	g_OpAxis[k][o] = axis
	g_OpIn[k][o] = dir
	g_OpLine[k][o] = at[1 - al]
	g_OpA0[k][o] = at[al] - half
	g_OpA1[k][o] = at[al] + half
	g_OpZ[k][o] = at[2]
	g_OpTop[k][o] = WALL_TOP
	g_OpWall[k][o] = wall
	g_OpInner[k][o] = false
	g_OpOutD[k][o] = 0.0
	g_Workers[g_S][o] = 0
	g_Sealed[g_S][o] = false
	g_Cells[g_S][o] = wall ? min(CELLS, floatround(half * 2.0 / CELL, floatround_ceil)) : 0
	for (new c = 0; c < g_Cells[g_S][o]; c++)
		g_H[g_S][o][c] = 0.0
	return o
}

bool:sb_inside(k, const Float:p[3])
{
	new i = sb_of(k)
	return i >= 0 && sb_in(i, p)
}

bool:sb_in(i, const Float:p[3])
{
	if (i >= SB_MAX)
		return i - SB_MAX < g_ActN && base_in(g_Act[i - SB_MAX], p)
	for (new j = 0; j < 3; j++)
		if (p[j] < g_SbLo[i][j] || p[j] > g_SbHi[i][j])
			return false
	return true
}

// Whether a saved base being built this round has this block in it (collect_blocks: the odd sizes
// the bots' own walls don't use)
bool:sb_wants(ent)
{
	new m = sb_model(ent)
	for (new s = 0; s < g_ActN && m; s++)
	{
		new i = sb_of(g_Act[s])
		for (new b = 0; i >= 0 && b < g_SbBN[i]; b++)
			if (g_SbM[i][b] == m)
				return true
	}
	return false
}

// The round's blocks known (collect_blocks): which of them each saved block is, and the order
sb_blocks()
{
	static bool:used[MAX_BLK]
	arrayset(used, false, MAX_BLK)
	for (new id = 1; id <= 32; id++)
		g_SbItem[id] = -1
	for (new s = 0; s < g_ActN; s++)
	{
		new i = sb_of(g_Act[s])
		if (i < 0)
			continue
		new Float:rank[SB_BLK], left
		for (new t = 0; t < g_SbBN[i]; t++)
		{
			g_SbState[s][t] = I_TODO
			g_SbTries[s][t] = 0
			g_SbB[s][t] = -1
			g_SbCopy[s][t] = false
			for (new b = 0; b < g_BN && g_SbB[s][t] < 0; b++)
				if (!used[b] && pev_valid(g_BEnt[b]) && sb_model(g_BEnt[b]) == g_SbM[i][t])
				{
					used[b] = true
					g_SbB[s][t] = b
				}
			// (its model used already: the saver copied that block. A model that isn't there at all
			// is one a person took, or no bot can get to: sb_like finds another)
			if (g_SbB[s][t] < 0)
				for (new u = 0; u < t; u++)
					if (g_SbM[i][u] == g_SbM[i][t])
						g_SbCopy[s][t] = true
			if (sb_in_way(i, t))
			{
				g_SbState[s][t] = I_SKIP
				left++
			}
			// low ones first, then the middle of the wall, the ones by the door, the high ones;
			// the bigger first
			new Float:lo[3], Float:hi[3], Float:door[3]
			sb_box(i, t, lo, hi)
			vec_copy(g_SbOp[i][0], door)
			new Float:up = lo[2] - g_SbIn[i][2]
			new Float:r = up > 90.0 ? 30000.0 : sb_box_dist(door, lo, hi) < 72.0 ? 20000.0 : up > 32.0 ? 10000.0 : 0.0
			rank[t] = r - floatmax(g_SbSz[i][t][0], g_SbSz[i][t][1]) * g_SbSz[i][t][2] * 0.1
			g_SbOrd[s][t] = t
		}
		for (new x = 1; x < g_SbBN[i]; x++)
			for (new y = x; y > 0 && rank[g_SbOrd[s][y]] < rank[g_SbOrd[s][y - 1]]; y--)
			{
				new q = g_SbOrd[s][y]
				g_SbOrd[s][y] = g_SbOrd[s][y - 1]
				g_SbOrd[s][y - 1] = q
			}
		if (left)
			log_amx("[botbuild] saved base ^"%s^": %d block(s) left out, they'd shut its way in", g_SbName[i], left)
	}
}

sb_box(i, t, Float:lo[3], Float:hi[3])
{
	for (new j = 0; j < 3; j++)
	{
		lo[j] = g_SbAt[i][t][j] - g_SbSz[i][t][j] * 0.5
		hi[j] = g_SbAt[i][t][j] + g_SbSz[i][t][j] * 0.5
	}
}

// Whether a saved block stands in the base's way in (a file changed by hand)
bool:sb_in_way(i, t)
{
	new Float:lo[3], Float:hi[3]
	sb_box(i, t, lo, hi)
	for (new w = 0; w < g_SbWayN[i]; w++)
		if (g_SbWay[i][w][0] > lo[0] - 12.0 && g_SbWay[i][w][0] < hi[0] + 12.0 && g_SbWay[i][w][1] > lo[1] - 12.0 && g_SbWay[i][w][1] < hi[1] + 12.0
			&& g_SbWay[i][w][2] + 4.0 < hi[2] - 4.0 && g_SbWay[i][w][2] + 32.0 > lo[2] + 4.0)
			return true
	return false
}

// Saved block t of slot s is where it goes
bool:sb_placed(s, t)
{
	new b = g_SbB[s][t], i = sb_idx(s)
	if (b < 0 || !pev_valid(g_BEnt[b]) || pev(g_BEnt[b], pev_iuser3) || g_BState[b] != B_PLACED)
		return false
	new Float:c[3]
	block_center(b, c)
	return get_distance_f(c, g_SbAt[i][t]) < 4.0
}

// Who has it in hand (0 nobody)
sb_who(s, t)
{
	for (new p = 1; p <= MaxClients; p++)
		if (g_SbItem[p] == t && g_BotBase[p] == s && g_TOp[p] < 0 && g_TBlk[p] >= 0 && g_Task[p] >= T_FETCH && g_Task[p] <= T_PLACE)
			return p
	return 0
}

// How many of slot s's blocks are still to be put in
sb_left(s)
{
	new i = sb_of(g_Act[s]), n
	for (new t = 0; i >= 0 && t < g_SbBN[i]; t++)
		if (g_SbState[s][t] == I_TODO && !sb_placed(s, t))
			n++
	return n
}

// ===========================================================================
// The bots: building it
// ===========================================================================

// pick_job's part: a block of the saved base for this builder (false: gm_botbuild's own walls -
// the leaks the check found)
bool:sb_pick(id, Float:now)
{
	new s = g_S, i = sb_of(g_Act[s])
	g_SbItem[id] = -1
	if (i < 0)
		return hd_pick(id, now)
	if ((g_Style[id] == S_LAZY && g_Quota[id] <= 0) || g_Placed[id] >= max_blocks(id) || now > g_BuildEnd - 8.0)
	{
		loiter(id)
		return true
	}
	new Float:me[3], Float:c[3], Float:at[3], bots[32], nb, all = human_bots(bots)
	for (new x = 0; x < all; x++)
		if (g_BotBase[bots[x]] == s)
			nb++
	pev(id, pev_origin, me)
	// the quickest of the next few on the list (as many as there are builders, and a couple)
	new best = -1, Float:bestV = 99999.0, seen
	for (new x = 0; x < g_SbBN[i] && seen < nb + 2; x++)
	{
		new t = g_SbOrd[s][x]
		if (g_SbState[s][t] != I_TODO || sb_placed(s, t))
			continue
		if (sb_who(s, t))
			continue
		if (g_SbTries[s][t] >= 3 || sb_persons(i, t))
		{
			g_SbState[s][t] = I_SKIP
			continue
		}
		new b = sb_block(s, t, id)
		if (b < 0)
			continue
		if (!ensure_spot(b))
			continue
		seen++
		block_center(b, c)
		vec_copy(g_SbAt[i][t], at)
		new Float:v = dist2d(me, g_BFetch[b]) + dist2d(c, at)
		if (v / 230.0 + 5.0 > g_BuildEnd - now)
			continue
		if (v < bestV)
		{
			bestV = v
			best = t
		}
	}
	if (best < 0)
	{
		// (all in, or in hand: the leaks next; one waits for what comes of the others')
		for (new o = 0; o < g_OpN[g_Act[s]]; o++)
			if (op_need(o))
				return false
		loiter(id)
		g_NextJob[id] = now + random_float(2.0, 4.0)
		return true
	}
	new b = sb_block(s, best, id)
	if (g_SbCopy[s][best] && g_SbB[s][best] < 0)
		b = sb_clone(b)
	if (b < 0)
	{
		g_SbTries[s][best]++
		g_NextJob[id] = now + 1.0
		return true
	}
	g_SbB[s][best] = b
	g_SbTries[s][best]++
	g_SbItem[id] = best
	g_SbReapp[id] = 0
	g_BState[b] = B_TAKEN
	g_BBy[b] = id
	g_TBlk[id] = b
	g_TOp[id] = -1
	g_Task[id] = T_FETCH
	g_TAt[id] = now
	fetch_seen(b, me)
	g_TUntil[id] = now + floatmax(18.0, dist2d(me, g_BFetch[b]) / 150.0 + 6.0)
	g_Retry[id] = 0
	g_TLeg[id] = 0
	g_Stat[ST_TRIP]++
	go_to(id, g_BFetch[b])
	dbg("%d: fetch block %d, saved block %d", id, g_BEnt[b], best)
	return true
}

bool:sb_free(b, id)
{
	if (b < 0 || g_BState[b] != B_FREE || !pev_valid(g_BEnt[b]) || pev(g_BEnt[b], pev_iuser3))
		return false
	new owner = pev(g_BEnt[b], pev_iuser1)
	return !owner || owner == id
}

// The block to fetch for saved block t: its own, the one to copy (wherever it stands), or one
// just like it that nothing else needs (-1 none)
sb_block(s, t, id)
{
	new i = sb_of(g_Act[s]), b = g_SbB[s][t]
	if (b >= 0 && sb_free(b, id))
		return b
	if (g_SbCopy[s][t] && b < 0 && !g_SbNoClone)
	{
		for (new u = 0; u < g_BN; u++)
			if (pev_valid(g_BEnt[u]) && !pev(g_BEnt[u], pev_iuser3) && sb_model(g_BEnt[u]) == g_SbM[i][t] && g_BState[u] != B_TAKEN && fetch_spot(u))
				return u
	}
	for (new u = 0; u < g_BN; u++)
	{
		if (!sb_free(u, id) || sb_spoken(u))
			continue
		new sh = sb_shape(g_BEnt[u])
		if (!sh)
			continue
		new bool:like = true
		for (new j = 0; j < 3; j++)
			if (floatabs(g_MHi[sh][j] - g_MLo[sh][j] - g_SbSz[i][t][j]) > 1.0)
				like = false
		if (like)
		{
			// (fetched as it is, no copy made of it)
			g_SbCopy[s][t] = false
			return u
		}
	}
	return -1
}

// Block b is one a saved base needs itself
bool:sb_spoken(b)
{
	for (new s = 0; s < g_ActN; s++)
	{
		new i = sb_of(g_Act[s])
		for (new t = 0; i >= 0 && t < g_SbBN[i]; t++)
			if (g_SbB[s][t] == b && g_SbState[s][t] == I_TODO)
				return true
	}
	return false
}

// A copy of a block, as a player's F makes one: where the block stands, nobody's yet (Base
// Builder takes it away at the prep if nobody moves it). Its number in gm_botbuild's list
sb_clone(b)
{
	if (b < 0 || g_BN >= MAX_BLK || g_SbNoClone)
		return -1
	new ent = bb_bot_clone(g_BEnt[b])
	if (ent <= MaxClients || !pev_valid(ent))
		return -1
	set_pev(ent, pev_iuser1, 0)
	set_pev(ent, pev_iuser2, 0)
	set_pev(ent, pev_iuser3, 0)
	set_pev(ent, pev_movetype, MOVETYPE_PUSH)
	set_pev(ent, pev_solid, SOLID_BSP)
	new n = g_BN++
	g_BEnt[n] = ent
	g_BState[n] = B_FREE
	g_BBy[n] = 0
	vec_copy(g_BSize[b], g_BSize[n])
	vec_copy(g_BOff[b], g_BOff[n])
	vec_copy(g_BFetch[b], g_BFetch[n])
	g_BSpot[n] = g_BSpot[b]
	g_BHidUntil[n] = 0.0
	pev(ent, pev_origin, g_BHome[n])
	g_BTurns[n] = g_BTurns[b]
	for (new r = 0; r < 4; r++)
		vec_copy(g_BTurn[b][r], g_BTurn[n][r])
	for (new s = 0; s < MAX_ACT; s++)
		g_BFar[s][n] = g_BFar[s][b]
	return n
}

// A person built there: theirs, the saved block is left out
bool:sb_persons(i, t)
{
	new ent = -1, Float:lo[3], Float:hi[3], Float:a[3], Float:b[3]
	sb_box(i, t, lo, hi)
	while ((ent = engfunc(EngFunc_FindEntityByString, ent, "classname", "func_wall")) > 0)
	{
		new p = pev(ent, pev_iuser1)
		if (p < 1 || p > MaxClients || !is_user_connected(p) || is_user_bot(p))
			continue
		pev(ent, pev_absmin, a)
		pev(ent, pev_absmax, b)
		if (a[0] < hi[0] - 8.0 && b[0] > lo[0] + 8.0 && a[1] < hi[1] - 8.0 && b[1] > lo[1] + 8.0 && a[2] < hi[2] - 8.0 && b[2] > lo[2] + 8.0)
			return true
	}
	return false
}

bool:sb_job(id)
{
	return g_TOp[id] < 0 && g_SbItem[id] >= 0 && g_BotBase[id] < g_ActN && g_SbItem[id] < g_SbBN[sb_idx(g_BotBase[id])]
}

// plan_carry's part: somewhere to put it in from - in sight of its place, near enough
bool:sb_carry(id)
{
	if (!sb_job(id))
		return false
	new i = sb_idx(g_BotBase[id]), t = g_SbItem[id]
	new Float:to[3], Float:me[3], Float:p[3], Float:eye[3], Float:bestV = 99999.0
	vec_copy(g_SbAt[i][t], to)
	pev(id, pev_origin, me)
	new Float:half = floatmax(g_SbSz[i][t][0], g_SbSz[i][t][1]) * 0.5
	for (new x = 0; x < 24; x++)
	{
		new Float:ang = (x % 12) * 0.5236, Float:r = half + (x < 12 ? 100.0 : 200.0)
		p[0] = to[0] + floatcos(ang) * r
		p[1] = to[1] + floatsin(ang) * r
		p[2] = g_SbIn[i][2]
		new a = spot_area(p)
		if (a < 0 || g_DH[a] < 0.0 || g_ZSide[a])
			continue
		p[2] = g_Z[a] + 8.0
		vec_copy(p, eye)
		eye[2] += 46.0
		if (!sb_reaches(eye, to))
			continue
		// (standing room there for a body with a block - off the base's own walls - and not the spot it just couldn't
		// get to: aztec's sill carriers stuck against their walls by the door and dropped the block)
		// (a door's blocks only - a tower's or a saved base's went in quick as they were, and checked so their build
		// time doubled)
		if (i >= SB_MAX)
		{
			new Float:q[3], Float:f
			vec_copy(p, q)
			q[2] += 30.0
			if (!sf_hull(q, q, f, HULL_HUMAN))
				continue
			if (g_SbAvoidAt[id] > get_gametime() - 30.0 && dist2d(p, g_SbAvoid[id]) < 64.0)
				continue
		}
		new Float:v = dist2d(me, p)
		if (v < bestV)
		{
			bestV = v
			vec_copy(p, g_TWork[id])
		}
	}
	if (bestV > 99990.0)
	{
		if (in_base(id))
			vec_copy(g_SbIn[i], g_TWork[id])
		else if (g_SbPN[i])
			vec_copy(g_SbP[i][0], g_TWork[id])
		else
			vec_copy(g_SbWay[i][0], g_TWork[id])
	}
	g_TLeg[id] = 2
	go_to(id, g_TWork[id])
	return true
}

// (a block's middle can be in the map's wall: near it is near enough)
bool:sb_reaches(const Float:eye[3], const Float:to[3])
{
	new Float:end[3]
	engfunc(EngFunc_TraceLine, eye, to, IGNORE_MONSTERS, 0, 0)
	get_tr2(0, TR_vecEndPos, end)
	return get_distance_f(end, to) < 48.0
}

// sees_place's part: 1 it can put it in from here, 0 not yet, -1 not a saved block
sb_sees(id, const Float:me[3])
{
	if (!sb_job(id))
		return -1
	new i = sb_idx(g_BotBase[id]), t = g_SbItem[id]
	new Float:to[3], Float:eye[3], Float:lo[3], Float:hi[3]
	vec_copy(g_SbAt[i][t], to)
	sb_box(i, t, lo, hi)
	// (not while it stands in the way itself)
	if (get_distance_f(me, to) > 600.0 || sb_box_dist(me, lo, hi) < 40.0)
		return 0
	vec_copy(me, eye)
	eye[2] += 17.0
	return sb_reaches(eye, to) ? 1 : 0
}

// start_place's part: turned the way it was saved, and off to its place
bool:sb_start_place(id)
{
	if (!sb_job(id))
		return false
	new s = g_BotBase[id], i = sb_idx(s), t = g_SbItem[id], b = g_TBlk[id], ent = g_BEnt[b]
	botnav_stop(id)
	dbg("%d: puts block %d in its place", id, ent)
	if (sb_persons(i, t))
	{
		g_SbState[s][t] = I_SKIP
		g_Stat[ST_FULL]++
		drop_stray(id)
		give_up(id, false)
		return true
	}
	new sh = g_SbS[i][t], Float:c[3]
	block_center(b, c)
	// (one just like it, from elsewhere, is its size already)
	if (sb_model(ent) == g_SbM[i][t] && sb_shape(ent) != sh)
	{
		set_pev(ent, pev_mins, g_MLo[sh])
		set_pev(ent, pev_maxs, g_MHi[sh])
		set_pev(ent, pev_modelindex, g_MIdx[sh])
		set_pev(ent, pev_team, g_MTeam[sh])
		set_pev(ent, pev_vuser1, g_MVec[sh])
		for (new j = 0; j < 3; j++)
		{
			g_BSize[b][j] = g_MHi[sh][j] - g_MLo[sh][j]
			g_BOff[b][j] = (g_MLo[sh][j] + g_MHi[sh][j]) * 0.5
		}
		vec_copy(g_BSize[b], g_BTurn[b][0])
		g_BTurns[b] = 1
		set_block_center(b, c)
	}
	vec_copy(c, g_PFrom[id])
	vec_copy(g_SbAt[i][t], g_PTo[id])
	g_Task[id] = T_PLACE
	g_TAt[id] = get_gametime()
	return true
}

// place_tick's part: putting it in now would shut somebody in
bool:sb_traps(id)
{
	if (!sb_job(id))
		return false
	new b = g_TBlk[id], ent = g_BEnt[b], bool:trap, Float:p[3], Float:old[3], Float:lo[3], Float:hi[3]
	new list[32], n
	for (new j = 0; j < 3; j++)
	{
		lo[j] = g_PTo[id][j] - g_BSize[b][j] * 0.5
		hi[j] = g_PTo[id][j] + g_BSize[b][j] * 0.5
	}
	for (new h = 1; h <= MaxClients; h++)
	{
		if (!is_user_alive(h) || get_user_team(h) != USER_HUMAN)
			continue
		pev(h, pev_origin, p)
		// (not one who's shut in as it is)
		if (sb_box_dist(p, lo, hi) < 96.0 && p[2] > lo[2] - 96.0 && p[2] < hi[2] + 96.0 && !sb_shut_in(h))
			list[n++] = h
	}
	if (!n)
		return false
	block_center(b, old)
	set_pev(ent, pev_solid, SOLID_BSP)
	set_pev(ent, pev_movetype, MOVETYPE_PUSH)
	set_block_center(b, g_PTo[id])
	for (new x = 0; x < n && !trap; x++)
		trap = sb_shut_in(list[x])
	set_pev(ent, pev_solid, SOLID_NOT)
	set_pev(ent, pev_movetype, MOVETYPE_FLY)
	set_block_center(b, old)
	if (trap)
		g_SbWaits[g_BotBase[id]]++
	return trap
}

// A player who can't move any way, crouched or over a block
bool:sb_shut_in(id)
{
	new Float:p[3], Float:q[3], Float:f
	pev(id, pev_origin, p)
	p[2] = feet_of(id) + 19.0
	// (inside something: Base Builder's own unstuck is for that; off the ground: on the move)
	if (!sf_hull(p, p, f))
		return true
	for (new h = 0; h < 2; h++)
	{
		if (h)
		{
			vec_copy(p, q)
			q[2] += 56.0
			sf_hull(p, q, f)
			p[2] += 56.0 * f
		}
		for (new d = 0; d < 8; d++)
		{
			vec_copy(p, q)
			q[0] += floatcos(d * 0.7854) * 48.0
			q[1] += floatsin(d * 0.7854) * 48.0
			if (sf_hull(p, q, f) && f >= 1.0)
				return false
		}
	}
	return true
}

// ---- in and out by the door ------------------------------------------------------------------

// A builder's way of getting about this base is this file's (or a plot's): not through its walls
// (while building nobody goes into one that's hard to get into)
bool:by_door(k)
{
	return k >= 0 && (g_Plot[k] || (sb_is(k) && !sb_shown(k)))
}

// way_step's part: the next point of the way in, or out
sb_way_step(k, const Float:from[3], const Float:to[3], Float:out[3])
{
	new i = sb_of(k)
	vec_copy(to, out)
	if (i < 0)
		return
	new Float:there[3]
	// (shown: to where that starts - sb_enter does the rest)
	if (g_SbPN[i])
	{
		if (!sb_inside(k, from))
			sb_way_spot(k - SBK, out)
		return
	}
	vec_copy(to, there)
	// (a floor spot: base_has is about where a player's middle is)
	if (there[2] < g_SbLo[i][2] + 24.0)
		there[2] = g_SbLo[i][2] + 24.0
	new bool:fromIn = sb_inside(k, from), bool:toIn = sb_inside(k, there)
	if (fromIn == toIn)
		return
	new n = g_SbWayN[i], at = -1
	new Float:near = 40.0
	for (new w = 0; w < n - 1; w++)
	{
		new Float:d = sb_seg_dist(from, g_SbWay[i][w], g_SbWay[i][w + 1])
		if (d < near)
		{
			near = d
			at = w
		}
	}
	if (toIn)
	{
		// (along it: the end of the piece it's on, or of the next once it's there)
		if (at < 0)
			vec_copy(g_SbWay[i][0], out)
		else if (dist2d(from, g_SbWay[i][at + 1]) > 20.0)
			vec_copy(g_SbWay[i][at + 1], out)
		else if (at + 2 < n)
			vec_copy(g_SbWay[i][at + 2], out)
	}
	else if (at < 0)
		vec_copy(g_SbWay[i][n - 1], out)
	else if (dist2d(from, g_SbWay[i][at]) > 20.0)
		vec_copy(g_SbWay[i][at], out)
	else if (at > 0)
		vec_copy(g_SbWay[i][at - 1], out)
}

// How far a player is from the stretch a-b of a way (floor points), along the ground
Float:sb_seg_dist(const Float:p[3], const Float:a[3], const Float:b[3])
{
	new Float:dx = b[0] - a[0], Float:dy = b[1] - a[1], Float:l = dx * dx + dy * dy
	new Float:t = l > 1.0 ? floatclamp(((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / l, 0.0, 1.0) : 0.0
	new Float:x = a[0] + dx * t - p[0], Float:y = a[1] + dy * t - p[1], Float:z = a[2] + (b[2] - a[2]) * t
	if (p[2] < z - 8.0 || p[2] > z + 90.0)
		return 99999.0
	return floatsqroot(x * x + y * y)
}

// Killed on a way in (shot off a tower's stair, knifed in a doorway): off it, said so - Base Builder brings a zombie straight
// back at its spawn, and the way's next frame read that as a miss
public sb_killed(id)
{
	if (id < 1 || id > 32 || g_RpBase[id] < 0)
		return HAM_IGNORED
	dbg("%d: way in, slot %d: killed at step %d of %d%s", id, g_RpSlot[id], g_RpW[id], g_SbPN[g_RpBase[id]],
		get_user_team(id) == USER_ZOMBIE ? " (zombie)" : "")
	g_RpKilled[g_RpSlot[id]][get_user_team(id) == USER_ZOMBIE ? 0 : 1]++
	g_RpBackUntil[id] = 0.0
	sb_replay_off(id)
	return HAM_IGNORED
}

// One on a way in: its keys only - the game moves it, as anyone (sb_rp_keys)
public sb_cmdstart(id, uc, seed)
{
	if (id >= 1 && id <= 32 && g_RpBase[id] >= 0 && is_user_alive(id))
	{
		sb_rp_keys(id, uc)
		return FMRES_IGNORED
	}
	if (id >= 1 && id <= 32 && get_gametime() < g_RpBackUntil[id] && is_user_alive(id))
	{
		new Float:me[3], Float:va[3]
		pev(id, pev_origin, me)
		new Float:dx = g_RpBackTo[id][0] - me[0], Float:dy = g_RpBackTo[id][1] - me[1]
		if (dx * dx + dy * dy < 256.0)
			g_RpBackUntil[id] = 0.0
		else
		{
			get_uc(uc, UC_ViewAngles, va)
			va[0] = 0.0
			va[1] = floatatan2(dy, dx, degrees)
			// (no walking off into a drop on the way: stopped there)
			new Float:a[3], Float:b[3], Float:f
			a[0] = me[0] + floatcos(va[1], degrees) * 24.0
			a[1] = me[1] + floatsin(va[1], degrees) * 24.0
			a[2] = me[2]
			vec_copy(a, b)
			b[2] -= 64.0
			engfunc(EngFunc_TraceHull, a, b, IGNORE_MONSTERS, HULL_HEAD, id, 0)
			get_tr2(0, TR_flFraction, f)
			// (a drop: no floor, or one more than a step's 16 under its feet - a pit a block deep in a tower's top too)
			if ((pev(id, pev_flags) & FL_ONGROUND) && !get_tr2(0, TR_StartSolid) && (f >= 1.0 || f * 64.0 > ((pev(id, pev_flags) & FL_DUCKING) ? 0.0 : 18.0) + 16.0))
			{
				g_RpBackUntil[id] = 0.0
				return FMRES_IGNORED
			}
			set_uc(uc, UC_ViewAngles, va)
			set_uc(uc, UC_ForwardMove, 250.0)
			set_uc(uc, UC_SideMove, 0.0)
			set_uc(uc, UC_Buttons, (get_uc(uc, UC_Buttons) & ~(IN_JUMP | IN_DUCK | IN_BACK | IN_MOVELEFT | IN_MOVERIGHT | IN_USE)) | IN_FORWARD)
			set_pev(id, pev_v_angle, va)
			set_pev(id, pev_angles, va)
			return FMRES_IGNORED
		}
	}
	if (id < 1 || id > 32 || !g_ActN || !human_bot(id))
		return FMRES_IGNORED
	if (bb_game())
		spray(id, uc)
	if (!sb_is(g_Act[0]) || !sb_bot(id))
		return FMRES_IGNORED
	new i = sb_of(g_Act[g_BotBase[id]]), Float:p[3]
	pev(id, pev_origin, p)
	for (new w = 0; w < g_SbWayN[i] - 1; w++)
		if (g_SbDuck[i][w] && sb_seg_dist(p, g_SbWay[i][w], g_SbWay[i][w + 1]) < 40.0)
		{
			set_uc(uc, UC_Buttons, get_uc(uc, UC_Buttons) | IN_DUCK)
			break
		}
	return FMRES_IGNORED
}

// A zombie close in its sights: a builder holds the trigger down, as anyone does with two or three
// thousand health coming at them (the brain fires the short bursts it would at a player)
spray(id, uc)
{
	static Float:next[33], bool:on[33]
	new Float:now = get_gametime()
	if (now >= next[id])
	{
		next[id] = now + 0.1
		on[id] = false
		new Float:eye[3], Float:ofs[3], Float:ang[3], Float:p[3], Float:f, clip, ammo
		new w = get_user_weapon(id, clip, ammo)
		if (clip <= 0 || w == CSW_KNIFE || w == CSW_SCOUT || w == CSW_AWP || w == CSW_M3)
			return
		pev(id, pev_origin, eye)
		pev(id, pev_view_ofs, ofs)
		pev(id, pev_v_angle, ang)
		eye[2] += ofs[2]
		for (new z = 1; z <= MaxClients && !on[id]; z++)
		{
			if (!is_user_alive(z) || get_user_team(z) != USER_ZOMBIE)
				continue
			pev(z, pev_origin, p)
			new Float:d = get_distance_f(eye, p)
			if (d > 450.0)
				continue
			new Float:yaw = floatatan2(p[1] - eye[1], p[0] - eye[0], degrees) - ang[1]
			while (yaw > 180.0)
				yaw -= 360.0
			while (yaw < -180.0)
				yaw += 360.0
			// (in its sights: a body's width, and a bit)
			if (floatabs(yaw) > floatatan2(26.0, d, degrees))
				continue
			p[2] += 8.0
			engfunc(EngFunc_TraceLine, eye, p, IGNORE_MONSTERS, id, 0)
			get_tr2(0, TR_flFraction, f)
			on[id] = f >= 0.99
		}
	}
	if (on[id])
		set_uc(uc, UC_Buttons, get_uc(uc, UC_Buttons) | IN_ATTACK)
}

// task_defend's part: a spot of its own inside, with room to stand
sb_spot(k, Float:spot[3])
{
	new i = sb_of(k), Float:p[3], Float:q[3], Float:f
	// (hard to get into: while it's being built, about where that starts)
	if (sb_shown(k) && bb_build())
	{
		sb_start_spot(i, spot)
		for (new j = 0; j < 2; j++)
			spot[j] += random_float(-120.0, 120.0)
		return
	}
	for (new t = 0; t < 12; t++)
	{
		for (new j = 0; j < 2; j++)
			p[j] = random_float(g_SbLo[i][j] + 16.0, g_SbHi[i][j] - 16.0)
		p[2] = g_SbIn[i][2] + 22.0
		vec_copy(p, q)
		q[2] -= 60.0
		if (!sf_hull(p, q, f) || f >= 1.0)
			continue
		// (in the same room: seen from the middle of it)
		vec_copy(g_SbIn[i], q)
		q[2] += 22.0
		p[2] += 18.0
		q[2] += 18.0
		if (!sb_reaches(q, p))
			continue
		vec_copy(p, spot)
		spot[2] = g_SbIn[i][2] + 8.0
		return
	}
	vec_copy(g_SbIn[i], spot)
}

// ---- the way in, as someone showed it ----------------------------------------------------------

// Candidate slot k is a saved base with one
bool:sb_shown(k)
{
	for (new s = 0; s < g_ActN; s++)
		if (g_Act[s] == k)
			return g_SbPN[sb_idx(s)] > 0
	return false
}

sb_start_spot(i, Float:out[3])
{
	vec_copy(g_SbP[i][0], out)
	out[2] -= (g_SbPF[i][0] & 1) ? 10.0 : 28.0
}

// (zombies crawl in to a saved base's bots, as to a person's, when that's the way)
bool:sb_crawl(id)
{
	return sb_bot(id) && !sb_shown(g_Act[g_BotBase[id]])
}

sb_show(id, i)
{
	if (g_SbFull)
	{
		sb_say(id, "BBS_CANT_WRITE")
		return
	}
	if (!is_user_alive(id) || get_user_team(id) != USER_HUMAN)
	{
		sb_say(id, "BBS_BUILDER")
		return
	}
	if (g_RecWho && g_RecWho != id && is_user_alive(g_RecWho))
	{
		sb_say(id, "BBS_LATER")
		return
	}
	g_RecWho = id
	g_RecIdx = i
	copy(g_RecName, charsmax(g_RecName), g_SbName[i])
	g_RecN = 0
	g_RecNext = g_RecIn = 0.0
	new Float:p[3]
	pev(id, pev_origin, p)
	g_RecOut = !sb_in(i, p)
	sb_say(id, g_RecOut ? "BBS_SHOW_GO" : "BBS_SHOW_OUT")
}

// Each frame of the one showing it: where they are, twenty times a second, the last twenty seconds
sb_record(id)
{
	new Float:now = get_gametime(), i = -1
	if (now < g_RecNext)
		return
	// (the base that was chosen; moved up the list since: the one of that name, the player's own)
	if (0 <= g_RecIdx < g_SbN && !g_SbGone[g_RecIdx] && !g_SbOurs[g_RecIdx] && equal(g_SbName[g_RecIdx], g_RecName))
		i = g_RecIdx
	else
		for (new j = 0; j < g_SbN && i < 0; j++)
			if (!g_SbGone[j] && !g_SbOurs[j] && equal(g_SbName[j], g_RecName))
				i = g_RecIdx = j
	if (i < 0 || !is_user_alive(id) || get_user_team(id) != USER_HUMAN)
	{
		g_RecWho = 0
		return
	}
	g_RecNext = g_RecNext < now - 0.5 ? now + SB_STEP : g_RecNext + SB_STEP
	new Float:p[3], Float:q[3], Float:f, fl
	pev(id, pev_origin, p)
	if (pev(id, pev_movetype) == MOVETYPE_NOCLIP)
	{
		g_RecN = 0
		return
	}
	// (put somewhere else: the prep's spawn)
	if (g_RecN && get_distance_f(p, g_RecP[g_RecN - 1]) > 100.0)
	{
		g_RecN = 0
		g_RecIn = 0.0
		g_RecOut = !sb_in(i, p)
	}
	if (pev(id, pev_flags) & FL_DUCKING)
		fl |= 1
	if (pev(id, pev_flags) & FL_ONGROUND)
	{
		fl |= 2
		vec_copy(p, q)
		q[2] -= 8.0
		engfunc(EngFunc_TraceHull, p, q, IGNORE_MONSTERS, (fl & 1) ? HULL_HEAD : HULL_HUMAN, id, 0)
		get_tr2(0, TR_flFraction, f)
		if (f < 1.0 && get_tr2(0, TR_pHit) <= 0)
			fl |= 4
	}
	if (g_RecN >= SB_REC)
	{
		for (new w = 0; w < SB_REC / 2; w++)
		{
			vec_copy(g_RecP[w + SB_REC / 2], g_RecP[w])
			g_RecF[w] = g_RecF[w + SB_REC / 2]
		}
		g_RecN = SB_REC / 2
	}
	vec_copy(p, g_RecP[g_RecN])
	g_RecF[g_RecN++] = fl
	if (!sb_in(i, p))
	{
		if (!g_RecOut)
			sb_say(id, "BBS_SHOW_GO")
		g_RecOut = true
		g_RecIn = 0.0
		return
	}
	if (!g_RecOut || !(fl & 2))
		return
	if (g_RecIn <= 0.0)
		g_RecIn = now
	if (now - g_RecIn > 0.6)
	{
		g_RecWho = 0
		sb_recorded(id, i)
	}
}

// In: from the last time they were outside on the map's own ground (a moment's run-up before that)
sb_recorded(id, i)
{
	new s = -1, e
	for (new w = 0; w < g_RecN; w++)
		if (!sb_in(i, g_RecP[w]))
		{
			e = w
			if ((g_RecF[w] & 4))
				s = w
		}
	if (s < 0)
		s = 0
	for (new t = 0; t < 10 && s > 0 && (g_RecF[s - 1] & 2) && !sb_in(i, g_RecP[s - 1]); t++)
		s--
	// (a bit past the door, till they stood)
	new last = min(e + 12, g_RecN - 1), n = last - s + 1
	if (n < 4 || n > SB_PATH)
	{
		sb_say(id, "BBS_SHOW_SLOW")
		return
	}
	g_SbPN[i] = n
	for (new w = 0; w < n; w++)
	{
		vec_copy(g_RecP[s + w], g_SbP[i][w])
		g_SbPF[i][w] = g_RecF[s + w]
	}
	// where it goes in is the door, when there's none yet
	if (!g_SbOpN[i])
	{
		new a = max(e - 4, s), b = min(e + 4, last)
		new go = floatabs(g_RecP[b][0] - g_RecP[a][0]) >= floatabs(g_RecP[b][1] - g_RecP[a][1]) ? 0 : 1
		vec_copy(g_RecP[e], g_SbOp[i][0])
		g_SbOp[i][0][2] -= (g_RecF[e] & 1) ? 18.0 : 36.0
		g_SbAx[i][0] = go == 0 ? 1 : 0
		g_SbDir[i][0] = g_RecP[b][go] >= g_RecP[a][go] ? 1 : -1
		g_SbHalf[i][0] = 26.0
		g_SbSeal[i][0] = 46.0
		g_SbOpN[i] = 1
	}
	log_amx("[botbuild] base ^"%s^": the way in was shown, %.1f s", g_SbName[i], n * SB_STEP)
	sb_say(id, sb_write() ? "BBS_SHOW_DONE" : "BBS_CANT_WRITE")
}

// Bot id off on the way in (slot s): how likely it makes it, 0-100
sb_replay(id, s, chance)
{
	new i = sb_idx(s), zm = get_user_team(id) == USER_ZOMBIE ? 0 : 1
	sb_rp_start(id, s, i, chance)
	g_RpTries[s][zm]++
}

// Off along way i (slot s) from its start: only its keys move it (sb_rp_keys). chance: how likely it gets its jumps right -
// the rest fumble one, as people do now and then (no tuck in the air, the forward key let go), and the game decides
sb_rp_start(id, s, i, chance)
{
	botnav_stop(id)
	g_RpBase[id] = i
	g_RpSlot[id] = s
	g_RpAt[id] = get_gametime()
	g_RpW[id] = 0
	g_RpWAt[id] = get_gametime()
	g_RpJumpW[id] = -1
	g_RpAirAt[id] = 0.0
	g_RpWaitAt[id] = 0.0
	g_RpMiss[id] = random_num(1, 100) > chance ? 1 : -1
	// (a zombie's go at a bot base's door by its way in is the door's one roll: its own hop there after goes by it too)
	if (get_user_team(id) == USER_ZOMBIE && i != TW_I && i != TW_B && ((i == SB_MAX + s && hd_built(s)) || (sb_is(g_Act[s]) && sb_way_hard(i))))
	{
		g_ZDoorNear[id] = true
		g_ZDoorOk[id] = g_RpMiss[id] < 0
		g_ZDoorUntil[id] = get_gametime() + 6.0
		if (g_ZDoorOk[id])
			g_ZDoorMadeAt[id] = get_gametime()
	}
	g_RpBackup[id] = g_RpRunupAt[id] = 0.0
	g_RpBalk[id] = false
	g_RpHeadAt[id] = 0.0
	g_RpResync[id] = 0
	// (correctness log: a tower climb's start - nobody at the head, an opening, or watched)
	g_RpContested[id] = i == TW_I && get_user_team(id) == USER_ZOMBIE ? z_tower_state(id) : 0
	// (and whether the tower's all there: Base Builder takes a dead builder's blocks away - his stair steps with them -
	// so a climb up a stair that's lost a step is no climb at all)
	g_RpBroken[id] = i == TW_I && !tw_stair_whole() ? 1 : 0
}

sb_replay_off(id)
{
	if (g_RpBase[id] < 0)
		return
	g_RpBase[id] = -1
	g_RpTurn[g_RpSlot[id]] = get_gametime() + random_float(1.0, 3.0)
	g_RpNext[id] = get_gametime() + (get_user_team(id) == USER_ZOMBIE ? random_float(2.0, 5.0) : 0.3)
}

// Somebody's on the way in already
bool:sb_taken(s, me = 0)
{
	// (a tower's stair in the fight: zombies go up it in a line, as people rush one - one at a time, each one alone on
	// top with all the builders, a tower never fell: aztec, builders 11 of 11 with zombies up it 23 times)
	// (one at a time onto it, the next once the one ahead is a body or two up - as on a builders' way. Four at once 0.7 s
	// apart jammed the one-block stair: the one ahead missed or waited, the ones behind stood in each other, 1-4 in 100 got up)
	if (bb_game() && tw_slot(s))
	{
		new i = sb_idx(s), n = g_SbPN[i], Float:zp[3]
		for (new p = 1; p <= MaxClients; p++)
		{
			if (p == me || !is_user_alive(p) || get_user_team(p) != USER_ZOMBIE)
				continue
			if (g_RpBase[p] >= 0 && g_RpSlot[p] == s)
			{
				// (the one ahead on the same side: till it's half way up. The stair and a boost are two sides - a zombie at
				// each at once, as people come at a tower)
				if ((g_RpBase[p] == TW_B) == (me == 0) && g_RpW[p] < g_SbPN[g_RpBase[p]] / 2)
					return true
				continue
			}
			if (!me)
				continue
			// (nor while one that's turned back from it - balked, missed - still stands in the stair's lane: the next one
			// walked into it head on at the foot, and both stood there; aztec 40 of 100 climbs "stopped" at steps 0-4)
			pev(p, pev_origin, zp)
			for (new k = 0; k < n / 2; k += 2)
				if (sb_rp_d(zp, g_SbP[i][k]) < 34.0 && floatabs(zp[2] - g_SbP[i][k][2]) < 60.0)
					return true
		}
		return false
	}
	if (bb_game() && get_gametime() < g_RpTurn[s])
		return true
	// (one at a time at its start: the next goes once the one ahead is a body or two along - people queue into a tunnel or
	// over a sill one after another, not one in, then the next)
	for (new p = 1; p <= MaxClients; p++)
		if (g_RpBase[p] >= 0 && g_RpSlot[p] == s && g_RpW[p] < (get_user_team(p) == USER_HUMAN ? 7 : 10))
			return true
	return false
}

// A bot at the start of it, its turn: off it goes (true: on its way, or waiting for it)
bool:sb_try(id, s, chance)
{
	if (g_RpBase[id] >= 0)
		return true
	// (no climb up a tower's stair that's lost a step - its builder dead, Base Builder took his blocks: a player sees the
	// gap and doesn't run at it)
	if (get_user_team(id) == USER_ZOMBIE && sb_idx(s) == TW_I && !tw_stair_whole())
		return false
	new i = sb_idx(s), Float:me[3], Float:now = get_gametime()
	if (now < g_RpBackUntil[id])
		return true
	pev(id, pev_origin, me)
	if (!(pev(id, pev_flags) & FL_ONGROUND))
		return false
	if (dist2d(me, g_SbP[i][0]) > 72.0 || floatabs(me[2] - g_SbP[i][0][2]) > 48.0)
	{
		// (a zombie waiting its turn back from the start: when the way's free and it's the nearest of those waiting, it walks
		// up to the start by its keys)
		if (get_user_team(id) == USER_ZOMBIE)
		{
			new Float:d = dist2d(me, g_SbP[i][0])
			if (d > 170.0 || floatabs(me[2] - g_SbP[i][0][2]) > 48.0 || now < g_RpNext[id] || sb_taken(s, id))
				return false
			new Float:q[3]
			for (new o = 1; o <= MaxClients; o++)
			{
				if (o == id || !is_user_alive(o) || get_user_team(o) != USER_ZOMBIE || g_RpBase[o] >= 0)
					continue
				pev(o, pev_origin, q)
				if (dist2d(q, g_SbP[i][0]) < d)
					return false
			}
			sb_start_spot(i, q)
			vec_copy(q, g_RpBackTo[id])
			g_RpBackUntil[id] = now + 1.0
			return true
		}
		// (a builder stopped half way over it: on from there)
		if (now < g_RpNext[id] || sb_taken(s, id))
			return false
		for (new w = g_SbPN[i] - 2; w > 4; w--)
			if (dist2d(me, g_SbP[i][w]) < 24.0 && floatabs(me[2] - g_SbP[i][w][2]) < 28.0)
			{
				sb_replay(id, s, 100)
				g_RpW[id] = w
				return true
			}
		return false
	}
	if (now < g_RpNext[id] || sb_taken(s, id))
		return true
	sb_replay(id, s, chance)
	return true
}

// Whether it's this builder's turn at the way in: one at a time, the rest wait out of its way
bool:sb_turn(id, s)
{
	new w = g_RpWho[s], Float:p[3], i = sb_idx(s)
	// (the one whose turn it is getting nowhere - off the way, not a step further in 5 s: the turn goes on, as the next in a
	// queue goes past someone who's stopped. Held by one standing still by the start, aztec's and street's builders all
	// waited out the prep)
	static Float:tAt[MAX_ACT][3], Float:tSince[MAX_ACT], tWho[MAX_ACT]
	if (w && human_bot(w) && g_BotBase[w] == s && g_WalkIn[w] && g_RpBase[w] < 0 && g_RpFails[w] < 2)
	{
		new Float:now = get_gametime()
		pev(w, pev_origin, p)
		if (tWho[s] != w || get_distance_f(p, tAt[s]) > 24.0 || now - tSince[s] > 30.0)
		{
			tWho[s] = w
			vec_copy(p, tAt[s])
			tSince[s] = now
		}
		else if (now - tSince[s] > 5.0)
		{
			dbg("way in, slot %d: builder %d's turn, still at %.0f %.0f %.0f 5 s: the next one's", s, w, p[0], p[1], p[2])
			g_RpFails[w] = 2
			tSince[s] = now
		}
	}
	if (w != id && w && human_bot(w) && g_BotBase[w] == s && g_WalkIn[w] && g_RpFails[w] < 2)
	{
		// (unless that one's still on its way and this one's here)
		pev(w, pev_origin, p)
		// (close behind the one ahead, as people go in one after another - a body or so back, not once it's in)
		if ((g_RpBase[w] >= 0 && g_RpW[w] < (i == TW_I ? 10 : 7)) || (g_RpBase[w] < 0 && dist2d(p, g_SbP[i][0]) < 130.0))
			return false
		pev(id, pev_origin, p)
		if (dist2d(p, g_SbP[i][0]) > 150.0)
			return false
	}
	if (w == id && g_RpFails[id] < 2)
		return true
	// the nearest of those still out (not one who's just missed it twice, if there's another)
	new Float:best = 99999.0
	w = 0
	for (new o = 1; o <= MaxClients; o++)
	{
		if (!human_bot(o) || g_BotBase[o] != s || !g_WalkIn[o])
			continue
		pev(o, pev_origin, p)
		new Float:d = dist2d(p, g_SbP[i][0]) + g_RpFails[o] * 300.0
		if (d < best)
		{
			best = d
			w = o
		}
	}
	if (w)
		g_RpFails[w] = 0
	g_RpWho[s] = w
	return w == id
}

// Where to go for it: its start, or near it to wait
sb_way_spot(s, Float:out[3])
{
	new i = sb_idx(s), id = g_WayId
	sb_start_spot(i, out)
	if (!id || !human_bot(id) || sb_turn(id, s))
		return
	new Float:dx = g_SbP[i][0][0] - g_SbP[i][min(8, g_SbPN[i] - 1)][0], Float:dy = g_SbP[i][0][1] - g_SbP[i][min(8, g_SbPN[i] - 1)][1]
	new Float:l = floatmax(1.0, floatsqroot(dx * dx + dy * dy)), Float:p[3]
	// (further out, to one side or the other; somewhere there's floor)
	for (new t = 0; t < 4; t++)
	{
		new Float:side = (((id + t) & 1) ? 1.0 : -1.0) * (56.0 + 30.0 * ((id >> 1) & 1)), Float:back = 40.0 + 30.0 * ((id >> 2) & 1) - t * 10.0
		p[0] = out[0] + (dx * back - dy * side) / l
		p[1] = out[1] + (dy * back + dx * side) / l
		p[2] = out[2]
		new a = spot_area(p)
		if (a >= 0 && g_DH[a] >= 0.0 && floatabs(g_Z[a] - out[2]) < 40.0)
		{
			vec_copy(p, out)
			return
		}
	}
}

// A builder walked in at the prep (true: this does it now)
bool:sb_enter(id)
{
	new k = g_Act[g_S]
	if (!sb_shown(k))
		return false
	if (g_RpBase[id] >= 0)
		return true
	// (test of the zombies' climbs alone, gm_botbuild_test_away 1 and 2: nobody up the tower)
	if (sb_of(k) == TW_I && (get_cvar_num("gm_botbuild_test_away") == 1 || get_cvar_num("gm_botbuild_test_away") == 2))
		return true
	if (sb_turn(id, g_S))
		return sb_try(id, g_S, 100)
	return false
}

// Where a zombie waits its turn at way i: a little back and to the sides of its start, not on its first step - a ring of
// spots by the zombie's number behind where the way starts (they stood in each other at its foot, and one walking back
// from a miss to the start itself stood in the next one's way)
sb_wait_spot(id, i, Float:p[3])
{
	sb_start_spot(i, p)
	new Float:dx = g_SbP[i][0][0] - g_SbP[i][min(8, g_SbPN[i] - 1)][0], Float:dy = g_SbP[i][0][1] - g_SbP[i][min(8, g_SbPN[i] - 1)][1]
	new Float:l = floatmax(1.0, floatsqroot(dx * dx + dy * dy)), Float:q[3], Float:f
	new Float:side = (float(id % 5) - 2.0) * 40.0, Float:back = 40.0 + float((id / 5) % 3) * 36.0
	q[0] = p[0] + (dx * back - dy * side) / l
	q[1] = p[1] + (dy * back + dx * side) / l
	q[2] = p[2] + 36.0
	if (sf_hull(q, q, f, HULL_HUMAN))
	{
		new a = spot_area(q)
		if (a >= 0 && floatabs(g_Z[a] - p[2]) < 40.0)
		{
			p[0] = q[0]
			p[1] = q[1]
		}
	}
}

// A zombie whose target is a base with a way in someone showed: there, and its turn (false: another kind)
bool:sb_zombie(id, s, Float:now)
{
	if (!sb_shown(g_Act[s]))
		return false
	new Float:p[3], i = sb_idx(s)
	sb_wait_spot(id, i, p)
	g_ZPlot[id] = false
	g_ZBash[id] = false
	server_cmd("ls_mode goal %d go_hold %.0f %.0f %.0f 0 72 %.0f 40", id, p[0], p[1], p[2], g_ZUntil[id] - now + 2.0)
	return true
}

// Frames: the one being shown how, the bots doing it, and the builders kept in. Builder bots are solid to each other as
// people are (they once weren't, in the prep and wherever two stood in each other: a rule people don't have) - the way
// in's turns, room_spot and clear_landing keep them out of each other's way
public sb_postthink(id)
{
	g_ThinkOf = 0
	return FMRES_IGNORED
}

public sb_startframe()
{
	g_ThinkOf = 0
	return FMRES_IGNORED
}

public sb_prethink(id)
{
	if (id < 1 || id > 32)
		return FMRES_IGNORED
	g_ThinkOf = id
	if (g_RecWho == id)
		sb_record(id)
	if (!g_ActN || !is_user_alive(id) || !is_user_bot(id))
	{
		sb_replay_off(id)
		return FMRES_IGNORED
	}
	if (g_RpBase[id] >= 0)
	{
		sb_replay_frame(id)
		return FMRES_IGNORED
	}
	static Float:next[33]
	new Float:now = get_gametime()
	if (get_user_team(id) == USER_HUMAN && bb_game())
		hd_off_sill(id, now, true)
	if (get_user_team(id) == USER_ZOMBIE)
	{
		if (bb_game())
		{
			z_door_roll(id, now)
			z_door_held(id)
		}
		if (bb_game())
			hd_off_sill(id, now)
		if (bb_game() && now >= next[id])
		{
			next[id] = now + 0.2
			new Float:at[3]
			pev(id, pev_origin, at)
			// (not over it by the brain's own jumping about: its turn, its chance)
			for (new s = 0; s < g_ActN; s++)
				if (sb_shown(g_Act[s]) && dist2d(at, g_SbP[sb_idx(s)][g_SbPN[sb_idx(s)] / 2]) < 170.0)
					g_NoHop[id] = now + 0.5
			for (new s = 0; s < g_ActN; s++)
				if (sb_shown(g_Act[s]) && sb_try(id, s, sb_of(g_Act[s]) == TW_I || sb_is(g_Act[s]) || !g_ZDoorNear[id] ? z_chance(id, s) : (g_ZDoorOk[id] ? 100 : 0)))
					break
		}
		return FMRES_IGNORED
	}
	// (a builder in: it stays in)
	if (!(bb_game() || bb_prep()))
		return FMRES_IGNORED
	if (!sb_bot(id))
	{
		keep_in(id)
		return FMRES_IGNORED
	}
	new i = sb_of(g_Act[g_BotBase[id]]), Float:p[3], Float:v[3]
	if (!g_SbRoom[i])
		return FMRES_IGNORED
	pev(id, pev_origin, p)
	if (!sb_in(i, p))
		return FMRES_IGNORED
	pev(id, pev_velocity, v)
	new bool:held
	for (new j = 0; j < 2; j++)
	{
		new Float:to = p[j] + v[j] * 0.1
		if (to < g_SbLo[i][j] + 2.0 || to > g_SbHi[i][j] - 2.0)
			held = true
	}
	// (about to step off its floor: a step back toward its middle by its walk keys - as a player stops at an edge)
	if (held)
	{
		g_KeepTo[id][0] = (g_SbLo[i][0] + g_SbHi[i][0]) * 0.5
		g_KeepTo[id][1] = (g_SbLo[i][1] + g_SbHi[i][1]) * 0.5
		g_KeepBack[id] = get_gametime() + 0.25
	}
	return FMRES_IGNORED
}

// A builder of a base the bots made up themselves stays in it too (the brain runs out after the
// zombies, or away from them, and nobody out there lives long): once it's in, a step over the edge of
// the base's floor is a step back
keep_in(id)
{
	static Float:last[33][3]
	if (g_BotBase[id] >= g_ActN)
		return
	new k = g_Act[g_BotBase[id]], Float:p[3], Float:v[3]
	if (k < 0)
		return
	pev(id, pev_origin, p)
	if (on_floor(k, p, 0.0))
	{
		g_Kept[id] = true
		vec_copy(p, last[id])
		return
	}
	if (!g_Kept[id])
		return
	// (put back at the spawn, or thrown well clear)
	if (dist2d(p, last[id]) > 80.0)
	{
		if (bb_prep())
		{
			new Float:v[3]
			pev(id, pev_velocity, v)
			dbg("%d: thrown clear of base %d in the prep: %.0f %.0f %.0f to %.0f %.0f %.0f (solid %d, movetype %d, flags %x, speed %.0f, nav %d)", id, k,
				last[id][0], last[id][1], last[id][2], p[0], p[1], p[2], pev(id, pev_solid), pev(id, pev_movetype), pev(id, pev_flags), vector_length(v), botnav_status(id))
		}
		g_Kept[id] = false
		return
	}
	if (on_floor(k, p, 12.0))
		return
	// (a step back onto it by its walk keys)
	g_KeepTo[id][0] = last[id][0]
	g_KeepTo[id][1] = last[id][1]
	g_KeepBack[id] = get_gametime() + 0.25
	#pragma unused v
}

// Over the floor of candidate base k, or that near it
bool:on_floor(k, const Float:p[3], Float:more)
{
	if (g_Plot[k])
		return in_plot(k, p, more)
	for (new r = 0; r < g_RegN[k]; r++)
	{
		new a = g_Reg[k][r]
		if (p[0] > g_X0[a] - more && p[0] < g_X1[a] + more && p[1] > g_Y0[a] - more && p[1] < g_Y1[a] + more && p[2] > g_Z[a] - 24.0 && p[2] < g_Z[a] + 150.0)
			return true
	}
	return false
}

// A way's point's distance from a player there: along the ground, and a half of how far up or down
Float:sb_rp_d(const Float:a[3], const Float:b[3])
{
	return dist2d(a, b) + floatabs(a[2] - b[2]) * 0.5
}

// Feet under a way's point w
Float:sb_rp_feet(i, w)
{
	return g_SbP[i][w][2] - ((g_SbPF[i][w] & 1) ? 18.0 : 36.0)
}

// The first point of a stretch in the air starting within 'ahead' points of w (-1 none)
sb_rp_air(i, w, ahead)
{
	for (new k = max(w, 1); k < g_SbPN[i] && k <= w + ahead; k++)
		if (!(g_SbPF[i][k] & 2) && (g_SbPF[i][k - 1] & 2))
			return k
	return -1
}

// That stretch in the air (from k) goes up: a jump, not a step off something
bool:sb_rp_rises(i, k)
{
	new Float:z0 = sb_rp_feet(i, k - 1)
	for (new j = k; j < g_SbPN[i] && j < k + 14 && !(g_SbPF[i][j] & 2); j++)
		if (sb_rp_feet(i, j) > z0 + 8.0)
			return true
	return false
}

// The way rises straight up from point w, standing both times: stood on someone's head while he stands up (a boost)
bool:sb_rp_lift(i, w)
{
	return w + 1 < g_SbPN[i] && (g_SbPF[i][w] & 2) && (g_SbPF[i][w + 1] & 2) && dist2d(g_SbP[i][w], g_SbP[i][w + 1]) < 8.0
		&& g_SbP[i][w + 1][2] - g_SbP[i][w][2] > 20.0
}

// How fast the way goes from point a to point b (along the ground)
Float:sb_rp_speed(i, a, b)
{
	b = min(b, g_SbPN[i] - 1)
	return b > a ? dist2d(g_SbP[i][a], g_SbP[i][b]) / ((b - a) * SB_STEP) : 0.0
}

// A jump now comes up short of where the way lands after k: the height its jump has (less the game's cut for one made soon
// after landing, pev_fuser2; and the tuck's 18 if the way tucks) under the rise
bool:sb_rp_short(id, i, k, const Float:me[3])
{
	new n = g_SbPN[i], l = k, bool:tuck
	while (l < n - 1 && !(g_SbPF[i][l] & 2))
	{
		if (g_SbPF[i][l] & 1)
			tuck = true
		l++
	}
	new Float:slow, Float:grav
	pev(id, pev_fuser2, slow)
	pev(id, pev_gravity, grav)
	static pGrav
	if (!pGrav)
		pGrav = get_cvar_pointer("sv_gravity")
	new Float:g = (pGrav ? get_pcvar_float(pGrav) : 800.0) * (grav > 0.0 ? grav : 1.0)
	new Float:vz = 268.3 * (slow > 0.0 ? (100.0 - slow * 0.001 * 19.0) * 0.01 : 1.0)
	new Float:rise = sb_rp_feet(i, l) - (me[2] - ((pev(id, pev_flags) & FL_DUCKING) ? 18.0 : 36.0))
	return vz * vz / (2.0 * g) + (tuck ? 18.0 : 0.0) < rise + 3.0
}

// Up against what it's to jump: a wall right in front of it, the way it faces (where it's pushing)
bool:sb_rp_blocked(id, Float:yaw, const Float:me[3])
{
	new Float:to[3], Float:f, Float:nrm[3]
	to[0] = me[0] + floatcos(yaw, degrees) * 6.0
	to[1] = me[1] + floatsin(yaw, degrees) * 6.0
	to[2] = me[2]
	engfunc(EngFunc_TraceHull, me, to, IGNORE_MONSTERS, (pev(id, pev_flags) & FL_DUCKING) ? HULL_HEAD : HULL_HUMAN, id, 0)
	get_tr2(0, TR_flFraction, f)
	get_tr2(0, TR_vecPlaneNormal, nrm)
	return f < 1.0 && nrm[2] < 0.7
}

// How far along it's got: the nearest of the next points to where it is (never back)
sb_rp_progress(id, i, const Float:me[3])
{
	new w = g_RpW[id], best = w, Float:bd = sb_rp_d(me, g_SbP[i][w])
	for (new k = w + 1; k < g_SbPN[i] && k <= w + 12; k++)
	{
		new Float:d = sb_rp_d(me, g_SbP[i][k])
		if (d <= bd)
		{
			bd = d
			best = k
		}
	}
	if (best > w)
	{
		g_RpW[id] = best
		g_RpWAt[id] = get_gametime()
	}
}

// The keys of one on a way in, each command: toward the way a little ahead of where it's got, the jump where the way leaves
// the ground going up (at the takeoff, or right at what it jumps), tucked in the air where the way is, crouched where it's
// low. No speed, no gravity and no place is set: a miss is the game's - jumped too far out, too short, its head on a lid.
// A fumble (the chance it was sent with) is a jump with the forward key let go and no tuck, as a person flubs one
sb_rp_keys(id, uc)
{
	new i = g_RpBase[id], n = g_SbPN[i], Float:me[3], Float:now = get_gametime()
	if (n < 2)
		return
	pev(id, pev_origin, me)
	sb_rp_progress(id, i, me)
	new w = g_RpW[id], bool:ground = (pev(id, pev_flags) & FL_ONGROUND) != 0
	new buttons = get_uc(uc, UC_Buttons) & ~(IN_JUMP | IN_DUCK | IN_FORWARD | IN_BACK | IN_MOVELEFT | IN_MOVERIGHT | IN_ATTACK | IN_ATTACK2 | IN_USE)
	new Float:fwd = 250.0, Float:side = 0.0
	// (on someone's head, the way straight up from there: still till he stands, a moment - then on from where it is)
	if (ground && sb_rp_lift(i, w))
	{
		if (g_RpWaitAt[id] <= 0.0)
			g_RpWaitAt[id] = now
		if (now - g_RpWaitAt[id] < 1.5)
		{
			fwd = 0.0
			g_RpWAt[id] = now
		}
		else
		{
			while (sb_rp_lift(i, w))
				w++
			g_RpW[id] = w
			g_RpWAt[id] = now
			g_RpWaitAt[id] = 0.0
		}
	}
	else
		g_RpWaitAt[id] = 0.0
	// heading for the first point 24 on
	new t = w
	while (t < n - 1 && dist2d(me, g_SbP[i][t]) < 24.0)
		t++
	new Float:va[3], Float:dx = g_SbP[i][t][0] - me[0], Float:dy = g_SbP[i][t][1] - me[1]
	// (coming up to a jump on the ground: onto the line the way runs at its takeoff and along it, as a player lines up a
	// jump - aimed at the way 24 on from off to one side, it ran in at an angle into the doorframe and slid along it)
	new kl = sb_rp_air(i, w, 6)
	if (ground && kl >= 1 && sb_rp_rises(i, kl))
	{
		new a = max(0, kl - 5), Float:lx = g_SbP[i][kl - 1][0] - g_SbP[i][a][0], Float:ly = g_SbP[i][kl - 1][1] - g_SbP[i][a][1], Float:ll = floatsqroot(lx * lx + ly * ly)
		if (ll < 8.0)
		{
			lx = g_SbP[i][min(kl + 6, n - 1)][0] - g_SbP[i][kl - 1][0]
			ly = g_SbP[i][min(kl + 6, n - 1)][1] - g_SbP[i][kl - 1][1]
			ll = floatsqroot(lx * lx + ly * ly)
		}
		if (ll >= 8.0)
		{
			lx /= ll
			ly /= ll
			new Float:rx = me[0] - g_SbP[i][kl - 1][0], Float:ry = me[1] - g_SbP[i][kl - 1][1]
			new Float:along = rx * lx + ry * ly
			// (a point on the line 40 on from abreast of it)
			dx = g_SbP[i][kl - 1][0] + lx * (along + 40.0) - me[0]
			dy = g_SbP[i][kl - 1][1] + ly * (along + 40.0) - me[1]
		}
	}
	get_uc(uc, UC_ViewAngles, va)
	va[0] = 0.0
	if (dx * dx + dy * dy > 16.0)
		va[1] = floatatan2(dy, dx, degrees)
	else if (t >= n - 1)
		fwd = 0.0
	// (as fast as the way goes - coming up to a jump, as fast as the jump goes: a hop up a stair's step is a slow one, one at
	// a run overshot the tread into the step above and came down where it was)
	// (a jump straight up at a wall - a hard door's sill - is run at: the run carries it over once it's up)
	new ka = sb_rp_air(i, w, 4)
	if (ground && fwd > 0.0)
	{
		new Float:js = ka >= 0 && sb_rp_rises(i, ka) ? sb_rp_speed(i, ka, ka + 4) : -1.0
		fwd = floatclamp(1.2 * (js >= 30.0 ? js : js >= 0.0 ? 250.0 : sb_rp_speed(i, w, w + 2)), js >= 30.0 ? 90.0 : 50.0, 250.0)
	}
	// (a jump straight up at a wall - a hard door's sill - from a run, a couple of steps out, as people take a crate: the run
	// carries it over once it's up; a hop that moves - a stair's step - at its takeoff)
	new k = sb_rp_air(i, w, 5), bool:takeoff, bool:seen
	if (ground && k >= 0 && k != g_RpJumpW[id] && sb_rp_rises(i, k))
	{
		seen = sb_rp_speed(i, k, k + 4) < 30.0
		takeoff = seen ? w >= k - 2 : (w >= k - 1 || (w >= k - 2 && dist2d(me, g_SbP[i][k - 1]) < 10.0))
		// (a high one - 40 and more, a crouch-jump's worth - taken as a player takes a crate: at a run, off the ground a
		// quarter second short of its face, so the run carries it over at the top of the jump. From a stand at the face of a
		// tower's 58 step the bot rose 5 over its edge with nothing to carry it on, and dropped back)
		new l = k
		while (l < n - 1 && !(g_SbPF[i][l] & 2))
			l++
		new Float:ft = me[2] - ((pev(id, pev_flags) & FL_DUCKING) ? 18.0 : 36.0)
		if (sb_rp_feet(i, l) - ft > 40.0 && w >= k - 6)
		{
			new Float:v[3], Float:a[3], Float:b[3], Float:f, Float:nrm[3]
			pev(id, pev_velocity, v)
			new Float:sp = floatsqroot(v[0] * v[0] + v[1] * v[1])
			vec_copy(me, a)
			vec_copy(me, b)
			b[0] += floatcos(va[1], degrees) * 80.0
			b[1] += floatsin(va[1], degrees) * 80.0
			engfunc(EngFunc_TraceHull, a, b, IGNORE_MONSTERS, (pev(id, pev_flags) & FL_DUCKING) ? HULL_HEAD : HULL_HUMAN, id, 0)
			get_tr2(0, TR_flFraction, f)
			get_tr2(0, TR_vecPlaneNormal, nrm)
			fwd = 250.0
			if (f < 1.0 && nrm[2] < 0.7)
			{
				if (sp > 60.0)
					takeoff = 80.0 * f <= sp * 0.27 + 2.0
				// (at its face with no run, on the way's first level: a few steps back for one, as a player backs up to take a
				// crate. On a step's tread there's no room behind - backed off one, it fell: from where it stands, the tuck
				// and the air's push carry it over)
				else if (80.0 * f < 8.0 && now >= g_RpRunupAt[id] && floatabs(ft - sb_rp_feet(i, 0)) < 8.0)
				{
					takeoff = false
					g_RpBackup[id] = now + 0.35
					g_RpRunupAt[id] = now + 1.5
				}
			}
		}
		// (or up against what it jumps, short of where the way takes off: a stair's riser a block's slack nearer than
		// planned - a zombie stood pressed to it, its takeoff the other side of the block's face)
		if (!takeoff && w >= k - 5)
		{
			new Float:v[3]
			pev(id, pev_velocity, v)
			takeoff = v[0] * v[0] + v[1] * v[1] < 900.0 && sb_rp_blocked(id, va[1], me)
			// (from a stand at a step's face up onto a top whose edge isn't square - aztec's crates are chamfered: the air
			// gives only 30 a second more, and a zombie that went up from a stand landed on the bevel and slid back, 284 of
			// 396 climbs nobody contested. A player takes a step back for a run at it, where there's tread behind)
			if (takeoff && now >= g_RpRunupAt[id] && sb_rp_feet(i, min(n - 1, k + 4)) - (me[2] - 36.0) > 20.0)
			{
				new Float:a[3], Float:b[3], Float:f
				a[0] = me[0] - floatcos(va[1], degrees) * 26.0
				a[1] = me[1] - floatsin(va[1], degrees) * 26.0
				a[2] = me[2]
				vec_copy(a, b)
				b[2] -= 20.0
				engfunc(EngFunc_TraceHull, a, b, IGNORE_MONSTERS, HULL_HUMAN, id, 0)
				get_tr2(0, TR_flFraction, f)
				if (f < 1.0 && !get_tr2(0, TR_StartSolid))
				{
					takeoff = false
					g_RpBackup[id] = now + 0.22
					g_RpRunupAt[id] = now + 1.5
					g_RpWAt[id] = now
				}
			}
			// (and on the run in after it, off the tread a stride short of the face, so the run carries it over the edge)
			if (!takeoff && v[0] * v[0] + v[1] * v[1] >= 2025.0 && sb_rp_feet(i, min(n - 1, k + 4)) - (me[2] - 36.0) > 20.0)
			{
				new Float:to[3], Float:f, Float:nrm[3]
				to[0] = me[0] + floatcos(va[1], degrees) * 18.0
				to[1] = me[1] + floatsin(va[1], degrees) * 18.0
				to[2] = me[2]
				engfunc(EngFunc_TraceHull, me, to, IGNORE_MONSTERS, (pev(id, pev_flags) & FL_DUCKING) ? HULL_HEAD : HULL_HUMAN, id, 0)
				get_tr2(0, TR_flFraction, f)
				get_tr2(0, TR_vecPlaneNormal, nrm)
				takeoff = f < 1.0 && nrm[2] < 0.7
			}
		}
		// (and only running along the jump's line: a zombie that came at a stair's foot fast from the side hopped with its
		// run still sideways, went past the first tread into the second one's riser and slid off the one-block stair - 4 of
		// 7 climbs nobody contested. A player squares up first: no jump while its run is more than 25 degrees off the
		// way or 50 a second across it)
		if (takeoff)
		{
			new Float:v[3], j2 = min(n - 1, k + 3)
			pev(id, pev_velocity, v)
			new Float:sp = floatsqroot(v[0] * v[0] + v[1] * v[1])
			new Float:jx = g_SbP[i][j2][0] - g_SbP[i][max(0, k - 1)][0], Float:jy = g_SbP[i][j2][1] - g_SbP[i][max(0, k - 1)][1]
			new Float:jl = floatsqroot(jx * jx + jy * jy)
			// (nor coming in far faster than the hop goes: a zombie that ran at the stair's foot at 230 hopped at 120,
			// carried past the first tread into the second's riser and came down where it started)
			new Float:want = sb_rp_speed(i, k, k + 4)
			if (sp > 60.0 && jl > 4.0)
			{
				new Float:across = floatabs((v[0] * jy - v[1] * jx) / jl)
				new Float:on = (v[0] * jx + v[1] * jy) / jl
				if (across > 50.0 || on < sp * 0.9 || (want >= 30.0 && sp > floatmax(want * 1.6, 100.0)))
				{
					takeoff = false
					fwd = want >= 30.0 && sp > floatmax(want * 1.6, 100.0) ? 0.0 : floatmin(fwd, 120.0)
					g_RpWAt[id] = now
				}
			}
		}
		// (and not before its legs are back: the game takes a share off a jump made soon after landing one, up to a fifth -
		// a 58 step taken straight after the 34 one came up 8 short, every time. A player waits the moment out)
		// (standing where it is for its legs - creeping on to the face spent the run it then had no room for)
		if (sb_rp_short(id, i, k, me) && (takeoff || w >= k - 6))
		{
			takeoff = false
			fwd = 0.0
			// (waiting, not stuck)
			g_RpWAt[id] = now
		}
	}
	// (and not while it's still staggered from a hit: the game scales its speed down every frame till that wears off,
	// half a second or so - a zombie that took a hit jumped at 45, was at 30 the moment it left the ground, and came down
	// short of the next tread. A player waits the moment out on the tread)
	if (takeoff && get_pdata_float(id, 108, 5) < 0.92)
	{
		takeoff = false
		fwd = 0.0
		g_RpWAt[id] = now
	}
	// (a fumble - the chance it was sent with: it balks at the jump, as a player who doesn't trust it, and goes back for
	// another go. A jump flubbed in the air got over a low sill anyway: the tries meant little where the sill was low)
	if (takeoff && g_RpMiss[id] >= 0)
	{
		takeoff = false
		g_RpBalk[id] = true
	}
	if (takeoff)
	{
		buttons |= IN_JUMP
		g_RpJumpW[id] = k
		g_RpAirAt[id] = now
		// (tucked all the way through this jump if the way is anywhere in it, whatever point it's matched to)
		g_RpTuck[id] = false
		for (new j = k; j < n && !(g_SbPF[i][j] & 2); j++)
			if (g_SbPF[i][j] & 1)
				g_RpTuck[id] = true
		if (get_pcvar_num(g_pDebug) >= 2)
		{
			new Float:v[3]
			pev(id, pev_velocity, v)
			dbg("%d: way in: jump at step %d for %d (%.0f from its takeoff, feet %.0f, the way's %.0f, lands %.0f), speed %.0f%s%s", id, w, k, dist2d(me, g_SbP[i][k - 1]),
				me[2] - ((pev(id, pev_flags) & FL_DUCKING) ? 18.0 : 36.0), sb_rp_feet(i, k - 1), sb_rp_feet(i, min(k + 9, n - 1)), floatsqroot(v[0] * v[0] + v[1] * v[1]), g_RpMiss[id] >= 0 ? " (fumbles)" : "", seen ? " (a run at a wall)" : " (a hop)")
		}
	}
	// crouched: where the way is (on the ground a moment early - a crouch takes a moment there), in the air once off the
	// ground (the tuck that pulls the legs up), never at a takeoff (a jump from a crouch is a low one)
	// (on the ground only where the way crouches on the ground - a step's tread read "crouched in the air" from the tuck that
	// landed it there, and it crept across it crouched with no run for the next; under a lid the game keeps it crouched)
	new bool:duck = ground ? ((g_SbPF[i][w] & 3) == 3 || (g_SbPF[i][min(w + 1, n - 1)] & 3) == 3) : ((g_SbPF[i][w] & 1) || (g_SbPF[i][min(w + 1, n - 1)] & 1))
	// (and on the ground where there's no standing room a step on the way it goes - over a sill under a doorway's top or a
	// lid: stood up on castle's sill it walked into the lintel and stopped there. As a player ducks a low lintel he sees)
	if (ground && !duck && fwd > 0.0)
	{
		new Float:yw = va[1], Float:a[3], Float:f
		vec_copy(me, a)
		if (pev(id, pev_flags) & FL_DUCKING)
			a[2] += 18.0
		a[0] += floatcos(yw, degrees) * 20.0
		a[1] += floatsin(yw, degrees) * 20.0
		if (!sf_hull(a, a, f, HULL_HUMAN))
		{
			a[2] -= 18.0
			duck = sf_hull(a, a, f, HULL_HEAD)
		}
	}
	if (ground && (g_SbPF[i][min(w + 8, n - 1)] & 3) == 3)
		duck = true
	// (up on its feet coming up to a jump up: landed on a step from a tucked jump, still crouched, it jumped the next from
	// a crouch, 18 short. Under a lid there's no jump up ahead, and the game keeps it crouched where it can't stand)
	if (ground && ka >= 0 && ka <= w + 3 && sb_rp_rises(i, ka) && !((g_SbPF[i][w] & 3) == 3))
		duck = false
	if (!ground)
		duck = duck || (g_SbPF[i][min(w + 2, n - 1)] & 1) || (g_RpJumpW[id] >= 0 && g_RpTuck[id] && now - g_RpAirAt[id] > 0.03)
	if (takeoff)
		duck = false
	if (!ground && g_RpMiss[id] >= 0 && g_RpJumpW[id] >= 0)
	{
		duck = false
		fwd = 0.0
	}
	// (crouched the game walks it at a third of the keys: the way's crouched pace is that already)
	if (duck && ground && fwd > 0.0)
		fwd = 250.0
	// (backing up for a run-up: the back key, facing on)
	if (now < g_RpBackup[id] && ground && !takeoff)
	{
		fwd = -250.0
		g_RpWAt[id] = now
	}
	if (fwd > 0.0)
		buttons |= IN_FORWARD
	else if (fwd < 0.0)
		buttons |= IN_BACK
	if (duck)
		buttons |= IN_DUCK
	// (a zombie on a way with a builder in its reach - one standing at a stair's head, in a doorway - claws at him as it
	// comes, looking at him, as a zombie player does: that's how a stair's head is cleared, not by waiting under it)
	if (get_user_team(id) == USER_ZOMBIE)
	{
		new Float:e[3], Float:best = 72.0, who
		for (new h = 1; h <= MaxClients; h++)
		{
			if (!is_user_alive(h) || get_user_team(h) != USER_HUMAN)
				continue
			pev(h, pev_origin, e)
			new Float:d = get_distance_f(me, e)
			if (d < best)
			{
				best = d
				who = h
			}
		}
		// (not in the air: turning there swings its air control sideways and off a one-block stair)
		if (who && ground)
		{
			pev(who, pev_origin, e)
			new Float:ex = e[0] - me[0], Float:ey = e[1] - me[1], Float:fl = floatmax(1.0, floatsqroot(ex * ex + ey * ey))
			new Float:m = va[1]
			va[1] = floatatan2(ey, ex, degrees)
			va[0] = -floatatan2(e[2] - me[2], fl, degrees)
			// (its run on along the way: the keys turned with the view, so the way's own direction stays the walk)
			side = fwd * floatsin(va[1] - m, degrees)
			fwd = fwd * floatcos(va[1] - m, degrees)
			buttons &= ~(IN_FORWARD | IN_BACK)
			if (fwd > 1.0)
				buttons |= IN_FORWARD
			else if (fwd < -1.0)
				buttons |= IN_BACK
			if (side > 1.0)
				buttons |= IN_MOVERIGHT
			else if (side < -1.0)
				buttons |= IN_MOVELEFT
			buttons |= (best < 48.0) ? IN_ATTACK2 : IN_ATTACK
			// (at a tower's head with a builder over it: it fights for the head - claws, and edges to one side then the
			// other for a gap beside him onto the top, as a zombie player does - for up to 8 s before it gives the stair up,
			// not stood on the last step)
			if (i == TW_I && w >= n - 16)
			{
				if (g_RpHeadAt[id] <= 0.0)
					g_RpHeadAt[id] = now
				if (now - g_RpHeadAt[id] < 8.0)
				{
					g_RpWAt[id] = now
					// (the side step for a gap beside him only once it's over the top itself - on the one-block stair a
					// step aside is a step off it: 9 of 20 unopposed climbs fell off the head that way)
					fwd = floatmax(fwd, 160.0)
					buttons &= ~(IN_BACK | IN_MOVELEFT | IN_MOVERIGHT)
					buttons |= IN_FORWARD
					if (sb_in(TW_I, me) && ground)
					{
						new Float:sway = floatfract((now - g_RpHeadAt[id]) / 2.4) < 0.5 ? 1.0 : -1.0
						side = sway * 220.0
						buttons |= sway > 0.0 ? IN_MOVERIGHT : IN_MOVELEFT
					}
					else
						side = 0.0
				}
			}
		}
		else
			g_RpHeadAt[id] = 0.0
	}
	// (debug 2, a tower's stair: its box well into a placed block's box - by more than 4 each way - is impossible for a
	// player; say what the world, the block and the bot are then)
	if (i == TW_I && get_pcvar_num(g_pDebug) >= 2 && get_user_team(id) == USER_ZOMBIE)
	{
		static Float:saidAt[33]
		new Float:pmn[3], Float:pmx[3], Float:lo[3], Float:hi[3]
		pev(id, pev_absmin, pmn)
		pev(id, pev_absmax, pmx)
		for (new t = 0; t < g_SbBN[i] && now > saidAt[id] + 1.0; t++)
		{
			new b = g_SbB[g_RpSlot[id]][t]
			if (b < 0 || !pev_valid(g_BEnt[b]))
				continue
			new e = g_BEnt[b]
			pev(e, pev_absmin, lo)
			pev(e, pev_absmax, hi)
			new Float:ox = floatmin(pmx[0], hi[0]) - floatmax(pmn[0], lo[0]), Float:oy = floatmin(pmx[1], hi[1]) - floatmax(pmn[1], lo[1]), Float:oz = floatmin(pmx[2], hi[2]) - floatmax(pmn[2], lo[2])
			if (ox > 6.0 && oy > 6.0 && oz > 6.0)
			{
				saidAt[id] = now
				new Float:f
				engfunc(EngFunc_TraceHull, me, me, IGNORE_MONSTERS, (pev(id, pev_flags) & FL_DUCKING) ? HULL_HEAD : HULL_HUMAN, id, 0)
				new ss = get_tr2(0, TR_StartSolid), hit = get_tr2(0, TR_pHit)
				get_tr2(0, TR_flFraction, f)
				log_amx("[botbuild] INSIDE: zombie %d box %.0f %.0f %.0f-%.0f %.0f %.0f in block %d (ent %d, %.0f %.0f %.0f-%.0f %.0f %.0f) by %.0f %.0f %.0f; world says startsolid %d (%d); zombie solid %d movetype %d flags %d groupinfo %d; block solid %d movetype %d groupinfo %d owner-edict %d",
					id, pmn[0], pmn[1], pmn[2], pmx[0], pmx[1], pmx[2], t, e, lo[0], lo[1], lo[2], hi[0], hi[1], hi[2], ox, oy, oz, ss, hit,
					pev(id, pev_solid), pev(id, pev_movetype), pev(id, pev_flags), pev(id, pev_groupinfo), pev(e, pev_solid), pev(e, pev_movetype), pev(e, pev_groupinfo), pev(e, pev_owner))
			}
		}
	}
	set_uc(uc, UC_ViewAngles, va)
	set_uc(uc, UC_ForwardMove, fwd)
	set_uc(uc, UC_SideMove, side)
	set_uc(uc, UC_UpMove, 0.0)
	set_uc(uc, UC_Buttons, buttons)
	set_pev(id, pev_v_angle, va)
	set_pev(id, pev_angles, va)
	// (gm_botbuild_debug 3: every command of one on a way in)
	if (get_pcvar_num(g_pDebug) >= 3)
	{
		new Float:v[3]
		pev(id, pev_velocity, v)
		log_amx("[botbuild] rp %d s%d w%d/%d t%d k%d g%d d%d at %.0f %.0f %.1f (feet %.1f, way's %.1f) v %.0f %.0f %.0f fwd %.0f yaw %.0f btn%s%s%s miss %d f2 %.0f max %.0f vm %.2f",
			id, i, w, n, t, k, ground, (pev(id, pev_flags) & FL_DUCKING) != 0, me[0], me[1], me[2], me[2] - ((pev(id, pev_flags) & FL_DUCKING) ? 18.0 : 36.0),
			sb_rp_feet(i, w), v[0], v[1], v[2], fwd, va[1], (buttons & IN_JUMP) ? " J" : "", (buttons & IN_DUCK) ? " D" : "", (buttons & IN_FORWARD) ? " F" : "", g_RpMiss[id],
			Float:pev(id, pev_fuser2), Float:pev(id, pev_maxspeed), get_pdata_float(id, 108, 5))
	}
}

// Each frame of one on a way in: through it, off it (missed, stopped), or on (its keys do the rest)
sb_replay_frame(id)
{
	new i = g_RpBase[id], n = g_SbPN[i], Float:me[3], Float:now = get_gametime()
	pev(id, pev_origin, me)
	new w = min(g_RpW[id], n - 1), bool:ground = (pev(id, pev_flags) & FL_ONGROUND) != 0, bool:human = get_user_team(id) == USER_HUMAN
	new what[24]
	// (put back at a spawn in a tick - killed, and back at once: Base Builder's zombies)
	if (n >= 2 && dist2d(me, g_SbP[i][w]) > 300.0 && dist2d(me, g_SbP[i][0]) > 300.0)
	{
		dbg("%d: way in, slot %d: killed at step %d of %d%s", id, g_RpSlot[id], w, n, get_user_team(id) == USER_ZOMBIE ? " (zombie)" : "")
		g_RpKilled[g_RpSlot[id]][get_user_team(id) == USER_ZOMBIE ? 0 : 1]++
		sb_replay_off(id)
		return
	}
	// (in: in the base's box and on the level the way ends on - a builder on a tower's last step, under its top, was "in"
	// and stood where the next ones jumped to)
	new Float:feet = me[2] - ((pev(id, pev_flags) & FL_DUCKING) ? 18.0 : 36.0)
	new bool:there = n >= 2 && (sb_in(i, me) || dist2d(me, g_SbP[i][n - 1]) < 48.0) && floatabs(feet - sb_rp_feet(i, n - 1)) < 24.0
	if (n < 2)
		copy(what, charsmax(what), "no way")
	else if (ground && (w >= n - 2 || (w > n * 2 / 3 && there)))
		copy(what, charsmax(what), there ? "in" : "through, not in")
	else if (ground && g_RpJumpW[id] >= 0 && now - g_RpAirAt[id] > 0.3)
	{
		// (down off it: below where the way is at the furthest it got, or well off to one side)
		new Float:off = 9999.0
		for (new k = w; k < n && k <= w + 12; k++)
			off = floatmin(off, sb_rp_d(me, g_SbP[i][k]))
		if (sb_rp_feet(i, w) - (me[2] - ((pev(id, pev_flags) & FL_DUCKING) ? 18.0 : 36.0)) > 24.0 || off > 48.0)
		{
			// (come down on a lower step of the way, on its line - a hop that carried past one tread into the next one's
			// riser and back onto the first: on from there, as a player goes on up from the step he's on, not "missed")
			new back = -1
			for (new k = w; k >= 0 && k >= w - 24; k--)
				if ((g_SbPF[i][k] & 2) && sb_rp_d(me, g_SbP[i][k]) < 24.0 && floatabs(sb_rp_feet(i, k) - feet) < 10.0)
				{
					back = k
					break
				}
			if (back >= 0 && g_RpMiss[id] < 0 && g_RpResync[id] < 3)
			{
				g_RpResync[id]++
				g_RpW[id] = back
				g_RpWAt[id] = now
				g_RpJumpW[id] = -1
				return
			}
			copy(what, charsmax(what), g_RpMiss[id] >= 0 ? "missed (fumbled)" : "missed")
			// (debug 2, a tower: where it came down - inside a block's box? and what a hull there says)
			if (i == TW_I && get_pcvar_num(g_pDebug) >= 2)
			{
				new Float:f, inBox = -1, Float:lo[3], Float:hi[3]
				engfunc(EngFunc_TraceHull, me, me, IGNORE_MONSTERS, (pev(id, pev_flags) & FL_DUCKING) ? HULL_HEAD : HULL_HUMAN, id, 0)
				new ss = get_tr2(0, TR_StartSolid), hit = get_tr2(0, TR_pHit)
				get_tr2(0, TR_flFraction, f)
				for (new t = 0; t < g_SbBN[i] && inBox < 0; t++)
				{
					new b = g_SbB[g_RpSlot[id]][t]
					if (b < 0 || !pev_valid(g_BEnt[b]))
						continue
					pev(g_BEnt[b], pev_absmin, lo)
					pev(g_BEnt[b], pev_absmax, hi)
					if (me[0] > lo[0] && me[0] < hi[0] && me[1] > lo[1] && me[1] < hi[1] && feet + 1.0 > lo[2] && feet + 1.0 < hi[2])
						inBox = t
				}
				dbg("%d: came down at %.0f %.0f feet %.0f: its feet in tower block %d's box%s; its hull there in something %d (%d), ground %d", id, me[0], me[1], feet, inBox,
					inBox >= 0 ? " (THROUGH it)" : "", ss, hit, pev(id, pev_groundentity))
			}
		}
	}
	if (!what[0] && g_RpBalk[id])
		copy(what, charsmax(what), "balked (fumbled)")
	if (!what[0] && (now - g_RpWAt[id] > 1.5 || now - g_RpAt[id] > n * SB_STEP * 2.5 + 4.0))
		copy(what, charsmax(what), "stopped")
	if (!what[0])
		return
	new bool:in = equal(what, "in") != 0
	dbg("%d: way in, slot %d: %s at step %d of %d, at %.0f %.0f %.0f%s%s%s%s", id, g_RpSlot[id], what, w, n, me[0], me[1], me[2],
		human ? "" : " (zombie)", i == TW_B ? " (boosted)" : i == TW_I ? " (tower stair)" : "", human || i != TW_I ? "" : g_RpContested[id] == 2 ? " contested" : g_RpContested[id] == 1 ? " contested (an opening)" : " uncontested",
		i == TW_I && g_RpBroken[id] ? " (BROKEN: blocks gone)" : "")
	if (in)
	{
		g_RpDone[g_RpSlot[id]][human ? 1 : 0]++
		// (a tower's top: its own spot there, tw_hold - the mesh has no floor up there, and a route to a spot "in" walked
		// builders off its edge in the prep, where nothing put them back any more)
		if (human && i != TW_I)
			clear_landing(id)
		// (on a tower's top, off the stair's head at once - on to where the way ends on the top, by its keys, then its spot:
		// one stood where it came up and the next, a crouch-jump under him, couldn't get over the edge past him. Not toward
		// the top's middle: a top a block short has a hole there, and builders walked into it)
		if (human && i == TW_I)
		{
			botnav_stop(id)
			// (and the brain's goal from before the climb let go of: its defend spot below walked it off the edge)
			server_cmd("ls_mode goal_clear %d", id)
			// (to its own spot on the top, one with floor under it: a top a block short has a hole, and the way's end
			// walked them into it)
			// (no spot: on to where the way ends, at least off the stair's head - the next one up was stopped under it)
			if (!tw_cell_spot(id, me, g_RpBackTo[id]))
				vec_copy(g_SbP[i][n - 1], g_RpBackTo[id])
			g_RpBackUntil[id] = now + 1.2
		}
		// (up on its level at the way's end but at the edge of the base's box: on to where the way ends, by its keys, before
		// anything sends it round again)
		else if (human && !sb_in(i, me))
		{
			vec_copy(g_SbP[i][n - 1], g_RpBackTo[id])
			g_RpBackUntil[id] = now + 1.0
			botnav_stop(id)
		}
	}
	else if (human)
		g_RpFails[id]++
	// (missed or stopped on it: back to where it starts, out of the way of the next one - as a person walks back for another go)
	if (!in && n >= 2 && equal(what, "through, not in") == 0)
	{
		if (human)
			vec_copy(g_SbP[i][0], g_RpBackTo[id])
		else
			sb_wait_spot(id, i, g_RpBackTo[id])
		g_RpBackUntil[id] = now + 1.5
		botnav_stop(id)
	}
	sb_replay_off(id)
}

// Where in base k to stand so the others get in: on its floor, clear of where the way in comes down
// and of the rest (false: nowhere better than here)
bool:room_spot(id, k, Float:spot[3])
{
	new s = g_BotBase[id], Float:land[3], Float:p[3], Float:q[3], Float:best = -1.0, Float:f, Float:me[3]
	pev(id, pev_origin, me)
	new bool:there = base_in(k, me) || (g_Kept[id] && on_floor(k, me, 40.0))
	// (the way in's last stretch, where the ones after it come in: the way's last half second, or a plain door's lane)
	new Float:lane[3]
	if (sb_shown(k))
	{
		vec_copy(g_SbP[sb_idx(s)][g_SbPN[sb_idx(s)] - 1], land)
		vec_copy(g_SbP[sb_idx(s)][max(0, g_SbPN[sb_idx(s)] - 10)], lane)
	}
	else
	{
		op_point(g_DoorOp[s], door_mid(), 56.0, land)
		op_point(g_DoorOp[s], door_mid(), -8.0, lane)
	}
	new Float:bestTry = -1.0, Float:tryAt[3]
	for (new t = 0; t < 80; t++)
	{
		if (sb_is(k))
			sb_spot(k, p)
		else if (g_Plot[k])
		{
			// (a plot - a patch of open floor walled round: anywhere on it, at the height it stands at)
			if (g_PlotHi[k][0] - g_PlotLo[k][0] < 40.0 || g_PlotHi[k][1] - g_PlotLo[k][1] < 40.0)
				return false
			p[0] = random_float(g_PlotLo[k][0] + 20.0, g_PlotHi[k][0] - 20.0)
			p[1] = random_float(g_PlotLo[k][1] + 20.0, g_PlotHi[k][1] - 20.0)
			p[2] = feet_of(id) + 8.0
		}
		else
		{
			if (g_RegN[k] <= 0)
				return false
			// (a narrow area's middle line as well: aztec's base floor is all strips under 34 wide, and with none of them
			// a spot it found none - each one in waited where it came down, the next landed in it)
			new a = g_Reg[k][random(g_RegN[k])]
			p[0] = g_X1[a] - g_X0[a] < 32.0 ? (g_X0[a] + g_X1[a]) * 0.5 : random_float(g_X0[a] + 16.0, g_X1[a] - 16.0)
			p[1] = g_Y1[a] - g_Y0[a] < 32.0 ? (g_Y0[a] + g_Y1[a]) * 0.5 : random_float(g_Y0[a] + 16.0, g_Y1[a] - 16.0)
			p[2] = g_Z[a] + 8.0
		}
		vec_copy(p, q)
		q[2] += 34.0
		if (!sf_hull(q, q, f, HULL_HUMAN))
		{
			g_RsWhy[0]++
			continue
		}
		// (one it walks to straight from where it is, inside: the mesh's way to a spot in a base it's in can go out
		// round the walls and in again - over a hard door that's out for good)
		if (there && !walk_straight(me, q))
		{
			g_RsWhy[1]++
			continue
		}
		// (and in the base as the prep and the release see it: a spot of a region's box over the next area along was
		// "out" a second after the bot got there, on aztec, and sent it round over the hard door again)
		if (!base_in(k, q))
		{
			g_RsWhy[2]++
			continue
		}
		// (clear of the way in's last stretch, of the others' spots and of where they stand - a player's room from each:
		// they're solid to each other, as people are, and one stood where the next came in held the rest outside)
		new Float:v = floatmin(140.0, sb_seg_dist2(p, lane, land)), Float:o3[3]
		for (new o = 1; o <= MaxClients; o++)
			if (o != id && is_user_alive(o) && (!human_bot(o) || g_BotBase[o] == s))
			{
				pev(o, pev_origin, o3)
				if (human_bot(o) && g_Kept[o])
					v = floatmin(v, dist2d(p, g_Post[o]))
				v = floatmin(v, dist2d(p, o3))
			}
		if (v > bestTry && (!there || walk_straight(me, q)))
		{
			bestTry = v
			vec_copy(p, tryAt)
		}
		if (v < 34.0)
			continue
		v *= 2.0
		// (and gm_botnav's way there stays in the base: at the prep every base's floor is walled for its routes, so from
		// inside one a route went out round the walls - over the hard door, and out for good)
		if (v > best && there && !route_in(k, me, q))
			g_RsWhy[3]++
		else if (v > best)
		{
			best = v
			vec_copy(p, spot)
		}
	}
	// (no spot with a player's room: the roomiest it saw, off the way in at least - a full base is packed, not blocked)
	if (best <= 0.0 && bestTry >= 20.0)
	{
		vec_copy(tryAt, spot)
		return true
	}
	return best > 0.0
}

// How far p is from the stretch a-b, along the ground (any height)
Float:sb_seg_dist2(const Float:p[3], const Float:a[3], const Float:b[3])
{
	new Float:dx = b[0] - a[0], Float:dy = b[1] - a[1], Float:l = dx * dx + dy * dy
	new Float:t = l > 1.0 ? floatclamp(((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / l, 0.0, 1.0) : 0.0
	new Float:x = a[0] + dx * t - p[0], Float:y = a[1] + dy * t - p[1]
	return floatsqroot(x * x + y * y)
}

// Whether gm_botnav's route from a to b, both in base k, keeps in it
bool:route_in(k, const Float:a[3], const Float:b[3])
{
	new Float:pts[16 * 3], Float:x[3], Float:y[3]
	vec_copy(a, x)
	vec_copy(b, y)
	new n = botnav_route(x, y, pts, 16)
	if (n <= 0)
		return false
	for (new i = 0; i < n; i++)
	{
		x[0] = pts[i * 3]
		x[1] = pts[i * 3 + 1]
		x[2] = pts[i * 3 + 2] + 8.0
		if (!base_in(k, x))
			return false
	}
	return true
}

// A player's box walks from a straight to b (origins), on the level or up a step on the way
bool:walk_straight(const Float:a[3], const Float:b[3])
{
	new Float:x[3], Float:y[3], Float:f
	// (on the same floor: a spot up on a sill or a wall's top isn't walked to)
	if (floatabs(a[2] - b[2]) > 24.0)
		return false
	for (new up = 0; up < 2; up++)
	{
		vec_copy(a, x)
		vec_copy(b, y)
		x[2] = y[2] = floatmax(a[2], b[2]) + (up ? 18.0 : 1.0)
		if (sf_hull(x, y, f, HULL_HUMAN) && f >= 0.99)
			return true
	}
	return false
}

// In: off the landing at once
clear_landing(id)
{
	new Float:spot[3]
	g_S = g_BotBase[id]
	g_Kept[id] = true
	if (!room_spot(id, g_Act[g_S], spot))
	{
		// (a step aside from the landing, at least, for the ones after it)
		new Float:me[3], Float:land[3], k = g_Act[g_S]
		pev(id, pev_origin, me)
		if (sb_shown(k))
			vec_copy(g_SbP[sb_idx(g_S)][g_SbPN[sb_idx(g_S)] - 1], land)
		else
			vec_copy(me, land)
		if (!step_aside_spot(id, k, me, land, spot))
		{
			dbg("%d: in, nowhere to walk to inside without going out: waits where it landed", id)
			return
		}
	}
	vec_copy(spot, g_Post[id])
	botnav_path_to(id, spot)
	g_Aside[id] = get_gametime() + 2.5
}

// ---- a person building alongside ---------------------------------------------------------------
// Bots never move a person's blocks (Base Builder's own rule, and pick_job's), never put one where a
// person's block is (person_block_in), move their base away when a person builds on it (person_watch),
// and help a person close theirs when asked: say /helpbase from inside it. The base is felt out from
// there; its first way out stays the door, the rest are walled up by the bots of the nearest camp

// A person's block in that box
bool:person_block_in(const Float:lo[3], const Float:hi[3])
{
	new ent = -1, Float:a[3], Float:b[3]
	while ((ent = engfunc(EngFunc_FindEntityByString, ent, "classname", "func_wall")) > 0)
	{
		new p = pev(ent, pev_iuser1)
		if (p < 1 || p > MaxClients || !is_user_connected(p) || is_user_bot(p) || !is_block(ent))
			continue
		pev(ent, pev_absmin, a)
		pev(ent, pev_absmax, b)
		if (a[0] < hi[0] - 2.0 && b[0] > lo[0] + 2.0 && a[1] < hi[1] - 2.0 && b[1] > lo[1] + 2.0 && a[2] < hi[2] - 2.0 && b[2] > lo[2] + 2.0)
			return true
	}
	return false
}

// How many of people's blocks are put in by candidate base k (its floor, or round its middle)
person_blocks_at(k)
{
	new ent = -1, n, Float:c[3], Float:lo[3], Float:hi[3]
	while ((ent = engfunc(EngFunc_FindEntityByString, ent, "classname", "func_wall")) > 0)
	{
		new p = pev(ent, pev_iuser1)
		if (p < 1 || p > MaxClients || !is_user_connected(p) || is_user_bot(p) || !is_block(ent) || pev(ent, pev_iuser3))
			continue
		pev(ent, pev_absmin, lo)
		pev(ent, pev_absmax, hi)
		for (new j = 0; j < 3; j++)
			c[j] = (lo[j] + hi[j]) * 0.5
		if (floatabs(c[2] - g_Center[k][2]) < 150.0 && (dist2d(c, g_Center[k]) < 200.0 || on_floor(k, c, 64.0)))
			n++
	}
	return n
}

// A person building where a camp of bots is: that camp goes to another place while there's time
person_watch()
{
	new Float:now = get_gametime()
	if (!g_Building || g_BuildEnd - now < 35.0)
		return
	for (new s = 0; s < g_ActN; s++)
	{
		new k = g_Act[s]
		if (sb_is(k) || k == HELPK || g_PersonSeen[s] || person_blocks_at(k) < 2)
			continue
		g_PersonSeen[s] = true
		new best = -1
		for (new j = 0; j < g_CandN; j++)
		{
			if (act_has(j) || g_CandBad[j] || person_blocks_at(j))
				continue
			new bool:near
			for (new o = 0; o < g_ActN; o++)
				if (o != s && get_distance_f(g_Center[j], g_Center[g_Act[o]]) < 350.0)
					near = true
			if (near)
				continue
			// (one whose hard door goes first)
			if (best < 0 || g_CandScore[j] + (no_hd(j) ? 1000.0 : 0.0) < g_CandScore[best] + (no_hd(best) ? 1000.0 : 0.0))
				best = j
		}
		log_amx("[botbuild] a person is building at base %d: %s", k, best < 0 ? "nowhere else to go, the bots keep off their blocks" : fmt("its bots go to base %d", best))
		if (best < 0)
			continue
		move_camp(s, best)
	}
}

// Camp s's bots off to base k, whatever they were doing
move_camp(s, k)
{
	for (new id = 1; id <= MaxClients; id++)
	{
		if (!human_bot(id) || g_BotBase[id] != s)
			continue
		g_S = s
		drop_stray(id)
		if (g_TBlk[id] >= 0 || g_TOp[id] >= 0)
			give_up(id, false)
		g_Task[id] = T_NONE
		g_NextJob[id] = get_gametime() + random_float(0.3, 1.5)
	}
	g_Act[s] = k
	g_S = s
	start_slot()
	g_Reached[s] = false
}

// (Base Builder's chat: /helpbase)
public sb_help_cf(id)
{
	sb_help(id)
	return 1
}

public cmd_helpbase(id)
{
	sb_help(id)
	return PLUGIN_HANDLED
}

sb_help(id)
{
	if (id == g_TestPerson)
		log_amx("[botbuild] %n asks for help with their base", id)
	if (!is_user_alive(id) || (is_user_bot(id) && id != g_TestPerson) || get_user_team(id) != USER_HUMAN || !g_Building || g_BuildEnd - get_gametime() < 25.0)
	{
		sb_say(id, "BBS_HELP_LATE")
		return
	}
	if (!g_ActN)
	{
		sb_say(id, "BBS_HELP_NONE")
		return
	}
	if (g_SfKind != SF_IDLE)
	{
		sb_say(id, "BBS_LATER")
		return
	}
	new Float:at[3]
	pev(id, pev_origin, at)
	at[2] = feet_of(id)
	if (help_at(id, at))
		sb_say(id, "BBS_HELP_LOOK")
	else
		sb_say(id, "BBS_HELP_INSIDE")
}

// Feeling out the base round that spot, for help with it (false: not from there)
bool:help_at(id, const Float:at[3])
{
	// what it's made of: their blocks, and anyone's near
	new Float:c[3]
	g_SfBoxN = 0
	new ent = -1
	while ((ent = engfunc(EngFunc_FindEntityByString, ent, "classname", "func_wall")) > 0 && g_SfBoxN < SB_BLK)
	{
		if (!is_block(ent) || !pev(ent, pev_iuser1) || pev(ent, pev_iuser3))
			continue
		pev(ent, pev_absmin, g_SfBLo[g_SfBoxN])
		pev(ent, pev_absmax, g_SfBHi[g_SfBoxN])
		for (new j = 0; j < 3; j++)
			c[j] = (g_SfBLo[g_SfBoxN][j] + g_SfBHi[g_SfBoxN][j]) * 0.5
		if (dist2d(c, at) < 400.0 && floatabs(c[2] - at[2]) < 200.0)
			g_SfBoxN++
	}
	g_SfOpN = g_SfOp0 = 0
	g_SfWho = id
	g_SfMark = false
	g_SfKind = SF_HELP
	if (!sf_start(at))
	{
		g_SfKind = SF_IDLE
		return false
	}
	return true
}

// Their base felt out: its ways out (the first stays their door) are the bots' to wall up
help_found(bool:closed)
{
	new id = g_SfWho
	if ((id && !is_user_alive(id)) || !g_Building)
		return
	if (g_SfOpN <= 1)
	{
		if (id)
			sb_say(id, closed ? "BBS_HELP_SHUT" : "BBS_HELP_INSIDE")
		log_amx("[botbuild] help with a base: %s", closed ? "it's closed already" : "no way out found but the door")
		return
	}
	// the camp nearest them
	new s = 0, Float:near = 99999.0
	for (new q = 0; q < g_ActN; q++)
	{
		new Float:d = get_distance_f(g_Center[g_Act[q]], g_SfFrom)
		if (d < near)
		{
			near = d
			s = q
		}
	}
	new k = HELPK
	// (its floor: as far as it was felt out)
	g_PlotLo[k][0] = g_PlotLo[k][1] = 99999.0
	g_PlotHi[k][0] = g_PlotHi[k][1] = -99999.0
	for (new p = 0; p < g_SfN; p++)
		for (new j = 0; j < 2; j++)
		{
			g_PlotLo[k][j] = floatmin(g_PlotLo[k][j], g_SfP[p][j] - 16.0)
			g_PlotHi[k][j] = floatmax(g_PlotHi[k][j], g_SfP[p][j] + 16.0)
		}
	vec_copy(g_SfFrom, g_Center[k])
	g_Plot[k] = true
	g_RegN[k] = 0
	g_CandSpot[k] = 0
	g_OpN[k] = g_OpN0[k] = 0
	for (new id2 = 1; id2 <= MaxClients; id2++)
	{
		if (!human_bot(id2) || g_BotBase[id2] != s)
			continue
		g_S = s
		drop_stray(id2)
		if (g_TBlk[id2] >= 0 || g_TOp[id2] >= 0)
			give_up(id2, false)
		g_Task[id2] = T_NONE
	}
	g_Act[s] = k
	g_S = s
	for (new o = 0; o < min(g_SfOpN, MAX_OPEN); o++)
	{
		new n = sb_opening(k, g_SfOp[o], g_SfAx[o], g_SfDir[o], floatmax(g_SfHalf[o], 24.0), true)
		g_OpOutD[k][n] = o == 0 ? 0.0 : 1000.0
		if (o == 0)
			for (new c = 0; c < g_Cells[s][n]; c++)
				g_H[s][n][c] = -1.0
	}
	g_OpN0[k] = g_OpN[k]
	g_DoorOp[s] = 0
	g_DoorBots[s] = 0
	g_BreachUntil[s] = 0.0
	arrayset(g_InnerOf[s], -1, MAX_OPEN)
	hd_reset(s)
	log_amx("[botbuild] a person asked for help: camp %d walls up %d way(s) out of their base, their door kept", s, g_SfOpN - 1)
	if (id)
		sb_say(id, "BBS_HELP_COMING", g_SfOpN - 1)
}

// ---- the bots' own bases: a hard door --------------------------------------------------------------
// As people build: not a gap to walk through but a sill too high to just jump (56: a player jumps 45,
// crouching in the air 63) with a block over it, a little further out, that leaves a crouching
// player's height. Two blocks, the build's last half minute. The builders get in as over a way someone
// showed, so do the zombie bots - one at a time, seldom

#define SILL 56.0
#define SLOT 45.0
// (a crawl door: the lid's underside over the floor - a crouching player is 36, people leave a few more)
#define CRAWL_LID 46.0
new bool:g_HdTried[MAX_ACT], bool:g_HdLid[MAX_ACT], Float:g_HdTop[MAX_ACT], Float:g_HdCeil[MAX_ACT], Float:g_HdFloor[MAX_ACT]
new const DK_NAME[][] = { "a hard door", "a plain door", "a crawl door", "a jump door", "a tower" }

// The way in a base gets this round: drawn by gm_botbuild_doors' weights (plain, hard, crawl, jump)
door_draw(bool:tower = false)
{
	new txt[48], w[5], arg[8], at = 0, sum
	get_pcvar_string(g_pDoors, txt, charsmax(txt))
	trim(txt)
	// (mixed: crawl and plain doors' rounds went to the zombies more often than hard doors' - 5 of 17 and 2 of 8 for the
	// builders on aztec and street, the hard door 12 of 19 - so fewer plain gaps than people make)
	// (the fifth: a tower instead of walls - drawn as the base is picked, tw_plan; a base that can't have one draws again
	// among the doors)
	static const NAMED[][] = { "mixed", "plain", "hard", "crawl", "jump", "tower" }
	static const NAMEDW[][] = { "10 40 25 15 10", "100 0 0 0 0", "0 100 0 0 0", "0 0 100 0 0", "0 0 0 100 0", "0 0 0 0 100" }
	new bool:mixed = equali(txt, "mixed") != 0
	for (new k = 0; k < sizeof NAMED; k++)
		if (equali(txt, NAMED[k]))
			copy(txt, charsmax(txt), NAMEDW[k])
	for (new k = 0; k < 5; k++)
	{
		at = at >= 0 ? argparse(txt, at, arg, charsmax(arg)) : -1
		w[k] = at >= 0 ? max(0, str_to_num(arg)) : 0
	}
	if (!tower)
		w[4] = 0
	// (mixed goes with the map's balance, with the balance on: where the builders win most rounds more plain gaps and fewer
	// hard doors, where the zombies do the other way and fewer crawl doors - the bases that fell most often: builders won
	// 2 of 11 crawl-door rounds on aztec, 0 of 8 on street, and inferno's builders 17 rounds in 24 with the damage at its
	// floor)
	if (mixed && get_pcvar_num(g_pAdapt))
	{
		new Float:f = floatclamp((g_AdRate - 0.5) / 0.25, -1.0, 1.0)
		// (and with the bots' damage near its top - the balance nearly out of room to help the builders - as when the
		// zombies win most: aztec and street ran at 4.7-5 of 6 with the doors drawn)
		new Float:dmg = get_cvar_float("bb_bot_damage")
		if (dmg > 4.5)
			f = floatmin(f, -floatclamp(dmg - 4.5, 0.0, 1.0))
		w[0] = floatround(w[0] * floatmax(0.0, 1.0 + 2.0 * f))
		w[1] = floatround(w[1] * (1.0 - 0.5 * f))
		w[4] = floatround(w[4] * (1.0 - 0.5 * f))
		if (f < 0.0)
			w[2] = floatround(w[2] * floatmax(0.25, 1.0 + f))
	}
	for (new k = 0; k < 5; k++)
		sum += w[k]
	if (sum <= 0)
		return DK_HARD
	new r = random(sum)
	static const KIND[] = { DK_PLAIN, DK_HARD, DK_CRAWL, DK_JUMP, DK_TOWER }
	for (new k = 0; k < 5; k++)
	{
		if (r < w[k])
			return KIND[k]
		r -= w[k]
	}
	return DK_HARD
}

hd_reset(s)
{
	new i = SB_MAX + s
	g_SbPN[i] = g_SbBN[i] = g_SbWayN[i] = 0
	g_HdTried[s] = false
	g_SbLooks[s] = 0
	g_PersonSeen[s] = false
	for (new t = 0; t < 2; t++)
	{
		g_SbState[s][t] = I_TODO
		g_SbTries[s][t] = 0
		g_SbB[s][t] = -1
		g_SbCopy[s][t] = false
	}
}

// The floor under a spot across the door of slot g_S's base (false none near)
bool:hd_floor(Float:across, Float:out[3])
{
	new o = g_DoorOp[g_S], Float:q[3], Float:f
	op_point(o, door_mid(), across, out)
	out[2] += 40.0
	vec_copy(out, q)
	q[2] -= 110.0
	if (!sf_hull(out, q, f) || f >= 1.0)
		return false
	out[2] = out[2] - 110.0 * f - 18.0
	return true
}

// The two blocks, and where they go
hd_plan(s)
{
	new o = g_DoorOp[s], i = SB_MAX + s
	new Float:out[3], Float:in[3], Float:p[3], Float:q[3], Float:f
	g_HdTried[s] = true
	if (!hd_floor(-76.0, out) || !hd_floor(48.0, in) || floatabs(in[2] - out[2]) > 24.0)
	{
		dbg("hard door, slot %d: the floor isn't level at it (%.0f outside, %.0f in)", s, out[2], in[2])
		nohd_note(g_Act[s], false)
		return
	}
	// (the lowest there is over the way through, a doorway's arch)
	new Float:ceil = out[2] + 160.0
	for (new Float:ac = -40.0; ac <= 40.0; ac += 16.0)
	{
		op_point(o, door_mid(), ac, p)
		p[2] = out[2] + 38.0
		vec_copy(p, q)
		q[2] += 120.0
		if (sf_hull(p, q, f))
			ceil = floatmin(ceil, p[2] + 120.0 * f + 18.0)
	}
	g_HdFloor[s] = out[2]
	g_HdCeil[s] = ceil
	vec_copy(in, g_SbIn[i])
	vec_copy(out, g_SbWay[i][0])
	// (a crawl door: one block, its underside at crouch height, no sill - a doorway already lower than that is left plain)
	if (g_DoorKind[s] == DK_CRAWL)
	{
		if (ceil - out[2] < CRAWL_LID + 20.0)
		{
			dbg("crawl door, slot %d: the doorway's too low for a lid (%.0f)", s, ceil - out[2])
			g_DoorKind[s] = DK_PLAIN
			return
		}
		g_HdTop[s] = out[2]
		// (and a second lid further out: a tunnel two blocks deep. With one, a zombie crouched at its mouth was a
		// knife's reach from the builders inside - on aztec and street they were knifed before any zombie got in)
		if (hd_choose(s, 0))
		{
			g_SbBN[i] = 1
			if (hd_choose(s, 1))
				g_SbBN[i] = 2
		}
		return
	}
	new Float:top = floatmin(out[2] + SILL, ceil - 38.5), Float:room = ceil - top
	if (top < out[2] + 40.0)
	{
		dbg("hard door, slot %d: the ceiling's too low (%.0f)", s, ceil - out[2])
		nohd_note(g_Act[s], false)
		return
	}
	g_HdTop[s] = top
	if (hd_choose(s, 0))
	{
		g_SbBN[i] = 1
		// (a low ceiling is the second one; a jump door has none)
		if (room >= 60.0 && g_DoorKind[s] != DK_JUMP && hd_choose(s, 1))
			g_SbBN[i] = 2
	}
}

// The sill (t 0) or the lid (1): the handiest block for it, and where that goes (false none)
bool:hd_choose(s, t)
{
	new k = g_Act[s], o = g_DoorOp[s], i = SB_MAX + s, gap, use = -1
	for (new c = 0; c < g_Cells[s][o]; c++)
		if (g_H[s][o][c] < 0.0)
			gap++
	new al = g_OpAxis[k][o] == 0 ? 0 : 1, ac = 1 - al, Float:best = 99999.0
	new bool:crawl = g_DoorKind[s] == DK_CRAWL, Float:lidRoom = g_HdCeil[s] - (g_HdFloor[s] + CRAWL_LID)
	// (by the walk from the base to it, not the straight line: aztec's handiest-looking blocks were a 333 walk the fetcher
	// never finished in 18 s, twice a round, and the door was given up)
	new Float:from[3]
	vec_copy(g_Center[k], from)
	from[2] += 8.0
	botnav_flood(4, from)
	for (new b = 0; b < g_BN; b++)
	{
		if (b == g_SbB[s][1 - t] || !sb_free(b, 0) || g_BTried[b] >= 2 || g_BSize[b][al] < gap * CELL + 8.0 || g_BSize[b][al] > 320.0 || g_BSize[b][ac] > 96.0
			|| (t == 0 && !crawl && g_BSize[b][2] < 40.0) || (crawl && (g_BSize[b][2] < 20.0 || g_BSize[b][2] > lidRoom)))
			continue
		new Float:c[3]
		block_center(b, c)
		new Float:walk = botnav_flood_dist(4, botnav_area_at(c))
		if (walk < 0.0)
			continue

		new Float:v = walk + floatabs(c[2] - g_Center[k][2]) * 2.0 + floatabs(g_BSize[b][al] - 110.0) + g_BSize[b][ac] * 2.0
		// (a crawl door's lid: the taller the better - less of the gap over it left open)
		if (crawl)
			v -= g_BSize[b][2] * 2.0
		if (v < best)
		{
			best = v
			use = b
		}
	}
	if (use < 0)
	{
		dbg("%s, slot %d: no block for its %s", DK_NAME[g_DoorKind[s]][2], s, t || crawl ? "lid" : "sill")
		return false
	}
	new was = g_S, Float:at[3], Float:face = t ? g_SbSz[i][0][ac] : g_BSize[use][ac]
	g_S = s
	// (the sill stands out from the line, the lid a little further still)
	op_point(o, door_mid(), crawl && t ? -(face + g_BSize[use][ac] * 0.5) : t ? -(face + 12.0) + g_BSize[use][ac] * 0.5 : -face * 0.5, at)
	g_S = was
	at[2] = t ? g_HdTop[s] + SLOT + g_BSize[use][2] * 0.5 : g_HdTop[s] - g_BSize[use][2] * 0.5
	if (crawl)
		at[2] = g_HdFloor[s] + CRAWL_LID + g_BSize[use][2] * 0.5
	vec_copy(at, g_SbAt[i][t])
	vec_copy(g_BSize[use], g_SbSz[i][t])
	g_SbM[i][t] = sb_model(g_BEnt[use])
	g_SbS[i][t] = sb_shape(g_BEnt[use])
	g_SbB[s][t] = use
	return true
}

// The build starts: the hard doors' blocks kept back, or they're all in the walls by the time it's
// their turn
hd_reserve()
{
	if (!get_pcvar_num(g_pHard))
		return
	new was = g_S
	blocks_off()
	for (g_S = 0; g_S < g_ActN; g_S++)
	{
		g_DoorKind[g_S] = DK_HARD
		if (sb_is(g_Act[g_S]) || g_Act[g_S] == HELPK || g_DoorOp[g_S] < 0)
			continue
		g_DoorKind[g_S] = door_draw()
		if (g_DoorKind[g_S] == DK_TOWER)
			g_DoorKind[g_S] = DK_HARD
		log_amx("[botbuild] base %d this round: %s", g_Act[g_S], DK_NAME[g_DoorKind[g_S]])
		if (g_DoorKind[g_S] == DK_PLAIN)
			continue
		hd_plan(g_S)
		for (new t = 0; t < g_SbBN[SB_MAX + g_S]; t++)
		{
			g_BState[g_SbB[g_S][t]] = B_TAKEN
			g_BBy[g_SbB[g_S][t]] = 0
		}
	}
	blocks_on()
	g_S = was
}

// Whether it's time for slot g_S's hard door, with something left of it to do
bool:hd_due(Float:now)
{
	new s = g_S, k = g_Act[s], i = SB_MAX + s, Float:left = g_BuildEnd - now
	// (from 75 s before the build's end: the door is part of the base, fetched with time to spare - at 52 s a far block's
	// one try took the time a second one needed)
	if (!get_pcvar_num(g_pHard) || k < 0 || sb_is(k) || k == HELPK || g_DoorOp[s] < 0 || left < 9.0 || left > 75.0 || g_DoorKind[s] == DK_PLAIN)
		return false
	if (!g_HdTried[s])
		return true
	// (its sill still not in with 20 s of the build left and nobody bringing it: the door's left plain, now, and the
	// builders go in by it - as players drop a door they've no block for, not fetch a far one to the end and leave it
	// out of the door for the prep. aztec: "its blocks didn't get there", and the builders were still outside it)
	if (left < 20.0 && g_SbBN[i] > 0 && !sb_placed(s, 0) && !sb_who(s, 0))
	{
		new why[96]
		formatex(why, charsmax(why), g_SbTries[s][0] >= 9 ? "no block for its sill within a walk" : "its sill not in with 20 s left after %d fetch(es)", g_SbTries[s][0])
		hd_give_up(s, why)
		return false
	}
	// (test: gm_botbuild_test_giveup 1 - every door given up 60 s before the build's end, whoever's bringing its blocks)
	if (get_cvar_num("gm_botbuild_test_giveup") && left < 60.0 && g_SbBN[i] > 0)
	{
		hd_give_up(s, "the give-up test")
		return false
	}
	for (new t = 0; t < g_SbBN[i]; t++)
		if (!sb_placed(s, t) && !sb_who(s, t) && g_SbTries[s][t] < 2)
			return true
	return false
}

// A hard, jump or crawl door given up in the build: its blocks home again, a plain doorway
hd_give_up(s, const why[])
{
	new i = SB_MAX + s
	// (anyone bringing one of its blocks lets it go: there's no place for it now)
	for (new id = 1; id <= MaxClients; id++)
		if (human_bot(id) && g_BotBase[id] == s && g_TOp[id] < 0 && g_TBlk[id] >= 0 && g_Task[id] >= T_FETCH && g_Task[id] <= T_PLACE)
			give_up(id, false)
	hd_home(s, 1)
	hd_home(s, 0)
	g_SbBN[i] = 0
	g_SbPN[i] = 0
	g_HdLid[s] = false
	log_amx("[botbuild] base %d: its %s given up in the build (%s), a plain door", g_Act[s], DK_NAME[g_DoorKind[s]][2], why)
	g_DoorKind[s] = DK_PLAIN
}

// pick_job's part: one of the two blocks of its base's hard door (false: the walls)
bool:hd_pick(id, Float:now)
{
	new s = g_S, i = SB_MAX + s
	if (!hd_due(now))
		return false
	if (!g_HdTried[s])
	{
		blocks_off()
		hd_plan(s)
		blocks_on()
	}
	for (new t = 0; t < g_SbBN[i]; t++)
	{
		if (sb_placed(s, t) || sb_who(s, t) || g_SbTries[s][t] >= 2)
			continue
		if (g_SbB[s][t] >= 0 && g_BState[g_SbB[s][t]] == B_TAKEN && !g_BBy[g_SbB[s][t]])
			g_BState[g_SbB[s][t]] = B_FREE
		// (a fetch of it that came to nothing: not that block again - the next handiest, as a player grabs another)
		if (g_SbTries[s][t] >= 1 && g_SbB[s][t] >= 0)
		{
			g_BTried[g_SbB[s][t]] = 9
			if (!hd_choose(s, t))
			{
				g_SbTries[s][t] = 9
				continue
			}
		}
		// (somebody's, or out of reach: another. The lid's place goes by the sill's)
		if (!sb_free(g_SbB[s][t], id) && !hd_choose(s, t))
		{
			g_SbTries[s][t] = 9
			continue
		}
		new b = g_SbB[s][t]
		new Float:me[3]
		pev(id, pev_origin, me)
		g_SbTries[s][t]++
		g_SbItem[id] = t
		g_SbReapp[id] = 0
		g_BState[b] = B_TAKEN
		g_BBy[b] = id
		g_TBlk[id] = b
		g_TOp[id] = -1
		g_Task[id] = T_FETCH
		g_TAt[id] = now
		g_TUntil[id] = now + 18.0
		g_Retry[id] = 0
		g_TLeg[id] = 0
		g_Stat[ST_TRIP]++
		// (where it's seen from, on this bot's side)
		pev(id, pev_origin, me)
		ensure_spot(b)
		fetch_seen(b, me)
		go_to(id, g_BFetch[b])
		dbg("%d: hard door, slot %d: fetch block %d for its %s, %.0f s left", id, s, g_BEnt[b], t ? "lid" : "sill", g_BuildEnd - now)
		return true
	}
	return false
}

// A zombie bot on top of a hard door's sill that didn't get there on its try (a try that missed or
// was held up half way, standing on another zombie): off it, outwards. From the sill it only had to
// crouch under the lid - on street most zombies in over the door had no try that got them in, so the
// tries the balance sets weren't what let zombies in
// Slot s's base has its hard door's sill in place
bool:hd_built(s)
{
	return s >= 0 && s < g_ActN && g_SbBN[SB_MAX + s] > 0 && sb_idx(s) == SB_MAX + s && sb_placed(s, 0)
}

// A bot on a built hard door's sill in the fight: a zombie with no try running is pushed back out (it can't
// crouch-walk under the lid past the tries lever), a builder back in (on the sill it stood in the slot, head
// and chest over the wall's line, and the zombies outside knifed it from below: castle's second camp lost
// builders there 25 times in 48 rounds before any zombie got in)
hd_off_sill(id, Float:now, bool:builder = false)
{
	if (g_RpBase[id] >= 0)
		return
	new Float:me[3]
	pev(id, pev_origin, me)
	for (new s = 0; s < g_ActN; s++)
	{
		new i = SB_MAX + s
		if (sb_is(g_Act[s]) || g_Act[s] == HELPK || !g_SbBN[i] || sb_idx(s) != i || !g_SbPN[i])
			continue
		// (a crawl door: a builder under its lid - in the doorway, out past the wall's line - back in. One standing
		// there can't get under the lid and is knifed from outside; it dies, its blocks go with it, and the zombies
		// walked in through the holes: aztec, 9 of 11 builders killed before any zombie got in stood there)
		if (g_DoorKind[s] == DK_CRAWL)
		{
			if (!builder || !sb_placed(s, 0) || floatabs(me[0] - g_SbAt[i][0][0]) > g_SbSz[i][0][0] * 0.5 + 20.0
				|| floatabs(me[1] - g_SbAt[i][0][1]) > g_SbSz[i][0][1] * 0.5 + 20.0 || me[2] > g_SbAt[i][0][2] + 20.0)
				continue
			hd_push(id, i, now, true, s)
			return
		}
		new Float:top = g_SbAt[i][0][2] + g_SbSz[i][0][2] * 0.5
		if (floatabs(me[0] - g_SbAt[i][0][0]) > g_SbSz[i][0][0] * 0.5 + 16.0 || floatabs(me[1] - g_SbAt[i][0][1]) > g_SbSz[i][0][1] * 0.5 + 16.0
			|| me[2] < top + 8.0 || me[2] > top + 80.0 || !sb_placed(s, 0))
			continue
		// (a builder: only when it's the sill it stands on - a base whose floor inside is level with the sill's
		// top had builders "on it" standing on their own floor)
		if (builder)
		{
			new Float:dn[3], sill = g_SbB[s][0]
			vec_copy(me, dn)
			dn[2] -= 48.0
			engfunc(EngFunc_TraceHull, me, dn, IGNORE_MONSTERS, (pev(id, pev_flags) & FL_DUCKING) ? HULL_HEAD : HULL_HUMAN, id, 0)
			if (sill < 0 || get_tr2(0, TR_pHit) != g_BEnt[sill])
				continue
		}
		if (hd_push(id, i, now, builder, s))
			return
	}
}

// (correctness log) A bot builder's hits on zombies in the fight: on the one of those it sees nearest to getting into its
// base (nearest its middle), or another - counted for the round's end
new g_FocusHit[2]
public sb_hurt(victim, inflictor, attacker, Float:dmg, bits)
{
	// (debug 2: what hurts a zombie on a way in - every hit staggers it, and a staggered one doesn't jump)
	if (get_pcvar_num(g_pDebug) >= 2 && victim >= 1 && victim <= MaxClients && g_RpBase[victim] >= 0)
	{
		new cls[32], icls[32]
		if (attacker > 0 && pev_valid(attacker))
			pev(attacker, pev_classname, cls, charsmax(cls))
		if (inflictor > 0 && pev_valid(inflictor))
			pev(inflictor, pev_classname, icls, charsmax(icls))
		dbg("%d: hurt %.0f on a way in by %d (%s, team %d) with %d (%s), bits %d", victim, dmg, attacker, cls,
			attacker >= 1 && attacker <= MaxClients ? get_user_team(attacker) : -1, inflictor, icls, bits)
	}
	if (!get_pcvar_num(g_pDebug) || !g_ActN || !bb_game() || attacker < 1 || attacker > MaxClients || !is_user_bot(attacker)
		|| !is_user_alive(attacker) || get_user_team(attacker) != USER_HUMAN || victim < 1 || victim > MaxClients || get_user_team(victim) != USER_ZOMBIE)
		return
	new sl = g_BotBase[attacker] < g_ActN ? g_BotBase[attacker] : 0, k = g_Act[sl]
	new best, Float:bd = 99999.0, Float:zp[3]
	for (new z = 1; z <= MaxClients; z++)
	{
		if (!is_user_alive(z) || get_user_team(z) != USER_ZOMBIE)
			continue
		pev(z, pev_origin, zp)
		if (z != victim && !sees(attacker, zp, z))
			continue
		new Float:d = get_distance_f(zp, g_Center[k])
		if (d < bd)
		{
			bd = d
			best = z
		}
	}
	g_FocusHit[best == victim ? 1 : 0]++
}

// A zombie by a bot base's hard, jump or crawl door: its go there rolled once (z_chance) as it comes to it, kept 6 s. Every
// way over or under goes by it - the way in, a hop of its own, the crawl's feel for a sill or a lid. Castle's zombies came
// over its sills 85 times in 100 by their own hops and the crawl with no roll at all; the first breach of a lost round
// was at the door in half of them
z_door_roll(id, Float:now)
{
	new Float:me[3]
	pev(id, pev_origin, me)
	g_ZDoorNear[id] = false
	for (new s = 0; s < g_ActN; s++)
	{
		new i = SB_MAX + s
		if (sb_is(g_Act[s]))
		{
			// (a saved base - a player's own, kept from another game: its way in, where that takes a jump or a crouch)
			i = sb_idx(s)
			if (i < 0 || i == TW_I || !sb_shown(g_Act[s]) || g_SbPN[i] < 2 || !sb_way_hard(i))
				continue
			if (!sb_near_way(me, i))
				continue
		}
		else
		{
			if (g_Act[s] == HELPK || !g_SbBN[i] || sb_idx(s) != i || !g_SbPN[i] || !sb_placed(s, 0)
				|| (g_DoorKind[s] != DK_HARD && g_DoorKind[s] != DK_JUMP && g_DoorKind[s] != DK_CRAWL))
				continue
			// (by its sill or lid, or anywhere along its way - a zombie that came crouched along aztec's wall was under the
			// crawl door's lid before it was "by" the door, and can't stand up under it to be held)
			if ((dist2d(me, g_SbAt[i][0]) > 120.0 && !sb_near_way(me, i)) || floatabs(me[2] - g_SbAt[i][0][2]) > 110.0)
				continue
		}
		g_ZDoorNear[id] = true
		if (now >= g_ZDoorUntil[id])
		{
			g_ZDoorOk[id] = random_num(1, 100) <= z_chance(id, s)
			g_ZDoorUntil[id] = now + 6.0
			if (g_ZDoorOk[id])
				g_ZDoorMadeAt[id] = now
			g_ZRolls[g_ZDoorOk[id] ? 1 : 0]++
		}
		return
	}
}

// Whether a way in takes a jump or a crouch (any point of it off the ground, or ducked)
bool:sb_way_hard(i)
{
	for (new w = 0; w < g_SbPN[i]; w++)
		if (!(g_SbPF[i][w] & 2) || (g_SbPF[i][w] & 1))
			return true
	return false
}

// Within 60 of a way's start or of its first half
bool:sb_near_way(const Float:me[3], i)
{
	for (new w = 0; w < g_SbPN[i]; w += 2)
		if (dist2d(me, g_SbP[i][w]) < (w ? 60.0 : 90.0) && floatabs(me[2] - g_SbP[i][w][2]) < 90.0)
			return true
	return false
}

// Whether a zombie keeps off the jump and the crouch at a door just now (its go there not made) - its keys' and gm_botnav's
// steering jumps alike (the steering's own hops took zombies over aztec's sills with no roll made: 69 of 106 first ones in)
bool:z_door_held(id)
{
	new bool:held = g_ZDoorNear[id] && !g_ZDoorOk[id] && get_gametime() < g_ZDoorUntil[id]
	if (held)
		botnav_no_jump(id, 0.3)
	return held
}

// How the tower's stair head is held, for a zombie at its foot: 0 nobody there (no builder alive within 200 of it), 1 an
// opening (each of them reloading, or looking more than 70 degrees off the stair), 2 watched
z_tower_state(id)
{
	new i = TW_I, n = g_SbPN[i]
	// (test 3 of the climbs: the builders on top hold their fire - every climb unopposed)
	if (n < 2 || get_cvar_num("gm_botbuild_test_away") == 3)
		return 0
	new Float:head[3], Float:foot[3], Float:e[3], Float:va[3], near, busy
	vec_copy(g_SbP[i][n - 1], head)
	pev(id, pev_origin, foot)
	for (new h = 1; h <= MaxClients; h++)
	{
		if (!is_user_alive(h) || get_user_team(h) != USER_HUMAN)
			continue
		pev(h, pev_origin, e)
		if (get_distance_f(e, head) > 200.0)
			continue
		near++
		new wpn = get_pdata_cbase(h, 373, 5)
		new bool:reloading = wpn > 0 && pev_valid(wpn) && get_pdata_int(wpn, 54, 4) != 0
		pev(h, pev_v_angle, va)
		new Float:off = floatatan2(foot[1] - e[1], foot[0] - e[0], degrees) - va[1]
		while (off > 180.0) off -= 360.0
		while (off < -180.0) off += 360.0
		if (reloading || floatabs(off) > 70.0)
			busy++
	}
	return !near ? 0 : busy == near ? 1 : 2
}

// How likely a zombie bot gets a way in right this go (the balance's tries: the bots' knack, not the way's): a tower's stair
// or boost by tw_chance; a crawl door takes no knack, only nerve: some make it, one at a time and crouched - the builders'
// shots are what keeps it (with the hard door's few in 100 none came through in a round; at 40 + 8 a skill step street's
// zombie bots came in by it first in 5 crawl-door rounds of 8). It moves with the balance's hard-door tries
z_chance(id, s)
{
	if (sb_of(g_Act[s]) == TW_I)
	{
		// (as a player sizes up a stair: nobody at its head, up it nearly always; the builders there all reloading or
		// looking elsewhere, a good chance; watched, the balance's)
		switch (z_tower_state(id))
		{
			case 0: return min(95, 85 + bot_skill(id) * 3)
			case 1: return min(90, 65 + get_pcvar_num(g_pZTry) + bot_skill(id) * 5)
		}
		return tw_chance(id)
	}
	if (sb_is(g_Act[s]) || g_DoorKind[s] != DK_CRAWL)
		return get_pcvar_num(g_pZTry) + bot_skill(id) * 4
	return min(95, 20 + get_pcvar_num(g_pZTry) + bot_skill(id) * 6)
}

// On a door's sill or in its doorway: on along the way in from where it is, by its keys (sb_rp_keys) - a builder back in,
// a zombie in after it, as anyone there would go (they were pushed at 250, a zombie out again: no try had got it there).
// false: not near the way
bool:hd_push(id, i, Float:now, bool:builder, s)
{
	new Float:me[3], w = -1, Float:bd = 48.0
	if (now < g_RpNext[id] || now < g_RpBackUntil[id])
		return false
	pev(id, pev_origin, me)
	for (new k = 0; k < g_SbPN[i] - 1; k++)
	{
		new Float:d = sb_rp_d(me, g_SbP[i][k])
		if (d < bd)
		{
			bd = d
			w = k
		}
	}
	// (not one already at the end of it, inside: in)
	if (w < 0 || w >= g_SbPN[i] - 8)
		return false
	// (a zombie up on a sill by its own hop or a crawl takes the same tries as any zombie's way in - the balance's lever for
	// every map alike: a miss is a fumble there, back down outside, by its keys, for another go later. Castle's zombies hopped
	// onto its sills and walked in 8 times in 10, aztec's and street's 1 in 100)
	if (!builder && !(g_ZDoorOk[id] && now < g_ZDoorUntil[id]))
	{
		sb_wait_spot(id, i, g_RpBackTo[id])
		g_RpBackUntil[id] = now + 1.0
		g_RpNext[id] = now + random_float(2.0, 4.0)
		botnav_stop(id)
		return true
	}
	sb_replay(id, s, 100)
	g_RpW[id] = w
	static Float:said[33]
	if (now > said[id])
	{
		said[id] = now + 2.0
		dbg("%s %d on the %s of base %d's %s: on in from step %d", builder ? "builder" : "zombie", id, g_DoorKind[s] == DK_CRAWL ? "doorway" : "sill", g_Act[s], DK_NAME[g_DoorKind[s]][2], w)
	}
	return true
}

hd_home(s, t)
{
	new b = g_SbB[s][t]
	if (b < 0 || !sb_placed(s, t))
		return
	engfunc(EngFunc_SetOrigin, g_BEnt[b], g_BHome[b])
	set_pev(g_BEnt[b], pev_iuser1, 0)
	g_BState[b] = B_BAD
}

// The build's over (slot g_S): the way over the sill, if it's there and can be got over; else the
// blocks are out of the door again
hd_finish()
{
	new s = g_S, i = SB_MAX + s
	if (sb_is(g_Act[s]) || !g_SbBN[i])
		return
	new bool:sill = sb_placed(s, 0)
	g_HdLid[s] = g_SbBN[i] > 1 && sb_placed(s, 1)
	// (a crawl door's one block is its lid: the way under it, or out of the door again)
	if (g_DoorKind[s] == DK_CRAWL)
	{
		if (sill && hd_way(s))
		{
			log_amx("[botbuild] base %d has a crawl door%s", g_Act[s], g_HdLid[s] ? ", two blocks deep" : "")
			return
		}
		if (sill && g_HdLid[s])
		{
			hd_home(s, 1)
			g_HdLid[s] = false
			if (hd_way(s))
			{
				log_amx("[botbuild] base %d has a crawl door (the second lid didn't fit)", g_Act[s])
				return
			}
		}
		hd_home(s, 0)
		g_SbPN[i] = 0
		log_amx("[botbuild] base %d: no crawl door (%s), a plain one", g_Act[s], sill ? "nobody could get under it" : "its block didn't get there")
		return
	}
	if (sill)
	{
		if (hd_way(s))
		{
			log_amx("[botbuild] base %d has %s%s", g_Act[s], DK_NAME[g_DoorKind[s]], g_HdLid[s] ? ", with a lid" : "")
			nohd_note(g_Act[s], true)
			return
		}
		if (g_HdLid[s])
		{
			hd_home(s, 1)
			g_HdLid[s] = false
			if (hd_way(s))
			{
				log_amx("[botbuild] base %d has a hard door (the lid didn't fit)", g_Act[s])
				nohd_note(g_Act[s], true)
				return
			}
		}
		hd_home(s, 0)
		nohd_note(g_Act[s], false)
	}
	hd_home(s, 1)
	g_SbPN[i] = 0
	log_amx("[botbuild] base %d: no hard door (%s)", g_Act[s], sill ? "nobody could get over it" : "its blocks didn't get there")
}

hd_add(s, Float:across, Float:z, f)
{
	new i = SB_MAX + s, n = g_SbPN[i]
	if (n >= SB_PATH)
		return
	op_point(g_DoorOp[s], door_mid(), across, g_SbP[i][n])
	g_SbP[i][n][2] = z
	g_SbPF[i][n] = f
	g_SbPN[i]++
}

// A crawl door's way: up to it, crouched under the lid, up again inside
bool:hd_way_crawl(s)
{
	new i = SB_MAX + s, al = 1 - (g_OpAxis[g_Act[s]][g_DoorOp[s]] == 0 ? 0 : 1)
	new Float:out[3], Float:in[3], Float:f, Float:face = g_SbSz[i][0][al] + (g_HdLid[s] ? g_SbSz[i][1][al] : 0.0)
	g_SbPN[i] = 0
	blocks_off()
	new bool:fo = hd_floor(-(face + 24.0), out), bool:fi = hd_floor(64.0, in)
	blocks_on()
	if (!fo)
		out[2] = g_SbWay[i][0][2]
	if (!fi)
		in[2] = g_SbIn[i][2]
	if ((!fo && g_SbWay[i][0][2] == 0.0) || (!fi && g_SbIn[i][2] == 0.0))
		return false
	new Float:at, Float:from = -(face + 26.0), Float:to = 40.0
	for (at = -(face + 70.0); at < from; at += 11.0)
		hd_add(s, at, out[2] + 36.5, 6)
	for (at = from; at < to; at += 4.0)
		hd_add(s, at, out[2] + (in[2] - out[2]) * (at - from) / (to - from) + 18.5, 7)
	for (at = to; at <= 76.0; at += 11.0)
		hd_add(s, at, in[2] + 36.5, 6)
	for (new w = 1; w < g_SbPN[i]; w++)
	{
		if (!(g_SbPF[i][w] & 1) || !(g_SbPF[i][w - 1] & 1))
			continue
		if (!sf_hull(g_SbP[i][w - 1], g_SbP[i][w], f) || f < 1.0)
		{
			dbg("crawl door, slot %d: stopped at step %d of %d, %.0f %.0f %.0f", s, w, g_SbPN[i], g_SbP[i][w][0], g_SbP[i][w][1], g_SbP[i][w][2])
			g_SbPN[i] = 0
			return false
		}
	}
	return true
}

// The way over: up to it, up in the air and crouched, over, down
bool:hd_way(s)
{
	if (g_DoorKind[s] == DK_CRAWL)
		return hd_way_crawl(s)
	new i = SB_MAX + s, al = 1 - (g_OpAxis[g_Act[s]][g_DoorOp[s]] == 0 ? 0 : 1)
	new Float:out[3], Float:in[3], Float:f
	g_SbPN[i] = 0
	new Float:face = g_SbSz[i][0][al] + (g_HdLid[s] ? 12.0 : 0.0)
	// (the floor it's jumped from - the map's: looked for with the blocks off. With them on, the look down
	// from over the opening's height began inside the lid or the inner layer, and inferno's second camp
	// lost its hard door at prep 12 builds in 16: "no floor at it")
	// (and where the look finds nothing there - a doorframe's edge over it, a drop off to one side - the
	// floor the plan found further out and in, level by then: inferno's second camp's door, 12 in 16 again)
	blocks_off()
	new bool:fo = hd_floor(-(face + 24.0), out), bool:fi = hd_floor(64.0, in)
	blocks_on()
	if (!fo && g_SbWay[i][0][2] != 0.0)
	{
		op_point(g_DoorOp[s], door_mid(), -(face + 24.0), out)
		out[2] = g_SbWay[i][0][2]
		fo = true
	}
	if (!fi && g_SbIn[i][2] != 0.0)
	{
		op_point(g_DoorOp[s], door_mid(), 64.0, in)
		in[2] = g_SbIn[i][2]
		fi = true
	}
	if (!fo || !fi)
	{
		dbg("hard door, slot %d: no floor at it (%s)", s, !fo ? "before it" : "behind it")
		return false
	}
	new Float:z = out[2], Float:at = -(face + 70.0), Float:over = -(face + 18.0), Float:top = g_SbAt[i][0][2] + g_SbSz[i][0][2] * 0.5
	if (top - z > 61.0)
	{
		dbg("hard door, slot %d: too high, %.0f over the floor before it", s, top - z)
		return false
	}
	// (through the middle of the slot, as much room over it as under)
	new Float:cross = top + 18.0 + floatclamp((floatmin(g_HdCeil[s] - top, SLOT) - 36.0) * 0.5, 0.6, 4.5)
	for (; at < over; at += 11.0)
		hd_add(s, at, z + 36.5, 6)
	static const Float:UP[] = { 12.0, 22.5, 31.0, 37.5, 42.0, 43.5 }
	for (new u = 0; u < sizeof UP; u++)
		hd_add(s, over, floatmin(z + 36.5 + UP[u], cross), u < 2 ? 0 : 1)
	for (at = over + 10.0; at < 22.0; at += 11.0)
		// (under what's over it: the lid's bottom, a low doorway)
		hd_add(s, at, cross, 1)
	new Float:zz = g_SbP[i][g_SbPN[i] - 1][2]
	for (new u = 1; u <= 6; u++)
		hd_add(s, 22.0 + u * 6.0, floatmax(in[2] + 19.0, zz - u * u * 2.2), 1)
	for (new u = 0; u < 4; u++)
		hd_add(s, 60.0 + u * 4.0, in[2] + 36.5, 2)
	for (new w = 1; w < g_SbPN[i] - 5; w++)
	{
		if (!(g_SbPF[i][w] & 1))
			continue
		if (!sf_hull(g_SbP[i][w - 1], g_SbP[i][w], f) || f < 1.0)
		{
			new hit = get_tr2(0, TR_pHit), Float:hc[3], Float:hs[3]
			if (hit > 0)
			{
				pev(hit, pev_absmin, hc)
				pev(hit, pev_absmax, hs)
			}
			dbg("hard door, slot %d: by %d (%.0f %.0f %.0f - %.0f %.0f %.0f)", s, hit, hc[0], hc[1], hc[2], hs[0], hs[1], hs[2])
			dbg("hard door, slot %d: stopped at step %d of %d, %.0f %.0f %.0f", s, w, g_SbPN[i], g_SbP[i][w][0], g_SbP[i][w][1], g_SbP[i][w][2])
			g_SbPN[i] = 0
			hd_clear_runup(s, hit)
			return false
		}
	}
	return true
}

// A block of the team's lying on a hard door's run-up in the build (not one of the door's own): taken off it - by its owner
// if he's one of the base's bots, else by the nearest of them - as a player clears his own door. Aztec: one left in front
// of the door was found there by every look at the way, six times, nobody moved it, and every go at the door at the prep
// ran into it and missed: 7 of 8 still out
hd_clear_runup(s, ent)
{
	static Float:last[MAX_ACT]
	new Float:now = get_gametime()
	if (!g_Building || ent <= MaxClients || now - last[s] < 3.0)
		return
	new b = block_of(ent)
	// (one lying there, not one of the base's own walls - the run-up along them is the plan's, a wall block taken up was
	// put back in the same place, five times a build - and twice at most a round)
	static tries[MAX_BLK], Float:triesAt
	if (b < 0 || !movable(b) || g_BState[b] == B_TAKEN || own_wall(b, s))
		return
	if (triesAt < g_BuildAt)
	{
		arrayset(tries, 0, sizeof tries)
		triesAt = now
	}
	if (b < sizeof tries && ++tries[b] > 2)
		return
	for (new t = 0; t < g_SbBN[SB_MAX + s]; t++)
		if (g_SbB[s][t] == b)
			return
	last[s] = now
	new owner = pev(ent, pev_iuser1), Float:c[3], Float:p[3], best, Float:bd = 99999.0
	if (owner > 0 && owner <= MaxClients && human_bot(owner) && g_BotBase[owner] == s && g_Task[owner] != T_PLACE && !carries_door(owner))
		best = owner
	else
	{
		block_center(b, c)
		for (new o = 1; o <= MaxClients; o++)
		{
			if (!human_bot(o) || !is_user_alive(o) || g_BotBase[o] != s || g_Task[o] == T_PLACE || carries_door(o))
				continue
			pev(o, pev_origin, p)
			if (get_distance_f(p, c) < bd)
			{
				bd = get_distance_f(p, c)
				best = o
			}
		}
	}
	if (best && retake_by(best, b))
		log_amx("[botbuild] hard door, slot %d: block %d on its run-up, %d takes it off", s, ent, best)
}

// Whether a builder's carrying (or fetching) one of its base's hard door's blocks
bool:carries_door(id)
{
	new b = g_TBlk[id], s = g_BotBase[id]
	if (b < 0 || s < 0 || s >= MAX_ACT)
		return false
	for (new t = 0; t < g_SbBN[SB_MAX + s]; t++)
		if (g_SbB[s][t] == b)
			return true
	return false
}

// The round's over: how many got in that way
sb_tries()
{
	for (new s = 0; s < g_ActN; s++)
	{
		if (!g_SbPN[sb_idx(s)])
			continue
		log_amx("[botbuild] way in, slot %d: builders %d of %d tries, zombies %d of %d (killed on it: builders %d, zombies %d)", s, g_RpDone[s][1], g_RpTries[s][1],
			g_RpDone[s][0], g_RpTries[s][0], g_RpKilled[s][1], g_RpKilled[s][0])
	}
	for (new s = 0; s < MAX_ACT; s++)
		g_RpDone[s][0] = g_RpDone[s][1] = g_RpTries[s][0] = g_RpTries[s][1] = g_RpKilled[s][0] = g_RpKilled[s][1] = 0
}

// ---- the check, and the log --------------------------------------------------------------------

// task_check's part, every couple of seconds of the build
sb_check()
{
	new Float:now = get_gametime()
	for (new s = 0; s < g_ActN; s++)
	{
		new i = sb_of(g_Act[s])
		if (i < 0)
		{
			// (the bots' own: felt out from inside too, twice - the walls can be up and a corner open)
			if (g_SfKind == SF_IDLE && g_BuildEnd - now < (g_SbLooks[s] ? 22.0 : 46.0) && g_SbLooks[s] < 2)
			{
				g_SbLooks[s]++
				own_feel(s, SF_CHECK)
			}
			continue
		}
		new shut
		for (new h = 1; h <= MaxClients; h++)
			if (is_user_alive(h) && get_user_team(h) == USER_HUMAN && (pev(h, pev_flags) & FL_ONGROUND) && sb_shut_in(h))
				shut++
		g_SbTrap[s] = max(g_SbTrap[s], shut)
		new left = sb_left(s)
		if (!left && g_SbDoneAt[s] <= 0.0)
			g_SbDoneAt[s] = now
		// (all in, or the last half minute: is it shut?)
		if (!g_SbChecked[s] && g_SfKind == SF_IDLE && g_SbRoom[i] && (!left || g_BuildEnd - now < 30.0))
		{
			g_SbChecked[s] = true
			if (i != TW_I)
				sb_feel(s, SF_CHECK)
		}
	}
}

// The bots' own base in slot s felt out: its door and what can't be shut are its openings
bool:own_feel(s, kind)
{
	new k = g_Act[s], was = g_S, Float:c[3], Float:from[3]
	g_S = s
	g_SfBoxN = g_SfOpN = 0
	for (new b = 0; b < g_BN && g_SfBoxN < SB_BLK; b++)
	{
		if (g_BState[b] != B_PLACED || !pev_valid(g_BEnt[b]))
			continue
		block_center(b, c)
		if (dist2d(c, g_Center[k]) > 450.0)
			continue
		for (new j = 0; j < 3; j++)
		{
			g_SfBLo[g_SfBoxN][j] = c[j] - g_BSize[b][j] * 0.5
			g_SfBHi[g_SfBoxN][j] = c[j] + g_BSize[b][j] * 0.5
		}
		g_SfBoxN++
	}
	for (new o = 0; o < g_OpN[k] && g_SfOpN < SB_OPEN + 2; o++)
	{
		new bool:door = o == g_DoorOp[s]
		if (g_OpInner[k][o] || (!door && g_OpWall[k][o]))
			continue
		new Float:half = door ? 34.0 : (g_OpA1[k][o] - g_OpA0[k][o]) * 0.5
		op_point(o, door ? door_mid() : op_mid(o), -12.0, g_SfOp[g_SfOpN])
		g_SfOp[g_SfOpN][2] = g_OpZ[k][o]
		g_SfAx[g_SfOpN] = g_OpAxis[k][o]
		g_SfDir[g_SfOpN] = g_OpIn[k][o]
		g_SfHalf[g_SfOpN] = half
		g_SfLen[g_SfOpN] = 0.0
		g_SfSeal[g_SfOpN++] = half + 14.0
	}
	g_S = was
	g_SfOp0 = g_SfOpN
	if (!g_SfBoxN)
		return false
	vec_copy(g_Center[k], from)
	g_SfSlot = s
	g_SfWho = 0
	g_SfKind = kind
	if (sf_start(from))
		return true
	g_SfKind = SF_IDLE
	return false
}

bool:sb_feel(s, kind)
{
	new i = sb_of(g_Act[s])
	g_SfBoxN = 0
	for (new t = 0; t < g_SbBN[i]; t++)
	{
		sb_box(i, t, g_SfBLo[g_SfBoxN], g_SfBHi[g_SfBoxN])
		g_SfBoxN++
	}
	g_SfOpN = g_SfOp0 = g_SbOpN[i]
	for (new o = 0; o < g_SbOpN[i]; o++)
	{
		vec_copy(g_SbOp[i][o], g_SfOp[o])
		g_SfAx[o] = g_SbAx[i][o]
		g_SfDir[o] = g_SbDir[i][o]
		g_SfHalf[o] = g_SbHalf[i][o]
		g_SfSeal[o] = g_SbSeal[i][o]
		g_SfLen[o] = 0.0
	}
	g_SfSlot = s
	g_SfWho = 0
	g_SfKind = kind
	if (sf_start(g_SbIn[i]))
		return true
	g_SfKind = SF_IDLE
	return false
}

// A way out the saved base hasn't got: one of gm_botbuild's own openings, walled up as those are
sb_leak(o)
{
	new s = g_SfSlot, was = g_S
	if (!g_Building || s >= g_ActN || g_OpN[g_Act[s]] >= MAX_OPEN)
		return
	g_S = s
	new k = g_Act[s]
	new n = sb_opening(k, g_SfOp[o], g_SfAx[o], g_SfDir[o], floatmax(g_SfHalf[o], 24.0), true)
	fit_opening(n)
	if (g_OpWall[k][n])
		g_Cells[s][n] = min(CELLS, floatround((g_OpA1[k][n] - g_OpA0[k][n]) / CELL, floatround_ceil))
	else
		g_Cells[s][n] = 0
	dbg("base in slot %d: a way out at %.0f %.0f %.0f", s, g_SfOp[o][0], g_SfOp[o][1], g_SfOp[o][2])
	g_S = was
}

// The build's over: what came of it, and the last look for ways in
sb_report(const when[])
{
	new bool:any
	for (new s = 0; s < g_ActN; s++)
	{
		new i = sb_of(g_Act[s])
		if (i < 0)
		{
			g_SbFinal[s] = equal(when, "prep") != 0
			any = any || g_SbFinal[s]
			continue
		}
		new done, skipped
		for (new t = 0; t < g_SbBN[i]; t++)
		{
			if (sb_placed(s, t))
				done++
			else if (g_SbState[s][t] == I_SKIP)
				skipped++
		}
		log_amx("[botbuild] %s: saved base ^"%s^": %d of %d blocks placed, %d left out, %s%.0f s, %d player(s) shut in at most, %d time(s) a block waited so as not to shut one in",
			when, g_SbName[i], done, g_SbBN[i], skipped, g_SbDoneAt[s] > 0.0 ? "done after " : "not done in ",
			(g_SbDoneAt[s] > 0.0 ? g_SbDoneAt[s] : g_BuildEnd) - g_BuildAt, g_SbTrap[s], g_SbWaits[s])
		g_SbFinal[s] = equal(when, "prep") && g_SbRoom[i]
		any = true
	}
	if (g_SfKind == SF_CHECK)
		g_SfKind = SF_IDLE
	if (any && g_SfKind == SF_IDLE)
		sb_next_final()
}

sb_next_final()
{
	for (new s = 0; s < g_ActN; s++)
	{
		if (!g_SbFinal[s])
			continue
		g_SbFinal[s] = false
		if (sb_of(g_Act[s]) == TW_I)
			continue
		if (sb_is(g_Act[s]) ? sb_feel(s, SF_FINAL) : own_feel(s, SF_FINAL))
			return
	}
}

public cmd_bases_info()
{
	server_print("[botbuild] %d saved base(s) for %s", g_SbN, g_SbMap)
	for (new i = 0; i < g_SbN; i++)
		server_print("  %d ^"%s^"%s: %d blocks, %d way(s) in, inside at %.0f %.0f %.0f%s%s", i + 1, g_SbName[i], g_SbOurs[i] ? " (ours)" : "", g_SbBN[i],
			g_SbOpN[i], g_SbIn[i][0], g_SbIn[i][1], g_SbIn[i][2], g_SbRoom[i] ? "" : ", never shut", sb_usable(i) ? "" : ", bots can't get there")
	return PLUGIN_HANDLED
}

// (sims, with nobody there to save one: what the bots just built, to see them build it again)
// (gm_bases_test show: its way in as if someone had shown it, with a jump at the start)
test_tunnel()
{
	new s = g_ActN - 1, who
	for (new id = 1; id <= MaxClients && !who; id++)
		if (is_user_alive(id) && !is_user_bot(id) && get_user_team(id) == USER_HUMAN)
			who = id
	if (s < 0 || !who || g_DoorOp[s] < 0 || g_Plot[g_Act[s]] || sb_is(g_Act[s]))
	{
		log_amx("[botbuild] gm_bases_test tunnel: no camp with a door, or no person (%d)", who)
		return
	}
	g_S = s
	hd_home(s, 0)
	hd_home(s, 1)
	new k = g_Act[s], o = g_DoorOp[s], al = g_OpAxis[k][o] == 0 ? 0 : 1, use = -1, Float:best = 99999.0
	// (the inner layer behind the door out of the way: its gap is one zombie wide, too tight to crawl)
	new Float:dm = door_mid(), moved
	for (new b = 0; b < g_BN; b++)
	{
		if (g_BState[b] != B_PLACED)
			continue
		new Float:bc[3]
		block_center(b, bc)
		new Float:along = al == 0 ? bc[0] : bc[1], Float:across = ((al == 0 ? bc[1] : bc[0]) - g_OpLine[k][o]) * g_OpIn[k][o]
		// (lying along the door's line, behind it: not the side walls that meet it)
		new Float:mn[3], Float:mx[3]
		pev(g_BEnt[b], pev_mins, mn)
		pev(g_BEnt[b], pev_maxs, mx)
		if (across > 24.0 && across < 150.0 && floatabs(along - dm) < 70.0 && mx[al] - mn[al] >= mx[1 - al] - mn[1 - al])
		{
			engfunc(EngFunc_SetOrigin, g_BEnt[b], g_BHome[b])
			g_BState[b] = B_BAD
			moved++
		}
	}
	for (new b = 0; b < g_BN; b++)
	{
		if (g_BState[b] == B_PLACED || pev(g_BEnt[b], pev_iuser3) || g_BSize[b][al] < DOOR_W + 12.0 || g_BSize[b][al] > 220.0 || g_BSize[b][1 - al] > 96.0 || g_BSize[b][2] > 96.0)
			continue
		new Float:v = g_BSize[b][al] + g_BSize[b][1 - al]
		if (v < best)
		{
			best = v
			use = b
		}
	}
	if (use < 0)
	{
		log_amx("[botbuild] gm_bases_test tunnel: no block for the lid")
		return
	}
	new Float:c[3], Float:at[3], Float:f, bool:ok
	op_point(o, door_mid(), 0.0, c)
	c[2] = g_OpZ[k][o] + 46.0 + g_BSize[use][2] * 0.5
	set_block_center(use, c)
	set_pev(g_BEnt[use], pev_iuser1, who)
	g_BState[use] = B_PLACED
	// (the person: inside, a step behind the door)
	for (new t = 0; t < 12 && !ok; t++)
	{
		op_point(o, door_mid() + random_float(-24.0, 24.0), 80.0 + t * 12.0, at)
		at[2] = g_OpZ[k][o] + 37.0
		ok = sf_hull(at, at, f, HULL_HUMAN) && base_has(k, at)
	}
	if (!ok)
		vec_copy(g_Center[k], at)
	at[2] = floatmax(at[2], g_Center[k][2] + 37.0)
	set_pev(who, pev_origin, at)
	set_pev(who, pev_velocity, Float:{ 0.0, 0.0, 0.0 })
	log_amx("[botbuild] gm_bases_test tunnel: base %d's door at %.0f %.0f lidded at %.0f-%.0f over the floor (block %d), %d inner blocks off it, %n put in at %.0f %.0f %.0f",
		k, c[0], c[1], 46.0, 46.0 + g_BSize[use][2], g_BEnt[use], moved, who, at[0], at[1], at[2] - 37.0)
}

public cmd_bases_test()
{
	new what[8]
	read_argv(1, what, charsmax(what))
	// (help: as if a person asked from the middle of the last camp's base; person: one of that camp's
	// bots stands there as a person would and says /helpbase in chat, through Base Builder's chat)
	new bool:person = equal(what, "person") != 0
	if (equal(what, "help") || person)
	{
		new Float:at[3]
		if (!g_ActN || g_SfKind != SF_IDLE)
			return PLUGIN_HANDLED
		// (a spot on its floor with room to stand)
		new k = g_Act[g_ActN - 1], bool:ok, Float:f, Float:q[3]
		for (new t = 0; t < 40 && !ok; t++)
		{
			if (g_Plot[k])
			{
				at[0] = random_float(g_PlotLo[k][0] + 24.0, g_PlotHi[k][0] - 24.0)
				at[1] = random_float(g_PlotLo[k][1] + 24.0, g_PlotHi[k][1] - 24.0)
				at[2] = g_Center[k][2]
			}
			else if (g_RegN[k])
			{
				new a = g_Reg[k][random(g_RegN[k])]
				at[0] = random_float(g_X0[a] + 8.0, g_X1[a] - 8.0)
				at[1] = random_float(g_Y0[a] + 8.0, g_Y1[a] - 8.0)
				at[2] = g_Z[a]
			}
			vec_copy(at, q)
			q[2] += 37.0
			ok = sf_hull(q, q, f, HULL_HUMAN)
		}
		if (!ok)
		{
			server_print("[botbuild] gm_bases_test help: no room to stand in that base")
			return PLUGIN_HANDLED
		}
		if (person)
		{
			new who, s = g_ActN - 1
			for (new id = 1; id <= MaxClients && !who; id++)
				if (human_bot(id) && g_BotBase[id] == s && g_Sealer[s] != id)
					who = id
			if (!who)
			{
				log_amx("[botbuild] gm_bases_test person: no bot in that camp")
				return PLUGIN_HANDLED
			}
			// (what it was carrying let go of, as a person standing in their base asking holds nothing)
			g_S = s
			drop_stray(who)
			if (g_TBlk[who] >= 0 || g_TOp[who] >= 0)
				give_up(who, false)
			g_TestPerson = who
			at[2] += 37.0
			set_pev(who, pev_origin, at)
			set_pev(who, pev_velocity, Float:{ 0.0, 0.0, 0.0 })
			log_amx("[botbuild] gm_bases_test person: %n says /helpbase from %.0f %.0f %.0f", who, at[0], at[1], at[2] - 37.0)
			amxclient_cmd(who, "say", "/helpbase")
			return PLUGIN_HANDLED
		}
		server_print("[botbuild] gm_bases_test help: %d", help_at(0, at))
		return PLUGIN_HANDLED
	}
	// (tunnel: sims with a stand-in person - the last camp's door lidded over at crouch height, so the way in
	// is crawled, and the first person put inside: zombie bots crawl in to them)
	if (equal(what, "tunnel"))
	{
		test_tunnel()
		return PLUGIN_HANDLED
	}
	if (equal(what, "show"))
	{
		new i = g_SbN - 1, n
		if (i < 0 || g_SbWayN[i] < 2)
			return PLUGIN_HANDLED
		for (new w = 0; w < g_SbWayN[i] - 1; w++)
		{
			new Float:l = get_distance_f(g_SbWay[i][w], g_SbWay[i][w + 1]), bool:low = g_SbDuck[i][w]
			new Float:each = low ? 4.0 : 11.0
			for (new Float:at = 0.0; at < l && n < SB_PATH; at += each)
			{
				for (new j = 0; j < 3; j++)
					g_SbP[i][n][j] = g_SbWay[i][w][j] + (g_SbWay[i][w + 1][j] - g_SbWay[i][w][j]) * at / l
				g_SbP[i][n][2] += low ? 18.5 : 36.5
				g_SbPF[i][n] = low ? 7 : 6
				if (n < 12 && !low)
				{
					g_SbP[i][n][2] += 40.0 - (n - 6) * (n - 6) * 1.1
					g_SbPF[i][n] = 0
				}
				n++
			}
		}
		g_SbPN[i] = n
		server_print("[botbuild] gm_bases_test show: ^"%s^" %d steps, written %d", g_SbName[i], n, sb_write())
		return PLUGIN_HANDLED
	}
	if (!g_ActN || g_SfKind != SF_IDLE || g_SbN >= SB_SAVED || g_SbFull)
	{
		server_print("[botbuild] gm_bases_test: not now")
		return PLUGIN_HANDLED
	}
	new Float:at[3]
	vec_copy(g_Center[g_Act[0]], at)
	g_SfMark = false
	copy(g_SvName, charsmax(g_SvName), fmt("TEST %d", g_SbN + 1))
	new n = sb_collect_at(0, at, true)
	server_print("[botbuild] gm_bases_test: %d blocks%s", n, n >= MIN_BLK && sb_save_at(0, at) ? ", saving" : ", not saved")
	return PLUGIN_HANDLED
}
