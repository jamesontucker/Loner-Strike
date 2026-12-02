/*
	gm_jail - Jailbreak (the "jailbreak" mode, jail_ and jb_ maps)

	Loner-Strike's own Jailbreak rules, written for this mode (the classic JailBreak Extreme
	ruleset: warden, orders, rebels, freedays, last request), with bots that play every role.

	Rules
	  - Terrorists are prisoners (a knife), counter-terrorists guards (an M4A1, a deagle, a vest).
	    One guard for every gm_jb_ratio prisoners: the teams are evened out as each round starts
	    (bots move first, a person only when there are no bots to move; dead bots mid-round too).
	  - The warden: one guard, claimed (say /w) or picked after gm_jb_warden_wait seconds. A
	    person can take it from a bot warden at any time. A new one is picked when the warden dies.
	  - The warden's orders (say /menu, or /open /fd /stay /follow /goto /race /box /cancel), shown
	    on the HUD and in chat: open the cells (the map's cell button, found from its wiring),
	    freeday, stay where you are, follow me, go to a spot (where the warden looks; a ring marks
	    it), race to a spot (the last one there loses), boxing (prisoners fight each other).
	  - The cells open by themselves after gm_jb_autoopen seconds, and stay open (cell doors that
	    shut again by themselves are kept open).
	  - Rebels: a prisoner who hurts a guard, picks up a gun, leaves the cells before they open, or
	    doesn't do as told (moves off a stay, doesn't follow, never gets to the spot) is a rebel
	    (red, on the HUD). Guards may shoot rebels, and the race's loser. In a boxing game a hit on a
	    guard standing too close doesn't land and doesn't count.
	  - Freekills: a guard killing a prisoner who isn't a rebel. Everyone is told; at
	    gm_jb_freekill_limit the guard is moved to the prisoners at the next round. A bot guard's
	    shot at a prisoner who isn't a rebel (a stray) doesn't land.
	  - Last request: the last prisoner left (not a rebel) picks a duel - knife, deagle, scout or
	    shotgun - against a guard; nobody else can hurt either of them. A prisoner who wins gets
	    another, up to gm_jb_lr_max; after that he's fair game.
	  - Days: each round is a day. Day 1 is a freeday (gm_jb_first_freeday).

	Bots (Loner-Strike's bot API and gm_botnav's mesh; the brain plays, this tells it what to do)
	  - A bot warden walks to the cell button and presses it (shoots it, for one that takes
	    damage), up the map's ladders too (a control room); one its nav doesn't reach is pressed
	    from the control room after 20 s. Then it gives orders in turn: follow, stay, a game, go
	    somewhere.
	  - Doors only a button opens (the cells, a hatch over a ladder) are no way through for the
	    bots while they're shut (the brain's ls_mode block).
	  - Guard bots take posts: one watches the prisoners from a little way off (not at the warden's
	    side), the others hold the armories (the guns nearest the cells), the narrow ways between
	    the cells and the yard and the cell doors, and move to another post now and then. They
	    leave obeying prisoners alone; rebels are hunted (a posted guard leaves a far one to
	    whoever else is after it).
	  - Prisoner bots do as they're told, after a moment to react. Some rebel - how many depends on
	    who they are (gm_people's temper, ego and warmth), the lobby mood (gm_mood) and
	    gm_personality - and they wait for their moment (no guard looking their way close by; a
	    hothead loses patience sooner, the others may think better of it). They go for a gun
	    (armoury spots, equip triggers, buttons that hand guns out, a dead guard's dropped gun),
	    break out through their cell's vent and crawl through, slip through a fake wall to hide,
	    knife a guard from behind or run off. One made a rebel for not doing as told goes for a
	    gun close by or runs, unless it's a hothead; sneaking off with a knife it leaves the guards
	    alone till they shoot at it.
	  - The last prisoner bot picks a duel and fights it.
	  - A person as warden: the bots obey their orders the same way.

	Cvars: gm_jb 1, gm_jb_ratio 3, gm_jb_warden_wait 6, gm_jb_autoopen 60, gm_jb_freekill_limit 3,
	gm_jb_first_freeday 1, gm_jb_rebels 100 (percent: how often bot prisoners rebel), gm_jb_lr 1,
	gm_jb_lr_max 3, gm_jb_log 0 (1: events to logs/jailbreak.log, for sims), gm_jb_posts 1 (0: guards
	stand round the warden as before), gm_jb_test_plan 0 (tests: every rebel plan rolled is that kind,
	1 gun 2 vent 3 stab 4 run 5 secret)
	Console: jb_info - the cells the map's wiring gave, the warden, the order, each player's state;
	jb_route <player> <x y z> (the nav route), jb_order <menu item> [x y z] (an order as a person
	warden gives it), jb_equip <player> (tests).
*/

#include <amxmodx>
#include <amxmisc>
#include <fakemeta>
#include <hamsandwich>
#include <cstrike>
#include <fun>

#define LSB_OWN_PLUGIN_NATIVES
#include <ls_bots>

#define PLUGIN  "GM Jailbreak"
#define VERSION "1.0"
#define AUTHOR  "Loner-Strike"

// gm_botnav (the bots' nav mesh), gm_people (who a bot is), gm_botchat: all optional
native botnav_has_mesh()
native botnav_area_count()
native botnav_area(index, Float:center[3])
native botnav_area_at(const Float:pos[3])
native botnav_area_box(index, Float:lo[3], Float:hi[3])
native botnav_flood(slot, const Float:origin[3], ladders = 0)
native botnav_route(const Float:from[3], const Float:to[3], Float:out[], maxpts)
native Float:botnav_flood_dist(slot, area)
native people_get(id, const key[])
native botchat_say_now(id, const section[], other, bool:team)

#define TASK_TICK   7400
#define TASK_HUD    7401
#define TASK_WARDEN 7402
#define TASK_BAL    7403
#define TASK_SPOTS  7404
#define TASK_DOORS  7405
#define TASK_EQUIP  7420	// + id

#define T_TEAM  1
#define CT_TEAM 2

enum
{
	O_NONE = 0,
	O_CELLS,		// before the cells open: stay in them
	O_FREEDAY,
	O_STAY,
	O_FOLLOW,
	O_GOTO,
	O_RACE,
	O_BOX,
	O_KINDS
}
new const ORDER_NAME[O_KINDS][] = { "No orders", "Stay in your cells", "Freeday", "Stay where you are",
	"Follow the warden", "Go to the ring", "Race to the ring: the last one there loses", "Boxing: prisoners fight" }
new const ORDER_ID[O_KINDS][] = { "none", "cells", "freeday", "stay", "follow", "goto", "race", "box" }

// what a rebel bot goes for
enum { P_NONE = 0, P_GUN, P_VENT, P_STAB, P_RUN, P_SECRET }
new const PLAN_ID[][] = { "none", "gun", "vent", "stab", "run", "secret" }

// guards' posts
enum { POST_DOORS = 0, POST_ARMORY, POST_CHOKE, POST_WATCH }
new const POST_ID[][] = { "doors", "armory", "choke", "watch" }

// how the cells were opened
enum { OPEN_NO = 0, OPEN_BOT, OPEN_HUMAN, OPEN_MENU, OPEN_AUTO, OPEN_FREEDAY }
new const OPEN_ID[][] = { "no", "bot_press", "human_press", "menu", "auto", "freeday" }

// last request duels
enum { D_KNIFE = 0, D_DEAGLE, D_SCOUT, D_SHOTGUN, D_KINDS }
new const DUEL_NAME[D_KINDS][] = { "Knife", "Deagle", "Scout", "Shotgun" }
new const DUEL_GUN[D_KINDS][] = { "weapon_knife", "weapon_deagle", "weapon_scout", "weapon_m3" }
new const DUEL_CSW[D_KINDS] = { CSW_KNIFE, CSW_DEAGLE, CSW_SCOUT, CSW_M3 }
new const DUEL_WEIGHT[D_KINDS] = { 35, 30, 20, 15 }

new g_pOn, g_pRatio, g_pWardenWait, g_pAutoOpen, g_pFkLimit, g_pFirstFd, g_pRebels, g_pLr, g_pLrMax, g_pLog
new g_pPersonality, g_pMood, g_pBuyTime, g_pFF, g_pPosts, g_pTestPlan
new Float:g_GuardLogAt

new bool:g_NoNav, bool:g_NoPeople, bool:g_NoChat
new g_Hud, g_HudBig, g_Beam
new g_MaxPlayers

// ---- the map ----
new g_CellBtn[8], g_CellBtnN
new g_CellDoor[48], g_CellDoorN
new Float:g_CellAt[3]			// the T spawns' middle
new Float:g_DoorAt[3]			// the cell doors' middle
new Float:g_TSpawn[64][3], g_TSpawnN
new Trie:g_MmTargets			// multi_manager targetname -> its targets ("a b c")
new g_Guns[64], g_GunsN			// armoury_entity
new g_Equip[32], g_EquipN		// triggers that hand out guns (-> game_player_equip)
new g_Vent[32], g_VentN			// breakables near the cells
new g_GunBtn[16], g_GunBtnN		// buttons whose wiring hands out guns (to whoever presses them)
new Float:g_Secret[16][3], g_SecretN	// beyond a fake wall (a func_illusionary the nav walks through)
new Float:g_Post[16][3], g_PostKind[16], g_PostN	// where guards stand: the cell doors, the armories, choke points
new Float:g_HurtAt[33]							// a prisoner's last hurt by a guard
new g_GuardPost[33], Float:g_PostUntil[33]			// guard bots: their post (-1 watching the prisoners), till when
new Float:g_Through[33][3], g_VentStep[33]		// a rebel bot through a broken vent: the far side, 1 on the way
new Float:g_Spot[64][3], g_SpotN
new g_Gate[64], g_GateN			// the cells and hatches: no way through for the bots while shut
new g_BDoor[48], g_BDoorBtn[48][4], g_BDoorBtnN[48], g_BDoorN	// doors in the way a button by them opens	// open places a walk from the cells (orders' spots)
new bool:g_Mesh
new Float:g_PressAt[3], bool:g_PressOk		// where the cell button is pressed from (on the mesh)
new bool:g_Forcing

// ---- the round ----
new g_Day
new bool:g_Restarted
new bool:g_Live
new Float:g_RoundStart
new g_Warden, bool:g_WardenBot
new bool:g_CellsOpen, g_OpenHow, Float:g_OpenAt
new bool:g_Freeday
new g_Order, Float:g_OrderAt, Float:g_OrderPos[3], g_OrderSerial, bool:g_OrderByBot
new Float:g_NextOrderAt, g_PlanStep
new Float:g_PressSince, Float:g_PressNear
new g_RaceIn[33], g_RaceN, Float:g_RaceEnd
new Float:g_BoxEnd, g_BoxLeft
new bool:g_FFSet, g_FFWas

// ---- players ----
new bool:g_Rebel[33], g_RebelWhy[33][24], Float:g_RebelAt[33]
new g_Freekills[33], bool:g_FkMove[33]
new bool:g_Giving[33]
new Float:g_WayAt[33], Float:g_WayWas[33], Float:g_WayNow[33]
new Float:g_StayAt[33][3], Float:g_OutSince[33], Float:g_SpawnAt[33][3], Float:g_FollowGrace
new g_Sent[33], Float:g_SentAt[33]		// bots: the order serial acted on
new Float:g_React[33]					// bots: seconds to react to an order
new g_Plan[33], Float:g_PlanAt[33], g_PlanEnt[33], Float:g_PlanPos[33][3], Float:g_PlanSince[33]
new g_IgnBits[33]						// bots: who it's leaving alone now (bits by player index)
new g_Hunt[33]							// guard bots: the rebel they were sent after
new g_Persona[33][32]
new bool:g_Boxed[33]					// bots: told to fight other prisoners (boxing)

// ---- last request ----
new g_LrCount
new g_Duel[2], g_DuelKind, Float:g_DuelEnd
new bool:g_DuelOn
new g_LrOffered

// ---- numbers (gm_jb_log) ----
new g_StatOrders, g_StatObeyed, g_StatChecked, g_BlockedHits, Float:g_BlockedAt[33]

public plugin_natives()
{
	set_module_filter("module_filter")
	set_native_filter("native_filter")
}

public module_filter(const library[], LibType:type)
{
	return equal(library, "ls_bots") ? PLUGIN_HANDLED : PLUGIN_CONTINUE
}

public native_filter(const name[], index, trap)
{
	if (trap)
		return PLUGIN_CONTINUE
	if (equal(name, "botnav_", 7))
		g_NoNav = true
	else if (equal(name, "people_", 7))
		g_NoPeople = true
	else if (equal(name, "botchat_", 8))
		g_NoChat = true
	else if (!equal(name, "lsbot_", 6))
		return PLUGIN_CONTINUE
	return PLUGIN_HANDLED
}

public plugin_precache()
{
	g_Beam = precache_model("sprites/laserbeam.spr")
	g_MmTargets = TrieCreate()
	register_forward(FM_KeyValue, "fw_keyvalue", 0)
}

// multi_managers keep their targets as keys: read as the map loads
public fw_keyvalue(ent, kvd)
{
	if (!pev_valid(ent))
		return FMRES_IGNORED
	new cls[32], key[64], tname[64]
	get_kvd(kvd, KV_ClassName, cls, charsmax(cls))
	if (equal(cls, "func_door") || equal(cls, "func_door_rotating"))
	{
		// (a door's wait: cell doors that shut by themselves are kept open, see keep_open)
		get_kvd(kvd, KV_KeyName, key, charsmax(key))
		if (equal(key, "wait"))
		{
			new v[16]
			get_kvd(kvd, KV_Value, v, charsmax(v))
			formatex(tname, charsmax(tname), "w%d", ent)
			TrieSetString(g_MmTargets, tname, v)
		}
		return FMRES_IGNORED
	}
	if (equal(cls, "game_player_equip"))
	{
		// (one that hands out a gun, not only a knife or armor: a rebel's way to one)
		get_kvd(kvd, KV_KeyName, key, charsmax(key))
		if (equal(key, "weapon_", 7) && !equal(key, "weapon_knife"))
		{
			formatex(tname, charsmax(tname), "g%d", ent)
			TrieSetString(g_MmTargets, tname, "1")
		}
		return FMRES_IGNORED
	}
	if (!equal(cls, "multi_manager"))
		return FMRES_IGNORED
	get_kvd(kvd, KV_KeyName, key, charsmax(key))
	if (equal(key, "targetname") || equal(key, "classname") || equal(key, "origin") || equal(key, "spawnflags")
		|| equal(key, "wait") || equal(key, "delay"))
		return FMRES_IGNORED
	// (the same target twice is "name#1")
	new hash = contain(key, "#")
	if (hash > 0)
		key[hash] = 0
	// the manager's name may not be set yet: keyed by entity, put together in plugin_cfg
	formatex(tname, charsmax(tname), "#%d", ent)
	new list[256]
	TrieGetString(g_MmTargets, tname, list, charsmax(list))
	if (strlen(list) + strlen(key) + 2 < charsmax(list))
	{
		if (list[0])
			add(list, charsmax(list), " ")
		add(list, charsmax(list), key)
		TrieSetString(g_MmTargets, tname, list)
	}
	return FMRES_IGNORED
}

public plugin_init()
{
	register_plugin(PLUGIN, VERSION, AUTHOR)
	g_pOn = register_cvar("gm_jb", "1")
	g_pRatio = register_cvar("gm_jb_ratio", "3")
	g_pWardenWait = register_cvar("gm_jb_warden_wait", "6")
	g_pAutoOpen = register_cvar("gm_jb_autoopen", "60")
	g_pFkLimit = register_cvar("gm_jb_freekill_limit", "3")
	g_pFirstFd = register_cvar("gm_jb_first_freeday", "1")
	g_pRebels = register_cvar("gm_jb_rebels", "100")
	g_pLr = register_cvar("gm_jb_lr", "1")
	g_pLrMax = register_cvar("gm_jb_lr_max", "3")
	g_pLog = register_cvar("gm_jb_log", "0")
	g_pPosts = register_cvar("gm_jb_posts", "1")
	g_pTestPlan = register_cvar("gm_jb_test_plan", "0")	// (tests: every plan rolled is this kind, 1-5)
	register_cvar("gm_jb_version", VERSION, FCVAR_SERVER | FCVAR_SPONLY)
	g_MaxPlayers = get_maxplayers()

	register_event("HLTV", "ev_new_round", "a", "1=0", "2=0")
	register_logevent("ev_round_start", 2, "1=Round_Start")
	register_logevent("ev_round_end", 2, "1=Round_End")
	register_event("SendAudio", "ev_t_win", "a", "2&%!MRAD_terwin")
	register_event("SendAudio", "ev_ct_win", "a", "2&%!MRAD_ctwin")
	register_event("SendAudio", "ev_draw", "a", "2&%!MRAD_rounddraw")
	// (RegisterHamPlayer: the CZ bots too, their own class under "player")
	RegisterHamPlayer(Ham_Spawn, "fw_spawn_post", 1)
	RegisterHamPlayer(Ham_Killed, "fw_killed_post", 1)
	RegisterHamPlayer(Ham_TakeDamage, "fw_damage")
	RegisterHamPlayer(Ham_AddPlayerItem, "fw_add_item_post", 1)
	RegisterHam(Ham_Use, "func_button", "fw_button_use_post", 1)
	RegisterHam(Ham_Use, "func_rot_button", "fw_button_use_post", 1)
	RegisterHam(Ham_Use, "func_door", "fw_door_use_post", 1)
	RegisterHam(Ham_Use, "func_door_rotating", "fw_door_use_post", 1)
	register_forward(FM_CmdStart, "fw_cmdstart")

	register_clcmd("say", "cmd_say")
	register_clcmd("say_team", "cmd_say")
	register_clcmd("jb_menu", "cmd_menu")
	register_srvcmd("jb_info", "cmd_info")
	register_srvcmd("jb_route", "cmd_route")
	register_srvcmd("jb_equip", "cmd_equip")
	register_srvcmd("jb_order", "cmd_order")

	g_Hud = CreateHudSyncObj()
	g_HudBig = CreateHudSyncObj()
}

