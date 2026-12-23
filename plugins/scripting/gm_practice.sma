/*
	gm_practice - Loner-Strike's Practice mode: drills for grenades, aim, deathmatch warmup, prefire,
	retakes and executes, and the ones people build themselves (the app's Play > Practice).

	A drill is a small file the app writes before the game starts (BUILD-SPEC.md section 2):
	  addons/amxmodx/data/gamemodes/practice/drill.ini
	Built-in modes are drills too, so there is one way to run all of them. Bot spots also come from
	the map: ls_marker entities with kind=prac_bot / prac_spawn / prac_plant (the map editor's
	Practice kit; our aim map has them), and map packs (components/<map>.practice.ini).

	The heavy parts are the bot brain's (cs_bot_ls_prac.cpp, `ls_prac ...`, cvar bot_ls_practice):
	the 20 last throws of each player and exact rethrows, the path preview and real path, lineup
	markers, flash reports, bots held on spots, the planted bomb and "show me" throws. This plugin
	holds the menus, the HUD, the drill's rules and the session results the app reads.

	  F3 or say /prac            the drill's menu (the Game menu is one item in it)
	  .rethrow .back .next .prev .save <name> .clear .noclip .god .reset .preview .trail
	                             chat words for people coming from CS:GO practice servers
	  prac_do <action> [args]    server command: the app's Practice page acts with it
	                             (rethrow, back, next, prev, lineup <id>, reset, clear, show <id>,
	                             drill, preview <0|1>, trail <0|1>, flashcheck <0|1>, noclip, god)

	Dying (each drill's rule, in human_died): an attempt ends and the drill starts over from its start
	a moment later, with a line saying how far you got - prefire (the route), retakes and executes
	(the round ends then and the next starts after mp_round_restart_delay, no round-end wait), and your
	own drills with reset=death. Deathmatch, aim and targets just bring you back (in deathmatch dying
	is part of it; aim and targets count kills, not attempts); grenades put you back on your lineup.
	Each drill says where to go when it starts and again after every restart (say_start), and its
	HUD keeps it; executes read your part of the plan from gm_trail (trail_info).

	Session results: data/gamemodes/practice/sessions/<start>-<player>.json, rewritten every 30 s and
	when the drill, the map or the player ends. "active_secs" counts 30-second windows in which the
	player threw, rethrew, hit, killed or cleared a drill step (Career counts only active time).
*/

#include <amxmodx>
#include <amxmisc>
#include <fakemeta>
#include <hamsandwich>
#include <cstrike>
#include <fun>
#include <ls_cmd>
#include <ls_lang>

#pragma semicolon 1

#define PLUGIN  "GM Practice"
#define VERSION "1.0"
#define AUTHOR  "Loner-Strike"

/* gm_components (optional): map and pack markers */
native ls_marker_find(const kind[], start = 0);
native bool:ls_marker_get(ent, const key[], out[], len);
/* gm_trail (optional): the person's part of the plan (executes) */
native trail_info(id, plan[], plen, part[], partlen, place[], placelen);

#define MAX_SPOTS    256
#define MAX_SPAWNS   32
#define MAX_LINEUPS  160
#define MAX_PLANTS   4
#define MAX_EVLEN    256
#define MAX_BREAKS   16
#define MAX_DOORNEEDS 64
#define MAX_DOORS     8
/* a door's state this round (doors a lineup needs open or shut) */
#define DS_UNKNOWN   -1
#define DS_SHUT       0
#define DS_OPEN_T     1
#define DS_OPEN_CT    2

#define TASK_TICK    7740100
#define TASK_EV      7740200
#define TASK_SAVE    7740300
#define TASK_SETUP   7740400
#define TASK_RESP    7740500
#define TASK_RESET   7740600
#define TASK_HUD     7740700
#define TASK_PHASE   7740800
#define TASK_BREAK   7740900
#define TASK_HINT    7741000
#define TASK_ROUNDEND 7741100
#define TASK_ENDCHECK 7741200

/* seconds from a death to the drill's restart (prefire; retakes and executes: mp_round_restart_delay) */
#define RESTART_SECS 1.5
#define ROUND_RESTART_SECS 2.0

/* drill kinds */
enum { DK_GRENADES = 0, DK_AIM, DK_DM, DK_PREFIRE, DK_RETAKE, DK_EXECUTE, DK_CUSTOM, DK_TARGETS, DK_COUNT };
new const KIND_WORD[DK_COUNT][] = { "grenades", "aim", "dm", "prefire", "retake", "execute", "custom", "targets" };

/* tools (bits) */
#define T_RETHROW    (1<<0)
#define T_BACK       (1<<1)
#define T_LINEUPS    (1<<2)
#define T_PREVIEW    (1<<3)
#define T_TRAIL      (1<<4)
#define T_FLASH      (1<<5)
#define T_NOCLIP     (1<<6)
#define T_GOD        (1<<7)
#define T_CLEAR      (1<<8)
#define T_SAVE       (1<<9)
#define T_SHOW       (1<<10)
new const TOOL_WORD[][] = { "rethrow", "back", "lineups", "preview", "trail", "flashcheck", "noclip", "god", "clear", "save", "show" };

/* bot move styles (the brain's) */
new const MOVE_WORD[][] = { "hold", "strafe", "rush", "peek" };
new const MOVE_KEY[][] = { "PRAC_MOVE_HOLD", "PRAC_MOVE_STRAFE", "PRAC_MOVE_RUSH", "PRAC_MOVE_PEEK" };	/* what the menus show */

/* score rules */
enum { SC_NONE = 0, SC_KILLS, SC_TIME, SC_HEADSHOTS, SC_LANDED, SC_REACTION, SC_ROUNDS, SC_HABITS };
new const SCORE_WORD[][] = { "none", "kills", "time", "headshots", "landed", "reaction", "rounds", "habits" };

/* reset rules */
enum { RS_KEY = 0, RS_DEATH, RS_CLEAR, RS_TIMER };
new const RESET_WORD[][] = { "key", "death", "clear", "timer" };

/* order of spots */
enum { OR_ALL = 0, OR_ONE, OR_RANDOM };
new const ORDER_WORD[][] = { "all", "one", "random" };

/* ---- the drill ---- */
new g_Loaded;
new g_DrillId[48], g_DrillName[64], g_DrillMap[32];
new g_Kind = DK_GRENADES, g_KindNow = DK_GRENADES;
new g_Tools = T_RETHROW | T_BACK | T_LINEUPS | T_PREVIEW | T_TRAIL | T_NOCLIP | T_GOD | T_CLEAR | T_SAVE | T_SHOW;
/* loadout */
new g_LoPrimary[24], g_LoSecondary[24], g_LoFlash = 2, g_LoHe = 1, g_LoSmoke = 1, g_LoArmor = 100, g_LoHelmet = 1;
new g_LoMoney = 16000, g_LoInfAmmo = 1, g_LoInfNades = 1, g_LoKnife = 1;
/* rules */
new g_RuTimer, g_RuScore = SC_NONE, g_RuGoal, g_RuReset = RS_KEY, g_RuOrder = OR_ALL, g_RuPick;
new Float:g_RuRespawn = 0.6, g_RuRounds, g_RuHsOnly, g_RuBotArmor, g_RuBotHelmet, g_RuBotWeapon[24];
new Float:g_RuBotSkill = 0.5, g_RuReact, g_RuSwap, g_RuPistolEvery, g_RuBots, g_RuHumansTeam = 1;
new g_RuPhaseAim, g_RuPhaseDm, g_RuSkipAfter = 3, g_RuDryRun;
new g_Site;					/* retake: 0 random, 1 A, 2 B */
new g_Plan[48];				/* execute: the plan */
new g_PlanSide = 1;			/* 1 T, 2 CT */
new g_SpRowWant[16];
new g_RuCt = 3, g_RuT = 2;	/* retake: people + bots on each side */
new g_AimMove = -1, g_AimSpeed = 180, g_AimPattern, g_AimJump, g_AimCrouch, g_AimLook;	/* -1: the spot's own */
new g_AimArmor = -1, g_AimFight = -1, g_AimRegen, g_DmgBots = 100, g_DmgYou = 100, g_RefillHp, g_RefillAmmo;
new g_Light, g_Metro, g_ChallengeN, g_ChallengeAt, g_ChallengeKills, g_Tap, g_NoSpread, g_PenInfo, g_NoReload;
new g_SideRange[9] = { 5, 5, 5, 5, 5, 5, 5, 5, 5 };	/* per side: rings shown (0 closed); lane/long/wall: 0 off, 5 on */
new g_AimOneSide;										/* "90 degrees": only this side (0 all) */
new const SPEEDS[] = { 100, 140, 180, 230, 250 };
new const LOOK_KEY[][] = { "PRAC_LOOK_STATIC", "PRAC_LOOK_PLAYER", "PRAC_LOOK_AWAY" };	/* what the menus show */
new const LOOK_WORD[][] = { "static", "player", "away" };			/* aim: one row of the map's bots (row=near|mid|far|lane|...) */

/* spots */
new g_NSpots;
new Float:g_SpO[MAX_SPOTS][3], Float:g_SpYaw[MAX_SPOTS], Float:g_SpPitch[MAX_SPOTS];
new g_SpDuck[MAX_SPOTS], g_SpMove[MAX_SPOTS], g_SpFight[MAX_SPOTS], g_SpReact[MAX_SPOTS], g_SpTeam[MAX_SPOTS];
new g_SpWeapon[MAX_SPOTS][24], g_SpOrder[MAX_SPOTS], g_SpName[MAX_SPOTS][32], g_SpSite[MAX_SPOTS], g_SpWidth[MAX_SPOTS];
new g_SpArmor[MAX_SPOTS], g_SpHelmet[MAX_SPOTS];
new g_SpSide[MAX_SPOTS], g_SpRing[MAX_SPOTS];	/* aim map: side 0 any, 1-4 n/e/s/w, 5 lane, 6 long, 7 wall, 8 peek; ring 1-5 */
/* spawns */
new g_NSpawns;
new Float:g_SwO[MAX_SPAWNS][3], Float:g_SwYaw[MAX_SPAWNS], g_SwTeam[MAX_SPAWNS], g_SwSite[MAX_SPAWNS], g_SwLevel[MAX_SPAWNS];
/* retake plant spots */
new g_NPlants;
new Float:g_PlO[MAX_PLANTS][3], g_PlSite[MAX_PLANTS];
/* lineups */
new g_NLineups;
new g_LuId[MAX_LINEUPS], g_LuKind[MAX_LINEUPS][8], g_LuHow[MAX_LINEUPS][8], g_LuName[MAX_LINEUPS][48], g_LuTip[MAX_LINEUPS][72], g_LuR[MAX_LINEUPS];
new g_LuSrc[MAX_LINEUPS][12], g_LuN[MAX_LINEUPS];

/* ---- players ---- */
new g_Lineup[33] = { -1, ... };	/* index into the lineups */
new bool:g_Preview[33], bool:g_Trail[33], bool:g_FlashChk[33], bool:g_Noclip[33], bool:g_God[33];
new Float:g_LastAct[33];
/* stats (the session) */
new g_SesStart[33], g_SesActWin[33], g_SesLastWin[33];
new g_StThrows[33], g_StRethrows[33], g_StLanded[33], g_StKills[33], g_StHs[33], g_StShots[33], g_StHits[33];
new g_StSteps[33], g_StRounds[33], g_StWon[33], g_StLost[33], g_StDeaths[33], g_StWallbangs[33];
new g_StTaps[33], g_StBursts[33], g_StMovingShots[33], g_StDuckShots[33], g_StScore[33];
new g_LuTries[33][MAX_LINEUPS], g_LuLanded[33][MAX_LINEUPS], g_LuBest[33][MAX_LINEUPS];
new g_SpDeaths[33][MAX_SPOTS], g_SpBest[33][MAX_SPOTS], g_SpSkipped[MAX_SPOTS];
new Array:g_Ttd[33], Array:g_React[33], Array:g_LostLeft[33], Array:g_Flashes[33], Array:g_Runs[33];
/* the burst being fired */
new g_BurstShots[33], Float:g_BurstLast[33], g_BurstHits[33];

/* ---- bots ---- */
new g_BotSpot[33] = { -1, ... };		/* the spot a bot holds */
new g_SpotBot[MAX_SPOTS];				/* the bot on a spot (0 none) */
new Float:g_SpotSeen[MAX_SPOTS];		/* when the person first saw it (0 not yet) */
new Float:g_SpotUp[MAX_SPOTS];			/* when it went up */
new Float:g_SwUp[MAX_SPAWNS];			/* when someone last started there */
new g_Step, g_Route[MAX_SPOTS], g_RouteN, g_RouteDeathsRow, g_RouteRuns;
new Float:g_RouteStart, bool:g_RouteGo, Float:g_RouteBest;
new g_Person;							/* the person the drill is run for (the first human) */

/* ---- round state ---- */
new g_SiteNow, Float:g_RoundAt, g_RoundNo;
new Float:g_TimerEnd;

new Float:g_RethrowAt[33];
new bool:g_MenuSaid[33];				/* how to stop or switch, said once a drill */
new bool:g_HintDue[33];					/* the drill's start line at their next spawn */
new bool:g_BackToLineup[33];			/* grenades: died, back on the lineup at the respawn */
new g_Applied, g_TrailOk;
new g_RoundOver;
new g_HintTries[33];						/* the round has ended (Round_End), till the next starts */
new g_pVer, g_pOn, g_pDebug;
new g_EvSerial;
new g_DataDir[160];

public plugin_natives()
{
	set_native_filter("native_filter");
	register_native("prac_kind", "n_prac_kind");
}

public native_filter(const name[], index, trap)
	return trap ? PLUGIN_CONTINUE : PLUGIN_HANDLED;

public n_prac_kind(plugin, params)
	return g_KindNow;

public plugin_precache()
{
	targets_precache();
	precache_sound("buttons/blip1.wav");
}

public plugin_init()
{
	register_plugin(PLUGIN, VERSION, AUTHOR);
	ls_register_dictionaries();
	g_pVer = register_cvar("gm_prac_ver", "1", FCVAR_SERVER);
	g_pOn = register_cvar("gm_prac", "1");
	g_pDebug = register_cvar("gm_prac_debug", "0");
	#pragma unused g_pVer

	register_clcmd("say /prac", "cmd_menu");
	register_clcmd("say_team /prac", "cmd_menu");
	register_clcmd("prac", "cmd_menu");
	register_clcmd("say", "cmd_say");
	register_clcmd("say_team", "cmd_say");
	register_srvcmd("prac_do", "srv_do");

	register_logevent("ev_round_start", 2, "1=Round_Start");
	register_logevent("ev_round_end", 2, "1=Round_End");
	register_event("HLTV", "ev_new_round", "a", "1=0", "2=0");
	register_event("DeathMsg", "ev_death", "a");

	RegisterHamPlayer(Ham_Spawn, "ham_spawn_post", 1);
	RegisterHamPlayer(Ham_TraceAttack, "ham_trace_attack");
	RegisterHamPlayer(Ham_TakeDamage, "ham_take_damage_post", 1);
	register_forward(FM_SetModel, "fw_set_model_post", 1);
	RegisterHam(Ham_Use, "func_button", "ham_button_use", 1);
	RegisterHam(Ham_TraceAttack, "info_target", "ham_target_hit");
	RegisterHamPlayer(Ham_TakeDamage, "ham_take_damage_pre");
	new const GUNS[][] = { "weapon_p228", "weapon_scout", "weapon_xm1014", "weapon_mac10", "weapon_aug", "weapon_elite",
		"weapon_fiveseven", "weapon_ump45", "weapon_sg550", "weapon_galil", "weapon_famas", "weapon_usp", "weapon_glock18",
		"weapon_awp", "weapon_mp5navy", "weapon_m249", "weapon_m3", "weapon_m4a1", "weapon_tmp", "weapon_g3sg1",
		"weapon_deagle", "weapon_sg552", "weapon_ak47", "weapon_p90" };
	for (new i = 0; i < sizeof GUNS; i++)
		RegisterHam(Ham_Weapon_PrimaryAttack, GUNS[i], "ham_primary_post", 1);

	get_datadir(g_DataDir, charsmax(g_DataDir));
	add(g_DataDir, charsmax(g_DataDir), "/gamemodes/practice");
	if (!dir_exists(g_DataDir))
		mkdir(g_DataDir);
	new sd[192];
	formatex(sd, charsmax(sd), "%s/sessions", g_DataDir);
	if (!dir_exists(sd))
		mkdir(sd);

	for (new i = 1; i <= 32; i++)
	{
		g_Ttd[i] = ArrayCreate(1);
		g_React[i] = ArrayCreate(1);
		g_LostLeft[i] = ArrayCreate(1);
		g_Flashes[i] = ArrayCreate(40);
		g_Runs[i] = ArrayCreate(1);
	}
}

public plugin_cfg()
{
	/* the mode's cfg ran; the drill goes on top a moment later (gamemodes sets its own cvars first;
	   it puts the mode's cfg and the saved settings back at 4 s: prac_cfg_again is the hook for after it) */
	g_TrailOk = is_plugin_loaded("gm_trail.amxx", true) >= 0;
	set_task(1.0, "task_setup", TASK_SETUP);
	set_task(0.1, "task_ev", TASK_EV, _, _, "b");
	set_task(0.05, "task_tick", TASK_TICK, _, _, "b");
	set_task(30.0, "task_save", TASK_SAVE, _, _, "b");
	set_task(0.5, "task_hud", TASK_HUD, _, _, "b");
}

public plugin_end()
{
	for (new i = 1; i <= 32; i++)
		if (g_SesStart[i])
			save_session(i, true);
}

/* ============================================================================================
   The drill file
   ============================================================================================ */

public task_setup()
{
	load_drill();
	/* (a fresh map: every door starts shut) */
	doors_all(DS_SHUT);
	apply_drill();
}

/* breakables a lineup needs broken (drill.ini "break <*N|targetname>"): broken by the brain
   (ls_prac break) at drill start, every round start (they come back each round) and after a reset */
new g_Breaks[MAX_BREAKS][32], g_NBreaks;

stock run_breaks()
{
	for (new i = 0; i < g_NBreaks; i++)
		ls_brain_now("ls_prac break %s", g_Breaks[i]);
}

/* doors a lineup needs open (the T way or the CT way) or shut, per lineup: drill.ini
   "door <lineup id> open <*N|targetname> t|ct" / "door <lineup id> shut <*N|targetname>" (nuke's
   lobby door: some lineups need it open from T, one from CT, three shut). The door state follows
   the current lineup: the one the person last went to (lineup_go: .next/.prev, the menu, "lineup
   <id>"), else the drill's first. Open: ls_prac open now (the brain holds it open the rest of the
   round). Shut, or open the other way, while it's open: a round restart (the game closes every
   door at Restart), then the lineup is applied again and the player put back on it. A lineup
   with no door line keeps the door as it is. */
new g_DnLu[MAX_DOORNEEDS], g_DnDoor[MAX_DOORNEEDS], g_DnWant[MAX_DOORNEEDS], g_NDn;
new g_DoorName[MAX_DOORS][32], g_DoorState[MAX_DOORS], g_NDoors;
new g_DoorRestartFor;	/* the player a round restart was made for (put back on their lineup after it) */

stock door_slot(const what[])
{
	for (new i = 0; i < g_NDoors; i++)
		if (equal(g_DoorName[i], what))
			return i;
	if (g_NDoors >= MAX_DOORS)
		return -1;
	copy(g_DoorName[g_NDoors], 31, what);
	/* (a drill switched mid-map: the door may still be held open from before) */
	g_DoorState[g_NDoors] = DS_UNKNOWN;
	return g_NDoors++;
}

stock doors_all(st)
{
	for (new i = 0; i < g_NDoors; i++)
		g_DoorState[i] = st;
}

/* the doors lineup l wants, for player id: opens what it can now; true when a round restart was
   started for it (only with may_restart) */
stock bool:doors_for(id, l, bool:may_restart)
{
	if (!g_NDn || l < 0 || l >= g_NLineups)
		return false;
	new lid = g_LuId[l], bool:restart;
	for (new n = 0; n < g_NDn; n++)
	{
		if (g_DnLu[n] != lid)
			continue;
		new d = g_DnDoor[n], want = g_DnWant[n], now = g_DoorState[d];
		if (now == want)
			continue;
		if (want != DS_SHUT && now == DS_SHUT)
		{
			ls_brain_now("ls_prac open %s %s", g_DoorName[d], want == DS_OPEN_CT ? "ct" : "t");
			g_DoorState[d] = want;
		}
		else
			restart = true;
	}
	if (restart && may_restart)
	{
		g_DoorRestartFor = id;
		server_cmd("sv_restartround 1");
		return true;
	}
	return false;
}

/* after a round restart (and at drill start): the current lineup's doors again */
stock doors_now()
{
	if (!g_NDn)
		return;
	new id = g_DoorRestartFor;
	g_DoorRestartFor = 0;
	if (id && is_user_connected(id) && g_Lineup[id] >= 0 && g_Lineup[id] < g_NLineups)
	{
		/* the restart was for this lineup: back on its spot, doors as it wants */
		lineup_go(id, g_Lineup[id]);
		return;
	}
	id = g_Person;
	if (id && is_user_connected(id))
		doors_for(id, g_Lineup[id] >= 0 ? g_Lineup[id] : 0, true);
	else if (g_NLineups)
		doors_for(0, 0, false);
}

public task_breaks()
{
	run_breaks();
	doors_now();
}

stock reset_drill()
{
	g_Loaded = 0;
	g_NBreaks = 0;
	g_NDn = g_NDoors = 0;
	copy(g_DrillId, charsmax(g_DrillId), "grenades");
	g_DrillName[0] = 0;
	copy(g_DrillMap, charsmax(g_DrillMap), "*");
	g_Kind = g_KindNow = DK_GRENADES;
	g_Tools = T_RETHROW | T_BACK | T_LINEUPS | T_PREVIEW | T_TRAIL | T_NOCLIP | T_GOD | T_CLEAR | T_SAVE | T_SHOW;
	g_LoPrimary[0] = g_LoSecondary[0] = 0;
	g_LoFlash = 2; g_LoHe = 1; g_LoSmoke = 1; g_LoArmor = 100; g_LoHelmet = 1; g_LoMoney = 16000;
	g_LoInfAmmo = 1; g_LoInfNades = 1; g_LoKnife = 1;
	g_RuTimer = 0; g_RuScore = SC_NONE; g_RuGoal = 0; g_RuReset = RS_KEY; g_RuOrder = OR_ALL; g_RuPick = 0;
	g_RuRespawn = 0.6; g_RuRounds = 0; g_RuHsOnly = 0; g_RuBotArmor = 0; g_RuBotHelmet = 0; g_RuBotWeapon[0] = 0;
	g_RuBotSkill = 0.5; g_RuReact = 0; g_RuSwap = 0; g_RuPistolEvery = 0; g_RuBots = -1; g_RuHumansTeam = 1;
	g_RuPhaseAim = 0; g_RuPhaseDm = 0; g_RuSkipAfter = 3; g_RuDryRun = 0;
	g_Site = 0; g_Plan[0] = 0; g_PlanSide = 1; g_SpRowWant[0] = 0;
	g_NSpots = g_NSpawns = g_NPlants = g_NLineups = 0;
}

stock kind_of(const w[])
{
	for (new k = 0; k < DK_COUNT; k++)
		if (equali(w, KIND_WORD[k]))
			return k;
	return DK_CUSTOM;
}