public plugin_cfg()
{
	g_pPersonality = get_cvar_pointer("gm_personality")
	g_pMood = get_cvar_pointer("gm_mood")
	g_pBuyTime = get_cvar_pointer("mp_buytime")
	g_pFF = get_cvar_pointer("mp_friendlyfire")
	read_map()
	set_task(0.5, "task_tick", TASK_TICK, _, _, "b")
	set_task(1.0, "task_hud", TASK_HUD, _, _, "b")
	// (gm_botnav reads its mesh in its plugin_cfg: the open places after it)
	set_task(2.0, "task_spots", TASK_SPOTS)
	set_task(1.0, "task_nobuy")
	set_task(4.0, "task_nobuy")
}

public plugin_end()
{
	restore_ff()
}

// buying is the warden's business here: off
public task_nobuy()
{
	if (g_pBuyTime && get_pcvar_float(g_pBuyTime) != 0.0)
		set_pcvar_float(g_pBuyTime, 0.0)
}

/* ---- reading the map ------------------------------------------------------------- */

read_map()
{
	new ent = -1, key[16], list[256], name[64]
	new Trie:waits = TrieCreate()
	// (door waits and equips that hand out guns, by entity, before the trie's let go)
	for (new e = g_MaxPlayers + 1; e < global_get(glb_maxEntities); e++)
	{
		if (!pev_valid(e))
			continue
		formatex(key, charsmax(key), "w%d", e)
		if (TrieGetString(g_MmTargets, key, list, charsmax(list)))
			TrieSetString(waits, key, list)
		formatex(key, charsmax(key), "g%d", e)
		if (TrieGetString(g_MmTargets, key, list, charsmax(list)))
			TrieSetString(waits, key, list)
	}
	// the managers' targets under their names now
	new Trie:named = TrieCreate()
	while ((ent = engfunc(EngFunc_FindEntityByString, ent, "classname", "multi_manager")) > 0)
	{
		formatex(key, charsmax(key), "#%d", ent)
		if (!TrieGetString(g_MmTargets, key, list, charsmax(list)))
			continue
		pev(ent, pev_targetname, name, charsmax(name))
		if (name[0])
			TrieSetString(named, name, list)
	}
	TrieDestroy(g_MmTargets)
	g_MmTargets = named

	// T spawns: the cells
	new Float:o[3], Float:sum[3]
	g_TSpawnN = 0
	ent = -1
	while ((ent = engfunc(EngFunc_FindEntityByString, ent, "classname", "info_player_deathmatch")) > 0)
	{
		pev(ent, pev_origin, o)
		if (g_TSpawnN < sizeof g_TSpawn)
		{
			g_TSpawn[g_TSpawnN] = o
			g_TSpawnN++
		}
		sum[0] += o[0]; sum[1] += o[1]; sum[2] += o[2]
	}
	if (g_TSpawnN)
		for (new k = 0; k < 3; k++)
			g_CellAt[k] = sum[k] / float(g_TSpawnN)

	// the cell doors: named doors next to a T spawn, and what opens them
	g_CellDoorN = 0
	g_CellBtnN = 0
	new Float:dsum[3], dn
	for (new s = 0; s < g_TSpawnN; s++)
	{
		new d = -1
		while ((d = engfunc(EngFunc_FindEntityInSphere, d, g_TSpawn[s], 280.0)) > 0)
		{
			if (!is_cell_door_class(d))
				continue
			pev(d, pev_targetname, name, charsmax(name))
			if (!name[0] || in_list(d, g_CellDoor, g_CellDoorN))
				continue
			// every door of that name is a cell door
			new e = -1
			while ((e = engfunc(EngFunc_FindEntityByString, e, "targetname", name)) > 0)
			{
				if (!is_cell_door_class(e) || in_list(e, g_CellDoor, g_CellDoorN) || g_CellDoorN >= sizeof g_CellDoor)
					continue
				g_CellDoor[g_CellDoorN++] = e
				new Float:c[3]
				ent_center(e, c)
				dsum[0] += c[0]; dsum[1] += c[1]; dsum[2] += c[2]
				dn++
			}
			find_openers(name, 0, g_CellBtn, g_CellBtnN, sizeof g_CellBtn)
		}
	}
	read_gates()
	keep_open(waits)
	if (dn)
		for (new k = 0; k < 3; k++)
			g_DoorAt[k] = dsum[k] / float(dn)
	else
		g_DoorAt = g_CellAt

	// guns the map lays out or hands out (a rebel's way to one), breakables near the cells (vents)
	g_GunsN = 0
	ent = -1
	while ((ent = engfunc(EngFunc_FindEntityByString, ent, "classname", "armoury_entity")) > 0 && g_GunsN < sizeof g_Guns)
		g_Guns[g_GunsN++] = ent
	g_EquipN = 0
	ent = -1
	new tgt[64]
	g_GunBtnN = 0
	while ((ent = engfunc(EngFunc_FindEntityByString, ent, "classname", "game_player_equip")) > 0)
	{
		pev(ent, pev_targetname, name, charsmax(name))
		formatex(key, charsmax(key), "g%d", ent)
		if (!name[0] || !TrieKeyExists(waits, key))
			continue
		// buttons that fire it (the activator gets the guns), the cells' own aside
		new btn[8], bn
		find_openers(name, 0, btn, bn, sizeof btn)
		for (new k = 0; k < bn; k++)
			if (!in_list(btn[k], g_CellBtn, g_CellBtnN) && !in_list(btn[k], g_GunBtn, g_GunBtnN) && g_GunBtnN < sizeof g_GunBtn)
				g_GunBtn[g_GunBtnN++] = btn[k]
		// walked-into triggers that fire it, straight or through a manager
		new t = -1
		while ((t = engfunc(EngFunc_FindEntityByString, t, "classname", "trigger_multiple")) > 0)
		{
			pev(t, pev_target, tgt, charsmax(tgt))
			if (tgt[0] && (equal(tgt, name) || mm_has(tgt, name)) && g_EquipN < sizeof g_Equip && !in_list(t, g_Equip, g_EquipN))
				g_Equip[g_EquipN++] = t
		}
		t = -1
		while ((t = engfunc(EngFunc_FindEntityByString, t, "classname", "trigger_once")) > 0)
		{
			pev(t, pev_target, tgt, charsmax(tgt))
			if (tgt[0] && (equal(tgt, name) || mm_has(tgt, name)) && g_EquipN < sizeof g_Equip && !in_list(t, g_Equip, g_EquipN))
				g_Equip[g_EquipN++] = t
		}
	}
	TrieDestroy(waits)
	g_VentN = 0
	ent = -1
	while ((ent = engfunc(EngFunc_FindEntityByString, ent, "classname", "func_breakable")) > 0 && g_VentN < sizeof g_Vent)
	{
		new Float:mn[3], Float:mx[3], Float:c[3]
		pev(ent, pev_absmin, mn)
		pev(ent, pev_absmax, mx)
		ent_center(ent, c)
		new Float:hp
		pev(ent, pev_health, hp)
		// (small, breakable by a knife in a while, by a cell)
		if (hp <= 0.0 || hp > 300.0 || mx[0] - mn[0] > 160.0 || mx[1] - mn[1] > 160.0 || mx[2] - mn[2] > 160.0)
			continue
		if (pev(ent, pev_spawnflags) & 1)	// only triggered
			continue
		new Float:best = 9999.0
		for (new s = 0; s < g_TSpawnN; s++)
			best = floatmin(best, get_distance_f(c, g_TSpawn[s]))
		if (best < 700.0)
			g_Vent[g_VentN++] = ent
	}
	new map[32]
	get_mapname(map, charsmax(map))
	log_amx("Jailbreak on %s: %d T spawns, %d cell doors, %d cell buttons, %d guns laid out, %d equip triggers, %d gun buttons, %d vents, %d gates",
		map, g_TSpawnN, g_CellDoorN, g_CellBtnN, g_GunsN, g_EquipN, g_GunBtnN, g_VentN, g_GateN)
	jlog("map %s tspawns %d doors %d buttons %d guns %d equips %d gunbuttons %d vents %d", map, g_TSpawnN, g_CellDoorN, g_CellBtnN, g_GunsN, g_EquipN, g_GunBtnN, g_VentN)
}

// Cell doors that shut again by themselves (a wait of a minute: the prisoners slow to come out
// shut back in) stay open once opened, as Jailbreak servers have them: CBaseToggle's m_flWait
// set to -1, found by the map's own value (the offset differs between builds)
keep_open(Trie:waits)
{
	new key[16], v[16], kept
	for (new i = 0; i < g_CellDoorN; i++)
	{
		new d = g_CellDoor[i]
		formatex(key, charsmax(key), "w%d", d)
		if (!TrieGetString(waits, key, v, charsmax(v)))
			continue
		new Float:wait = str_to_float(v)
		if (wait < 0.0)
			continue
		for (new off = 40; off <= 50; off++)
		{
			new Float:got = get_pdata_float(d, off, 4)
			if (got == wait && wait != 0.0)
			{
				set_pdata_float(d, off, -1.0, 4)
				kept++
				break
			}
		}
	}
	if (kept)
		log_amx("Jailbreak: %d cell doors kept open once opened (they shut by themselves)", kept)
}

// Doors with a name that nothing you walk into opens (a button, a manager does): shut, they're
// no way through for the bots (the brain's ls_mode block) - a hatch over a ladder, the cells
read_gates()
{
	g_GateN = 0
	g_BDoorN = 0
	new name[64], cls[32]
	static const DOORS[][] = { "func_door", "func_door_rotating" }
	for (new k = 0; k < sizeof DOORS; k++)
	{
		new d = -1
		while ((d = engfunc(EngFunc_FindEntityByString, d, "classname", DOORS[k])) > 0)
		{
			pev(d, pev_targetname, name, charsmax(name))
			if (!name[0])
				continue
			if (in_list(d, g_CellDoor, g_CellDoorN))
			{
				if (g_GateN < sizeof g_Gate)
					g_Gate[g_GateN++] = d
				continue
			}
			new bool:walk
			new t = -1
			while ((t = engfunc(EngFunc_FindEntityByString, t, "target", name)) > 0 && !walk)
			{
				pev(t, pev_classname, cls, charsmax(cls))
				if (equal(cls, "trigger_multiple") || equal(cls, "trigger_once"))
					walk = true
			}
			if (walk)
				continue
			new Float:mn[3], Float:mx[3]
			pev(d, pev_absmin, mn)
			pev(d, pev_absmax, mx)
			// a hatch (flat, over a ladder or a drop): blocked while shut
			if (mx[2] - mn[2] <= 16.0 && (mx[0] - mn[0] > 24.0 || mx[1] - mn[1] > 24.0))
			{
				if (g_GateN < sizeof g_Gate)
					g_Gate[g_GateN++] = d
				continue
			}
			// a door a button opens: the bots press it on their way through (press_doors)
			if (g_BDoorN < sizeof g_BDoor)
			{
				new n
				find_openers(name, 0, g_BDoorBtn[g_BDoorN], n, sizeof g_BDoorBtn[])
				if (n)
				{
					g_BDoorBtnN[g_BDoorN] = n
					g_BDoor[g_BDoorN++] = d
				}
			}
		}
	}
}

// A bot guard at a shut door a button opens presses its button (the nearest one, within reach of
// where it stands): the brain walks into such doors and waits
press_doors()
{
	new Float:c[3], Float:o[3], Float:b[3]
	for (new i = 0; i < g_BDoorN; i++)
	{
		new d = g_BDoor[i]
		if (!pev_valid(d) || ExecuteHam(Ham_GetToggleState, d) != 1)
			continue
		ent_center(d, c)
		for (new id = 1; id <= g_MaxPlayers; id++)
		{
			if (!is_user_alive(id) || !is_user_bot(id))
				continue
			// (guards; rebels on their way somewhere too)
			if (get_user_team(id) != CT_TEAM && !(get_user_team(id) == T_TEAM && (g_Rebel[id] || g_PlanSince[id] > 0.0)))
				continue
			pev(id, pev_origin, o)
			if (floatabs(o[2] - c[2]) > 90.0 || get_distance_f(o, c) > 170.0)
				continue
			new best, Float:bd = 220.0
			for (new k = 0; k < g_BDoorBtnN[i]; k++)
			{
				ent_center(g_BDoorBtn[i][k], b)
				new Float:dd = get_distance_f(o, b)
				if (dd < bd)
				{
					bd = dd
					best = g_BDoorBtn[i][k]
				}
			}
			if (best)
			{
				ent_center(best, b)
				lsbot_look_at(id, b, 1.0)
				dllfunc(DLLFunc_Use, best, id)
				jlog("door_pressed %d door %d", id, d)
				break
			}
		}
	}
}

// (every couple of seconds: the shut ones blocked a few seconds more)
block_gates()
{
	if (!lsbot_api_version())
		return
	for (new i = 0; i < g_GateN; i++)
	{
		new d = g_Gate[i]
		if (pev_valid(d) && ExecuteHam(Ham_GetToggleState, d) == 1)
			server_cmd("ls_mode block %d 4", d)
	}
}

bool:is_cell_door_class(e)
{
	new cls[32]
	pev(e, pev_classname, cls, charsmax(cls))
	return equal(cls, "func_door") || equal(cls, "func_door_rotating") || equal(cls, "func_wall_toggle")
		|| equal(cls, "func_breakable") || equal(cls, "func_train")
}

bool:mm_has(const mm[], const target[])
{
	new list[256], one[64]
	if (!TrieGetString(g_MmTargets, mm, list, charsmax(list)))
		return false
	while (list[0])
	{
		strtok(list, one, charsmax(one), list, charsmax(list), ' ')
		if (equal(one, target))
			return true
	}
	return false
}

// What fires `name`: buttons straight away, or through managers and relays (a few steps back)
find_openers(const name[], depth, out[], &n, maxn)
{
	if (depth > 3)
		return
	new e = -1, cls[32], tname[64]
	while ((e = engfunc(EngFunc_FindEntityByString, e, "target", name)) > 0)
	{
		pev(e, pev_classname, cls, charsmax(cls))
		if (equal(cls, "func_button") || equal(cls, "func_rot_button"))
		{
			if (!in_list(e, out, n) && n < maxn)
				out[n++] = e
		}
		else if (equal(cls, "trigger_relay") || equal(cls, "multisource") || equal(cls, "multi_manager"))
		{
			pev(e, pev_targetname, tname, charsmax(tname))
			if (tname[0])
				find_openers(tname, depth + 1, out, n, maxn)
		}
	}
	// managers name their targets as keys
	new mm = -1
	while ((mm = engfunc(EngFunc_FindEntityByString, mm, "classname", "multi_manager")) > 0)
	{
		pev(mm, pev_targetname, tname, charsmax(tname))
		if (tname[0] && mm_has(tname, name))
			find_openers(tname, depth + 1, out, n, maxn)
	}
}

bool:in_list(v, const list[], n)
{
	for (new i = 0; i < n; i++)
		if (list[i] == v)
			return true
	return false
}

ent_center(e, Float:c[3])
{
	new Float:mn[3], Float:mx[3]
	pev(e, pev_absmin, mn)
	pev(e, pev_absmax, mx)
	for (new k = 0; k < 3; k++)
		c[k] = (mn[k] + mx[k]) * 0.5
}

// Open places a walk from the cells: where orders send the prisoners
public task_spots()
{
	g_Mesh = !g_NoNav && botnav_has_mesh() != 0
	g_SpotN = 0
	if (!g_Mesh || !g_TSpawnN)
	{
		// (no mesh: the guards' spawns)
		new ent = -1, Float:o[3]
		while ((ent = engfunc(EngFunc_FindEntityByString, ent, "classname", "info_player_start")) > 0 && g_SpotN < sizeof g_Spot)
		{
			pev(ent, pev_origin, o)
			g_Spot[g_SpotN++] = o
		}
		jlog("spots %d (spawns, no mesh)", g_SpotN)
		return
	}
	press_spot()
	botnav_flood(0, g_TSpawn[0], 1)
	new n = botnav_area_count()
	new Float:c[3], Float:lo[3], Float:hi[3]
	// (a sample over the mesh: big areas 500-3500 units' walk from the cells, apart from each other)
	for (new tries = 0; tries < 3 && g_SpotN < 12; tries++)
	{
		new Float:minSize = tries == 0 ? 160.0 : (tries == 1 ? 96.0 : 48.0)
		for (new i = 0; i < n && g_SpotN < sizeof g_Spot; i++)
		{
			new Float:d = botnav_flood_dist(0, i)
			if (d < 500.0 || d > 3500.0)
				continue
			botnav_area_box(i, lo, hi)
			if (hi[0] - lo[0] < minSize || hi[1] - lo[1] < minSize)
				continue
			botnav_area(i, c)
			new bool:near
			for (new s = 0; s < g_SpotN && !near; s++)
				if (get_distance_f(c, g_Spot[s]) < 350.0)
					near = true
			// (not in a cell)
			for (new s = 0; s < g_TSpawnN && !near; s++)
				if (get_distance_f(c, g_TSpawn[s]) < 250.0)
					near = true
			if (near)
				continue
			c[2] += 20.0
			// (not in water: a pool's floor is on the mesh, and a prisoner told to stay there drowns)
			new Float:head[3]
			head = c
			head[2] += 40.0
			if (engfunc(EngFunc_PointContents, c) == CONTENTS_WATER || engfunc(EngFunc_PointContents, head) == CONTENTS_WATER)
				continue
			g_Spot[g_SpotN++] = c
		}
	}
	jlog("spots %d (mesh)", g_SpotN)
	find_secrets()
	find_posts()
}

// Fake walls: a func_illusionary that looks like a wall (not see-through, standing up, thin) with the
// nav's floor going through it - a secret way. Where it leads (the side further from the cells) is a
// rebel's hiding place. (slot 0: the flood from the cells)
find_secrets()
{
	g_SecretN = 0
	new ent = -1, Float:mn[3], Float:mx[3], Float:lo[3], Float:hi[3]
	new n = botnav_area_count()
	while ((ent = engfunc(EngFunc_FindEntityByString, ent, "classname", "func_illusionary")) > 0 && g_SecretN < sizeof g_Secret)
	{
		new Float:amt
		pev(ent, pev_renderamt, amt)
		if (pev(ent, pev_rendermode) != kRenderNormal && amt < 200.0)
			continue
		pev(ent, pev_absmin, mn)
		pev(ent, pev_absmax, mx)
		new Float:sx = mx[0] - mn[0], Float:sy = mx[1] - mn[1]
		if (mx[2] - mn[2] < 56.0 || floatmin(sx, sy) > 40.0 || floatmax(sx, sy) < 40.0)
			continue
		// (the floor runs through it)
		new bool:thru
		for (new i = 0; i < n && !thru; i++)
		{
			botnav_area_box(i, lo, hi)
			if (hi[0] < mn[0] || lo[0] > mx[0] || hi[1] < mn[1] || lo[1] > mx[1])
				continue
			if (floatabs(lo[2] - mn[2]) < 24.0 || floatabs(hi[2] - mn[2]) < 24.0)
				thru = true
		}
		if (!thru)
			continue
		// both sides; the one further from the cells
		new Float:c[3], Float:side[2][3], Float:best = -1.0, bi = -1
		ent_center(ent, c)
		for (new k = 0; k < 2; k++)
		{
			side[k] = c
			side[k][2] = mn[2] + 36.0
			if (sx < sy)
				side[k][0] += k ? 80.0 : -80.0
			else
				side[k][1] += k ? 80.0 : -80.0
			new a = botnav_area_at(side[k])
			if (a < 0)
				continue
			new Float:d = botnav_flood_dist(0, a)
			if (d > best)
			{
				best = d
				bi = k
			}
		}
		if (bi < 0 || best < 0.0)
			continue
		g_Secret[g_SecretN++] = side[bi]
	}
	jlog("secrets %d", g_SecretN)
}

// Guards' posts: the cell doors, the armories (the guns a rebel would go for, near the cells first)
// and the narrow ways between the cells and the yard (slot 0: the flood from the cells)
find_posts()
{
	g_PostN = 0
	new Float:p[3], Float:c[3]
	// the cell doors: just outside them
	if (g_CellDoorN && nearest_area_out(g_DoorAt, p))
		add_post(p, POST_DOORS)
	// armories: guns laid out or handed out, in bunches
	new Float:gp[48][3], Float:gd[48], gn
	for (new i = 0; i < g_GunsN + g_EquipN + g_GunBtnN && gn < sizeof gp; i++)
	{
		new e = i < g_GunsN ? g_Guns[i] : (i < g_GunsN + g_EquipN ? g_Equip[i - g_GunsN] : g_GunBtn[i - g_GunsN - g_EquipN])
		if (!pev_valid(e))
			continue
		if (i < g_GunsN)
			pev(e, pev_origin, c)
		else
			ent_center(e, c)
		new a = botnav_area_at(c)
		if (a < 0 || botnav_flood_dist(0, a) < 0.0)
			continue
		gp[gn] = c
		gd[gn] = botnav_flood_dist(0, a)
		gn++
	}
	for (new tries = 0; tries < 3; tries++)
	{
		// (the nearest bunch to the cells not taken yet)
		new bi = -1, Float:bd = 999999.0
		for (new i = 0; i < gn; i++)
			if (gd[i] >= 0.0 && gd[i] < bd)
			{
				bd = gd[i]
				bi = i
			}
		if (bi < 0)
			break
		new Float:sum[3], m
		new Float:at[3]
		at = gp[bi]
		for (new i = 0; i < gn; i++)
			if (gd[i] >= 0.0 && get_distance_f(gp[i], at) < 500.0)
			{
				sum[0] += gp[i][0]; sum[1] += gp[i][1]; sum[2] += gp[i][2]
				gd[i] = -1.0
				m++
			}
		for (new k = 0; k < 3; k++)
			c[k] = sum[k] / float(m)
		if (nearest_area_out(c, p))
			add_post(p, POST_ARMORY)
	}
	// choke points: the first narrow area on the way from the cell doors to the yard
	new Float:pts[96]
	for (new s = 0; s < g_SpotN && s < 6; s++)
	{
		new np = botnav_route(g_DoorAt, g_Spot[s], pts, 32)
		new Float:walked, Float:last[3]
		last = g_DoorAt
		for (new i = 0; i < np; i++)
		{
			new Float:q[3]
			q[0] = pts[i * 3]; q[1] = pts[i * 3 + 1]; q[2] = pts[i * 3 + 2]
			walked += get_distance_f(last, q)
			last = q
			if (walked < 300.0)
				continue
			if (walked > 1500.0)
				break
			new a = botnav_area_at(q)
			if (a < 0)
				continue
			new Float:lo[3], Float:hi[3]
			botnav_area_box(a, lo, hi)
			if (floatmin(hi[0] - lo[0], hi[1] - lo[1]) <= 64.0 && floatmax(hi[0] - lo[0], hi[1] - lo[1]) <= 160.0)
			{
				q[2] += 20.0
				add_post(q, POST_CHOKE)
				break
			}
		}
	}
	new kinds[3]
	for (new i = 0; i < g_PostN; i++)
		kinds[g_PostKind[i]]++
	jlog("posts doors %d armory %d choke %d", kinds[POST_DOORS], kinds[POST_ARMORY], kinds[POST_CHOKE])
}

add_post(const Float:p[3], kind)
{
	if (g_PostN >= sizeof g_Post)
		return
	for (new i = 0; i < g_PostN; i++)
		if (get_distance_f(p, g_Post[i]) < 400.0)
			return
	g_Post[g_PostN] = p
	g_PostKind[g_PostN++] = kind
}

// The middle of the nearest area to a point, outside the cells, that the flood from the cells reaches
bool:nearest_area_out(const Float:at[3], Float:out[3])
{
	new n = botnav_area_count(), Float:c[3], Float:bd = 600.0, bool:got
	for (new i = 0; i < n; i++)
	{
		if (botnav_flood_dist(0, i) < 0.0)
			continue
		botnav_area(i, c)
		new Float:d = get_distance_f(c, at)
		if (d >= bd)
			continue
		new bool:cell
		for (new t = 0; t < g_TSpawnN && !cell; t++)
			if (get_distance_f(c, g_TSpawn[t]) < 180.0)
				cell = true
		if (cell)
			continue
		bd = d
		out = c
		got = true
	}
	if (got)
		out[2] += 20.0
	return got
}

/* ---- rounds ------------------------------------------------------------------------- */

public ev_new_round()
{
	// (the teams evened out here: the new round's respawn comes after this, as the game's own
	// team balance does)
	if (get_pcvar_num(g_pOn))
		task_balance()
	g_Live = false
	g_Warden = 0
	g_CellsOpen = false
	g_OpenHow = OPEN_NO
	g_Order = O_CELLS
	g_OrderSerial++
	g_OrderByBot = false
	g_PlanStep = 0
	g_LrCount = 0
	g_LrOffered = 0
	g_DuelOn = false
	g_RaceN = 0
	restore_ff()
	remove_task(TASK_WARDEN)
	remove_task(TASK_DOORS)
	for (new id = 1; id <= g_MaxPlayers; id++)
	{
		g_Rebel[id] = false
		g_Plan[id] = P_NONE
		g_Hunt[id] = 0
		g_Sent[id] = 0
		g_OutSince[id] = 0.0
		g_IgnBits[id] = 0
		g_Boxed[id] = false
		g_GuardPost[id] = -1
		g_PostUntil[id] = 0.0
		g_VentStep[id] = 0
		if (is_user_connected(id) && is_user_bot(id))
			lsbot_stop(id)
	}
	if (lsbot_api_version())
		server_cmd("ls_mode reset all")
}

public ev_round_start()
{
	if (!get_pcvar_num(g_pOn))
		return
	// (the bots came in after the first round's balance: once, the round again with fair teams)
	if (!g_Day && !g_Restarted && unbalanced())
	{
		g_Restarted = true
		server_cmd("sv_restart 1")
		return
	}
	g_Live = true
	g_Day++
	g_RoundStart = get_gametime()
	g_Freeday = g_Day == 1 && get_pcvar_num(g_pFirstFd) != 0
	g_OrderSerial++
	g_OrderAt = g_RoundStart
	g_StatOrders = 0; g_StatObeyed = 0; g_StatChecked = 0
	new tb, th, cb, ch
	for (new id = 1; id <= g_MaxPlayers; id++)
	{
		if (!is_user_alive(id))
			continue
		new team = get_user_team(id)
		if (team == T_TEAM)
			is_user_bot(id) ? tb++ : th++
		else if (team == CT_TEAM)
			is_user_bot(id) ? cb++ : ch++
		g_StayAt[id] = Float:{0.0, 0.0, 0.0}
		if (team == T_TEAM && is_user_bot(id))
			roll_plan(id)
	}
	if (g_Day == 1)
	{
		new map[32]
		get_mapname(map, charsmax(map))
		jlog("map %s tspawns %d doors %d buttons %d guns %d equips %d vents %d spots %d", map, g_TSpawnN, g_CellDoorN, g_CellBtnN, g_GunsN, g_EquipN, g_VentN, g_SpotN)
	}
	jlog("day %d start freeday %d prisoners %d+%dh guards %d+%dh", g_Day, g_Freeday, tb, th, cb, ch)
	say_all("^4Day %d^1 begins.%s Say ^4/jb^1 for the rules.", g_Day, g_Freeday ? " It's a ^4freeday^1." : "")
	set_task(floatmax(get_pcvar_float(g_pWardenWait), 1.0), "task_pick_warden", TASK_WARDEN)
	if (g_Freeday)
		set_order(O_FREEDAY, 0, Float:{0.0, 0.0, 0.0})
}

public ev_round_end()
{
	g_Live = false
	restore_ff()
	// (the duel's last kill ends the round before the kill's own hook runs: who's still up won it)
	if (g_DuelOn)
		end_duel(!is_user_alive(g_Duel[0]) ? g_Duel[1] : (!is_user_alive(g_Duel[1]) ? g_Duel[0] : 0), "the round ended")
}

public ev_t_win()
{
	round_result("prisoners")
}

public ev_ct_win()
{
	round_result("guards")
}

public ev_draw()
{
	round_result("draw")
}

round_result(const who[])
{
	if (!g_Day)
		return
	new ta, ca
	for (new id = 1; id <= g_MaxPlayers; id++)
		if (is_user_alive(id))
			get_user_team(id) == T_TEAM ? ta++ : (get_user_team(id) == CT_TEAM ? ca++ : 0)
	jlog("day %d end winner %s prisoners_alive %d guards_alive %d secs %.0f orders %d obey_checks %d obeyed %d cells %s",
		g_Day, who, ta, ca, get_gametime() - g_RoundStart, g_StatOrders, g_StatChecked, g_StatObeyed, OPEN_ID[g_OpenHow])
}

// One guard for every gm_jb_ratio prisoners: bots move first; freekillers at the limit go to the prisoners
public task_balance()
{
	new ratio = max(get_pcvar_num(g_pRatio), 1)
	new players[32], n, t, ct
	for (new id = 1; id <= g_MaxPlayers; id++)
	{
		if (!is_user_connected(id))
			continue
		new team = get_user_team(id)
		if (team != T_TEAM && team != CT_TEAM)
			continue
		players[n++] = id
		if (g_FkMove[id] && team == CT_TEAM)
		{
			move_team(id, T_TEAM)
			say_all("^3%n^1 freekilled too often: a prisoner from now on.", id)
			g_FkMove[id] = false
			g_Freekills[id] = 0
			team = T_TEAM
		}
		team == T_TEAM ? t++ : ct++
	}
	new total = t + ct
	if (total < 2)
		return
	new want = max(1, (total + ratio) / (ratio + 1))
	// too many guards: bots first (not the warden-to-be), then people who came last
	while (ct > want)
	{
		new pick = pick_mover(players, n, CT_TEAM)
		if (!pick)
			break
		move_team(pick, T_TEAM)
		ct--; t++
	}
	while (ct < want)
	{
		new pick = pick_mover(players, n, T_TEAM)
		if (!pick)
			break
		move_team(pick, CT_TEAM)
		ct++; t--
	}
}

bool:unbalanced()
{
	new ratio = max(get_pcvar_num(g_pRatio), 1), t, ct
	for (new id = 1; id <= g_MaxPlayers; id++)
		if (is_user_connected(id))
			get_user_team(id) == T_TEAM ? t++ : (get_user_team(id) == CT_TEAM ? ct++ : 0)
	return t + ct >= 2 && ct != max(1, (t + ct + ratio) / (ratio + 1))
}

// During a round: bots who are dead (or just joined) go where they're needed
balance_dead()
{
	new ratio = max(get_pcvar_num(g_pRatio), 1)
	new t, ct, deadT, deadCT
	for (new id = 1; id <= g_MaxPlayers; id++)
	{
		if (!is_user_connected(id))
			continue
		new team = get_user_team(id)
		if (team == T_TEAM)
		{
			t++
			if (!is_user_alive(id) && is_user_bot(id))
				deadT = id
		}
		else if (team == CT_TEAM)
		{
			ct++
			if (!is_user_alive(id) && is_user_bot(id) && !g_FkMove[id])
				deadCT = id
		}
	}
	if (t + ct < 2)
		return
	new want = max(1, (t + ct + ratio) / (ratio + 1))
	if (ct > want && deadCT)
		move_team(deadCT, T_TEAM)
	else if (ct < want && deadT)
		move_team(deadT, CT_TEAM)
}

pick_mover(const players[], n, from)
{
	new bots[32], bn, people[32], pn
	for (new i = 0; i < n; i++)
	{
		new id = players[i]
		if (!is_user_connected(id) || get_user_team(id) != from)
			continue
		if (is_user_bot(id))
			bots[bn++] = id
		else if (from == T_TEAM || g_Freekills[id] > 0)
			people[pn++] = id
	}
	if (bn)
		return bots[random(bn)]
	// (people move from guards only when they've freekilled, and to guards only if there's no bot)
	if (pn && from == T_TEAM)
		return people[random(pn)]
	if (pn)
		return people[random(pn)]
	return 0
}

move_team(id, team)
{
	if (team == T_TEAM)
		cs_set_user_team(id, CS_TEAM_T, CsInternalModel:random_num(_:CS_T_TERROR, _:CS_T_GUERILLA))
	else
		cs_set_user_team(id, CS_TEAM_CT, CsInternalModel:random_num(_:CS_CT_URBAN, _:CS_CT_GIGN))
}

/* ---- spawning, guns ------------------------------------------------------------------- */

public fw_spawn_post(id)
{
	if (!is_user_alive(id) || !get_pcvar_num(g_pOn))
		return
	g_Rebel[id] = false
	set_user_rendering(id)
	remove_task(TASK_EQUIP + id)
	// (after the map's own equip at spawn)
	set_task(0.2, "task_equip", TASK_EQUIP + id)
	if (is_user_bot(id))
	{
		g_IgnBits[id] = 0
		g_Sent[id] = 0
		if (!g_NoPeople)
			formatex(g_Persona[id], charsmax(g_Persona[]), "temper%d_ego%d_warmth%d", people_get(id, "temper"), people_get(id, "ego"), people_get(id, "warmth"))
	}
}