stock word_index(const w[], const list[][], n, def)
{
	for (new k = 0; k < n; k++)
		if (equali(w, list[k]))
			return k;
	return def;
}

stock team_of(const w[])
{
	if (equali(w, "t") || equali(w, "1") || equali(w, "terrorist"))
		return 1;
	if (equali(w, "ct") || equali(w, "2"))
		return 2;
	return 0;
}

stock site_of(const w[])
{
	if (equali(w, "a") || equali(w, "1"))
		return 1;
	if (equali(w, "b") || equali(w, "2"))
		return 2;
	return 0;
}

/* key=value pairs after the first words of a line: the value of one key (quotes allowed) */
stock bool:kv(const line[], const key[], out[], len)
{
	new pos = 0, tok[160], k[32], v[128];
	while ((pos = argparse(line, pos, tok, charsmax(tok))) != -1)
	{
		new eq = contain(tok, "=");
		if (eq < 1)
			continue;
		copy(k, min(eq, charsmax(k)), tok);
		if (!equali(k, key))
			continue;
		copy(v, charsmax(v), tok[eq + 1]);
		if (v[0] == '"')
		{
			/* argparse keeps a quoted value whole only when the whole token is quoted: strip them */
			replace_all(v, charsmax(v), "^"", "");
		}
		copy(out, len, v);
		return true;
	}
	return false;
}

stock kvi(const line[], const key[], def)
{
	new v[32];
	return kv(line, key, v, charsmax(v)) ? str_to_num(v) : def;
}

stock Float:kvf(const line[], const key[], Float:def)
{
	new v[32];
	return kv(line, key, v, charsmax(v)) ? str_to_float(v) : def;
}

/* "name=..." may hold spaces in quotes: the text after name= to the end, unquoted */
stock tail_value(const line[], const key[], out[], len)
{
	new want[40];
	formatex(want, charsmax(want), " %s=", key);
	new at = containi(line, want);
	if (at < 0)
	{
		out[0] = 0;
		return 0;
	}
	new v[160];
	copy(v, charsmax(v), line[at + strlen(want)]);
	trim(v);
	if (v[0] == '"')
	{
		new e = contain(v[1], "^"");
		if (e >= 0)
			v[e + 1] = 0;
		copy(out, len, v[1]);
	}
	else
	{
		new sp = contain(v, " ");
		if (sp >= 0)
			v[sp] = 0;
		copy(out, len, v);
	}
	return strlen(out);
}

load_drill()
{
	reset_drill();
	new path[192];
	formatex(path, charsmax(path), "%s/drill.ini", g_DataDir);
	new f = fopen(path, "rt");
	new map[32];
	get_mapname(map, charsmax(map));
	if (!f)
	{
		/* no drill written (practice started from the Game menu): grenades on this map */
		log_amx("[practice] no drill file; grenades on %s", map);
		return;
	}
	new line[512], w[6][64];
	while (!feof(f))
	{
		fgets(f, line, charsmax(line));
		trim(line);
		if (!line[0] || line[0] == ';' || line[0] == '/')
			continue;
		arrayset(w[0], 0, 64);
		parse(line, w[0], 63, w[1], 63, w[2], 63, w[3], 63, w[4], 63, w[5], 63);
		if (equali(w[0], "id"))
			copy(g_DrillId, charsmax(g_DrillId), w[1]);
		else if (equali(w[0], "name"))
			copy(g_DrillName, charsmax(g_DrillName), w[1]);
		else if (equali(w[0], "map"))
			copy(g_DrillMap, charsmax(g_DrillMap), w[1]);
		else if (equali(w[0], "kind"))
			g_Kind = g_KindNow = kind_of(w[1]);
		else if (equali(w[0], "tools"))
			read_tools(line);
		else if (equali(w[0], "loadout"))
			read_loadout(line);
		else if (equali(w[0], "rules"))
			read_rules(line);
		else if (equali(w[0], "site"))
			g_Site = site_of(w[1]);
		else if (equali(w[0], "break") && w[1][0] && g_NBreaks < MAX_BREAKS)
			copy(g_Breaks[g_NBreaks++], 31, w[1]);
		else if (equali(w[0], "door") && w[3][0] && g_NDn < MAX_DOORNEEDS)
		{
			new d = door_slot(w[3]);
			if (d >= 0)
			{
				new n = g_NDn++;
				g_DnLu[n] = str_to_num(w[1]);
				g_DnDoor[n] = d;
				g_DnWant[n] = equali(w[2], "shut") ? DS_SHUT : equali(w[4], "ct") ? DS_OPEN_CT : DS_OPEN_T;
			}
		}
		else if (equali(w[0], "plan"))
		{
			copy(g_Plan, charsmax(g_Plan), w[1]);
			g_PlanSide = team_of(w[2]) ? team_of(w[2]) : 1;
		}
		else if (equali(w[0], "bot") && g_NSpots < MAX_SPOTS)
			read_spot(line, w);
		else if (equali(w[0], "spawn") && g_NSpawns < MAX_SPAWNS)
		{
			new n = g_NSpawns++;
			g_SwO[n][0] = str_to_float(w[1]); g_SwO[n][1] = str_to_float(w[2]); g_SwO[n][2] = str_to_float(w[3]);
			g_SwYaw[n] = str_to_float(w[4]);
			new v[16];
			g_SwTeam[n] = kv(line, "team", v, charsmax(v)) ? team_of(v) : 0;
			g_SwSite[n] = kv(line, "site", v, charsmax(v)) ? site_of(v) : 0;
			g_SwLevel[n] = kvi(line, "level", 0);
		}
		else if (equali(w[0], "plant") && g_NPlants < MAX_PLANTS)
		{
			new n = g_NPlants++;
			g_PlSite[n] = site_of(w[1]);
			g_PlO[n][0] = str_to_float(w[2]); g_PlO[n][1] = str_to_float(w[3]); g_PlO[n][2] = str_to_float(w[4]);
		}
		else if (equali(w[0], "lineup") && g_NLineups < MAX_LINEUPS)
		{
			/* lineup <id> <kind> <how> r=<radius> src=<era|book|mine|community> n=<count> name="..." tip="..." */
			new n = g_NLineups++;
			g_LuId[n] = str_to_num(w[1]);
			copy(g_LuKind[n], charsmax(g_LuKind[]), w[2]);
			copy(g_LuHow[n], charsmax(g_LuHow[]), w[3]);
			g_LuR[n] = kvi(line, "r", equali(w[2], "smoke") ? 64 : equali(w[2], "flash") ? 96 : 48);
			g_LuN[n] = kvi(line, "n", 0);
			if (!kv(line, "src", g_LuSrc[n], charsmax(g_LuSrc[])))
				copy(g_LuSrc[n], charsmax(g_LuSrc[]), "mine");
			tail_value(line, "tip", g_LuTip[n], charsmax(g_LuTip[]));
			tail_value(line, "name", g_LuName[n], charsmax(g_LuName[]));
			if (!g_LuName[n][0])
				formatex(g_LuName[n], charsmax(g_LuName[]), "#%d", g_LuId[n]);
		}
	}
	fclose(f);
	g_Loaded = 1;
	if (!equal(g_DrillMap, "*") && !equali(g_DrillMap, map))
		log_amx("[practice] drill %s is for %s, this is %s: its spots are left out", g_DrillId, g_DrillMap, map);
	if (!equal(g_DrillMap, "*") && !equali(g_DrillMap, map))
		g_NSpots = g_NSpawns = g_NPlants = 0;
	read_map_markers();
}

stock read_tools(const line[])
{
	g_Tools = 0;
	new pos = 0, tok[32];
	while ((pos = argparse(line, pos, tok, charsmax(tok))) != -1)
		for (new k = 0; k < sizeof TOOL_WORD; k++)
			if (equali(tok, TOOL_WORD[k]))
				g_Tools |= (1 << k);
}

stock read_loadout(const line[])
{
	kv(line, "primary", g_LoPrimary, charsmax(g_LoPrimary));
	kv(line, "secondary", g_LoSecondary, charsmax(g_LoSecondary));
	g_LoFlash = clamp(kvi(line, "flash", g_LoFlash), 0, 2);
	g_LoHe = clamp(kvi(line, "he", g_LoHe), 0, 1);
	g_LoSmoke = clamp(kvi(line, "smoke", g_LoSmoke), 0, 1);
	g_LoArmor = clamp(kvi(line, "armor", g_LoArmor), 0, 100);
	g_LoHelmet = kvi(line, "helmet", g_LoHelmet) ? 1 : 0;
	g_LoMoney = clamp(kvi(line, "money", g_LoMoney), 0, 16000);
	g_LoInfAmmo = kvi(line, "infammo", g_LoInfAmmo) ? 1 : 0;
	g_LoInfNades = kvi(line, "infnades", g_LoInfNades) ? 1 : 0;
	g_LoKnife = kvi(line, "knife", g_LoKnife) ? 1 : 0;
}

stock read_rules(const line[])
{
	new v[32];
	g_RuTimer = max(kvi(line, "timer", 0), 0);
	if (kv(line, "score", v, charsmax(v)))
		g_RuScore = word_index(v, SCORE_WORD, sizeof SCORE_WORD, SC_NONE);
	g_RuGoal = max(kvi(line, "goal", 0), 0);
	if (kv(line, "reset", v, charsmax(v)))
		g_RuReset = word_index(v, RESET_WORD, sizeof RESET_WORD, RS_KEY);
	if (kv(line, "order", v, charsmax(v)))
		g_RuOrder = word_index(v, ORDER_WORD, sizeof ORDER_WORD, OR_ALL);
	g_RuPick = clamp(kvi(line, "pick", 0), 0, MAX_SPOTS);
	g_RuRespawn = floatclamp(kvf(line, "respawn", 0.6), 0.0, 30.0);
	g_RuRounds = max(kvi(line, "rounds", 0), 0);
	g_RuHsOnly = kvi(line, "hs_only", 0) ? 1 : 0;
	g_RuBotArmor = clamp(kvi(line, "bot_armor", 0), 0, 100);
	g_RuBotHelmet = kvi(line, "bot_helmet", 0) ? 1 : 0;
	kv(line, "bot_weapon", g_RuBotWeapon, charsmax(g_RuBotWeapon));
	g_RuBotSkill = floatclamp(kvf(line, "bot_skill", 0.5), 0.0, 1.0);
	g_RuReact = clamp(kvi(line, "react_ms", 0), 0, 3000);
	g_RuSwap = max(kvi(line, "swap", 0), 0);
	g_RuPistolEvery = max(kvi(line, "pistol_every", 0), 0);
	g_RuBots = kvi(line, "bots", -1);
	if (kv(line, "humans", v, charsmax(v)))
		g_RuHumansTeam = team_of(v) ? team_of(v) : 1;
	g_RuPhaseAim = max(kvi(line, "phase_aim", 0), 0);
	g_RuPhaseDm = max(kvi(line, "phase_dm", 0), 0);
	g_RuSkipAfter = clamp(kvi(line, "skip_after", 3), 0, 99);
	g_RuCt = clamp(kvi(line, "ct", 3), 1, 5);
	g_RuT = clamp(kvi(line, "t", 2), 1, 5);
	g_DmgBots = clamp(kvi(line, "dmg_bots", 100), 10, 1000);
	g_DmgYou = clamp(kvi(line, "dmg_you", 100), 0, 1000);
	g_RefillHp = g_RefillAmmo = kvi(line, "refill", 0) ? 1 : 0;
	g_ChallengeN = clamp(kvi(line, "challenge", 0), 0, 1000);
	g_AimMove = kv(line, "move", v, charsmax(v)) ? word_index(v, MOVE_WORD, sizeof MOVE_WORD, 0) : -1;
	g_AimSpeed = clamp(kvi(line, "speed", 180), 50, 250);
	g_AimFight = kvi(line, "fight", -1);
	g_NoReload = kvi(line, "noreload", 0) ? 1 : 0;
	g_RuDryRun = kvi(line, "dryrun", 0) ? 1 : 0;
	kv(line, "row", g_SpRowWant, charsmax(g_SpRowWant));
}

stock read_spot(const line[], const w[][])
{
	new n = g_NSpots++;
	g_SpO[n][0] = str_to_float(w[1]); g_SpO[n][1] = str_to_float(w[2]); g_SpO[n][2] = str_to_float(w[3]);
	g_SpYaw[n] = str_to_float(w[4]);
	g_SpPitch[n] = str_to_float(w[5]);
	new v[24];
	g_SpDuck[n] = kv(line, "stance", v, charsmax(v)) && equali(v, "duck");
	g_SpMove[n] = kv(line, "move", v, charsmax(v)) ? word_index(v, MOVE_WORD, sizeof MOVE_WORD, 0) : 0;
	g_SpFight[n] = kvi(line, "fight", 0) ? 1 : 0;
	g_SpReact[n] = clamp(kvi(line, "react_ms", 0), 0, 3000);
	g_SpTeam[n] = kv(line, "team", v, charsmax(v)) ? team_of(v) : 2;
	if (!g_SpTeam[n])
		g_SpTeam[n] = 2;
	if (!kv(line, "weapon", g_SpWeapon[n], charsmax(g_SpWeapon[])))
		g_SpWeapon[n][0] = 0;
	g_SpOrder[n] = kvi(line, "order", n + 1);
	g_SpSite[n] = kv(line, "site", v, charsmax(v)) ? site_of(v) : 0;
	g_SpWidth[n] = clamp(kvi(line, "width", 96), 16, 512);
	g_SpArmor[n] = clamp(kvi(line, "armor", -1), -1, 100);
	g_SpHelmet[n] = kvi(line, "helmet", -1);
	tail_value(line, "name", g_SpName[n], charsmax(g_SpName[]));
	g_SpSide[n] = kv(line, "side", v, charsmax(v)) ? side_of(v) : 0;
	g_SpRing[n] = clamp(kvi(line, "ring", 0), 0, 5);
}

stock side_of(const w[])
{
	new const SIDES[][] = { "", "n", "e", "s", "w", "lane", "long", "wall", "peek" };
	for (new k = 1; k < sizeof SIDES; k++)
		if (equali(w, SIDES[k]))
			return k;
	return 0;
}

/* Spots and spawns placed in the map (the editor's Practice kit) or in a map pack, for drills
   that didn't bring their own: ls_marker kind=prac_bot (yaw pitch stance move fight team order name
   row), kind=prac_spawn (yaw team site), kind=prac_plant (site) */
stock read_map_markers()
{
	if (!comp_ok())
		return;
	new e, v[64], Float:o[3];
	if (!g_NSpots)
	{
		new rowWant[16];
		/* an aim drill may ask for one row of the map's bots (row=near|mid|far|lane...) */
		copy(rowWant, charsmax(rowWant), g_SpRowWant);
		while ((e = ls_marker_find("prac_bot", e)) && g_NSpots < MAX_SPOTS)
		{
			if (rowWant[0] && ls_marker_get(e, "row", v, charsmax(v)) && !equali(v, rowWant))
				continue;
			new n = g_NSpots++;
			pev(e, pev_origin, o);
			g_SpO[n] = o;
			g_SpYaw[n] = ls_marker_get(e, "yaw", v, charsmax(v)) ? str_to_float(v) : 0.0;
			g_SpPitch[n] = ls_marker_get(e, "pitch", v, charsmax(v)) ? str_to_float(v) : 0.0;
			g_SpDuck[n] = ls_marker_get(e, "stance", v, charsmax(v)) && equali(v, "duck");
			g_SpMove[n] = ls_marker_get(e, "move", v, charsmax(v)) ? word_index(v, MOVE_WORD, sizeof MOVE_WORD, 0) : 0;
			g_SpFight[n] = ls_marker_get(e, "fight", v, charsmax(v)) ? str_to_num(v) : 0;
			g_SpReact[n] = 0;
			g_SpTeam[n] = ls_marker_get(e, "team", v, charsmax(v)) && team_of(v) ? team_of(v) : 2;
			g_SpWeapon[n][0] = 0;
			g_SpOrder[n] = ls_marker_get(e, "order", v, charsmax(v)) ? str_to_num(v) : n + 1;
			g_SpSite[n] = ls_marker_get(e, "site", v, charsmax(v)) ? site_of(v) : 0;
			g_SpWidth[n] = ls_marker_get(e, "width", v, charsmax(v)) ? clamp(str_to_num(v), 16, 512) : 96;
			g_SpArmor[n] = -1;
			g_SpHelmet[n] = -1;
			if (!ls_marker_get(e, "name", g_SpName[n], charsmax(g_SpName[])))
				g_SpName[n][0] = 0;
			g_SpSide[n] = ls_marker_get(e, "side", v, charsmax(v)) ? side_of(v) : 0;
			g_SpRing[n] = ls_marker_get(e, "ring", v, charsmax(v)) ? clamp(str_to_num(v), 0, 5) : 0;
		}
	}
	if (!g_NSpawns)
	{
		e = 0;
		while ((e = ls_marker_find("prac_spawn", e)) && g_NSpawns < MAX_SPAWNS)
		{
			new n = g_NSpawns++;
			pev(e, pev_origin, o);
			g_SwO[n] = o;
			g_SwYaw[n] = ls_marker_get(e, "yaw", v, charsmax(v)) ? str_to_float(v) : 0.0;
			g_SwTeam[n] = ls_marker_get(e, "team", v, charsmax(v)) ? team_of(v) : 0;
			g_SwSite[n] = ls_marker_get(e, "site", v, charsmax(v)) ? site_of(v) : 0;
			g_SwLevel[n] = ls_marker_get(e, "level", v, charsmax(v)) ? str_to_num(v) : 0;
		}
	}
	if (!g_NPlants)
	{
		e = 0;
		while ((e = ls_marker_find("prac_plant", e)) && g_NPlants < MAX_PLANTS)
		{
			new n = g_NPlants++;
			pev(e, pev_origin, o);
			g_PlO[n] = o;
			g_PlSite[n] = ls_marker_get(e, "site", v, charsmax(v)) ? site_of(v) : 0;
		}
	}
}

/* ============================================================================================
   Applying the drill: cvars, bots, teams
   ============================================================================================ */


stock bool:comp_ok()
	return is_plugin_loaded("gm_components.amxx", true) != -1;

stock bool:brain_has()
{
	return get_cvar_pointer("bot_ls_practice") != 0;
}

apply_drill()
{
	if (!get_pcvar_num(g_pOn))
		return;
	if (brain_has())
		set_cvar_num("bot_ls_practice", 1);
	else
		log_amx("[practice] this bot brain has no practice commands (bot_ls_practice): rethrow, paths and placed bots are off");
	run_breaks();
	doors_now();
	drill_cvars(true);
	g_RoundNo = 0;
	route_build();
	if (g_KindNow == DK_AIM && g_RuPhaseAim && g_RuPhaseDm)
		set_task(float(g_RuPhaseAim), "task_phase_dm", TASK_PHASE);
	if (g_KindNow == DK_RETAKE || g_KindNow == DK_EXECUTE)
		server_cmd("sv_restart 1");
	if (get_pcvar_num(g_pDebug))
		log_amx("[practice] drill %s kind %s spots %d spawns %d lineups %d bots %d", g_DrillId, KIND_WORD[g_KindNow], g_NSpots, g_NSpawns, g_NLineups, bot_count());
	for (new id = 1; id <= 32; id++)
		if (is_user_connected(id) && !is_user_bot(id))
		{
			player_defaults(id);
			g_MenuSaid[id] = false;
			g_HintDue[id] = true;
		}
	g_Applied = 1;
	reset_all();
}

/* the drill's cvars on top again, for gamemodes after it puts the mode's cfg and the saved settings back
   (task_reapply_saved, 4 s into the map: the saved bot count and practice.cfg's endless rounds and 9-minute
   round time land over a retake or execute drill; callfunc "prac_cfg_again" in gm_practice.amxx) */
public prac_cfg_again()
{
	if (!g_Applied || !get_pcvar_num(g_pOn))
		return;
	drill_cvars(false);
	if (get_pcvar_num(g_pDebug))
		log_amx("[practice] drill cvars back on top: bot_quota %d mp_round_infinite %d", get_cvar_num("bot_quota"), get_cvar_num("mp_round_infinite"));
}

/* the drill's cvars (the game's: bots, rounds, money; the brain's practice and plan switches) */
stock drill_cvars(bool:first)
{
	if (brain_has())
		set_cvar_num("bot_ls_practice", 1);
	/* the brain draws grenade paths in practice; gamemodes' own trail would double them */
	if (get_cvar_pointer("gm_nadetrail"))
		set_cvar_num("gm_nadetrail", 0);
	if (get_cvar_pointer("gm_infammo"))
		set_cvar_num("gm_infammo", g_LoInfAmmo);
	if (get_cvar_pointer("gm_hsonly"))
		set_cvar_num("gm_hsonly", g_RuHsOnly);
	set_cvar_num("mp_autoteambalance", 0);
	set_cvar_num("mp_limitteams", 0);
	set_cvar_num("mp_startmoney", g_LoMoney);
	set_cvar_float("mp_buytime", 9999.0);
	set_cvar_num("bot_quota_mode", 0);
	if (get_cvar_pointer("bot_quota_mode"))
		set_cvar_string("bot_quota_mode", "normal");

	new rounds = g_KindNow == DK_RETAKE || g_KindNow == DK_EXECUTE;
	new bots = bot_count();
	if (get_cvar_pointer("mp_round_infinite"))
		set_cvar_num("mp_round_infinite", rounds ? 0 : 1);
	if (get_cvar_pointer("bot_deathmatch"))
		set_cvar_num("bot_deathmatch", g_KindNow == DK_DM ? 1 : 0);
	if (rounds)
	{
		set_cvar_num("mp_freezetime", g_KindNow == DK_RETAKE ? 2 : 4);
		set_cvar_float("mp_roundtime", g_KindNow == DK_RETAKE ? 1.0 : 1.75);
		/* (also the beat from your death to the next attempt: human_died ends the round) */
		if (get_cvar_pointer("mp_round_restart_delay"))
			set_cvar_float("mp_round_restart_delay", ROUND_RESTART_SECS);
		set_cvar_num("mp_c4timer", 35);
	}
	else
	{
		set_cvar_num("mp_freezetime", 0);
		set_cvar_float("mp_roundtime", 9.0);
	}
	/* bots: who, how many, which side */
	set_cvar_string("bot_join_team", g_KindNow == DK_RETAKE || g_KindNow == DK_EXECUTE || g_KindNow == DK_DM ? "any" : (g_RuHumansTeam == 2 ? "T" : "CT"));
	set_cvar_string("humans_join_team", g_KindNow == DK_RETAKE ? "CT" : g_KindNow == DK_EXECUTE ? (g_PlanSide == 2 ? "CT" : "T") : (g_RuHumansTeam == 2 ? "CT" : "T"));
	set_cvar_num("bot_quota", bots);
	if (g_KindNow == DK_GRENADES || g_KindNow == DK_PREFIRE || g_KindNow == DK_AIM)
		set_cvar_num("bot_zombie", 0);
	if (g_RuBotSkill >= 0.0)
		set_cvar_num("bot_difficulty", clamp(floatround(g_RuBotSkill * 3.0), 0, 3));
	/* executes: the plan file the app wrote (maps/<map>.practice.lsp: your plans with the drilled one,
	   the sparring side's book), as a Career night points the brain at its own */
	if (g_KindNow == DK_EXECUTE && get_cvar_pointer("bot_ls_plans_file"))
	{
		new cur[32];
		get_cvar_string("bot_ls_plans_file", cur, charsmax(cur));
		set_cvar_num("bot_ls_plans", 1);
		if (first || !equal(cur, "practice"))
		{
			set_cvar_string("bot_ls_plans_file", "practice");
			ls_brain_now("ls_plan reload");
		}
	}
	/* executes: the hint says the plan line with the way to your spot, gm_trail's own line would say it twice */
	if (get_cvar_pointer("gm_trail_say"))
		set_cvar_num("gm_trail_say", g_KindNow == DK_EXECUTE ? 0 : 1);
}

stock spots_of_team(team)
{
	new n;
	for (new s = 0; s < g_NSpots; s++)
		if (g_SpTeam[s] == team)
			n++;
	return n;
}

stock bot_count()
{
	if (g_RuBots >= 0 && g_KindNow != DK_PREFIRE && g_KindNow != DK_AIM)
		return min(g_RuBots, 31);
	switch (g_KindNow)
	{
		case DK_GRENADES: return (g_Tools & T_FLASH ? spots_of_team(2) : 0) + (g_Tools & T_SHOW ? 1 : 0);
		case DK_AIM: return g_NSpots ? min(g_NSpots, 20) : min(enemy_spawns(), 10);
		case DK_DM: return 9;
		case DK_PREFIRE: return g_RuOrder == OR_ONE ? 1 : g_RuOrder == OR_RANDOM && g_RuPick ? min(g_RuPick, g_NSpots) : min(g_NSpots, 20);
		case DK_RETAKE: return max(g_RuCt - 1, 0) + g_RuT;
		case DK_EXECUTE: return 9;
		case DK_CUSTOM: return min(g_NSpots, 20);
	}
	return 0;
}

/* aim on a map nobody placed spots on: the other side's spawn points (on aim_/fy_ maps that's the
   classic setup: you look at their spawn); the app fills nav-picked spots when the map has a nav */
stock enemy_spawns()
{
	new n, e = 0;
	new const cls[] = "info_player_start";
	while ((e = engfunc(EngFunc_FindEntityByString, e, "classname", g_RuHumansTeam == 2 ? "info_player_deathmatch" : cls)))
		n++;
	return n;
}

stock fill_spots_from_spawns()
{
	if (g_NSpots)
		return;
	new e = 0, Float:o[3], Float:a[3];
	new const ct[] = "info_player_start", t[] = "info_player_deathmatch";
	while ((e = engfunc(EngFunc_FindEntityByString, e, "classname", g_RuHumansTeam == 2 ? t : ct)) && g_NSpots < 10)
	{
		new n = g_NSpots++;
		pev(e, pev_origin, o);
		pev(e, pev_angles, a);
		g_SpO[n] = o;
		g_SpYaw[n] = a[1];
		g_SpPitch[n] = 0.0;
		g_SpDuck[n] = 0;
		g_SpMove[n] = 0;
		g_SpFight[n] = 0;
		g_SpReact[n] = 0;
		g_SpTeam[n] = g_RuHumansTeam == 2 ? 1 : 2;
		g_SpWeapon[n][0] = 0;
		g_SpOrder[n] = n + 1;
		g_SpSite[n] = 0;
		g_SpWidth[n] = 96;
		g_SpArmor[n] = -1;
		g_SpHelmet[n] = -1;
		g_SpName[n][0] = 0;
		g_SpSide[n] = 0;
		g_SpRing[n] = 0;
	}
}

stock player_defaults(id)
{
	g_Preview[id] = (g_Tools & T_PREVIEW) != 0;
	g_Trail[id] = (g_Tools & T_TRAIL) != 0;
	g_FlashChk[id] = (g_Tools & T_FLASH) != 0;
	g_Noclip[id] = false;
	g_God[id] = false;
	if (g_Lineup[id] < 0 && g_NLineups)
		g_Lineup[id] = 0;
	tool_sync(id);
}

/* the brain's per-player switches follow ours */
stock tool_sync(id)
{
	if (!brain_has() || !is_user_connected(id) || is_user_bot(id))
		return;
	new grenades = g_KindNow == DK_GRENADES || g_KindNow == DK_CUSTOM || g_KindNow == DK_EXECUTE || g_KindNow == DK_RETAKE;
	ls_brain_now("ls_prac preview %d %d", id, g_Preview[id] && grenades ? 1 : 0);
	ls_brain_now("ls_prac trail %d %d", id, g_Trail[id] && grenades ? 20 : 0);
	if (g_KindNow == DK_GRENADES && g_Lineup[id] >= 0 && g_Lineup[id] < g_NLineups)
		ls_brain_now("ls_prac mark %d %d", id, g_LuId[g_Lineup[id]]);
	else
		ls_brain_now("ls_prac mark %d 0", id);
}

public client_putinserver(id)
{
	clear_stats(id);
	g_Lineup[id] = g_NLineups ? 0 : -1;
	if (!is_user_bot(id))
	{
		player_defaults(id);
		if (!g_Person)
			g_Person = id;
		g_MenuSaid[id] = false;
		g_HintDue[id] = true;
	}
	g_BotSpot[id] = -1;
}

public client_disconnected(id)
{
	remove_task(TASK_HINT + id);
	if (g_SesStart[id])
		save_session(id, true);
	clear_stats(id);
	if (g_BotSpot[id] >= 0 && g_BotSpot[id] < MAX_SPOTS && g_SpotBot[g_BotSpot[id]] == id)
		g_SpotBot[g_BotSpot[id]] = 0;
	g_BotSpot[id] = -1;
	if (g_Person == id)
		g_Person = first_human();
}

stock first_human()
{
	for (new i = 1; i <= 32; i++)
		if (is_user_connected(i) && !is_user_bot(i) && !is_user_hltv(i))
			return i;
	return 0;
}

stock clear_stats(id)
{
	g_SesStart[id] = 0; g_SesActWin[id] = 0; g_SesLastWin[id] = -1;
	g_StThrows[id] = g_StRethrows[id] = g_StLanded[id] = g_StKills[id] = g_StHs[id] = g_StShots[id] = g_StHits[id] = 0;
	g_StSteps[id] = g_StRounds[id] = g_StWon[id] = g_StLost[id] = g_StDeaths[id] = g_StWallbangs[id] = 0;
	g_StTaps[id] = g_StBursts[id] = g_StMovingShots[id] = g_StDuckShots[id] = g_StScore[id] = 0;
	arrayset(g_LuTries[id], 0, MAX_LINEUPS);
	arrayset(g_LuLanded[id], 0, MAX_LINEUPS);
	arrayset(g_LuBest[id], -1, MAX_LINEUPS);
	arrayset(g_SpDeaths[id], 0, MAX_SPOTS);
	arrayset(g_SpBest[id], -1, MAX_SPOTS);
	g_BurstShots[id] = 0; g_BurstHits[id] = 0;
	if (id >= 1 && id <= 32 && g_Ttd[id])
	{
		ArrayClear(g_Ttd[id]); ArrayClear(g_React[id]); ArrayClear(g_LostLeft[id]); ArrayClear(g_Flashes[id]); ArrayClear(g_Runs[id]);
	}
}

/* something the person did that counts as practice (for active time) */
stock act(id)
{
	if (id < 1 || id > 32 || is_user_bot(id))
		return;
	new now = get_systime();
	if (!g_SesStart[id])
		g_SesStart[id] = now;
	new win = (now - g_SesStart[id]) / 30;
	if (win != g_SesLastWin[id])
	{
		g_SesLastWin[id] = win;
		g_SesActWin[id]++;
	}
	g_LastAct[id] = get_gametime();
}

/* ============================================================================================
   Spawns, loadouts, bots on spots
   ============================================================================================ */

public ham_spawn_post(id)
{
	if (!is_user_alive(id) || !get_pcvar_num(g_pOn))
		return;
	remove_task(TASK_RESP + id);
	set_task(0.1, "task_after_spawn", TASK_RESP + 64 + id);
}

public task_after_spawn(tid)
{
	new id = tid - TASK_RESP - 64;
	if (!is_user_alive(id))
		return;
	if (is_user_bot(id))
		bot_spawned(id);
	else
		human_spawned(id);
}

stock human_spawned(id)
{
	give_loadout(id);
	if (g_Noclip[id])
		set_user_noclip(id, 1);
	if (g_God[id] || g_KindNow == DK_GRENADES)
		set_user_godmode(id, g_God[id] || g_KindNow == DK_GRENADES ? 1 : 0);
	new s = -1;
	switch (g_KindNow)
	{
		case DK_RETAKE: s = pick_spawn(get_user_team(id), g_SiteNow);
		case DK_PREFIRE, DK_AIM, DK_CUSTOM: s = pick_spawn(get_user_team(id), 0);
		case DK_DM: s = -1;
	}
	if (s >= 0)
		teleport(id, g_SwO[s], g_SwYaw[s], 0.0);
	if (g_KindNow == DK_PREFIRE)
	{
		g_RouteGo = false;
		g_RouteStart = 0.0;
	}
	tool_sync(id);
	/* grenades: back on your lineup's spot (a fall, a bot's flash on god off) */
	if (g_BackToLineup[id] && g_KindNow == DK_GRENADES && g_Lineup[id] >= 0 && g_Lineup[id] < g_NLineups && brain_has())
		ls_brain_now("ls_prac goto %d %d", id, g_LuId[g_Lineup[id]]);
	g_BackToLineup[id] = false;
	/* the drill's start line at their first spawn in it (retakes and executes: each round's) */
	if (g_HintDue[id])
	{
		g_HintDue[id] = false;
		hint_soon(id, g_KindNow == DK_EXECUTE ? 1.5 : 1.0);
	}
}

stock pick_spawn(team, site)
{
	new list[MAX_SPAWNS], n;
	for (new s = 0; s < g_NSpawns; s++)
		if (!g_SwLevel[s] && (!g_SwTeam[s] || g_SwTeam[s] == team) && (!site || !g_SwSite[s] || g_SwSite[s] == site))
			list[n++] = s;
	if (!n)
		return -1;
	/* prefire: the first one is the route's start */
	if (g_KindNow == DK_PREFIRE)
		return list[0];
	/* the others: a spawn nobody started on this round (two on one spot start stuck together),
	   any of them once every one is taken */
	new free[MAX_SPAWNS], f;
	for (new i = 0; i < n; i++)
		if (!(g_SwUp[list[i]] > g_RoundAt && g_RoundAt > 0.0))
			free[f++] = list[i];
	new s = f ? free[random(f)] : list[random(n)];
	g_SwUp[s] = get_gametime();
	return s;
}

stock teleport(id, const Float:o[3], Float:yaw, Float:pitch)
{
	new Float:a[3];
	a[0] = pitch; a[1] = yaw; a[2] = 0.0;
	engfunc(EngFunc_SetOrigin, id, o);
	set_pev(id, pev_velocity, Float:{ 0.0, 0.0, 0.0 });
	set_pev(id, pev_angles, a);
	set_pev(id, pev_v_angle, a);
	set_pev(id, pev_fixangle, 1);
}

stock weapon_name(const w[], out[], len)
{
	if (!w[0])
	{
		out[0] = 0;
		return;
	}
	if (containi(w, "weapon_") == 0)
		copy(out, len, w);
	else
		formatex(out, len, "weapon_%s", w);
	strtolower(out);
}

stock give_gun(id, const w[])
{
	new wn[32];
	weapon_name(w, wn, charsmax(wn));
	if (!wn[0])
		return;
	new csw = get_weaponid(wn);
	if (!csw)
		return;
	give_item(id, wn);
	new const AMMO[] = { 0, 52, 0, 90, 1, 32, 1, 100, 90, 1, 120, 100, 100, 90, 90, 90, 100, 120, 30, 120, 200, 32, 90, 120, 90, 2, 35, 90, 90, 0, 100 };
	if (csw < sizeof AMMO && AMMO[csw] > 2)
		cs_set_user_bpammo(id, csw, AMMO[csw]);
}

stock give_loadout(id)
{
	if (g_KindNow == DK_RETAKE)
	{
		retake_loadout(id);
		return;
	}
	if (g_KindNow == DK_EXECUTE)
	{
		cs_set_user_money(id, g_LoMoney);
		return;
	}
	strip_user_weapons(id);
	if (g_LoKnife)
		give_item(id, "weapon_knife");
	give_gun(id, g_LoSecondary[0] ? g_LoSecondary : (get_user_team(id) == 2 ? "usp" : "glock18"));
	if (g_LoPrimary[0])
		give_gun(id, g_LoPrimary);
	for (new k = 0; k < g_LoFlash; k++)
		give_item(id, "weapon_flashbang");
	if (g_LoHe)
		give_item(id, "weapon_hegrenade");
	if (g_LoSmoke)
		give_item(id, "weapon_smokegrenade");
	if (g_LoArmor)
		cs_set_user_armor(id, g_LoArmor, g_LoHelmet ? CS_ARMOR_VESTHELM : CS_ARMOR_KEVLAR);
	cs_set_user_money(id, g_LoMoney);
	if (g_LoPrimary[0])
	{
		new wn[32];
		weapon_name(g_LoPrimary, wn, charsmax(wn));
		engclient_cmd(id, wn);
	}
}

/* retakes: a rifle each round (now and then a pistol round), a flash and a smoke or an HE */
stock retake_loadout(id)
{
	new const CT_R[][] = { "m4a1", "m4a1", "m4a1", "famas", "aug", "awp", "mp5navy" };
	new const T_R[][] = { "ak47", "ak47", "ak47", "galil", "sg552", "awp", "mp5navy" };
	new team = get_user_team(id);
	new bool:pistol = g_RuPistolEvery && (g_RoundNo % g_RuPistolEvery) == 1;
	strip_user_weapons(id);
	give_item(id, "weapon_knife");
	if (pistol)
		give_gun(id, team == 2 ? (random(3) ? "usp" : "deagle") : (random(3) ? "glock18" : "deagle"));
	else
	{
		give_gun(id, team == 2 ? "usp" : "glock18");
		give_gun(id, team == 2 ? CT_R[random(sizeof CT_R)] : T_R[random(sizeof T_R)]);
	}
	give_item(id, "weapon_flashbang");
	give_item(id, random(2) ? "weapon_smokegrenade" : "weapon_hegrenade");
	cs_set_user_armor(id, 100, pistol ? CS_ARMOR_KEVLAR : CS_ARMOR_VESTHELM);
	if (team == 2 && !pistol)
		cs_set_user_defuse(id, 1);
	cs_set_user_money(id, 0);
}

/* which spot a bot takes: kept while it lives; prefire/aim hand them out by the route */
stock bot_spawned(id)
{
	new s = g_BotSpot[id];
	if (g_KindNow == DK_DM)
	{
		bot_kit(id, -1);
		return;
	}
	if (g_KindNow == DK_RETAKE)
	{
		retake_loadout(id);
		if (get_user_team(id) == 1)
		{
			new sp = pick_t_post(g_SiteNow);
			if (sp >= 0)
				teleport(id, g_SpO[sp], g_SpYaw[sp], 0.0);
		}
		else
		{
			new w = pick_spawn(2, g_SiteNow);
			if (w >= 0)
				teleport(id, g_SwO[w], g_SwYaw[w], 0.0);
		}
		return;
	}
	if (g_KindNow == DK_EXECUTE)
	{
		cs_set_user_money(id, g_LoMoney);
		if (get_user_team(id) != g_PlanSide)
		{
			/* the other side starts on its setup: held there, fights back, let go at the plant */
			new sp = setup_spot_for(id);
			if (sp >= 0)
				place_bot(id, sp, true);
		}
		return;
	}
	if (s < 0 || s >= g_NSpots || g_SpotBot[s] != id)
		s = free_spot_for(id);
	if (s < 0)
	{
		/* nothing for it to do: out of the way */
		if (g_KindNow != DK_GRENADES)
			user_silentkill(id);
		return;
	}
	place_bot(id, s, false);
}

stock free_spot_for(id)
{
	if (g_KindNow == DK_PREFIRE)
	{
		/* the route's next spots that have nobody yet */
		for (new k = g_Step; k < g_RouteN; k++)
		{
			new s = g_Route[k];
			if (!g_SpotBot[s] && !g_SpSkipped[s])
			{
				if (g_RuOrder == OR_ONE && k != g_Step)
					break;
				claim(id, s);
				return s;
			}
		}
		return -1;
	}
	new team = get_user_team(id), list[MAX_SPOTS], n;
	for (new s = 0; s < g_NSpots; s++)
		if (!g_SpotBot[s] && spot_active(s) && (g_SpTeam[s] == team || g_KindNow == DK_AIM || g_KindNow == DK_CUSTOM))
			list[n++] = s;
	if (!n)
		return -1;
	/* aim: a random free spot each life (bots come back somewhere else, as on aim maps) */
	new s = g_KindNow == DK_AIM ? list[random(n)] : list[0];
	claim(id, s);
	return s;
}

stock claim(id, s)
{
	if (g_BotSpot[id] >= 0 && g_BotSpot[id] < MAX_SPOTS && g_SpotBot[g_BotSpot[id]] == id)
		g_SpotBot[g_BotSpot[id]] = 0;
	g_BotSpot[id] = s;
	g_SpotBot[s] = id;
}

stock place_bot(id, s, bool:fightBack)
{
	if (g_KindNow != DK_EXECUTE)
		claim(id, s);
	bot_kit(id, s);
	new fight = fightBack ? 1 : (g_AimFight >= 0 ? g_AimFight : g_SpFight[s]);
	new react = g_SpReact[s] ? g_SpReact[s] : g_RuReact;
	new move = g_AimMove >= 0 && (g_KindNow == DK_AIM || g_KindNow == DK_CUSTOM) ? g_AimMove : g_SpMove[s];
	new duck = g_SpDuck[s];
	if (brain_has())
		ls_brain_now("ls_prac place %d %.1f %.1f %.1f %.1f %.1f %s %s %d %d %d speed=%d pattern=%d jump=%d crouch=%d look=%s", id, g_SpO[s][0], g_SpO[s][1], g_SpO[s][2],
			g_SpYaw[s], g_SpPitch[s], duck ? "duck" : "stand", MOVE_WORD[move], fight, react, g_SpWidth[s],
			g_AimSpeed, g_AimPattern, g_AimJump, g_AimCrouch, LOOK_WORD[g_AimLook]);
	else
		teleport(id, g_SpO[s], g_SpYaw[s], g_SpPitch[s]);
	g_SpotSeen[s] = 0.0;
	g_SpotUp[s] = get_gametime();
}

stock bot_kit(id, s)
{
	new w[24];
	if (s >= 0 && g_SpWeapon[s][0])
		copy(w, charsmax(w), g_SpWeapon[s]);
	else if (g_RuBotWeapon[0])
		copy(w, charsmax(w), g_RuBotWeapon);
	if (w[0])
	{
		strip_user_weapons(id);
		give_item(id, "weapon_knife");
		give_gun(id, w);
		new wn[32];
		weapon_name(w, wn, charsmax(wn));
		engclient_cmd(id, wn);
	}
	new armor = s >= 0 && g_SpArmor[s] >= 0 ? g_SpArmor[s] : g_RuBotArmor;
	new helmet = s >= 0 && g_SpHelmet[s] >= 0 ? g_SpHelmet[s] : g_RuBotHelmet;
	if (g_AimArmor >= 0)
	{
		armor = g_AimArmor ? 100 : 0;
		helmet = g_AimArmor == 2;
	}
	if (g_KindNow == DK_AIM || g_KindNow == DK_PREFIRE || g_KindNow == DK_CUSTOM || g_KindNow == DK_GRENADES)
		cs_set_user_armor(id, armor, armor ? (helmet ? CS_ARMOR_VESTHELM : CS_ARMOR_KEVLAR) : CS_ARMOR_NONE);
}

stock pick_t_post(site)
{
	new list[MAX_SPOTS], n;
	for (new s = 0; s < g_NSpots; s++)
		if (g_SpTeam[s] == 1 && (!site || !g_SpSite[s] || g_SpSite[s] == site) && !spot_taken_now(s))
			list[n++] = s;
	if (!n)
		return -1;
	new s = list[random(n)];
	g_SpotUp[s] = get_gametime();
	return s;
}

stock bool:spot_taken_now(s)
	return g_SpotUp[s] > g_RoundAt && g_RoundAt > 0.0;

stock setup_spot_for(id)
{
	new team = get_user_team(id);
	for (new s = 0; s < g_NSpots; s++)
		if (g_SpTeam[s] == team && !spot_taken_now(s))
		{
			g_SpotUp[s] = get_gametime();
			return s;
		}
	#pragma unused id
	return -1;
}

/* ============================================================================================
   Rounds (retakes and executes), resets, respawns
   ============================================================================================ */

public ev_new_round()
{
	g_RoundAt = get_gametime();
	g_RoundOver = 0;
	/* (the map's breakables are put back and its doors closed as the round restarts: break them
	   again and set the doors just after) */
	doors_all(DS_SHUT);
	if (g_NBreaks || g_NDn)
	{
		remove_task(TASK_BREAK);
		set_task(0.2, "task_breaks", TASK_BREAK);
	}
	if (g_KindNow == DK_RETAKE)
	{
		g_RoundNo++;
		g_SiteNow = g_Site ? g_Site : pick_site();
		retake_teams();
	}
	else if (g_KindNow == DK_EXECUTE)
	{
		g_RoundNo++;
		execute_teams();
		if (g_Plan[0] && get_cvar_pointer("bot_ls_plans"))
		{
			set_cvar_num("bot_ls_plans", 1);
			ls_brain_now("ls_plan force %s %s 1", g_PlanSide == 2 ? "ct" : "t", g_Plan);
		}
	}
	/* each round is the drill from its start: where to go again (executes: once gm_trail has
	   asked the brain for your part of the plan, about a second in) */
	if (g_KindNow == DK_RETAKE || g_KindNow == DK_EXECUTE)
		hint_all(g_KindNow == DK_EXECUTE ? 1.5 : 0.5);
}

stock pick_site()
{
	new have[3];
	for (new p = 0; p < g_NPlants; p++)
		if (g_PlSite[p] >= 1 && g_PlSite[p] <= 2)
			have[g_PlSite[p]] = 1;
	if (have[1] && have[2])
		return random_num(1, 2);
	return have[2] ? 2 : 1;
}

/* retakes: the people on CT (or T after a swap), bots filling both sides to the drill's size */
stock retake_teams()
{
	new humanSide = 2;
	if (g_RuSwap && ((g_RoundNo - 1) / g_RuSwap) % 2 == 1)
		humanSide = 1;
	new wantCT = g_RuCt, wantT = g_RuT;
	if (humanSide == 1)
	{
		wantCT = g_RuT;
		wantT = g_RuCt;
	}
	new humans;
	for (new id = 1; id <= 32; id++)
		if (is_user_connected(id) && !is_user_bot(id) && !is_user_hltv(id) && get_user_team(id) >= 1 && get_user_team(id) <= 2)
		{
			humans++;
			if (get_user_team(id) != humanSide)
				cs_set_user_team(id, humanSide == 2 ? CS_TEAM_CT : CS_TEAM_T);
		}
	new needSame = max((humanSide == 2 ? wantCT : wantT) - humans, 0);
	new needOther = humanSide == 2 ? wantT : wantCT;
	for (new id = 1; id <= 32; id++)
	{
		if (!is_user_connected(id) || !is_user_bot(id))
			continue;
		if (needSame > 0)
		{
			needSame--;
			if (get_user_team(id) != humanSide)
				cs_set_user_team(id, humanSide == 2 ? CS_TEAM_CT : CS_TEAM_T);
		}
		else if (needOther > 0)
		{
			needOther--;
			if (get_user_team(id) == humanSide)
				cs_set_user_team(id, humanSide == 2 ? CS_TEAM_T : CS_TEAM_CT);
		}
	}
}

stock execute_teams()
{
	new side = g_PlanSide, want = 4;
	for (new id = 1; id <= 32; id++)
		if (is_user_connected(id) && !is_user_bot(id) && !is_user_hltv(id) && get_user_team(id) >= 1 && get_user_team(id) <= 2)
		{
			want--;
			if (get_user_team(id) != side)
				cs_set_user_team(id, side == 2 ? CS_TEAM_CT : CS_TEAM_T);
		}
	for (new id = 1; id <= 32; id++)
	{
		if (!is_user_connected(id) || !is_user_bot(id))
			continue;
		if (want > 0)
		{
			want--;
			if (get_user_team(id) != side)
				cs_set_user_team(id, side == 2 ? CS_TEAM_CT : CS_TEAM_T);
		}
		else if (get_user_team(id) == side)
			cs_set_user_team(id, side == 2 ? CS_TEAM_T : CS_TEAM_CT);
	}
}

new Float:g_PlantAt, g_RoundDone, Float:g_EndAskedAt;

public ev_round_start()
{
	g_RoundDone = 0;
	run_breaks();
	if (!task_exists(TASK_BREAK))
		doors_now();
	/* an execute's dry run: the other side stands still, knives out (Career's dry run) */
	if (g_KindNow == DK_EXECUTE && g_RuDryRun)
		for (new b = 1; b <= 32; b++)
			if (is_user_alive(b) && is_user_bot(b) && get_user_team(b) != g_PlanSide)
			{
				strip_user_weapons(b);
				give_item(b, "weapon_knife");
				ls_brain_now("ls_bot %d freeze -1", b);
				ls_brain_now("ls_bot %d ignore all -1", b);
			}
	if (g_KindNow == DK_RETAKE)
	{
		new p = plant_spot(g_SiteNow);
		if (p >= 0 && brain_has())
		{
			ls_brain_now("ls_prac plant %.1f %.1f %.1f", g_PlO[p][0], g_PlO[p][1], g_PlO[p][2]);
			g_PlantAt = get_gametime();
		}
		/* (the round's line is the hint at the new round: say_start) */
		for (new id = 1; id <= 32; id++)
			if (is_user_connected(id) && !is_user_bot(id))
				act(id);
	}
}

stock plant_spot(site)
{
	for (new p = 0; p < g_NPlants; p++)
		if (g_PlSite[p] == site)
			return p;
	return g_NPlants ? 0 : -1;
}

public ev_round_end()
{
	g_RoundOver = 1;
	if (g_KindNow == DK_EXECUTE)
		set_task(0.3, "task_coach_line");
	if (g_KindNow == DK_RETAKE || g_KindNow == DK_EXECUTE)
		if (g_RuRounds && g_RoundNo >= g_RuRounds)
			set_task(1.0, "task_drill_done");
}

public plugin_log()
{
	if (g_KindNow != DK_RETAKE && g_KindNow != DK_EXECUTE)
		return;
	new arg[64];
	read_logargv(1, arg, charsmax(arg));
	new ctWin = equal(arg, "Team ^"CT^" triggered") || false;
	#pragma unused ctWin
	new a2[48];
	read_logargv(3, a2, charsmax(a2));
	new w = 0;
	if (equal(a2, "CTs_Win") || equal(a2, "Bomb_Defused") || equal(a2, "Target_Saved"))
		w = 2;
	else if (equal(a2, "Terrorists_Win") || equal(a2, "Target_Bombed"))
		w = 1;
	if (!w || g_RoundDone)
		return;
	g_RoundDone = 1;
	new Float:left = 35.0 - (get_gametime() - g_PlantAt);
	for (new id = 1; id <= 32; id++)
	{
		if (!is_user_connected(id) || is_user_bot(id))
			continue;
		new mine = get_user_team(id);
		g_StRounds[id]++;
		if (mine == w)
			g_StWon[id]++;
		else
		{
			g_StLost[id]++;
			if (g_KindNow == DK_RETAKE && mine == 2 && left > 3.0)
				ArrayPushCell(g_LostLeft[id], floatround(left));
		}
		g_StSteps[id]++;
		act(id);
	}
}

/* executes: how the plan went this round (the brain's ls_plan_rec: made, timed out, throws, missed) */
public task_coach_line()
{
	new v[64], a[5][12];
	get_cvar_string(g_PlanSide == 2 ? "ls_plan_rec_ct" : "ls_plan_rec_t", v, charsmax(v));
	if (!v[0])
		return;
	parse(v, a[0], 11, a[1], 11, a[2], 11, a[3], 11, a[4], 11);
	new made = str_to_num(a[1]), late = str_to_num(a[2]), thr = str_to_num(a[3]), miss = str_to_num(a[4]);
	for (new id = 1; id <= 32; id++)
		if (is_user_connected(id) && !is_user_bot(id))
			client_print(id, print_chat, "%L", id, "PRAC_EXEC_COACH", made, made + late, thr - miss, thr);
}

public task_drill_done()
{
	for (new id = 1; id <= 32; id++)
		if (is_user_connected(id) && !is_user_bot(id))
		{
			client_print(id, print_chat, "%L", id, "PRAC_DRILL_DONE", g_StWon[id], g_StLost[id]);
			save_session(id, false);
		}
}

/* the whole drill back to its start: people to their spawn, bots to their spots */
stock reset_all()
{
	if (g_KindNow == DK_AIM && !g_NSpots)
		fill_spots_from_spawns();
	route_build();
	g_Step = 0;
	g_RouteGo = false;
	g_RouteStart = 0.0;
	g_RouteDeathsRow = 0;
	g_TimerEnd = g_RuTimer ? get_gametime() + float(g_RuTimer) : 0.0;
	if (brain_has())
		ls_brain_now("ls_prac clear");
	for (new s = 0; s < MAX_SPOTS; s++)
		g_SpotSeen[s] = 0.0;
	for (new id = 1; id <= 32; id++)
	{
		if (!is_user_connected(id) || is_user_hltv(id))
			continue;
		if (is_user_bot(id))
		{
			if (g_KindNow == DK_RETAKE || g_KindNow == DK_EXECUTE || g_KindNow == DK_DM)
				continue;
			g_BotSpot[id] = -1;
		}
	}
	arrayset(g_SpotBot, 0, MAX_SPOTS);
	if (g_KindNow == DK_RETAKE || g_KindNow == DK_EXECUTE)
		return;
	/* the drill from its start: where to go again (DM and aim go on, said only when they start) */
	if (g_KindNow != DK_DM && g_KindNow != DK_AIM)
		hint_all(1.0);
	for (new id = 1; id <= 32; id++)
	{
		if (!is_user_connected(id) || is_user_hltv(id) || get_user_team(id) < 1 || get_user_team(id) > 2)
			continue;
		if (is_user_alive(id))
			task_after_spawn(TASK_RESP + 64 + id);
		else
			respawn_soon(id, 0.2);
	}
}

stock respawn_soon(id, Float:secs)
{
	remove_task(TASK_RESP + id);
	set_task(secs, "task_respawn", TASK_RESP + id);
}

public task_respawn(tid)
{
	new id = tid - TASK_RESP;
	if (!is_user_connected(id) || is_user_alive(id) || get_user_team(id) < 1 || get_user_team(id) > 2)
		return;
	ExecuteHamB(Ham_CS_RoundRespawn, id);
}

/* prefire: the route's order (random: a pick of the larger list each run, kept in route order) */
stock route_build()
{
	g_RouteN = 0;
	new order[MAX_SPOTS], n;
	for (new s = 0; s < g_NSpots; s++)
		if (!g_SpSkipped[s] && (g_KindNow != DK_PREFIRE || g_SpTeam[s] != g_RuHumansTeam))
			order[n++] = s;
	/* by order= then index */
	for (new i = 1; i < n; i++)
	{
		new v = order[i], j = i - 1;
		while (j >= 0 && g_SpOrder[order[j]] > g_SpOrder[v])
		{
			order[j + 1] = order[j];
			j--;
		}
		order[j + 1] = v;
	}
	if (g_KindNow == DK_PREFIRE && g_RuOrder == OR_RANDOM && g_RuPick && g_RuPick < n)
	{
		new keep[MAX_SPOTS];
		for (new k = 0; k < g_RuPick; k++)
		{
			new r;
			do r = random(n); while (keep[r]);
			keep[r] = 1;
		}
		for (new i = 0; i < n; i++)
			if (keep[i])
				g_Route[g_RouteN++] = order[i];
	}
	else
		for (new i = 0; i < n; i++)
			g_Route[g_RouteN++] = order[i];
}

public task_phase_dm()
{
	g_KindNow = DK_DM;
	for (new id = 1; id <= 32; id++)
		if (is_user_connected(id) && !is_user_bot(id))
			client_print(id, print_chat, "%L", id, "PRAC_PHASE_DM", g_RuPhaseDm / 60);
	apply_drill();
	set_task(float(g_RuPhaseDm), "task_drill_done", TASK_PHASE + 1);
}

/* ============================================================================================
   Kills, hits, shots: the numbers
   ============================================================================================ */

public ev_death()
{
	new killer = read_data(1), victim = read_data(2), hs = read_data(3);
	if (victim < 1 || victim > 32)
		return;
	if (killer >= 1 && killer <= 32 && killer != victim && !is_user_bot(killer))
	{
		g_StKills[killer]++;
		if (hs)
			g_StHs[killer]++;
		if (!visible_between(killer, victim))
			g_StWallbangs[killer]++;
		score_kill(killer, victim, hs);
		act(killer);
		if (g_ChallengeN && is_user_bot(victim))
		{
			if (!g_ChallengeAt)
				g_ChallengeAt = get_systime();
			if (++g_ChallengeKills >= g_ChallengeN)
			{
				new secs = max(get_systime() - g_ChallengeAt, 1);
				client_print(killer, print_chat, "%L", killer, "PRAC_CHALLENGE_DONE", g_ChallengeN, secs / 60, secs % 60, g_ChallengeN * 60 / secs);
				g_ChallengeKills = 0;
				g_ChallengeAt = 0;
				save_session(killer, false);
			}
		}
		if (g_RefillHp && is_user_alive(killer))
			set_pev(killer, pev_health, 100.0);
		if (g_RefillAmmo && is_user_alive(killer))
			refill_clip(killer);
	}
	if (!is_user_bot(victim))
	{
		g_StDeaths[victim]++;
		human_died(victim);
		return;
	}
	bot_died(victim, killer);
}

stock bool:visible_between(a, b)
{
	new Float:eye[3], Float:vo[3], Float:to[3];
	pev(a, pev_origin, eye);
	pev(a, pev_view_ofs, vo);
	eye[0] += vo[0]; eye[1] += vo[1]; eye[2] += vo[2];
	pev(b, pev_origin, to);
	to[2] += 16.0;
	new tr = create_tr2();
	engfunc(EngFunc_TraceLine, eye, to, IGNORE_MONSTERS, a, tr);
	new Float:frac;
	get_tr2(tr, TR_flFraction, frac);
	free_tr2(tr);
	return frac >= 0.99;
}

/* The person died: each drill's rule (the header's "Dying"). An attempt ends with a line saying how
   far they got and the drill starts over from its start RESTART_SECS later; deathmatch, aim and
   targets bring them back (deathmatch: dying is part of it), grenades back on their lineup. */
stock human_died(id)
{
	switch (g_KindNow)
	{
		case DK_PREFIRE:
		{
			new s = g_Step < g_RouteN ? g_Route[g_Step] : -1;
			new cleared = min(g_Step, g_RouteN);
			if (s >= 0 && g_SpName[s][0])
				client_print(id, print_chat, "%L", id, "PRAC_DIED_PREFIRE", g_SpName[s], cleared, g_RouteN);
			else
				client_print(id, print_chat, "%L", id, "PRAC_DIED_PREFIRE_N", cleared, g_RouteN);
			if (s >= 0)
			{
				g_SpDeaths[id][s]++;
				g_RouteDeathsRow++;
				if (g_RuSkipAfter && g_RouteDeathsRow >= g_RuSkipAfter)
				{
					g_SpSkipped[s] = 1;
					g_RouteDeathsRow = 0;
					client_print(id, print_chat, "%L", id, "PRAC_PREFIRE_SKIP", g_SpName[s][0] ? g_SpName[s] : "-", g_RuSkipAfter);
				}
			}
			remove_task(TASK_RESET);
			set_task(RESTART_SECS, "task_reset_route", TASK_RESET);
		}
		case DK_RETAKE, DK_EXECUTE:
			round_death(id);
		case DK_DM:
			respawn_soon(id, 1.5);
		case DK_CUSTOM:
		{
			/* your own drill: reset=death starts it over, the others bring you back */
			if (g_RuReset == RS_DEATH)
			{
				client_print(id, print_chat, "%L", id, "PRAC_DIED_RESET");
				remove_task(TASK_RESET);
				set_task(RESTART_SECS, "task_reset_route", TASK_RESET);
			}
			else
				respawn_soon(id, 1.0);
		}
		case DK_AIM, DK_GRENADES, DK_TARGETS:
		{
			if (g_KindNow == DK_TARGETS)
				targets_stop(id, true);
			g_BackToLineup[id] = g_KindNow == DK_GRENADES;
			respawn_soon(id, 1.0);
		}
	}
	if (get_pcvar_num(g_pDebug))
		log_amx("[practice] died: %s, %s", KIND_WORD[g_KindNow], g_KindNow == DK_RETAKE || g_KindNow == DK_EXECUTE ? "round ends" : g_KindNow == DK_PREFIRE || (g_KindNow == DK_CUSTOM && g_RuReset == RS_DEATH) ? "restart" : "respawn");
}

public task_reset_route()
	reset_all();

/* retakes and executes: dying ends the round for the side (unless another person on it is still up),
   counted lost, and the next round is the drill from its start after mp_round_restart_delay */
stock round_death(id)
{
	if (g_RoundDone)
		return;
	new side = get_user_team(id);
	for (new o = 1; o <= 32; o++)
		if (o != id && is_user_alive(o) && !is_user_bot(o) && get_user_team(o) == side)
			return;
	g_RoundDone = 1;
	new Float:left = 35.0 - (get_gametime() - g_PlantAt);
	for (new h = 1; h <= 32; h++)
	{
		if (!is_user_connected(h) || is_user_bot(h) || get_user_team(h) < 1 || get_user_team(h) > 2)
			continue;
		new mine = get_user_team(h);
		g_StRounds[h]++;
		g_StSteps[h]++;
		if (mine == side)
		{
			g_StLost[h]++;
			if (g_KindNow == DK_RETAKE && mine == 2 && left > 3.0)
				ArrayPushCell(g_LostLeft[h], floatround(left));
		}
		else
			g_StWon[h]++;
		act(h);
		if (g_KindNow == DK_RETAKE)
			client_print(h, print_chat, "%L", h, "PRAC_DIED_RETAKE", g_RoundNo, g_StWon[h], g_StLost[h]);
		else
		{
			new plan[48], part[48], place[48];
			if (trail_of(h, plan, charsmax(plan), part, charsmax(part), place, charsmax(place)) == 1 && part[0] && place[0])
				client_print(h, print_chat, "%L", h, "PRAC_DIED_EXEC", part, place);
			else
				client_print(h, print_chat, "%L", h, "PRAC_DIED_EXEC_N");
		}
	}
	/* (out of the death message first) */
	remove_task(TASK_ROUNDEND);
	set_task(0.1, "task_end_round", TASK_ROUNDEND + (side == 2 ? 1 : 2));
}

/* the round over for the side that lost its person: ReGameDLL's endround (the restart after
   mp_round_restart_delay); a restart if the round didn't end (no endround) */
public task_end_round(tid)
{
	new winner = tid - TASK_ROUNDEND;
	/* (the game ended it already: their side was all dead, the bomb went) */
	if (g_RoundOver)
		return;
	if (get_cvar_pointer("mp_round_infinite"))
		server_cmd("endround %s", winner == 1 ? "T" : "CT");
	else
		server_cmd("sv_restartround 1");
	remove_task(TASK_ENDCHECK);
	set_task(ROUND_RESTART_SECS + 2.0, "task_end_check", TASK_ENDCHECK);
	g_EndAskedAt = get_gametime();
}

public task_end_check()
{
	if (g_RoundAt < g_EndAskedAt && (g_KindNow == DK_RETAKE || g_KindNow == DK_EXECUTE))
	{
		log_amx("[practice] the round didn't end after the person died: restarting it");
		server_cmd("sv_restartround 1");
	}
}

/* gm_trail's answer for a person (-1 trail off for them, 0 nothing yet, 1 plan, part, place) */
stock trail_of(id, plan[], plen, part[], partlen, place[], placelen)
{
	plan[0] = part[0] = place[0] = 0;
	if (!g_TrailOk)
		return 0;
	return trail_info(id, plan, plen, part, partlen, place, placelen);
}

/* ---- where to go: the drill's start line, at its start and after every restart ---- */

stock hint_soon(id, Float:secs)
{
	g_HintTries[id] = 0;
	remove_task(TASK_HINT + id);
	set_task(secs, "task_hint", TASK_HINT + id);
}

stock hint_all(Float:secs)
{
	for (new id = 1; id <= 32; id++)
		if (is_user_connected(id) && !is_user_bot(id) && get_user_team(id) >= 1 && get_user_team(id) <= 2)
			hint_soon(id, secs);
}

public task_hint(tid)
{
	new id = tid - TASK_HINT;
	if (!is_user_connected(id) || is_user_bot(id) || !get_pcvar_num(g_pOn))
		return;
	/* executes: your part of the plan comes from gm_trail once the brain has answered for you (the plan
	   is picked as the round goes live): waited for up to 6 s, then said without it */
	if (g_KindNow == DK_EXECUTE && g_HintTries[id] < 12)
	{
		new plan[48], part[48], place[48];
		if (trail_of(id, plan, charsmax(plan), part, charsmax(part), place, charsmax(place)) == 0 && g_TrailOk)
		{
			g_HintTries[id]++;
			set_task(0.5, "task_hint", TASK_HINT + id);
			return;
		}
	}
	say_start(id);
	if (!g_MenuSaid[id])
	{
		g_MenuSaid[id] = true;
		client_print(id, print_chat, "%L", id, "PRAC_START_MENU");
	}
}

stock say_start(id)
{
	new name[64];
	copy(name, charsmax(name), g_DrillName[0] ? g_DrillName : KIND_WORD[g_KindNow]);
	switch (g_KindNow)
	{
		case DK_GRENADES:
		{
			if (g_Tools & T_FLASH)
				client_print(id, print_chat, "%L", id, "PRAC_START_FLASH");
			else
				client_print(id, print_chat, "%L", id, g_NLineups ? "PRAC_START_GRENADES" : "PRAC_START_GRENADES_NONE");
		}
		case DK_AIM:
		{
			if (g_RuPhaseAim && g_RuPhaseDm)
				client_print(id, print_chat, "%L", id, "PRAC_START_WARMUP", g_RuPhaseAim / 60, g_RuPhaseDm / 60);
			else
				client_print(id, print_chat, "%L", id, "PRAC_START_AIM");
		}
		case DK_DM:
			client_print(id, print_chat, "%L", id, "PRAC_START_DM");
		case DK_TARGETS:
			client_print(id, print_chat, "%L", id, "PRAC_START_TARGETS");
		case DK_PREFIRE:
		{
			new a = g_RouteN ? g_Route[0] : -1, z = g_RouteN ? g_Route[g_RouteN - 1] : -1;
			if (a >= 0 && z >= 0 && a != z && g_SpName[a][0] && g_SpName[z][0])
				client_print(id, print_chat, "%L", id, "PRAC_START_PREFIRE", name, g_RouteN, g_SpName[a], g_SpName[z]);
			else
				client_print(id, print_chat, "%L", id, "PRAC_START_PREFIRE_N", name, g_RouteN);
		}
		case DK_RETAKE:
		{
			new site[4];
			copy(site, charsmax(site), g_SiteNow == 2 ? "B" : "A");
			client_print(id, print_chat, "%L", id, get_user_team(id) == 1 ? "PRAC_START_RETAKE_T" : "PRAC_START_RETAKE", g_RoundNo, site, site);
		}
		case DK_EXECUTE:
		{
			new plan[48], part[48], place[48], side[4];
			copy(side, charsmax(side), g_PlanSide == 2 ? "CT" : "T");
			new t = trail_of(id, plan, charsmax(plan), part, charsmax(part), place, charsmax(place));
			if (!plan[0])
				copy(plan, charsmax(plan), g_Plan[0] ? g_Plan : name);
			if (t < 0)
				client_print(id, print_chat, "%L", id, "PRAC_START_EXEC_NOTRAIL", plan, side);
			else if (part[0] && place[0])
				client_print(id, print_chat, "%L", id, "PRAC_START_EXEC", plan, side, part, place);
			else if (part[0])
				client_print(id, print_chat, "%L", id, "PRAC_START_EXEC_PART", plan, side, part);
			else if (place[0])
				client_print(id, print_chat, "%L", id, "PRAC_START_EXEC_PLACE", plan, side, place);
			else
				client_print(id, print_chat, "%L", id, "PRAC_START_EXEC_NOPART", plan, side);
		}
		case DK_CUSTOM:
			client_print(id, print_chat, "%L", id, "PRAC_START_CUSTOM", name);
	}
}

stock bot_died(id, killer)
{
	new s = g_BotSpot[id];
	switch (g_KindNow)
	{
		case DK_PREFIRE:
		{
			if (s >= 0 && g_Step < g_RouteN && g_Route[g_Step] == s)
				step_cleared(killer, s);
			else if (s >= 0)
				step_cleared_other(killer, s);
		}
		case DK_AIM, DK_CUSTOM:
		{
			respawn_soon(id, g_RuRespawn);
			if (killer >= 1 && killer <= 32 && !is_user_bot(killer))
			{
				g_StSteps[killer]++;
				if (g_RuGoal && g_StKills[killer] >= g_RuGoal && !g_RouteStart)
					aim_goal_done(killer);
			}
		}
		case DK_DM:
			respawn_soon(id, 1.5);
		case DK_GRENADES:
			respawn_soon(id, 2.0);
	}
}

stock step_cleared(killer, s)
{
	new Float:now = get_gametime();
	if (killer >= 1 && killer <= 32 && !is_user_bot(killer))
	{
		g_StSteps[killer]++;
		g_RouteDeathsRow = 0;
		new ms = g_SpotSeen[s] > 0.0 ? floatround((now - g_SpotSeen[s]) * 1000.0) : -1;
		if (ms >= 0 && (g_SpBest[killer][s] < 0 || ms < g_SpBest[killer][s]))
			g_SpBest[killer][s] = ms;
		act(killer);
	}
	g_SpotBot[s] = 0;
	g_Step++;
	while (g_Step < g_RouteN && g_SpSkipped[g_Route[g_Step]])
		g_Step++;
	if (g_Step >= g_RouteN)
	{
		route_done(killer);
		return;
	}
	/* one at a time: the same bot comes back at the next spot */
	if (g_RuOrder == OR_ONE)
	{
		for (new b = 1; b <= 32; b++)
			if (is_user_connected(b) && is_user_bot(b) && g_BotSpot[b] == s)
			{
				g_BotSpot[b] = -1;
				respawn_soon(b, 0.1);
				break;
			}
	}
}

/* all at once: any spot cleared counts; the route is done when all are */
stock step_cleared_other(killer, s)
{
	g_SpotBot[s] = 0;
	g_SpSkipped[s] = g_SpSkipped[s];
	new left;
	for (new b = 1; b <= 32; b++)
		if (is_user_alive(b) && is_user_bot(b) && g_BotSpot[b] >= 0)
			left++;
	if (killer >= 1 && killer <= 32 && !is_user_bot(killer))
	{
		g_StSteps[killer]++;
		act(killer);
	}
	g_Step = g_RouteN - left;
	if (!left)
		route_done(killer);
}

stock route_done(id)
{
	new Float:t = g_RouteStart > 0.0 ? get_gametime() - g_RouteStart : 0.0;
	g_RouteRuns++;
	if (id >= 1 && id <= 32 && !is_user_bot(id))
	{
		ArrayPushCell(g_Runs[id], floatround(t * 1000.0));
		new best = g_RouteBest == 0.0 || t < g_RouteBest;
		if (best)
			g_RouteBest = t;
		client_print(id, print_chat, "%L", id, best ? "PRAC_ROUTE_BEST" : "PRAC_ROUTE_DONE", t, g_RouteBest);
		act(id);
	}
	if (g_RuReset == RS_CLEAR || g_RuReset == RS_KEY)
		set_task(2.5, "task_reset_route", TASK_RESET);
}

stock aim_goal_done(id)
{
	new Float:t = get_gametime() - (g_SesStart[id] ? g_LastAct[id] : get_gametime());
	#pragma unused t
	new secs = get_systime() - g_SesStart[id];
	client_print(id, print_chat, "%L", id, "PRAC_AIM_GOAL", g_RuGoal, secs / 60, secs % 60, pct(g_StHs[id], g_StKills[id]), pct(g_StHits[id], g_StShots[id]));
	g_RouteStart = 1.0;
	save_session(id, false);
}

stock refill_clip(id)
{
	new const CLIP[] = { 0, 13, 0, 10, 1, 7, 1, 30, 30, 1, 30, 20, 25, 30, 35, 25, 12, 20, 10, 30, 100, 8, 30, 30, 20, 2, 7, 30, 30, 0, 50 };
	new csw = get_user_weapon(id);
	new wpn = get_pdata_cbase(id, 373, 5);
	if (csw > 0 && csw < sizeof CLIP && CLIP[csw] > 2 && pev_valid(wpn))
		cs_set_weapon_ammo(wpn, CLIP[csw]);
}

stock pct(a, b)
	return b > 0 ? (a * 100 + b / 2) / b : 0;

public ham_trace_attack(victim, attacker, Float:damage, Float:dir[3], tr, bits)
{
	if (attacker < 1 || attacker > 32 || is_user_bot(attacker) || !is_user_bot(victim))
		return HAM_IGNORED;
	return HAM_IGNORED;
}

public ham_take_damage_post(victim, inflictor, attacker, Float:dmg, bits)
{
	if (attacker < 1 || attacker > 32 || attacker == victim || is_user_bot(attacker) || !is_user_connected(victim))
		return;
	if (inflictor != attacker)
		return; /* grenades */
	g_StHits[attacker]++;
	g_BurstHits[attacker]++;
	new s = g_BotSpot[victim];
	if (s >= 0 && s < MAX_SPOTS && g_SpotSeen[s] > 0.0)
	{
		ArrayPushCell(g_Ttd[attacker], floatround((get_gametime() - g_SpotSeen[s]) * 1000.0));
		ArrayPushCell(g_React[attacker], floatround((get_gametime() - g_SpotSeen[s]) * 1000.0));
		g_SpotSeen[s] = -1.0; /* counted */
	}
	act(attacker);
}

/* 1.6 habits: a shot counts as stopped below the gun's moving speed (rifles 140, P90/scout 170, AWP 10,
   pistols/G3/SG550 0, MP5/TMP/MAC10/UMP only the air spoils them); bursts end after 0.35 s quiet */
stock Float:stop_speed(csw)
{
	switch (csw)
	{
		case CSW_AK47, CSW_M4A1, CSW_GALIL, CSW_FAMAS, CSW_AUG, CSW_SG552, CSW_M249: return 140.0;
		case CSW_P90, CSW_SCOUT: return 170.0;
		case CSW_AWP: return 10.0;
		case CSW_MP5NAVY, CSW_TMP, CSW_MAC10, CSW_UMP45, CSW_M3, CSW_XM1014: return 9999.0;
	}
	return 1.0;
}

public ham_primary_post(wpn)
{
	new id = pev(wpn, pev_owner);
	if (id < 1 || id > 32 || is_user_bot(id) || !is_user_alive(id))
		return;
	new csw = cs_get_weapon_id(wpn);
	new Float:v[3];
	pev(id, pev_velocity, v);
	new Float:speed = floatsqroot(v[0] * v[0] + v[1] * v[1]);
	new flags = pev(id, pev_flags);
	new bool:ground = (flags & FL_ONGROUND) != 0;
	new Float:now = get_gametime();
	if (now - g_BurstLast[id] > 0.35)
		burst_end(id);
	g_BurstShots[id]++;
	g_BurstLast[id] = now;
	g_StShots[id]++;
	if (g_NoReload)
	{
		new clip = cs_get_weapon_ammo(wpn);
		if (clip >= 0)
			cs_set_weapon_ammo(wpn, clip + 1);
	}
	if (!ground || speed > stop_speed(csw))
		g_StMovingShots[id]++;
	if (flags & FL_DUCKING)
		g_StDuckShots[id]++;
	if (g_KindNow == DK_PREFIRE && !g_RouteGo)
	{
		g_RouteGo = true;
		g_RouteStart = now;
	}
}

stock burst_end(id)
{
	if (g_BurstShots[id] == 1)
		g_StTaps[id]++;
	else if (g_BurstShots[id] > 1)
		g_StBursts[id]++;
	g_BurstShots[id] = 0;
	g_BurstHits[id] = 0;
}

/* habits score for a kill (BUILD-SPEC / WEAPONS-1.6.md): 100, +50 head, by distance the burst it took,
   shots fired while moving cost, a quick kill earns */
stock score_kill(killer, victim, hs)
{
	new Float:a[3], Float:b[3];
	pev(killer, pev_origin, a);
	pev(victim, pev_origin, b);
	new Float:d = get_distance_f(a, b);
	new pts = 100 + (hs ? 50 : 0);
	new shots = g_BurstShots[killer];
	if (d > 900.0)
		pts += shots <= 2 ? 40 : shots <= 4 ? 20 : -20;
	else if (d > 400.0)
		pts += shots <= 4 ? 20 : shots > 8 ? -20 : 0;
	if (get_gametime() - g_BurstLast[killer] < 0.7 && shots && shots <= 6)
		pts += 10;
	g_StScore[killer] += max(pts, 10);
}

/* ============================================================================================
   Every 0.05 s: prefire sight checks, the route clock, the drill timer
   ============================================================================================ */

public task_tick()
{
	if (!g_Loaded && !g_NSpots)
		return;
	new p = g_Person;
	if (!p || !is_user_alive(p))
		return;
	new Float:now = get_gametime();
	if (g_KindNow == DK_PREFIRE || g_KindNow == DK_AIM || g_KindNow == DK_CUSTOM)
	{
		/* when each held bot first came into the person's sight (reaction from then) */
		for (new b = 1; b <= 32; b++)
		{
			if (!is_user_alive(b) || !is_user_bot(b))
				continue;
			new s = g_BotSpot[b];
			if (s < 0 || s >= MAX_SPOTS || g_SpotSeen[s] != 0.0)
				continue;
			if (sees_head(p, b))
				g_SpotSeen[s] = now;
		}
		if (g_KindNow == DK_PREFIRE && !g_RouteGo)
		{
			new Float:v[3];
			pev(p, pev_velocity, v);
			if (v[0] * v[0] + v[1] * v[1] > 100.0)
			{
				g_RouteGo = true;
				g_RouteStart = now;
			}
		}
	}
	if (g_TimerEnd > 0.0 && now >= g_TimerEnd)
	{
		g_TimerEnd = 0.0;
		client_print(p, print_chat, "%L", p, "PRAC_TIME_UP", g_StKills[p], g_StScore[p]);
		save_session(p, false);
		if (g_RuReset == RS_TIMER)
		{
			clear_stats(p);
			reset_all();
		}
	}
}

stock material_word(id, c, out[], len)
{
	new key[24];
	switch (c)
	{
		case 'W': copy(key, charsmax(key), "PRAC_MAT_WOOD");
		case 'M': copy(key, charsmax(key), "PRAC_MAT_METAL");
		case 'G': copy(key, charsmax(key), "PRAC_MAT_GRATE");
		case 'V': copy(key, charsmax(key), "PRAC_MAT_VENT");
		case 'T': copy(key, charsmax(key), "PRAC_MAT_TILE");
		case 'Y': copy(key, charsmax(key), "PRAC_MAT_GLASS");
		case 'P': copy(key, charsmax(key), "PRAC_MAT_COMPUTER");
		case 'D', 'N': copy(key, charsmax(key), "PRAC_MAT_DIRT");
		default: copy(key, charsmax(key), "PRAC_MAT_CONCRETE");
	}
	formatex(out, len, "%L", id, key);
}

/* damage multipliers (Yprac's): to bots from people, to people from bots */
public ham_take_damage_pre(victim, inflictor, attacker, Float:dmg, bits)
{
	if (attacker < 1 || attacker > 32 || attacker == victim)
		return HAM_IGNORED;
	if (!is_user_bot(attacker) && is_user_bot(victim) && g_DmgBots != 100)
		SetHamParamFloat(4, dmg * float(g_DmgBots) / 100.0);
	else if (is_user_bot(attacker) && !is_user_bot(victim) && g_DmgYou != 100)
		SetHamParamFloat(4, dmg * float(g_DmgYou) / 100.0);
	return HAM_IGNORED;
}

stock bool:sees_head(a, b)
{
	new Float:eye[3], Float:vo[3], Float:head[3];
	pev(a, pev_origin, eye);
	pev(a, pev_view_ofs, vo);
	eye[0] += vo[0]; eye[1] += vo[1]; eye[2] += vo[2];
	pev(b, pev_origin, head);
	pev(b, pev_view_ofs, vo);
	head[0] += vo[0]; head[1] += vo[1]; head[2] += vo[2];
	new tr = create_tr2();
	engfunc(EngFunc_TraceLine, eye, head, DONT_IGNORE_MONSTERS, a, tr);
	new hit = get_tr2(tr, TR_pHit);
	new Float:frac;
	get_tr2(tr, TR_flFraction, frac);
	free_tr2(tr);
	return hit == b || frac >= 1.0;
}

/* ============================================================================================
   Grenades: what was thrown, infinite grenades, the brain's events
   ============================================================================================ */

public fw_set_model_post(ent, const model[])
{
	if (!pev_valid(ent) || model[0] != 'm' || containi(model, "models/w_") != 0)
		return;
	new kind = 0;
	if (containi(model, "w_hegrenade") >= 0)
		kind = CSW_HEGRENADE;
	else if (containi(model, "w_flashbang") >= 0)
		kind = CSW_FLASHBANG;
	else if (containi(model, "w_smokegrenade") >= 0)
		kind = CSW_SMOKEGRENADE;
	if (!kind)
		return;
	new owner = pev(ent, pev_owner);
	if (owner < 1 || owner > 32 || is_user_bot(owner))
		return;
	new cls[16];
	pev(ent, pev_classname, cls, charsmax(cls));
	if (!equal(cls, "grenade"))
		return;
	/* a rethrow comes back from the brain as a new grenade too: ls_prac counts it as one */
	if (get_gametime() - g_RethrowAt[owner] < 0.15)
		return;
	g_StThrows[owner]++;
	if (g_Lineup[owner] >= 0 && g_Lineup[owner] < g_NLineups)
		g_LuTries[owner][g_Lineup[owner]]++;
	act(owner);
	if (g_LoInfNades && (g_KindNow == DK_GRENADES || g_KindNow == DK_CUSTOM))
	{
		new data[2];
		data[0] = owner;
		data[1] = kind;
		set_task(0.25, "task_give_back", 0, data, 2);
	}
}

public task_give_back(const data[])
{
	new id = data[0], kind = data[1];
	if (!is_user_alive(id))
		return;
	new name[24];
	get_weaponname(kind, name, charsmax(name));
	if (cs_get_user_bpammo(id, kind) < (kind == CSW_FLASHBANG ? max(g_LoFlash, 1) : 1))
	{
		if (!user_has_weapon(id, kind))
			give_item(id, name);
		else
			cs_set_user_bpammo(id, kind, kind == CSW_FLASHBANG ? max(g_LoFlash, 1) : 1);
	}
}

/* the brain's queued events (BUILD-SPEC: land / flash / shown) */
public task_ev()
{
	if (!brain_has() || !get_pcvar_num(g_pOn))
		return;
	if (!ls_brain_now("ls_prac ev"))
		return;
	static v[MAX_EVLEN];
	get_cvar_string("ls_prac_ev", v, charsmax(v));
	new serial[16], rest[MAX_EVLEN];
	strtok2(v, serial, charsmax(serial), rest, charsmax(rest), ' ', TRIM_FULL);
	new sn = str_to_num(serial);
	if (sn == g_EvSerial || !rest[0])
		return;
	g_EvSerial = sn;
	new one[96];
	while (rest[0])
	{
		strtok2(rest, one, charsmax(one), rest, charsmax(rest), '|', TRIM_FULL);
		if (one[0])
			brain_event(one);
	}
}

stock brain_event(const e[])
{
	new w[8][24];
	parse(e, w[0], 23, w[1], 23, w[2], 23, w[3], 23, w[4], 23, w[5], 23, w[6], 23, w[7], 23);
	if (equal(w[0], "land"))
	{
		new id = str_to_num(w[1]);
		new dist = str_to_num(w[6]);
		if (id < 1 || id > 32 || !is_user_connected(id) || is_user_bot(id))
			return;
		new l = g_Lineup[id];
		if (dist < 0 || l < 0 || l >= g_NLineups || g_KindNow != DK_GRENADES)
			return;
		new bool:landed = dist <= g_LuR[l];
		if (landed)
		{
			g_StLanded[id]++;
			g_LuLanded[id][l]++;
		}
		if (g_LuBest[id][l] < 0 || dist < g_LuBest[id][l])
			g_LuBest[id][l] = dist;
		client_print(id, print_chat, "%L", id, landed ? (dist <= g_LuR[l] / 3 ? "PRAC_LANDED_GREAT" : "PRAC_LANDED") : "PRAC_LANDED_OFF", dist);
		act(id);
	}
	else if (equal(w[0], "flash"))
	{
		new by = str_to_num(w[1]), victim = str_to_num(w[2]), tenths = str_to_num(w[3]), full = str_to_num(w[4]);
		if (by < 1 || by > 32 || is_user_bot(by) || !g_FlashChk[by] || !is_user_connected(victim))
			return;
		new name[32];
		get_user_name(victim, name, charsmax(name));
		new team = victim != by && get_user_team(victim) == get_user_team(by);
		client_print(by, print_chat, "%L", by, team ? "PRAC_FLASH_MATE" : full ? "PRAC_FLASH_FULL" : "PRAC_FLASH_PART", name, tenths / 10, tenths % 10);
		new rec[40];
		formatex(rec, charsmax(rec), "%d:%d", victim == by ? 1 : team ? 2 : 0, tenths);
		ArrayPushString(g_Flashes[by], rec);
	}
	else if (equal(w[0], "pen"))
	{
		new id = str_to_num(w[1]);
		if (id >= 1 && id <= 32 && is_user_connected(id) && !is_user_bot(id))
		{
			new mat[24];
			material_word(id, w[2][0], mat, charsmax(mat));
			client_print(id, print_chat, "%L", id, "PRAC_PEN_LINE", mat, str_to_num(w[3]));
		}
	}
	else if (equal(w[0], "shown"))
	{
		new bot = str_to_num(w[1]);
		new id = g_Person;
		if (id && is_user_connected(bot))
		{
			new name[32];
			get_user_name(bot, name, charsmax(name));
			client_print(id, print_chat, "%L", id, "PRAC_SHOWN", name);
		}
	}
}

/* ============================================================================================
   Aim options (the aim map's wall buttons and the menu; a drill's rules set the start)
   ============================================================================================ */



stock bool:spot_active(s)
{
	if (g_KindNow != DK_AIM)
		return true;
	new side = g_SpSide[s];
	if (!side)
		return true;
	if (g_AimOneSide && side <= 4 && side != g_AimOneSide)
		return false;
	if (side >= 5)
		return g_SideRange[side] > 0;
	return !g_SpRing[s] || g_SpRing[s] <= g_SideRange[side];
}

stock active_spots()
{
	new n;
	for (new s = 0; s < g_NSpots; s++)
		if (spot_active(s))
			n++;
	return n;
}

/* the walls that set each side's range: wall L+1 up (blocks), the others down (prac_wall_<side>_<n>) */
stock set_range(side, level)
{
	new const SW[][] = { "", "n", "e", "s", "w" };
	g_SideRange[side] = clamp(level, 0, 5);
	if (side < 1 || side > 4)
		return;
	for (new n = 1; n <= 5; n++)
	{
		new name[32];
		formatex(name, charsmax(name), "prac_wall_%s_%d", SW[side], n);
		new e = 0;
		while ((e = engfunc(EngFunc_FindEntityByString, e, "targetname", name)))
		{
			new bool:up = n == level + 1;
			new bool:isUp = pev(e, pev_solid) != SOLID_NOT;
			if (up != isUp)
				ExecuteHamB(Ham_Use, e, 0, 0, 3, 0.0);
		}
	}
}

stock aim_refresh()
{
	if (g_KindNow != DK_AIM)
		return;
	set_cvar_num("bot_quota", min(max(active_spots(), 1), 20));
	for (new b = 1; b <= 32; b++)
		if (is_user_alive(b) && is_user_bot(b))
		{
			new s = g_BotSpot[b];
			if (s < 0 || !spot_active(s))
			{
				g_BotSpot[b] = -1;
				if (s >= 0)
					g_SpotBot[s] = 0;
				s = free_spot_for(b);
			}
			if (s >= 0)
				place_bot(b, s, false);
		}
}

stock light_apply()
{
	new const STYLE[][] = { "m", "s", "f" };
	engfunc(EngFunc_LightStyle, 0, STYLE[clamp(g_Light, 0, 2)]);
}

stock brain_player_opts(id)
{
	if (!brain_has() || !is_user_connected(id) || is_user_bot(id))
		return;
	ls_brain_now("ls_prac tap %d %d", id, g_Tap);
	ls_brain_now("ls_prac nospread %d %d", id, g_NoSpread);
	ls_brain_now("ls_prac pen %d %d", id, g_PenInfo);
}

/* the aim map's buttons: func_button target/targetname prac_btn_<action>[_<arg>] */
public ham_button_use(ent, caller, activator, use_type, Float:value)
{
	if (activator < 1 || activator > 32 || is_user_bot(activator))
		return;
	new t[48];
	pev(ent, pev_target, t, charsmax(t));
	if (containi(t, "prac_btn_") != 0)
		pev(ent, pev_targetname, t, charsmax(t));
	if (containi(t, "prac_btn_") != 0)
		return;
	do_action(activator, t[9]);
}

/* one action by name (buttons, chat words, the app's prac_do) */
stock do_action(id, const what[])
{
	new w[48], arg[32];
	strtok2(what, w, charsmax(w), arg, charsmax(arg), ' ', TRIM_FULL);
	/* button names put the argument after the last underscore: weapon_ak47, range_n_3, level_2, speed_3 */
	if (!arg[0])
	{
		new u = 0;
		if (containi(w, "weapon_") == 0 || containi(w, "range_") == 0 || containi(w, "level_") == 0 || containi(w, "speed_") == 0
			|| containi(w, "move_") == 0 || containi(w, "armor_") == 0 || containi(w, "targets_") == 0 || containi(w, "look_") == 0)
		{
			u = contain(w, "_");
			copy(arg, charsmax(arg), w[u + 1]);
			w[u] = 0;
		}
	}
	act(id);
	if (equal(w, "rethrow") || equal(w, "rt"))
		do_rethrow(id, str_to_num(arg));
	else if (equal(w, "back"))
		do_back(id, str_to_num(arg));
	else if (equal(w, "next"))
		lineup_step(id, 1);
	else if (equal(w, "prev"))
		lineup_step(id, -1);
	else if (equal(w, "lineup"))
		lineup_goto_id(id, str_to_num(arg));
	else if (equal(w, "save"))
		do_save(id, arg);
	else if (equal(w, "clear"))
		ls_brain_now("ls_prac clear %d", id);
	else if (equal(w, "show"))
		do_show(id);
	else if (equal(w, "preview"))
	{
		g_Preview[id] = arg[0] ? str_to_num(arg) != 0 : !g_Preview[id];
		tool_sync(id);
		say_onoff(id, "PRAC_PREVIEW", g_Preview[id]);
	}
	else if (equal(w, "trail"))
	{
		g_Trail[id] = arg[0] ? str_to_num(arg) != 0 : !g_Trail[id];
		tool_sync(id);
		say_onoff(id, "PRAC_TRAIL", g_Trail[id]);
	}
	else if (equal(w, "flash") || equal(w, "flashcheck"))
	{
		g_FlashChk[id] = arg[0] ? str_to_num(arg) != 0 : !g_FlashChk[id];
		say_onoff(id, "PRAC_FLASHCHK", g_FlashChk[id]);
	}
	else if (equal(w, "noclip"))
	{
		g_Noclip[id] = !g_Noclip[id];
		if (is_user_alive(id))
			set_user_noclip(id, g_Noclip[id]);
		say_onoff(id, "PRAC_NOCLIP", g_Noclip[id]);
	}
	else if (equal(w, "god"))
	{
		g_God[id] = !g_God[id];
		if (is_user_alive(id))
			set_user_godmode(id, g_God[id]);
		say_onoff(id, "PRAC_GOD", g_God[id]);
	}
	else if (equal(w, "reset") || equal(w, "r") || equal(w, "restart"))
	{
		if (g_KindNow == DK_RETAKE || g_KindNow == DK_EXECUTE)
			server_cmd("sv_restartround 1");
		else
		{
			reset_all();
			run_breaks();
			doors_for(id, g_Lineup[id], true);
		}
		if (g_KindNow == DK_TARGETS)
			targets_stop(id, false);
	}
	else if (equal(w, "skip") && g_KindNow == DK_PREFIRE && g_Step < g_RouteN)
	{
		g_SpSkipped[g_Route[g_Step]] = 1;
		reset_all();
	}
	else if (equal(w, "weapon"))
		give_choice(id, arg);
	else if (equal(w, "bots_more") || equal(w, "bots") && equal(arg, "more"))
		bots_change(1);
	else if (equal(w, "bots_less") || equal(w, "bots") && equal(arg, "less"))
		bots_change(-1);
	else if (equal(w, "move"))
	{
		g_AimMove = word_index(arg, MOVE_WORD, sizeof MOVE_WORD, 0);
		aim_refresh();
	}
	else if (equal(w, "speed"))
	{
		g_AimSpeed = SPEEDS[clamp(str_to_num(arg), 0, sizeof SPEEDS - 1)];
		aim_refresh();
	}
	else if (equal(w, "pattern"))
	{
		g_AimPattern = arg[0] ? clamp(str_to_num(arg), 0, 5) : (g_AimPattern + 1) % 6;
		aim_refresh();
	}
	else if (equal(w, "jump"))
	{
		g_AimJump = !g_AimJump;
		aim_refresh();
	}
	else if (equal(w, "crouch"))
	{
		g_AimCrouch = !g_AimCrouch;
		aim_refresh();
	}
	else if (equal(w, "look"))
	{
		g_AimLook = arg[0] ? word_index(arg, LOOK_WORD, sizeof LOOK_WORD, 0) : (g_AimLook + 1) % sizeof LOOK_WORD;
		aim_refresh();
	}
	else if (equal(w, "armor"))
	{
		g_AimArmor = equal(arg, "none") ? 0 : equal(arg, "kevlar") ? 1 : equal(arg, "helmet") ? 2 : (g_AimArmor + 1) % 3;
		aim_refresh();
	}
	else if (equal(w, "hs"))
	{
		g_RuHsOnly = !g_RuHsOnly;
		if (get_cvar_pointer("gm_hsonly"))
			set_cvar_num("gm_hsonly", g_RuHsOnly);
		say_onoff(id, "PRAC_HSONLY", g_RuHsOnly);
	}
	else if (equal(w, "fight"))
	{
		g_AimFight = g_AimFight == 1 ? 0 : 1;
		aim_refresh();
		say_onoff(id, "PRAC_FIGHT", g_AimFight == 1);
	}
	else if (equal(w, "respawn_fast"))
	{
		g_RuRespawn = g_RuRespawn > 0.2 ? 0.1 : 1.0;
		say_onoff(id, "PRAC_FASTRESP", g_RuRespawn <= 0.2);
	}
	else if (equal(w, "regen"))
	{
		g_AimRegen = !g_AimRegen;
		say_onoff(id, "PRAC_REGEN", g_AimRegen);
	}
	else if (equal(w, "refill"))
	{
		g_RefillHp = g_RefillAmmo = !g_RefillHp;
		say_onoff(id, "PRAC_REFILL", g_RefillHp);
	}
	else if (equal(w, "range"))
	{
		/* range_<side>_<0-5> or "range n 3" */
		new sd[8], lv[8];
		strtok2(arg, sd, charsmax(sd), lv, charsmax(lv), '_', TRIM_FULL);
		if (!lv[0])
			strtok2(arg, sd, charsmax(sd), lv, charsmax(lv), ' ', TRIM_FULL);
		new side = side_of(sd);
		if (side)
		{
			set_range(side, lv[0] ? str_to_num(lv) : (g_SideRange[side] + 1) % 6);
			aim_refresh();
		}
	}
	else if (equal(w, "oneside"))
	{
		g_AimOneSide = arg[0] ? side_of(arg) : (g_AimOneSide + 1) % 5;
		aim_refresh();
	}
	else if (equal(w, "level"))
		goto_level(id, str_to_num(arg));
	else if (equal(w, "light"))
	{
		g_Light = arg[0] ? clamp(str_to_num(arg), 0, 2) : (g_Light + 1) % 3;
		light_apply();
	}
	else if (equal(w, "metronome"))
	{
		g_Metro = arg[0] ? clamp(str_to_num(arg), 0, 240) : (g_Metro ? 0 : 120);
		metro_start();
	}
	else if (equal(w, "challenge"))
	{
		new n = arg[0] ? str_to_num(arg) : 0;
		if (!n)
			n = g_ChallengeN < 10 ? 10 : g_ChallengeN < 100 ? g_ChallengeN + 10 : g_ChallengeN + 100;
		if (n > 1000)
			n = 0;
		g_ChallengeN = n;
		g_ChallengeAt = 0;
		g_ChallengeKills = 0;
		client_print(id, print_chat, "%L", id, n ? "PRAC_CHALLENGE_SET" : "PRAC_CHALLENGE_OFF", n);
	}
	else if (equal(w, "tap"))
	{
		g_Tap = !g_Tap;
		brain_player_opts(id);
		say_onoff(id, "PRAC_TAP", g_Tap);
	}
	else if (equal(w, "nospread"))
	{
		g_NoSpread = !g_NoSpread;
		brain_player_opts(id);
		say_onoff(id, "PRAC_NOSPREAD", g_NoSpread);
	}
	else if (equal(w, "pen"))
	{
		g_PenInfo = !g_PenInfo;
		brain_player_opts(id);
		say_onoff(id, "PRAC_PEN", g_PenInfo);
	}
	else if (equal(w, "reload"))
	{
		/* unlimited ammo: 1 = with reloads, 2 = no reload (the magazine never empties) */
		g_NoReload = !g_NoReload;
		say_onoff(id, "PRAC_NORELOAD", g_NoReload);
	}
	else if (equal(w, "dmg_bots"))
		g_DmgBots = clamp(str_to_num(arg), 10, 1000);
	else if (equal(w, "dmg_you"))
		g_DmgYou = clamp(str_to_num(arg), 0, 1000);
	else if (equal(w, "targets") && equal(arg, "stop"))
		targets_stop(id, true);
	else if (equal(w, "targets"))
		targets_start(id, arg);
	else if (equal(w, "targets_stop") || equal(w, "stop"))
		targets_stop(id, true);
	else if (equal(w, "place_bot") || equal(w, "place_spawn") || equal(w, "place_plant"))
		place_here(id, w[6], arg);
	else if (equal(w, "place_clear"))
	{
		new path[192];
		formatex(path, charsmax(path), "%s/placed.ini", g_DataDir);
		delete_file(path);
		client_print(id, print_chat, "%L", id, "PRAC_PLACED_CLEAR");
	}
	else if (equal(w, "menu"))
		show_menu_main(id);
	else if (equal(w, "end"))
		end_drill(id);
	else
		return 0;
	return 1;
}

/* the practice builder, in game: where you stand and look becomes a bot spot, a spawn or a bomb spot
   for the drill you're building on the Practice page (data/gamemodes/practice/placed.ini; the page
   reads it) */
stock place_here(id, kind, const arg[])
{
	if (!is_user_alive(id))
		return;
	new Float:o[3], Float:a[3], map[32], path[192];
	pev(id, pev_origin, o);
	pev(id, pev_v_angle, a);
	get_mapname(map, charsmax(map));
	formatex(path, charsmax(path), "%s/placed.ini", g_DataDir);
	new f = fopen(path, "at");
	if (!f)
		return;
	new duck = (pev(id, pev_flags) & FL_DUCKING) != 0;
	switch (kind)
	{
		case 'b': fprintf(f, "%s bot %.1f %.1f %.1f %.1f %.1f %s %s^n", map, o[0], o[1], o[2] - (duck ? 18.0 : 36.0), a[1], a[0], duck ? "duck" : "stand", arg[0] ? arg : "ct");
		case 's': fprintf(f, "%s spawn %.1f %.1f %.1f %.1f %s^n", map, o[0], o[1], o[2] - (duck ? 18.0 : 36.0), a[1], arg[0] ? arg : "t");
		case 'p': fprintf(f, "%s plant %.1f %.1f %.1f %s^n", map, o[0], o[1], o[2] - (duck ? 18.0 : 36.0), arg[0] ? arg : "a");
	}
	fclose(f);
	client_print(id, print_chat, "%L", id, kind == 'b' ? "PRAC_PLACED_BOT" : kind == 's' ? "PRAC_PLACED_SPAWN" : "PRAC_PLACED_PLANT");
}

stock say_onoff(id, const key[], on)
{
	new o[16];
	onoff(id, on, o, charsmax(o));
	client_print(id, print_chat, "%L", id, key, o);
}

stock bots_change(d)
{
	new q = clamp(get_cvar_num("bot_quota") + d, 0, 31);
	set_cvar_num("bot_quota", q);
}

/* a weapon from the walls / the menu: the slot's old gun out, this one in, kept as the drill's choice */
stock give_choice(id, const w[])
{
	if (!is_user_alive(id) || !w[0])
		return;
	new wn[32];
	weapon_name(w, wn, charsmax(wn));
	new csw = get_weaponid(wn);
	if (!csw)
		return;
	new const PISTOLS = (1 << CSW_GLOCK18) | (1 << CSW_USP) | (1 << CSW_P228) | (1 << CSW_DEAGLE) | (1 << CSW_FIVESEVEN) | (1 << CSW_ELITE);
	new bool:pistol = ((1 << csw) & PISTOLS) != 0;
	copy(pistol ? g_LoSecondary : g_LoPrimary, 23, w);
	/* drop what's in that slot */
	new weapons[32], n;
	get_user_weapons(id, weapons, n);
	for (new i = 0; i < n; i++)
	{
		new c = weapons[i];
		if (c == CSW_KNIFE || c == CSW_HEGRENADE || c == CSW_FLASHBANG || c == CSW_SMOKEGRENADE || c == CSW_C4)
			continue;
		if ((((1 << c) & PISTOLS) != 0) == pistol)
		{
			new name[32];
			get_weaponname(c, name, charsmax(name));
			ham_strip_weapon(id, name);
		}
	}
	give_gun(id, w);
	engclient_cmd(id, wn);
}

stock ham_strip_weapon(id, const name[])
{
	new ent = -1;
	while ((ent = engfunc(EngFunc_FindEntityByString, ent, "classname", name)) && pev(ent, pev_owner) != id) {}
	if (!ent)
		return;
	ExecuteHamB(Ham_Weapon_RetireWeapon, ent);
	ExecuteHamB(Ham_RemovePlayerItem, id, ent);
	ExecuteHamB(Ham_Item_Kill, ent);
	set_pev(id, pev_weapons, pev(id, pev_weapons) & ~(1 << get_weaponid(name)));
}

stock goto_level(id, level)
{
	for (new s = 0; s < g_NSpawns; s++)
		if (level && g_SwLevel[s] == level)
		{
			teleport(id, g_SwO[s], g_SwYaw[s], 0.0);
			return;
		}
}

public metro_start()
{
	remove_task(TASK_HUD + 50);
	if (g_Metro > 0)
		set_task(60.0 / float(g_Metro), "task_metro", TASK_HUD + 50, _, _, "b");
}

public task_metro()
{
	if (g_Person && is_user_connected(g_Person))
		client_cmd(g_Person, "spk buttons/blip1");
}

/* ============================================================================================
   Grenade actions
   ============================================================================================ */

stock do_rethrow(id, n)
{
	if (!brain_has() || !is_user_alive(id))
		return;
	g_RethrowAt[id] = get_gametime();
	if (ls_brain_now("ls_prac rethrow %d %d", id, n))
	{
		new v[64];
		get_cvar_string("ls_prac_ev", v, charsmax(v));
		if (containi(v, "rethrow ok") >= 0)
		{
			g_StRethrows[id]++;
			if (g_Lineup[id] >= 0 && g_Lineup[id] < g_NLineups)
				g_LuTries[id][g_Lineup[id]]++;
		}
		else
			client_print(id, print_chat, "%L", id, "PRAC_NO_THROW");
	}
}

stock do_back(id, n)
{
	if (!brain_has() || !is_user_alive(id))
		return;
	if (ls_brain_now("ls_prac back %d %d", id, n))
	{
		new v[64];
		get_cvar_string("ls_prac_ev", v, charsmax(v));
		if (containi(v, " duck") >= 0)
			client_print(id, print_center, "%L", id, "PRAC_HOW_DUCK");
		else if (containi(v, " jump") >= 0)
			client_print(id, print_center, "%L", id, "PRAC_HOW_JUMP");
		else if (containi(v, "none") >= 0)
			client_print(id, print_chat, "%L", id, "PRAC_NO_THROW");
	}
}

stock lineup_step(id, d)
{
	if (!g_NLineups)
	{
		client_print(id, print_chat, "%L", id, "PRAC_NO_LINEUPS");
		return;
	}
	new l = g_Lineup[id] < 0 ? 0 : (g_Lineup[id] + d + g_NLineups) % g_NLineups;
	lineup_go(id, l);
}

stock lineup_goto_id(id, lid)
{
	for (new l = 0; l < g_NLineups; l++)
		if (g_LuId[l] == lid)
		{
			lineup_go(id, l);
			return;
		}
	client_print(id, print_chat, "%L", id, "PRAC_NO_LINEUPS");
}

stock lineup_go(id, l)
{
	g_Lineup[id] = l;
	/* its doors first (a restart puts the player back here after: doors_now) */
	if (doors_for(id, l, true))
		return;
	if (brain_has() && is_user_alive(id))
	{
		ls_brain_now("ls_prac goto %d %d", id, g_LuId[l]);
		ls_brain_now("ls_prac mark %d %d", id, g_LuId[l]);
	}
	if (equal(g_LuHow[l], "jump"))
		client_print(id, print_chat, "%L", id, "PRAC_JUMPTHROW_ALIAS");
	else if (equal(g_LuHow[l], "duck"))
		client_print(id, print_center, "%L", id, "PRAC_HOW_DUCK");
}

/* who may write a throw into the map's plans: an admin, or on a listen server the host and the
   person the drill is for - never anyone else on the server (gm_tactics' rule) */
stock bool:may_save(id)
{
	if (get_user_flags(id) & ADMIN_CFG)
		return true;
	if (is_dedicated_server())
		return false;
	return id == 1 || id == g_Person;
}

stock do_save(id, const typed[])
{
	if (!brain_has())
		return;
	if (!may_save(id))
	{
		client_print(id, print_chat, "%L", id, "TAC_ADMINS");
		return;
	}
	/* the name is chat: nothing a console line minds (gm_tactics' clean), and quoted */
	new name[32], n = 0;
	for (new i = 0; typed[i] && n < charsmax(name); i++)
	{
		new c = typed[i];
		if ((c >= 0 && c < 32) || c == '"' || c == ';' || c == '\' || c == '%' || c == '$')
			continue;
		name[n++] = c;
	}
	name[n] = 0;
	trim(name);
	if (name[0])
		ls_brain_now("ls_plan savethrow %d ^"%s^"", id, name);
	else
		ls_brain_now("ls_plan savethrow %d", id);
	new v[96];
	get_cvar_string("ls_plan_ev", v, charsmax(v));
	if (containi(v, "savethrow ok") >= 0)
		client_print(id, print_chat, "%L", id, "PRAC_SAVED", v[contain(v, "savethrow ok") + 13]);
	else if (containi(v, "nonav") >= 0)
		client_print(id, print_chat, "%L", id, "PRAC_SAVE_NONAV");
	else if (containi(v, "flying") >= 0)
		client_print(id, print_chat, "%L", id, "PRAC_SAVE_FLYING");
	else if (containi(v, "taken") >= 0)
		client_print(id, print_chat, "%L", id, "PRAC_SAVE_TAKEN");
	else
		client_print(id, print_chat, "%L", id, "PRAC_SAVE_NONE");
}

/* "show me": a bot on your side walks to the lineup and throws it (one is added for grenade drills) */
stock do_show(id)
{
	new l = g_Lineup[id];
	if (l < 0 || l >= g_NLineups || !brain_has())
	{
		client_print(id, print_chat, "%L", id, "PRAC_NO_LINEUPS");
		return;
	}
	new team = get_user_team(id), best, Float:bd = 999999.0, Float:a[3], Float:b[3];
	pev(id, pev_origin, a);
	for (new i = 1; i <= 32; i++)
		if (is_user_alive(i) && is_user_bot(i) && get_user_team(i) == team && g_BotSpot[i] < 0)
		{
			pev(i, pev_origin, b);
			new Float:d = get_distance_f(a, b);
			if (d < bd)
			{
				bd = d;
				best = i;
			}
		}
	/* (none on your side: grenade drills' bots join the other side, bot_join_team, and the "show" bot it adds came over
	   to yours only when the game's team balance happened to put it there - on Condition Zero it never did (cz-pass Z-08).
	   The nearest bot not held on a spot comes over to your side for it) */
	if (!best && team >= 1 && team <= 2)
	{
		for (new i = 1; i <= 32; i++)
			if (is_user_alive(i) && is_user_bot(i) && g_BotSpot[i] < 0)
			{
				pev(i, pev_origin, b);
				new Float:d = get_distance_f(a, b);
				if (d < bd)
				{
					bd = d;
					best = i;
				}
			}
		if (best)
			cs_set_user_team(best, team == 1 ? CS_TEAM_T : CS_TEAM_CT);
	}
	if (!best)
	{
		client_print(id, print_chat, "%L", id, "PRAC_SHOW_NOBOT");
		return;
	}
	ls_brain_now("ls_prac show %d %d", best, g_LuId[l]);
	new name[32];
	get_user_name(best, name, charsmax(name));
	client_print(id, print_chat, "%L", id, "PRAC_SHOW_GO", name, g_LuName[l]);
}

/* ============================================================================================
   Menus, chat words, the app's prac_do
   ============================================================================================ */

public cmd_menu(id)
{
	show_menu_main(id);
	return PLUGIN_HANDLED;
}

/* gamemodes opens this for F3 in Practice (callfunc), with the Game menu as an item */
public prac_menu_open(id)
	show_menu_main(id);

stock onoff(id, on, out[], len)
	formatex(out, len, "%L", id, on ? "PRAC_ON" : "PRAC_OFF");

stock show_menu_main(id)
{
	new title[128], o[16];
	formatex(title, charsmax(title), "%L", id, "PRAC_MENU_TITLE", g_DrillName[0] ? g_DrillName : KIND_WORD[g_KindNow]);
	new m = menu_create(title, "menu_main_h");
	switch (g_KindNow)
	{
		case DK_GRENADES, DK_CUSTOM:
		{
			menu_additem(m, fmt("%L", id, "PRAC_M_RETHROW"), "rethrow");
			menu_additem(m, fmt("%L", id, "PRAC_M_BACK"), "back");
			if (g_NLineups)
			{
				menu_additem(m, fmt("%L", id, "PRAC_M_NEXT", g_Lineup[id] + 1, g_NLineups), "next");
				menu_additem(m, fmt("%L", id, "PRAC_M_PREV"), "prev");
			}
			menu_additem(m, fmt("%L", id, "PRAC_M_SAVE"), "save");
			onoff(id, g_Preview[id], o, charsmax(o));
			menu_additem(m, fmt("%L", id, "PRAC_M_PREVIEW", o), "preview");
			onoff(id, g_Trail[id], o, charsmax(o));
			menu_additem(m, fmt("%L", id, "PRAC_M_TRAIL", o), "trail");
			onoff(id, g_FlashChk[id], o, charsmax(o));
			menu_additem(m, fmt("%L", id, "PRAC_M_FLASHCHK", o), "flash");
			if (g_NLineups)
				menu_additem(m, fmt("%L", id, "PRAC_M_SHOW"), "show");
			menu_additem(m, fmt("%L", id, "PRAC_M_CLEAR"), "clear");
		}
		case DK_AIM:
		{
			menu_additem(m, fmt("%L", id, "PRAC_M_WEAPON"), "#weapons");
			menu_additem(m, fmt("%L", id, "PRAC_M_BOTS"), "#bots");
			menu_additem(m, fmt("%L", id, "PRAC_M_RANGE"), "#range");
			menu_additem(m, fmt("%L", id, "PRAC_M_CHALLENGE", g_ChallengeN), "challenge");
			menu_additem(m, fmt("%L", id, "PRAC_M_TARGETS"), "#targets");
			menu_additem(m, fmt("%L", id, "PRAC_M_SHOOTING"), "#shooting");
			menu_additem(m, fmt("%L", id, "PRAC_M_RESET"), "reset");
		}
		case DK_TARGETS:
		{
			menu_additem(m, fmt("%L", id, "PRAC_M_TARGETS"), "#targets");
			menu_additem(m, fmt("%L", id, "PRAC_M_WEAPON"), "#weapons");
			menu_additem(m, fmt("%L", id, "PRAC_M_SHOOTING"), "#shooting");
			menu_additem(m, fmt("%L", id, "PRAC_M_STOP"), "stop");
		}
		case DK_PREFIRE:
		{
			menu_additem(m, fmt("%L", id, "PRAC_M_RESTART"), "reset");
			menu_additem(m, fmt("%L", id, "PRAC_M_SKIP"), "skip");
			onoff(id, g_AimFight == 1, o, charsmax(o));
			menu_additem(m, fmt("%L", id, "PRAC_M_FIGHT", o), "fight");
			menu_additem(m, fmt("%L", id, "PRAC_M_WEAPON"), "#weapons");
		}
		case DK_RETAKE, DK_EXECUTE:
			menu_additem(m, fmt("%L", id, "PRAC_M_NEXTROUND"), "reset");
		case DK_DM:
		{
			menu_additem(m, fmt("%L", id, "PRAC_M_WEAPON"), "#weapons");
			onoff(id, g_RuHsOnly, o, charsmax(o));
			menu_additem(m, fmt("%L", id, "PRAC_M_HSONLY", o), "hs");
		}
	}
	onoff(id, g_Noclip[id], o, charsmax(o));
	menu_additem(m, fmt("%L", id, "PRAC_M_NOCLIP", o), "noclip");
	onoff(id, g_God[id], o, charsmax(o));
	menu_additem(m, fmt("%L", id, "PRAC_M_GOD", o), "god");
	menu_additem(m, fmt("%L", id, "PRAC_M_BUILDER"), "#builder");
	menu_additem(m, fmt("%L", id, "PRAC_M_END"), "end");
	menu_additem(m, fmt("%L", id, "PRAC_M_GAMEMENU"), "#gamemenu");
	menu_setprop(m, MPROP_EXITNAME, fmt("%L", id, "PRAC_M_CLOSE"));
	menu_display(id, m);
}

public menu_main_h(id, m, item)
{
	if (item == MENU_EXIT)
	{
		menu_destroy(m);
		return PLUGIN_HANDLED;
	}
	new info[24], acc, cb;
	menu_item_getinfo(m, item, acc, info, charsmax(info), _, _, cb);
	menu_destroy(m);
	if (equal(info, "#gamemenu"))
	{
		if (callfunc_begin("show_main_public", "gamemodes.amxx") == 1)
		{
			callfunc_push_int(id);
			callfunc_end();
		}
		return PLUGIN_HANDLED;
	}
	if (equal(info, "#weapons"))
		show_menu_weapons(id);
	else if (equal(info, "#bots"))
		show_menu_bots(id);
	else if (equal(info, "#range"))
		show_menu_range(id);
	else if (equal(info, "#targets"))
		show_menu_targets(id);
	else if (equal(info, "#shooting"))
		show_menu_shooting(id);
	else if (equal(info, "#builder"))
		show_menu_builder(id);
	else
	{
		do_action(id, info);
		if (!equal(info, "end"))
			show_menu_main(id);
	}
	return PLUGIN_HANDLED;
}

stock show_menu_weapons(id)
{
	new m = menu_create(fmt("%L", id, "PRAC_M_WEAPON"), "menu_sub_h");
	new const W[][] = { "ak47", "m4a1", "famas", "galil", "aug", "sg552", "awp", "scout", "deagle", "usp", "glock18",
		"p228", "fiveseven", "elite", "mp5navy", "ump45", "p90", "tmp", "mac10", "m3", "xm1014", "m249", "g3sg1", "sg550" };
	new const N[][] = { "AK-47", "M4A1", "FAMAS", "Galil", "AUG", "SG-552", "AWP", "Scout", "Desert Eagle", "USP", "Glock",
		"P228", "Five-SeveN", "Dual Elites", "MP5", "UMP-45", "P90", "TMP", "MAC-10", "M3", "XM1014", "M249", "G3SG1", "SG-550" };
	for (new i = 0; i < sizeof W; i++)
		menu_additem(m, N[i], fmt("weapon %s", W[i]));
	menu_display(id, m);
}

stock show_menu_bots(id)
{
	new m = menu_create(fmt("%L", id, "PRAC_M_BOTS"), "menu_sub_h"), o[16];
	menu_additem(m, fmt("%L", id, "PRAC_M_BOTS_MORE", get_cvar_num("bot_quota")), "bots_more");
	menu_additem(m, fmt("%L", id, "PRAC_M_BOTS_LESS"), "bots_less");
	new w[32];
	if (g_AimMove < 0)
		copy(w, charsmax(w), "-");
	else
		formatex(w, charsmax(w), "%L", id, MOVE_KEY[g_AimMove]);
	menu_additem(m, fmt("%L", id, "PRAC_M_MOVE", w), fmt("move %s", MOVE_WORD[(g_AimMove + 1) % sizeof MOVE_WORD]));
	menu_additem(m, fmt("%L", id, "PRAC_M_SPEED", g_AimSpeed), fmt("speed %d", next_speed_index()));
	menu_additem(m, fmt("%L", id, "PRAC_M_PATTERN", g_AimPattern), "pattern");
	onoff(id, g_AimJump, o, charsmax(o));
	menu_additem(m, fmt("%L", id, "PRAC_M_JUMP", o), "jump");
	onoff(id, g_AimCrouch, o, charsmax(o));
	menu_additem(m, fmt("%L", id, "PRAC_M_CROUCH", o), "crouch");
	formatex(w, charsmax(w), "%L", id, LOOK_KEY[g_AimLook]);
	menu_additem(m, fmt("%L", id, "PRAC_M_LOOK", w), "look");
	menu_additem(m, fmt("%L", id, g_AimArmor == 2 ? "PRAC_M_ARMOR_HELMET" : g_AimArmor == 1 ? "PRAC_M_ARMOR_KEVLAR" : "PRAC_M_ARMOR_NONE"), "armor");
	onoff(id, g_AimFight == 1, o, charsmax(o));
	menu_additem(m, fmt("%L", id, "PRAC_M_FIGHT", o), "fight");
	onoff(id, g_RuHsOnly, o, charsmax(o));
	menu_additem(m, fmt("%L", id, "PRAC_M_HSONLY", o), "hs");
	onoff(id, g_RuRespawn <= 0.2, o, charsmax(o));
	menu_additem(m, fmt("%L", id, "PRAC_M_FASTRESP", o), "respawn_fast");
	onoff(id, g_AimRegen, o, charsmax(o));
	menu_additem(m, fmt("%L", id, "PRAC_M_REGEN", o), "regen");
	menu_display(id, m);
}

stock next_speed_index()
{
	for (new i = 0; i < sizeof SPEEDS; i++)
		if (SPEEDS[i] == g_AimSpeed)
			return (i + 1) % sizeof SPEEDS;
	return 0;
}

stock show_menu_range(id)
{
	new m = menu_create(fmt("%L", id, "PRAC_M_RANGE"), "menu_sub_h");
	new const SN[][] = { "", "PRAC_SIDE_N", "PRAC_SIDE_E", "PRAC_SIDE_S", "PRAC_SIDE_W" };	/* N E S W in the reader's language */
	new const SW[][] = { "", "n", "e", "s", "w" };
	new side[16];
	for (new s = 1; s <= 4; s++)
	{
		formatex(side, charsmax(side), "%L", id, SN[s]);
		menu_additem(m, fmt("%L", id, "PRAC_M_RANGE_SIDE", side, g_SideRange[s]), fmt("range %s %d", SW[s], (g_SideRange[s] + 1) % 6));
	}
	new o[16];
	onoff(id, g_SideRange[5] > 0, o, charsmax(o));
	menu_additem(m, fmt("%L", id, "PRAC_M_RANGE_LANE", o), fmt("range lane %d", g_SideRange[5] ? 0 : 5));
	onoff(id, g_SideRange[6] > 0, o, charsmax(o));
	menu_additem(m, fmt("%L", id, "PRAC_M_RANGE_LONG", o), fmt("range long %d", g_SideRange[6] ? 0 : 5));
	onoff(id, g_SideRange[7] > 0, o, charsmax(o));
	menu_additem(m, fmt("%L", id, "PRAC_M_RANGE_WALL", o), fmt("range wall %d", g_SideRange[7] ? 0 : 5));
	onoff(id, g_SideRange[8] > 0, o, charsmax(o));
	menu_additem(m, fmt("%L", id, "PRAC_M_RANGE_PEEK", o), fmt("range peek %d", g_SideRange[8] ? 0 : 5));
	if (g_AimOneSide)
		formatex(side, charsmax(side), "%L", id, SN[g_AimOneSide]);
	else
		copy(side, charsmax(side), "-");
	menu_additem(m, fmt("%L", id, "PRAC_M_ONESIDE", side), "oneside");
	menu_additem(m, fmt("%L", id, "PRAC_M_LIGHT", g_Light), "light");
	menu_additem(m, fmt("%L", id, "PRAC_M_METRO", g_Metro), fmt("metronome %d", g_Metro >= 180 ? 0 : g_Metro + 30));
	menu_display(id, m);
}

stock show_menu_builder(id)
{
	new m = menu_create(fmt("%L", id, "PRAC_M_BUILDER"), "menu_sub_h");
	menu_additem(m, fmt("%L", id, "PRAC_M_PLACE_BOT", "CT"), "place_bot ct");
	menu_additem(m, fmt("%L", id, "PRAC_M_PLACE_BOT", "T"), "place_bot t");
	menu_additem(m, fmt("%L", id, "PRAC_M_PLACE_SPAWN", "T"), "place_spawn t");
	menu_additem(m, fmt("%L", id, "PRAC_M_PLACE_SPAWN", "CT"), "place_spawn ct");
	menu_additem(m, fmt("%L", id, "PRAC_M_PLACE_PLANT", "A"), "place_plant a");
	menu_additem(m, fmt("%L", id, "PRAC_M_PLACE_PLANT", "B"), "place_plant b");
	menu_additem(m, fmt("%L", id, "PRAC_M_PLACE_CLEAR"), "place_clear");
	menu_display(id, m);
}

stock show_menu_shooting(id)
{
	new m = menu_create(fmt("%L", id, "PRAC_M_SHOOTING"), "menu_sub_h"), o[16];
	onoff(id, g_Tap, o, charsmax(o));
	menu_additem(m, fmt("%L", id, "PRAC_M_TAP", o), "tap");
	onoff(id, g_NoSpread, o, charsmax(o));
	menu_additem(m, fmt("%L", id, "PRAC_M_NOSPREAD", o), "nospread");
	onoff(id, g_PenInfo, o, charsmax(o));
	menu_additem(m, fmt("%L", id, "PRAC_M_PEN", o), "pen");
	onoff(id, g_NoReload, o, charsmax(o));
	menu_additem(m, fmt("%L", id, "PRAC_M_NORELOAD", o), "reload");
	onoff(id, g_RefillHp, o, charsmax(o));
	menu_additem(m, fmt("%L", id, "PRAC_M_REFILL", o), "refill");
	menu_display(id, m);
}

public menu_sub_h(id, m, item)
{
	if (item == MENU_EXIT)
	{
		menu_destroy(m);
		show_menu_main(id);
		return PLUGIN_HANDLED;
	}
	new info[48], acc, cb;
	menu_item_getinfo(m, item, acc, info, charsmax(info), _, _, cb);
	menu_destroy(m);
	do_action(id, info);
	/* back to the same submenu */
	if (containi(info, "weapon") == 0)
		return PLUGIN_HANDLED;
	if (containi(info, "range") == 0 || equal(info, "oneside") || equal(info, "light") || containi(info, "metronome") == 0)
		show_menu_range(id);
	else if (equal(info, "tap") || equal(info, "nospread") || equal(info, "pen") || equal(info, "reload") || equal(info, "refill"))
		show_menu_shooting(id);
	else if (containi(info, "targets") == 0)
		return PLUGIN_HANDLED;
	else if (containi(info, "place_") == 0)
		show_menu_builder(id);
	else
		show_menu_bots(id);
	return PLUGIN_HANDLED;
}

/* chat words: .rethrow .back .next .prev .save <name> .clear .noclip .god .reset .preview .trail .flash .show
   (also with / for people used to that) */
public cmd_say(id)
{
	if (!get_pcvar_num(g_pOn))
		return PLUGIN_CONTINUE;
	new text[96];
	read_args(text, charsmax(text));
	remove_quotes(text);
	trim(text);
	if (text[0] != '.' && text[0] != '/')
		return PLUGIN_CONTINUE;
	new w[24], arg[64];
	strtok2(text[1], w, charsmax(w), arg, charsmax(arg), ' ', TRIM_FULL);
	strtolower(w);
	static const WORDS[][] = { "rethrow", "rt", "back", "next", "prev", "save", "clear", "noclip", "god", "reset", "r", "restart",
		"preview", "trail", "flash", "show", "skip", "menu", "bots", "challenge", "light", "metronome", "tap", "nospread", "range", "level",
		"targets", "stop", "end", "place_bot", "place_spawn", "place_plant", "place_clear" };
	for (new i = 0; i < sizeof WORDS; i++)
		if (equal(w, WORDS[i]))
		{
			new full[96];
			formatex(full, charsmax(full), "%s %s", w, arg);
			trim(full);
			do_action(id, full);
			return PLUGIN_HANDLED;
		}
	return PLUGIN_CONTINUE;
}

/* the app: prac_do <action> [args] for the person running the drill (or prac_do #<userid> <action> ...) */
public srv_do()
{
	new args[128];
	read_args(args, charsmax(args));
	remove_quotes(args);
	trim(args);
	new id = g_Person;
	if (args[0] == '#')
	{
		new u[12], rest[128];
		strtok2(args[1], u, charsmax(u), rest, charsmax(rest), ' ', TRIM_FULL);
		id = find_player("k", str_to_num(u));
		copy(args, charsmax(args), rest);
	}
	if (equal(args, "drill"))
	{
		/* the app wrote a new drill.ini: load it now */
		load_drill();
		apply_drill();
		server_print("prac_do ok drill %s", g_DrillId);
		return PLUGIN_HANDLED;
	}
	if (!id || !is_user_connected(id))
	{
		server_print("prac_do noplayer");
		return PLUGIN_HANDLED;
	}
	server_print(do_action(id, args) ? "prac_do ok" : "prac_do unknown");
	return PLUGIN_HANDLED;
}

stock end_drill(id)
{
	save_session(id, false);
	client_print(id, print_chat, "%L", id, "PRAC_SAVED_SESSION", g_SesActWin[id] * 30 / 60);
}

/* ============================================================================================
   HUD
   ============================================================================================ */

new g_HudSync;

public task_hud()
{
	if (!g_HudSync)
		g_HudSync = CreateHudSyncObj();
	for (new id = 1; id <= 32; id++)
	{
		if (!is_user_alive(id) || is_user_bot(id))
			continue;
		static line[384];
		line[0] = 0;
		switch (g_KindNow)
		{
			case DK_GRENADES:
			{
				new l = g_Lineup[id];
				if (l >= 0 && l < g_NLineups)
				{
					new how[32];
					formatex(how, charsmax(how), "%L", id, equal(g_LuHow[l], "jump") ? "PRAC_HOW_JUMP_S" : equal(g_LuHow[l], "duck") ? "PRAC_HOW_DUCK_S" : equal(g_LuHow[l], "run") ? "PRAC_HOW_RUN_S" : "PRAC_HOW_STAND_S");
					formatex(line, charsmax(line), "%s^n%s%s%s^n%L", g_LuName[l], how, g_LuTip[l][0] ? " - " : "", g_LuTip[l],
						id, g_LuN[l] ? "PRAC_HUD_LU_ERA" : "PRAC_HUD_LU", g_LuLanded[id][l], g_LuTries[id][l], g_LuN[l]);
				}
			}
			case DK_PREFIRE:
			{
				new s = g_Step < g_RouteN ? g_Route[g_Step] : -1;
				new Float:t = g_RouteGo ? get_gametime() - g_RouteStart : 0.0;
				new react = ArraySize(g_React[id]) ? ArrayGetCell(g_React[id], ArraySize(g_React[id]) - 1) : 0;
				formatex(line, charsmax(line), "%L", id, "PRAC_HUD_PREFIRE", g_DrillName, min(g_Step + 1, g_RouteN), g_RouteN,
					s >= 0 && g_SpName[s][0] ? g_SpName[s] : "-", t, float(react) / 1000.0, g_StHs[id], g_StKills[id]);
			}
			case DK_AIM, DK_DM, DK_TARGETS:
			{
				new secs = g_SesStart[id] ? get_systime() - g_SesStart[id] : 0;
				new kpm = secs > 0 ? g_StKills[id] * 60 / max(secs, 1) : 0;
				formatex(line, charsmax(line), "%L", id, "PRAC_HUD_AIM", g_StKills[id], pct(g_StHs[id], g_StKills[id]),
					pct(g_StHits[id], g_StShots[id]), pct(g_StShots[id] - g_StMovingShots[id], g_StShots[id]), g_StTaps[id], g_StBursts[id], kpm, g_StScore[id]);
				if (g_KindNow == DK_TARGETS)
					targets_hud(id, line, charsmax(line));
				if (g_ChallengeN)
					format(line, charsmax(line), "%s^n%L", line, id, "PRAC_HUD_CHALLENGE", g_ChallengeKills, g_ChallengeN,
						g_ChallengeAt ? get_systime() - g_ChallengeAt : 0);
			}
			case DK_RETAKE:
			{
				new site[4];
				copy(site, charsmax(site), g_SiteNow == 2 ? "B" : "A");
				formatex(line, charsmax(line), "%L^n%L", id, "PRAC_HUD_RETAKE", site, g_RuCt, g_RuT, g_RoundNo, g_StWon[id], g_StLost[id],
					id, get_user_team(id) == 1 ? "PRAC_HUD_RETAKE_HOLD" : "PRAC_HUD_RETAKE_GO", site);
			}
			case DK_EXECUTE:
			{
				/* your part of the plan and where it is (gm_trail draws the way there on the floor) */
				new plan[48], part[48], place[48], side[4];
				copy(side, charsmax(side), g_PlanSide == 2 ? "CT" : "T");
				new t = trail_of(id, plan, charsmax(plan), part, charsmax(part), place, charsmax(place));
				if (!plan[0])
					copy(plan, charsmax(plan), g_Plan[0] ? g_Plan : g_DrillName);
				if (t == 1 && part[0] && place[0])
					formatex(line, charsmax(line), "%L", id, "PRAC_HUD_EXEC", plan, side, part, place, g_RoundNo, g_StWon[id], g_StLost[id]);
				else if (t == 1 && place[0])
					formatex(line, charsmax(line), "%L", id, "PRAC_HUD_EXEC_PLACE", plan, side, place, g_RoundNo, g_StWon[id], g_StLost[id]);
				else
					formatex(line, charsmax(line), "%L", id, t < 0 ? "PRAC_HUD_EXEC_NOTRAIL" : "PRAC_HUD_EXEC_NOPART", plan, side, g_RoundNo, g_StWon[id], g_StLost[id]);
			}
		}
		if (line[0])
		{
			set_hudmessage(255, 220, 120, 0.02, 0.22, 0, 0.0, 0.6, 0.0, 0.1, -1);
			ShowSyncHudMsg(id, g_HudSync, "%s", line);
		}
		/* bot regen / refills */
		if (g_AimRegen)
			for (new b = 1; b <= 32; b++)
				if (is_user_alive(b) && is_user_bot(b) && g_BotSpot[b] >= 0)
					set_pev(b, pev_health, 100.0);
	}
}

/* ============================================================================================
   The session file (the app's Practice page, Career off-nights)
   ============================================================================================ */

public task_save()
{
	for (new id = 1; id <= 32; id++)
		if (g_SesStart[id] && is_user_connected(id) && !is_user_bot(id))
			save_session(id, false);
}

stock json_str(const s[], out[], len)
{
	new j;
	for (new i = 0; s[i] && j < len - 2; i++)
	{
		if (s[i] == '"' || s[i] == '\')
			out[j++] = '\';
		if (s[i] >= 32)
			out[j++] = s[i];
	}
	out[j] = 0;
}

stock save_session(id, bool:final)
{
	if (!g_SesStart[id])
		return;
	new path[192], name[32], nj[64], map[32], dn[96];
	get_user_name(id, name, charsmax(name));
	json_str(name, nj, charsmax(nj));
	get_mapname(map, charsmax(map));
	json_str(g_DrillName, dn, charsmax(dn));
	new safe[32];
	copy(safe, charsmax(safe), name);
	for (new i = 0; safe[i]; i++)
		if (!isalnum(safe[i]))
			safe[i] = '_';
	formatex(path, charsmax(path), "%s/sessions/%d-%s.json", g_DataDir, g_SesStart[id], safe);
	new tmp[200];
	formatex(tmp, charsmax(tmp), "%s.part", path);
	new f = fopen(tmp, "wt");
	if (!f)
		return;
	fprintf(f, "{^"v^":1,^"drill^":^"%s^",^"name^":^"%s^",^"kind^":^"%s^",^"map^":^"%s^",^"player^":^"%s^",", g_DrillId, dn, KIND_WORD[g_Kind], map, nj);
	fprintf(f, "^"started^":%d,^"ended^":%d,^"final^":%s,^"active_secs^":%d,", g_SesStart[id], get_systime(), final ? "true" : "false", g_SesActWin[id] * 30);
	fprintf(f, "^"throws^":%d,^"rethrows^":%d,^"landed^":%d,^"kills^":%d,^"hs^":%d,^"shots^":%d,^"hits^":%d,^"deaths^":%d,",
		g_StThrows[id], g_StRethrows[id], g_StLanded[id], g_StKills[id], g_StHs[id], g_StShots[id], g_StHits[id], g_StDeaths[id]);
	fprintf(f, "^"steps^":%d,^"rounds^":%d,^"won^":%d,^"lost^":%d,^"wallbangs^":%d,^"taps^":%d,^"bursts^":%d,^"moving_shots^":%d,^"duck_shots^":%d,^"score^":%d,",
		g_StSteps[id], g_StRounds[id], g_StWon[id], g_StLost[id], g_StWallbangs[id], g_StTaps[id], g_StBursts[id], g_StMovingShots[id], g_StDuckShots[id], g_StScore[id]);
	fprintf(f, "^"challenge^":%d,^"score_rule^":^"%s^",^"goal^":%d,^"lineups^":[", g_ChallengeN, SCORE_WORD[g_RuScore], g_RuGoal);
	new first = 1;
	for (new l = 0; l < g_NLineups; l++)
		if (g_LuTries[id][l])
		{
			fprintf(f, "%s{^"id^":%d,^"tries^":%d,^"landed^":%d,^"best^":%d}", first ? "" : ",", g_LuId[l], g_LuTries[id][l], g_LuLanded[id][l], g_LuBest[id][l]);
			first = 0;
		}
	fprintf(f, "],^"spots^":[");
	first = 1;
	for (new s = 0; s < g_NSpots; s++)
		if (g_SpDeaths[id][s] || g_SpBest[id][s] >= 0)
		{
			new sn[48];
			json_str(g_SpName[s], sn, charsmax(sn));
			fprintf(f, "%s{^"i^":%d,^"name^":^"%s^",^"deaths^":%d,^"best_ms^":%d,^"skipped^":%s}", first ? "" : ",", s, sn, g_SpDeaths[id][s], g_SpBest[id][s], g_SpSkipped[s] ? "true" : "false");
			first = 0;
		}
	fprintf(f, "],^"ttd_ms^":[");
	write_cells(f, g_Ttd[id]);
	fprintf(f, "],^"react_ms^":[");
	write_cells(f, g_React[id]);
	fprintf(f, "],^"runs_ms^":[");
	write_cells(f, g_Runs[id]);
	fprintf(f, "],^"lost_time_left^":[");
	write_cells(f, g_LostLeft[id]);
	fprintf(f, "],^"flashes^":[");
	new rec[40];
	for (new i = 0; i < ArraySize(g_Flashes[id]); i++)
	{
		ArrayGetString(g_Flashes[id], i, rec, charsmax(rec));
		new a[8], b[8];
		strtok2(rec, a, charsmax(a), b, charsmax(b), ':', TRIM_FULL);
		fprintf(f, "%s{^"who^":%d,^"tenths^":%d}", i ? "," : "", str_to_num(a), str_to_num(b));
	}
	fprintf(f, "]}^n");
	fclose(f);
	delete_file(path);
	rename_file(tmp, path, 1);
}

stock write_cells(f, Array:a)
{
	new n = min(ArraySize(a), 400);
	for (new i = 0; i < n; i++)
		fprintf(f, "%s%d", i ? "," : "", ArrayGetCell(a, i));
}

/* ============================================================================================
   Target drills (training_aim style, on the map's target wall or the wall in front of you)
   Modes: fast (static / linear / rotating), grid, intensive, reflex, burst, angles, sliding, tracking.
   Targets are small solid boxes with a sprite; a bullet that touches the box is a hit (the engine's
   own trace: what 1.6 really hits). Misses = shots fired at the drill that hit no target.
   ============================================================================================ */

#define MAX_TG 64
#define TASK_TG 7741000

enum { TM_FAST = 0, TM_GRID, TM_INTENSIVE, TM_REFLEX, TM_BURST, TM_ANGLES, TM_SLIDING, TM_TRACKING, TM_COUNT };
new const TM_WORD[TM_COUNT][] = { "fast", "grid", "intensive", "reflex", "burst", "angles", "sliding", "tracking" };
enum { TT_STATIC = 0, TT_LINEAR, TT_ROTATING, TT_ADAD, TT_EVASIVE };
new const TT_WORD[][] = { "static", "linear", "rotating", "adad", "evasive" };
new const TT_KEY[][] = { "PRAC_TT_STATIC", "PRAC_TT_LINEAR", "PRAC_TT_ROTATING", "PRAC_TT_ADAD", "PRAC_TT_EVASIVE" };	/* what the menus show */

new g_TgOn, g_TgMode, g_TgType, g_TgAmount = 50, g_TgSize = 8, g_TgHits2Kill = 1, g_TgSpeed = 200, g_TgLimit = 9;
new Float:g_TgDelay = 0.25, Float:g_TgDur = 1.5, Float:g_TgInterval = 0.6, g_TgTries = 10, g_TgTestSecs = 60, g_TgRing = 2, g_TgAngle;
new Float:g_TgWin = 0.25;
new g_TgEnt[MAX_TG], Float:g_TgU[MAX_TG], Float:g_TgV[MAX_TG], Float:g_TgDir[MAX_TG], Float:g_TgBorn[MAX_TG], Float:g_TgUntil[MAX_TG];
new g_TgHp[MAX_TG], Float:g_TgPhase[MAX_TG], g_TgLive;
new g_TgSpawned, g_TgHit, g_TgMiss, g_TgShotsAtStart, Float:g_TgStart, Float:g_TgNextAt, g_TgPlayer, g_TgDone;
new g_TgReflexState, Float:g_TgReflexAt, g_TgTry;
new Float:g_WC[3], Float:g_WR[3], Float:g_WN[3], Float:g_WW = 456.0, Float:g_WH = 216.0;

public targets_precache()
	precache_model("sprites/glow01.spr");

/* the wall: the map's prac_targetwall, else the wall in front of the person (or a plane 512 u ahead) */
stock bool:target_wall(id)
{
	new e = 0, v[32];
	if (comp_ok() && (e = ls_marker_find("prac_targetwall", 0)))
	{
		pev(e, pev_origin, g_WC);
		new Float:yaw = ls_marker_get(e, "yaw", v, charsmax(v)) ? str_to_float(v) : 0.0;
		g_WN[0] = floatcos(yaw, degrees); g_WN[1] = floatsin(yaw, degrees); g_WN[2] = 0.0;
		g_WW = ls_marker_get(e, "width", v, charsmax(v)) ? str_to_float(v) : 456.0;
		g_WH = ls_marker_get(e, "height", v, charsmax(v)) ? str_to_float(v) : 216.0;
	}
	else
	{
		new Float:eye[3], Float:vo[3], Float:ang[3], Float:fwd[3], Float:end[3];
		pev(id, pev_origin, eye);
		pev(id, pev_view_ofs, vo);
		eye[2] += vo[2];
		pev(id, pev_v_angle, ang);
		ang[0] = 0.0;
		engfunc(EngFunc_MakeVectors, ang);
		global_get(glb_v_forward, fwd);
		for (new k = 0; k < 3; k++)
			end[k] = eye[k] + fwd[k] * 1024.0;
		new tr = create_tr2();
		engfunc(EngFunc_TraceLine, eye, end, IGNORE_MONSTERS, id, tr);
		new Float:frac, Float:hit[3], Float:nrm[3];
		get_tr2(tr, TR_flFraction, frac);
		get_tr2(tr, TR_vecEndPos, hit);
		get_tr2(tr, TR_vecPlaneNormal, nrm);
		free_tr2(tr);
		if (frac < 1.0 && frac * 1024.0 > 128.0)
		{
			g_WC = hit;
			g_WN = nrm;
			g_WN[2] = 0.0;
		}
		else
		{
			for (new k = 0; k < 3; k++)
			{
				g_WC[k] = eye[k] + fwd[k] * 512.0;
				g_WN[k] = -fwd[k];
			}
		}
		g_WC[2] = eye[2];
		g_WW = 456.0;
		g_WH = 216.0;
	}
	new Float:len = floatsqroot(g_WN[0] * g_WN[0] + g_WN[1] * g_WN[1]);
	if (len < 0.01)
		return false;
	g_WN[0] /= len; g_WN[1] /= len;
	/* right along the wall, seen from the front */
	g_WR[0] = g_WN[1]; g_WR[1] = -g_WN[0]; g_WR[2] = 0.0;
	return true;
}

stock tg_pos(Float:u, Float:v, Float:out[3])
{
	for (new k = 0; k < 2; k++)
		out[k] = g_WC[k] + g_WR[k] * u + g_WN[k] * 3.0;
	out[2] = g_WC[2] + v;
}

stock targets_start(id, const what[])
{
	if (what[0])
	{
		new w[16], rest[16];
		strtok2(what, w, charsmax(w), rest, charsmax(rest), ' ', TRIM_FULL);
		new m = word_index(w, TM_WORD, TM_COUNT, -1);
		if (m >= 0)
			g_TgMode = m;
		else if (equal(w, "type"))
			g_TgType = word_index(rest, TT_WORD, sizeof TT_WORD, (g_TgType + 1) % sizeof TT_WORD);
		else if (equal(w, "amount"))
			g_TgAmount = clamp(str_to_num(rest), 1, 999);
		else if (equal(w, "size"))
			g_TgSize = equal(rest, "head") ? -1 : clamp(str_to_num(rest), 2, 32);
		else if (equal(w, "delay"))
			g_TgDelay = floatclamp(str_to_float(rest), 0.0, 2.0);
		else if (equal(w, "duration"))
			g_TgDur = floatclamp(str_to_float(rest), 0.0, 10.0);
		else if (equal(w, "speed"))
			g_TgSpeed = clamp(str_to_num(rest), 50, 1000);
		else if (equal(w, "hits"))
			g_TgHits2Kill = clamp(str_to_num(rest), 1, 10);
		else if (equal(w, "limit"))
			g_TgLimit = clamp(str_to_num(rest), 3, 50);
		else if (equal(w, "interval"))
			g_TgInterval = floatclamp(str_to_float(rest), 0.2, 1.5);
		else if (equal(w, "window"))
			g_TgWin = floatclamp(str_to_float(rest), 0.15, 0.34);
		else if (equal(w, "tries"))
			g_TgTries = clamp(str_to_num(rest), 5, 50);
		else if (equal(w, "time"))
			g_TgTestSecs = clamp(str_to_num(rest), 30, 120);
		else if (equal(w, "ring"))
			g_TgRing = clamp(str_to_num(rest), 1, 4);
		else if (equal(w, "angle"))
			g_TgAngle = clamp(str_to_num(rest), 0, 3);
		if (m < 0 && !equal(w, "go"))
		{
			show_menu_targets(id);
			return;
		}
	}
	if (!is_user_alive(id) || !target_wall(id))
		return;
	targets_clear();
	g_TgOn = 1;
	g_TgDone = 0;
	g_TgPlayer = id;
	g_TgSpawned = g_TgHit = g_TgMiss = g_TgTry = 0;
	g_TgShotsAtStart = g_StShots[id];
	g_TgStart = get_gametime();
	g_TgNextAt = g_TgStart + 1.0;
	g_TgReflexState = 0;
	g_KindNow = DK_TARGETS;
	client_print(id, print_chat, "%L", id, "PRAC_TG_START", TM_WORD[g_TgMode]);
	remove_task(TASK_TG);
	set_task(0.02, "task_targets", TASK_TG, _, _, "b");
	act(id);
}

stock targets_stop(id, bool:say)
{
	if (!g_TgOn)
		return;
	g_TgOn = 0;
	remove_task(TASK_TG);
	targets_clear();
	if (say && is_user_connected(id))
		targets_result(id);
	if (g_Kind != DK_TARGETS)
		g_KindNow = g_Kind;
}

stock targets_clear()
{
	for (new t = 0; t < MAX_TG; t++)
		if (g_TgEnt[t])
		{
			if (pev_valid(g_TgEnt[t]))
				engfunc(EngFunc_RemoveEntity, g_TgEnt[t]);
			g_TgEnt[t] = 0;
		}
	g_TgLive = 0;
}

stock tg_spawn(Float:u, Float:v, Float:dir, r, g, b)
{
	new t = -1;
	for (new k = 0; k < MAX_TG; k++)
		if (!g_TgEnt[k])
		{
			t = k;
			break;
		}
	if (t < 0)
		return -1;
	new e = engfunc(EngFunc_CreateNamedEntity, engfunc(EngFunc_AllocString, "info_target"));
	if (!e)
		return -1;
	set_pev(e, pev_classname, "prac_target");
	engfunc(EngFunc_SetModel, e, "sprites/glow01.spr");
	new Float:half = g_TgSize < 0 ? 5.0 : float(g_TgSize);
	new Float:mins[3], Float:maxs[3];
	mins[0] = mins[1] = mins[2] = -half;
	maxs[0] = maxs[1] = maxs[2] = half;
	engfunc(EngFunc_SetSize, e, mins, maxs);
	set_pev(e, pev_solid, SOLID_BBOX);
	set_pev(e, pev_movetype, MOVETYPE_FLY);
	set_pev(e, pev_takedamage, DAMAGE_YES);
	set_pev(e, pev_health, 100000.0);
	set_pev(e, pev_rendermode, kRenderTransAdd);
	set_pev(e, pev_renderamt, 255.0);
	new Float:col[3];
	col[0] = float(r); col[1] = float(g); col[2] = float(b);
	set_pev(e, pev_rendercolor, col);
	set_pev(e, pev_scale, (half * 2.0) / 32.0);
	new Float:o[3];
	tg_pos(u, v, o);
	engfunc(EngFunc_SetOrigin, e, o);
	g_TgEnt[t] = e;
	g_TgU[t] = u;
	g_TgV[t] = v;
	g_TgDir[t] = dir;
	g_TgBorn[t] = get_gametime();
	g_TgUntil[t] = g_TgDur > 0.0 && g_TgMode != TM_REFLEX && g_TgMode != TM_BURST && g_TgMode != TM_TRACKING ? get_gametime() + g_TgDur : 0.0;
	g_TgHp[t] = g_TgHits2Kill;
	g_TgPhase[t] = random_float(0.0, 360.0);
	g_TgLive++;
	g_TgSpawned++;
	return t;
}

stock tg_kill(t, bool:hit)
{
	if (!g_TgEnt[t])
		return;
	if (pev_valid(g_TgEnt[t]))
		engfunc(EngFunc_RemoveEntity, g_TgEnt[t]);
	g_TgEnt[t] = 0;
	g_TgLive--;
	if (hit)
		g_TgHit++;
}

public ham_target_hit(ent, attacker, Float:dmg, Float:dir[3], tr, bits)
{
	new cls[16];
	pev(ent, pev_classname, cls, charsmax(cls));
	if (!equal(cls, "prac_target") || !g_TgOn || attacker != g_TgPlayer)
		return HAM_IGNORED;
	new t = -1;
	for (new k = 0; k < MAX_TG; k++)
		if (g_TgEnt[k] == ent)
			t = k;
	if (t < 0)
		return HAM_SUPERCEDE;
	new Float:now = get_gametime();
	g_StHits[attacker]++;
	g_BurstHits[attacker]++;
	switch (g_TgMode)
	{
		case TM_REFLEX:
		{
			if (g_TgReflexState == 1 && now - g_TgReflexAt <= g_TgWin)
			{
				ArrayPushCell(g_React[attacker], floatround((now - g_TgReflexAt) * 1000.0));
				g_TgHit++;
				client_print(attacker, print_center, "%L", attacker, "PRAC_TG_REFLEX_OK", floatround((now - g_TgReflexAt) * 1000.0));
			}
			else
			{
				g_TgMiss++;
				client_print(attacker, print_center, "%L", attacker, g_TgReflexState == 1 ? "PRAC_TG_REFLEX_LATE" : "PRAC_TG_REFLEX_EARLY");
			}
			tg_kill(t, false);
			g_TgTry++;
			g_TgReflexState = 0;
			g_TgNextAt = now + 1.0;
		}
		case TM_BURST, TM_TRACKING:
			g_TgHit++;
		default:
		{
			if (--g_TgHp[t] <= 0)
			{
				ArrayPushCell(g_Ttd[attacker], floatround((now - g_TgBorn[t]) * 1000.0));
				tg_kill(t, true);
				g_StSteps[attacker]++;
				if (g_TgMode == TM_ANGLES || g_TgMode == TM_SLIDING)
					g_TgNextAt = now;
			}
		}
	}
	act(attacker);
	return HAM_SUPERCEDE;
}

public task_targets()
{
	new id = g_TgPlayer;
	if (!g_TgOn || !is_user_alive(id))
	{
		targets_stop(id, false);
		return;
	}
	new Float:now = get_gametime();
	new Float:hw = g_WW / 2.0 - 16.0, Float:hh = g_WH / 2.0 - 16.0;
	/* moving targets */
	for (new t = 0; t < MAX_TG; t++)
	{
		if (!g_TgEnt[t])
			continue;
		if (g_TgUntil[t] > 0.0 && now >= g_TgUntil[t])
		{
			tg_kill(t, false);
			g_TgMiss++;
			continue;
		}
		new type = g_TgMode == TM_TRACKING ? max(g_TgType, TT_ADAD) : g_TgType;
		if (type == TT_STATIC || g_TgMode == TM_REFLEX || g_TgMode == TM_ANGLES || g_TgMode == TM_SLIDING || g_TgMode == TM_GRID)
			continue;
		new Float:dt = 0.02, Float:sp = float(g_TgSpeed);
		switch (type)
		{
			case TT_LINEAR:
			{
				g_TgU[t] += g_TgDir[t] * sp * dt;
				if (floatabs(g_TgU[t]) > hw)
					g_TgDir[t] = -g_TgDir[t];
			}
			case TT_ROTATING:
			{
				g_TgPhase[t] += float(g_TgSpeed) * dt;
				new Float:rad = 48.0;
				g_TgU[t] += floatcos(g_TgPhase[t], degrees) * rad * dt * 4.0;
				g_TgV[t] += floatsin(g_TgPhase[t], degrees) * rad * dt * 4.0;
			}
			case TT_ADAD:
			{
				/* human-like strafes: 0.2-0.6 s one way, sometimes a stop */
				if (now > g_TgPhase[t] / 1000.0 + g_TgBorn[t] || g_TgPhase[t] > 360.0)
				{
					g_TgDir[t] = random(5) ? (g_TgDir[t] > 0.0 ? -1.0 : 1.0) : 0.0;
					g_TgPhase[t] = (now - g_TgBorn[t]) * 1000.0 + random_float(200.0, 600.0);
				}
				g_TgU[t] += g_TgDir[t] * sp * dt;
			}
			case TT_EVASIVE:
			{
				if (random(20) == 0)
					g_TgDir[t] = random_float(-1.0, 1.0);
				g_TgU[t] += g_TgDir[t] * sp * dt;
				g_TgV[t] += floatsin(now * 3.0 + g_TgPhase[t], radian) * sp * 0.3 * dt;
			}
		}
		g_TgU[t] = floatclamp(g_TgU[t], -hw, hw);
		g_TgV[t] = floatclamp(g_TgV[t], -hh, hh);
		if (floatabs(g_TgU[t]) >= hw)
			g_TgDir[t] = -g_TgDir[t];
		new Float:o[3];
		tg_pos(g_TgU[t], g_TgV[t], o);
		engfunc(EngFunc_SetOrigin, g_TgEnt[t], o);
	}
	/* spawning by mode */
	switch (g_TgMode)
	{
		case TM_FAST, TM_GRID:
		{
			if (!g_TgLive && now >= g_TgNextAt && g_TgSpawned < g_TgAmount)
			{
				new Float:u, Float:v;
				if (g_TgMode == TM_GRID)
				{
					/* 20 x 10 cells, 24 u apart */
					u = float(random(20) - 10) * 24.0 + 12.0;
					v = float(random(10) - 5) * 24.0 + 12.0;
				}
				else
				{
					u = random_float(-hw, hw);
					v = random_float(-hh, hh);
				}
				tg_spawn(u, v, random(2) ? 1.0 : -1.0, 255, 80, 60);
				g_TgNextAt = 0.0;
			}
			if (!g_TgLive && g_TgNextAt == 0.0)
				g_TgNextAt = now + (g_TgDelay < 0.0 ? random_float(0.0, 2.0) : g_TgDelay);
			if (g_TgSpawned >= g_TgAmount && !g_TgLive)
				targets_finish(id);
		}
		case TM_INTENSIVE:
		{
			if (now >= g_TgNextAt)
			{
				tg_spawn(random_float(-hw, hw), random_float(-hh, hh), 1.0, 255, 160, 40);
				g_TgNextAt = now + g_TgInterval;
			}
			if (g_TgLive > g_TgLimit)
				targets_finish(id);
		}
		case TM_REFLEX:
		{
			if (g_TgTry >= g_TgTries)
				targets_finish(id);
			else if (g_TgReflexState == 0 && !g_TgLive && now >= g_TgNextAt)
			{
				new old = g_TgSize;
				g_TgSize = 24;
				tg_spawn(0.0, 0.0, 0.0, 200, 60, 60);
				g_TgSize = old;
				g_TgReflexState = 2; /* waiting */
				g_TgReflexAt = now + random_float(2.0, 6.0);
			}
			else if (g_TgReflexState == 2 && now >= g_TgReflexAt)
			{
				for (new t = 0; t < MAX_TG; t++)
					if (g_TgEnt[t])
						set_pev(g_TgEnt[t], pev_rendercolor, Float:{ 60.0, 120.0, 255.0 });
				g_TgReflexState = 1;
				g_TgReflexAt = now;
			}
			else if (g_TgReflexState == 1 && now - g_TgReflexAt > g_TgWin)
			{
				/* too slow: a try gone */
				targets_clear();
				g_TgMiss++;
				g_TgTry++;
				g_TgReflexState = 0;
				g_TgNextAt = now + 1.0;
				client_print(id, print_center, "%L", id, "PRAC_TG_REFLEX_LATE");
			}
		}
		case TM_BURST, TM_TRACKING:
		{
			if (!g_TgLive)
				tg_spawn(0.0, 0.0, 1.0, 255, 80, 60);
			if (g_StShots[id] - g_TgShotsAtStart >= g_TgAmount)
				targets_finish(id);
		}
		case TM_ANGLES, TM_SLIDING:
		{
			if (now - g_TgStart >= float(g_TgTestSecs))
				targets_finish(id);
			else if (!g_TgLive && now >= g_TgNextAt)
			{
				/* center, then out at the ring's distance along X, Y, 45 or 15-degree steps, then center... */
				new Float:ring = 54.0 + 64.0 * float(g_TgRing - 1);
				if (g_TgMode == TM_SLIDING)
				{
					g_TgPhase[0] = -g_TgPhase[0];
					tg_spawn(g_TgPhase[0] >= 0.0 ? ring : -ring, 0.0, 0.0, 255, 80, 60);
				}
				else if (g_TgSpawned % 2 == 0)
					tg_spawn(0.0, 0.0, 0.0, 255, 220, 80);
				else
				{
					new Float:a;
					switch (g_TgAngle)
					{
						case 0: a = random(2) ? 0.0 : 180.0;
						case 1: a = random(2) ? 90.0 : 270.0;
						case 2: a = 45.0 + 90.0 * float(random(4));
						default: a = 15.0 * float(random(24));
					}
					tg_spawn(floatcos(a, degrees) * ring, floatsin(a, degrees) * floatmin(ring, hh), 0.0, 255, 80, 60);
				}
			}
		}
	}
}

stock targets_finish(id)
{
	if (g_TgDone)
		return;
	g_TgDone = 1;
	targets_stop(id, true);
	save_session(id, false);
}

stock targets_result(id)
{
	new Float:secs = get_gametime() - g_TgStart;
	new shots = g_StShots[id] - g_TgShotsAtStart;
	new hits = g_TgHit;
	new avg = 0, n = ArraySize(g_Ttd[id]);
	if (n)
	{
		new sum, k = min(n, max(g_TgHit, 1));
		for (new i = n - k; i < n; i++)
			sum += ArrayGetCell(g_Ttd[id], i);
		avg = sum / max(k, 1);
	}
	switch (g_TgMode)
	{
		case TM_BURST, TM_TRACKING:
			client_print(id, print_chat, "%L", id, "PRAC_TG_RESULT_SPRAY", TM_WORD[g_TgMode], hits, shots, pct(hits, shots), g_StTaps[id], g_StBursts[id]);
		case TM_REFLEX:
			client_print(id, print_chat, "%L", id, "PRAC_TG_RESULT_REFLEX", g_TgHit, g_TgTries);
		default:
			client_print(id, print_chat, "%L", id, "PRAC_TG_RESULT", TM_WORD[g_TgMode], hits, g_TgSpawned, g_TgMiss, pct(hits, max(shots, 1)), avg, secs);
	}
}

stock targets_hud(id, line[], len)
{
	if (!g_TgOn)
		return;
	format(line, len, "%s^n%L", line, id, "PRAC_HUD_TARGETS", TM_WORD[g_TgMode], g_TgHit, max(g_StShots[id] - g_TgShotsAtStart - g_TgHit, 0) + (g_TgMode == TM_REFLEX ? 0 : g_TgMiss), g_TgSpawned);
}

stock show_menu_targets(id)
{
	new m = menu_create(fmt("%L", id, "PRAC_M_TARGETS"), "menu_tg_h");
	menu_additem(m, fmt("%L", id, "PRAC_M_TG_GO", TM_WORD[g_TgMode]), "go");
	menu_additem(m, fmt("%L", id, "PRAC_M_TG_MODE", TM_WORD[g_TgMode]), TM_WORD[(g_TgMode + 1) % TM_COUNT]);
	new tt[32];
	formatex(tt, charsmax(tt), "%L", id, TT_KEY[g_TgType]);
	menu_additem(m, fmt("%L", id, "PRAC_M_TG_TYPE", tt), "type");
	menu_additem(m, fmt("%L", id, "PRAC_M_TG_AMOUNT", g_TgAmount), fmt("amount %d", g_TgAmount >= 500 ? 25 : g_TgAmount < 100 ? g_TgAmount + 25 : g_TgAmount + 100));
	if (g_TgSize < 0)
		menu_additem(m, fmt("%L", id, "PRAC_M_TG_SIZE_HEAD"), "size 2");
	else
		menu_additem(m, fmt("%L", id, "PRAC_M_TG_SIZE", g_TgSize), g_TgSize >= 32 ? "size head" : fmt("size %d", g_TgSize < 8 ? g_TgSize + 1 : g_TgSize + 8));
	menu_additem(m, fmt("%L", id, "PRAC_M_TG_SPEED", g_TgSpeed), fmt("speed %d", g_TgSpeed >= 300 ? 150 : g_TgSpeed + 50));
	menu_additem(m, fmt("%L", id, "PRAC_M_TG_DELAY", g_TgDelay), fmt("delay %.2f", g_TgDelay >= 2.0 ? 0.0 : g_TgDelay + 0.25));
	menu_additem(m, fmt("%L", id, "PRAC_M_TG_DUR", g_TgDur), fmt("duration %.2f", g_TgDur >= 2.0 ? 0.25 : g_TgDur + 0.25));
	menu_additem(m, fmt("%L", id, "PRAC_M_TG_HITS", g_TgHits2Kill), fmt("hits %d", g_TgHits2Kill >= 10 ? 1 : g_TgHits2Kill + 1));
	menu_additem(m, fmt("%L", id, "PRAC_M_TG_LIMIT", g_TgLimit), fmt("limit %d", g_TgLimit >= 25 ? 3 : g_TgLimit + 2));
	menu_additem(m, fmt("%L", id, "PRAC_M_TG_RING", g_TgRing), fmt("ring %d", g_TgRing % 4 + 1));
	menu_additem(m, fmt("%L", id, "PRAC_M_TG_ANGLE", g_TgAngle), fmt("angle %d", (g_TgAngle + 1) % 4));
	menu_additem(m, fmt("%L", id, "PRAC_M_TG_TIME", g_TgTestSecs), fmt("time %d", g_TgTestSecs >= 120 ? 30 : g_TgTestSecs * 2));
	menu_additem(m, fmt("%L", id, "PRAC_M_TG_WINDOW", floatround(g_TgWin * 1000.0)), fmt("window %.2f", g_TgWin >= 0.33 ? 0.15 : g_TgWin + 0.03));
	menu_additem(m, fmt("%L", id, "PRAC_M_STOP"), "stop");
	menu_display(id, m);
}

public menu_tg_h(id, m, item)
{
	if (item == MENU_EXIT)
	{
		menu_destroy(m);
		return PLUGIN_HANDLED;
	}
	new info[32], acc, cb;
	menu_item_getinfo(m, item, acc, info, charsmax(info), _, _, cb);
	menu_destroy(m);
	if (equal(info, "stop"))
	{
		targets_stop(id, true);
		return PLUGIN_HANDLED;
	}
	if (equal(info, "go"))
	{
		targets_start(id, "go");
		return PLUGIN_HANDLED;
	}
	if (word_index(info, TM_WORD, TM_COUNT, -1) >= 0)
	{
		g_TgMode = word_index(info, TM_WORD, TM_COUNT, 0);
		show_menu_targets(id);
		return PLUGIN_HANDLED;
	}
	targets_start(id, info);
	return PLUGIN_HANDLED;
}