public task_equip(task)
{
	new id = task - TASK_EQUIP
	if (!is_user_alive(id))
		return
	jlog("equip %d team %d", id, get_user_team(id))
	g_Giving[id] = true
	strip_user_weapons(id)
	give_item(id, "weapon_knife")
	if (get_user_team(id) == CT_TEAM)
	{
		give_item(id, "weapon_m4a1")
		give_item(id, "weapon_deagle")
		cs_set_user_bpammo(id, CSW_M4A1, 90)
		cs_set_user_bpammo(id, CSW_DEAGLE, 35)
		cs_set_user_armor(id, 100, CS_ARMOR_VESTHELM)
	}
	else
	{
		cs_set_user_armor(id, 0, CS_ARMOR_NONE)
		if (is_user_bot(id))
			lsbot_block_pickup(id, LSB_FOREVER)
	}
	cs_set_user_money(id, 0, 0)
	g_Giving[id] = false
	pev(id, pev_origin, g_SpawnAt[id])
}

/* ---- the warden ------------------------------------------------------------------------ */

public task_pick_warden()
{
	if (!g_Live || (g_Warden && is_user_alive(g_Warden)))
		return
	new guards[32], n, people[32], pn
	for (new id = 1; id <= g_MaxPlayers; id++)
		if (is_user_alive(id) && get_user_team(id) == CT_TEAM)
		{
			guards[n++] = id
			if (!is_user_bot(id))
				people[pn++] = id
		}
	if (!n)
		return
	// (a person half the time when there is one: most like to be it, some don't)
	new pick = pn && random_num(0, 1) ? people[random(pn)] : guards[random(n)]
	make_warden(pick, "picked")
}

make_warden(id, const how[])
{
	new old = g_Warden
	g_Warden = id
	g_WardenBot = is_user_bot(id) != 0
	g_PressSince = 0.0
	g_PressNear = 0.0
	g_NextOrderAt = get_gametime() + 2.0
	if (old && old != id && is_user_bot(old))
		guard_reset(old)
	say_all("^3%n^1 is the warden (%s).", id, how)
	jlog("warden %d bot %d how %s t %.1f", id, g_WardenBot, how, get_gametime() - g_RoundStart)
	if (!g_WardenBot)
	{
		client_print(id, print_center, "You are the warden: say /menu for orders")
		set_task(0.3, "task_menu", id)
	}
	else if (!g_NoChat)
		botchat_say_now(id, "jb_warden", 0, false)
}

public task_menu(id)
{
	if (is_user_alive(id) && id == g_Warden)
		warden_menu(id)
}

/* ---- orders ---------------------------------------------------------------------------- */

set_order(order, by, const Float:pos[3])
{
	// (how the last one went, for the numbers)
	tally_obeyed()
	if (g_Order == O_BOX && order != O_BOX)
		restore_ff()
	g_Order = order
	g_OrderAt = get_gametime()
	g_OrderPos = pos
	g_OrderSerial++
	g_OrderByBot = by && (by == g_Warden ? g_WardenBot : is_user_bot(by) != 0)
	g_StatOrders++
	g_RaceN = 0
	for (new id = 1; id <= g_MaxPlayers; id++)
	{
		g_RaceIn[id] = 0
		g_OutSince[id] = 0.0
		g_WayAt[id] = 0.0
		g_WayWas[id] = 0.0
		g_WayNow[id] = 0.0
		if (is_user_alive(id))
			pev(id, pev_origin, g_StayAt[id])
	}
	if (order == O_FOLLOW)
	{
		// (time to catch up: the farthest prisoner's walk)
		new Float:far, Float:wo[3]
		if (by)
			pev(by, pev_origin, wo)
		for (new id = 1; id <= g_MaxPlayers; id++)
			if (obeying(id))
			{
				new Float:o[3]
				pev(id, pev_origin, o)
				far = floatmax(far, get_distance_f(o, wo))
			}
		g_FollowGrace = floatclamp(far / 180.0 + 15.0, 20.0, 60.0)
	}
	if (order == O_RACE)
	{
		new Float:far
		for (new id = 1; id <= g_MaxPlayers; id++)
			if (obeying(id))
			{
				new Float:o[3]
				pev(id, pev_origin, o)
				far = floatmax(far, get_distance_f(o, pos))
			}
		g_RaceEnd = get_gametime() + floatclamp(far / 160.0 + 8.0, 12.0, 40.0)
	}
	if (order == O_BOX)
	{
		// (a few rounds of it, not to the last man: two down or half a minute)
		g_BoxEnd = get_gametime() + 30.0
		g_BoxLeft = 0
		for (new id = 1; id <= g_MaxPlayers; id++)
			if (obeying(id))
				g_BoxLeft++
		g_BoxLeft = max(1, g_BoxLeft - 2)
		if (g_pFF && !g_FFSet)
		{
			g_FFWas = get_pcvar_num(g_pFF)
			g_FFSet = true
			set_pcvar_num(g_pFF, 1)
		}
	}
	if (order == O_FREEDAY)
		g_Freeday = true
	new who[32]
	if (by)
		get_user_name(by, who, charsmax(who))
	else
		copy(who, charsmax(who), "the prison")
	say_all("^3%s^1: ^4%s^1", who, ORDER_NAME[order])
	set_hudmessage(255, 200, 60, -1.0, 0.25, 0, 0.0, 4.0, 0.2, 0.5, -1)
	ShowSyncHudMsg(0, g_HudBig, "%s", ORDER_NAME[order])
	jlog("order %s by %d bot %d t %.1f", ORDER_ID[order], by, g_OrderByBot, get_gametime() - g_RoundStart)
}

tally_obeyed()
{
	if (g_Order != O_STAY && g_Order != O_FOLLOW && g_Order != O_GOTO && g_Order != O_RACE)
		return
	if (get_gametime() - g_OrderAt < 8.0)
		return
	new ok, all
	for (new id = 1; id <= g_MaxPlayers; id++)
	{
		if (!is_user_alive(id) || get_user_team(id) != T_TEAM)
			continue
		all++
		if (!g_Rebel[id])
			ok++
	}
	g_StatChecked += all
	g_StatObeyed += ok
	jlog("order_done %s obeyed %d of %d", ORDER_ID[g_Order], ok, all)
}

bool:obeying(id)
{
	return is_user_alive(id) && get_user_team(id) == T_TEAM && !g_Rebel[id] && !(g_DuelOn && id == g_Duel[0])
}

open_cells(by, how)
{
	if (g_CellsOpen)
		return
	g_Forcing = true
	if (g_CellBtnN)
		dllfunc(DLLFunc_Use, g_CellBtn[0], by ? by : g_CellBtn[0])
	g_Forcing = false
	// (the doors themselves, for a map whose button didn't move them all - a moment later: a
	// manager's delays first)
	remove_task(TASK_DOORS)
	set_task(g_CellBtnN ? 3.0 : 0.1, "task_doors", TASK_DOORS)
	cells_opened(how, by)
}

cells_opened(how, by)
{
	if (g_CellsOpen || !g_Live)
		return
	g_CellsOpen = true
	g_OpenHow = how
	g_OpenAt = get_gametime()
	jlog("cells_open how %s by %d t %.1f", OPEN_ID[how], by, g_OpenAt - g_RoundStart)
	say_all("The cells are ^4open^1.")
	// (every cell door, a moment later: jb_temple's upper cells have a button of their own, and a
	// warden's press opened only the lower ones - their prisoners shut in, "not following")
	if (!task_exists(TASK_DOORS))
		set_task(3.0, "task_doors", TASK_DOORS)
	if (g_Order == O_CELLS)
	{
		if (g_Freeday)
			set_order(O_FREEDAY, by, Float:{0.0, 0.0, 0.0})
		else
		{
			g_Order = O_NONE
			g_OrderSerial++
		}
	}
	g_NextOrderAt = get_gametime() + random_float(1.0, 3.0)
}

public task_doors()
{
	for (new i = 0; i < g_CellDoorN; i++)
	{
		new cls[32]
		pev(g_CellDoor[i], pev_classname, cls, charsmax(cls))
		// (CBaseToggle's m_toggle_state: 1 at the bottom, shut)
		if ((equal(cls, "func_door") || equal(cls, "func_door_rotating")) && ExecuteHam(Ham_GetToggleState, g_CellDoor[i]) == 1)
			dllfunc(DLLFunc_Use, g_CellDoor[i], g_CellDoor[i])
	}
}

public fw_button_use_post(ent, caller, activator, use_type, Float:value)
{
	if (!g_Live || g_CellsOpen || g_Forcing || !in_list(ent, g_CellBtn, g_CellBtnN))
		return
	new who = activator >= 1 && activator <= g_MaxPlayers ? activator : 0
	cells_opened(who && is_user_bot(who) ? OPEN_BOT : (who ? OPEN_HUMAN : OPEN_AUTO), who)
	if (who && get_user_team(who) == T_TEAM && !g_Freeday)
		make_rebel(who, "opened the cells")
}

public fw_door_use_post(ent, caller, activator, use_type, Float:value)
{
	if (!g_Live || g_CellsOpen || g_Forcing || !in_list(ent, g_CellDoor, g_CellDoorN))
		return
	new who = activator >= 1 && activator <= g_MaxPlayers ? activator : 0
	cells_opened(who && is_user_bot(who) ? OPEN_BOT : (who ? OPEN_HUMAN : OPEN_AUTO), who)
}

/* ---- rebels, freekills ----------------------------------------------------------------- */

make_rebel(id, const why[])
{
	if (!is_user_alive(id) || get_user_team(id) != T_TEAM || g_Rebel[id])
		return
	g_Rebel[id] = true
	g_RebelAt[id] = get_gametime()
	copy(g_RebelWhy[id], charsmax(g_RebelWhy[]), why)
	say_all("^3%n^1 is a ^3rebel^1 (%s).", id, why)
	new Float:at[3]
	pev(id, pev_origin, at)
	jlog("rebel %d bot %d why %s plan %s t %.1f traits %s at %.0f %.0f %.0f", id, is_user_bot(id) != 0, why, PLAN_ID[g_Plan[id]],
		get_gametime() - g_RoundStart, g_Persona[id], at[0], at[1], at[2])
	// a glow: everyone sees who it is
	set_user_rendering(id, kRenderFxGlowShell, 200, 30, 30, kRenderNormal, 12)
	if (is_user_bot(id))
	{
		lsbot_freeze(id, 0.0)
		lsbot_unignore(id, 0)
		g_IgnBits[id] = 0
		lsbot_block_pickup(id, 0.0)
		server_cmd("ls_mode goal_clear %d", id)
		if (!g_NoChat && random_num(0, 2) == 0)
			botchat_say_now(id, "jb_rebel", 0, false)
		rebel_choice(id)
	}
}

public fw_damage(victim, inflictor, attacker, Float:damage, bits)
{
	if (!g_Live || !get_pcvar_num(g_pOn) || attacker < 1 || attacker > g_MaxPlayers || attacker == victim || !is_user_connected(attacker))
		return HAM_IGNORED
	new vt = get_user_team(victim), at = get_user_team(attacker)
	// a duel: only the two of them, only each other
	if (g_DuelOn)
	{
		new bool:vIn = victim == g_Duel[0] || victim == g_Duel[1]
		new bool:aIn = attacker == g_Duel[0] || attacker == g_Duel[1]
		if (vIn != aIn)
			return HAM_SUPERCEDE
		if (vIn && aIn)
			return HAM_IGNORED
	}
	if (vt == at)
	{
		// (boxing: prisoners may hit each other; nobody else on their own side)
		if (vt == T_TEAM && g_Order == O_BOX)
			return HAM_IGNORED
		return HAM_SUPERCEDE
	}
	// (boxing: a swing meant for another prisoner that catches a guard standing too close
	// doesn't count, and doesn't land)
	if (at == T_TEAM && vt == CT_TEAM && !g_Rebel[attacker] && g_Order == O_BOX)
		return HAM_SUPERCEDE
	if (at == T_TEAM && vt == CT_TEAM && !g_Rebel[attacker])
		make_rebel(attacker, "hit a guard")
	if (at == CT_TEAM && vt == T_TEAM)
		g_HurtAt[victim] = get_gametime()
	// a bot guard's shot at a prisoner who isn't a rebel (a stray, or the brain turning on the next
	// one): doesn't land, and the bot's told again to leave them alone. People's are freekills.
	if (at == CT_TEAM && vt == T_TEAM && is_user_bot(attacker) && !g_Rebel[victim])
	{
		g_BlockedHits++
		if (get_gametime() - g_BlockedAt[attacker] > 1.0)
		{
			g_BlockedAt[attacker] = get_gametime()
			jlog("blocked_hit %d on %d order %s", attacker, victim, ORDER_ID[g_Order])
			lsbot_clear_enemy(attacker)
			lsbot_ignore(attacker, victim, LSB_FOREVER)
			g_Hunt[attacker] = 0
		}
		return HAM_SUPERCEDE
	}
	return HAM_IGNORED
}

public fw_add_item_post(id, item)
{
	if (!g_Live || g_Giving[id] || !is_user_alive(id) || get_user_team(id) != T_TEAM || !pev_valid(item))
		return
	new wid = cs_get_weapon_id(item)
	if (wid == CSW_KNIFE || (g_DuelOn && id == g_Duel[0]))
		return
	jlog("got_gun %d weapon %d rebel %d plan %s", id, wid, g_Rebel[id], PLAN_ID[g_Plan[id]])
	if (g_Rebel[id])
		return
	make_rebel(id, "picked up a gun")
}

public fw_killed_post(victim, killer, gib)
{
	if (!get_pcvar_num(g_pOn) || !g_Day)
		return
	set_user_rendering(victim)
	new vt = get_user_team(victim)
	new bool:byPlayer = killer >= 1 && killer <= g_MaxPlayers && killer != victim && is_user_connected(killer)
	if (g_DuelOn && (victim == g_Duel[0] || victim == g_Duel[1]))
	{
		end_duel(victim == g_Duel[0] ? g_Duel[1] : g_Duel[0], "won")
	}
	else if (vt == T_TEAM && byPlayer && get_user_team(killer) == CT_TEAM)
	{
		if (g_Rebel[victim])
			jlog("rebel_caught %d by %d bot %d secs %.1f why %s", victim, killer, is_user_bot(killer) != 0,
				get_gametime() - g_RebelAt[victim], g_RebelWhy[victim])
		else if (g_Live)
		{
			g_Freekills[killer]++
			new lim = get_pcvar_num(g_pFkLimit)
			say_all("^3%n^1 ^3freekilled^1 %n (%d of %d).", killer, victim, g_Freekills[killer], lim)
			set_hudmessage(255, 40, 40, -1.0, 0.32, 0, 0.0, 5.0, 0.1, 0.5, -1)
			ShowSyncHudMsg(killer, g_HudBig, "FREEKILL: %d of %d", g_Freekills[killer], lim)
			jlog("freekill %d bot %d victim %d vbot %d order %s count %d", killer, is_user_bot(killer) != 0, victim,
				is_user_bot(victim) != 0, ORDER_ID[g_Order], g_Freekills[killer])
			if (lim > 0 && g_Freekills[killer] >= lim)
				g_FkMove[killer] = true
		}
	}
	else if (vt == T_TEAM)
	{
		new Float:o[3]
		pev(victim, pev_origin, o)
		jlog("prisoner_died %d killer %d rebel %d order %s at %.0f %.0f %.0f goal %.0f %.0f %.0f", victim, killer, g_Rebel[victim],
			ORDER_ID[g_Order], o[0], o[1], o[2], g_OrderPos[0], g_OrderPos[1], g_OrderPos[2])
	}
	else if (vt == CT_TEAM && byPlayer)
		jlog("guard_killed %d by %d bot %d", victim, killer, is_user_bot(killer) != 0)
	if (victim == g_Warden)
	{
		g_Warden = 0
		if (g_Live)
		{
			say_all("The warden is dead.")
			remove_task(TASK_WARDEN)
			set_task(3.0, "task_pick_warden", TASK_WARDEN)
		}
	}
	if (g_Hunt[victim])
		g_Hunt[victim] = 0
	check_lr()
}

/* ---- last request ----------------------------------------------------------------------- */

check_lr()
{
	if (!g_Live || g_DuelOn || !get_pcvar_num(g_pLr) || g_LrCount >= get_pcvar_num(g_pLrMax))
		return
	new last, tn, cn
	for (new id = 1; id <= g_MaxPlayers; id++)
	{
		if (!is_user_alive(id))
			continue
		if (get_user_team(id) == T_TEAM)
		{
			tn++
			last = id
		}
		else if (get_user_team(id) == CT_TEAM)
			cn++
	}
	if (tn != 1 || !cn || g_Rebel[last] || g_LrOffered == last)
		return
	g_LrOffered = last
	say_all("^3%n^1 is the last prisoner: a ^4last request^1.", last)
	if (is_user_bot(last))
		set_task(random_float(1.5, 4.0), "task_bot_lr", last)
	else
		lr_menu(last)
}

public task_bot_lr(id)
{
	if (!obeying(id) || g_DuelOn || !g_Live)
		return
	new r = random_num(1, 100), kind
	for (new k = 0, acc = 0; k < D_KINDS; k++)
	{
		acc += DUEL_WEIGHT[k]
		if (r <= acc)
		{
			kind = k
			break
		}
	}
	start_duel(id, nearest_guard(id), kind)
}

nearest_guard(id)
{
	new Float:o[3], Float:p[3], best, Float:bd = 999999.0
	pev(id, pev_origin, o)
	for (new g = 1; g <= g_MaxPlayers; g++)
	{
		if (!is_user_alive(g) || get_user_team(g) != CT_TEAM)
			continue
		pev(g, pev_origin, p)
		new Float:d = get_distance_f(o, p)
		if (d < bd)
		{
			bd = d
			best = g
		}
	}
	return best
}

lr_menu(id)
{
	new m = menu_create("\yLast request: pick a duel", "lr_menu_h")
	for (new k = 0; k < D_KINDS; k++)
		menu_additem(m, DUEL_NAME[k])
	menu_display(id, m)
}

public lr_menu_h(id, m, item)
{
	menu_destroy(m)
	if (item < 0 || !obeying(id) || g_DuelOn || !g_Live)
		return PLUGIN_HANDLED
	new guards[32], n
	for (new g = 1; g <= g_MaxPlayers; g++)
		if (is_user_alive(g) && get_user_team(g) == CT_TEAM)
			guards[n++] = g
	if (n == 1)
	{
		start_duel(id, guards[0], item)
		return PLUGIN_HANDLED
	}
	new title[64], info[8], name[32]
	formatex(title, charsmax(title), "\y%s duel: against", DUEL_NAME[item])
	new g = menu_create(title, "lr_guard_h")
	for (new i = 0; i < n; i++)
	{
		get_user_name(guards[i], name, charsmax(name))
		formatex(info, charsmax(info), "%d %d", guards[i], item)
		menu_additem(g, name, info)
	}
	menu_display(id, g)
	return PLUGIN_HANDLED
}

public lr_guard_h(id, m, item)
{
	if (item < 0)
	{
		menu_destroy(m)
		return PLUGIN_HANDLED
	}
	new info[8], a[4], b[4], dummy
	menu_item_getinfo(m, item, dummy, info, charsmax(info), _, _, dummy)
	menu_destroy(m)
	parse(info, a, charsmax(a), b, charsmax(b))
	new g = str_to_num(a)
	if (obeying(id) && is_user_alive(g) && get_user_team(g) == CT_TEAM && !g_DuelOn && g_Live)
		start_duel(id, g, str_to_num(b))
	return PLUGIN_HANDLED
}

start_duel(p, g, kind)
{
	if (!p || !g)
		return
	g_DuelOn = true
	g_Duel[0] = p
	g_Duel[1] = g
	g_DuelKind = kind
	g_DuelEnd = get_gametime() + 90.0
	g_LrCount++
	for (new i = 0; i < 2; i++)
	{
		new id = g_Duel[i]
		g_Giving[id] = true
		strip_user_weapons(id)
		give_item(id, "weapon_knife")
		if (kind != D_KNIFE)
		{
			give_item(id, DUEL_GUN[kind])
			cs_set_user_bpammo(id, DUEL_CSW[kind], 200)
		}
		g_Giving[id] = false
		set_user_health(id, 100)
		cs_set_user_armor(id, 0, CS_ARMOR_NONE)
		if (is_user_bot(id))
		{
			new other = g_Duel[1 - i]
			lsbot_freeze(id, 0.0)
			server_cmd("ls_mode goal_clear %d", id)
			lsbot_unignore(id, 0)
			g_IgnBits[id] = 0
			lsbot_set_enemy(id, other, LSB_FOREVER, LSB_ENEMY_ONLY | LSB_ENEMY_HUNT)
			if (kind == D_KNIFE)
				lsbot_force_knife(id, LSB_FOREVER)
		}
	}
	// (everyone else keeps out of it)
	for (new id = 1; id <= g_MaxPlayers; id++)
		if (is_user_alive(id) && id != p && id != g && is_user_bot(id))
		{
			lsbot_ignore(id, p, LSB_FOREVER)
			lsbot_ignore(id, g, LSB_FOREVER)
		}
	say_all("Last request: ^3%n^1 vs ^3%n^1, ^4%s^1.", p, g, DUEL_NAME[kind])
	jlog("lr_start %d bot %d vs %d bot %d kind %s", p, is_user_bot(p) != 0, g, is_user_bot(g) != 0, DUEL_NAME[kind])
}

end_duel(winner, const how[])
{
	if (!g_DuelOn)
		return
	g_DuelOn = false
	new p = g_Duel[0], g = g_Duel[1]
	jlog("lr_end kind %s winner %s how %s secs %.1f", DUEL_NAME[g_DuelKind], winner == p ? "prisoner" : (winner == g ? "guard" : "none"),
		how, get_gametime() - (g_DuelEnd - 90.0))
	if (winner)
		say_all("^3%n^1 won the duel.", winner)
	for (new i = 0; i < 2; i++)
	{
		new id = g_Duel[i]
		if (is_user_bot(id) && is_user_connected(id))
		{
			lsbot_clear_enemy(id)
			lsbot_force_knife(id, 0.0)
		}
	}
	for (new id = 1; id <= g_MaxPlayers; id++)
		if (is_user_connected(id) && is_user_bot(id))
			g_IgnBits[id] = -1	// (re-sent at the next tick)
	if (winner == p && is_user_alive(p))
	{
		g_LrOffered = 0
		if (g_LrCount >= get_pcvar_num(g_pLrMax))
			make_rebel(p, "out of last requests")
		else
			set_task(1.0, "task_relr")
	}
}

public task_relr()
{
	check_lr()
}

/* ---- the tick: rules, bots -------------------------------------------------------------- */

public task_tick()
{
	if (!get_pcvar_num(g_pOn) || !g_Live)
		return
	new Float:now = get_gametime()
	// cells: by themselves after a while
	new Float:auto = get_pcvar_float(g_pAutoOpen)
	if (!g_CellsOpen && auto > 0.0 && now - g_RoundStart >= auto)
		open_cells(0, OPEN_AUTO)
	// (a freeday: the warden opens them, or they open soon by themselves)
	if (g_Freeday && !g_CellsOpen && now - g_RoundStart >= 25.0)
		open_cells(0, OPEN_FREEDAY)
	// a duel that went on too long: the prisoner loses it
	if (g_DuelOn)
	{
		if (now > g_DuelEnd && is_user_alive(g_Duel[0]))
		{
			user_kill(g_Duel[0], 1)
			end_duel(g_Duel[1], "time")
		}
		else
			for (new i = 0; i < 2; i++)
				if (is_user_alive(g_Duel[i]) && g_DuelKind != D_KNIFE)
					cs_set_user_bpammo(g_Duel[i], DUEL_CSW[g_DuelKind], 200)
	}
	if (floatround(now * 2.0) % 4 == 0)
	{
		balance_dead()
		block_gates()
		press_doors()
	}
	check_orders(now)
	log_guards(now)
	if (g_Warden && is_user_alive(g_Warden) && g_WardenBot)
		warden_bot(now)
	// the order's ring
	if ((g_Order == O_GOTO || g_Order == O_RACE) && floatround(now * 2.0) % 4 == 0)
		ring(g_OrderPos)
	for (new id = 1; id <= g_MaxPlayers; id++)
	{
		if (!is_user_alive(id) || !is_user_bot(id))
			continue
		if (g_DuelOn && (id == g_Duel[0] || id == g_Duel[1]))
			continue
		new team = get_user_team(id)
		if (team == T_TEAM)
			prisoner_bot(id, now)
		else if (team == CT_TEAM && id != g_Warden)
			guard_bot(id, now)
		else if (team == CT_TEAM)
			hunt_rebels(id)
	}
}

// Who didn't do as told (people and bots alike)
check_orders(Float:now)
{
	new Float:o[3], Float:w[3]
	if (g_Warden && is_user_alive(g_Warden))
		pev(g_Warden, pev_origin, w)
	new alive
	for (new id = 1; id <= g_MaxPlayers; id++)
		if (obeying(id))
			alive++
	for (new id = 1; id <= g_MaxPlayers; id++)
	{
		if (!obeying(id))
			continue
		pev(id, pev_origin, o)
		new bool:out
		new Float:since = now - g_OrderAt
		switch (g_Order)
		{
			case O_CELLS:
			{
				// (out of its cell: well away from where it spawned)
				if (!g_CellsOpen && g_SpawnAt[id][0] != 0.0)
					out = get_distance_f(o, g_SpawnAt[id]) > 500.0
			}
			case O_STAY:
			{
				if (since > 4.0)
				{
					if (g_StayAt[id][0] == 0.0 && g_StayAt[id][1] == 0.0)
						g_StayAt[id] = o
					out = get_distance_f(o, g_StayAt[id]) > 240.0
				}
				else
					g_StayAt[id] = o
			}
			case O_FOLLOW:
				out = since > g_FollowGrace && g_Warden && is_user_alive(g_Warden)
					&& get_distance_f(o, w) > 1000.0 && (!g_OrderByBot || get_distance_f(o, g_OrderPos) > 600.0)
					&& !on_the_way(id, o, g_OrderByBot ? g_OrderPos : w, now)
			case O_GOTO:
				out = since > 30.0 && get_distance_f(o, g_OrderPos) > 450.0 && !on_the_way(id, o, g_OrderPos, now)
			case O_RACE:
			{
				if (!g_RaceIn[id] && get_distance_f(o, g_OrderPos) < 160.0)
				{
					g_RaceIn[id] = ++g_RaceN
				}
			}
		}
		if (!out)
		{
			g_OutSince[id] = 0.0
			continue
		}
		if (g_OutSince[id] == 0.0)
			g_OutSince[id] = now
		// (a moment's grace: people step off and back)
		if (now - g_OutSince[id] >= (g_Order == O_CELLS ? 2.0 : 6.0))
		{
			static const WHY[O_KINDS][] = { "", "left the cells", "", "moved off", "didn't follow", "didn't go", "", "" }
			make_rebel(id, WHY[g_Order])
		}
	}
	// the race: the last one in loses (when the time's up, the one furthest from the ring)
	if (g_Order == O_RACE && alive >= 2 && (g_RaceN >= alive - 1 || now > g_RaceEnd))
	{
		new losers, last, Float:far = -1.0
		for (new id = 1; id <= g_MaxPlayers; id++)
			if (obeying(id) && !g_RaceIn[id])
			{
				pev(id, pev_origin, o)
				new Float:d = get_distance_f(o, g_OrderPos)
				if (d > far)
				{
					far = d
					last = id
				}
			}
		if (last)
		{
			make_rebel(last, "lost the race")
			losers++
		}
		jlog("race_end in %d losers %d secs %.1f", g_RaceN, losers, now - g_OrderAt)
		set_order(O_STAY, g_Warden, Float:{0.0, 0.0, 0.0})
		g_NextOrderAt = now + random_float(10.0, 15.0)
	}
	if (g_Order == O_BOX && (alive <= g_BoxLeft || now > g_BoxEnd))
	{
		jlog("box_end alive %d secs %.1f", alive, now - g_OrderAt)
		set_order(O_STAY, g_Warden, Float:{0.0, 0.0, 0.0})
		g_NextOrderAt = now + random_float(10.0, 15.0)
	}
}

// Still coming: closer by 80 units than six seconds ago (a long walk isn't disobeying)
bool:on_the_way(id, const Float:o[3], const Float:to[3], Float:now)
{
	new Float:d = get_distance_f(o, to)
	if (now - g_WayAt[id] >= 6.0)
	{
		g_WayWas[id] = g_WayNow[id]
		g_WayNow[id] = d
		g_WayAt[id] = now
	}
	return g_WayWas[id] > 0.0 && g_WayWas[id] - d > 80.0
}

// The bot warden: the cell button, then orders in turn
warden_bot(Float:now)
{
	new w = g_Warden
	hunt_rebels(w)
	if (!g_CellsOpen)
	{
		if (!g_CellBtnN)
			return
		new b = g_CellBtn[0], Float:at[3], Float:o[3]
		ent_center(b, at)
		pev(w, pev_origin, o)
		if (g_PressSince == 0.0)
			g_PressSince = now
		new Float:hp
		pev(b, pev_health, hp)
		if (hp > 0.0)
		{
			// (a button that's shot: from where it can see it)
			if (get_distance_f(o, at) < 500.0)
			{
				lsbot_look_at(w, at, 1.0)
				if (now - g_PressSince > 2.0)
					lsbot_force_fire(w, 0.5)
			}
			else
				lsbot_go_to(w, at, 98, 5.0, 300.0)
		}
		else if (g_PressOk)
		{
			// (to where it's pressed from, then a look at it and a press)
			new Float:eye[3]
			eye = o
			eye[2] += 17.0
			if (get_distance_f(eye, at) < 100.0 || (get_distance_f(o, g_PressAt) < 40.0 && get_distance_f(eye, at) < 130.0))
			{
				lsbot_look_at(w, at, 1.0)
				if (now - g_PressNear > 0.8 && g_PressNear > 0.0)
				{
					dllfunc(DLLFunc_Use, b, w)
					jlog("warden_pressed %d after %.1f", w, now - g_PressSince)
					// (the doors may answer through a manager, later and from it: the warden's press)
					cells_opened(OPEN_BOT, w)
				}
				else if (g_PressNear == 0.0)
					g_PressNear = now
			}
			else
			{
				g_PressNear = 0.0
				if (floatround(now * 2.0) % 4 == 0)
					lsbot_go_to(w, g_PressAt, 98, 4.0, 24.0)
			}
		}
		else if (floatround(now * 2.0) % 4 == 0)
			server_cmd("ls_mode goal %d use %.0f %.0f %.0f %d 98 4 64", w, at[0], at[1], at[2], b)
		// (can't get to it: the control room does it - sooner when no floor the guards walk on
		// reaches it, a button up a ladder the bots' nav doesn't have)
		if (now - g_PressSince > (g_PressOk || hp > 0.0 ? 40.0 : 20.0))
			open_cells(w, OPEN_MENU)
		return
	}
	if (g_Freeday || g_DuelOn)
	{
		// (watches the yard)
		if (floatround(now * 2.0) % 10 == 0 && g_SpotN)
			lsbot_go_to(w, g_Spot[random(g_SpotN)], 60, 10.0, 300.0)
		return
	}
	new alive
	for (new id = 1; id <= g_MaxPlayers; id++)
		if (obeying(id))
			alive++
	// the warden goes along with the order
	if (g_Order == O_FOLLOW && floatround(now * 2.0) % 6 == 0)
		lsbot_go_to(w, g_OrderPos, 95, 6.0, 120.0)
	else if ((g_Order == O_GOTO || g_Order == O_RACE) && floatround(now * 2.0) % 6 == 0)
		lsbot_go_to(w, g_OrderPos, 80, 6.0, 400.0)
	if (now < g_NextOrderAt || g_Order == O_RACE || g_Order == O_BOX || !alive)
		return
	new Float:spot[3]
	pick_spot(spot)
	new step = g_PlanStep++ % 6
	switch (step)
	{
		case 0:
		{
			// follow me to the yard
			set_order(O_FOLLOW, w, spot)
			g_NextOrderAt = now + random_float(25.0, 35.0)
		}
		case 1, 3:
		{
			set_order(O_STAY, w, Float:{0.0, 0.0, 0.0})
			server_cmd("ls_mode goal_clear %d", w)
			g_NextOrderAt = now + random_float(12.0, 20.0)
		}
		case 2, 4:
		{
			// a game, when there are enough of them
			new r = random_num(1, 100)
			if (alive >= 3 && r <= 45)
				set_order(O_RACE, w, spot)
			else if (alive >= 3 && r <= 70)
				set_order(O_BOX, w, Float:{0.0, 0.0, 0.0})
			else
				set_order(O_GOTO, w, spot)
			g_NextOrderAt = now + random_float(30.0, 40.0)
		}
		default:
		{
			set_order(O_GOTO, w, spot)
			g_NextOrderAt = now + random_float(25.0, 35.0)
		}
	}
	if (!g_NoChat && random_num(0, 3) == 0)
		botchat_say_now(w, "jb_order", 0, false)
}

pick_spot(Float:out[3])
{
	if (g_SpotN)
	{
		// (somewhere other than the last one)
		for (new tries = 0; tries < 4; tries++)
		{
			out = g_Spot[random(g_SpotN)]
			if (get_distance_f(out, g_OrderPos) > 400.0)
				return
		}
		return
	}
	if (g_Warden)
		pev(g_Warden, pev_origin, out)
}

// guards (and the warden): rebels alive are hunted, the rest left alone
hunt_rebels(g, Float:reach = 0.0)
{
	new want = g_Hunt[g]
	if (!want || !is_user_alive(want) || !g_Rebel[want])
	{
		want = 0
		new Float:o[3], Float:p[3], Float:bd = 999999.0
		pev(g, pev_origin, o)
		for (new id = 1; id <= g_MaxPlayers; id++)
		{
			if (!is_user_alive(id) || !g_Rebel[id] || get_user_team(id) != T_TEAM)
				continue
			pev(id, pev_origin, p)
			new Float:d = get_distance_f(o, p)
			// (a posted guard: a far rebel is someone else's, unless nobody's after it or it's armed)
			if (reach > 0.0 && d > reach && !has_gun(id) && hunted_by_other(id, g))
				continue
			// (an armed one first: as if it were half as far)
			if (has_gun(id))
				d *= 0.5
			if (d < bd)
			{
				bd = d
				want = id
			}
		}
	}
	// who it leaves alone: every prisoner who isn't a rebel
	new bits
	for (new id = 1; id <= g_MaxPlayers; id++)
		if (is_user_alive(id) && get_user_team(id) == T_TEAM && !g_Rebel[id])
			bits |= 1 << (id & 31)
	sync_ignores(g, bits)
	if (want != g_Hunt[g])
	{
		g_Hunt[g] = want
		if (want)
			lsbot_set_enemy(g, want, LSB_FOREVER, LSB_ENEMY_HUNT)
		else
			lsbot_clear_enemy(g)
	}
	return want
}

bool:hunted_by_other(rebel, g)
{
	for (new o = 1; o <= g_MaxPlayers; o++)
		if (o != g && is_user_alive(o) && get_user_team(o) == CT_TEAM && g_Hunt[o] == rebel)
			return true
	return false
}

sync_ignores(bot, bits)
{
	if (g_IgnBits[bot] == bits)
		return
	new old = g_IgnBits[bot]
	if (old == -1)
	{
		lsbot_unignore(bot, 0)
		old = 0
	}
	for (new id = 1; id <= g_MaxPlayers; id++)
	{
		new bit = 1 << (id & 31)
		if ((bits & bit) && !(old & bit))
			lsbot_ignore(bot, id, LSB_FOREVER)
		else if (!(bits & bit) && (old & bit))
			lsbot_unignore(bot, id)
	}
	g_IgnBits[bot] = bits
}

guard_bot(id, Float:now)
{
	new bool:posts = get_pcvar_num(g_pPosts) != 0 && g_PostN > 0
	if (hunt_rebels(id, posts ? guard_reach(id) : 0.0))
		return
	if (g_DuelOn)
		return
	// (a few seconds apart: guards don't all move as one)
	if (now - g_SentAt[id] < random_float(3.0, 6.0))
		return
	g_SentAt[id] = now
	if (posts)
	{
		guard_post(id, now)
		return
	}
	new Float:to[3]
	if (!g_CellsOpen)
		to = g_DoorAt
	else if (g_Warden && is_user_alive(g_Warden) && !g_Freeday)
		pev(g_Warden, pev_origin, to)
	else if (!prisoners_middle(to))
		return
	// (around it, not on it)
	to[0] += random_float(-250.0, 250.0)
	to[1] += random_float(-250.0, 250.0)
	lsbot_go_to(id, to, 70, 8.0, 260.0)
	// an eye on a prisoner now and then
	if (random_num(0, 2) == 0)
	{
		new p = random_prisoner()
		if (p)
			lsbot_look_at_entity(id, p, 2.0)
	}
}

// How far a posted guard goes after a rebel: one at an armory or a choke point stays unless the rebel
// is close or nobody else is after it (0: any distance)
Float:guard_reach(id)
{
	new k = g_GuardPost[id]
	return k >= 0 && k < g_PostN && g_PostKind[k] != POST_DOORS ? 1400.0 : 0.0
}

// The guards' posts: the first watches the prisoners from a little way off (not at the warden's
// side), the next takes the armory, then a choke point, the cell doors; before the cells open the
// watcher waits by the doors. Each moves to another post now and then, as people on guard do.
guard_post(id, Float:now)
{
	new rank, n
	for (new g = 1; g <= g_MaxPlayers; g++)
		if (is_user_alive(g) && get_user_team(g) == CT_TEAM && g != g_Warden)
		{
			if (g < id)
				rank++
			n++
		}
	if (now > g_PostUntil[id] || (g_GuardPost[id] >= g_PostN))
	{
		new want = -1
		if (rank > 0)
		{
			// (armories first, then choke points, then the doors: by rank, a random one of the kind)
			static const ORDER[] = { POST_ARMORY, POST_CHOKE, POST_DOORS }
			for (new step = 0; step < 3 && want < 0; step++)
			{
				new kind = ORDER[(rank - 1 + step) % 3], list[16], ln
				for (new i = 0; i < g_PostN; i++)
					if (g_PostKind[i] == kind)
						list[ln++] = i
				if (ln)
					want = list[random(ln)]
			}
		}
		// (now and then the watcher takes a post, and a posted guard comes to watch)
		if (random_num(1, 100) <= 20)
			want = want < 0 && g_PostN ? random(g_PostN) : -1
		if (want != g_GuardPost[id])
			jlog("post %d %s rank %d", id, want < 0 ? "watch" : POST_ID[g_PostKind[want]], rank)
		g_GuardPost[id] = want
		g_PostUntil[id] = now + random_float(70.0, 150.0)
	}
	new Float:to[3], Float:look[3]
	new k = g_GuardPost[id]
	new bool:havePrisoners = prisoners_middle(look)
	// a prisoner walking up to it: an eye on him and a step back, as a guard on his own does (a
	// knife in the back is how a lone guard dies)
	new Float:me[3], Float:pp[3], close, Float:cd = 220.0
	pev(id, pev_origin, me)
	for (new p = 1; p <= g_MaxPlayers; p++)
		if (is_user_alive(p) && get_user_team(p) == T_TEAM && !(g_Order == O_BOX && !g_Rebel[p]))
		{
			pev(p, pev_origin, pp)
			new Float:d = get_distance_f(me, pp)
			if (d < cd && floatabs(pp[2] - me[2]) < 80.0)
			{
				cd = d
				close = p
			}
		}
	if (close)
	{
		pev(close, pev_origin, pp)
		lsbot_look_at_entity(id, close, 2.5)
		new Float:away[3], Float:dx = me[0] - pp[0], Float:dy = me[1] - pp[1], Float:len = floatsqroot(dx * dx + dy * dy)
		if (len > 1.0)
		{
			away = me
			away[0] += dx / len * 200.0
			away[1] += dy / len * 200.0
			if (!g_Mesh || botnav_area_at(away) >= 0)
				lsbot_go_to(id, away, 75, 3.0, 60.0)
		}
		return
	}
	if (k < 0)
	{
		if (!g_CellsOpen && g_PostN && g_PostKind[0] == POST_DOORS)
			to = g_Post[0]
		else if (!watch_spot(id, to))
			return
		lsbot_go_to(id, to, 70, 8.0, 180.0)
	}
	else
	{
		to = g_Post[k]
		lsbot_go_to(id, to, 70, 8.0, 140.0)
	}
	// an eye on the prisoners (or one of them) now and then
	if (random_num(0, 2) == 0)
	{
		new p = random_prisoner()
		if (p && k < 0)
			lsbot_look_at_entity(id, p, 2.0)
		else if (havePrisoners)
			lsbot_look_at(id, look, 2.0)
	}
}

// Where the watcher stands: 250-450 units off the prisoners (the order's ring for a go-to or a race),
// on the side away from the warden
bool:watch_spot(id, Float:out[3])
{
	new Float:mid[3]
	if ((g_Order == O_GOTO || g_Order == O_RACE) && g_OrderPos[0] != 0.0)
		mid = g_OrderPos
	else if (!prisoners_middle(mid))
		return false
	new Float:w[3], Float:dx, Float:dy
	if (g_Warden && is_user_alive(g_Warden))
	{
		pev(g_Warden, pev_origin, w)
		dx = mid[0] - w[0]
		dy = mid[1] - w[1]
	}
	new Float:len = floatsqroot(dx * dx + dy * dy)
	if (len < 50.0)
	{
		// (the warden's right by them: off to one side, the same side for a while)
		new Float:ang = float(id * 97 % 360) * 3.14159 / 180.0
		dx = floatcos(ang)
		dy = floatsin(ang)
	}
	else
	{
		dx /= len
		dy /= len
	}
	new Float:r = random_float(250.0, 450.0)
	out = mid
	out[0] += dx * r
	out[1] += dy * r
	// (a spot on the mesh: the nearest area's middle, else the prisoners themselves)
	if (g_Mesh)
	{
		new a = botnav_area_at(out)
		if (a < 0)
			out = mid
	}
	return true
}

// (every 10 s, for the sims: how the guards stand)
log_guards(Float:now)
{
	if (now - g_GuardLogAt < 10.0 || !get_pcvar_num(g_pLog) || !g_CellsOpen || g_DuelOn)
		return
	g_GuardLogAt = now
	new Float:w[3], Float:o[3], n, near, posted, Float:sum
	new bool:haveW = g_Warden && is_user_alive(g_Warden)
	if (haveW)
		pev(g_Warden, pev_origin, w)
	for (new g = 1; g <= g_MaxPlayers; g++)
	{
		if (!is_user_alive(g) || !is_user_bot(g) || get_user_team(g) != CT_TEAM || g == g_Warden || g_Hunt[g])
			continue
		pev(g, pev_origin, o)
		n++
		if (haveW)
		{
			new Float:d = get_distance_f(o, w)
			sum += d
			if (d < 400.0)
				near++
		}
		// (at its post; the watcher: near the prisoners)
		new k = g_GuardPost[g], Float:mid[3]
		if (k >= 0 && k < g_PostN && get_distance_f(o, g_Post[k]) < 250.0)
			posted++
		else if (k < 0 && prisoners_middle(mid) && get_distance_f(o, mid) < 700.0)
			posted++
	}
	if (n)
		jlog("guards n %d near_warden %d avg_warden %.0f posted %d", n, near, haveW ? sum / float(n) : -1.0, posted)
}

guard_reset(id)
{
	if (is_user_connected(id) && is_user_bot(id))
		server_cmd("ls_mode goal_clear %d", id)
}

bool:prisoners_middle(Float:out[3])
{
	new n, Float:o[3]
	out = Float:{0.0, 0.0, 0.0}
	for (new id = 1; id <= g_MaxPlayers; id++)
		if (is_user_alive(id) && get_user_team(id) == T_TEAM)
		{
			pev(id, pev_origin, o)
			out[0] += o[0]; out[1] += o[1]; out[2] += o[2]
			n++
		}
	if (!n)
		return false
	for (new k = 0; k < 3; k++)
		out[k] /= float(n)
	return true
}

random_prisoner()
{
	new list[32], n
	for (new id = 1; id <= g_MaxPlayers; id++)
		if (is_user_alive(id) && get_user_team(id) == T_TEAM)
			list[n++] = id
	return n ? list[random(n)] : 0
}

/* ---- prisoner bots ------------------------------------------------------------------------ */

// How likely this bot is to rebel this round
roll_plan(id)
{
	g_Plan[id] = P_NONE
	g_PlanEnt[id] = 0
	g_PlanSince[id] = 0.0
	g_React[id] = random_float(0.6, 2.5)
	new Float:p = 0.12 * float(get_pcvar_num(g_pRebels)) / 100.0
	if (!g_NoPeople)
	{
		new temper = people_get(id, "temper"), ego = people_get(id, "ego"), warmth = people_get(id, "warmth")
		if (temper == 2) { p *= 1.8; g_React[id] += 1.0; }
		else if (temper == 0) p *= 0.6
		if (ego == 2) p *= 1.3
		if (warmth == 0) p *= 1.3
		else if (warmth == 2) p *= 0.7
	}
	if (g_pMood)
	{
		new mood = get_pcvar_num(g_pMood)
		p *= mood == 2 ? 1.8 : (mood == 0 ? 0.5 : 1.0)
	}
	if (g_pPersonality)
		p *= floatclamp(float(get_pcvar_num(g_pPersonality)) / 100.0, 0.0, 2.0)
	if (g_Freeday)
		p *= 0.4
	p = floatmin(p, 0.6)
	if (random_float(0.0, 1.0) >= p)
		return
	// what kind: a gun when the map has one to find, a vent, a knife in a guard's back, a secret way
	// or a run - a hothead goes for the knife more, a cool head for a gun or a way out
	new stab = 25, temper = g_NoPeople ? 1 : people_get(id, "temper")
	if (temper == 2)
		stab = 45
	else if (temper == 0)
		stab = 12
	new r = random_num(1, 100)
	// (a vent in its own cell: half the time that's the way)
	if (own_vent(id) && random_num(0, 1))
		g_Plan[id] = P_VENT
	else if ((g_GunsN || g_EquipN || g_GunBtnN) && r <= 50)
		g_Plan[id] = P_GUN
	else if (r <= 60 + stab)
		g_Plan[id] = P_STAB
	else if (g_SecretN && random_num(0, 1))
		g_Plan[id] = P_SECRET
	else
		g_Plan[id] = P_RUN
	new test = get_pcvar_num(g_pTestPlan)
	if (test >= P_GUN && test <= P_SECRET)
		g_Plan[id] = test
	// (when: before the cells open for a vent; after for the rest - then it waits for its moment)
	g_PlanAt[id] = g_Plan[id] == P_VENT ? random_float(8.0, 30.0) : random_float(10.0, 90.0)
}

prisoner_bot(id, Float:now)
{
	if (g_Rebel[id])
	{
		rebel_bot(id, now)
		return
	}
	// prisoners leave guards alone while they obey (and each other, but in a boxing game)
	new bits
	for (new g = 1; g <= g_MaxPlayers; g++)
		if (is_user_alive(g) && get_user_team(g) == CT_TEAM)
			bits |= 1 << (g & 31)
	sync_ignores(id, bits)
	// a plan of its own, when it's time
	new Float:since = now - (g_CellsOpen ? g_OpenAt : g_RoundStart)
	if (g_Plan[id] != P_NONE && (g_Plan[id] == P_VENT || g_CellsOpen) && since >= g_PlanAt[id] && !g_DuelOn
		&& (g_PlanSince[id] > 0.0 || its_moment(id, since - g_PlanAt[id])))
	{
		start_plan(id, now)
		return
	}
	// do as told, after a moment
	if (g_Sent[id] == g_OrderSerial && now - g_SentAt[id] < 2.0)
		return
	if (g_Sent[id] != g_OrderSerial && now - g_OrderAt < g_React[id])
		return
	new bool:fresh = g_Sent[id] != g_OrderSerial
	g_Sent[id] = g_OrderSerial
	g_SentAt[id] = now
	switch (g_Order)
	{
		case O_CELLS:
		{
			if (fresh)
			{
				new Float:o[3]
				pev(id, pev_origin, o)
				lsbot_go_to(id, o, 95, LSB_FOREVER, 90.0)
			}
		}
		case O_STAY:
		{
			// (in deep water: out of it first, then still)
			if (pev(id, pev_waterlevel) >= 2)
			{
				lsbot_freeze(id, 0.0)
				g_Sent[id] = 0
				// (the way out isn't moving off)
				pev(id, pev_origin, g_StayAt[id])
				if (g_SpotN)
					lsbot_go_to(id, g_Spot[random(g_SpotN)], 95, 4.0, 150.0)
				return
			}
			if (fresh)
			{
				server_cmd("ls_mode goal_clear %d", id)
				lsbot_freeze(id, LSB_FOREVER)
				if (!g_NoChat && random_num(0, 9) == 0)
					botchat_say_now(id, "jb_obey", g_Warden, false)
			}
		}
		case O_FOLLOW:
		{
			if (fresh)
				lsbot_freeze(id, 0.0)
			// (a bot warden leads the way to where it's going: that's where they head - after it
			// live, they'd climb after it into the control room it pressed the cells from)
			if (g_OrderByBot)
			{
				if (fresh)
					lsbot_go_to(id, g_OrderPos, 95, LSB_FOREVER, 260.0)
			}
			else if (g_Warden && is_user_alive(g_Warden))
			{
				new Float:w[3]
				pev(g_Warden, pev_origin, w)
				lsbot_go_to(id, w, 95, 6.0, 260.0)
			}
		}
		case O_GOTO, O_RACE:
		{
			if (fresh)
			{
				lsbot_freeze(id, 0.0)
				lsbot_go_to(id, g_OrderPos, g_Order == O_RACE ? 100 : 95, LSB_FOREVER, g_Order == O_RACE ? 60.0 : 180.0)
			}
		}
		case O_BOX:
		{
			if (fresh)
			{
				lsbot_freeze(id, 0.0)
				server_cmd("ls_mode goal_clear %d", id)
			}
			// another prisoner to fight
			new other = lsbot_get_forced_enemy(id)
			if (!other || !is_user_alive(other))
			{
				new list[32], n
				for (new p = 1; p <= g_MaxPlayers; p++)
					if (p != id && obeying(p))
						list[n++] = p
				if (n)
				{
					other = list[random(n)]
					g_Boxed[id] = true
					lsbot_set_relation(id, other, LSB_FOE)
					lsbot_set_enemy(id, other, 15.0, LSB_ENEMY_ONLY | LSB_ENEMY_HUNT)
					lsbot_force_knife(id, 15.0)
				}
			}
		}
		default:
		{
			// freeday, no orders: its own time
			if (fresh)
			{
				lsbot_freeze(id, 0.0)
				server_cmd("ls_mode goal_clear %d", id)
			}
			if (g_SpotN && random_num(0, 9) == 0)
				lsbot_go_to(id, g_Spot[random(g_SpotN)], 40, 15.0, 200.0)
		}
	}
	if (fresh && g_Order != O_BOX && g_Boxed[id])
	{
		g_Boxed[id] = false
		lsbot_clear_enemy(id)
		lsbot_force_knife(id, 0.0)
		for (new p = 1; p <= g_MaxPlayers; p++)
			if (p != id && is_user_connected(p))
				lsbot_set_relation(id, p, LSB_NORMAL)
	}
}

// A would-be rebel waits for its moment: no guard looking its way close by (a stab: the guard's back
// to it), or what it's after right there. Past its patience a hothead goes anyway; the rest think
// better of it. (checked each half second)
bool:its_moment(id, Float:waited)
{
	if (g_Plan[id] == P_NONE)
		return false
	new temper = g_NoPeople ? 1 : people_get(id, "temper")
	new Float:patience = temper == 2 ? 20.0 : (temper == 0 ? 70.0 : 45.0)
	new Float:o[3], Float:eye[3], Float:g[3], Float:dg = 99999.0
	pev(id, pev_origin, o)
	eye = o
	eye[2] += 17.0
	new bool:watched
	for (new p = 1; p <= g_MaxPlayers; p++)
	{
		if (!is_user_alive(p) || get_user_team(p) != CT_TEAM)
			continue
		pev(p, pev_origin, g)
		new Float:d = get_distance_f(o, g)
		dg = floatmin(dg, d)
		if (d > 1100.0 || watched)
			continue
		// (looking this way, and nothing between)
		new Float:ang[3], Float:fwd[3], Float:to[3]
		pev(p, pev_v_angle, ang)
		angle_vector(ang, ANGLEVECTOR_FORWARD, fwd)
		for (new k = 0; k < 3; k++)
			to[k] = o[k] - g[k]
		new Float:len = vector_length(to)
		if (len < 1.0 || (fwd[0] * to[0] + fwd[1] * to[1] + fwd[2] * to[2]) / len < 0.5)
			continue
		g[2] += 17.0
		new tr = create_tr2()
		engfunc(EngFunc_TraceLine, g, eye, IGNORE_MONSTERS, p, tr)
		new Float:frac
		get_tr2(tr, TR_flFraction, frac)
		free_tr2(tr)
		if (frac >= 1.0)
			watched = true
	}
	if (!watched && (dg > 450.0 || g_Plan[id] == P_STAB))
		return true
	if (waited < patience)
		return false
	if (temper == 2 || random_num(0, 2) == 0)
		return true
	jlog("plan_dropped %d %s waited %.0f traits %s", id, PLAN_ID[g_Plan[id]], waited, g_Persona[id])
	g_Plan[id] = P_NONE
	return false
}

// A vent it can see from where it stands (its cell's), within 400 units
bool:own_vent(id)
{
	new Float:o[3], Float:p[3]
	pev(id, pev_origin, o)
	o[2] += 17.0
	for (new i = 0; i < g_VentN; i++)
	{
		new e = g_Vent[i]
		if (!pev_valid(e) || pev(e, pev_solid) == SOLID_NOT)
			continue
		ent_center(e, p)
		if (get_distance_f(o, p) > 400.0)
			continue
		new tr = create_tr2()
		engfunc(EngFunc_TraceLine, o, p, IGNORE_MONSTERS, id, tr)
		new Float:frac, hit
		get_tr2(tr, TR_flFraction, frac)
		hit = get_tr2(tr, TR_pHit)
		free_tr2(tr)
		if (frac >= 1.0 || hit == e)
			return true
	}
	return false
}

start_plan(id, Float:now)
{
	if (g_PlanSince[id] == 0.0)
	{
		g_PlanSince[id] = now
		lsbot_freeze(id, 0.0)
		jlog("plan %d %s t %.1f traits %s", id, PLAN_ID[g_Plan[id]], now - g_RoundStart, g_Persona[id])
		pick_plan_target(id)
		new Float:o[3]
		pev(id, pev_origin, o)
		jlog("plan_target %d %s ent %d dist %.0f", id, PLAN_ID[g_Plan[id]], g_PlanEnt[id], get_distance_f(o, g_PlanPos[id]))
		// (nothing to go for after all - a vent it can't see from its cell: back to doing as told)
		if (g_Plan[id] == P_NONE)
		{
			g_PlanSince[id] = 0.0
			g_Sent[id] = 0
			return
		}
	}
	rebel_bot(id, now)
}

pick_plan_target(id)
{
	new Float:o[3], Float:p[3]
	pev(id, pev_origin, o)
	g_PlanEnt[id] = 0
	g_VentStep[id] = 0
	switch (g_Plan[id])
	{
		case P_GUN:
		{
			if (!pick_gun(id, o, 3500.0))
				g_Plan[id] = g_SecretN && random_num(0, 1) ? P_SECRET : P_STAB
		}
		case P_VENT:
		{
			// (its own cell's, before they open: one it can see from where it is)
			new Float:bd = 999999.0, Float:eye[3]
			eye = o
			eye[2] += 17.0
			for (new i = 0; i < g_VentN; i++)
			{
				new e = g_Vent[i]
				if (!pev_valid(e) || pev(e, pev_solid) == SOLID_NOT)
					continue
				ent_center(e, p)
				new Float:d = get_distance_f(o, p)
				if (d >= bd || d > (g_CellsOpen ? 900.0 : 400.0))
					continue
				if (!g_CellsOpen)
				{
					new tr = create_tr2(), hit
					engfunc(EngFunc_TraceLine, eye, p, IGNORE_MONSTERS, id, tr)
					new Float:frac
					get_tr2(tr, TR_flFraction, frac)
					hit = get_tr2(tr, TR_pHit)
					free_tr2(tr)
					if (frac < 1.0 && hit != e)
						continue
				}
				bd = d
				g_PlanEnt[id] = e
				g_PlanPos[id] = p
			}
			if (!g_PlanEnt[id])
				g_Plan[id] = g_CellsOpen ? P_RUN : P_NONE
		}
		case P_SECRET:
		{
			// (the nearest secret way's far side, if it's not where the guards are)
			new Float:bd = 999999.0
			for (new i = 0; i < g_SecretN; i++)
			{
				new Float:d = get_distance_f(o, g_Secret[i]) * random_float(0.8, 1.2) + guard_danger(g_Secret[i])
				if (d < bd && reachable(o, g_Secret[i]))
				{
					bd = d
					g_PlanPos[id] = g_Secret[i]
				}
			}
			if (bd == 999999.0)
				g_Plan[id] = P_RUN
		}
	}
	if (g_Plan[id] == P_RUN)
	{
		// (far from the guards)
		new Float:bd
		for (new s = 0; s < g_SpotN; s++)
		{
			new Float:d = 999999.0, Float:gpos[3]
			for (new g = 1; g <= g_MaxPlayers; g++)
				if (is_user_alive(g) && get_user_team(g) == CT_TEAM)
				{
					pev(g, pev_origin, gpos)
					d = floatmin(d, get_distance_f(gpos, g_Spot[s]))
				}
			if (d > bd)
			{
				bd = d
				g_PlanPos[id] = g_Spot[s]
			}
		}
		if (bd == 0.0)
			g_Plan[id] = P_STAB
	}
}

// 1200 more for a place a guard stands within 500 units of (a rebel goes where they aren't)
Float:guard_danger(const Float:at[3])
{
	new Float:g[3]
	for (new p = 1; p <= g_MaxPlayers; p++)
		if (is_user_alive(p) && get_user_team(p) == CT_TEAM)
		{
			pev(p, pev_origin, g)
			if (get_distance_f(g, at) < 500.0)
				return 1200.0
		}
	return 0.0
}

// The gun to go for: one laid out (armoury spots), dropped (a dead guard's), handed out by a trigger
// walked into or a button pressed - the nearest by the walk (ladders too), away from the guards,
// within `most` units' walk. Sets the plan's entity and spot.
bool:pick_gun(id, const Float:o[3], Float:most)
{
	new Float:p[3], Float:bd = 999999.0
	if (g_Mesh)
		botnav_flood(1, o, 1)
	new list[96], ln
	for (new i = 0; i < g_GunsN && ln < sizeof list; i++)
		if (pev_valid(g_Guns[i]) && !(pev(g_Guns[i], pev_effects) & EF_NODRAW))
			list[ln++] = g_Guns[i]
	for (new i = 0; i < g_EquipN && ln < sizeof list; i++)
		list[ln++] = g_Equip[i]
	for (new i = 0; i < g_GunBtnN && ln < sizeof list; i++)
		list[ln++] = g_GunBtn[i]
	new e = -1
	while ((e = engfunc(EngFunc_FindEntityByString, e, "classname", "weaponbox")) > 0 && ln < sizeof list)
		if (!(pev(e, pev_effects) & EF_NODRAW))
			list[ln++] = e
	for (new i = 0; i < ln; i++)
	{
		e = list[i]
		new bool:btn = in_list(e, g_GunBtn, g_GunBtnN), bool:trig = in_list(e, g_Equip, g_EquipN)
		if (btn || trig)
		{
			ent_center(e, p)
			// (a trigger: walked into at its foot)
			if (trig)
			{
				new Float:mn[3]
				pev(e, pev_absmin, mn)
				p[2] = mn[2] + 20.0
			}
		}
		else
			pev(e, pev_origin, p)
		if (btn && !press_point(e, p))
			continue
		new Float:d = get_distance_f(o, p)
		if (g_Mesh)
		{
			new a = botnav_area_at(p)
			if (a >= 0)
			{
				d = botnav_flood_dist(1, a)
				if (d < 0.0)
					continue
			}
		}
		if (d > most)
			continue
		d = d * random_float(0.8, 1.2) + guard_danger(p)
		if (d < bd)
		{
			bd = d
			g_PlanEnt[id] = e
			g_PlanPos[id] = p
		}
	}
	return g_PlanEnt[id] != 0
}

// Where a button is pressed from: the nearest floor (a nav area) with the button in a press's reach
bool:press_point(b, Float:out[3])
{
	if (!g_Mesh)
	{
		ent_center(b, out)
		return true
	}
	new Float:at[3], Float:lo[3], Float:hi[3], Float:q[3], Float:best = 9999.0
	ent_center(b, at)
	new n = botnav_area_count()
	for (new i = 0; i < n; i++)
	{
		botnav_area_box(i, lo, hi)
		if (at[0] < lo[0] - 120.0 || at[0] > hi[0] + 120.0 || at[1] < lo[1] - 120.0 || at[1] > hi[1] + 120.0)
			continue
		q[0] = floatclamp(at[0], lo[0], hi[0])
		q[1] = floatclamp(at[1], lo[1], hi[1])
		q[2] = (lo[2] + hi[2]) * 0.5 + 64.0
		new Float:d = get_distance_f(q, at)
		if (d < best)
		{
			best = d
			out = q
			out[2] -= 64.0
		}
	}
	return best < 110.0
}

// The floor the cell button is reached from: the nearest point of a nav area with the button
// within a press's reach of the eyes (a button up a ladder, behind a counter, over a desk)
press_spot()
{
	g_PressOk = false
	if (!g_CellBtnN)
		return
	new Float:b[3], Float:lo[3], Float:hi[3], Float:p[3], Float:best = 9999.0
	ent_center(g_CellBtn[0], b)
	// (only floors a guard can walk to from where the guards start)
	new ct = engfunc(EngFunc_FindEntityByString, -1, "classname", "info_player_start")
	new Float:from[3]
	if (ct > 0)
	{
		pev(ct, pev_origin, from)
		botnav_flood(0, from, 1)
	}
	new n = botnav_area_count()
	for (new i = 0; i < n; i++)
	{
		if (ct > 0 && botnav_flood_dist(0, i) < 0.0)
			continue
		botnav_area_box(i, lo, hi)
		p[0] = floatclamp(b[0], lo[0], hi[0])
		p[1] = floatclamp(b[1], lo[1], hi[1])
		p[2] = (lo[2] + hi[2]) * 0.5
		// (eyes 64 up from the floor)
		new Float:eye[3]
		eye = p
		eye[2] += 64.0
		new Float:d = get_distance_f(eye, b)
		if (d < best)
		{
			best = d
			g_PressAt = p
		}
	}
	g_PressOk = best < 110.0
	jlog("press_spot dist %.0f at %.0f %.0f %.0f ok %d", best, g_PressAt[0], g_PressAt[1], g_PressAt[2], g_PressOk)
}

bool:reachable(const Float:from[3], const Float:to[3])
{
	if (!g_Mesh)
		return true
	new a = botnav_area_at(to)
	if (a < 0)
		return true	// (off the mesh: let the brain try)
	botnav_flood(1, from, 1)
	return botnav_flood_dist(1, a) >= 0.0
}

rebel_bot(id, Float:now)
{
	// guards are fair game now (for a rebel, a guard is an enemy again) - but one sneaking off to a
	// gun, a vent or a hiding place with only a knife doesn't pick a fight on the way: it leaves the
	// guards alone unless they shoot at it
	new bits
	if (!has_gun(id) && get_gametime() - g_HurtAt[id] > 3.0
		&& (g_Plan[id] == P_GUN || g_Plan[id] == P_VENT || g_Plan[id] == P_RUN || g_Plan[id] == P_SECRET))
	{
		for (new g = 1; g <= g_MaxPlayers; g++)
			if (is_user_alive(g) && get_user_team(g) == CT_TEAM)
				bits |= 1 << (g & 31)
	}
	sync_ignores(id, bits)
	if (now - g_SentAt[id] < 1.0)
		return
	g_SentAt[id] = now
	new Float:o[3]
	pev(id, pev_origin, o)
	switch (g_Plan[id])
	{
		case P_GUN:
		{
			new e = g_PlanEnt[id]
			if (has_gun(id) || !pev_valid(e) || now - g_PlanSince[id] > 50.0)
			{
				g_Plan[id] = P_NONE
				return
			}
			// (a dropped gun someone else took: another)
			if (!in_list(e, g_GunBtn, g_GunBtnN) && !in_list(e, g_Equip, g_EquipN) && (pev(e, pev_effects) & EF_NODRAW))
			{
				if (!pick_gun(id, o, 2500.0))
					g_Plan[id] = P_NONE
				return
			}
			lsbot_block_pickup(id, 0.0)
			if (in_list(e, g_GunBtn, g_GunBtnN))
			{
				// a button that hands out guns: there, a look at it and a press
				new Float:at[3], Float:eye[3]
				ent_center(e, at)
				eye = o
				eye[2] += 17.0
				if (get_distance_f(eye, at) < 100.0)
				{
					lsbot_look_at(id, at, 1.0)
					dllfunc(DLLFunc_Use, e, id)
					jlog("gun_button %d btn %d", id, e)
					// (once: what it gave, or nothing, then on with a gun or without)
					g_PlanEnt[id] = 0
					g_Plan[id] = P_NONE
					return
				}
				lsbot_go_to(id, g_PlanPos[id], 98, 5.0, 24.0)
			}
			else
				lsbot_go_to(id, g_PlanPos[id], 98, 5.0, 30.0)
		}
		case P_VENT:
		{
			new e = g_PlanEnt[id]
			if (g_VentStep[id])
			{
				// through it, then off: a hiding place or far from the guards
				if (get_distance_f(o, g_Through[id]) < 90.0 || now - g_PlanSince[id] > 60.0)
				{
					jlog("vent_through %d t %.1f made %d", id, now - g_RoundStart, get_distance_f(o, g_Through[id]) < 90.0)
					g_VentStep[id] = 0
					g_Plan[id] = g_SecretN && random_num(0, 1) ? P_SECRET : P_RUN
					pick_plan_target(id)
					return
				}
				lsbot_go_to(id, g_Through[id], 98, 4.0, 40.0)
				return
			}
			if (!pev_valid(e) || pev(e, pev_solid) == SOLID_NOT || now - g_PlanSince[id] > 40.0)
			{
				if (pev_valid(e) && pev(e, pev_solid) == SOLID_NOT && vent_far_side(e, o, g_Through[id]))
				{
					jlog("vent_broken %d t %.1f", id, now - g_RoundStart)
					g_VentStep[id] = 1
					lsbot_go_to(id, g_Through[id], 98, 4.0, 40.0)
					return
				}
				g_Plan[id] = P_RUN
				pick_plan_target(id)
				return
			}
			if (get_distance_f(o, g_PlanPos[id]) < 110.0)
			{
				// (not with a guard right there: a swing would catch him)
				new ng = nearest_guard(id), Float:gp[3]
				if (ng)
				{
					pev(ng, pev_origin, gp)
					if (get_distance_f(o, gp) < 150.0)
						return
				}
				lsbot_force_knife(id, 2.0)
				lsbot_look_at(id, g_PlanPos[id], 1.2)
				lsbot_force_fire(id, 1.0)
			}
			else
				lsbot_go_to(id, g_PlanPos[id], 98, 4.0, 60.0)
		}
		case P_STAB:
		{
			new g = nearest_guard(id)
			if (!g)
				return
			lsbot_force_knife(id, 3.0)
			lsbot_set_enemy(id, g, 10.0, LSB_ENEMY_HUNT)
		}
		case P_RUN:
		{
			lsbot_go_to(id, g_PlanPos[id], 95, 5.0, 150.0)
		}
		case P_SECRET:
		{
			// through the fake wall and lie low there; found, it fights
			if (get_distance_f(o, g_PlanPos[id]) < 120.0)
			{
				if (g_PlanEnt[id] == 0)
				{
					g_PlanEnt[id] = -1
					jlog("secret_reached %d t %.1f", id, now - g_RoundStart)
				}
				lsbot_freeze(id, 3.0)
			}
			else
				lsbot_go_to(id, g_PlanPos[id], 95, 5.0, 80.0)
		}
		default:
		{
			// a rebel with a gun, or caught out: fights the guards
			if (!lsbot_get_forced_enemy(id))
			{
				new g = nearest_guard(id)
				if (g)
					lsbot_set_enemy(id, g, 10.0, has_gun(id) ? LSB_ENEMY_HUNT : 0)
			}
		}
	}
}

// The far side of a broken vent: under a grate in the floor, past one in a wall (the side away from
// the rebel), on the nav
bool:vent_far_side(e, const Float:o[3], Float:out[3])
{
	new Float:mn[3], Float:mx[3], Float:c[3]
	pev(e, pev_absmin, mn)
	pev(e, pev_absmax, mx)
	ent_center(e, c)
	out = c
	if (mx[2] - mn[2] <= 16.0)
		out[2] = mn[2] - 40.0
	else if (mx[0] - mn[0] < mx[1] - mn[1])
	{
		out[0] += o[0] < c[0] ? 64.0 : -64.0
		out[2] = mn[2] + 20.0
	}
	else
	{
		out[1] += o[1] < c[1] ? 64.0 : -64.0
		out[2] = mn[2] + 20.0
	}
	return !g_Mesh || botnav_area_at(out) >= 0
}

// What a bot that's just been made a rebel does when it had no plan of its own: a hothead fights;
// the rest go for a gun close by, a secret way or a run, else fight
rebel_choice(id)
{
	if (!is_user_bot(id) || g_Plan[id] != P_NONE || !g_Live || has_gun(id))
		return
	new temper = g_NoPeople ? 1 : people_get(id, "temper")
	if (temper == 2 || random_num(1, 100) <= 30)
		return
	new Float:o[3]
	pev(id, pev_origin, o)
	if (pick_gun(id, o, 1500.0))
		g_Plan[id] = P_GUN
	else
	{
		g_Plan[id] = g_SecretN && random_num(0, 1) ? P_SECRET : P_RUN
		pick_plan_target(id)
	}
	if (g_Plan[id] == P_NONE || g_Plan[id] == P_STAB)
	{
		g_Plan[id] = P_NONE
		return
	}
	g_PlanSince[id] = get_gametime()
	jlog("plan %d %s t %.1f traits %s caught_out 1", id, PLAN_ID[g_Plan[id]], get_gametime() - g_RoundStart, g_Persona[id])
}

// A rebel bot going through a broken vent crawls through it (a vent is lower than a man standing)
public fw_cmdstart(id, uc, seed)
{
	if (id < 1 || id > g_MaxPlayers || !g_VentStep[id] || !is_user_alive(id) || !is_user_bot(id))
		return FMRES_IGNORED
	new e = g_PlanEnt[id]
	if (!pev_valid(e))
		return FMRES_IGNORED
	new Float:o[3], Float:c[3]
	pev(id, pev_origin, o)
	ent_center(e, c)
	if (get_distance_f(o, c) > 110.0)
		return FMRES_IGNORED
	set_uc(uc, UC_Buttons, get_uc(uc, UC_Buttons) | IN_DUCK)
	return FMRES_IGNORED
}

bool:has_gun(id)
{
	new w[32], n
	get_user_weapons(id, w, n)
	for (new i = 0; i < n; i++)
		if (w[i] != CSW_KNIFE)
			return true
	return false
}

/* ---- people's commands ---------------------------------------------------------------- */

public cmd_say(id)
{
	if (!get_pcvar_num(g_pOn))
		return PLUGIN_CONTINUE
	new said[64]
	read_args(said, charsmax(said))
	remove_quotes(said)
	trim(said)
	if (said[0] != '/' && said[0] != '!')
		return PLUGIN_CONTINUE
	new cmd[16]
	copy(cmd, charsmax(cmd), said[1])
	new sp = contain(cmd, " ")
	if (sp >= 0)
		cmd[sp] = 0
	if (equali(cmd, "jb") || equali(cmd, "rules"))
	{
		rules(id)
		return PLUGIN_HANDLED
	}
	if (equali(cmd, "lr"))
	{
		if (g_LrOffered == id && obeying(id) && !g_DuelOn)
			lr_menu(id)
		else
			client_print(id, print_chat, "[Jailbreak] Only the last prisoner gets a last request.")
		return PLUGIN_HANDLED
	}
	if (equali(cmd, "w") || equali(cmd, "warden") || equali(cmd, "simon"))
	{
		claim_warden(id)
		return PLUGIN_HANDLED
	}
	if (equali(cmd, "uw") || equali(cmd, "unwarden"))
	{
		if (id == g_Warden)
		{
			g_Warden = 0
			say_all("^3%n^1 is no longer the warden.", id)
			set_task(2.0, "task_pick_warden", TASK_WARDEN)
		}
		return PLUGIN_HANDLED
	}
	if (id != g_Warden)
		return PLUGIN_CONTINUE
	if (equali(cmd, "menu") || equali(cmd, "wm"))
		warden_menu(id)
	else if (equali(cmd, "open"))
		order_cmd(id, 0)
	else if (equali(cmd, "fd") || equali(cmd, "freeday"))
		order_cmd(id, 1)
	else if (equali(cmd, "stay"))
		order_cmd(id, 2)
	else if (equali(cmd, "follow"))
		order_cmd(id, 3)
	else if (equali(cmd, "goto"))
		order_cmd(id, 4)
	else if (equali(cmd, "race"))
		order_cmd(id, 5)
	else if (equali(cmd, "box"))
		order_cmd(id, 6)
	else if (equali(cmd, "cancel"))
		order_cmd(id, 7)
	else
		return PLUGIN_CONTINUE
	return PLUGIN_HANDLED
}

public cmd_menu(id)
{
	if (id == g_Warden)
		warden_menu(id)
	else
		claim_warden(id)
	return PLUGIN_HANDLED
}

claim_warden(id)
{
	if (!g_Live && !is_user_alive(id))
		return
	if (!is_user_alive(id) || get_user_team(id) != CT_TEAM)
	{
		client_print(id, print_chat, "[Jailbreak] Only a living guard can be the warden.")
		return
	}
	if (g_Warden && is_user_alive(g_Warden) && !g_WardenBot)
	{
		client_print(id, print_chat, "[Jailbreak] %n is already the warden.", g_Warden)
		return
	}
	if (id == g_Warden)
	{
		warden_menu(id)
		return
	}
	remove_task(TASK_WARDEN)
	make_warden(id, g_Warden ? "took over" : "claimed")
}

warden_menu(id)
{
	new m = menu_create("\yWarden's orders", "warden_menu_h")
	menu_additem(m, g_CellsOpen ? "\dOpen the cells (open)" : "Open the cells")
	menu_additem(m, "Freeday")
	menu_additem(m, "Stay where you are")
	menu_additem(m, "Follow me")
	menu_additem(m, "Go to where I'm looking")
	menu_additem(m, "Race to where I'm looking (last one loses)")
	menu_additem(m, "Boxing (prisoners fight)")
	menu_additem(m, "No orders")
	menu_additem(m, "Mark the prisoner I'm looking at as a rebel")
	menu_setprop(m, MPROP_PERPAGE, 0)
	menu_setprop(m, MPROP_EXIT, MEXIT_ALL)
	menu_display(id, m)
}

public warden_menu_h(id, m, item)
{
	menu_destroy(m)
	if (item < 0 || id != g_Warden || !is_user_alive(id))
		return PLUGIN_HANDLED
	order_cmd(id, item)
	if (item != 8)
		warden_menu(id)
	return PLUGIN_HANDLED
}

order_cmd(id, item)
{
	new Float:aim[3]
	new ia[3]
	get_user_origin(id, ia, 3)
	IVecFVec(ia, aim)
	aim[2] += 16.0
	switch (item)
	{
		case 0: open_cells(id, OPEN_MENU)
		case 1:
		{
			if (!g_CellsOpen)
				open_cells(id, OPEN_MENU)
			set_order(O_FREEDAY, id, Float:{0.0, 0.0, 0.0})
		}
		case 2: set_order(O_STAY, id, Float:{0.0, 0.0, 0.0})
		case 3:
		{
			new Float:o[3]
			pev(id, pev_origin, o)
			set_order(O_FOLLOW, id, o)
		}
		case 4: set_order(O_GOTO, id, aim)
		case 5: set_order(O_RACE, id, aim)
		case 6: set_order(O_BOX, id, Float:{0.0, 0.0, 0.0})
		case 7: set_order(O_NONE, id, Float:{0.0, 0.0, 0.0})
		case 8:
		{
			new target, body
			get_user_aiming(id, target, body, 3000)
			if (target >= 1 && target <= g_MaxPlayers && is_user_alive(target) && get_user_team(target) == T_TEAM)
				make_rebel(target, "the warden says so")
		}
	}
}

rules(id)
{
	client_print(id, print_chat, "[Jailbreak] Prisoners (T) do what the warden says; guards (CT) may only kill rebels.")
	client_print(id, print_chat, "[Jailbreak] Rebels: hitting a guard, picking up a gun, not following orders. Killing anyone else is a freekill.")
	client_print(id, print_chat, "[Jailbreak] Guards: /w to be the warden, /menu for orders. The last prisoner gets a last request (/lr).")
}

/* ---- HUD, helpers -------------------------------------------------------------------------- */

public task_hud()
{
	if (!get_pcvar_num(g_pOn) || !g_Day)
		return
	new rebels[96], n
	for (new id = 1; id <= g_MaxPlayers && n < 4; id++)
		if (is_user_alive(id) && g_Rebel[id])
		{
			new name[20]
			get_user_name(id, name, charsmax(name))
			format(rebels, charsmax(rebels), "%s%s%s", rebels, n ? ", " : "", name)
			n++
		}
	new warden[32]
	if (g_Warden && is_user_connected(g_Warden))
		get_user_name(g_Warden, warden, charsmax(warden))
	else
		copy(warden, charsmax(warden), "none")
	set_hudmessage(110, 200, 255, 0.02, 0.2, 0, 0.0, 1.1, 0.0, 0.0, -1)
	if (g_DuelOn)
		ShowSyncHudMsg(0, g_Hud, "Day %d  |  Warden: %s^nLast request: %n vs %n (%s)", g_Day, warden, g_Duel[0], g_Duel[1], DUEL_NAME[g_DuelKind])
	else
		ShowSyncHudMsg(0, g_Hud, "Day %d%s  |  Warden: %s^nOrder: %s^nCells: %s%s%s", g_Day, g_Freeday ? " (freeday)" : "", warden,
			ORDER_NAME[g_Order], g_CellsOpen ? "open" : "shut", n ? "^nRebels: " : "", rebels)
}

ring(const Float:at[3])
{
	message_begin(MSG_BROADCAST, SVC_TEMPENTITY)
	write_byte(TE_BEAMCYLINDER)
	engfunc(EngFunc_WriteCoord, at[0])
	engfunc(EngFunc_WriteCoord, at[1])
	engfunc(EngFunc_WriteCoord, at[2] - 10.0)
	engfunc(EngFunc_WriteCoord, at[0])
	engfunc(EngFunc_WriteCoord, at[1])
	engfunc(EngFunc_WriteCoord, at[2] + 150.0)
	write_short(g_Beam)
	write_byte(0)
	write_byte(0)
	write_byte(12)
	write_byte(8)
	write_byte(0)
	write_byte(g_Order == O_RACE ? 255 : 80)
	write_byte(200)
	write_byte(g_Order == O_RACE ? 60 : 255)
	write_byte(200)
	write_byte(0)
	message_end()
}

restore_ff()
{
	if (g_FFSet && g_pFF)
		set_pcvar_num(g_pFF, g_FFWas)
	g_FFSet = false
}

say_all(const fmt[], any:...)
{
	new msg[192]
	vformat(msg, charsmax(msg), fmt, 2)
	client_print_color(0, print_team_default, "^4[Jailbreak]^1 %s", msg)
}

jlog(const fmt[], any:...)
{
	if (!get_pcvar_num(g_pLog))
		return
	new msg[256]
	vformat(msg, charsmax(msg), fmt, 2)
	log_to_file("jailbreak.log", "JB %.1f %s", get_gametime(), msg)
}

public cmd_info()
{
	new name[64], cls[32]
	server_print("Jailbreak: day %d, warden %d, order %s, cells %s (%s)", g_Day, g_Warden, ORDER_ID[g_Order], g_CellsOpen ? "open" : "shut", OPEN_ID[g_OpenHow])
	server_print("  %d T spawns, %d cell doors, %d spots, mesh %d", g_TSpawnN, g_CellDoorN, g_SpotN, g_Mesh)
	for (new i = 0; i < g_CellBtnN; i++)
	{
		new Float:c[3]
		ent_center(g_CellBtn[i], c)
		pev(g_CellBtn[i], pev_classname, cls, charsmax(cls))
		pev(g_CellBtn[i], pev_target, name, charsmax(name))
		server_print("  cell button %d: %s -> %s at %.0f %.0f %.0f", g_CellBtn[i], cls, name, c[0], c[1], c[2])
	}
	server_print("  guns %d, equip triggers %d, vents %d", g_GunsN, g_EquipN, g_VentN)
	for (new id = 1; id <= g_MaxPlayers; id++)
		if (is_user_connected(id))
		{
			new Float:o[3]
			pev(id, pev_origin, o)
			new w[32], wn, wl[64]
			if (is_user_alive(id))
				get_user_weapons(id, w, wn)
			for (new i = 0; i < wn; i++)
				format(wl, charsmax(wl), "%s%d,", wl, w[i])
			server_print("  %2d %-20n team %d %s%s plan %s fk %d at %.0f %.0f %.0f hp %d ap %d w %s", id, id, get_user_team(id), is_user_alive(id) ? "alive" : "dead",
				g_Rebel[id] ? " REBEL" : "", PLAN_ID[g_Plan[id]], g_Freekills[id], o[0], o[1], o[2], get_user_health(id), get_user_armor(id), wl)
		}
	return PLUGIN_HANDLED
}

// jb_order <menu item 0-8> [x y z]: an order from the warden as a person gives it (tests: the bot
// warden stops giving its own; the item numbers are the warden menu's)
public cmd_order()
{
	if (!g_Warden || !is_user_alive(g_Warden))
	{
		server_print("no warden")
		return PLUGIN_HANDLED
	}
	g_WardenBot = false
	new a[16], item
	read_argv(1, a, charsmax(a))
	item = str_to_num(a)
	if (read_argc() >= 5 && (item == 4 || item == 5))
	{
		new Float:at[3]
		for (new k = 0; k < 3; k++)
		{
			read_argv(2 + k, a, charsmax(a))
			at[k] = str_to_float(a)
		}
		set_order(item == 4 ? O_GOTO : O_RACE, g_Warden, at)
	}
	else
		order_cmd(g_Warden, item)
	server_print("order %s", ORDER_ID[g_Order])
	return PLUGIN_HANDLED
}

public cmd_equip()
{
	new a[8]
	read_argv(1, a, charsmax(a))
	new id = str_to_num(a)
	if (!is_user_alive(id))
		return PLUGIN_HANDLED
	task_equip(TASK_EQUIP + id)
	new w[32], wn
	get_user_weapons(id, w, wn)
	server_print("equip %d: %d weapons, first %d, armor %d", id, wn, w[0], get_user_armor(id))
	return PLUGIN_HANDLED
}

// jb_route <player> <x> <y> <z>: the nav route from where that player stands (tests)
public cmd_route()
{
	new a[16], Float:from[3], Float:to[3], Float:pts[96]
	read_argv(1, a, charsmax(a))
	new id = str_to_num(a)
	if (!is_user_alive(id) || g_NoNav)
		return PLUGIN_HANDLED
	pev(id, pev_origin, from)
	for (new k = 0; k < 3; k++)
	{
		read_argv(2 + k, a, charsmax(a))
		to[k] = str_to_float(a)
	}
	new n = botnav_route(from, to, pts, 32)
	server_print("route %d points from %.0f %.0f %.0f", n, from[0], from[1], from[2])
	for (new i = 0; i < n; i++)
		server_print("  %.0f %.0f %.0f", pts[i * 3], pts[i * 3 + 1], pts[i * 3 + 2])
	return PLUGIN_HANDLED
}

public client_disconnected(id)
{
	g_Freekills[id] = 0
	g_FkMove[id] = false
	g_Rebel[id] = false
	if (id == g_Warden)
	{
		g_Warden = 0
		if (g_Live)
			set_task(2.0, "task_pick_warden", TASK_WARDEN)
	}
	if (g_DuelOn && (id == g_Duel[0] || id == g_Duel[1]))
		end_duel(id == g_Duel[0] ? g_Duel[1] : g_Duel[0], "left")
}
