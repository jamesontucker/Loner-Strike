/*

	HideNSeek
	Version 2.8
	By Exolent
	
	Information about this plugin can be found at:
	http://forums.alliedmods.net/showthread.php?t=65370

*/

#include <amxmodx>
#include <ls_cmd> // Loner-Strike: ls_apply_cfg - a .cfg applied without server_exec (the map change crash)
#include <ls_plans> // Loner-Strike: the Tactics file the brain plays here (a seekers' plan's climb=)
#include <amxmisc>
#include <fakemeta>
#include <fakemeta_util>
#include <hamsandwich>

/* YAY! No <cstrike> <csx> <fun> or <engine>!! =D */


#define PLUGIN_NAME	"HideNSeek"
#define PLUGIN_VERSION	"2.8"
#define PLUGIN_AUTHOR	"Exolent"


#pragma semicolon 1


/* CZ bot patch: gm_botnav (the bot autopilot plugin) natives. Optional: when
   gm_botnav isn't loaded the native filter lets this plugin load anyway and
   bot hiders behave as before. */
native botnav_has_mesh();
/* hns_bot_stealth: how likely a seeker looking at a hiding spot makes out someone crouched there */
native Float:hns_stealth_look(seeker, const Float:spot[3], Float:secs);
native botnav_path_to(id, const Float:target[3], flags = 0);
// a seeker's routes climb the map's ladders (gm_botnav BN_LADDERS): on hns_floppytown 197 of 204 hiders spawned up on
// roofs joined to the ground only by ladders, and 113 of the 120 left alive at round end were still up there
#define HS_ROUTE 2
#define HS_RUN   6   // (a run from a seeker: ladders, and round crouch-only stretches - gm_botnav BN_HURRY)
native botnav_stop(id);
native botnav_hold(id, duck = 1);
native botnav_status(id);
native botnav_set_fight(id, Float:radius);
native botnav_hiding_spot_count();
native botnav_hiding_spot(index, Float:pos[3]);
native botnav_spot_area(index);
native botnav_area_count();
native botnav_area(index, Float:center[3]);
native botnav_flood(slot, const Float:origin[3], ladders = 0, Float:farther = 0.0);
native botnav_flood_multi(slot, const Float:points[], count, ladders = 0);
native botnav_ladder_near(const Float:pos[3], Float:radius);
native botnav_smoke_between(const Float:a[3], const Float:b[3]);
native botnav_set_bhop(id, Float:maxspeed);
native botnav_set_jumps(id, mode, maxkind, skill);
native botnav_flood_jumps(mode, team = 0);
native people_get(id, const key[]);
native Float:botnav_flood_dist(slot, area);
native botnav_route(const Float:from[3], const Float:to[3], Float:out[], maxpts, ladders = 0);
native botnav_set_speed(id, Float:speed);
native botnav_area_at(Float:pos[3]);
native botnav_pocket(Float:pos[3]);
native botnav_area_box(index, Float:lo[3], Float:hi[3]);
native botnav_look(id, Float:pos[3], Float:secs);

// a walk: no footsteps for seekers (people or bots) to hear
#define HB_WALK 125.0

#define TASK_ID_HNSBOTS	98710
#define BN_ARRIVED	3
#define BN_FAILED	4
#define BN_IDLE		0

enum
{
	HB_NONE = 0,
	HB_GOING,
	HB_HIDDEN,
	HB_FLEEING
};

new hns_bot_hide;
// Hide and Seek: Chase (hns_style 1): the public HNS most servers play - Ts keep away from the CTs instead of hiding.
// Bot Ts pick where to be from two walks over the mesh: from the nearest seeker (one flood from all of them, slot 2,
// every half second) and from themselves (slot 3): somewhere they get to well before any seeker, far from them all,
// out of their sight, with more than one way out - and they go again as soon as a seeker comes for them
new hns_style;
new hns_bot_seek_fight;
new hns_bot_bhop;
// Chase: bot seekers' strength by the map, learned (hns_bot_autobalance 1). Maps play very differently for bots - hns_etheral's
// seekers never won a round, hns_green_me's never lost one, the same rules - so each map has a level, and it moves a step
// after each round: weaker seekers after they win, stronger after they lose. Kept per map in data/hns_chase_balance.ini
#define HC_LEVELS 13
new const g_HcClimbAt[HC_LEVELS] = { 100, 85, 70, 55, 45, 35, 25, 15, 10, 5, 0, 0, 0 };
new const Float:g_fHcFightAt[HC_LEVELS] = { 800.0, 700.0, 600.0, 500.0, 420.0, 350.0, 280.0, 220.0, 200.0, 180.0, 160.0, 140.0, 120.0 };
// (and at the weakest, how fast they search when nobody's in sight - a chase is still flat out; 0 full speed. Maps where
// even level 7 left the seekers winning 9 rounds in 10: hns_green_me, hns_gtgcity)
new const Float:g_fHcSearchAt[HC_LEVELS] = { 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 230.0, 200.0, 170.0, 150.0, 130.0, 110.0 };
// (the runners themselves are the same at every level - a level weakens or strengthens the seekers, never makes the
// runners worse: how soon a runner sees trouble coming and whether it bunny-hops go by its skill, as a person's do -
// hnschase_runner_*)
// (and the seekers going after a hider they've seen or heard run no faster than this there (0: full speed))
new const Float:g_fHcPursueAt[HC_LEVELS] = { 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 235.0, 215.0, 195.0 };
// (the strongest two farther - hns_snowtown's Chase seekers sat at level 0 still losing 6 in 10 - and the weakest three
// nearer: how far a seeker picks a T out by eye, and how soon a T sees trouble coming - by eye and by walk.
// hns_green_me and hns_minecraft sat at level 12 with seekers still winning 7-8 in 10: small and open, three seekers
// within 600 of every catch, half the Ts caught standing or cut off where they ran to)
new const Float:g_fHcSightAt[HC_LEVELS] = { 2000.0, 1750.0, 1500.0, 1500.0, 1500.0, 1500.0, 1500.0, 1500.0, 1500.0, 1500.0, 1250.0, 1000.0, 800.0 };
// (Classic, with hns_bot_autobalance on there too: not the share that climbs - that stays hns_bot_climb_chase, more
// climbers jammed ladders - but how near a hider in sight has to be before a seeker goes for him, how near a spot it's
// checking it slows to a walk, its pace searching and going after a clue. Level 4 is Classic as it was tuned)
new const Float:g_fHkFightAt[HC_LEVELS] = { 1100.0, 1000.0, 900.0, 850.0, 800.0, 700.0, 600.0, 500.0, 420.0, 350.0, 280.0, 220.0, 180.0 };
new const Float:g_fHkWalkNear[HC_LEVELS] = { 0.0, 60.0, 120.0, 180.0, 250.0, 250.0, 250.0, 250.0, 250.0, 250.0, 250.0, 250.0, 250.0 };
new const Float:g_fHkSearchAt[HC_LEVELS] = { 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 240.0, 220.0, 200.0, 180.0, 160.0, 140.0 };
// (and how much a glance at a spot in view counts toward having looked it over: each look of the seeker's quarter
// second counted as 0.4 s, so a dark corner passed at 250 units was "looked at" - and its hider left there - in under a
// second. Classic's surviving hiders on hns_snowtown, hns_nova and hns_floppytown held still where no seeker came
// within 200 the whole round. The strong end takes its glances for what they are and goes and looks)
new const Float:g_fHkLookAt[HC_LEVELS] = { 0.06, 0.1, 0.16, 0.25, 0.4, 0.45, 0.5, 0.55, 0.6, 0.7, 0.8, 0.9, 1.0 };
// (and how well the seekers split the sweep between them: 2 claims and re-split parts, each to its nearest seeker; 1
// parts as they fall, once a round; 0 each for himself - a pub's seekers all checking the same corners)
// (Classic's weakest three: how far a seeker picks a hider out by eye - hnsbr_hoppa sat at level 12 with its seekers
// winning 7 in 10, every other lever there at its weakest)
new const Float:g_fHkSightAt[HC_LEVELS] = { 1500.0, 1500.0, 1500.0, 1500.0, 1500.0, 1500.0, 1500.0, 1500.0, 1500.0, 1500.0, 1250.0, 1000.0, 800.0 };
new const g_HkSplitAt[HC_LEVELS] = { 2, 2, 2, 2, 2, 1, 1, 1, 1, 0, 0, 0, 0 };
new const Float:g_fHkMemoryAt[HC_LEVELS] = { 1500.0, 1200.0, 900.0, 600.0, 400.0, 300.0, 200.0, 100.0, 0.0, 0.0, 0.0, 0.0, 0.0 };
new const Float:g_fHkPursueAt[HC_LEVELS] = { 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 240.0, 230.0, 220.0, 210.0 };
new hns_bot_autobalance;
new hns_bot_jumps, hns_bot_reach_rule, hns_bot_level_lock;
new g_HcLevel = -1, g_HcLevelMap[32], g_HcStreak, g_HcUpAcc;
// (Chase below level 0: 1-5 more steps for a map whose hiders still win at the strongest seekers - the runners' choices a
// little worse there, as a less sharp player's: a shorter look for where to go, a slower read of trouble, rougher picks.
// hns_snowtown sat at 0 with its seekers winning 1 round in 4. Learned per map as <map>:floor)
#define HC_FLOOR 5
new g_HcFloor;
new g_HbSkill[33] = { 2, ... };
new g_HbDestHow[33], bool:g_bHbInPocket[33];
// (Chase: a runner where no seeker can get - hns_snowtown's hider spawn roof, railed, no way on or off on the mesh - gets
// off it the way a player does, a run and a crouch-jump down to the nearest floor the seekers reach; and the seekers'
// sweep: when each place was last within 500 of a seeker, what the team has and hasn't looked at)
new Float:g_fHcLeapTo[33][3], Float:g_fHcLeapUntil[33], Float:g_fHcLeapCheck[33], Float:g_fHcLeapJump[33];
new bool:g_bChase;
new Float:g_fHcFloodAt, bool:g_bHcFlood;
new Float:g_fHcCheckAt[33], Float:g_fHcHopAt[33], g_HcRuns[33];
// (how open each area is: the areas within a 500-unit walk of it, ladders too - a chase is lost in a dead end and kept up
// where there are ways round; worked out a few areas at a time once a map, slot 4)
#define HC_AREAS 6144
new g_HcOpen[HC_AREAS], g_HcOpenDone, g_HcOpenOf;
// (and how much of the map a T can get to from it on foot - no ladders, drops allowed: a roof reached by ladder only is
// an island, the seekers come up the ladder and that's the end of it; hns_tyo's Ts ran round their spawn roof and 60 of
// 70 died there. Slot 5, after the openness)
new g_HcEscape[HC_AREAS], g_HcEscapeDone;
new Float:g_fHsVisit[HC_AREAS], Float:g_fHsVisitAt, g_HsVisitRound = -1;
// (the share of the map's areas that are islands, once known: -1 not yet. hns_bot_climb_chase -1 in Chase: seekers go up
// ladders by it - every seeker on a map of roofs joined by ladders took hns_tyo's Ts off their roofs in 25 s)
new Float:g_fHcIslands = -1.0;
new Float:g_fHcLast[33][3];
new bool:g_bHbBotNav;
new bool:g_bHbFloods;
new g_HbState[33];
new g_HbTries[33];
new Float:g_fHbSpot[33][3];
new Float:g_fHbSpawnTime[33];
new Float:g_fHbFledAt[33];
new g_HbFlees[33], g_HbRuns[33];
// (a seeker coming its way before it's found: the hider slips off somewhere already searched - hnsbot_sneak)
new Float:g_fHbSeekD[33], Float:g_fHbSeekDAt[33], Float:g_fHbSneakAt[33], g_HbSneaks[33];
// (a hider found by a seeker that sees it: a flashbang back at it as it runs - hnsbot_flash. 0 none, 1 out,
// 2 pin pulled, 3 thrown)
new g_HbFlash[33], Float:g_fHbFlashAt[33], Float:g_fHbFlashNext[33], g_HbFlashes[33], g_HbFlashAmmo[33];
// (the grenade that's out: a flashbang, or in Chase a smoke behind it on the run - hnschase_smoke)
new g_HbNade[33] = { CSW_FLASHBANG, ... }, Float:g_fHcSmokeNext[33];
new Float:g_fHbTraceAt[33];                            // (hns_bot_debug 2: when it last logged its run)
new Float:g_fHbRunPos[33][3], Float:g_fHbRunPosAt[33];  // (a run's progress: where it was a moment ago)
new bool:g_bHbSneaking[33];                             // (its move is a quiet one: hnsbot_sneak)
// (places to hide that aren't the mesh's hiding spots - the seekers go round those one by one: inside corners,
// walls on two sides; found only by a seeker who looks that way, hns_bot_stealth. hns_bot_corners 1)
#define HB_CORNERS 600
new Float:g_fHbCorn[HB_CORNERS][3], g_HbCornArea[HB_CORNERS], g_HbCornN, bool:g_bHbCornDone;
new Float:g_fHbBad[33][3];
new Float:g_fHbHiddenAt[33];
new bool:g_bHbLitChecked[33];
new g_HbLitTries[33];
new Float:g_fHbLastPos[33][3];
new Float:g_fHbMovedAt[33];

// spots bot hiders found too lit (or dark enough) to hide in, kept for the map
#define HB_MEMO 96
new Float:g_fHbBright[HB_MEMO][3], g_HbBrightN;
new Float:g_fHbDark[HB_MEMO][3], g_HbDarkN;

// bot seekers (hns_bot_seek): hiding spots each looks through, shared so they spread out
#define HS_MAX_CAND 6144
new hns_bot_seek;
new bool:g_bHsOn[33];
new g_HsTarget[33];
new bool:g_bHsChecked[HS_MAX_CAND];
new Float:g_fHsMiss[HS_MAX_CAND];       // a dark spot looked at: the chance someone crouched there would still be missed
// when a seeker last came within 300 of each hiding spot this round (0: not yet) - what a hider who watches the
// seekers knows: where they've already been
new Float:g_fHbSwept[HS_MAX_CAND], Float:g_fHbSweptAt;
new bool:g_bHsStealth;
new Float:g_fHsClue[33][3];
new Float:g_fHsClueAt[33];
new Float:g_fHsGoing[33][3];
// a plan for the map (the app's Tactics page; the bot brain picks it and says who has which part: ls_plan
// route). Seekers sweep their part's stops in order (the hiding spots round each), hold one (an exit to
// block) or wait there for the rest of their group; hiders hide round their part's last stop and run along
// their part's stops when found. No plan: as before
#define PL_STOPS 12
new g_PlN[33], g_PlAt[33], g_PlGroup[33], g_PlRound[33];
new Float:g_fPl[33][PL_STOPS][3], g_PlDo[33][PL_STOPS], Float:g_fPlSecs[33][PL_STOPS], Float:g_fPlHere[33];
new g_PlRoundNo, Float:g_fPlOutAt;
// a seeker walked to a plan stop up a ladder by its brain (gm_botnav's routes don't get up there: on
// hns_floppytown every roof stop was given up, "stuck", 900-1000 units below it)
new bool:g_bPlBrain[33], Float:g_fPlBrainAt[33];
new bool:g_bHsNoClimb[33], g_iHsClimbRound[33], hns_bot_climb_chase, g_iHsUpRound[33], hns_bot_plan_climb_chase;
new g_iHsBookClimb = -1, g_iHsBookClimbRound = -1;
new hns_bot_debug, hns_bot_plan_climb, hns_bot_sneak, hns_bot_flash, hns_bot_corners;
new g_HsTries[33];
// where a seeker last lost the hider it chased (it looks round there before anything else), and the
// hiders' last seen place and way (a seeker's call: the others cut him off)
new Float:g_fHsLost[33][3], Float:g_fHsLostAt[33], Float:g_fHsScanAt[33];
new Float:g_fHsCutUntil[33];
new g_HsRegion[HS_MAX_CAND];       // which part of the map each hiding spot is in (split between the seekers)
new g_HsRegions, g_HsRegionsRound = -1, g_HsMyRegion[33];
// (the split sweep: each spot a seeker is headed for is its claim - the others leave it; the parts of the map split again
// when the seekers still searching change - one dies or goes after someone; each part to the seeker nearest it)
new g_HsClaim[HS_MAX_CAND], g_HsRegionsN = -1;
// (where hiders were left at the end of rounds the seekers lost, on this map: they check those first next time, as people
// who've played a map do - Classic's hiders won from the same few spots round after round: hns_2k12's far corner, the
// pit on hnsbr_hoppa, nova's high ledge. How much it counts is a level lever: the strong end remembers)
new g_HsFavor[HS_MAX_CAND];
new Float:g_fHsClueUpAt[33];
new g_HsSpotFail[HS_MAX_CAND];
new bool:g_bHsFlatDone;
new g_HsFoundH[33], g_HsFoundN[33], Float:g_fHsFoundAt[33], Float:g_fHsSkipHUntil[33];
new bool:g_bHsForcedUp[33];
new g_HsFailN[33], Float:g_fHsFailAt[33];
new g_iHsPocketRound = -1, g_HsPocketN, g_iHsPocketIn[33];
// (Classic: how many seekers a round go down into pits with no way back out to look, by the learned level)
new const g_HkPocketAt[HC_LEVELS] = { 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0 };
// (a spot looked at a while ago isn't empty for good: hiders sneak into the corners already searched. Looked at more than
// this long ago it's to be looked at again - the strong end goes back sooner; 0 never. Classic's survivors on
// hns_snowtown were at spots looked at earlier in the round, its sweep near complete)
new Float:g_fHsCheckedAt[HS_MAX_CAND];
new const Float:g_fHkRecheckAt[HC_LEVELS] = { 35.0, 40.0, 50.0, 60.0, 75.0, 90.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 };
// (a seeker sent round to cut a runner off: its own sight of him doesn't pull it back behind him yet)
new Float:g_fHsSeen[33][3], Float:g_fHsSeenVel[33][3], Float:g_fHsSeenAt[33];

/* save memory */
new const g_sBlank[] = "";
new const g_sA[] = "a";
new const g_sB[] = "b";
new const g_sS[] = "s";
new const g_sKnifeModel_v[] = "models/v_knife.mdl";
new const g_sKnifeModel_w[] = "models/w_knife.mdl";
new const g_sModel[] = "model";
new const g_sLightsNormal[] = "m";
new const g_sClassBreakable[] = "func_breakable";
new const g_sClassDoor[] = "func_door";
new const g_sClassDoorRotating[] = "func_door_rotating";
/* end of save memory globals */

/* CONVERT CSTRIKE TO FAKEMETA */

enum CsTeams
{
	CS_TEAM_UNASSIGNED = 0,
	CS_TEAM_T,
	CS_TEAM_CT,
	CS_TEAM_SPECTATOR
};
enum CsInternalModel
{
	CS_DONTCHANGE = 0,
	CS_CT_URBAN,
	CS_T_TERROR,
	CS_T_LEET,
	CS_T_ARCTIC,
	CS_CT_GSG9,
	CS_CT_GIGN,
	CS_CT_SAS,
	CS_T_GUERILLA,
	CS_CT_VIP,
	CZ_T_MILITIA,
	CZ_CT_SPETSNAZ
};
enum CsArmorType
{
	CS_ARMOR_NONE = 0,
	CS_ARMOR_KEVLAR,
	CS_ARMOR_VESTHELM
};

#define OFFSET_ARMORTYPE		112
#define OFFSET_TEAM			114
#define OFFSET_MONEY			115
#define OFFSET_INTERNALMODEL		126
#define OFFSET_AWP_AMMO			377 
#define OFFSET_SCOUT_AMMO		378
#define OFFSET_PARA_AMMO		379
#define OFFSET_FAMAS_AMMO		380
#define OFFSET_M3_AMMO			381
#define OFFSET_USP_AMMO			382
#define OFFSET_FIVESEVEN_AMMO		383
#define OFFSET_DEAGLE_AMMO		384
#define OFFSET_P228_AMMO		385
#define OFFSET_GLOCK_AMMO		386
#define OFFSET_FLASHBANG_AMMO		387
#define OFFSET_HEGRENADE_AMMO		388
#define OFFSET_SMOKEGRENADE_AMMO	389
#define OFFSET_C4_AMMO			390

#define cs_set_user_bpammo(%1,%2,%3) set_pdata_int(%1, __get_ammo_offset(%2), %3)
#define cs_get_user_bpammo(%1,%2) get_pdata_int(%1, __get_ammo_offset(%2))
#define cs_set_user_model(%1,%2) engfunc(EngFunc_SetClientKeyValue, %1, engfunc(EngFunc_GetInfoKeyBuffer, %1), g_sModel, %2)
#define cs_get_user_model(%1,%2,%3) engfunc(EngFunc_InfoKeyValue, engfunc(EngFunc_GetInfoKeyBuffer, %1), g_sModel, %2, %3)

/* END OF CSTRIKE TO FAKEMETA CONVERSION */


#define HIDE_MONEY		(1<<5)

new const CsTeams:HNS_TEAM_HIDER = CS_TEAM_T;
new const CsTeams:HNS_TEAM_SEEKER = CS_TEAM_CT;

new const CsInternalModel:HNS_MODEL_HIDER = CS_T_LEET;
new const CsInternalModel:HNS_MODEL_SEEKER = CS_CT_GIGN;

enum
{
	SCRIM_NONE = 0,
	SCRIM_ROUNDS,
	SCRIM_POINTS,
	
	SCRIM_TYPES
};

new const g_sBuyCommands[][] =
{
	"usp", "glock", "deagle", "p228", "elites",
	"fn57", "m3", "xm1014", "mp5", "tmp", "p90",
	"mac10", "ump45", "ak47", "galil", "famas",
	"sg552", "m4a1", "aug", "scout", "awp", "g3sg1",
	"sg550", "m249", "vest", "vesthelm", "flash",
	"hegren", "sgren", "defuser", "nvgs", "shield",
	"primammo", "secammo", "km45", "9x19mm", "nighthawk",
	"228compact", "fiveseven", "12gauge", "autoshotgun",
	"mp", "c90", "cv47", "defender", "clarion", "krieg552",
	"bullpup", "magnum", "d3au1", "krieg550"
};
new const MAX_BUY_COMMANDS = sizeof(g_sBuyCommands);
new const g_sRemoveEntities[][] =
{
	"func_bomb_target",
	"info_bomb_target",
	"hostage_entity",
	"monster_scientist",
	"func_hostage_rescue",
	"info_hostage_rescue",
	"info_vip_start",
	"func_vip_safetyzone",
	"func_escapezone",
	"armoury_entity"
};
new const MAX_REMOVED_ENTITIES = sizeof(g_sRemoveEntities);
new const g_sAllModels[CsTeams][][] =
{
	{"", "", "", ""},
	{"terror", "arctic", "leet", "guerilla"},
	{"gign", "gsg9", "sas", "urban"},
	{"", "", "", ""}
};
new const g_sDefaultModels[CsTeams][] =
{
	"",
	"leet",
	"gign",
	""
};
new const g_sTeamInfo[CsTeams][] =
{
	"UNASSIGNED",
	"TERRORIST",
	"CT",
	"SPECTATOR"
};
new const g_sTeamNames[CsTeams][] =
{
	"Spectator",
	"Terrorist",
	"Counter-Terrorist",
	"Spectator"
};

enum (+= 1000)
{
	TASK_ID_STRIPWEAPONS = 1000,
	TASK_ID_GIVEWEAPONS,
	TASK_ID_GIVEKNIFE,
	TASK_ID_CHECKMODEL,
	TASK_ID_HIDETIMER,
	TASK_ID_SWAPTEAMS,
	TASK_ID_SETLIGHTS,
	TASK_ID_SHOWPLUGININFO,
	TASK_ID_SCRIMVOTE,
	TASK_ID_HOSTAGENAME,
	TASK_ID_ROUNDTIMEUP
};

new const g_PlayerTasks[] =
{
	TASK_ID_STRIPWEAPONS,
	TASK_ID_GIVEWEAPONS,
	TASK_ID_GIVEKNIFE,
	TASK_ID_CHECKMODEL,
	TASK_ID_SHOWPLUGININFO
};
new const MAX_PLAYER_TASKS = sizeof(g_PlayerTasks);

new bool:g_bHnsOn = true;
new bool:g_bScrimOn;
new bool:g_bWarmup;

new g_ScrimVoteTimer;
new g_ScrimVoteCount[SCRIM_TYPES];
new bool:g_bScrimVoted[33];

new g_ScrimType;
new CsTeams:g_ScrimWinner;
new g_ScrimSaveWins;
new g_ScrimRounds[CsTeams];
new g_ScrimLosses[CsTeams];
new g_ScrimMaxRounds;
new g_ScrimMaxLosses;
new bool:g_bScrimIsDraw;
new CsTeams:g_ScrimTeams[3];
new g_ScrimTeamNums[CsTeams];
new g_ScrimScores[CsTeams];

new g_PointsKnife;
new g_PointsHeadshot;
new g_PointsGrenade;
new g_PointsKill;
new g_PointsSuicide;
new g_PointsTeamKill;
new g_PointsRoundWin;
new g_PointsRoundLose;

new bool:g_bRestartRound;

new bool:g_bConnected[33];
new bool:g_bAlive[33];
new bool:g_bFirstSpawn[33];
new CsTeams:g_Team[33];

new bool:g_bSolid[33];
new bool:g_bRestoreSolid[33];

new bool:g_bWeaponsGiven;

new g_sHelpMotd[43];
new g_sScrimMotd[49];

new Float:g_fKillMsgDelay[33];

new g_RoundsLost;
new g_RoundsEnded;

new bool:g_bDisableSlash = true;

new g_HideTimer;

new g_OldMoney;

new g_sLights[16];

new bool:g_bNonSpawnEvent[33];
new g_FwdClientCommand_post;

new bool:g_bRemovedBreakables;
new bool:g_bRemovedDoors;
new bool:g_bRemovedDoorsRotating;

new Float:g_fBoostPunishDelay[33];
new Float:g_fBoostMessageDelay[33];

new g_BoostHud;

new hns_footsteps;
new hns_money;
new hns_nubslash;
new hns_disablebuy;
new hns_hiders_knife;
new hns_grenades[CsTeams];
new hns_grenades_percent[CsTeams];
new hns_flashbangs[CsTeams];
new hns_flashbangs_percent[CsTeams];
new hns_smokegren[CsTeams];
new hns_smokegren_percent[CsTeams];
new hns_armor[CsTeams];
new hns_hidetime;
new hns_timersounds;
new hns_noslowdown;
new hns_teamchange;
new hns_disablekill;
new hns_blindcolors;
new hns_hudcolors;
new hns_hiders_alivefrags;
new hns_lights;
new hns_visiblecommands;
new hns_chooseteam;
new hns_semiclip;
new hns_semiclip_alpha;
new hns_gametype;
new hns_prefix;
new hns_removebreakables;
new hns_noflash;
new hns_removedoors;
new hns_noboosting;
new hns_noboosting_damage;
new hns_noboosting_punish;
new hns_noboosting_interval;
new hns_warmup_godmode;
new hns_warmup_respawn;

new hnss_prefix;
new hnss_vote_timer;
new hnss_rounds_wins;
new hnss_rounds_losses;
new hnss_rounds_savewins;
new hnss_points_knife;
new hnss_points_headshot;
new hnss_points_grenade;
new hnss_points_kill;
new hnss_points_suicide;
new hnss_points_teamkill;
new hnss_points_roundwin;
new hnss_points_roundlose;
new hnss_points_rounds;

new amx_vote_answers;
new sv_restart;

new g_msgSayText;
new g_msgHideWeapon;
new g_msgScreenFade;
new g_msgTeamInfo;
new g_msgMoney;
new g_msgArmorType;

new g_MaxPlayers;
new g_MaxEntities;

new g_HostageEnt;

public plugin_precache()
{
	// 1 = hide the round-timer hostage from CZ bots (see hostage_hide_from_bots), 0 = original behaviour
	register_cvar("hns_bot_hostagefix", "1", 0, 0.0);
	
	register_forward(FM_Spawn, "fwdSpawn", 0);
	
	new allocHostageEntity = engfunc(EngFunc_AllocString, "hostage_entity");
	do
	{
		g_HostageEnt = engfunc(EngFunc_CreateNamedEntity, allocHostageEntity);
	}
	while( !pev_valid(g_HostageEnt) );
	
	engfunc(EngFunc_SetOrigin, g_HostageEnt, Float:{0.0, 0.0, -55000.0});
	engfunc(EngFunc_SetSize, g_HostageEnt, Float:{-1.0, -1.0, -1.0}, Float:{1.0, 1.0, 1.0});
	dllfunc(DLLFunc_Spawn, g_HostageEnt);
	
	// CZ bot patch: CZ bots treat any "hostage_entity" as a rescue objective and
	// would all walk to the spot nearest this hidden hostage. Keep it under another
	// classname and only name it hostage_entity shortly before the round time runs
	// out (the game looks for it then, so the hiders win on time).
	hostage_hide_from_bots();
	
	return PLUGIN_CONTINUE;
}

public plugin_init()
{
	register_plugin(PLUGIN_NAME, PLUGIN_VERSION, PLUGIN_AUTHOR);
	
	register_cvar(PLUGIN_NAME, PLUGIN_VERSION, FCVAR_SERVER|FCVAR_SPONLY, 0.0);
	
	new sBuyHandle[] = "cmdBuy";
	register_clcmd("buy", sBuyHandle, -1, g_sBlank);
	register_clcmd("buyammo1", sBuyHandle, -1, g_sBlank);
	register_clcmd("buyammo2", sBuyHandle, -1, g_sBlank);
	register_clcmd("buyequip", sBuyHandle, -1, g_sBlank);
	register_clcmd("cl_autobuy", sBuyHandle, -1, g_sBlank);
	register_clcmd("cl_rebuy", sBuyHandle, -1, g_sBlank);
	register_clcmd("cl_setautobuy", sBuyHandle, -1, g_sBlank);
	register_clcmd("cl_setrebuy", sBuyHandle, -1, g_sBlank);
	
	register_concmd("hns_status", "cmdHnsStatus", ADMIN_KICK, "<0|1> -- 0=HNS OFF   1=HNS ON");
	register_concmd("hns_scrim", "cmdScrim", ADMIN_KICK, "<0|1> -- 0=STOP SCRIM   1=START SCRIM");
	register_concmd("hns_scrimtype", "cmdScrimType", ADMIN_KICK, "<0|1|2> -- 0=VOTE TYPE   1=WIN ROUNDS   2=POINT SYSTEM");
	register_concmd("hns_captains", "cmdCaptains", ADMIN_KICK, "-- chooses two (2) random players to be captains for a pug");
	register_concmd("hns_warmup", "cmdWarmup", ADMIN_KICK, "<0|1> -- 0=STOP WARMUP   1=START WARMUP");
	
	new sPointsHandle[] = "cmdPoints";
	register_say_command("hnshelp", "cmdHelp", -1, g_sBlank);
	register_say_command("scrimhelp", "cmdScrimHelp", -1, g_sBlank);
	register_say_command("points", sPointsHandle, -1, g_sBlank);
	register_say_command("scores", sPointsHandle, -1, g_sBlank);
	register_say_command("wins", sPointsHandle, -1, g_sBlank);
	register_say_command("rounds", "cmdRounds", -1, g_sBlank);
	register_say_command("team", "cmdTeam", -1, g_sBlank);
	
	register_forward(FM_Touch, "fwdTouch", 0);
	register_forward(FM_CmdStart, "fwdCmdStart", 0);
	register_forward(FM_SetModel, "fwdSetModel", 0);
	register_forward(FM_ClientKill, "fwdClientKill", 0);
	register_forward(FM_PlayerPreThink, "fwdPlayerPreThink", 0);
	register_forward(FM_PlayerPostThink, "fwdPlayerPostThink", 0);
	register_forward(FM_AddToFullPack, "fwdAddToFullPackPost", 1);
	//register_forward(FM_GetGameDescription, "fwdGetGameDescription", 0);
	register_forward(FM_Voice_SetClientListening, "fwdSetVoice", 0);
	
	// CZ bot patch: bots never get ResetHUD, so run the spawn setup for them from Ham_Spawn
	RegisterHam(Ham_Spawn, "player", "fwdHamPlayerSpawnPost", 1, true);
	RegisterHam(Ham_TakeDamage, "player", "fwdHamTakeDamageBot", 0, true);
	hns_bot_debug = register_cvar("hns_bot_debug", "0", 0, 0.0);
	// (1: a seeker its route can't take up to a plan stop on a roof is walked there by its brain. Off: on
	// hns_floppytown that cost seekers more falls to their death than the roofs' sweep won - seekers won 39%
	// of 64 rounds with the plan against 51% of 63 without, 4.0 falls a round against 2.5)
	hns_bot_plan_climb = register_cvar("hns_bot_plan_climb", "0", 0, 0.0);
	// (bot hiders slip off to searched ground when a seeker works its way toward them: 1 on, 0 off)
	hns_bot_sneak = register_cvar("hns_bot_sneak", "1", 0, 0.0);
	// (bot hiders a seeker has spotted throw a flashbang back at it as they run: 1 on, 0 off)
	hns_bot_flash = register_cvar("hns_bot_flash", "1", 0, 0.0);
	// (bot hiders also hide in inside corners that aren't the mesh's hiding spots: 1 on, 0 off)
	hns_bot_corners = register_cvar("hns_bot_corners", "1", 0, 0.0);
	
	register_event("TextMsg", "eventRestartAttempt", g_sA, "2&#Game_w");
	register_clcmd("fullupdate", "cmdFullupdate", -1, g_sBlank);
	
	hns_footsteps = register_cvar("hns_footsteps", "1", 0, 0.0);
	hns_money = register_cvar("hns_money", "0", 0, 0.0);
	hns_nubslash = register_cvar("hns_nubslash", "3", 0, 0.0);
	hns_disablebuy = register_cvar("hns_disablebuy", "1", 0, 0.0);
	hns_hiders_knife = register_cvar("hns_hiders_knife", "1", 0, 0.0);
	hns_grenades[HNS_TEAM_HIDER] = register_cvar("hns_hiders_grenades", "1", 0, 0.0);
	hns_grenades_percent[HNS_TEAM_HIDER] = register_cvar("hns_hiders_grenades_percent", "100", 0, 0.0);
	hns_flashbangs[HNS_TEAM_HIDER] = register_cvar("hns_hiders_flashbangs", "2", 0, 0.0);
	hns_flashbangs_percent[HNS_TEAM_HIDER] = register_cvar("hns_hiders_flashbangs_percent", "100", 0, 0.0);
	hns_smokegren[HNS_TEAM_HIDER] = register_cvar("hns_hiders_smokegren", "1", 0, 0.0);
	hns_smokegren_percent[HNS_TEAM_HIDER] = register_cvar("hns_hiders_smokegren_percent", "100", 0, 0.0);
	hns_armor[HNS_TEAM_HIDER] = register_cvar("hns_hiders_armor", "100", 0, 0.0);
	hns_grenades[HNS_TEAM_SEEKER] = register_cvar("hns_seekers_grenades", "0", 0, 0.0);
	hns_grenades_percent[HNS_TEAM_SEEKER] = register_cvar("hns_seekers_grenades_percent", "0", 0, 0.0);
	hns_flashbangs[HNS_TEAM_SEEKER] = register_cvar("hns_seekers_flashbangs", "0", 0, 0.0);
	hns_flashbangs_percent[HNS_TEAM_SEEKER] = register_cvar("hns_seekers_flashbangs_percent", "0", 0, 0.0);
	hns_smokegren[HNS_TEAM_SEEKER] = register_cvar("hns_seekers_smokegren", "0", 0, 0.0);
	hns_smokegren_percent[HNS_TEAM_SEEKER] = register_cvar("hns_seekers_smokegren_percent", "0", 0, 0.0);
	hns_armor[HNS_TEAM_SEEKER] = register_cvar("hns_seekers_armor", "100", 0, 0.0);
	hns_hidetime = register_cvar("hns_hidetime", "10", 0, 0.0);
	hns_timersounds = register_cvar("hns_timersounds", "1", 0, 0.0);
	hns_noslowdown = register_cvar("hns_noslowdown", "0", 0, 0.0);
	hns_teamchange = register_cvar("hns_teamchange", "0", 0, 0.0);
	hns_disablekill = register_cvar("hns_disablekill", "1", 0, 0.0);
	hns_blindcolors = register_cvar("hns_blindcolors", "0 0 0 255", 0, 0.0);
	hns_hudcolors = register_cvar("hns_hudcolors", "0 255 0", 0, 0.0);
	hns_hiders_alivefrags = register_cvar("hns_hiders_alivefrags", "1", 0, 0.0);
	hns_lights = register_cvar("hns_lights", g_sLightsNormal, 0, 0.0);
	hns_visiblecommands = register_cvar("hns_visiblecommands", "0", 0, 0.0);
	hns_chooseteam = register_cvar("hns_chooseteam", "0", 0, 0.0);
	hns_semiclip = register_cvar("hns_semiclip", "1", 0, 0.0);
	hns_semiclip_alpha = register_cvar("hns_semiclip_alpha", "127", 0, 0.0);
	hns_prefix = register_cvar("hns_prefix", "[HNS]", 0, 0.0);
	hns_removebreakables = register_cvar("hns_removebreakables", "1", 0, 0.0);
	hns_noflash = register_cvar("hns_noflash", "1", 0, 0.0);
	hns_removedoors = register_cvar("hns_removedoors", "1", 0, 0.0);
	hns_noboosting = register_cvar("hns_noboosting", "1", 0, 0.0);
	hns_noboosting_damage = register_cvar("hns_noboosting_damage", "25", 0, 0.0);
	hns_noboosting_punish = register_cvar("hns_noboosting_punish", "3", 0, 0.0);
	hns_noboosting_interval = register_cvar("hns_noboosting_interval", "1.0", 0, 0.0);
	hns_warmup_godmode = register_cvar("hns_warmup_godmode", "1", 0, 0.0);
	hns_warmup_respawn = register_cvar("hns_warmup_respawn", "1", 0, 0.0);
	
	new sHideNSeek[32];
	formatex(sHideNSeek, 31, "HideNSeek v%s", PLUGIN_VERSION);
	hns_gametype = register_cvar("hns_gametype", sHideNSeek, 0, 0.0);
	
	hnss_prefix = register_cvar("hnss_prefix", "[HNS-SCRIM]", 0, 0.0);
	hnss_vote_timer = register_cvar("hnss_vote_timer", "30", 0, 0.0);
	hnss_rounds_wins = register_cvar("hnss_rounds_wins", "3", 0, 0.0);
	hnss_rounds_losses = register_cvar("hnss_rounds_losses", "5", 0, 0.0);
	hnss_rounds_savewins = register_cvar("hnss_rounds_savewins", "0", 0, 0.0);
	hnss_points_knife = register_cvar("hnss_points_knife", "1", 0, 0.0);
	hnss_points_headshot = register_cvar("hnss_points_headshot", "1", 0, 0.0);
	hnss_points_grenade = register_cvar("hnss_points_grenade", "2", 0, 0.0);
	hnss_points_kill = register_cvar("hnss_points_kill", "1", 0, 0.0);
	hnss_points_suicide = register_cvar("hnss_points_suicide", "1", 0, 0.0);
	hnss_points_teamkill = register_cvar("hnss_points_teamkill", "2", 0, 0.0);
	hnss_points_roundwin = register_cvar("hnss_points_roundwin", "1", 0, 0.0);
	hnss_points_roundlose = register_cvar("hnss_points_roundlose", "1", 0, 0.0);
	hnss_points_rounds = register_cvar("hnss_points_rounds", "10", 0, 0.0);
	
	g_BoostHud = CreateHudSyncObj();
	
	amx_vote_answers = get_cvar_pointer("amx_vote_answers");
	sv_restart = get_cvar_pointer("sv_restart");
	
	g_msgSayText = get_user_msgid("SayText");
	g_msgHideWeapon = get_user_msgid("HideWeapon");
	g_msgScreenFade = get_user_msgid("ScreenFade");
	g_msgTeamInfo = get_user_msgid("TeamInfo");
	g_msgMoney = get_user_msgid("Money");
	g_msgArmorType = get_user_msgid("ArmorType");
	
	register_message(g_msgHideWeapon, "messageHideWeapon");
	register_message(g_msgScreenFade, "messageScreenFade");
	
	register_event("ResetHUD", "eventResetHUD", g_sB);
	register_event("Money", "eventMoney", g_sB);
	register_event("HLTV", "eventNewRound", g_sA, "1=0", "2=0");
	register_event("SendAudio", "eventTerrWin", g_sA, "2=%!MRAD_terwin");
	register_event("TextMsg", "eventRestartRound", g_sA, "2&#Game_C", "2&#Game_w");
	register_event("CurWeapon", "eventCurWeapon", g_sB, "1=1");
	register_event("DeathMsg", "eventDeathMsg", g_sA, "2!0");
	
	register_logevent("logeventRoundStart", 2, "1=Round_Start");
	register_logevent("logeventRoundEnd", 2, "1=Round_End");
	
	g_MaxPlayers = global_get(glb_maxClients);
	g_MaxEntities = global_get(glb_maxEntities);
	
	copy(g_sLights, 15, g_sLightsNormal);
	set_task(1.0, "taskSetLights", TASK_ID_SETLIGHTS, g_sBlank, 0, g_sB, 0);
	
	new dir[23];
	get_configsdir(dir, 22);
	
	formatex(g_sHelpMotd, 42, "%s/hidenseek_help.txt", dir);
	formatex(g_sScrimMotd, 48, "%s/hidenseek_scrim_help.txt", dir);
	
	set_task(1.0, "taskExecuteConfig");

	// CZ bot patch: bot hiders run to a hiding spot and flee from seekers (gm_botnav)
	hns_bot_hide = register_cvar("hns_bot_hide", "1", 0, 0.0);
	// 0 Classic (hiders hide), 1 Chase (no hiding: Ts run, CTs chase; seekers slash from the first round, no Tactics
	// plans, bot Ts keep away - hnschase_*)
	hns_style = register_cvar("hns_style", "0", 0, 0.0);
	// (how near a hider in its sight a bot seeker is handed to its brain for the knife chase, units: nearer, the route
	// does the chasing round corners and ladders and a hider who breaks its sight can get away)
	hns_bot_seek_fight = register_cvar("hns_bot_seek_fight", "800", 0, 0.0);
	// (Chase: bot Ts on the run hop down straight stretches the way players bhop, up to this speed; 0 off)
	hns_bot_bhop = register_cvar("hns_bot_bhop", "0", 0, 0.0);
	// (Chase: bot seekers' strength learned per map from who wins - see HC_LEVELS; 0 off)
	hns_bot_autobalance = register_cvar("hns_bot_autobalance", "0", 0, 0.0);
	hns_bot_jumps = register_cvar("hns_bot_jumps", "1", 0, 0.0);
	// (a test switch: 1 a spot counts as looked at only when a seeker got there; 0, the default, as before round 6 - A/B on
	// hns_nova and hns_snowtown, 2x1500 s each: 29% / 19% seekers with it, 33% / 28% without, and less stuck time without)
	hns_bot_reach_rule = register_cvar("hns_bot_reach_rule", "0", 0, 0.0);
	hns_bot_level_lock = register_cvar("hns_bot_level_lock", "-1", 0, 0.0);
	register_event("SendAudio", "eventCtWinBalance", g_sA, "2=%!MRAD_ctwin");
	// CZ bot patch: bot seekers search the hiding spots and follow footsteps (gm_botnav)
	hns_bot_seek = register_cvar("hns_bot_seek", "1", 0, 0.0);
	// (the chance a seeker is one that goes up ladders this round - after a hider, or to search up there: 0-100.
	// The rest keep to the level they're on, unless their side's plan sends them up)
	hns_bot_climb_chase = register_cvar("hns_bot_climb_chase", "25", 0, 0.0);
	// (the same chance for a seeker that has a part of its side's plan this round; -1: its plan's climb= if it has one, else hns_bot_climb_chase)
	hns_bot_plan_climb_chase = register_cvar("hns_bot_plan_climb_chase", "-1", 0, 0.0);
	g_bHbBotNav = bool:LibraryExists("gm_botnav", LibType_Library);
	g_bHsStealth = bool:LibraryExists("hns_bot_stealth", LibType_Library);
	for( new i = 0; i < HS_MAX_CAND; i++ )
	{
		g_fHsMiss[i] = 1.0;
	}
	set_task(0.25, "taskHnsBots", TASK_ID_HNSBOTS, g_sBlank, 0, g_sB, 0);

	return PLUGIN_CONTINUE;
}

public plugin_natives()
{
	set_native_filter("hnsbot_native_filter");

	register_library("hidenseek");
	register_native("hns_get_status", "_GetHnsStatus");
	register_native("hnss_get_status", "_GetScrimStatus");
	
	return PLUGIN_CONTINUE;
}

public bool:_GetHnsStatus(plugin, params)
{
	return g_bHnsOn;
}

public bool:_GetScrimStatus(plugin, params)
{
	return g_bScrimOn;
}

public client_putinserver(plr)
{
	g_bConnected[plr] = true;
	g_bAlive[plr] = false;
	g_bFirstSpawn[plr] = false;
	g_bNonSpawnEvent[plr] = false;
	
	return PLUGIN_CONTINUE;
}

public client_disconnect(plr)
{
	g_bConnected[plr] = false;
	
	for( new i = 0; i < MAX_PLAYER_TASKS; i++ )
	{
		remove_task(plr + g_PlayerTasks[i], 0);
	}
	
	if( g_ScrimVoteTimer > 0 && !g_bScrimVoted[plr] )
	{
		g_bScrimVoted[plr] = true;
	
		if( check_last_vote(plr) )
		{
			g_ScrimVoteTimer = 1;
		}
	}
	
	return PLUGIN_CONTINUE;
}

public client_command(plr)
{
	if( !g_bHnsOn )
	{
		return PLUGIN_CONTINUE;
	}
	
	new sArg[13];
	if( read_argv(0, sArg, 12) > 11 )
	{
		return PLUGIN_CONTINUE;
	}
	
	if( equali(sArg, "chooseteam") && (CS_TEAM_UNASSIGNED < cs_get_user_team(plr) < CS_TEAM_SPECTATOR) )
	{
		new CsTeams:team = cs_get_user_team(plr);
		new chooseteam = get_pcvar_num(hns_chooseteam);
		
		if( team != HNS_TEAM_HIDER && team != HNS_TEAM_SEEKER
		|| chooseteam == 1
		|| chooseteam == 2 && is_user_admin(plr) )
		{
			return PLUGIN_CONTINUE;
		}
		
		return PLUGIN_HANDLED;
	}
	
	if( !get_pcvar_num(hns_disablebuy) )
	{
		return PLUGIN_CONTINUE;
	}
	
	for( new i = 0; i < MAX_BUY_COMMANDS; i++ )
	{
		if( equali(g_sBuyCommands[i], sArg, 0) )
		{
			return PLUGIN_HANDLED;
		}
	}
	
	return PLUGIN_CONTINUE;
}

public cmdBuy(plr)
{
	return (g_bHnsOn && get_pcvar_num(hns_disablebuy)) ? PLUGIN_HANDLED : PLUGIN_CONTINUE;
}

public cmdFullupdate(plr)
{
	g_bNonSpawnEvent[plr] = true;
	
	g_FwdClientCommand_post = register_forward(FM_ClientCommand, "fwdClientCommandPost", 1);
	
	return PLUGIN_CONTINUE;
}

public cmdHnsStatus(plr, level, cid)
{
	if( !cmd_access(plr, level, cid, 2) )
	{
		return PLUGIN_HANDLED;
	}
	
	new sArg[16];
	read_argv(1, sArg, 15);
	
	new bool:bOn = bool:clamp(str_to_num(sArg), 0, 1);
	
	if( bOn == g_bHnsOn )
	{
		new sPrefix[16];
		get_pcvar_string(hns_prefix, sPrefix, 15);
		
		console_print(plr, "%s HideNSeek is already o%s!", sPrefix, g_bHnsOn ? "n" : "ff");
		return PLUGIN_HANDLED;
	}
	
	g_bHnsOn = bOn;
	set_pcvar_num(sv_restart, 1);
	
	new sName[64]; /* server hostnames can be longer than player names */
	get_user_name(plr, sName, 63);
	
	hns_print(0, "^x03%s :^x01  st%sed HideNSeek!", sName, bOn ? "art" : "opp");
	
	return PLUGIN_HANDLED;
}

public cmdScrim(plr, level, cid)
{
	if( !cmd_access(plr, level, cid, 2) )
	{
		return PLUGIN_HANDLED;
	}
	
	new sArg[2];
	read_argv(1, sArg, 1);
	new bool:bScrim = bool:clamp(str_to_num(sArg), 0, 1);
	
	if( bScrim == g_bScrimOn )
	{
		console_print(plr, "[HNS] Scrim mod is already %s!", g_bScrimOn ? "on" : "off");
		return PLUGIN_HANDLED;
	}
	
	if( bScrim && !g_bHnsOn )
	{
		console_print(plr, "[HNS] HideNSeek must be on to start a scrim!");
		return PLUGIN_HANDLED;
	}
	
	new sName[64]; /* server hostnames can be long */
	get_user_name(plr, sName, 63);
	scrim_print(0, "^x03%s^x01 :  %s the HideNSeek scrim!", sName, bScrim ? "started" : "stopped");
	
	if( bScrim )
	{
		if( g_ScrimType == SCRIM_NONE )
		{
			show_scrim_vote();
		}
		else
		{
			if( g_ScrimType == SCRIM_POINTS )
			{
				/* in case of an odd number, we need to round it up one */
				g_ScrimMaxRounds = floatround(get_pcvar_float(hnss_points_rounds) / 2.0, floatround_ceil) * 2;
				
				g_PointsKnife = get_pcvar_num(hnss_points_knife);
				g_PointsHeadshot = get_pcvar_num(hnss_points_headshot);
				g_PointsGrenade = get_pcvar_num(hnss_points_grenade);
				g_PointsKill = get_pcvar_num(hnss_points_kill);
				g_PointsSuicide = get_pcvar_num(hnss_points_suicide);
				g_PointsTeamKill = get_pcvar_num(hnss_points_teamkill);
				g_PointsRoundWin = get_pcvar_num(hnss_points_roundwin);
				g_PointsRoundLose = get_pcvar_num(hnss_points_roundlose);
			}
			else if( g_ScrimType == SCRIM_ROUNDS )
			{
				g_ScrimMaxRounds = get_pcvar_num(hnss_rounds_wins);
				g_ScrimMaxLosses = get_pcvar_num(hnss_rounds_losses);
				g_ScrimSaveWins = get_pcvar_num(hnss_rounds_savewins);
			}
			
			g_ScrimWinner = CS_TEAM_UNASSIGNED;
			g_ScrimRounds[HNS_TEAM_HIDER] = 0;
			g_ScrimRounds[HNS_TEAM_SEEKER] = 0;
			g_bScrimIsDraw = false;
			g_ScrimTeams[1] = HNS_TEAM_HIDER;
			g_ScrimTeams[2] = HNS_TEAM_SEEKER;
			g_ScrimTeamNums[HNS_TEAM_HIDER] = 1;
			g_ScrimTeamNums[HNS_TEAM_SEEKER] = 2;
			g_ScrimScores[HNS_TEAM_HIDER] = 0;
			g_ScrimScores[HNS_TEAM_SEEKER] = 0;
			
			g_bScrimOn = true;
			set_pcvar_num(sv_restart, 1);
		}
	}
	else
	{
		g_bScrimOn = false;
		g_ScrimType = SCRIM_NONE;
		set_pcvar_num(sv_restart, 1);
	}
	
	return PLUGIN_HANDLED;
}

public cmdScrimType(plr, level, cid)
{
	if( !cmd_access(plr, level, cid, 2) )
	{
		return PLUGIN_HANDLED;
	}
	
	if( !g_bHnsOn )
	{
		console_print(plr, "[HNS] HideNSeek must be on to set the scrim type!");
		return PLUGIN_HANDLED;
	}
	
	if( g_bScrimOn )
	{
		console_print(plr, "[HNS] You cannot change the scrim type during a scrim!");
		return PLUGIN_HANDLED;
	}
	
	if( task_exists(TASK_ID_SCRIMVOTE, 0) )
	{
		console_print(plr, "[HNS] A vote is already determining the scrim type!");
		return PLUGIN_HANDLED;
	}
	
	new sArg[2];
	read_argv(1, sArg, 1);
	new type = str_to_num(sArg);
	
	if( g_ScrimType == type )
	{
		console_print(plr, "[HNS] This is already the scrim type!");
		return PLUGIN_HANDLED;
	}
	
	new sName[64]; /* server hostnames can be long */
	get_user_name(plr, sName, 63);
	switch( type )
	{
		case SCRIM_ROUNDS: scrim_print(0, "^x03%s^x01 :  set the scrim type to Win %i Rounds!", sName, get_pcvar_num(hnss_rounds_wins));
		case SCRIM_POINTS: scrim_print(0, "^x03%s^x01 :  set the scrim type to Point System!", sName);
		default:
		{
			type = SCRIM_NONE;
			scrim_print(0, "^x03%s^x01 :  set the scrim type to none!", sName);
		}
	}
	
	g_ScrimType = type;
	
	return PLUGIN_HANDLED;
}

public cmdCaptains(plr, level, cid)
{
	if( !cmd_access(plr, level, cid, 1) )
	{
		return PLUGIN_HANDLED;
	}
	
	new players[32], pnum;
	for( new i = 1; i <= g_MaxPlayers; i++ )
	{
		if( g_bConnected[i] )
		{
			players[pnum++] = i;
		}
	}
	
	new rand = random(pnum);
	new captain1 = players[rand];
	
	for( new i = rand; i < pnum; i++ )
	{
		if( (i + 1) == pnum )
		{
			continue;
		}
		
		players[i] = players[i + 1];
	}
	
	new captain2 = (pnum > 0) ? players[random(--pnum)] : 0;
	
	new sName1[32], sName2[32];
	get_user_name(captain1, sName1, 31);
	if( captain2 )	get_user_name(captain2, sName2, 31);
	else		copy(sName2, 31, "Player Not Available");
	
	scrim_print(0, "Captains will be:^x03 %s^x01 and^x03 %s", sName1, sName2);
	
	return PLUGIN_HANDLED;
}

public cmdWarmup(plr, level, cid)
{
	if( !cmd_access(plr, level, cid, 2) )
	{
		return PLUGIN_HANDLED;
	}
	
	new sArg[2];
	read_argv(1, sArg, 1);
	new bool:bWarmup = bool:clamp(str_to_num(sArg), 0, 1);
	
	if( bWarmup == g_bWarmup )
	{
		console_print(plr, "[HNS] Warmup is already %s!", g_bWarmup ? "on" : "off");
		return PLUGIN_HANDLED;
	}
	
	if( bWarmup && !g_bHnsOn )
	{
		console_print(plr, "[HNS] HideNSeek must be on to start warmup!");
		return PLUGIN_HANDLED;
	}
	
	new sName[64]; /* server hostnames can be long */
	get_user_name(plr, sName, 63);
	hns_print(0, "^x03%s^x01 :  %s the HideNSeek warmup!", sName, bWarmup ? "started" : "stopped");
	
	set_pcvar_num(sv_restart, 1);
	
	return PLUGIN_HANDLED;
}

public cmdHelp(plr)
{
	if( file_exists(g_sHelpMotd) )
	{
		new sText[2500];
		
		new f = fopen(g_sHelpMotd, "rt"), sData[512];
		while( !feof(f) )
		{
			fgets(f, sData, 511);
			add(sText, 2499, sData, 0);
		}
		fclose(f);
		
		new sTeamChange[64];
		copy(sTeamChange, 63, "The teams will switch ");
		new info = get_pcvar_num(hns_teamchange);
		if( info > 0 )
		{
			format(sTeamChange, 63, "%safter %i rounds have ended", sTeamChange, info);
		}
		else
		{
			add(sTeamChange, 63, "when Seekers win the round");
		}
		
		new sHiderEquipment[512];
		if( get_pcvar_num(hns_hiders_knife) == 2 )
		{
			copy(sHiderEquipment, 511, "Broken knife<br>");
		}
		info = get_pcvar_num(hns_grenades[HNS_TEAM_HIDER]);
		new percent = get_pcvar_num(hns_grenades_percent[HNS_TEAM_HIDER]);
		if( info > 0 && percent > 0 )
		{
			format(sHiderEquipment, 511, "%s%i HE Grenade%s", sHiderEquipment, info, info == 1 ? g_sBlank : g_sS);
			if( percent < 100 )
			{
				format(sHiderEquipment, 511, "%s (%i%% chance per grenade)<br>", sHiderEquipment, percent);
			}
			else
			{
				add(sHiderEquipment, 511, "<br>", 0);
			}
		}
		info = get_pcvar_num(hns_flashbangs[HNS_TEAM_HIDER]);
		percent = get_pcvar_num(hns_flashbangs_percent[HNS_TEAM_HIDER]);
		if( info > 0 && percent > 0 )
		{
			format(sHiderEquipment, 511, "%s%i Flashbang%s", sHiderEquipment, info, info == 1 ? g_sBlank : g_sS);
			if( percent < 100 )
			{
				format(sHiderEquipment, 511, "%s (%i%% chance per flashbang)<br>", sHiderEquipment, percent);
			}
			else
			{
				add(sHiderEquipment, 511, "<br>", 0);
			}
		}
		info = get_pcvar_num(hns_smokegren[HNS_TEAM_HIDER]);
		percent = get_pcvar_num(hns_smokegren_percent[HNS_TEAM_HIDER]);
		if( info > 0 && percent > 0 )
		{
			format(sHiderEquipment, 511, "%s%i Smoke Grenade%s", sHiderEquipment, info, info == 1 ? g_sBlank : g_sS);
			if( percent < 100 )
			{
				format(sHiderEquipment, 511, "%s (%i%% chance per smoke grenade)<br>", sHiderEquipment, percent);
			}
			else
			{
				add(sHiderEquipment, 511, "<br>", 0);
			}
		}
		info = get_pcvar_num(hns_armor[HNS_TEAM_HIDER]);
		format(sHiderEquipment, 511, "%sArmor: %i", sHiderEquipment, info);
		
		new sSeekerEquipment[512];
		copy(sSeekerEquipment, 511, "A Knife");
		info = get_pcvar_num(hns_grenades[HNS_TEAM_SEEKER]);
		percent = get_pcvar_num(hns_grenades_percent[HNS_TEAM_SEEKER]);
		if( info > 0 && percent > 0 )
		{
			format(sSeekerEquipment, 511, "%s<br>%i HE Grenade%s", sSeekerEquipment, info, info == 1 ? g_sBlank : g_sS);
			if( percent < 100 )
			{
				format(sSeekerEquipment, 511, "%s (%i%% chance per grenade)", sSeekerEquipment, percent);
			}
		}
		info = get_pcvar_num(hns_flashbangs[HNS_TEAM_SEEKER]);
		percent = get_pcvar_num(hns_flashbangs_percent[HNS_TEAM_SEEKER]);
		if( info > 0 && percent > 0 )
		{
			format(sSeekerEquipment, 511, "%s<br>%i Flashbang%s", sSeekerEquipment, info, info == 1 ? g_sBlank : g_sS);
			if( percent < 100 )
			{
				format(sSeekerEquipment, 511, "%s (%i%% chance per flashbang)", sSeekerEquipment, percent);
			}
		}
		info = get_pcvar_num(hns_smokegren[HNS_TEAM_SEEKER]);
		percent = get_pcvar_num(hns_smokegren_percent[HNS_TEAM_SEEKER]);
		if( info > 0 && percent > 0 )
		{
			format(sSeekerEquipment, 511, "%s<br>%i Smoke Grenade%s", sSeekerEquipment, info, info == 1 ? g_sBlank : g_sS);
			if( percent < 100 )
			{
				format(sSeekerEquipment, 511, "%s (%i%% chance per smoke grenade)", sSeekerEquipment, percent);
			}
		}
		info = get_pcvar_num(hns_armor[HNS_TEAM_SEEKER]);
		format(sSeekerEquipment, 511, "%s<br>Armor: %i", sSeekerEquipment, info);
		
		
		format(sText, 2499, sText, PLUGIN_NAME, PLUGIN_VERSION, PLUGIN_AUTHOR, PLUGIN_NAME, g_sTeamNames[HNS_TEAM_HIDER], g_sTeamNames[HNS_TEAM_SEEKER], sTeamChange, sHiderEquipment, sSeekerEquipment);
		show_motd(plr, sText, "HideNSeek Help");
	}
	else
	{
		hns_print(plr, "^x03HideNSeek Help^x01 does not exist for this server.");
	}
	
	return get_pcvar_num(hns_visiblecommands) ? PLUGIN_CONTINUE : PLUGIN_HANDLED;
}

public cmdScrimHelp(plr)
{
	if( file_exists(g_sScrimMotd) )
	{
		new sText[3000];
		
		new f = fopen(g_sScrimMotd, "rt"), sData[512];
		while( !feof(f) )
		{
			fgets(f, sData, 511);
			add(sText, 2999, sData, 0);
		}
		fclose(f);
		
		new rounds = get_pcvar_num(hnss_rounds_wins);
		
		new sRounds[32];
		formatex(sRounds, 31, "%i round%s", rounds, (rounds != 1) ? "s in a row" : g_sBlank);
		
		new sSave[96];
		if( get_pcvar_num(hnss_rounds_savewins) && rounds > 1 )
		{
			copy(sSave,95, "<br>However, the amount of rounds you won will stay with you if you become hiders again!");
		}
		else
		{
			copy(sSave,95, "<br>The amount of rounds you won will reset and you will start over next time you are a hider!");
		}
		
		new losses = get_pcvar_num(hnss_rounds_losses), sLosses[96];
		if( losses )
		{
			formatex(sLosses, 95, "<br>After the teams switch %i time%s, the scrim will end in a draw.", losses, (losses != 1) ? g_sS : g_sBlank);
		}
		
		new sPoints[512], len;
		
		new points = get_pcvar_num(hnss_points_knife);
		if( points )
		{
			len += format(sPoints[len], 511-len, "Earn %i point%s for killing with a knife<br>", points, (points != 1) ? g_sS : g_sBlank);
		}
		
		points = get_pcvar_num(hnss_points_headshot);
		if( points )
		{
			len += format(sPoints[len], 511-len, "Earn %i extra point%s for your kill if you get a headshot!<br>", points, (points != 1) ? g_sS : g_sBlank);
		}
		
		points = get_pcvar_num(hnss_points_grenade);
		if( points )
		{
			len += format(sPoints[len], 511-len, "Earn %i point%s for killing with a grenade or frostgrenade!<br>", points, (points != 1) ? g_sS : g_sBlank);
		}
		
		points = get_pcvar_num(hnss_points_kill);
		if( points )
		{
			len += format(sPoints[len], 511-len, "Earn %i point%s for killing with some else that was already described<br>", points, (points != 1) ? g_sS : g_sBlank);
		}
		
		points = get_pcvar_num(hnss_points_suicide);
		if( points )
		{
			len += format(sPoints[len], 511-len, "Lose %i point%s for killing yourself<br>", points, (points != 1) ? g_sS : g_sBlank);
		}
		
		points = get_pcvar_num(hnss_points_teamkill);
		if( points )
		{
			len += format(sPoints[len], 511-len, "Lose %i point%s for killing your teammate!<br>", points, (points != 1) ? g_sS : g_sBlank);
		}
		
		points = get_pcvar_num(hnss_points_roundwin);
		if( points )
		{
			len += format(sPoints[len], 511-len, "Earn %i point%s for winning the round!<br>", points, (points != 1) ? g_sS : g_sBlank);
		}
		
		points = get_pcvar_num(hnss_points_roundlose);
		if( points )
		{
			len += format(sPoints[len], 511-len, "Lose %i point%s for losing the round<br>", points, (points != 1) ? g_sS : g_sBlank);
		}
		
		new ps_rounds = get_pcvar_num(hnss_points_rounds);
		
		format(sText, 2999, sText, rounds, (rounds != 1) ? g_sS : g_sBlank, sRounds, sRounds, sSave, sLosses, sPoints, ps_rounds, (ps_rounds != 1) ? g_sS : g_sBlank, ps_rounds, (ps_rounds != 1) ? g_sS : g_sBlank);
		
		show_motd(plr, sText, "HideNSeek Scrim Help");
	}
	else
	{
		scrim_print(plr, "^x03HideNSeek Scrim Help^x01 does not exist for this server.");
	}
	
	return get_pcvar_num(hns_visiblecommands) ? PLUGIN_CONTINUE : PLUGIN_HANDLED;
}

public cmdPoints(plr)
{
	if( g_bScrimOn )
	{
		switch( g_ScrimType )
		{
			case SCRIM_POINTS:
			{
				scrim_print(0, "Scrim scores:^x03 Team 1 [%i]^x01 ::^x03 Team 2 [%i]", g_ScrimScores[g_ScrimTeams[1]], g_ScrimScores[g_ScrimTeams[2]]);
			}
			case SCRIM_ROUNDS:
			{
				scrim_print(0, "Hiders have won^x03 %i / %i^x01 rounds!", g_ScrimRounds[HNS_TEAM_HIDER], g_ScrimMaxRounds);
			}
		}
	}
	else
	{
		scrim_print(plr, "There is no scrim taking place.");
	}
	
	return get_pcvar_num(hns_visiblecommands) ? PLUGIN_CONTINUE : PLUGIN_HANDLED;
}

public cmdRounds(plr)
{
	if( g_bScrimOn )
	{
		switch( g_ScrimType )
		{
			case SCRIM_POINTS:
			{
				new half = (g_ScrimMaxRounds / 2), rounds;
				if( g_ScrimRounds[HNS_TEAM_HIDER] < half )
				{
					rounds = half - g_ScrimRounds[HNS_TEAM_HIDER];
				}
				else
				{
					rounds = g_ScrimMaxRounds - g_ScrimRounds[HNS_TEAM_HIDER];
				}
				
				scrim_print(0, "There %s^x03 %i round%s^x01 left in the^x03 half.", (rounds != 1) ? "are" : "is", rounds, (rounds != 1) ? g_sS : g_sBlank);
				
				rounds = g_ScrimMaxRounds - g_ScrimRounds[HNS_TEAM_HIDER];
				scrim_print(0, "There %s^x03 %i round%s^x01 left in the^x03 scrim.", (rounds != 1) ? "are" : "is", rounds, (rounds != 1) ? g_sS : g_sBlank);
			}
			case SCRIM_ROUNDS:
			{
				new rounds = g_ScrimMaxRounds - g_ScrimRounds[HNS_TEAM_HIDER];
				scrim_print(0, "Hiders need^x03 %i round%s^x01 to win the scrim!", rounds, (rounds != 1) ? g_sS : g_sBlank);
			}
		}
	}
	else
	{
		scrim_print(plr, "There is no scrim taking place.");
	}
	
	return get_pcvar_num(hns_visiblecommands) ? PLUGIN_CONTINUE : PLUGIN_HANDLED;
}

public cmdTeam(plr)
{
	if( g_bScrimOn )
	{
		switch( g_ScrimType )
		{
			case SCRIM_POINTS:
			{
				scrim_print(plr, "You are on^x03 Team %i^x01!", g_ScrimTeamNums[cs_get_user_team(plr)]);
			}
			case SCRIM_ROUNDS:
			{
				new CsTeams:team = cs_get_user_team(plr);
				if( team == HNS_TEAM_HIDER )
				{
					scrim_print(plr, "You are on the^x03 Hiding^x01 team!");
				}
				else if( team == HNS_TEAM_SEEKER )
				{
					scrim_print(plr, "You are on the^x03 Seeking^x01 team!");
				}
				else
				{
					scrim_print(plr, "You are not on a scrim team!");
				}
			}
		}
	}
	else
	{
		scrim_print(plr, "There is no scrim taking place.");
	}
	
	return get_pcvar_num(hns_visiblecommands) ? PLUGIN_CONTINUE : PLUGIN_HANDLED;
}

public fwdClientCommandPost(plr)
{
	unregister_forward(FM_ClientCommand, g_FwdClientCommand_post, 1);
	
	g_bNonSpawnEvent[plr] = false;
	
	return FMRES_HANDLED;
}

public fwdSpawn(ent)
{
	if( !pev_valid(ent) || ent == g_HostageEnt )
	{
		return FMRES_IGNORED;
	}
	
	new sClass[32];
	pev(ent, pev_classname, sClass, 31);
	
	for( new i = 0; i < MAX_REMOVED_ENTITIES; i++ )
	{
		if( equal(sClass, g_sRemoveEntities[i]) )
		{
			engfunc(EngFunc_RemoveEntity, ent);
			return FMRES_SUPERCEDE;
		}
	}
	
	return FMRES_IGNORED;
}

public fwdTouch(booster, plr)
{
	if( !g_bHnsOn
	|| !pev_valid(booster) || !pev_valid(plr)
	|| !(0 < booster <= g_MaxPlayers) || !(0 < plr <= g_MaxPlayers)
	|| !g_bAlive[booster] || !g_bAlive[plr] )
	{
		return FMRES_IGNORED;
	}
	
	new boosting = get_pcvar_num(hns_noboosting);
	
	if( boosting == get_pcvar_num(hns_semiclip)
	|| boosting != 2 && !(boosting == 1 && cs_get_user_team(booster) == cs_get_user_team(plr)) )
	{
		return FMRES_IGNORED;
	}
	
	new Float:vBoosterOrigin[3], Float:vPlrOrigin[3];
	pev(booster, pev_origin, vBoosterOrigin);
	pev(plr, pev_origin, vPlrOrigin);
	
	if( !(49.0 < (vPlrOrigin[2] - vBoosterOrigin[2]) < 73.0) )
	{
		return FMRES_IGNORED;
	}
	
	// (bots as people: slapped for it the same - a bot on a teammate's head steps off by its keys, fwdCmdStart)
	switch( get_pcvar_num(hns_noboosting_punish) )
	{
		case 3:
		{
			handle_booster(booster);
			handle_booster(plr);
		}
		case 2:
		{
			handle_booster(booster);
		}
		case 1:
		{
			handle_booster(plr);
		}
	}
	
	return FMRES_IGNORED;
}

public fwdCmdStart(plr, ucHandle, seed)
{
	if( !g_bHnsOn || !g_bAlive[plr] )
	{
		return FMRES_IGNORED;
	}
	
	// Loner-Strike: a bot stood on a teammate's head (two crowding at a ladder or a hiding spot, not a boost) steps off
	// him by its keys, away from his middle - as a person does when the no-boosting slap starts
	if( is_user_bot(plr) )
	{
		new ge = pev(plr, pev_groundentity);
		if( 1 <= ge <= g_MaxPlayers && ge != plr && g_bAlive[ge] && cs_get_user_team(ge) == cs_get_user_team(plr) )
		{
			new Float:vMe[3], Float:vHim[3], Float:vAng[3];
			pev(plr, pev_origin, vMe);
			pev(ge, pev_origin, vHim);
			get_uc(ucHandle, UC_ViewAngles, vAng);
			new Float:ax = vMe[0] - vHim[0], Float:ay = vMe[1] - vHim[1], Float:al = floatsqroot(ax * ax + ay * ay);
			if( al < 4.0 )
			{
				ax = floatcos(float(plr * 47), degrees); ay = floatsin(float(plr * 47), degrees); al = 1.0;
			}
			ax /= al; ay /= al;
			new Float:fx = floatcos(vAng[1], degrees), Float:fy = floatsin(vAng[1], degrees);
			set_uc(ucHandle, UC_ForwardMove, (ax * fx + ay * fy) * 250.0);
			set_uc(ucHandle, UC_SideMove, (ax * fy - ay * fx) * 250.0);
			set_uc(ucHandle, UC_Buttons, get_uc(ucHandle, UC_Buttons) & ~(IN_JUMP | IN_DUCK));
			return FMRES_IGNORED;
		}
	}
	
	// CZ bot patch: the hide-time blindness is a client screen fade, so seeker
	// bots can't attack at all while the hide timer runs
	if( g_HideTimer > 0 && is_user_bot(plr) && cs_get_user_team(plr) == HNS_TEAM_SEEKER )
	{
		set_uc(ucHandle, UC_Buttons, get_uc(ucHandle, UC_Buttons) & ~(IN_ATTACK|IN_ATTACK2));
		return FMRES_IGNORED;
	}
	
	if( g_HbFlash[plr] && is_user_bot(plr) )
	{
		hnsbot_flash_cmd(plr, ucHandle);
	}
	else if( g_bChase && is_user_bot(plr) && cs_get_user_team(plr) == HNS_TEAM_HIDER && get_gametime() < g_fHcLeapUntil[plr] )
	{
		hnschase_leap_cmd(plr, ucHandle);
	}
	else if( g_bChase && g_HideTimer < 0 && is_user_bot(plr) && cs_get_user_team(plr) == HNS_TEAM_HIDER && g_HbState[plr] != HB_NONE )
	{
		hnschase_hop_cmd(plr, ucHandle);
	}
	
	if( hns_get_weapon(plr) != CSW_KNIFE )
	{
		return FMRES_IGNORED;
	}
	
	new CsTeams:team = cs_get_user_team(plr);
	
	if( team == HNS_TEAM_HIDER )
	{
		new button = get_uc(ucHandle, UC_Buttons);
		
		if( button&IN_ATTACK )
		{
			button &= ~IN_ATTACK;
		}
		if( button&IN_ATTACK2 )
		{
			button &= ~IN_ATTACK2;
		}
		
		set_uc(ucHandle, UC_Buttons, button);
		
		return FMRES_SUPERCEDE;
	}
	else if( team == HNS_TEAM_SEEKER )
	{
		if( g_bDisableSlash )
		{
			new button = get_uc(ucHandle, UC_Buttons);
			
			if( button&IN_ATTACK )
			{
				button &= ~IN_ATTACK;
				button |= IN_ATTACK2;
			}
			
			set_uc(ucHandle, UC_Buttons, button);
			
			return FMRES_SUPERCEDE;
		}
	}
	
	return FMRES_IGNORED;
}

public fwdSetModel(ent, sModel[])
{
	if( !g_bHnsOn )
	{
		return FMRES_IGNORED;
	}
	
	if( !pev_valid(ent) || !equal(sModel, "models/w_", 9) || equal(sModel, "models/w_weaponbox.mdl", 0) )
	{
		return FMRES_IGNORED;
	}
	
	new owner = pev(ent, pev_owner);
	if( !(0 < owner <= g_MaxPlayers) )
	{
		return FMRES_IGNORED;
	}
	
	new sClass[32];
	pev(ent, pev_classname, sClass, 31);
	
	if( equal(sClass, "weapon_shield", 0) )
	{
		set_pev(ent, pev_effects, EF_NODRAW);
		set_task(0.1, "taskRemoveShield", ent);
		
		return FMRES_IGNORED;
	}
	
	if( !equal(sClass, "weaponbox", 0) )
	{
		return FMRES_IGNORED;
	}
	
	for( new i = g_MaxPlayers + 1; i <= g_MaxEntities; i++ )
	{
		if( !pev_valid(i) )
		{
			continue;
		}
		
		if( pev(i, pev_owner) == ent )
		{
			dllfunc(DLLFunc_Think, ent);
			break;
		}
	}
	
	return FMRES_IGNORED;
}

public fwdClientKill(plr)
{
	if( !g_bHnsOn )
	{
		return FMRES_IGNORED;
	}
	
	if( get_pcvar_num(hns_disablekill) )
	{
		new Float:fGametime = get_gametime();
		if( fGametime >= g_fKillMsgDelay[plr] )
		{
			g_fKillMsgDelay[plr] = fGametime + 1.0;
			
			hns_print(plr, "You cannot kill yourself during HideNSeek!");
		}
		
		return FMRES_SUPERCEDE;
	}
	
	return FMRES_IGNORED;
}

public fwdPlayerPreThink(plr)
{
	if( !g_bHnsOn )
	{
		return FMRES_IGNORED;
	}
	
	new semiclip = get_pcvar_num(hns_semiclip);
	
	if( g_bAlive[plr] )
	{
		new CsTeams:team = cs_get_user_team(plr);
		if( g_HideTimer > 0 && team == HNS_TEAM_SEEKER )
		{
			set_pev(plr, pev_maxspeed, -1.0);
			set_pev(plr, pev_velocity, Float:{0.0, 0.0, 0.0});
			//set_pev(plr, pev_flags, pev(plr, pev_flags) | FL_FROZEN);
		}
		
		new footsteps = get_pcvar_num(hns_footsteps);
		if( footsteps && (footsteps == 3 || footsteps == _:team) )
		{
			set_pev(plr, pev_flTimeStepSound, 999);
		}
		
		if( get_pcvar_num(hns_noslowdown) )
		{
			set_pev(plr, pev_fuser2, 0.0);
		}
		
		if( g_bWarmup && get_pcvar_num(hns_warmup_godmode) )
		{
			fm_set_user_godmode(plr, 1);
		}
		
		if( semiclip )
		{
			// thanks Jon for code
			
			new target, body;
			get_user_aiming(plr, target, body, 9999);
			
			if( 0 < target <= g_MaxPlayers && g_bAlive[target] )
			{
				new CsTeams:targetTeam = cs_get_user_team(target);
				if( semiclip == 2 || targetTeam == team )
				{
					new sName[32];
					get_user_name(target, sName, 31);
					
					new sMessage[64];
					if( targetTeam == team )
					{
						formatex(sMessage, 63, "Friend: %s^nHealth: %i", sName, get_user_health(target));
					}
					else
					{
						formatex(sMessage, 63, "Enemy: %s", sName);
					}
					
					if( targetTeam == CS_TEAM_CT )
					{
						set_hudmessage(0, 63, 127, -1.0, -1.0, 0, 0.0, 0.1, 0.0, 0.0, -1);
					}
					else if( targetTeam == CS_TEAM_T )
					{
						set_hudmessage(127, 0, 0, -1.0, -1.0, 0, 0.0, 0.1, 0.0, 0.0, -1);
					}
					
					show_hudmessage(plr, "%s", sMessage);
				}
			}
		}
	}
	
	static LastThink, i;
	
	if( plr < LastThink ) // player think loop started again
	{
		for( i = 1; i <= g_MaxPlayers; i++ )
		{
			if( !g_bConnected[i] || !g_bAlive[i] )
			{
				g_bSolid[i] = false;
				continue;
			}
			
			g_Team[i] = cs_get_user_team(i);
			g_bSolid[i] = bool:(pev(i, pev_solid) == SOLID_SLIDEBOX);
		}
	}
	
	LastThink = plr;
	
	if( !g_bSolid[plr] || !semiclip )
	{
		return FMRES_IGNORED;
	}
	
	for( i = 1; i <= g_MaxPlayers; i++ )
	{
		if( !g_bSolid[i] || g_bRestoreSolid[i] || i == plr )
		{
			continue;
		}
		
		if( semiclip == 2 || g_Team[plr] == g_Team[i] )
		{
			set_pev(i, pev_solid, SOLID_NOT);
			g_bRestoreSolid[i] = true;
		}
	}
	
	return FMRES_IGNORED;
}

public fwdPlayerPostThink(plr)
{
	static i;
	
	for( i = 1; i <= g_MaxPlayers; i++ )
	{
		if( g_bRestoreSolid[i] )
		{
			set_pev(i, pev_solid, SOLID_SLIDEBOX);
			g_bRestoreSolid[i] = false;
		}
	}
	
	return FMRES_IGNORED;
}

public fwdAddToFullPackPost(es, e, ent, host, hostflags, player, pSet)
{
	if( !g_bHnsOn )
	{
		return FMRES_IGNORED;
	}
	
	if( player )
	{
		if( g_bSolid[host] && g_bSolid[ent] )
		{
			new semiclip = get_pcvar_num(hns_semiclip);
			if( semiclip == 2 || g_Team[host] == g_Team[ent] )
			{
				set_es(es, ES_Solid, SOLID_NOT);
				
				static Float:fOldAlpha;
				
				new Float:fAlpha = get_pcvar_float(hns_semiclip_alpha);
				if( fAlpha < 255.0 )
				{
					set_es(es, ES_RenderMode, kRenderTransAlpha);
					set_es(es, ES_RenderAmt, fAlpha);
				}
				else if( fOldAlpha < 255.0 )
				{
					set_es(es, ES_RenderMode, kRenderNormal);
					set_es(es, ES_RenderAmt, 16.0);
				}
				
				fOldAlpha = fAlpha;
			}
		}
	}
	
	return FMRES_IGNORED;
}

public fwdGetGameDescription()
{
	if( !g_bHnsOn )
	{
		return FMRES_IGNORED;
	}
	
	new sGameType[32];
	get_pcvar_string(hns_gametype, sGameType, 31);
	
	if( !strlen(sGameType) || had_older_version(sGameType) )
	{
		formatex(sGameType, 31, "HideNSeek v%s", PLUGIN_VERSION);
		
		set_pcvar_string(hns_gametype, sGameType);
	}
	
	forward_return(FMV_STRING, sGameType);
	return FMRES_SUPERCEDE;
}

public fwdHamPlayerSpawnPost(plr)
{
	if( is_user_bot(plr) && is_user_alive(plr) )
	{
		// ZBots buy through the game itself, past hns_disablebuy: leave them no money
		if( g_bHnsOn )
		{
			cs_set_user_money(plr, 0, 0);
		}
		fwdPlayerSpawn(plr);
	}
	
	return HAM_IGNORED;
}

// CZ bot patch: get_user_weapon() is stale for bots, read m_pActiveItem instead
hns_get_weapon(plr)
{
	new item = get_pdata_cbase(plr, 373, 5);
	return (item > 0 && pev_valid(item)) ? get_pdata_int(item, 43, 4) : 0;
}

public fwdPlayerSpawn(plr)
{
	g_bAlive[plr] = true;
	hnsbot_release(plr);
	g_fHbSpawnTime[plr] = get_gametime();
	g_HbFlees[plr] = 0;
	g_HbRuns[plr] = 0;
	g_HbSneaks[plr] = 0;
	g_bHbSneaking[plr] = false;
	g_fHbSneakAt[plr] = 0.0;
	g_fHbSeekDAt[plr] = 0.0;
	g_HbFlash[plr] = 0;
	g_fHbFlashNext[plr] = 0.0;
	g_HbFlashes[plr] = 0;

	if( !g_bHnsOn )
	{
		return PLUGIN_CONTINUE;
	}
	
	new CsTeams:team = cs_get_user_team(plr);
	if( team != HNS_TEAM_SEEKER && team != HNS_TEAM_HIDER )
	{
		return PLUGIN_CONTINUE;
	}
	
	if( !g_bFirstSpawn[plr] && !is_user_bot(plr) )
	{
		show_plugin_info(plr);
		
		set_task(360.0, "taskShowPluginInfo", TASK_ID_SHOWPLUGININFO + plr, g_sBlank, 0, g_sB, 0);
		
		g_bFirstSpawn[plr] = true;
	}
	
	set_task(0.3, "taskStripWeapons", plr + TASK_ID_STRIPWEAPONS, g_sBlank, 0, g_sBlank, 0);
	
	new param[2];
	param[0] = _:team;
	set_task(0.6, "taskGiveKnife", plr + TASK_ID_GIVEKNIFE, param, 2, g_sBlank, 0);
	set_task(0.9, "taskCheckModel", plr + TASK_ID_CHECKMODEL, param, 2, g_sBlank, 0);
	
	if( g_bWeaponsGiven )
	{
		set_task(0.6, "taskGiveWeapons", plr + TASK_ID_GIVEWEAPONS, param, 2, g_sBlank, 0);
	}
	
	if( g_bScrimOn && g_ScrimType == SCRIM_POINTS )
	{
		new CsTeams:team1 = g_ScrimTeams[1];
		new CsTeams:team2 = g_ScrimTeams[2];
		
		scrim_print(plr, "You are on^x03 Team %i^x01!", g_ScrimTeamNums[cs_get_user_team(plr)]);
		scrim_print(plr, "Scrim scores:^x03 Team 1 [%i]^x01 ::^x03 Team 2 [%i]", g_ScrimScores[team1], g_ScrimScores[team2]);
	}
	
	return PLUGIN_CONTINUE;
}

public fwdSetVoice(receiver, sender, bool:bListen)
{
	if( !g_bConnected[receiver]
	|| !g_bConnected[sender]
	|| receiver == sender
	|| !g_bScrimOn )
	{
		return FMRES_IGNORED;
	}
	
	if( cs_get_user_team(receiver) == cs_get_user_team(sender) )
	{
		engfunc(EngFunc_SetClientListening, receiver, sender, 1);
	}
	else
	{
		engfunc(EngFunc_SetClientListening, receiver, sender, 0);
	}
	
	return FMRES_SUPERCEDE;
}

public messageHideWeapon(msgid, dest, plr)
{
	if( !g_bHnsOn )
	{
		return PLUGIN_CONTINUE;
	}
	
	if( get_pcvar_num(hns_money) == 0 )
	{
		set_msg_arg_int(1, ARG_BYTE, get_msg_arg_int(1)|HIDE_MONEY);
	}
	
	return PLUGIN_CONTINUE;
}

public messageScreenFade(msgid, dest, plr)
{
	if( !g_bHnsOn )
	{
		return PLUGIN_CONTINUE;
	}
	
	new noflash = get_pcvar_num(hns_noflash);
	if( !noflash )
	{
		return PLUGIN_CONTINUE;
	}
	
	if( get_msg_arg_int(4) == 255 && get_msg_arg_int(5) == 255 && get_msg_arg_int(6) == 255 )
	{
		// flashbang
		
		if( noflash == _:cs_get_user_team(plr) )
		{
			return PLUGIN_HANDLED;
		}
	}
	
	return PLUGIN_CONTINUE;
}

public eventRestartAttempt()
{
	new players[32], pnum;
	get_players(players, pnum, g_sA);
	
	for( new i = 0; i < pnum; i++ )
	{
		g_bNonSpawnEvent[players[i]] = true;
	}
	
	return PLUGIN_CONTINUE;
}

public eventResetHUD(plr)
{
	if( g_bHnsOn && get_pcvar_num(hns_money) == 0 )
	{
		make_HideWeapon(plr, HIDE_MONEY);
	}
	
	if( is_user_alive(plr) )
	{
		if( g_bNonSpawnEvent[plr] )
		{
			g_bNonSpawnEvent[plr] = false;
		}
		else
		{
			fwdPlayerSpawn(plr);
		}
	}
	
	return PLUGIN_CONTINUE;
}

public eventMoney(plr)
{
	if( !g_bHnsOn )
	{
		return PLUGIN_CONTINUE;
	}
	
	new money = get_pcvar_num(hns_money);
	money = clamp(money, -1, 16000);
	
	if( money >= 0 )
	{
		cs_set_user_money(plr, money, 0);
	}
	if( money == 0 && g_OldMoney != 0 )
	{
		make_HideWeapon(plr, HIDE_MONEY);
	}
	
	g_OldMoney = money;
	
	return PLUGIN_HANDLED;
}

public eventNewRound()
{
	g_bWeaponsGiven = false;

	for( new plr = 1; plr <= g_MaxPlayers; plr++ )
	{
		hnsbot_release(plr);
	}

	if( !g_bHnsOn )
	{
		return PLUGIN_CONTINUE;
	}
	
	if( g_bDisableSlash )
	{
		new rounds = get_pcvar_num(hns_nubslash);
		if( rounds > 0 && g_RoundsLost >= rounds )
		{
			hns_print(0, "Seekers can now use nubslash after losing %i round%s!",\
				rounds, (rounds == 1) ? g_sBlank : "s in a row");
			
			g_bDisableSlash = false;
		}
	}
	
	g_HideTimer = get_pcvar_num(hns_hidetime);
	// (Chase at its weakest three learned levels: a longer start for the hiders - hns_green_me, small and open, its seekers
	// won 8 in 10 at the weakest level everything else allowed; the hiders there were caught by short chases, never far
	// enough apart to break sight)
	if( get_pcvar_num(hns_style) == 1 && hnschase_level_peek() >= 10 )
	{
		g_HideTimer += (hnschase_level_peek() - 9) * 2;
	}
	// (the walks from the spawns again each round: a ladder the bots found they can't get up last round counts now)
	g_bHbFloods = false;
	// (Chase: the seekers' slash from the first round - nobody plays chase stab-only)
	g_bChase = get_pcvar_num(hns_style) == 1;
	if( g_bChase )
	{
		g_bDisableSlash = false;
	}
	hnsseek_round_reset();
	
	return PLUGIN_CONTINUE;
}

public eventTerrWin()
{
	hnsseek_report();
	hnsseek_remember();
	hnschase_balance_step(false);
	if( g_bDisableSlash )
	{
		g_RoundsLost++;
	}
	
	return PLUGIN_CONTINUE;
}

public eventRestartRound()
{
	g_RoundsLost = 0;
	g_RoundsEnded = 0;
	g_bDisableSlash = true;
	
	g_bWeaponsGiven = false;
	
	g_HideTimer = -1;
	
	if( !g_bScrimOn
	|| g_ScrimType != SCRIM_ROUNDS
	|| !g_ScrimSaveWins )
	{
		g_ScrimRounds[HNS_TEAM_HIDER] = 0;
	}
	
	return PLUGIN_CONTINUE;
}

public eventCurWeapon(plr)
{
	if( !g_bHnsOn )
	{
		return PLUGIN_CONTINUE;
	}
	
	if( cs_get_user_team(plr) == HNS_TEAM_HIDER && get_pcvar_num(hns_hiders_knife) == 1 )
	{
		new sModel[32];
		
		pev(plr, pev_viewmodel2, sModel, 31);
		if( equali(sModel, g_sKnifeModel_v, 0) )
		{
			set_pev(plr, pev_viewmodel2, g_sBlank);
		}
		
		pev(plr, pev_weaponmodel2, sModel, 31);
		if( equali(sModel, g_sKnifeModel_w, 0) )
		{
			set_pev(plr, pev_weaponmodel2, g_sBlank);
		}
	}
	
	return PLUGIN_CONTINUE;
}

public TaskRespawn(plr)
{
	if( !is_user_connected(plr) || is_user_alive(plr) )
	{
		return;
	}
	
	// thanks GHW_Chronic & MeRcyLeZZ
	set_pev(plr, pev_deadflag, DEAD_RESPAWNABLE);
	dllfunc(DLLFunc_Think, plr);
}

// (hns_bot_debug 1: what hurts bots other than a knife - a fall, the anti-boost slap, the map - and from where)
public fwdHamTakeDamageBot(victim, inflictor, attacker, Float:fDamage, bits)
{
	if( !get_pcvar_num(hns_bot_debug) || !(1 <= victim <= g_MaxPlayers) || !is_user_bot(victim) || (attacker >= 1 && attacker <= g_MaxPlayers && attacker != victim) )
	{
		return HAM_IGNORED;
	}
	new Float:fHere[3];
	pev(victim, pev_origin, fHere);
	log_message("HNS_HURT bot=%d team=%d dmg=%.0f hp=%d bits=%d fall=%d at=%.0f %.0f %.0f state=%d brain=%d nav=%d seek=%d target=%d", victim, _:cs_get_user_team(victim), fDamage, get_user_health(victim), bits,
		(bits & DMG_FALL) != 0, fHere[0], fHere[1], fHere[2], g_HbState[victim], g_bPlBrain[victim], g_bHbBotNav ? botnav_status(victim) : -1, g_bHsOn[victim], g_HsTarget[victim]);
	return HAM_IGNORED;
}

public eventDeathMsg()
{
	new victim = read_data(2);
	g_bAlive[victim] = false;
	// (hns_bot_debug 1: a bot hider's end - hidden or on the run, how long hidden, how often it ran, how
	// near its part of the plan it hid)
	if( get_pcvar_num(hns_bot_debug) && victim >= 1 && victim <= g_MaxPlayers && is_user_bot(victim) && cs_get_user_team(victim) == HNS_TEAM_HIDER )
	{
		new Float:fNow = get_gametime(), Float:fHere[3];
		pev(victim, pev_origin, fHere);
		new Float:fPlan = (g_PlRound[victim] == g_PlRoundNo && g_PlN[victim] > 0) ? get_distance_f(fHere, g_fPl[victim][g_PlN[victim] - 1]) : -1.0;
		new killer = read_data(1), Float:fKiller[3];
		if( 1 <= killer <= g_MaxPlayers && killer != victim )
		{
			pev(killer, pev_origin, fKiller);
		}
		log_message("HNS_HIDER died bot=%d state=%d alive=%.0f hidden=%.0f fled=%d ran=%d sneaks=%d flashes=%d since_fled=%.0f plan_off=%.0f at=%.0f %.0f %.0f spot_off=%.0f killer=%d from=%.0f %.0f %.0f", victim, g_HbState[victim],
			fNow - g_fHbSpawnTime[victim], g_HbState[victim] == HB_HIDDEN ? fNow - g_fHbHiddenAt[victim] : -1.0, g_HbFlees[victim], g_HbRuns[victim], g_HbSneaks[victim], g_HbFlashes[victim],
			g_fHbFledAt[victim] > g_fHbSpawnTime[victim] ? fNow - g_fHbFledAt[victim] : -1.0, fPlan, fHere[0], fHere[1], fHere[2],
			get_distance_f(fHere, g_fHbSpot[victim]), killer, fKiller[0], fKiller[1], fKiller[2]);
	}
	
	if( g_bWarmup && get_pcvar_num(hns_warmup_respawn) )
	{
		set_task(1.0, "TaskRespawn", victim);
	}
	
	if( !g_bScrimOn
	|| g_ScrimType != SCRIM_POINTS )
	{
		return PLUGIN_CONTINUE;
	}
	
	new sNameVictim[32];
	get_user_name(victim, sNameVictim, 31);
	
	new CsTeams:vTeam = cs_get_user_team(victim);
	
	new killer = read_data(1);
	if( !killer || killer == victim )
	{
		g_ScrimScores[vTeam] -= g_PointsSuicide;
		
		scrim_print(0, "^x03%s^x01 lost^x03 %i point%s^x01 from their^x03 team's score^x01 for^x03 suiciding^x01!", sNameVictim, g_PointsSuicide, g_PointsSuicide == 1 ? "" : "s");
		
		return PLUGIN_CONTINUE;
	}
	
	new sNameKiller[32];
	get_user_name(killer, sNameKiller, 31);
	
	new CsTeams:kTeam = cs_get_user_team(killer);
	
	if( kTeam == vTeam )
	{
		g_ScrimScores[vTeam] -= g_PointsTeamKill;
		
		scrim_print(0, "^x03%s^x01 lost^x03 %i point%s^x01 from their^x03 team's score^x01 for^x03 killing a teammate^x01!", sNameKiller, g_PointsTeamKill, g_PointsKill == 1 ? "" : "s");
		
		return PLUGIN_CONTINUE;
	}
	
	new sWeapon[32];
	read_data(4, sWeapon, 31);
	
	if( equali(sWeapon, "grenade", 0) || equali(sWeapon, "frostgrenade", 0) )
	{
		g_ScrimScores[kTeam] += g_PointsGrenade;
		
		new sMessage[192]; /* vformat() only allows 3 arguments max ... lame */
		formatex(sMessage, 191, "^x03%s^x01 gained^x03 %i point%s^x01 for their^x03 team's score^x01 for^x03 killing %s with a %s^x01!", sNameKiller, g_PointsGrenade, g_PointsGrenade == 1 ? "" : "s", sNameVictim, sWeapon);
		scrim_print(0, "%s", sMessage);
		
		return PLUGIN_CONTINUE;
	}
	
	if( equali(sWeapon, "knife", 0) )
	{
		g_ScrimScores[kTeam] += g_PointsKnife;
		
		new sMessage[192];
		formatex(sMessage, 191, "^x03%s^x01 gained^x03 %i point%s^x01 for their^x03 team's score^x01 for^x03 killing %s with a knife!", sNameKiller, g_PointsKnife, g_PointsKnife == 1 ? "" : "s", sNameVictim);
		scrim_print(0, "%s", sMessage);
	}
	else
	{
		g_ScrimScores[kTeam] += g_PointsKill;
		
		new sMessage[192]; /* vformat() only allows 3 arguments max ... lame */
		formatex(sMessage, 191, "^x03%s^x01 gained^x03 %i point%s^x01 for their^x03 team's score^x01 for^x03 killing %s^x01!", sNameKiller, g_PointsKill, g_PointsKill == 1 ? "s" : "", sNameVictim);
		scrim_print(0, "%s", sMessage);
	}
	
	if( read_data(3) )
	{
		g_ScrimScores[kTeam] += g_PointsHeadshot;
		
		scrim_print(0, "^x03%s^x01 gained^x03 %d extra point%s^x01 for getting a^x03 headshot^x01!", sNameKiller, g_PointsHeadshot, g_PointsHeadshot == 1 ? "" : "s");
	}
	
	return PLUGIN_CONTINUE;
}

public logeventRoundStart()
{
	if( !g_bHnsOn )
	{
		if( g_bRemovedBreakables )
		{
			g_bRemovedBreakables = restore_entities(g_sClassBreakable);
		}
		
		return PLUGIN_CONTINUE;
	}
	
	if( get_pcvar_num(hns_removebreakables) )
	{
		g_bRemovedBreakables = remove_entities(g_sClassBreakable);
	}
	else if( g_bRemovedBreakables )
	{
		g_bRemovedBreakables = restore_entities(g_sClassBreakable);
	}
	
	if( get_pcvar_num(hns_removedoors) )
	{
		g_bRemovedDoors = remove_entities(g_sClassDoor);
		g_bRemovedDoorsRotating = remove_entities(g_sClassDoorRotating);
	}
	else
	{
		if( g_bRemovedDoors )
		{
			g_bRemovedDoors = restore_entities(g_sClassDoor);
		}
		
		if( g_bRemovedDoorsRotating )
		{
			g_bRemovedDoorsRotating = restore_entities(g_sClassDoorRotating);
		}
	}
	
	remove_task(TASK_ID_HIDETIMER, 0);
	set_task(0.0, "taskHideTimer", TASK_ID_HIDETIMER, g_sBlank, 0, g_sBlank, 0);
	
	hostage_hide_from_bots();
	remove_task(TASK_ID_HOSTAGENAME, 0);
	new Float:fRoundTime = get_cvar_float("mp_roundtime") * 60.0 - 2.0;
	set_task(floatmax(fRoundTime, 1.0), "taskHostageForRoundEnd", TASK_ID_HOSTAGENAME, g_sBlank, 0, g_sBlank, 0);
	remove_task(TASK_ID_ROUNDTIMEUP, 0);
	set_task(floatmax(fRoundTime + 3.5, 2.0), "taskRoundTimeUp", TASK_ID_ROUNDTIMEUP, g_sBlank, 0, g_sBlank, 0);
	
	if( !g_bScrimOn )
	{
		return PLUGIN_CONTINUE;
	}
	
	switch( g_ScrimType )
	{
		case SCRIM_ROUNDS:
		{
			if( g_ScrimWinner )
			{
				/* switch() statement gave me an error */
				if( g_ScrimWinner == HNS_TEAM_HIDER )
				{
					scrim_print(0, "^x03Hiders^x01 lost^x03 %i / %i^x01 rounds!", g_ScrimLosses[HNS_TEAM_SEEKER], g_ScrimMaxLosses);
					scrim_print(0, "The scrim is a draw!");
				}
				else if( g_ScrimWinner == HNS_TEAM_SEEKER )
				{
					scrim_print(0, "^x03Hiding team^x01 has won^x03 %i / %i^x01 rounds!", g_ScrimRounds[HNS_TEAM_HIDER], g_ScrimMaxRounds);
					scrim_print(0, "Hiding team has won!");
				}
				
				scrim_print(0, "^x03Turning off scrim mod.");
				
				g_bScrimOn = false;
				g_ScrimType = SCRIM_NONE;
				set_pcvar_num(sv_restart, 1);
			}
			else if( g_bRestartRound )
			{
				g_bRestartRound = false;
				set_pcvar_num(sv_restart, 1);
			}	
		}
		case SCRIM_POINTS:
		{
			if( g_ScrimWinner )
			{
				new CsTeams:team1 = g_ScrimTeams[1];
				new CsTeams:team2 = g_ScrimTeams[2];
				
				scrim_print(0, "Final scrim scores:^x03 Team 1 [%i]^x01 ::^x03 Team 2 [%i]", g_ScrimScores[team1], g_ScrimScores[team2]);
				scrim_print(0, "^x03Team %i^x01 has won!", g_ScrimTeamNums[g_ScrimWinner]);
				
				g_bScrimOn = false;
				g_ScrimType = SCRIM_NONE;
				set_pcvar_num(sv_restart, 1);
			}
			else if( g_bScrimIsDraw )
			{
				new CsTeams:team1 = g_ScrimTeams[1];
				new CsTeams:team2 = g_ScrimTeams[2];
				
				scrim_print(0, "Final scrim scores:^x03 Team 1 [%i]^x01 ::^x03 Team 2 [%i]", g_ScrimScores[team1], g_ScrimScores[team2]);
				scrim_print(0, "The scrim results in a tie!");
				
				g_bScrimOn = false;
				g_ScrimType = SCRIM_NONE;
				set_pcvar_num(sv_restart, 1);
			}
		}
	}
	
	return PLUGIN_CONTINUE;
}

public logeventRoundEnd()
{
	if( !g_bHnsOn )
	{
		return PLUGIN_CONTINUE;
	}

	// (for tests: how much of the map the bot seekers looked through)
	if( g_bHbBotNav && botnav_has_mesh() )
	{
		new bool:bSpots, looked;
		new count = min(hnsbot_candidate_count(bSpots), HS_MAX_CAND);
		for( new i = 0; i < count; i++ )
		{
			if( g_bHsChecked[i] )
			{
				looked++;
			}
		}
		log_message("HNS_SEEK looked at %d of %d hiding spots", looked, count);
	}
	
	remove_task(TASK_ID_HIDETIMER, 0);
	remove_task(TASK_ID_HOSTAGENAME, 0);
	remove_task(TASK_ID_ROUNDTIMEUP, 0);
	hostage_hide_from_bots();
	
	new sMessage[192];
	new CsTeams:winner = HNS_TEAM_SEEKER;
	
	new hider, seeker, hider_alive;
	get_hider_and_seeker(hider, seeker, hider_alive);
	
	if( hider_alive )
	{
		winner = HNS_TEAM_HIDER;
	}
	
	if( !hider || !seeker )
	{
		return PLUGIN_CONTINUE;
	}
	
	static const sTaskSwapTeams[] = "taskSwapTeams";
	
	++g_RoundsEnded;
	
	new teamchange = get_pcvar_num(hns_teamchange);
	if( teamchange && teamchange == g_RoundsEnded && !g_bScrimOn )
	{
		hns_print(0, "%i rounds have ended. Switching teams.", g_RoundsEnded);
		
		set_task(0.5, sTaskSwapTeams, TASK_ID_SWAPTEAMS, g_sBlank, 0, g_sBlank, 0);
	}
	
	static const sNoTeamChange[] = "^nNo Team Change";
	if( winner == HNS_TEAM_SEEKER )
	{
		copy(sMessage, 191, "Seekers Won Round");
		
		if( !teamchange && (!g_bScrimOn || g_ScrimType == SCRIM_ROUNDS) )
		{
			add(sMessage, 191, "^nSwitching Teams", 0);
			
			set_task(0.5, sTaskSwapTeams, TASK_ID_SWAPTEAMS, g_sBlank, 0, g_sBlank, 0);
		}
	}
	else if( winner == HNS_TEAM_HIDER )
	{
		copy(sMessage, 191, "Hiders Won Round");
		
		new frags = get_pcvar_num(hns_hiders_alivefrags);
		
		if( frags )
		{
			static Float:fFrags;
			for( new plr = 1; plr <= g_MaxPlayers; plr++ )
			{
				if( g_bConnected[plr] && g_bAlive[plr] && cs_get_user_team(plr) == HNS_TEAM_HIDER )
				{
					pev(plr, pev_frags, fFrags);
					set_pev(plr, pev_frags, fFrags + float(frags));
					
					hns_print(plr, "You earned %i frag%s for surviving the round!",\
						frags, (frags == 1) ? g_sBlank : g_sS);
				}
			}
		}
		
		if( !teamchange )
		{
			add(sMessage, 191, sNoTeamChange, 0);
		}
	}
	
	static red, green, blue;
	get_hud_colors(red, green, blue);
	set_hudmessage(red, green, blue, -1.0, -1.0, 0, 0.0, 5.0, 0.1, 0.2, 1);
	show_hudmessage(0, "%s", sMessage);
	
	g_bWeaponsGiven = false;
	
	if( !g_bScrimOn )
	{
		return PLUGIN_CONTINUE;
	}
	
	switch( g_ScrimType )
	{
		case SCRIM_ROUNDS:
		{
			/* switch() statement gave me an error */
			if( winner == HNS_TEAM_HIDER )
			{
				++g_ScrimRounds[HNS_TEAM_HIDER];
				
				if( g_ScrimMaxRounds )
				{
					scrim_print(0, "^x03Hiders^x01 have won^x03 %i / %i^x01 rounds!", g_ScrimRounds[HNS_TEAM_HIDER], g_ScrimMaxRounds);
					
					if( g_ScrimRounds[HNS_TEAM_HIDER] == g_ScrimMaxRounds )
					{
						g_ScrimWinner = HNS_TEAM_SEEKER;
					}
				}
			}
			else if( winner == HNS_TEAM_SEEKER && g_ScrimMaxLosses )
			{
				++g_ScrimLosses[HNS_TEAM_HIDER];
				
				scrim_print(0, "^x03Hiders^x01 have lost^x03 %i / %i^x01 rounds!", g_ScrimLosses[HNS_TEAM_HIDER], g_ScrimMaxLosses);
				
				scrim_print(0, "^x03Seekers^x01 won the round");
				scrim_print(0, "Switching teams.");
				
				g_bRestartRound = true;
				
				if( g_ScrimLosses[HNS_TEAM_HIDER] == g_ScrimMaxLosses )
				{
					g_ScrimWinner = HNS_TEAM_HIDER; /* seeking team won, but they will be hiders next round (team switching) */
				}
			}
		}
		case SCRIM_POINTS:
		{
			++g_ScrimRounds[HNS_TEAM_HIDER];
			
			new CsTeams:loser;
			if( winner == HNS_TEAM_HIDER )
			{
				loser = HNS_TEAM_SEEKER;
			}
			else if( winner == HNS_TEAM_SEEKER )
			{
				loser = HNS_TEAM_HIDER;
			}
			
			g_ScrimScores[loser] -= g_PointsRoundLose;
			g_ScrimScores[winner] += g_PointsRoundWin;
			
			new sTeam[CsTeams][16];
			formatex(sTeam[HNS_TEAM_HIDER], 15, "Team %i", g_ScrimTeamNums[HNS_TEAM_HIDER]);
			formatex(sTeam[HNS_TEAM_SEEKER], 15, "Team %i", g_ScrimTeamNums[HNS_TEAM_SEEKER]);
			
			new sMessageLose[192];
			formatex(sMessageLose, 191, "^x03%s^x01 lost^x03 %i point%s^x01 for^x03 losing^x01 the round!", "%s", g_ScrimTeamNums[loser], g_PointsRoundLose, g_PointsRoundLose == 1 ? "" : "s");
			
			new sMessageWin[192];
			formatex(sMessageWin, 191, "^x03%s^x01 gained^x03 %i point%s^x01 for^x03 winning^x01 the round!", "%s", g_ScrimTeamNums[winner], g_PointsRoundWin, g_PointsRoundWin == 1 ? "" : "s");
			
			new CsTeams:team;
			for( new plr = 1; plr <= g_MaxPlayers; plr++ )
			{
				if( !g_bConnected[plr] )
				{
					continue;
				}
				
				team = cs_get_user_team(plr);
				if( team == winner )
				{
					scrim_print(plr, sMessageWin, "Your team");
					scrim_print(plr, sMessageLose, sTeam[loser]);
				}
				else if( team == loser )
				{
					scrim_print(plr, sMessageWin, sTeam[winner]);
					scrim_print(plr, sMessageLose, "Your team");
				}
			}
			
			if( g_ScrimRounds[HNS_TEAM_HIDER] == g_ScrimMaxRounds )
			{
				if( g_ScrimScores[HNS_TEAM_HIDER] > g_ScrimScores[HNS_TEAM_SEEKER] )
				{
					g_ScrimWinner = HNS_TEAM_HIDER;
				}
				else if( g_ScrimScores[HNS_TEAM_SEEKER] > g_ScrimScores[HNS_TEAM_HIDER] )
				{
					g_ScrimWinner = HNS_TEAM_SEEKER;
				}
				else /* not one is greater than the other, so they are equal */
				{
					g_bScrimIsDraw = true;
				}
			}
			else if( g_ScrimRounds[HNS_TEAM_HIDER] == (g_ScrimMaxRounds / 2) ) /* half of the scrim has gone by, so swap the teams */
			{
				set_task(0.5, "taskSwapTeams", TASK_ID_SWAPTEAMS, "", 0, "", 0);
				
				scrim_print(0, "^x03Half^x01 of the scrim is over,^x03 switching teams^x01.");
			}
		}
	}
	
	return PLUGIN_CONTINUE;
}

public mnuScrimType(plr, menu, item)
{
	if( item == MENU_EXIT
	|| g_ScrimVoteTimer == 0 )
	{
		return PLUGIN_HANDLED;
	}
	
	new sInfo[2], _access, callback;
	menu_item_getinfo(menu, item, _access, sInfo, 1, "", 0, callback);
	
	new type = str_to_num(sInfo);
	g_ScrimVoteCount[type]++;
	
	if( get_pcvar_num(amx_vote_answers) )
	{
		new sName[32];
		get_user_name(plr, sName, 31);
		
		switch( type )
		{
			case SCRIM_ROUNDS: scrim_print(0, "^x03%s^x01 voted for^x03 Win %i Rounds", sName, get_pcvar_num(hnss_rounds_wins));
			case SCRIM_POINTS: scrim_print(0, "^x03%s^x01 voted for^x03 Point System", sName);
		}
	}
	
	g_bScrimVoted[plr] = true;
	
	if( check_last_vote(plr) )
	{
		g_ScrimVoteTimer = 1;
	}
	
	return PLUGIN_HANDLED;
}

public taskRemoveShield(ent)
{
	dllfunc(DLLFunc_Think, ent);
	
	return PLUGIN_CONTINUE;
}

public taskHideTimer()
{
	new seeker, hider;
	
	if( g_HideTimer <= 0 )
	{
		seeker = 1;
		hider = 1;
	}
	else
	{
		get_hider_and_seeker(hider, seeker);
	}
	
	static const sTaskHideTimer[] = "taskHideTimer";
	if( !hider || !seeker )
	{
		g_HideTimer = 0;
		set_task(0.0, sTaskHideTimer, TASK_ID_HIDETIMER, g_sBlank, 0, g_sBlank, 0);
		
		return PLUGIN_CONTINUE;
	}
	
	static CsTeams:team;
	
	if( g_HideTimer > 0 )
	{
		new sounds = get_pcvar_num(hns_timersounds);
		
		new sSound[16];
		num_to_word(g_HideTimer, sSound, 15);
		
		static blind_red, blind_green, blind_blue, blind_alpha;
		get_blind_colors(blind_red, blind_green, blind_blue, blind_alpha);
		
		static hud_red, hud_green, hud_blue;
		get_hud_colors(hud_red, hud_green, hud_blue);
		
		for( new plr = 1; plr <= g_MaxPlayers; plr++ )
		{
			if( !g_bConnected[plr] )
			{
				continue;
			}
			
			team = cs_get_user_team(plr);
			if( team == HNS_TEAM_SEEKER || team == HNS_TEAM_HIDER )
			{
				if( team == HNS_TEAM_SEEKER && g_bAlive[plr] )
				{
					make_ScreenFade(plr, 1.5, 1.5, blind_red, blind_green, blind_blue, blind_alpha);
					
					// CZ bot patch: bots ignore screen fades; make seeker bots really blind
					if( is_user_bot(plr) )
					{
						ExecuteHamB(Ham_CS_Player_Blind, plr, 1.2, 1.2, 1.2, 255);
					}
					
					/*set_pev(plr, pev_flags, pev(plr, pev_flags) | FL_FROZEN);
					set_pev(plr, pev_maxspeed, -1.0);*/
				}
				
				set_hudmessage(hud_red, hud_green, hud_blue, -1.0, -1.0, 0, 0.0, 1.1, 0.1, 0.1, 1);
				show_hudmessage(plr, "Hiders have %i seconds to hide!", g_HideTimer);
				
				if( sounds )
				{
					client_cmd(plr, "spk vox/%s.wav", sSound);
				}
			}
		}
		
		g_HideTimer--;
		set_task(1.0, sTaskHideTimer, TASK_ID_HIDETIMER, g_sBlank, 0, g_sBlank, 0);
	}
	else if( g_HideTimer == 0 )
	{
		static hud_red, hud_green, hud_blue;
		get_hud_colors(hud_red, hud_green, hud_blue);
		
		static param[2];
		for( new plr = 1; plr <= g_MaxPlayers; plr++ )
		{
			if( !g_bConnected[plr] )
			{
				continue;
			}
			
			team = cs_get_user_team(plr);
			if( team == HNS_TEAM_SEEKER || team == HNS_TEAM_HIDER )
			{
				if( team == HNS_TEAM_SEEKER && g_bAlive[plr] )
				{
					make_ScreenFade(plr, 0.0, 0.0, 0, 0, 0, 255);
					
					cs_reset_user_maxspeed(plr);
					//set_pev(plr, pev_flags, pev(plr, pev_flags) & ~FL_FROZEN);
				}
				
				set_hudmessage(hud_red, hud_green, hud_blue, -1.0, -1.0, 0, 0.0, 3.0, 0.1, 0.1, 1);
				show_hudmessage(plr, "Ready Or Not, Here We Come!");
				
				param[0] = _:team;
				taskGiveWeapons(param, plr + TASK_ID_GIVEWEAPONS);
			}
		}
		
		g_bWeaponsGiven = true;
		
		g_HideTimer--;
		set_task(1.0, sTaskHideTimer, TASK_ID_HIDETIMER, g_sBlank, 0, g_sBlank, 0);
	}
	else
	{
		for( new plr = 1; plr <= g_MaxPlayers; plr++ )
		{
			if( !g_bConnected[plr] )
			{
				continue;
			}
			
			if( g_bAlive[plr] && cs_get_user_team(plr) == HNS_TEAM_SEEKER )
			{
				make_ScreenFade(plr, 0.0, 0.0, 0, 0, 0, 255);
				
				cs_reset_user_maxspeed(plr);
				//set_pev(plr, pev_flags, pev(plr, pev_flags) & ~FL_FROZEN);
			}
		}
	}
	
	return PLUGIN_CONTINUE;
}

// Loner-Strike: on ReGameDLL the time running out never found the renamed hostage, so the round
// went on and on (the hiders could never win; seen in bot sims, rounds of 7+ minutes). The time
// is up (the round end above would have come by now): the hiders win, through ReGameDLL's
// endround command
public taskRoundTimeUp()
{
	if( g_bHnsOn && get_cvar_pointer("mp_give_player_c4") )
	{
		server_cmd("endround T");
	}
}

public taskHostageForRoundEnd()
{
	if( pev_valid(g_HostageEnt) )
	{
		set_pev(g_HostageEnt, pev_classname, "hostage_entity");
	}
}

hostage_hide_from_bots()
{
	if( pev_valid(g_HostageEnt) )
	{
		set_pev(g_HostageEnt, pev_classname, get_cvar_num("hns_bot_hostagefix") ? "hns_hostage" : "hostage_entity");
	}
}

public taskStripWeapons(plr)
{
	plr -= TASK_ID_STRIPWEAPONS;
	
	fm_strip_user_weapons(plr);
	
	return PLUGIN_CONTINUE;
}

public taskGiveKnife(param[], plr)
{
	plr -= TASK_ID_GIVEKNIFE;
	
	new CsTeams:team = CsTeams:param[0];
	
	if( team != HNS_TEAM_HIDER || get_pcvar_num(hns_hiders_knife))
	{
		fm_give_item(plr, "weapon_knife");
	}
	
	return PLUGIN_CONTINUE;
}

public taskGiveWeapons(param[], plr)
{
	plr -= TASK_ID_GIVEWEAPONS;
	
	new CsTeams:team = CsTeams:param[0];
	if( team != HNS_TEAM_HIDER && team != HNS_TEAM_SEEKER )
	{
		return PLUGIN_CONTINUE;
	}
	
	chance(plr, get_pcvar_num(hns_grenades[team]), get_pcvar_num(hns_grenades_percent[team]),"weapon_hegrenade", CSW_HEGRENADE, "HE Grenade");
	chance(plr, get_pcvar_num(hns_flashbangs[team]), get_pcvar_num(hns_flashbangs_percent[team]), "weapon_flashbang", CSW_FLASHBANG, "Flashbang");
	chance(plr, get_pcvar_num(hns_smokegren[team]), get_pcvar_num(hns_smokegren_percent[team]), "weapon_smokegrenade", CSW_SMOKEGRENADE, "Smoke Grenade");
	
	new num = get_pcvar_num(hns_armor[team]);
	num = clamp(num, 0, 100);
	
	switch( num )
	{
		case 0:
		{
			cs_set_user_armor(plr, 0, CS_ARMOR_NONE);
		}
		case 1..99:
		{
			cs_set_user_armor(plr, num, CS_ARMOR_KEVLAR);
		}
		case 100:
		{
			cs_set_user_armor(plr, num, CS_ARMOR_VESTHELM);
		}
	}
	
	return PLUGIN_CONTINUE;
}

public taskCheckModel(param[], plr)
{
	plr -= TASK_ID_CHECKMODEL;
	
	new CsTeams:team = CsTeams:param[0];
	
	if( team == HNS_TEAM_SEEKER || team == HNS_TEAM_HIDER )
	{
		new CsTeams:otherteam = (team == HNS_TEAM_HIDER) ? HNS_TEAM_SEEKER : HNS_TEAM_HIDER;
		
		new sModel[32];
		cs_get_user_model(plr, sModel, 31);
		
		for( new i = 0; i < 4; i++ )
		{
			if( equal(sModel, g_sAllModels[otherteam][i], 0) )
			{
				cs_set_user_model(plr, g_sDefaultModels[team]);
				break;
			}
		}
	}
	
	return PLUGIN_CONTINUE;
}

public taskSwapTeams(taskid)
{
	static CsTeams:team;
	
	if( g_bScrimOn )
	{
		static temp;
		
		if( g_ScrimType == SCRIM_POINTS )
		{
			temp = g_ScrimScores[HNS_TEAM_HIDER];
			g_ScrimScores[HNS_TEAM_HIDER] = g_ScrimScores[HNS_TEAM_SEEKER];
			g_ScrimScores[HNS_TEAM_SEEKER] = temp;
			
			temp = g_ScrimTeamNums[HNS_TEAM_HIDER];
			g_ScrimTeamNums[HNS_TEAM_HIDER] = g_ScrimTeamNums[HNS_TEAM_SEEKER];
			g_ScrimTeamNums[HNS_TEAM_SEEKER] = temp;
			
			team = g_ScrimTeams[1];
			g_ScrimTeams[1] = g_ScrimTeams[2];
			g_ScrimTeams[2] = team;
		}
		else if( g_ScrimType == SCRIM_ROUNDS )
		{
			if( !g_ScrimSaveWins )
			{
				g_ScrimRounds[HNS_TEAM_HIDER] = 0;
				g_ScrimRounds[HNS_TEAM_SEEKER] = 0;
			}
			else
			{
				temp = g_ScrimRounds[HNS_TEAM_HIDER];
				g_ScrimRounds[HNS_TEAM_HIDER] = g_ScrimRounds[HNS_TEAM_SEEKER];
				g_ScrimRounds[HNS_TEAM_SEEKER] = temp;
			}
		}
	}
	
	for( new plr = 1; plr <= g_MaxPlayers; plr++ )
	{
		if( !g_bConnected[plr] )
		{
			continue;
		}
		
		team = cs_get_user_team(plr);
		if( team == HNS_TEAM_HIDER )
		{
			cs_set_user_team(plr, HNS_TEAM_SEEKER, HNS_MODEL_SEEKER);
			
			emake_TeamInfo(plr, g_sTeamInfo[HNS_TEAM_SEEKER]); /* let other plugins know that the player changed teams */
		}
		else if( team == HNS_TEAM_SEEKER )
		{
			cs_set_user_team(plr, HNS_TEAM_HIDER, HNS_MODEL_HIDER);
			
			emake_TeamInfo(plr, g_sTeamInfo[HNS_TEAM_HIDER]); /* let other plugins know that the player changed teams */
		}
	}
	
	g_RoundsLost = 0;
	g_RoundsEnded = 0;
	g_bDisableSlash = true;
	
	return 1;
}

public taskSetLights()
{
	if( !g_bHnsOn )
	{
		if( !equali(g_sLights, g_sLightsNormal) )
		{
			set_lights(g_sLightsNormal);
		}
	}
	else
	{
		new sLights[16];
		get_pcvar_string(hns_lights, sLights, 15);
		
		if( !equali(g_sLights, sLights) )
		{
			if( !strlen(sLights) )
			{
				set_lights(g_sLightsNormal);
				set_pcvar_string(hns_lights, g_sLightsNormal);
			}
			else
			{
				set_lights(sLights);
			}
		}
	}
	
	return PLUGIN_CONTINUE;
}

public taskShowPluginInfo(plr)
{
	if( g_bHnsOn )
	{
		show_plugin_info(plr - TASK_ID_SHOWPLUGININFO);
	}
	
	return PLUGIN_CONTINUE;
}

public taskScrimVote(aMenu[])
{
	if( !--g_ScrimVoteTimer )
	{
		remove_task(TASK_ID_SCRIMVOTE, 0);
		
		for( new plr = 1; plr <= g_MaxPlayers; plr++ )
		{
			if( !g_bScrimVoted[plr] )
			{
				menu_cancel(plr); /* block any more menu key pressing */
				
				client_cmd(plr, "slot1"); /* remove menu from player's screen */
			}
		}
		
		menu_destroy(aMenu[0]);
		
		new rounds = get_pcvar_num(hnss_rounds_wins);
		scrim_print(0, "Vote result:^x03 Win %i Rounds^x01 [^x03%i^x01] -^x03 Point System^x01 [^x03%i^x01]", rounds, g_ScrimVoteCount[SCRIM_ROUNDS], g_ScrimVoteCount[SCRIM_POINTS]);
		
		new best;
		
		if( g_ScrimVoteCount[SCRIM_ROUNDS] > g_ScrimVoteCount[SCRIM_POINTS] )
		{
			best = SCRIM_ROUNDS;
			scrim_print(0, "The scrim type will be^x03 Win %i Rounds^x01!", rounds);
		}
		else if( g_ScrimVoteCount[SCRIM_POINTS] > g_ScrimVoteCount[SCRIM_ROUNDS] )
		{
			best = SCRIM_POINTS;
			scrim_print(0, "The scrim type will be^x03 Point System^x01!");
		}
		else /* not one is greater than the other, so they are equal */
		{
			best = random_num(1, SCRIM_TYPES-1);
			
			new sWinner[16];
			switch( best )
			{
				case SCRIM_ROUNDS: formatex(sWinner, 15, "Win %i Rounds", rounds);
				case SCRIM_POINTS: copy(sWinner, 15, "Point System");
			}
			
			scrim_print(0, "^x03The votes are a tie!^x01 The random generator chooses^x03 %s^x01!", sWinner);
		}
		
		if( best == SCRIM_POINTS )
		{
			/* in case of an odd number, we need to round it up one */
			g_ScrimMaxRounds = floatround(get_pcvar_float(hnss_points_rounds) / 2.0, floatround_ceil) * 2;
			
			g_PointsKnife = get_pcvar_num(hnss_points_knife);
			g_PointsHeadshot = get_pcvar_num(hnss_points_headshot);
			g_PointsGrenade = get_pcvar_num(hnss_points_grenade);
			g_PointsKill = get_pcvar_num(hnss_points_kill);
			g_PointsSuicide = get_pcvar_num(hnss_points_suicide);
			g_PointsTeamKill = get_pcvar_num(hnss_points_teamkill);
			g_PointsRoundWin = get_pcvar_num(hnss_points_roundwin);
			g_PointsRoundLose = get_pcvar_num(hnss_points_roundlose);
		}
		else if( best == SCRIM_ROUNDS )
		{
			g_ScrimMaxRounds = rounds;
			g_ScrimMaxLosses = get_pcvar_num(hnss_rounds_losses);
			g_ScrimSaveWins = get_pcvar_num(hnss_rounds_savewins);
		}
		
		g_ScrimType = best;
		g_ScrimWinner = CS_TEAM_UNASSIGNED;
		g_ScrimRounds[HNS_TEAM_HIDER] = 0;
		g_ScrimRounds[HNS_TEAM_SEEKER] = 0;
		g_bScrimIsDraw = false;
		g_ScrimTeams[1] = HNS_TEAM_HIDER;
		g_ScrimTeams[2] = HNS_TEAM_SEEKER;
		g_ScrimTeamNums[HNS_TEAM_HIDER] = 1;
		g_ScrimTeamNums[HNS_TEAM_SEEKER] = 2;
		g_ScrimScores[HNS_TEAM_HIDER] = 0;
		g_ScrimScores[HNS_TEAM_SEEKER] = 0;
		
		g_bScrimOn = true;
		set_pcvar_num(sv_restart, 1);
	}
	else
	{
		new sTitle[32];
		formatex(sTitle, 31, "Choose a scrim type \r[\w%i\r]", g_ScrimVoteTimer);
		
		new menu = aMenu[0];
		menu_setprop(menu, MPROP_TITLE, sTitle);
		
		for( new plr = 1; plr <= g_MaxPlayers; plr++ )
		{
			if( !g_bScrimVoted[plr] )
			{
				menu_display(plr, menu, 0);
			}
		}
	}
	
	return PLUGIN_CONTINUE;
}

public taskExecuteConfig()
{
	new sConfig[64];
	get_configsdir(sConfig, 63);
	add(sConfig, 63, "/hidenseek.cfg", 0);
	
	if( file_exists(sConfig) )
	{
		// Loner-Strike: was exec + server_exec(). Running the whole command queue here can run a map change
		// waiting in it inside this call and crash the server when it returns; the cfg's cvars are set now instead
		ls_apply_cfg(sConfig);
		
		set_task(1.0, "TaskCheckOldVersion");
	}
	else
	{
		make_config(sConfig, true);
		
		register_forward(FM_GetGameDescription, "fwdGetGameDescription", 0);
	}
}

public TaskCheckOldVersion()
{
	new sValue[32];
	get_pcvar_string(hns_gametype, sValue, 31);
	
	if( had_older_version(sValue) || is_config_old() )
	{
		formatex(sValue, 31, "HideNSeek v%s", PLUGIN_VERSION);
		set_pcvar_string(hns_gametype, sValue);
		
		set_task(1.0, "TaskResetConfig");
	}
	else
	{
		register_forward(FM_GetGameDescription, "fwdGetGameDescription", 0);
	}
}

public TaskResetConfig()
{
	new sConfig[64];
	get_configsdir(sConfig, 63);
	add(sConfig, 63, "/hidenseek.cfg", 0);
	
	//delete_file(sConfig);
	make_config(sConfig, false);
	
	register_forward(FM_GetGameDescription, "fwdGetGameDescription", 0);
}

bool:had_older_version(const sGameType[])
{
	new bool:bOld = false;
	
	new sTemp[32];
	formatex(sTemp, 31, "HideNSeek v%s", PLUGIN_VERSION);
	
	if( !equali(sTemp, sGameType) )
	{
		new Float:version = str_to_float(PLUGIN_VERSION);
		for( new Float:i = 2.0; i < version; i += 0.1 )
		{
			formatex(sTemp, 31, "HideNSeek v%.1f", i);
			
			if( equali(sTemp, sGameType) )
			{
				bOld = true;
				break;
			}
		}
	}
	
	return bOld;
}

bool:is_config_old()
{
	new sConfig[64];
	get_configsdir(sConfig, 63);
	add(sConfig, 63, "/hidenseek.cfg", 0);
	
	new f = fopen(sConfig, "rt");
	new data[128];
	
	while( !feof(f) )
	{
		fgets(f, data, sizeof(data) - 1);
		
		if( containi(data, "hns_warmup") != -1 )
		{
			fclose(f);
			
			return false;
		}
	}
	
	fclose(f);
	
	return true;
}

make_config(const sConfig[], bool:bCheckVersion)
{
	new f = fopen(sConfig, "wt");
	
	fputs(f, "// This is where all the cvars go for HideNSeek^n// Information about the cvars can be found at: http://forums.alliedmods.net/showthread.php?t=65370^n^n");
	
	new sValue[32]; // any string needed from a cvar
	
	fprintf(f, "hns_footsteps %i^n", get_pcvar_num(hns_footsteps));
	fprintf(f, "hns_money %i^n", get_pcvar_num(hns_money));
	fprintf(f, "hns_nubslash %i^n", get_pcvar_num(hns_nubslash));
	fprintf(f, "hns_disablebuy %i^n", get_pcvar_num(hns_disablebuy));
	fprintf(f, "hns_hidetime %i^n", get_pcvar_num(hns_hidetime));
	fprintf(f, "hns_timersounds %i^n", get_pcvar_num(hns_timersounds));
	fprintf(f, "hns_noslowdown %i^n", get_pcvar_num(hns_noslowdown));
	fprintf(f, "hns_teamchange %i^n", get_pcvar_num(hns_teamchange));
	fprintf(f, "hns_disablekill %i^n", get_pcvar_num(hns_disablekill));
	fprintf(f, "hns_chooseteam %i^n", get_pcvar_num(hns_chooseteam));
	fprintf(f, "hns_semiclip %i^n", get_pcvar_num(hns_semiclip));
	fprintf(f, "hns_semiclip_alpha %i^n", get_pcvar_num(hns_semiclip_alpha));
	fprintf(f, "hns_noflash %i^n", get_pcvar_num(hns_noflash));
	fprintf(f, "hns_removebreakables %i^n", get_pcvar_num(hns_removebreakables));
	fprintf(f, "hns_removedoors %i^n", get_pcvar_num(hns_removedoors));
	fprintf(f, "hns_visiblecommands %i^n", get_pcvar_num(hns_visiblecommands));
	fprintf(f, "hns_noboosting %i^n", get_pcvar_num(hns_noboosting));
	fprintf(f, "hns_noboosting_punish %i^n", get_pcvar_num(hns_noboosting_punish));
	fprintf(f, "hns_noboosting_damage %i^n", get_pcvar_num(hns_noboosting_damage));
	fprintf(f, "hns_noboosting_interval %.4f^n", get_pcvar_float(hns_noboosting_interval));
	get_pcvar_string(hns_blindcolors, sValue, 31);
	fprintf(f, "hns_blindcolors ^"%s^"^n", sValue);
	get_pcvar_string(hns_hudcolors, sValue, 31);
	fprintf(f, "hns_hudcolors ^"%s^"^n", sValue);
	get_pcvar_string(hns_lights, sValue, 31);
	fprintf(f, "hns_lights ^"%s^"^n", sValue);
	
	get_pcvar_string(hns_gametype, sValue, 31);
	if( bCheckVersion )
	{
		if( had_older_version(sValue) )
		{
			formatex(sValue, 31, "HideNSeek v%s", PLUGIN_VERSION);
		}
	}
	fprintf(f, "hns_gametype ^"%s^"^n", sValue);
	
	get_pcvar_string(hns_prefix, sValue, 31);
	fprintf(f, "hns_prefix ^"%s^"^n", sValue);
	fprintf(f, "hns_warmup_godmode %i^n", get_pcvar_num(hns_warmup_godmode));
	fprintf(f, "hns_warmup_respawn %i^n^n", get_pcvar_num(hns_warmup_respawn));
	
	new sTeams[CsTeams][16];
	copy(sTeams[HNS_TEAM_HIDER], 15, "hiders");
	copy(sTeams[HNS_TEAM_SEEKER], 15, "seekers");
	fprintf(f, "hns_hiders_knife %i^n", get_pcvar_num(hns_hiders_knife));
	fprintf(f, "hns_hiders_alivefrags %i^n", get_pcvar_num(hns_hiders_alivefrags));
	for( new CsTeams:team = HNS_TEAM_HIDER; team < CS_TEAM_SPECTATOR; team++ )
	{
		fprintf(f, "hns_%s_grenades %i^n", sTeams[team], get_pcvar_num(hns_grenades[team]));
		fprintf(f, "hns_%s_grenades_percent %i^n", sTeams[team], get_pcvar_num(hns_grenades_percent[team]));
		fprintf(f, "hns_%s_flashbangs %i^n", sTeams[team], get_pcvar_num(hns_flashbangs[team]));
		fprintf(f, "hns_%s_flashbangs_percent %i^n", sTeams[team], get_pcvar_num(hns_flashbangs_percent[team]));
		fprintf(f, "hns_%s_smokegren %i^n", sTeams[team], get_pcvar_num(hns_smokegren[team]));
		fprintf(f, "hns_%s_smokegren_percent %i^n", sTeams[team], get_pcvar_num(hns_smokegren_percent[team]));
		fprintf(f, "hns_%s_armor %i^n^n", sTeams[team], get_pcvar_num(hns_armor[team]));
	}
	
	get_pcvar_string(hnss_prefix, sValue, 31);
	fprintf(f, "hnss_prefix ^"%s^"^n", sValue);
	fprintf(f, "hnss_vote_timer %i^n^n", get_pcvar_num(hnss_vote_timer));
	
	fprintf(f, "hnss_rounds_wins %i^n", get_pcvar_num(hnss_rounds_wins));
	fprintf(f, "hnss_rounds_losses %i^n", get_pcvar_num(hnss_rounds_losses));
	fprintf(f, "hnss_rounds_savewins %i^n^n", get_pcvar_num(hnss_rounds_savewins));
	
	fprintf(f, "hnss_points_knife %i^n", get_pcvar_num(hnss_points_knife));
	fprintf(f, "hnss_points_headshot %i^n", get_pcvar_num(hnss_points_headshot));
	fprintf(f, "hnss_points_grenade %i^n", get_pcvar_num(hnss_points_grenade));
	fprintf(f, "hnss_points_kill %i^n", get_pcvar_num(hnss_points_kill));
	fprintf(f, "hnss_points_suicide %i^n", get_pcvar_num(hnss_points_suicide));
	fprintf(f, "hnss_points_teamkill %i^n", get_pcvar_num(hnss_points_teamkill));
	fprintf(f, "hnss_points_roundwin %i^n", get_pcvar_num(hnss_points_roundwin));
	fprintf(f, "hnss_points_roundwin %i^n", get_pcvar_num(hnss_points_roundwin));
	fprintf(f, "hnss_points_rounds %i", get_pcvar_num(hnss_points_rounds));
	
	fclose(f);
}

register_say_command(const sCommand[], const sHandle[], const flags=-1, const sDescription[]="", const FlagManager=-1)
{
	new sTemp[64];
	
	formatex(sTemp, 63, "say /%s", sCommand);
	register_clcmd(sTemp, sHandle, flags, sDescription, FlagManager);
	
	formatex(sTemp, 63, "say .%s", sCommand);
	register_clcmd(sTemp, sHandle, flags, sDescription, FlagManager);
	
	formatex(sTemp, 63, "say_team /%s", sCommand);
	register_clcmd(sTemp, sHandle, flags, sDescription, FlagManager);
	
	formatex(sTemp, 63, "say_team .%s", sCommand);
	register_clcmd(sTemp, sHandle, flags, sDescription, FlagManager);
}

handle_booster(plr)
{
	new sPrefix[16];
	new Float:fGametime = get_gametime();
	new Float:fInterval = get_pcvar_float(hns_noboosting_interval);
	get_pcvar_string(hns_prefix, sPrefix, 15);
	
	if( fGametime >= g_fBoostPunishDelay[plr] )
	{
		punish_booster(plr);
		g_fBoostPunishDelay[plr] = fGametime + fInterval;
	}
	
	if( fGametime >= g_fBoostMessageDelay[plr] )
	{
		set_hudmessage(255, 50, 50, -1.0, 0.6, 1, 3.0, 3.0, 0.1, 0.1, -1);
		ShowSyncHudMsg(plr, g_BoostHud, "%s No Boosting Allowed!", sPrefix);
		
		g_fBoostMessageDelay[plr] = fGametime + 2.8;
	}
}

punish_booster(plr)
{
	new damage = get_pcvar_num(hns_noboosting_damage);
	
	if( damage >= get_user_health(plr) )
	{
		fm_fakedamage(plr, "anti-boost system", float(damage), DMG_CRUSH);
	}
	else
	{
		user_slap(plr, damage, 1);
		user_slap(plr, 0, 1);
	}
}

get_hider_and_seeker(&hider = 0, &seeker = 0, &hider_alive = 0)
{
	static CsTeams:team;
	for( new plr = 1; plr <= g_MaxPlayers; plr++ )
	{
		if( !g_bConnected[plr] )
		{
			continue;
		}
		
		team = cs_get_user_team(plr);
		if( team == HNS_TEAM_SEEKER && !seeker )
		{
			seeker = plr;
			
			if( hider && hider_alive )
			{
				break;
			}
		}
		else if( team == HNS_TEAM_HIDER )
		{
			if( !hider )
			{
				hider = plr;
			}
			if( !hider_alive && g_bAlive[plr] )
			{
				hider_alive = plr;
				
				if( seeker && hider )
				{
					break;
				}
			}
		}
	}
}

bool:remove_entities(const class[])
{
	new bool:remove = false;
	
	new ent = g_MaxPlayers, properties[32], Float:amt;
	while( (ent = engfunc(EngFunc_FindEntityByString, ent, "classname", class)) )
	{
		pev(ent, pev_renderamt, amt);
		formatex(properties, 31, "^"%i^" ^"%f^" ^"%i^"", pev(ent, pev_rendermode), amt, pev(ent, pev_solid));
		
		set_pev(ent, pev_message, properties);
		set_pev(ent, pev_rendermode, kRenderTransAlpha);
		set_pev(ent, pev_renderamt, 0.0);
		set_pev(ent, pev_solid, SOLID_NOT);
		
		remove = true;
	}
	
	return remove;
}

bool:restore_entities(const class[])
{
	new bool:remove = true;
	
	new ent = g_MaxPlayers, properties[32], rendermode[4], amt[16], solid[4];
	while( (ent = engfunc(EngFunc_FindEntityByString, ent, "classname", class)) )
	{
		pev(ent, pev_message, properties, 31);
		parse(properties, rendermode, 3, amt, 15, solid, 3);
		
		set_pev(ent, pev_rendermode, str_to_num(rendermode));
		set_pev(ent, pev_renderamt, str_to_float(amt));
		set_pev(ent, pev_solid, str_to_num(solid));
		set_pev(ent, pev_message, g_sBlank);
		
		remove = false;
	}
	
	return remove;
}

show_scrim_vote()
{
	new menu = menu_create("", "mnuScrimType", 0);
	
	new sItem[32];
	formatex(sItem, 31, "Win %i Rounds", get_pcvar_num(hnss_rounds_wins));
	
	menu_additem(menu, sItem, "1", 0, -1);
	menu_additem(menu, "Point System", "2", 0, -1);
	
	menu_setprop(menu, MPROP_PERPAGE, 0);
	
	for( new plr = 1; plr <= g_MaxPlayers; plr++ )
	{
		if( g_bConnected[plr] )
		{
			g_bScrimVoted[plr] = false;
		}
		else
		{
			g_bScrimVoted[plr] = true;
		}
	}
	
	g_ScrimVoteTimer = get_pcvar_num(hnss_vote_timer) + 1;
	g_ScrimVoteCount[SCRIM_ROUNDS] = 0;
	g_ScrimVoteCount[SCRIM_POINTS] = 0;
	
	new aMenu[2];
	aMenu[0] = menu;
	set_task(1.0, "taskScrimVote", TASK_ID_SCRIMVOTE, aMenu, 2, "b", 0);
	
	return 1;
}

bool:check_last_vote(plr_to_skip)
{
	for( new i = 1; i <= g_MaxPlayers; i++ )
	{
		if( !g_bConnected[i]
		|| i == plr_to_skip )
		{
			continue;
		}
		
		if( !g_bScrimVoted[i] )
		{
			return false;
		}
	}
	
	return true;
}

show_plugin_info(plr)
{
	hns_print(plr, "This server is using^x03 HideNSeek v%s^x01, by^x03 Exolent", PLUGIN_VERSION);
	hns_print(plr, "Type^x03 /hnshelp^x01 for information about^x03 HideNSeek");
	
	return 1;
}

cs_reset_user_maxspeed(plr)
{
	static Float:fMaxSpeed;
	
	switch( hns_get_weapon(plr) )
	{
		case CSW_SG550, CSW_AWP, CSW_G3SG1:
		{
			fMaxSpeed = 210.0;
		}
		case CSW_M249:
		{
			fMaxSpeed = 220.0;
		}
		case CSW_AK47:
		{
			fMaxSpeed = 221.0;
		}
		case CSW_M3, CSW_M4A1:
		{
			fMaxSpeed = 230.0;
		}
		case CSW_SG552:
		{
			fMaxSpeed = 235.0;
		}
		case CSW_XM1014, CSW_AUG, CSW_GALIL, CSW_FAMAS:
		{
			fMaxSpeed = 240.0;
		}
		case CSW_P90:
		{
			fMaxSpeed = 245.0;
		}
		case CSW_SCOUT:
		{
			fMaxSpeed = 260.0;
		}
		default:
		{
			fMaxSpeed = 250.0;
		}
	}
	
	engfunc(EngFunc_SetClientMaxspeed, plr, fMaxSpeed);
	set_pev(plr, pev_maxspeed, fMaxSpeed);
	
	return 1;
}

chance(plr, maxcount, percent, sClass[], CSW_type=0, sName[]="")
{
	if( !maxcount || !percent )
	{
		return 0;
	}
	
	new count;
	for( new i = 0; i < maxcount; i++ )
	{
		if( random_num(1, 100) <= percent )
		{
			if( count == 0 )
			{
				fm_give_item(plr, sClass);
			}
			
			count++;
		}
	}
	
	if( count && CSW_type )
	{
		if( percent < 100 )
		{
			hns_print(plr, "You received %i %s%s! (%i%% chance)", count, sName, (count == 1) ? g_sBlank : g_sS, percent);
		}
		
		cs_set_user_bpammo(plr, CSW_type, count);
	}
	
	return 1;
}

get_blind_colors(&red, &green, &blue, &alpha)
{
	new sColors[20];
	get_pcvar_string(hns_blindcolors, sColors, 19);
	
	static sRed[5], sGreen[5], sBlue[5], sAlpha[5];
	if( parse(sColors, sRed, 4, sGreen, 4, sBlue, 4, sAlpha, 4) < 4 )
	{
		red = 0;
		green = 0;
		blue = 0;
		alpha = 255;
		
		formatex(sColors, 19, "%i %i %i %i", red, green, blue, alpha);
		set_pcvar_string(hns_blindcolors, sColors);
		
		return 0;
	}
	
	red =	equali(sRed, "rand", 0) ?	random(256) : clamp(str_to_num(sRed), 0, 255);
	green =	equali(sGreen, "rand", 0) ?	random(256) : clamp(str_to_num(sGreen), 0, 255);
	blue =	equali(sBlue, "rand", 0) ?	random(256) : clamp(str_to_num(sBlue), 0, 255);
	alpha =	equali(sAlpha, "rand", 0) ?	random(256) : clamp(str_to_num(sAlpha), 0, 255);
	
	return 1;
}

get_hud_colors(&red, &green, &blue)
{
	new sColors[20];
	get_pcvar_string(hns_hudcolors, sColors, 19);
	
	static sRed[5], sGreen[5], sBlue[5];
	if( parse(sColors, sRed, 4, sGreen, 4, sBlue, 4) < 3 )
	{
		red = 255;
		green = 255;
		blue = 255;
		
		formatex(sColors, 19, "%i %i %i", red, green, blue);
		set_pcvar_string(hns_blindcolors, sColors);
		
		return 0;
	}
	
	red =	equali(sRed, "rand", 0) ?	random(256) : clamp(str_to_num(sRed), 0, 255);
	green =	equali(sGreen, "rand", 0) ?	random(256) : clamp(str_to_num(sGreen), 0, 255);
	blue =	equali(sBlue, "rand", 0) ?	random(256) : clamp(str_to_num(sBlue), 0, 255);
	
	return 1;
}

set_lights(const sLights[])
{
	engfunc(EngFunc_LightStyle, 0, sLights);
	copy(g_sLights, 16, sLights);
	
	return 1;
}

make_HideWeapon(plr, flags)
{
	static i; i = plr ? plr : get_player();
	if( !i )
	{
		return 0;
	}
	
	message_begin(plr ? MSG_ONE : MSG_ALL, g_msgHideWeapon, {0, 0, 0}, plr);
	write_byte(flags);
	message_end();
	
	return 1;
}

make_ScreenFade(plr, Float:fDuration, Float:fHoldtime, red, green, blue, alpha)
{
	static i; i = plr ? plr : get_player();
	if( !i )
	{
		return 0;
	}
	
	message_begin(plr ? MSG_ONE : MSG_ALL, g_msgScreenFade, {0, 0, 0}, plr);
	write_short(floatround(4096.0 * fDuration, floatround_round));
	write_short(floatround(4096.0 * fHoldtime, floatround_round));
	write_short(4096);
	write_byte(red);
	write_byte(green);
	write_byte(blue);
	write_byte(alpha);
	message_end();
	
	return 1;
}

emake_TeamInfo(plr, sTeam[])
{
	if( !plr )
	{
		return 0;
	}
	
	emessage_begin(MSG_ALL, g_msgTeamInfo, {0, 0, 0}, 0);
	ewrite_byte(plr);
	ewrite_string(sTeam);
	emessage_end();
	
	return 1;
}

make_TeamInfo(plr, sTeam[])
{
	if( !plr )
	{
		return 0;
	}
	
	message_begin(MSG_ALL, g_msgTeamInfo, {0, 0, 0}, 0);
	write_byte(plr);
	write_string(sTeam);
	message_end();
	
	return 1;
}

make_Money(plr, money, flash)
{
	if( !plr )
	{
		return 0;
	}
	
	message_begin(MSG_ONE, g_msgMoney, {0, 0, 0}, plr);
	write_long(money);
	write_byte(flash ? 1 : 0);
	message_end();
	
	return 1;
}

make_ArmorType(plr, helmet)
{
	if( !plr )
	{
		return 0;
	}
	
	message_begin(MSG_ONE, g_msgArmorType, {0, 0, 0}, plr);
	write_byte(helmet);
	message_end();
	
	return 1;
}

make_SayText(receiver, sender, sMessage[])
{
	if( !sender )
	{
		return 0;
	}
	
	message_begin(receiver ? MSG_ONE : MSG_ALL, g_msgSayText, {0, 0, 0}, receiver);
	write_byte(sender);
	write_string(sMessage);
	message_end();
	
	return 1;
}

hns_print(plr, const sFormat[], any:...)
{
	static i; i = plr ? plr : get_player();
	if( !i )
	{
		return 0;
	}
	
	new sPrefix[16];
	get_pcvar_string(hns_prefix, sPrefix, 15);
	
	new sMessage[256];
	new len = formatex(sMessage, 255, "^x04%s^x01 ", sPrefix);
	vformat(sMessage[len], 255-len, sFormat, 3);
	sMessage[192] = '^0';
	
	make_SayText(plr, i, sMessage);
	
	return 1;
}

scrim_print(plr, const sFmt[], any:...)
{
	new i = plr ? plr : get_player();
	if( !i )
	{
		return 0;
	}
	
	new sPrefix[16];
	get_pcvar_string(hnss_prefix, sPrefix, 15);
	
	new sMessage[256];
	new len = formatex(sMessage, 255, "^x04%s^x01 ", sPrefix);
	vformat(sMessage[len], 255-len, sFmt, 3);
	sMessage[192] = '^0';
	
	make_SayText(plr, i, sMessage);
	
	return 1;
}

get_player()
{
	for( new plr = 1; plr <= g_MaxPlayers; plr++ )
	{
		if( g_bConnected[plr] )
		{
			return plr;
		}
	}
	
	return 0;
}

/* cstrike -> fakemeta stocks */
CsTeams:cs_get_user_team(plr, &{CsInternalModel,_}:model=CS_DONTCHANGE)
{
	model = CsInternalModel:get_pdata_int(plr, OFFSET_INTERNALMODEL);
	
	return CsTeams:get_pdata_int(plr, OFFSET_TEAM);
}

cs_set_user_team(plr, {CsTeams,_}:team, {CsInternalModel,_}:model=CS_DONTCHANGE)
{
	set_pdata_int(plr, OFFSET_TEAM, _:team);
	if( model )
	{
		set_pdata_int(plr, OFFSET_INTERNALMODEL, _:model);
	}
	
	dllfunc(DLLFunc_ClientUserInfoChanged, plr);
	
	make_TeamInfo(plr, g_sTeamInfo[team]);
	
	return 1;
}

cs_set_user_money(plr, money, flash=1)
{
	set_pdata_int(plr, OFFSET_MONEY, money);
	
	make_Money(plr, money, flash);
	
	return 1;
}

cs_set_user_armor(plr, amount, CsArmorType:type)
{
	set_pdata_int(plr, OFFSET_ARMORTYPE, _:type);
	set_pev(plr, pev_armorvalue, float(amount));
	
	if( type != CS_ARMOR_NONE )
	{
		make_ArmorType(plr, (type == CS_ARMOR_VESTHELM) ? 1 : 0);
	}
	
	return 1;
}

__get_ammo_offset(weapon)
{
	static offset;
	
	switch( weapon )
	{
		case CSW_AWP:
		{
			offset = OFFSET_AWP_AMMO;
		}
		case CSW_SCOUT, CSW_AK47, CSW_G3SG1:
		{
			offset = OFFSET_SCOUT_AMMO;
		}
		case CSW_FAMAS, CSW_M4A1, CSW_AUG, CSW_SG550, CSW_GALIL, CSW_SG552:
		{
			offset = OFFSET_FAMAS_AMMO;
		}
		case CSW_M3, CSW_XM1014:
		{
			offset = OFFSET_M3_AMMO;
		}
		case CSW_USP, CSW_UMP45, CSW_MAC10:
		{
			offset = OFFSET_USP_AMMO;
		}
		case CSW_FIVESEVEN, CSW_P90:
		{
			offset = OFFSET_FIVESEVEN_AMMO;
		}
		case CSW_DEAGLE:
		{
			offset = OFFSET_DEAGLE_AMMO;
		}
		case CSW_P228:
		{
			offset = OFFSET_P228_AMMO;
		}
		case CSW_GLOCK18, CSW_MP5NAVY, CSW_TMP, CSW_ELITE:
		{
			offset = OFFSET_GLOCK_AMMO;
		}
		case CSW_FLASHBANG:
		{
			offset = OFFSET_FLASHBANG_AMMO;
		}
		case CSW_HEGRENADE:
		{
			offset = OFFSET_HEGRENADE_AMMO;
		}
		case CSW_SMOKEGRENADE:
		{
			offset = OFFSET_SMOKEGRENADE_AMMO;
		}
		case CSW_C4:
		{
			offset = OFFSET_C4_AMMO;
		}
		default:
		{
			return 0;
		}
	}
	
	return offset;
}
/*====================================================================================================
 CZ bot patch: hiding bots (needs the gm_botnav plugin and a bot navigation mesh for the map)

 During hide time each bot hider runs to a hiding spot from the map's navigation mesh: far (by
 walking distance) from the seekers' spawn, away from the other hiders, and reachable before the
 hide time runs out. There it crouches and keeps still. Once the seekers are out it moves only at a
 walk (silent), and stays put until a seeker is about to walk into it, or has it in plain sight
 (close, or looking its way from up to 1200 units; a hider the darkness hides only counts as seen
 up close). Then it runs to a place nearer to it than to the seeker, out of the seeker's sight if
 it can, along a route that never takes it closer to the seeker (gm_botnav's route, checked point by
 point); once well away it slows to a walk again. No such place: it's cornered; in the dark it
 crouches still, in the light it tries to slip past anyway.
 Hiders can't attack in this mode, so a hider never runs at a seeker on purpose.
 hns_bot_hide 0 turns it off.
====================================================================================================*/

public hnsbot_native_filter(const sNative[], index, trap)
{
	if( !trap && (equal(sNative, "botnav_", 7) || equal(sNative, "hns_stealth_", 12) || equal(sNative, "people_", 7)) )
	{
		return PLUGIN_HANDLED;
	}
	
	return PLUGIN_CONTINUE;
}

hnsbot_release(plr)
{
	if( g_HbState[plr] != HB_NONE && g_bHbBotNav )
	{
		botnav_stop(plr);
		botnav_set_speed(plr, 0.0);
	}
	
	g_HbState[plr] = HB_NONE;
}

// Jump links (gm_botnav, maps/<map>.jmp): hiders take every one they're good enough for, seekers the ones they've seen a
// hider take - a running jump for anyone, a duck jump from skill 1, a long jump from 2, a count jump at 3 (gm_people;
// hns_bot_jumps 0 none)
hnsbot_jumps(plr)
{
	if( !g_bConnected[plr] || !is_user_bot(plr) )
	{
		return;
	}
	new on = get_pcvar_num(hns_bot_jumps);
	new skill = LibraryExists("gm_people", LibType_Library) ? people_get(plr, "skill") : 2;
	skill = (skill < 0) ? 2 : clamp(skill, 0, 3);
	g_HbSkill[plr] = skill;
	new CsTeams:t = cs_get_user_team(plr);
	// (seekers at the strongest three learned levels know the map's jumps as the hiders do - the reach the strong end
	// was missing on hns_etheral, where the hiders' jumps left them standing at level 0)
	new lvl = hnschase_level();
	new mode = (t == HNS_TEAM_HIDER || (lvl >= 0 && lvl <= 2)) ? 1 : 2;
	botnav_set_jumps(plr, !on ? 0 : mode, skill + 1, skill);
}

public taskHnsBots()
{
	if( !g_bHbBotNav )
	{
		return;
	}
	
	new bool:bOn = g_bHnsOn && get_pcvar_num(hns_bot_hide) && botnav_has_mesh();
	
	if( bOn && !g_bHbFloods )
	{
		g_bHbFloods = true;
		hnsbot_floods();
	}
	
	new Float:fNow = get_gametime();
	new seeker;
	new bool:bSeek = g_bHnsOn && get_pcvar_num(hns_bot_seek) && botnav_has_mesh();
	
	if( bSeek && g_HideTimer < 0 )
	{
		hnsseek_clues(fNow);
	}
	g_bChase = get_pcvar_num(hns_style) == 1;
	if( bOn && g_bChase )
	{
		hnschase_seeker_flood(fNow);
		hnschase_openness();
		if( g_HideTimer < 0 )
		{
			hnsseek_visits(fNow);
		}
	}
	if( bOn && g_HideTimer < 0 && fNow - g_fHbSweptAt >= 0.5 )
	{
		g_fHbSweptAt = fNow;
		hnsbot_sweep(fNow);
	}
	
	for( new plr = 1; plr <= g_MaxPlayers; plr++ )
	{
		hnsbot_jumps(plr);
		if( hnsseek_think(plr, fNow, bSeek) )
		{
			continue;
		}
		
		if( !bOn || !g_bConnected[plr] || !g_bAlive[plr] || !is_user_bot(plr) || cs_get_user_team(plr) != HNS_TEAM_HIDER )
		{
			hnsbot_release(plr);
			continue;
		}
		
		if( g_bChase )
		{
			hnschase_hider(plr, fNow);
			continue;
		}
		
		switch( g_HbState[plr] )
		{
			case HB_NONE:
			{
				// wait until the round's respawn has put the bot at its spawn
				if( fNow - g_fHbSpawnTime[plr] >= 0.6 )
				{
					g_HbTries[plr] = 0;
					g_HbLitTries[plr] = 0;
					hnsbot_go_hide(plr);
				}
			}
			case HB_GOING, HB_FLEEING:
			{
				new status = botnav_status(plr);
				// (hns_bot_debug 2: a hider on the run, twice a second - how fast, how near the nearest seeker)
				if( g_HbState[plr] == HB_FLEEING && get_pcvar_num(hns_bot_debug) >= 2 && fNow - g_fHbTraceAt[plr] >= 0.5 )
				{
					g_fHbTraceAt[plr] = fNow;
					hnsbot_trace_run(plr, status);
				}
				
				// moving nowhere for a few seconds: treat it as a route that failed
				if( status != BN_ARRIVED && hnsbot_stuck(plr, fNow) )
				{
					status = BN_FAILED;
				}
				
				if( status == BN_ARRIVED )
				{
					botnav_hold(plr, 1);
					g_HbState[plr] = HB_HIDDEN;
					g_HbTries[plr] = 0;
					g_fHbHiddenAt[plr] = fNow;
					g_bHbLitChecked[plr] = false;
				}
				else if( status == BN_FAILED || status == BN_IDLE )
				{
					g_fHbBad[plr][0] = g_fHbSpot[plr][0];
					g_fHbBad[plr][1] = g_fHbSpot[plr][1];
					g_fHbBad[plr][2] = g_fHbSpot[plr][2];
					
					if( ++g_HbTries[plr] > 3 )
					{
						// nowhere better to go: hide right here
						botnav_hold(plr, 1);
						g_HbState[plr] = HB_HIDDEN;
						g_HbTries[plr] = 0;
					}
					else if( g_HideTimer < 0 && (seeker = hnsbot_threat(plr)) )
					{
						hnsbot_flee(plr, seeker);
					}
					else
					{
						hnsbot_go_hide(plr);
					}
				}
				else if( g_HideTimer < 0 && fNow - g_fHbFledAt[plr] > 1.5 && (seeker = hnsbot_threat(plr)) && !hnsbot_run_ok(plr, seeker, fNow) )
				{
					hnsbot_flee(plr, seeker);
				}
				else if( g_HideTimer < 0 && (g_HbState[plr] == HB_GOING || g_bHbSneaking[plr] || hnsbot_seeker_dist(plr) > 900.0) )
				{
					// the seekers are out (or, fleeing, well away): the rest of the way at a walk,
					// not giving itself away
					botnav_set_speed(plr, HB_WALK);
				}
				else if( g_HideTimer < 0 )
				{
					// (on the run with a seeker inside 900 again: flat out - it walked on, and was run down)
					botnav_set_speed(plr, 0.0);
				}
			}
			case HB_HIDDEN:
			{
				// settled in during hide time: too lit for the darkness to hide it? find
				// somewhere darker while there's time, and remember the spot either way
				if( g_HideTimer > 2 && !g_bHbLitChecked[plr] && fNow - g_fHbHiddenAt[plr] > 0.6 )
				{
					g_bHbLitChecked[plr] = true;
					new Float:fHere[3];
					pev(plr, pev_origin, fHere);
					new lit = hnsbot_spot_lit(plr);
					if( get_pcvar_num(hns_bot_debug) )
					{
						log_message("HNS_HIDE bot=%d at=%.0f %.0f %.0f lit=%d light=%d", plr, fHere[0], fHere[1], fHere[2], lit, engfunc(EngFunc_GetEntityIllum, plr));
					}
					
					if( lit == 1 )
					{
						hnsbot_memo(g_fHbBright, g_HbBrightN, fHere);
						
						if( ++g_HbLitTries[plr] <= 3 )
						{
							g_fHbBad[plr][0] = fHere[0];
							g_fHbBad[plr][1] = fHere[1];
							g_fHbBad[plr][2] = fHere[2];
							hnsbot_go_hide(plr);
							continue;
						}
					}
					else if( lit == 0 )
					{
						hnsbot_memo(g_fHbDark, g_HbDarkN, fHere);
					}
				}
				
				if( g_HideTimer < 0 && fNow - g_fHbFledAt[plr] > 1.0 && (seeker = hnsbot_threat(plr)) )
				{
					hnsbot_flee(plr, seeker);
				}
				// (just got here on the run and the one after it is still coming: on running - stopping where it ran
				// to, it was caught there, 113 of 120 bot hiders on hns_floppytown)
				else if( g_HideTimer < 0 && g_HbRuns[plr] > 0 && fNow - g_fHbFledAt[plr] < 10.0 && (seeker = hnsbot_chased(plr)) )
				{
					hnsbot_flee(plr, seeker);
				}
				// (no one has it yet, but a seeker is working its way here: off to somewhere they've already
				// searched, quietly, while it isn't looked at - a hider who sits tight where the seekers sweep is
				// walked into: 104 of 124 bot hiders on hns_2k12 were found by a seeker coming right up to them)
				else if( g_HideTimer < 0 && fNow >= g_fHbSneakAt[plr] && get_pcvar_num(hns_bot_sneak) && (seeker = hnsbot_coming(plr, fNow)) )
				{
					hnsbot_sneak(plr, seeker);
				}
			}
		}
	}
}

// Walking distances over the map: slot 0 from the seekers' spawn, slot 1 from the hiders'
hnsbot_floods()
{
	new Float:fOrigin[3];
	new ent = engfunc(EngFunc_FindEntityByString, 0, "classname", "info_player_start");
	
	if( ent > 0 )
	{
		pev(ent, pev_origin, fOrigin);
		// (the seekers' walk counts the ladders: they climb them - most hiders spawn up on the roofs)
		botnav_flood(0, fOrigin, 1);
		// (and without them: the spots a seeker that doesn't climb can get to)
		g_bHsFlatDone = botnav_flood(7, fOrigin, 0) > 0;
	}
	
	ent = engfunc(EngFunc_FindEntityByString, 0, "classname", "info_player_deathmatch");
	
	if( ent > 0 )
	{
		pev(ent, pev_origin, fOrigin);
		// (and the hiders' too: on hns_floppytown their spawn is a roof of five areas whose only way off is a
		// ladder - without it every hider bot hid on the spawn roof, 103 of the 120 still alive at round end)
		// (the hiders' walk takes the map's jump links: they know their map)
		botnav_flood_jumps(1);
		botnav_flood(1, fOrigin, 1);
		botnav_flood_jumps(0);
	}
}

// Places to hide: the mesh's hiding spots, or (a mesh without them) its areas
hnsbot_candidate_count(&bool:bSpots)
{
	new count = botnav_hiding_spot_count();
	bSpots = count > 0;
	
	return bSpots ? count : botnav_area_count();
}

// Position and area of a place to hide, returns a bonus for how good a place it is
Float:hnsbot_candidate(i, bool:bSpots, Float:fPos[3], &area)
{
	if( bSpots )
	{
		area = botnav_spot_area(i);
		
		return (botnav_hiding_spot(i, fPos) & 1) ? 500.0 : 0.0; // in cover
	}
	
	area = i;
	new info = botnav_area(i, fPos);
	new links = info >> 8;
	new Float:fBonus = (links <= 1) ? 300.0 : ((links == 2) ? 150.0 : 0.0); // dead ends
	
	if( info & 1 )
	{
		fBonus += 150.0; // crouch-only places
	}
	
	return fBonus;
}

bool:hnsbot_pick_hide(plr, Float:fOut[3])
{
	new bool:bSpots;
	new count = hnsbot_candidate_count(bSpots);
	
	if( !count )
	{
		return false;
	}
	
	// where the other hiders are, or are headed
	new Float:fOthers[32][3], others;
	
	for( new i = 1; i <= g_MaxPlayers && others < 32; i++ )
	{
		if( i == plr || !g_bConnected[i] || !g_bAlive[i] || cs_get_user_team(i) != HNS_TEAM_HIDER )
		{
			continue;
		}
		
		if( g_HbState[i] != HB_NONE )
		{
			fOthers[others][0] = g_fHbSpot[i][0];
			fOthers[others][1] = g_fHbSpot[i][1];
			fOthers[others][2] = g_fHbSpot[i][2];
		}
		else
		{
			pev(i, pev_origin, fOthers[others]);
		}
		
		others++;
	}
	
	// how far a hider can walk before the seekers come out; with the seekers out, somewhere near
	new Float:fReach = (g_HideTimer > 0) ? 230.0 * float(g_HideTimer) : 0.0;
	new Float:fMe[3];
	pev(plr, pev_origin, fMe);
	new step = count / 2000 + 1;
	new Float:fPos[3], area, Float:fBest = -999999.0, bool:bFound;
	
	for( new pass = 0; pass < 2 && !bFound; pass++ )
	{
		for( new i = random(step); i < count; i += step )
		{
			new Float:fScore = hnsbot_candidate(i, bSpots, fPos, area);
			// (never at a ladder's top or foot: the ladder blocked, seekers piled up under it, nobody caught)
			if( botnav_ladder_near(fPos, 64.0) )
			{
				continue;
			}
			new Float:fFromHiders = botnav_flood_dist(1, area);
			new Float:fFromSeekers = botnav_flood_dist(0, area);
			
			if( pass == 0 )
			{
				// (somewhere no seeker can walk or climb to - a ledge the hider dropped onto, a roof only a jump
				// reaches - isn't hiding, it's out of the game: hns_snowtown's and hns_etheral's seekers lost
				// round after round to hiders up where their routes never went)
				if( g_bHbFloods && fFromSeekers < 0.0 )
				{
					continue;
				}
				if( fFromHiders < 0.0 || (fReach > 0.0 && fFromHiders > fReach) )
				{
					continue;
				}
				
				if( get_distance_f(fPos, g_fHbBad[plr]) < 96.0 || hnsbot_memo_near(g_fHbBright, g_HbBrightN, fPos) )
				{
					continue;
				}
				
				if( g_HideTimer <= 0 && get_distance_f(fPos, fMe) > 1500.0 )
				{
					continue;
				}
			}
			
			new Float:fNear = 1500.0;
			
			for( new o = 0; o < others; o++ )
			{
				fNear = floatmin(fNear, get_distance_f(fPos, fOthers[o]));
			}
			
			if( pass == 0 && fNear < 200.0 )
			{
				continue;
			}
			
			fScore += ((fFromSeekers >= 0.0) ? floatmin(fFromSeekers, 3000.0) * 0.4 : 1200.0) + fNear * 0.6 + random_float(0.0, 250.0);
			fScore += hnsplan_hide_bonus(plr, fPos);
			
			if( hnsbot_memo_near(g_fHbDark, g_HbDarkN, fPos) )
			{
				fScore += 900.0; // hid someone before
			}
			
			if( fScore > fBest )
			{
				fBest = fScore;
				fOut[0] = fPos[0];
				fOut[1] = fPos[1];
				fOut[2] = fPos[2];
				bFound = true;
			}
		}
		// (and the inside corners: the same rules, as good as a spot in cover)
		if( get_pcvar_num(hns_bot_corners) )
		{
			hnsbot_corners();
			for( new c = 0; c < g_HbCornN; c++ )
			{
				fPos = g_fHbCorn[c];
				area = g_HbCornArea[c];
				if( botnav_ladder_near(fPos, 64.0) )
				{
					continue;
				}
				new Float:fFromHiders = botnav_flood_dist(1, area);
				new Float:fFromSeekers = botnav_flood_dist(0, area);
				if( pass == 0 && (fFromHiders < 0.0 || fFromSeekers < 0.0 || (fReach > 0.0 && fFromHiders > fReach) || get_distance_f(fPos, g_fHbBad[plr]) < 96.0
					|| hnsbot_memo_near(g_fHbBright, g_HbBrightN, fPos) || (g_HideTimer <= 0 && get_distance_f(fPos, fMe) > 1500.0)) )
				{
					continue;
				}
				new Float:fNear = 1500.0;
				for( new o = 0; o < others; o++ )
				{
					fNear = floatmin(fNear, get_distance_f(fPos, fOthers[o]));
				}
				if( pass == 0 && fNear < 200.0 )
				{
					continue;
				}
				new Float:fScore = 500.0 + ((fFromSeekers >= 0.0) ? floatmin(fFromSeekers, 3000.0) * 0.4 : 1200.0) + fNear * 0.6 + random_float(0.0, 250.0);
				fScore += hnsplan_hide_bonus(plr, fPos);
				if( hnsbot_memo_near(g_fHbDark, g_HbDarkN, fPos) )
				{
					fScore += 900.0;
				}
				if( fScore > fBest )
				{
					fBest = fScore;
					fOut = fPos;
					bFound = true;
				}
			}
		}
	}
	
	return bFound;
}

// The map's inside corners, once a map: each area's four corners 20 in, with a wall 40 out both ways from there
// (by the mesh's own hiding spots already: left out)
hnsbot_corners()
{
	if( g_bHbCornDone )
	{
		return;
	}
	g_bHbCornDone = true;
	g_HbCornN = 0;
	new areas = botnav_area_count(), spots = botnav_hiding_spot_count();
	new Float:fLo[3], Float:fHi[3], Float:fP[3], Float:fQ[3], Float:fS[3], Float:fFrac;
	new step = areas / HB_CORNERS + 1;
	for( new a = 0; a < areas && g_HbCornN < HB_CORNERS; a++ )
	{
		botnav_area_box(a, fLo, fHi);
		if( fHi[0] - fLo[0] < 48.0 || fHi[1] - fLo[1] < 48.0 )
		{
			continue;
		}
		for( new k = 0; k < 4 && g_HbCornN < HB_CORNERS; k++ )
		{
			if( step > 1 && random(step) )
			{
				continue;
			}
			new Float:sx = (k & 1) ? -1.0 : 1.0, Float:sy = (k & 2) ? -1.0 : 1.0;
			fP[0] = (k & 1) ? fHi[0] - 20.0 : fLo[0] + 20.0;
			fP[1] = (k & 2) ? fHi[1] - 20.0 : fLo[1] + 20.0;
			fP[2] = fLo[2] + 30.0;
			new bool:bWall = true;
			for( new d = 0; d < 2 && bWall; d++ )
			{
				fQ = fP;
				fQ[d] -= (d == 0 ? sx : sy) * 40.0;
				engfunc(EngFunc_TraceLine, fP, fQ, IGNORE_MONSTERS, 0, 0);
				get_tr2(0, TR_flFraction, fFrac);
				bWall = fFrac < 1.0 && !get_tr2(0, TR_StartSolid);
			}
			if( !bWall )
			{
				continue;
			}
			fP[2] -= 30.0;
			new bool:bNear;
			for( new h = 0; h < spots && !bNear; h++ )
			{
				botnav_hiding_spot(h, fS);
				bNear = get_distance_f(fS, fP) < 120.0;
			}
			if( bNear )
			{
				continue;
			}
			g_fHbCorn[g_HbCornN] = fP;
			g_HbCornArea[g_HbCornN] = a;
			g_HbCornN++;
		}
	}
	if( get_pcvar_num(hns_bot_debug) )
	{
		log_message("HNS_CORNERS %d inside corners besides %d hiding spots", g_HbCornN, spots);
	}
}

hnsbot_go_hide(plr)
{
	new Float:fSpot[3];
	
	if( !hnsbot_pick_hide(plr, fSpot) )
	{
		botnav_hold(plr, 1);
		g_HbState[plr] = HB_HIDDEN;
		return;
	}
	// (a hider on its side's plan: how near its part's last stop the spot it picked is)
	if( g_PlRound[plr] == g_PlRoundNo && g_PlN[plr] > 0 )
	{
		log_message("HNS_PLAN hide bot=%d off=%.0f", plr, get_distance_f(fSpot, g_fPl[plr][g_PlN[plr] - 1]));
	}
	
	g_fHbSpot[plr][0] = fSpot[0];
	g_fHbSpot[plr][1] = fSpot[1];
	g_fHbSpot[plr][2] = fSpot[2];
	g_bHbSneaking[plr] = false;
	
	botnav_set_fight(plr, 0.0);
	// running only while the seekers can't hear it (hide time); after that a walk
	botnav_set_speed(plr, (g_HideTimer > 0) ? 0.0 : HB_WALK);
	botnav_path_to(plr, fSpot, HS_ROUTE);
	hnsbot_moving(plr);
	g_HbState[plr] = HB_GOING;
}

// Distance to the nearest living seeker
Float:hnsbot_seeker_dist(plr)
{
	new Float:fMe[3], Float:fThem[3], Float:fBest = 999999.0;
	pev(plr, pev_origin, fMe);
	
	for( new i = 1; i <= g_MaxPlayers; i++ )
	{
		if( g_bConnected[i] && g_bAlive[i] && cs_get_user_team(i) == HNS_TEAM_SEEKER )
		{
			pev(i, pev_origin, fThem);
			fBest = floatmin(fBest, get_distance_f(fMe, fThem));
		}
	}
	
	return fBest;
}

// Nothing solid between the seeker's eyes and a point (a standing player's middle there)
bool:hnsbot_seeker_sees(seeker, const Float:fPos[3])
{
	new Float:fEye[3], Float:fThem[3], Float:fFrac;
	pev(seeker, pev_origin, fThem);
	pev(seeker, pev_view_ofs, fEye);
	fEye[0] += fThem[0];
	fEye[1] += fThem[1];
	fEye[2] += fThem[2];
	// (a smoke cloud between: not seen)
	if( g_bHbBotNav && botnav_smoke_between(fEye, fPos) )
	{
		return false;
	}
	engfunc(EngFunc_TraceLine, fEye, fPos, IGNORE_MONSTERS, seeker, 0);
	get_tr2(0, TR_flFraction, fFrac);
	
	return fFrac >= 1.0;
}

// The closest seeker that has this hider: about to walk into it (under 200 units), or seeing it
// (in sight within 700 units, or looking its way from up to 1200). A hider the darkness hides
// (hns_bot_stealth: FL_NOTARGET) is seen only within 250: moving would give it away
hnsbot_threat(plr)
{
	new Float:fMe[3], Float:fThem[3], Float:fAngles[3];
	pev(plr, pev_origin, fMe);
	new bool:bDark = (pev(plr, pev_flags) & FL_NOTARGET) != 0;
	
	new closest, Float:fClosest = 999999.0;
	
	for( new i = 1; i <= g_MaxPlayers; i++ )
	{
		if( !g_bConnected[i] || !g_bAlive[i] || cs_get_user_team(i) != HNS_TEAM_SEEKER )
		{
			continue;
		}
		
		pev(i, pev_origin, fThem);
		new Float:fDist = get_distance_f(fMe, fThem);
		
		if( fDist >= fClosest || fDist > 1200.0 )
		{
			continue;
		}
		// (one well below that isn't climbing up: it would have to find a ladder first - a hider up on a roof stays
		// put, crouched; running off it, down into the streets where the seekers were, is what killed them: 33 of 52
		// bot hiders on hns_floppytown died down there, hiding up on the roofs)
		if( hnsbot_below(i, fMe) )
		{
			continue;
		}
		
		// (round a corner, under 200: heard - if it's running; a seeker walking up is heard by nobody)
		if( fDist < 200.0 && !hnsbot_audible(i) && !hnsbot_seeker_sees(i, fMe) )
		{
			continue;
		}
		if( fDist >= 200.0 )
		{
			if( (bDark && fDist >= 250.0) || !hnsbot_seeker_sees(i, fMe) )
			{
				continue;
			}
			
			if( fDist >= 700.0 )
			{
				// looking this way
				pev(i, pev_v_angle, fAngles);
				new Float:fYaw = floatatan2(fMe[1] - fThem[1], fMe[0] - fThem[0], degrees) - fAngles[1];
				
				while( fYaw > 180.0 )
				{
					fYaw -= 360.0;
				}
				while( fYaw < -180.0 )
				{
					fYaw += 360.0;
				}
				
				if( floatabs(fYaw) > 50.0 )
				{
					continue;
				}
			}
		}
		
		fClosest = fDist;
		closest = i;
	}
	
	return closest;
}

hnsbot_trace_run(plr, status)
{
	new Float:fMe[3], Float:fV[3], Float:fThem[3], Float:fTv[3], best, Float:fBest = 999999.0;
	pev(plr, pev_origin, fMe);
	pev(plr, pev_velocity, fV);
	for( new i = 1; i <= g_MaxPlayers; i++ )
	{
		if( g_bConnected[i] && g_bAlive[i] && cs_get_user_team(i) == HNS_TEAM_SEEKER )
		{
			pev(i, pev_origin, fThem);
			new Float:d = get_distance_f(fMe, fThem);
			if( d < fBest )
			{
				fBest = d;
				best = i;
			}
		}
	}
	if( best )
	{
		pev(best, pev_origin, fThem);
		pev(best, pev_velocity, fTv);
	}
	log_message("HNS_RUN bot=%d at=%.0f %.0f %.0f speed=%.0f nav=%d to=%.0f %.0f %.0f seeker=%d dist=%.0f sspeed=%.0f sees=%d", plr, fMe[0], fMe[1], fMe[2],
		floatsqroot(fV[0] * fV[0] + fV[1] * fV[1]), status, g_fHbSpot[plr][0], g_fHbSpot[plr][1], g_fHbSpot[plr][2], best, fBest,
		floatsqroot(fTv[0] * fTv[0] + fTv[1] * fTv[1]), (best && hnsbot_seeker_sees(best, fMe)) ? 1 : 0);
}

// On the run and the run still good: getting somewhere (60+ in the last second or so) toward a place further from
// the seeker than from it - kept, not a new place every second and a half (each new pick turned the hider, the
// seeker cut the corner, and caught up at the same speed: runs ended within a couple of seconds)
bool:hnsbot_run_ok(plr, seeker, Float:fNow)
{
	if( g_HbState[plr] != HB_FLEEING )
	{
		return false;
	}
	new Float:fMe[3], Float:fThem[3];
	pev(plr, pev_origin, fMe);
	pev(seeker, pev_origin, fThem);
	new bool:bMoving = true;
	if( fNow - g_fHbRunPosAt[plr] >= 1.2 )
	{
		bMoving = get_distance_f(fMe, g_fHbRunPos[plr]) >= 60.0;
		g_fHbRunPos[plr] = fMe;
		g_fHbRunPosAt[plr] = fNow;
	}
	return bMoving && get_distance_f(fThem, g_fHbSpot[plr]) > get_distance_f(fMe, g_fHbSpot[plr]) + 150.0;
}

// How close a place is to where the other hiders are, or are headed: hiders that bunch up are found together
Float:hnsbot_crowd(plr, const Float:fPos[3])
{
	new Float:fBest = 99999.0, Float:fThem[3];
	for( new i = 1; i <= g_MaxPlayers; i++ )
	{
		if( i == plr || !g_bConnected[i] || !g_bAlive[i] || cs_get_user_team(i) != HNS_TEAM_HIDER )
		{
			continue;
		}
		pev(i, pev_origin, fThem);
		fBest = floatmin(fBest, get_distance_f(fPos, fThem));
		if( g_HbState[i] != HB_NONE )
		{
			fBest = floatmin(fBest, get_distance_f(fPos, g_fHbSpot[i]));
		}
	}
	return fBest;
}

// A seeker 150+ below the hider and not on a ladder: it can't get at the hider without finding a way up
bool:hnsbot_below(seeker, const Float:fMe[3])
{
	new Float:fThem[3];
	pev(seeker, pev_origin, fThem);
	return fMe[2] - fThem[2] > 150.0 && pev(seeker, pev_movetype) != MOVETYPE_FLY;
}

// A living seeker within that distance of a place
bool:hnsbot_seeker_near(const Float:fPos[3], Float:fRange)
{
	new Float:fThem[3];
	for( new i = 1; i <= g_MaxPlayers; i++ )
	{
		if( g_bConnected[i] && g_bAlive[i] && cs_get_user_team(i) == HNS_TEAM_SEEKER )
		{
			pev(i, pev_origin, fThem);
			if( get_distance_f(fPos, fThem) < fRange )
			{
				return true;
			}
		}
	}
	return false;
}

// Running on the ground: footsteps
bool:hnsbot_audible(plr)
{
	new Float:fVel[3];
	pev(plr, pev_velocity, fVel);
	return (pev(plr, pev_flags) & FL_ONGROUND) && !(pev(plr, pev_flags) & FL_DUCKING) && fVel[0] * fVel[0] + fVel[1] * fVel[1] >= 140.0 * 140.0;
}

#define HB_FLEE_PICKS 10
#define HB_ROUTE_PTS  48

new Float:g_fHbRoute[HB_ROUTE_PTS * 3];

// The route there never comes closer to the seeker than 80% of the gap now (at most 500 units)
bool:hnsbot_route_safe(const Float:fMe[3], const Float:fTo[3], const Float:fThem[3], Float:fGap)
{
	new n = botnav_route(fMe, fTo, g_fHbRoute, HB_ROUTE_PTS, 3);
	
	if( !n )
	{
		return false;
	}
	
	// (and every other seeker about: a hider who ran from one into the next was caught there - they call
	// each other to cut a runner off. Each one's own gap, the same 80%)
	new Float:fSeek[33][3], Float:fMins[33], ns;
	fSeek[0] = fThem;
	fMins[0] = floatmin(fGap, 500.0) * 0.8;
	ns = 1;
	for( new i = 1; i <= g_MaxPlayers && ns < 33; i++ )
	{
		if( !g_bConnected[i] || !g_bAlive[i] || cs_get_user_team(i) != HNS_TEAM_SEEKER )
		{
			continue;
		}
		pev(i, pev_origin, fSeek[ns]);
		new Float:fD = get_distance_f(fMe, fSeek[ns]);
		if( fD > 1600.0 || get_distance_f(fSeek[ns], fThem) < 1.0 )
		{
			continue;
		}
		fMins[ns++] = floatmin(fD, 500.0) * 0.8;
	}
	new Float:fFrom[3], Float:fP[3];
	fFrom[0] = fMe[0];
	fFrom[1] = fMe[1];
	fFrom[2] = fMe[2];
	
	for( new i = 0; i < n; i++ )
	{
		fP[0] = g_fHbRoute[i * 3];
		fP[1] = g_fHbRoute[i * 3 + 1];
		fP[2] = g_fHbRoute[i * 3 + 2];
		
		// the leg there, every 64 units
		new Float:fLen = get_distance_f(fFrom, fP);
		new steps = floatround(fLen / 64.0, floatround_ceil);
		
		for( new k = 1; k <= steps; k++ )
		{
			new Float:t = float(k) / float(steps), Float:fQ[3];
			fQ[0] = fFrom[0] + (fP[0] - fFrom[0]) * t;
			fQ[1] = fFrom[1] + (fP[1] - fFrom[1]) * t;
			fQ[2] = fFrom[2] + (fP[2] - fFrom[2]) * t;
			
			for( new j = 0; j < ns; j++ )
			{
				if( get_distance_f(fQ, fSeek[j]) < fMins[j] )
				{
					return false;
				}
			}
		}
		
		fFrom = fP;
	}
	
	return true;
}

// Run from the seeker: somewhere nearer to the hider than to the seeker, out of its sight if it
// can be, along a route that doesn't pass it
hnsbot_flee(plr, seeker)
{
	new Float:fMe[3], Float:fThem[3], Float:fPos[3], area;
	pev(plr, pev_origin, fMe);
	pev(seeker, pev_origin, fThem);
	g_fHbFledAt[plr] = get_gametime();
	g_HbFlees[plr]++;
	
	new Float:fGap = get_distance_f(fMe, fThem);
	new bool:bSpots;
	new count = hnsbot_candidate_count(bSpots);
	new step = count / 2000 + 1;
	
	// (seen by it, not too near nor too far: a flashbang back at it on the way)
	hnsbot_flash(plr, seeker, fGap);
	
	// the best few by distance first (a route each is too much for every spot)
	new Float:fPick[HB_FLEE_PICKS][3], Float:fPickScore[HB_FLEE_PICKS], picks;
	
	// (well away: a hider who ran 300 and crouched was looked for right there - a seeker who loses someone
	// searches round where it last saw him first. Nothing that far: as near as before)
	for( new pass = 0; pass < 2 && !picks; pass++ )
	for( new i = random(step); i < count; i += step )
	{
		new Float:fScore = hnsbot_candidate(i, bSpots, fPos, area) * 0.5;
		if( botnav_ladder_near(fPos, 64.0) )
		{
			continue;
		}
		// (nor anywhere no seeker can get to: a ledge dropped onto is out of the game, not away - hns_snowtown's hiders
		// ran to one and the seekers stood under it for the rest of the round)
		if( g_bHbFloods && botnav_flood_dist(0, area) < 0.0 )
		{
			continue;
		}
		// (nor down into a pit with no way back out, but when there's nowhere else: Chase's cornered runners fled into
		// hns_nova's one-area east pit and stood there till they were stabbed)
		if( pass == 0 && botnav_pocket(fPos) )
		{
			continue;
		}
		new Float:fMeDist = get_distance_f(fMe, fPos);
		new Float:fThemDist = get_distance_f(fThem, fPos);
		
		if( pass == 0 && (fMeDist < 500.0 || fMeDist > 2200.0 || fThemDist < 700.0 || fThemDist < fMeDist + 150.0) )
		{
			continue;
		}
		if( pass == 1 && (fMeDist < 250.0 || fMeDist > 1600.0 || fThemDist < 600.0 || fThemDist < fMeDist + 150.0) )
		{
			continue;
		}
		// (not somewhere another seeker is at)
		if( hnsbot_seeker_near(fPos, pass ? 300.0 : 450.0) )
		{
			continue;
		}
		
		fScore += fThemDist - fMeDist * 0.4 + random_float(0.0, 200.0) + hnsplan_flee_bonus(plr, fPos);
		// (high ground kept: down off a roof is where the seekers are)
		if( fMe[2] - 36.0 - fPos[2] > 120.0 )
		{
			fScore -= floatmin(fMe[2] - 36.0 - fPos[2], 800.0);
		}
		// (searched already: the seekers have been and gone)
		if( i < HS_MAX_CAND && g_fHbSwept[i] > 0.0 && get_gametime() - g_fHbSwept[i] > 4.0 )
		{
			fScore += 400.0;
		}
		// (not where the other hiders are or are running to: four ran into one corner and died there together)
		new Float:fCrowd = hnsbot_crowd(plr, fPos);
		if( fCrowd < 500.0 )
		{
			fScore -= (500.0 - fCrowd) * 2.0;
		}
		
		// keep it among the best HB_FLEE_PICKS (replacing the worst)
		new slot = -1;
		
		if( picks < HB_FLEE_PICKS )
		{
			slot = picks++;
		}
		else
		{
			new Float:fWorst = 999999.0;
			
			for( new k = 0; k < HB_FLEE_PICKS; k++ )
			{
				if( fPickScore[k] < fWorst )
				{
					fWorst = fPickScore[k];
					slot = k;
				}
			}
			
			if( fScore <= fWorst )
			{
				slot = -1;
			}
		}
		
		if( slot >= 0 )
		{
			fPick[slot] = fPos;
			fPickScore[slot] = fScore;
		}
	}
	
	// out of the seeker's sight counts for a lot
	for( new k = 0; k < picks; k++ )
	{
		fPos = fPick[k];
		fPos[2] += 36.0;
		
		if( !hnsbot_seeker_sees(seeker, fPos) )
		{
			fPickScore[k] += 600.0;
		}
	}
	
	// best first, the first one with a safe route
	for( new tries = 0; tries < picks; tries++ )
	{
		new best = -1, Float:fBest = -999999.0;
		
		for( new k = 0; k < picks; k++ )
		{
			if( fPickScore[k] > fBest )
			{
				fBest = fPickScore[k];
				best = k;
			}
		}
		
		if( best == -1 )
		{
			break;
		}
		
		fPickScore[best] = -9999999.0;
		
		if( !hnsbot_route_safe(fMe, fPick[best], fThem, fGap) )
		{
			continue;
		}
		
		g_fHbSpot[plr] = fPick[best];
		g_bHbSneaking[plr] = false;
		g_fHbRunPos[plr] = fMe;
		g_fHbRunPosAt[plr] = get_gametime();
		botnav_set_speed(plr, 0.0);
		// (up and down ladders too - a ladder's an escape, and the way the route checked; no roof's edge
		// stepped off on the run; and round a crouch-only stretch where it can - a vent at a third of the speed,
		// a seeker 900 back caught up)
		g_HbDestHow[plr] = 2;
		botnav_path_to(plr, fPick[best], HS_RUN);
		hnsbot_moving(plr);
		g_HbState[plr] = HB_FLEEING;
		g_HbRuns[plr]++;
		return;
	}
	
	// cornered. In the dark keeping still is the best hope - unless the seeker is right on it (a seeker
	// looking at a hider that close makes him out in the dark too: the bot hiders crouched where they
	// were found and were stabbed there, 248 of 252 on hns_2k12); in the light the seeker has it. Then
	// it tries to slip past anyway (the best place there's any route to)
	if( !(pev(plr, pev_flags) & FL_NOTARGET) || fGap < 260.0 )
	{
		for( new k = 0; k < picks; k++ )
		{
			fPos = fPick[k];
			
			if( botnav_route(fMe, fPos, g_fHbRoute, 1, 3) )
			{
				g_fHbSpot[plr] = fPos;
				g_bHbSneaking[plr] = false;
				botnav_set_speed(plr, 0.0);
				g_HbDestHow[plr] = 3;
				botnav_path_to(plr, fPos, HS_RUN);
				hnsbot_moving(plr);
				g_HbState[plr] = HB_FLEEING;
				g_HbRuns[plr]++;
				return;
			}
		}
	}
	
	botnav_hold(plr, 1);
	g_HbState[plr] = HB_HIDDEN;
}


// Where the seekers have been: each hiding spot a living seeker is within 300 of now, with nothing in between,
// counts as searched (from now)
hnsbot_sweep(Float:fNow)
{
	new bool:bSpots;
	new count = min(hnsbot_candidate_count(bSpots), HS_MAX_CAND);
	new Float:fSeek[32][3], n;
	for( new i = 1; i <= g_MaxPlayers && n < 32; i++ )
	{
		if( g_bConnected[i] && g_bAlive[i] && cs_get_user_team(i) == HNS_TEAM_SEEKER )
		{
			pev(i, pev_origin, fSeek[n++]);
		}
	}
	if( !n )
	{
		return;
	}
	new Float:fPos[3], area;
	for( new c = 0; c < count; c++ )
	{
		hnsbot_candidate(c, bSpots, fPos, area);
		fPos[2] += 36.0;
		for( new k = 0; k < n; k++ )
		{
			if( get_distance_f(fPos, fSeek[k]) < 300.0 )
			{
				new Float:fFrac;
				engfunc(EngFunc_TraceLine, fSeek[k], fPos, IGNORE_MONSTERS, 0, 0);
				get_tr2(0, TR_flFraction, fFrac);
				if( fFrac >= 1.0 )
				{
					g_fHbSwept[c] = fNow;
					break;
				}
			}
		}
	}
}

// A seeker working its way toward this hider without having it yet: the nearest within 900, closer by 60+ than
// a second and a half ago, and not seeing it now (that's hnsbot_threat's). 0: none
hnsbot_coming(plr, Float:fNow)
{
	new Float:fMe[3], Float:fThem[3], nearest, Float:fBest = 900.0;
	pev(plr, pev_origin, fMe);
	for( new i = 1; i <= g_MaxPlayers; i++ )
	{
		if( !g_bConnected[i] || !g_bAlive[i] || cs_get_user_team(i) != HNS_TEAM_SEEKER )
		{
			continue;
		}
		pev(i, pev_origin, fThem);
		new Float:fDist = get_distance_f(fMe, fThem);
		if( fDist < fBest && !hnsbot_below(i, fMe) )
		{
			fBest = fDist;
			nearest = i;
		}
	}
	if( !nearest )
	{
		g_fHbSeekDAt[plr] = 0.0;
		return 0;
	}
	if( g_fHbSeekDAt[plr] <= 0.0 || fNow - g_fHbSeekDAt[plr] > 3.0 )
	{
		g_fHbSeekD[plr] = fBest;
		g_fHbSeekDAt[plr] = fNow;
		return 0;
	}
	if( fNow - g_fHbSeekDAt[plr] < 1.5 )
	{
		return 0;
	}
	new bool:bCloser = fBest < g_fHbSeekD[plr] - 60.0;
	g_fHbSeekD[plr] = fBest;
	g_fHbSeekDAt[plr] = fNow;
	if( !bCloser )
	{
		return 0;
	}
	fMe[2] += 17.0;
	return hnsbot_seeker_sees(nearest, fMe) ? 0 : nearest;
}

// A flashbang back at the seeker who has spotted it, thrown as it runs off: out with it, eyes on the seeker (it
// runs the other way all the same - gm_botnav steers by velocity), the pin pulled and let go; the knife back
// out after. A blinded bot seeker loses the hider it chased. What hiders who know the game do when found
hnsbot_flash(plr, seeker, Float:fGap)
{
	new Float:fNow = get_gametime();
	if( !get_pcvar_num(hns_bot_flash) || g_HbFlash[plr] || fNow < g_fHbFlashNext[plr] || fGap < 150.0 || fGap > 800.0 )
	{
		return;
	}
	new ammo = cs_get_user_bpammo(plr, CSW_FLASHBANG);
	if( ammo <= 0 || !user_has_weapon(plr, CSW_FLASHBANG) )
	{
		return;
	}
	new Float:fMe[3];
	pev(plr, pev_origin, fMe);
	fMe[2] += 17.0;
	if( !hnsbot_seeker_sees(seeker, fMe) )
	{
		return;
	}
	g_fHbFlashNext[plr] = fNow + 8.0;
	g_HbNade[plr] = CSW_FLASHBANG;
	g_HbFlash[plr] = 1;
	g_fHbFlashAt[plr] = fNow;
	g_HbFlashAmmo[plr] = ammo;
	engclient_cmd(plr, "weapon_flashbang");
	new Float:fThem[3];
	pev(seeker, pev_origin, fThem);
	fThem[2] += 40.0;
	botnav_look(plr, fThem, 1.8);
}

hnsbot_flash_cmd(plr, uc)
{
	new Float:fNow = get_gametime(), Float:t = fNow - g_fHbFlashAt[plr];
	new buttons = get_uc(uc, UC_Buttons) & ~(IN_ATTACK | IN_ATTACK2);
	switch( g_HbFlash[plr] )
	{
		case 1:
		{
			// (out and ready: the pin)
			if( hns_get_weapon(plr) == g_HbNade[plr] && t >= 0.8 )
			{
				g_HbFlash[plr] = 2;
				g_fHbFlashAt[plr] = fNow;
				buttons |= IN_ATTACK;
			}
			else if( t > 2.0 )
			{
				g_HbFlash[plr] = 0;	// (never came out)
				engclient_cmd(plr, "weapon_knife");
			}
		}
		case 2:
		{
			// (held a moment, then let go: it flies once the throw's wound up)
			if( t < 0.15 )
			{
				buttons |= IN_ATTACK;
			}
			else
			{
				g_HbFlash[plr] = 3;
				g_fHbFlashAt[plr] = fNow;
			}
		}
		case 3:
		{
			if( t > 0.9 )
			{
				new bool:bThrown = cs_get_user_bpammo(plr, g_HbNade[plr]) < g_HbFlashAmmo[plr] || !user_has_weapon(plr, g_HbNade[plr]);
				if( bThrown )
				{
					g_HbFlashes[plr]++;
				}
				if( get_pcvar_num(hns_bot_debug) )
				{
					log_message("%s bot=%d thrown=%d", g_HbNade[plr] == CSW_SMOKEGRENADE ? "HNS_SMOKE" : "HNS_FLASH", plr, bThrown);
				}
				g_HbFlash[plr] = 0;
				engclient_cmd(plr, "weapon_knife");
			}
		}
	}
	set_uc(uc, UC_Buttons, buttons);
}

// Still chased after a run: a seeker within 1000 that's come 80 nearer in the last second or so, seeing it or not
hnsbot_chased(plr)
{
	new Float:fMe[3], Float:fThem[3];
	pev(plr, pev_origin, fMe);
	for( new i = 1; i <= g_MaxPlayers; i++ )
	{
		if( !g_bConnected[i] || !g_bAlive[i] || cs_get_user_team(i) != HNS_TEAM_SEEKER )
		{
			continue;
		}
		pev(i, pev_origin, fThem);
		new Float:fDist = get_distance_f(fMe, fThem);
		if( fDist > 1000.0 || hnsbot_below(i, fMe) )
		{
			continue;
		}
		// (coming this way: its speed toward the hider)
		new Float:fVel[3];
		pev(i, pev_velocity, fVel);
		new Float:fToward = ((fMe[0] - fThem[0]) * fVel[0] + (fMe[1] - fThem[1]) * fVel[1]) / floatmax(fDist, 1.0);
		if( fToward > 80.0 )
		{
			return i;
		}
	}
	return 0;
}

// Slipping off before it's found: a hiding spot 250-1400 away, further from every seeker than it is now (and 500 at
// least), the seekers' way already searched counting most, out of their sight and dark counting too; there at a
// walk (no footsteps), on a route that never comes nearer the one coming than now
hnsbot_sneak(plr, seeker)
{
	new Float:fNow = get_gametime();
	g_fHbSneakAt[plr] = fNow + 4.0;
	new Float:fMe[3], Float:fThem[3], Float:fPos[3], area;
	pev(plr, pev_origin, fMe);
	pev(seeker, pev_origin, fThem);
	new Float:fSeek[32][3], seekers[32], n;
	for( new i = 1; i <= g_MaxPlayers && n < 32; i++ )
	{
		if( g_bConnected[i] && g_bAlive[i] && cs_get_user_team(i) == HNS_TEAM_SEEKER )
		{
			seekers[n] = i;
			pev(i, pev_origin, fSeek[n++]);
		}
	}
	new bool:bSpots;
	new count = min(hnsbot_candidate_count(bSpots), HS_MAX_CAND);
	new Float:fPick[HB_FLEE_PICKS][3], Float:fPickScore[HB_FLEE_PICKS], picks;
	for( new i = 0; i < count; i++ )
	{
		new Float:fScore = hnsbot_candidate(i, bSpots, fPos, area) * 0.5;
		if( botnav_ladder_near(fPos, 64.0) )
		{
			continue;
		}
		// (nor anywhere no seeker can get to: a ledge dropped onto is out of the game, not away - hns_snowtown's hiders
		// ran to one and the seekers stood under it for the rest of the round)
		if( g_bHbFloods && botnav_flood_dist(0, area) < 0.0 )
		{
			continue;
		}
		// (nor down into a pit with no way back out)
		if( botnav_pocket(fPos) )
		{
			continue;
		}
		new Float:fMeDist = get_distance_f(fMe, fPos);
		if( fMeDist < 250.0 || fMeDist > 1600.0 || hnsbot_memo_near(g_fHbBright, g_HbBrightN, fPos) )
		{
			continue;
		}
		// (searched already, a while back: the seekers have moved on from there - past the one coming is fine,
		// out of its way; anywhere else, further from it than here)
		new bool:bSwept = g_fHbSwept[i] > 0.0 && fNow - g_fHbSwept[i] > 4.0;
		new bool:bOk = true;
		for( new k = 0; k < n && bOk; k++ )
		{
			new Float:fThemDist = get_distance_f(fSeek[k], fPos);
			if( seekers[k] == seeker && !bSwept )
			{
				bOk = fThemDist >= 500.0 && fThemDist >= get_distance_f(fSeek[k], fMe) + 150.0;
			}
			else
			{
				bOk = fThemDist >= 400.0;
			}
		}
		if( !bOk )
		{
			continue;
		}
		if( bSwept )
		{
			fScore += 900.0;
		}
		if( hnsbot_memo_near(g_fHbDark, g_HbDarkN, fPos) )
		{
			fScore += 400.0;
		}
		new Float:fCrowd = hnsbot_crowd(plr, fPos);
		if( fCrowd < 500.0 )
		{
			fScore -= (500.0 - fCrowd) * 2.0;
		}
		fScore += get_distance_f(fThem, fPos) * 0.3 - fMeDist * 0.4 + random_float(0.0, 200.0);
		new slot = -1;
		if( picks < HB_FLEE_PICKS )
		{
			slot = picks++;
		}
		else
		{
			new Float:fWorst = 999999.0;
			for( new k = 0; k < HB_FLEE_PICKS; k++ )
			{
				if( fPickScore[k] < fWorst )
				{
					fWorst = fPickScore[k];
					slot = k;
				}
			}
			if( fScore <= fWorst )
			{
				slot = -1;
			}
		}
		if( slot >= 0 )
		{
			fPick[slot] = fPos;
			fPickScore[slot] = fScore;
		}
	}
	// (out of every seeker's sight there)
	for( new k = 0; k < picks; k++ )
	{
		fPos = fPick[k];
		fPos[2] += 36.0;
		new bool:bSeen;
		for( new j = 0; j < n && !bSeen; j++ )
		{
			bSeen = hnsbot_seeker_sees(seekers[j], fPos);
		}
		if( !bSeen )
		{
			fPickScore[k] += 600.0;
		}
	}
	new Float:fGap = get_distance_f(fMe, fThem);
	for( new tries = 0; tries < picks; tries++ )
	{
		new best = -1, Float:fBest = -999999.0;
		for( new k = 0; k < picks; k++ )
		{
			if( fPickScore[k] > fBest )
			{
				fBest = fPickScore[k];
				best = k;
			}
		}
		if( best == -1 )
		{
			break;
		}
		fPickScore[best] = -9999999.0;
		if( !hnsbot_route_safe(fMe, fPick[best], fThem, fGap) )
		{
			continue;
		}
		if( get_pcvar_num(hns_bot_debug) )
		{
			log_message("HNS_SNEAK bot=%d from=%.0f %.0f %.0f to=%.0f %.0f %.0f seeker=%d gap=%.0f", plr, fMe[0], fMe[1], fMe[2], fPick[best][0], fPick[best][1], fPick[best][2], seeker, fGap);
		}
		g_fHbSpot[plr] = fPick[best];
		g_bHbSneaking[plr] = true;
		botnav_set_speed(plr, HB_WALK);
		botnav_path_to(plr, fPick[best], HS_ROUTE);
		hnsbot_moving(plr);
		g_HbState[plr] = HB_FLEEING;
		g_fHbFledAt[plr] = fNow;
		g_HbSneaks[plr]++;
		return;
	}
	g_fHbSneakAt[plr] = fNow + 2.0;
	if( get_pcvar_num(hns_bot_debug) )
	{
		log_message("HNS_SNEAK none bot=%d seeker=%d gap=%.0f picks=%d", plr, seeker, fGap, picks);
	}
}

/*====================================================================================================
 CZ bot patch: helpers for the hiders, and searching bot seekers

 Hiders: a route that moves nowhere for 3 seconds counts as failed. Once settled during hide time a
 bot checks the light where it crouches (hns_bot_stealth's darkness is what hides it from bot
 seekers): too lit, it remembers the spot and goes somewhere else while there's time; dark enough,
 it remembers that too, and later picks favour known dark spots and skip known lit ones.

 Seekers (hns_bot_seek 1): once the hide time is over each bot seeker walks from hiding spot to
 hiding spot, nearest first, skipping the ones another seeker is checking or has checked this round.
 A hider running within 1000 units (footsteps) sends it there first. It fights anyone it really
 sees (gm_botnav hands it to its brain), so hiders in the dark are still only found up close.
====================================================================================================*/

hnsbot_moving(plr)
{
	pev(plr, pev_origin, g_fHbLastPos[plr]);
	g_fHbMovedAt[plr] = get_gametime();
}

// On a route but hasn't moved 48 units in 3 seconds
bool:hnsbot_stuck(plr, Float:fNow, Float:fAfter = 3.0)
{
	new Float:fPos[3];
	pev(plr, pev_origin, fPos);

	if( get_distance_f(fPos, g_fHbLastPos[plr]) > 48.0 )
	{
		g_fHbLastPos[plr][0] = fPos[0];
		g_fHbLastPos[plr][1] = fPos[1];
		g_fHbLastPos[plr][2] = fPos[2];
		g_fHbMovedAt[plr] = fNow;
		return false;
	}

	// (once each 3 s it stands, not every think after: stuck counted every quarter second, a seeker was sent somewhere new
	// four times a second, waited for each route, never moved for it and was stuck again - two to four new goals a second
	// on hns_nova and hns_etheral, the route searches of the whole team taken up)
	if( fNow - g_fHbMovedAt[plr] > fAfter )
	{
		g_fHbMovedAt[plr] = fNow;
		return true;
	}
	return false;
}

// 1: too lit for hns_bot_stealth to hide a crouching hider here, 0: dark enough, -1: no stealth
hnsbot_spot_lit(plr)
{
	new p = get_cvar_pointer("hns_bot_stealth");

	if( !p || !get_pcvar_num(p) )
	{
		return -1;
	}

	new dark = get_cvar_num("hns_bot_stealth_dark") + 20; // crouched (hns_bot_stealth's CROUCH_BONUS)

	return (engfunc(EngFunc_GetEntityIllum, plr) >= dark) ? 1 : 0;
}

bool:hnsbot_memo_near(const Float:fList[][3], n, const Float:fPos[3])
{
	for( new i = 0; i < n; i++ )
	{
		if( get_distance_f(fList[i], fPos) < 80.0 )
		{
			return true;
		}
	}

	return false;
}

hnsbot_memo(Float:fList[][3], &n, const Float:fPos[3])
{
	if( hnsbot_memo_near(fList, n, fPos) )
	{
		return;
	}

	// full: the newest replaces the last
	new i = (n < HB_MEMO) ? n++ : HB_MEMO - 1;
	fList[i][0] = fPos[0];
	fList[i][1] = fPos[1];
	fList[i][2] = fPos[2];
}

// The seekers split the map between them, as people do ("I'll take the houses, you go long"): the hiding
// spots in as many parts as there are bot seekers (k-means on where they are), one part each; a seeker looks
// through its own part first, the rest after (once a round, the first time one picks a spot)
hnsseek_split()
{
	// (Chase too, by its own learned level: the weakest split as a pub does - hns_green_me's seekers at the weakest level,
	// splitting the sweep, went from winning 6 in 10 to 8)
	new lvl = hnschase_level();
	return (lvl >= 0) ? g_HkSplitAt[lvl] : 1;
}

hnsseek_regions()
{
	new split = hnsseek_split();
	// (the seekers still searching: alive, not after someone)
	new active;
	for( new i = 1; i <= g_MaxPlayers; i++ )
	{
		if( g_bHsOn[i] && g_bAlive[i] && !hnsseek_fighting(i) )
		{
			active++;
		}
	}
	if( g_HsRegionsRound == g_PlRoundNo && (split < 2 || active == g_HsRegionsN || active < 2) )
	{
		return;
	}
	g_HsRegionsRound = g_PlRoundNo;
	g_HsRegionsN = active;
	if( split == 0 )
	{
		g_HsRegions = 0;
		return;
	}
	new seekers[32], k;
	for( new i = 1; i <= g_MaxPlayers; i++ )
	{
		g_HsMyRegion[i] = -1;
		if( g_bHsOn[i] && g_bAlive[i] && (split < 2 || !hnsseek_fighting(i)) && k < 8 )
		{
			seekers[k++] = i;
		}
	}
	g_HsRegions = k;
	new bool:bSpots;
	new count = min(hnsbot_candidate_count(bSpots), HS_MAX_CAND);
	if( k < 2 || count < k * 3 )
	{
		g_HsRegions = 0;
		return;
	}
	new Float:fCent[8][3], Float:fSum[8][3], num[8], Float:fPos[3], area;
	for( new c = 0; c < k; c++ )
	{
		hnsbot_candidate((c * count) / k + random(count / k), bSpots, fCent[c], area);
	}
	for( new it = 0; it < 8; it++ )
	{
		for( new c = 0; c < k; c++ )
		{
			fSum[c][0] = fSum[c][1] = fSum[c][2] = 0.0;
			num[c] = 0;
		}
		for( new i = 0; i < count; i++ )
		{
			hnsbot_candidate(i, bSpots, fPos, area);
			new best, Float:fBest = 999999.0;
			for( new c = 0; c < k; c++ )
			{
				new Float:d = get_distance_f(fPos, fCent[c]);
				if( d < fBest )
				{
					fBest = d;
					best = c;
				}
			}
			g_HsRegion[i] = best;
			fSum[best][0] += fPos[0];
			fSum[best][1] += fPos[1];
			fSum[best][2] += fPos[2];
			num[best]++;
		}
		for( new c = 0; c < k; c++ )
		{
			if( num[c] )
			{
				fCent[c][0] = fSum[c][0] / float(num[c]);
				fCent[c][1] = fSum[c][1] / float(num[c]);
				fCent[c][2] = fSum[c][2] / float(num[c]);
			}
		}
	}
	// (each seeker its own part; which is luck - or, splitting well, the part nearest each, nearest pair first)
	new order[8];
	for( new c = 0; c < k; c++ )
	{
		order[c] = c;
	}
	if( split >= 2 )
	{
		new bool:used[8], Float:fMe[3];
		for( new n = 0; n < k; n++ )
		{
			new bs = -1, bc = -1, Float:fBest = 999999.0;
			for( new si = 0; si < k; si++ )
			{
				if( g_HsMyRegion[seekers[si]] >= 0 )
				{
					continue;
				}
				pev(seekers[si], pev_origin, fMe);
				for( new c = 0; c < k; c++ )
				{
					if( used[c] )
					{
						continue;
					}
					new Float:d = get_distance_f(fMe, fCent[c]);
					if( d < fBest )
					{
						fBest = d;
						bs = si;
						bc = c;
					}
				}
			}
			if( bs < 0 )
			{
				break;
			}
			used[bc] = true;
			g_HsMyRegion[seekers[bs]] = bc;
		}
		return;
	}
	for( new c = k - 1; c > 0; c-- )
	{
		new j = random(c + 1), t = order[c];
		order[c] = order[j];
		order[j] = t;
	}
	for( new c = 0; c < k; c++ )
	{
		g_HsMyRegion[seekers[c]] = order[c];
	}
}

// (hns_bot_debug 1, a round the hiders won: how much of the map's hiding spots the seekers got through, and for each
// hider left, the spot nearest him and whether it was counted as looked at)
// A seeker done with spot i: got there (and looked round it - anyone crouched within 200 in its sight is found:
// a spot's hider sits beside it, not on it) or didn't (a ledge it couldn't get up to, stuck on the way: the spot isn't
// looked at for that - twice, and it's let go). Classic's survivors were mostly at spots counted as looked at by
// seekers who never got to them. true: it found someone and is after him
bool:hnsseek_spot_done(plr, i, bool:bArrived, Float:fNow)
{
	new bool:bSpots, Float:fSpot[3], area;
	hnsbot_candidate_count(bSpots);
	hnsbot_candidate(i, bSpots, fSpot, area);
	new Float:fMe[3];
	pev(plr, pev_origin, fMe);
	if( get_pcvar_num(hns_bot_reach_rule) && !bArrived && get_distance_f(fMe, fSpot) > 200.0 && ++g_HsSpotFail[i] < 2 )
	{
		g_HsClaim[i] = 0;
		g_HsTarget[plr] = -1;
		return false;
	}
	g_bHsChecked[i] = true;
	// (a spot in a pocket, looked at from its edge: anyone there in sight from up to 700 away)
	new Float:fLook = (botnav_pocket(fSpot) && !botnav_pocket(fMe)) ? 700.0 : 250.0;
	if( get_distance_f(fMe, fSpot) > fLook )
	{
		return false;
	}
	new Float:fThem[3];
	for( new h = 1; h <= g_MaxPlayers; h++ )
	{
		if( !g_bConnected[h] || !g_bAlive[h] || cs_get_user_team(h) != HNS_TEAM_HIDER )
		{
			continue;
		}
		pev(h, pev_origin, fThem);
		if( get_distance_f(fThem, fSpot) < ((fLook > 250.0) ? 400.0 : 200.0) && hnsbot_seeker_sees(plr, fThem) )
		{
			// (the same one found from the same spot three times in 30 s, it can't get at him from here - a ledge below
			// it on hns_nova's east side held seekers a minute and a half: left for 20 s, on with the sweep)
			if( h == g_HsFoundH[plr] && fNow - g_fHsFoundAt[plr] < 30.0 )
			{
				if( ++g_HsFoundN[plr] >= 3 )
				{
					g_fHsSkipHUntil[plr] = fNow + 20.0;
					g_HsFoundN[plr] = 0;
				}
			}
			else
			{
				g_HsFoundH[plr] = h;
				g_fHsFoundAt[plr] = fNow;
				g_HsFoundN[plr] = 1;
			}
			if( h == g_HsFoundH[plr] && fNow < g_fHsSkipHUntil[plr] )
			{
				continue;
			}
			g_fHsClue[plr] = fThem;
			g_fHsClueAt[plr] = fNow;
			return true;
		}
	}
	return false;
}

hnsseek_remember()
{
	if( g_bChase )
	{
		return;
	}
	new bool:bSpots;
	new count = min(hnsbot_candidate_count(bSpots), HS_MAX_CAND);
	new Float:fPos[3], Float:fMe[3], area;
	for( new plr = 1; plr <= g_MaxPlayers; plr++ )
	{
		if( !g_bConnected[plr] || !g_bAlive[plr] || cs_get_user_team(plr) != HNS_TEAM_HIDER )
		{
			continue;
		}
		pev(plr, pev_origin, fMe);
		new best = -1, Float:fBest = 200.0;
		for( new i = 0; i < count; i++ )
		{
			hnsbot_candidate(i, bSpots, fPos, area);
			new Float:d = get_distance_f(fPos, fMe);
			if( d < fBest )
			{
				fBest = d;
				best = i;
			}
		}
		if( best >= 0 && g_HsFavor[best] < 10 )
		{
			g_HsFavor[best]++;
		}
	}
}

// Spots only ladders reach still not looked at this round (the forced climbers' reason to go up)
bool:hnsseek_ladder_spots_left()
{
	if( !g_bHsFlatDone )
	{
		return false;
	}
	new bool:bSpots;
	new count = min(hnsbot_candidate_count(bSpots), HS_MAX_CAND);
	for( new i = 0; i < count; i++ )
	{
		if( !g_bHsChecked[i] && botnav_flood_dist(7, hnsbot_spot_area(i)) < 0.0 && botnav_flood_dist(0, hnsbot_spot_area(i)) >= 0.0 )
		{
			return true;
		}
	}
	return false;
}

hnsbot_spot_area(i)
{
	new bool:bSpots, Float:fP[3], area;
	hnsbot_candidate_count(bSpots);
	hnsbot_candidate(i, bSpots, fP, area);
	return area;
}

hnsseek_report()
{
	if( !get_pcvar_num(hns_bot_debug) || g_bChase )
	{
		return;
	}
	new bool:bSpots;
	new count = min(hnsbot_candidate_count(bSpots), HS_MAX_CAND);
	new checked;
	for( new i = 0; i < count; i++ )
	{
		if( g_bHsChecked[i] )
		{
			checked++;
		}
	}
	log_message("HNS_SWEEP spots=%d checked=%d", count, checked);
	new Float:fPos[3], Float:fMe[3], area;
	for( new plr = 1; plr <= g_MaxPlayers; plr++ )
	{
		if( !g_bConnected[plr] || !g_bAlive[plr] || cs_get_user_team(plr) != HNS_TEAM_HIDER )
		{
			continue;
		}
		pev(plr, pev_origin, fMe);
		new best = -1, Float:fBest = 999999.0;
		for( new i = 0; i < count; i++ )
		{
			hnsbot_candidate(i, bSpots, fPos, area);
			new Float:d = get_distance_f(fPos, fMe);
			if( d < fBest )
			{
				fBest = d;
				best = i;
			}
		}
		new owner, Float:fNear = 99999.0;
		if( best >= 0 && g_HsRegions )
		{
			for( new s2 = 1; s2 <= g_MaxPlayers; s2++ )
			{
				if( g_bAlive[s2] && g_bHsOn[s2] && g_HsMyRegion[s2] == g_HsRegion[best] )
				{
					owner = s2;
				}
			}
		}
		for( new s3 = 1; s3 <= g_MaxPlayers; s3++ )
		{
			if( g_bAlive[s3] && g_bHsOn[s3] )
			{
				new Float:fS[3];
				pev(s3, pev_origin, fS);
				fNear = floatmin(fNear, get_distance_f(fS, fMe));
			}
		}
		log_message("HNS_SURV hider=%d at=%.0f %.0f %.0f spot=%d off=%.0f checked=%d miss=%.2f walk=%.0f fails=%d claim=%d region=%d owner=%d favor=%d nearest=%.0f pocket=%d",
			plr, fMe[0], fMe[1], fMe[2], best, fBest, best >= 0 ? g_bHsChecked[best] : 0, best >= 0 ? g_fHsMiss[best] : 1.0,
			best >= 0 ? botnav_flood_dist(0, hnsbot_spot_area(best)) : -1.0, best >= 0 ? g_HsSpotFail[best] : 0, best >= 0 ? g_HsClaim[best] : 0,
			best >= 0 ? g_HsRegion[best] : -1, owner, best >= 0 ? g_HsFavor[best] : 0, fNear, botnav_pocket(fMe));
	}
}

hnsseek_round_reset()
{
	g_PlRoundNo++;
	for( new i = 0; i < HS_MAX_CAND; i++ )
	{
		g_bHsChecked[i] = false;
		g_fHsMiss[i] = 1.0;
		g_fHbSwept[i] = 0.0;
		g_HsClaim[i] = 0;
		g_HsSpotFail[i] = 0;
		g_fHsCheckedAt[i] = 0.0;
	}
	g_HsRegionsN = -1;

	for( new plr = 1; plr <= g_MaxPlayers; plr++ )
	{
		hnsseek_release(plr);
		g_fHbSeekDAt[plr] = 0.0;
		g_fHbSneakAt[plr] = 0.0;
		g_HbSneaks[plr] = 0;
	}
}

// The hiding spots round a place: to be looked at again
hnsseek_unlook(const Float:fAround[3], Float:fRange)
{
	new bool:bSpots;
	new count = min(hnsbot_candidate_count(bSpots), HS_MAX_CAND);
	new Float:fPos[3], area;
	for( new i = 0; i < count; i++ )
	{
		hnsbot_candidate(i, bSpots, fPos, area);
		if( get_distance_f(fPos, fAround) < fRange )
		{
			g_bHsChecked[i] = false;
			g_fHsMiss[i] = 1.0;
		}
	}
}

hnsseek_release(plr)
{
	hnsplan_unbrain(plr);
	if( g_bHsOn[plr] && g_bHbBotNav )
	{
		botnav_stop(plr);
		// (gm_botnav keeps a walk cap until it's lifted: a seeker let go at a hiding spot's last
		// steps would walk the whole next round)
		botnav_set_speed(plr, 0.0);
	}

	g_bHsOn[plr] = false;
	g_HsTarget[plr] = -1;
	g_fHsClueAt[plr] = 0.0;
	g_fHsLostAt[plr] = 0.0;
}

// Footsteps: a hider running on the ground is heard by bot seekers within 1000 units. And sight:
// a hider a bot seeker sees (within 1500, not hidden by the darkness) is where it goes, and keeps
// going after losing it (the last place it saw it)
hnsseek_clues(Float:fNow)
{
	new Float:fVel[3], Float:fPos[3], Float:fThem[3];
	new lvlS = hnschase_level();
	new Float:fSight = (lvlS >= 0) ? (g_bChase ? g_fHcSightAt[lvlS] : g_fHkSightAt[lvlS]) : 1500.0;
	
	for( new h = 1; h <= g_MaxPlayers; h++ )
	{
		if( !g_bConnected[h] || !g_bAlive[h] || cs_get_user_team(h) != HNS_TEAM_HIDER || (pev(h, pev_flags) & FL_NOTARGET) )
		{
			continue;
		}
		
		pev(h, pev_origin, fPos);
		
		for( new s = 1; s <= g_MaxPlayers; s++ )
		{
			if( !g_bHsOn[s] || !g_bAlive[s] )
			{
				continue;
			}
			
			pev(s, pev_origin, fThem);
			
			if( get_distance_f(fPos, fThem) < fSight && hnsbot_seeker_sees(s, fPos) )
			{
				if( fNow >= g_fHsCutUntil[s] )
				{
					g_fHsClue[s][0] = fPos[0];
					g_fHsClue[s][1] = fPos[1];
					g_fHsClue[s][2] = fPos[2];
				}
				g_fHsClueAt[s] = fNow;
				g_fHsSeen[h] = fPos;
				pev(h, pev_velocity, g_fHsSeenVel[h]);
				g_fHsSeenAt[h] = fNow;
			}
		}
	}

	hnsseek_calls(fNow);

	for( new h = 1; h <= g_MaxPlayers; h++ )
	{
		if( !g_bConnected[h] || !g_bAlive[h] || cs_get_user_team(h) != HNS_TEAM_HIDER )
		{
			continue;
		}

		new flags = pev(h, pev_flags);
		pev(h, pev_velocity, fVel);

		if( !(flags & FL_ONGROUND) || (flags & FL_DUCKING) || fVel[0] * fVel[0] + fVel[1] * fVel[1] < 140.0 * 140.0 )
		{
			continue;
		}
		// (Chase: a T's steps are heard only when the server lets them be - hns_footsteps 1 or 3 silences hiders, and
		// a seeker who followed silent runners through walls ran every chase down)
		if( g_bChase && (get_pcvar_num(hns_footsteps) & 1) )
		{
			continue;
		}

		pev(h, pev_origin, fPos);

		for( new s = 1; s <= g_MaxPlayers; s++ )
		{
			if( !g_bHsOn[s] || !g_bAlive[s] )
			{
				continue;
			}

			pev(s, pev_origin, fThem);

			if( get_distance_f(fPos, fThem) < 1000.0 && fNow >= g_fHsCutUntil[s] )
			{
				g_fHsClue[s][0] = fPos[0];
				g_fHsClue[s][1] = fPos[1];
				g_fHsClue[s][2] = fPos[2];
				g_fHsClueAt[s] = fNow;
			}
		}
	}
}

// A seeker that sees a hider calls it; the nearest two others not on a hider of their own (up to 2500
// away) cut him off: where he's running to, half a second's run ahead of him for every 250 units they
// are away, or where he is when he isn't running - from their own side, so he runs into one of them
hnsseek_calls(Float:fNow)
{
	new Float:fThem[3], Float:fTo[3];
	for( new h = 1; h <= g_MaxPlayers; h++ )
	{
		if( !g_bConnected[h] || !g_bAlive[h] || cs_get_user_team(h) != HNS_TEAM_HIDER || fNow - g_fHsSeenAt[h] > 0.6 )
		{
			continue;
		}
		new cut[2] = { 0, 0 }, Float:fCut[2] = { 2500.0, 2500.0 };
		for( new s = 1; s <= g_MaxPlayers; s++ )
		{
			// (its own eyes on someone: that first)
			if( !g_bHsOn[s] || !g_bAlive[s] || fNow - g_fHsClueAt[s] < 1.0 )
			{
				continue;
			}
			pev(s, pev_origin, fThem);
			new Float:fDist = get_distance_f(fThem, g_fHsSeen[h]);
			if( fDist < fCut[0] )
			{
				cut[1] = cut[0];
				fCut[1] = fCut[0];
				cut[0] = s;
				fCut[0] = fDist;
			}
			else if( fDist < fCut[1] )
			{
				cut[1] = s;
				fCut[1] = fDist;
			}
		}
		new Float:fSpeed = floatsqroot(g_fHsSeenVel[h][0] * g_fHsSeenVel[h][0] + g_fHsSeenVel[h][1] * g_fHsSeenVel[h][1]);
		// (Chase: one cuts him off, and only one near enough to hear the call and get there - two seekers sent round to
		// where every runner was headed ran down 90-100% of the Ts on most maps)
		// (at the strongest learned Chase levels a team that talks: two answer the call, from farther - hns_snowtown's and
		// hns_etheral's Ts kept on the move where no seeker came near, the seekers at level 0 and losing)
		new lvl = g_bChase ? hnschase_level() : -1;
		// (and at the weakest three, nobody calls: each seeker on what it sees itself)
		new calls = !g_bChase ? 2 : ((lvl >= 0 && lvl <= 1) ? 2 : ((lvl >= 10) ? 0 : 1));
		new Float:fCallRange = (lvl >= 0 && lvl <= 1) ? 2500.0 : ((lvl == 2 || lvl == 3) ? 2000.0 : 1500.0);
		for( new k = 0; k < calls; k++ )
		{
			new s = cut[k];
			if( !s || (g_bChase && fCut[k] > fCallRange) )
			{
				continue;
			}
			fTo = g_fHsSeen[h];
			if( fSpeed > 140.0 )
			{
				new Float:fAhead = floatmin(900.0, 250.0 + fCut[k] * 0.5);
				new Float:fTry[3];
				fTry[0] = fTo[0] + g_fHsSeenVel[h][0] / fSpeed * fAhead;
				fTry[1] = fTo[1] + g_fHsSeenVel[h][1] / fSpeed * fAhead;
				fTry[2] = fTo[2];
				if( botnav_area_at(fTry) >= 0 )
				{
					fTo = fTry;
				}
			}
			g_fHsClue[s] = fTo;
			// (a call, not its own sight: a moment old already)
			g_fHsClueAt[s] = fNow - 1.5;
		}
		// Two or more after the same runner: the nearest stays on his heels, the others don't tail him in a
		// line - each goes round to where he's running, so he runs into one of them (herded) rather than
		// being followed at the same speed for the rest of the round
		// (not at the weakest two: they tail him)
		if( fSpeed > 140.0 && !(g_bChase && lvl >= 11) )
		{
			new chasers[32], Float:fChaserDist[32], nc, nearest = 0, Float:fNearest = 99999.0;
			for( new s = 1; s <= g_MaxPlayers; s++ )
			{
				if( !g_bHsOn[s] || !g_bAlive[s] || fNow - g_fHsClueAt[s] > 0.3 || fNow < g_fHsCutUntil[s] )
				{
					continue;
				}
				if( get_distance_f(g_fHsClue[s], g_fHsSeen[h]) > 120.0 )
				{
					continue;
				}
				pev(s, pev_origin, fThem);
				fChaserDist[nc] = get_distance_f(fThem, g_fHsSeen[h]);
				chasers[nc] = s;
				if( fChaserDist[nc] < fNearest )
				{
					fNearest = fChaserDist[nc];
					nearest = s;
				}
				nc++;
			}
			for( new c = 0; c < nc; c++ )
			{
				new s = chasers[c];
				if( s == nearest || fChaserDist[c] < fNearest + 250.0 )
				{
					continue;
				}
				new Float:fAhead = floatmin(1000.0, 300.0 + fChaserDist[c] * 0.6);
				new Float:fTry[3];
				fTry[0] = g_fHsSeen[h][0] + g_fHsSeenVel[h][0] / fSpeed * fAhead;
				fTry[1] = g_fHsSeen[h][1] + g_fHsSeenVel[h][1] / fSpeed * fAhead;
				fTry[2] = g_fHsSeen[h][2];
				if( botnav_area_at(fTry) >= 0 )
				{
					g_fHsClue[s] = fTry;
					g_fHsClueAt[s] = fNow;
					g_fHsCutUntil[s] = fNow + 1.5;
				}
			}
		}
	}
}

// The spots round it it has as good as looked at; a glance at the nearest unlooked-at one in sight
hnsseek_scan(plr)
{
	new bool:bSpots;
	new count = min(hnsbot_candidate_count(bSpots), HS_MAX_CAND);
	new Float:fMe[3], Float:fPos[3], area, glance = -1, Float:fGlance = 600.0, Float:fGlancePos[3];
	pev(plr, pev_origin, fMe);
	for( new i = 0; i < count; i++ )
	{
		if( g_bHsChecked[i] )
		{
			continue;
		}
		hnsbot_candidate(i, bSpots, fPos, area);
		new Float:fDist = get_distance_f(fMe, fPos);
		if( fDist > 600.0 )
		{
			continue;
		}
		if( hnsseek_looked(plr, i, fPos, fDist) )
		{
			g_bHsChecked[i] = true;
			continue;
		}
		if( fDist < fGlance && fDist > 120.0 )
		{
			new Float:fTo[3];
			fTo = fPos;
			fTo[2] += 30.0;
			if( hnsbot_seeker_sees(plr, fTo) )
			{
				fGlance = fDist;
				glance = i;
				fGlancePos = fTo;
			}
		}
	}
	if( glance >= 0 )
	{
		botnav_look(plr, fGlancePos, 0.6);
	}
}

// A hiding spot it has looked at by now: in view (below), and a dark one looked at long enough that anyone
// crouched still there would have been made out (hns_bot_stealth's rule, the one that hides him from it) -
// not ticked off at a glance from 300 units it couldn't have seen him from
bool:hnsseek_looked(plr, i, const Float:fPos[3], Float:fDist)
{
	if( !hnsseek_seen_spot(plr, fPos, fDist) )
	{
		return false;
	}
	if( !g_bHsStealth )
	{
		return true;
	}
	new lvl = g_bChase ? -1 : hnschase_level();
	g_fHsMiss[i] *= (1.0 - hns_stealth_look(plr, fPos, (lvl >= 0) ? g_fHkLookAt[lvl] : 0.4));
	return g_fHsMiss[i] < 0.2;
}

// A hiding spot it has as good as looked at: right by it, or close, in view and in front of it (not one
// behind it or round a corner it passed)
bool:hnsseek_seen_spot(plr, const Float:fPos[3], Float:fDist)
{
	// (right by it on its own level; one a little below or above - down in a trench off the walk, up on a ledge - has to
	// be seen like any other: walking past the edge of hnsbr_hoppa's trench "looked at" every spot in it, and the hiders
	// crouched down there won every round)
	if( fDist < 120.0 )
	{
		new Float:fMe[3];
		pev(plr, pev_origin, fMe);
		// (and in sight: a spot round a corner or behind a crate, passed close by, isn't looked at - Classic's survivors
		// were at spots "looked at" that way)
		new Float:fTo2[3];
		fTo2[0] = fPos[0]; fTo2[1] = fPos[1]; fTo2[2] = fPos[2] + 30.0;
		if( floatabs(fPos[2] + 36.0 - fMe[2]) < 40.0 && hnsbot_seeker_sees(plr, fTo2) )
		{
			return true;
		}
	}
	if( fDist > 300.0 )
	{
		return false;
	}
	new Float:fEye[3], Float:fOfs[3], Float:fAng[3], Float:fTo[3];
	pev(plr, pev_origin, fEye);
	pev(plr, pev_view_ofs, fOfs);
	fEye[0] += fOfs[0];
	fEye[1] += fOfs[1];
	fEye[2] += fOfs[2];
	fTo[0] = fPos[0];
	fTo[1] = fPos[1];
	fTo[2] = fPos[2] + 30.0;
	pev(plr, pev_v_angle, fAng);
	new Float:fYaw = floatatan2(fTo[1] - fEye[1], fTo[0] - fEye[0], degrees) - fAng[1];
	while( fYaw > 180.0 )
	{
		fYaw -= 360.0;
	}
	while( fYaw < -180.0 )
	{
		fYaw += 360.0;
	}
	return floatabs(fYaw) < 30.0 && hnsbot_seeker_sees(plr, fTo);
}

// A hider it can see (one the darkness doesn't hide) within gm_botnav's fight range: its brain has it
bool:hnsseek_fighting(plr)
{
	new Float:fMe[3], Float:fThem[3];
	pev(plr, pev_origin, fMe);
	for( new h = 1; h <= g_MaxPlayers; h++ )
	{
		if( !g_bConnected[h] || !g_bAlive[h] || cs_get_user_team(h) != HNS_TEAM_HIDER || (pev(h, pev_flags) & FL_NOTARGET) )
		{
			continue;
		}
		pev(h, pev_origin, fThem);
		if( get_distance_f(fMe, fThem) < 780.0 )
		{
			fThem[2] += 17.0;
			if( hnsbot_seeker_sees(plr, fThem) )
			{
				return true;
			}
		}
	}
	return false;
}

// A living hider within 300 units: the bot is busy with it, not stuck
bool:hnsseek_busy(plr)
{
	new Float:fMe[3], Float:fThem[3];
	pev(plr, pev_origin, fMe);

	for( new h = 1; h <= g_MaxPlayers; h++ )
	{
		if( g_bConnected[h] && g_bAlive[h] && cs_get_user_team(h) == HNS_TEAM_HIDER )
		{
			pev(h, pev_origin, fThem);

			if( get_distance_f(fMe, fThem) < 300.0 )
			{
				return true;
			}
		}
	}

	return false;
}

// Bot seekers. Returns true when plr was a seeker (handled here), false to let the hider code look
bool:hnsseek_think(plr, Float:fNow, bool:bSeek)
{
	if( !g_bConnected[plr] || !is_user_bot(plr) || cs_get_user_team(plr) != HNS_TEAM_SEEKER )
	{
		hnsseek_release(plr);
		return false;
	}

	if( !bSeek || !g_bAlive[plr] || g_HideTimer >= 0 )
	{
		hnsseek_release(plr);
		return true;
	}

	if( !g_bHsOn[plr] )
	{
		g_bHsOn[plr] = true;
		g_HsTries[plr] = 0;
		if( g_fPlOutAt < g_fHbSpawnTime[plr] )
		{
			g_fPlOutAt = fNow;
		}
		botnav_set_fight(plr, (hnschase_level() >= 0) ? (g_bChase ? g_fHcFightAt[hnschase_level()] : g_fHkFightAt[hnschase_level()]) : get_pcvar_float(hns_bot_seek_fight));
		botnav_set_speed(plr, 0.0);
		if( !hnsplan_seek(plr, fNow, BN_IDLE) )
		{
			hnsseek_next(plr);
		}
		return true;
	}

	// a hider in its sight close enough to fight: gm_botnav has handed it to its brain, which runs him
	// down - a new route now would take it back off him (that was every hider seen running: each
	// re-route cancelled the fight, and it ran to where he'd been)
	if( hnsseek_fighting(plr) )
	{
		g_fHbMovedAt[plr] = fNow;
		return true;
	}

	// footsteps nearby, or a hider seen: go and look there first (again when it's moved on)
	if( g_fHsClueAt[plr] > 0.0 && fNow - g_fHsClueAt[plr] < 3.0 && (g_HsTarget[plr] != -2 || get_distance_f(g_fHsClue[plr], g_fHsGoing[plr]) > 200.0) )
	{
		// (already climbing after one with its brain: on after the new clue the same way)
		new Float:fMe[3];
		pev(plr, pev_origin, fMe);
		if( g_bPlBrain[plr] && g_HsTarget[plr] == -2 && g_fHsClue[plr][2] - fMe[2] > 100.0
			&& ls_brain_now("ls_bot %d goto %.0f %.0f %.0f", plr, g_fHsClue[plr][0], g_fHsClue[plr][1], g_fHsClue[plr][2] + 36.0) )
		{
			g_fHsGoing[plr] = g_fHsClue[plr];
			return true;
		}
		hnsplan_unbrain(plr);
		g_HsTarget[plr] = -2;
		g_fHsGoing[plr] = g_fHsClue[plr];
		botnav_set_speed(plr, (hnschase_level() >= 0) ? (g_bChase ? g_fHcPursueAt[hnschase_level()] : g_fHkPursueAt[hnschase_level()]) : 0.0);
		// (a hider it sees itself it goes after up the ladders too, climber this round or not - only the draw's climbers did,
		// and Classic's hiders crouched on the platforms over the seekers' heads won the round in plain sight)
		// (Chase: only at the strongest three learned levels - every seeker up every ladder after every T it saw ran 9 in
		// 10 down on hns_floppytown at the weakest level; Chase's climbing is its own lever)
		new bool:bUp = (fNow - g_fHsClueAt[plr] < 1.0) && (!g_bChase || (hnschase_level() >= 0 && hnschase_level() <= 2));
		// (two at most up after the same one - the rest keep to their own level and cut him off below)
		if( bUp )
		{
			new climbing;
			for( new s = 1; s <= g_MaxPlayers; s++ )
			{
				if( s != plr && g_bAlive[s] && fNow - g_fHsClueUpAt[s] < 5.0 && get_distance_f(g_fHsGoing[s], g_fHsClue[plr]) < 400.0 )
				{
					climbing++;
				}
			}
			bUp = climbing < 2;
		}
		if( bUp )
		{
			g_fHsClueUpAt[plr] = fNow;
			// (and, having gone up, its routes take ladders down for the rest of the round)
			g_iHsUpRound[plr] = g_PlRoundNo;
		}
		// (Chase's strongest two: after a hider the way a good player runs one down - bunny-hopping the straight stretches
		// (gm_botnav's run, BN_HURRY): hns_snowtown's Ts beat its seekers at level 0 6 rounds in 10)
		new lvlB = g_bChase ? hnschase_level() : -1;
		new bool:bHop = lvlB >= 0 && lvlB <= 1;
		botnav_set_bhop(plr, bHop ? (lvlB == 0 ? 290.0 : 270.0) : 0.0);
		botnav_path_to(plr, g_fHsClue[plr], (bUp ? (hnsseek_route(plr, true) & 32) | HS_ROUTE : hnsseek_route(plr, true)) | (bHop ? 4 : 0));
		hnsbot_moving(plr);
		return true;
	}

	// (what it sees as it goes: the hiding spots in front of it and in sight are looked at; the nearest
	// one not yet looked at that it could see from here gets a glance)
	if( fNow >= g_fHsScanAt[plr] )
	{
		g_fHsScanAt[plr] = fNow + 0.4;
		hnsseek_scan(plr);
	}

	// (the last few steps to a hiding spot it's checking: a walk, so nobody there hears it coming)
	if( g_HsTarget[plr] >= 0 )
	{
		new Float:fMe[3], Float:fSpot[3], area, bool:bSpots;
		hnsbot_candidate_count(bSpots);
		pev(plr, pev_origin, fMe);
		hnsbot_candidate(g_HsTarget[plr], bSpots, fSpot, area);
		// (Chase: nobody creeps - the Ts are on the move, not crouched in a corner)
		new lvl = hnschase_level();
		if( g_bChase )
		{
			botnav_set_speed(plr, (lvl >= 0) ? g_fHcSearchAt[lvl] : 0.0);
		}
		else
		{
			botnav_set_speed(plr, (get_distance_f(fMe, fSpot) < ((lvl >= 0) ? g_fHkWalkNear[lvl] : 250.0)) ? HB_WALK : ((lvl >= 0) ? g_fHkSearchAt[lvl] : 0.0));
		}
		// (and eyes on it: anyone crouched there is seen, not walked past)
		if( get_distance_f(fMe, fSpot) < 500.0 )
		{
			fSpot[2] += 20.0;
			botnav_look(plr, fSpot, 0.5);
		}
	}

	if( hnsseek_busy(plr) )
	{
		g_fHbMovedAt[plr] = fNow;
	}

	new status = botnav_status(plr);

	// (a clue up off this floor - a roof, a ledge - that gm_botnav's route doesn't get to: the seeker stood
	// under it for good. Once that route fails or stalls, its brain climbs the ladders after it - not at
	// once: straight up every time, seekers won 65% on hns_floppytown, above the 30-50% aimed for)
	if( g_HsTarget[plr] == -2 && !g_bPlBrain[plr] && !g_bHsNoClimb[plr] && (status == BN_FAILED || status == BN_ARRIVED || hnsbot_stuck(plr, fNow)) )
	{
		new Float:fMe[3];
		pev(plr, pev_origin, fMe);
		if( g_fHsGoing[plr][2] - fMe[2] > 100.0 && get_distance_f(fMe, g_fHsGoing[plr]) > 150.0 && ls_brain_now("ls_bot %d goto %.0f %.0f %.0f", plr, g_fHsGoing[plr][0], g_fHsGoing[plr][1], g_fHsGoing[plr][2] + 36.0) )
		{
			botnav_stop(plr);
			g_bPlBrain[plr] = true;
			g_fPlBrainAt[plr] = fNow;
			return true;
		}
	}
	// (a chase up a ladder its brain walks: till it's there, or 20 s)
	if( g_HsTarget[plr] == -2 && g_bPlBrain[plr] )
	{
		new Float:fMe[3];
		pev(plr, pev_origin, fMe);
		if( get_distance_f(fMe, g_fHsGoing[plr]) > 150.0 && fNow - g_fPlBrainAt[plr] < 20.0 )
		{
			return true;
		}
		hnsplan_unbrain(plr);
		status = BN_IDLE;
	}
	// (back from a chase: it looks round where it lost him first - the spots there count as unlooked-at
	// again - then on with the plan where it left off)
	if( g_HsTarget[plr] == -2 && (status == BN_ARRIVED || status == BN_FAILED || status == BN_IDLE) )
	{
		g_fHsLost[plr] = g_fHsClue[plr];
		g_fHsLostAt[plr] = fNow;
		hnsseek_unlook(g_fHsLost[plr], 600.0);
		g_fHsClueAt[plr] = 0.0;
		g_HsTarget[plr] = -1;
		g_fPlHere[plr] = 0.0;
	}
	if( g_fHsLostAt[plr] > 0.0 && fNow - g_fHsLostAt[plr] < 15.0 )
	{
		if( g_HsTarget[plr] >= 0 && !(status == BN_ARRIVED || status == BN_FAILED || status == BN_IDLE || hnsbot_stuck(plr, fNow)) )
		{
			return true;
		}
		if( g_HsTarget[plr] >= 0 )
		{
			g_bHsChecked[g_HsTarget[plr]] = true;
		}
		if( hnsseek_near(plr, g_fHsLost[plr], 600.0) )
		{
			return true;
		}
		g_fHsLostAt[plr] = 0.0;
		g_HsTarget[plr] = -1;
	}
	if( g_HsTarget[plr] != -2 && hnsplan_seek(plr, fNow, status) )
	{
		return true;
	}

	// (routes failing one after another from where it stands: a pause before the next, not a new goal every think - the
	// stuck seekers on hns_nova's east ledge were sent 25-35 goals in 10 s, each route failing at once)
	if( status == BN_FAILED )
	{
		// (down in a pocket with no way out for anyone - gone in after a hider: no route out to try four times a second.
		// It stands and watches the way in, and tries again every 5 s in case a way opens up)
		new Float:fMeP[3];
		pev(plr, pev_origin, fMeP);
		if( botnav_pocket(fMeP) )
		{
			g_fHsFailAt[plr] = fNow;
			botnav_hold(plr, 0);
			return true;
		}
		if( fNow - g_fHsFailAt[plr] < 5.0 )
		{
			if( ++g_HsFailN[plr] >= 3 && fNow - g_fHsFailAt[plr] < 2.0 )
			{
				return true;
			}
		}
		else
		{
			g_HsFailN[plr] = 1;
		}
		g_fHsFailAt[plr] = fNow;
	}
	if( status == BN_ARRIVED || status == BN_FAILED || status == BN_IDLE || hnsbot_stuck(plr, fNow) )
	{
		if( g_HsTarget[plr] >= 0 && hnsseek_spot_done(plr, g_HsTarget[plr], status == BN_ARRIVED, fNow) )
		{
			return true;
		}
		else if( g_HsTarget[plr] == -2 )
		{
			g_fHsClueAt[plr] = 0.0;
		}

		hnsseek_next(plr);
	}

	return true;
}

// Off to the nearest hiding spot nobody has checked or is checking
hnsseek_next(plr)
{
	new bool:bSpots;
	new count = min(hnsbot_candidate_count(bSpots), HS_MAX_CAND);

	g_HsTarget[plr] = -1;

	if( !count )
	{
		botnav_stop(plr);
		return;
	}

	new Float:fMe[3], Float:fPos[3], area;
	pev(plr, pev_origin, fMe);

	// where the other seekers are headed
	new Float:fTheirs[32][3], n;

	for( new i = 1; i <= g_MaxPlayers && n < 32; i++ )
	{
		if( i != plr && g_bHsOn[i] && g_HsTarget[i] >= 0 )
		{
			hnsbot_candidate(g_HsTarget[i], bSpots, fTheirs[n], area);
			n++;
		}
	}

	new best = -1, Float:fBest = 999999.0, Float:fTo[3];

	// (sent up only for the ladder-only spots: none left unchecked, back to its own level's routes)
	if( g_bHsForcedUp[plr] && !hnsseek_ladder_spots_left() )
	{
		g_bHsForcedUp[plr] = false;
		g_bHsNoClimb[plr] = true;
	}

	// (Chase below level 0: one seeker a floor step keeps going to look where no seeker is - the place farthest by walk
	// from every seeker, where runners go to be: they pick their places by that walk too. hns_snowtown's survivors were
	// 70-150 s from any seeker when the round ran out, in its low south-west, which its hiding spots don't cover)
	new fl5 = g_bChase ? hnschase_floor() : 0;
	if( fl5 > 0 && g_bHcFlood )
	{
		new far = 0;
		for( new s5 = 1; s5 <= g_MaxPlayers; s5++ )
		{
			if( s5 != plr && g_bAlive[s5] && g_bHsOn[s5] && g_HsTarget[s5] == -3 )
			{
				far++;
			}
		}
		if( far < min(fl5, 4) )
		{
			// (where the team looked longest ago - the memory every seeker shares, as players call "nobody's checked south-west";
			// the farthest walk alone kept picking the same far roofs, and hns_snowtown's low south-west went unvisited 70-150 s)
			new cnt5 = min(botnav_area_count(), HC_AREAS), step5 = cnt5 / 600 + 1, best5 = -1, Float:dBest5 = 15.0, Float:fP5[3];
			for( new a5 = random(step5); a5 < cnt5; a5 += step5 )
			{
				new Float:d5 = hnschase_seek_dist(a5);
				if( d5 < 0.0 )
				{
					continue;
				}
				// (how long unlooked-at, a little for the walk: the far side of a quiet map first)
				new Float:sc5 = (get_gametime() - g_fHsVisit[a5]) + d5 / 400.0;
				if( sc5 > dBest5 )
				{
					botnav_area(a5, fP5);
					if( !botnav_pocket(fP5) )
					{
						dBest5 = sc5;
						best5 = a5;
					}
				}
			}
			if( best5 >= 0 )
			{
				botnav_area(best5, fP5);
				g_HsTarget[plr] = -3;
				botnav_path_to(plr, fP5, hnsseek_route(plr));
				hnsbot_moving(plr);
				return;
			}
		}
	}

	// (the strongest three: someone heads straight for each spot hiders have won from here before, whatever the distance -
	// remembered spots only scored better, and hns_snowtown's, 5000-5500 units up the ladders, were still being walked to
	// when the round ran out, claimed every time and reached never)
	new lvlM = g_bChase ? -1 : hnschase_level();
	if( lvlM >= 0 && lvlM <= 2 )
	{
		new bool:bSp, Float:fP2[3], ar2, pick = -1, favBest = 0, Float:dBest2 = 999999.0;
		new cnt2 = min(hnsbot_candidate_count(bSp), HS_MAX_CAND);
		for( new i = 0; i < cnt2; i++ )
		{
			if( g_bHsChecked[i] || g_HsFavor[i] < 1 || g_HsFavor[i] < favBest )
			{
				continue;
			}
			new cl2 = g_HsClaim[i];
			if( cl2 && cl2 != plr && g_bAlive[cl2] && g_bHsOn[cl2] && g_HsTarget[cl2] == i )
			{
				continue;
			}
			if( g_bHsNoClimb[plr] && g_iHsUpRound[plr] != g_PlRoundNo && g_bHsFlatDone && botnav_flood_dist(7, hnsbot_spot_area(i)) < 0.0 )
			{
				continue;
			}
			hnsbot_candidate(i, bSp, fP2, ar2);
			new Float:d2 = get_distance_f(fMe, fP2);
			if( g_HsFavor[i] > favBest || d2 < dBest2 )
			{
				favBest = g_HsFavor[i];
				dBest2 = d2;
				pick = i;
			}
		}
		if( pick >= 0 )
		{
			hnsbot_candidate(pick, bSp, fP2, ar2);
			g_HsTarget[plr] = pick;
			g_HsClaim[pick] = plr;
			// (at the strongest, down into a pit for a spot hiders have won from: looked at from its edge only, hns_snowtown's
			// pits under the ladders held half the round's survivors)
			// (one a round, as for a hider seen down in one: everyone else looks from the edge)
			botnav_path_to(plr, fP2, (hnsseek_route(plr) & ~32) | hnsseek_pocket_flags(plr, fP2, false));
			hnsbot_moving(plr);
			return;
		}
	}

	// (its own part of the map first, while there's anything left in it)
	new split = hnsseek_split();
	hnsseek_regions();
	new mine = g_HsRegions ? g_HsMyRegion[plr] : -1, mineLeft;
	if( mine >= 0 )
	{
		for( new i = 0; i < count; i++ )
		{
			if( !g_bHsChecked[i] && g_HsRegion[i] == mine )
			{
				mineLeft++;
			}
		}
	}

	for( new pass = 0; pass < 2 && best == -1; pass++ )
	{
		if( pass == 1 )
		{
			// everything's been looked at: start the sweep again
			for( new i = 0; i < count; i++ )
			{
				g_bHsChecked[i] = false;
				g_fHsMiss[i] = 1.0;
				g_fHsCheckedAt[i] = 0.0;
			}
		}

		new lvlR = g_bChase ? -1 : hnschase_level();
		new Float:fRecheck = (lvlR >= 0) ? g_fHkRecheckAt[lvlR] : 0.0;
		new Float:fNowR = get_gametime();
		for( new i = 0; i < count; i++ )
		{
			if( g_bHsChecked[i] )
			{
				if( g_fHsCheckedAt[i] <= 0.0 )
				{
					g_fHsCheckedAt[i] = fNowR;
				}
				if( fRecheck <= 0.0 || fNowR - g_fHsCheckedAt[i] < fRecheck )
				{
					continue;
				}
				g_bHsChecked[i] = false;
				g_fHsCheckedAt[i] = 0.0;
				g_fHsMiss[i] = 1.0;
			}
			// (a spot only ladders reach, for a seeker that doesn't climb this round: the climbers' - not one to fail at
			// and count as looked at)
			if( !g_bChase && g_bHsNoClimb[plr] && g_iHsUpRound[plr] != g_PlRoundNo && g_bHsFlatDone && botnav_flood_dist(7, hnsbot_spot_area(i)) < 0.0 )
			{
				continue;
			}
			// (another seeker's claim, while it's still headed there)
			new cl = g_HsClaim[i];
			if( split >= 2 && cl && cl != plr && g_bAlive[cl] && g_bHsOn[cl] && g_HsTarget[cl] == i )
			{
				continue;
			}

			new Float:fBonus = hnsbot_candidate(i, bSpots, fPos, area);
			new Float:fDist = get_distance_f(fMe, fPos);

			// right here: as good as looked at
			if( hnsseek_looked(plr, i, fPos, fDist) )
			{
				g_bHsChecked[i] = true;
				continue;
			}

			new Float:fScore = fDist - fBonus * 0.5 + random_float(0.0, 150.0);
			// (the spots hiders have won from here before, first)
			if( !g_bChase && g_HsFavor[i] )
			{
				new lvl2 = hnschase_level();
				fScore -= float(min(g_HsFavor[i], 3)) * ((lvl2 >= 0) ? g_fHkMemoryAt[lvl2] : 400.0);
			}

			// (where hiders go: far from where the seekers start, and somewhere they could walk to in the hide
			// time - what anyone who's played it knows; nothing about who's where)
			new Float:fFromSeekers = botnav_flood_dist(0, area);
			new Float:fFromHiders = botnav_flood_dist(1, area);
			if( fFromSeekers >= 0.0 )
			{
				fScore -= floatmin(fFromSeekers, 3000.0) * 0.3;
			}
			if( fFromHiders >= 0.0 && fFromHiders > 250.0 * float(get_pcvar_num(hns_hidetime)) + 400.0 )
			{
				fScore += 1500.0;
			}

			for( new o = 0; o < n; o++ )
			{
				if( get_distance_f(fPos, fTheirs[o]) < 500.0 )
				{
					fScore += 1000.0;
				}
			}
			if( mineLeft > 0 && g_HsRegion[i] != mine )
			{
				fScore += 2500.0;
			}

			if( fScore < fBest )
			{
				fBest = fScore;
				best = i;
				fTo[0] = fPos[0];
				fTo[1] = fPos[1];
				fTo[2] = fPos[2];
			}
		}
	}

	if( best == -1 )
	{
		botnav_stop(plr);
		return;
	}

	g_HsTarget[plr] = best;
	g_HsClaim[best] = plr;
	botnav_path_to(plr, fTo, (hnsseek_route(plr) & ~32) | hnsseek_pocket_flags(plr, fTo, false));
	hnsbot_moving(plr);
}

// How a seeker's routes go: up and down ladders if it's one that climbs this round (hns_bot_climb_chase, drawn once a
// round) or its side's plan has it on a part (a book's stops on roofs send it up there); else on its own level. With
// every seeker climbing - and climbing well, gm_botnav's ladders - seekers won 90% on hns_floppytown (with the brain's
// own fumbling climb after 35% of the clues, 51%; never climbing, 27%): people don't all go up after everyone either
// A seeker's route flags, and gm_botnav BN_NOPOCKET (32): a spot down in a pocket with no way back out is looked at
// from its edge. One seeker a round may go in after a hider it sees there itself - a pocket nobody would ever follow
// anyone into is a place to win every round from; everyone dropping in after a spot stood there the rest of the round
// (hns_nova's east ledge, 128 under the ladders' top and nothing back up: 65 seeker-seconds a round)
hnsseek_route(plr, bool:bChase = false)
{
	new flags = hnsseek_route0(plr, bChase);
	// (after a hider: gm_botnav BN_CHASE, 64 - jump links that save less are worth it now)
	if( bChase && get_gametime() - g_fHsClueAt[plr] < 1.0 )
	{
		return flags | 64 | hnsseek_pocket_flags(plr, g_fHsClue[plr], true);
	}
	return flags | 32 | (bChase ? 64 : 0);
}

// 0 when this seeker may go down into the pocket at fTo (and is counted in), else 32 (BN_NOPOCKET: to its edge).
// Nobody goes down into a pit it can't leave just to look (g_HkPocketAt: none at any level - two a round at the strong
// levels left hns_nova's seekers in its east pit up to 65 s a round); one a round goes in after a hider it sees there
hnsseek_pocket_flags(plr, const Float:fGoal[3], bool:bSeen)
{
	new Float:fTo[3];
	fTo = fGoal;
	if( !botnav_pocket(fTo) )
	{
		return 32;
	}
	if( g_iHsPocketRound != g_PlRoundNo )
	{
		g_iHsPocketRound = g_PlRoundNo;
		g_HsPocketN = 0;
	}
	if( g_iHsPocketIn[plr] == g_PlRoundNo + 1 )
	{
		return 0;
	}
	new allow = 0;
	if( !g_bChase )
	{
		new lvl = hnschase_level();
		allow = (lvl < 0) ? 1 : g_HkPocketAt[lvl];
	}
	if( bSeen )
	{
		allow = max(allow, 1);
	}
	if( g_HsPocketN >= allow )
	{
		return 32;
	}
	g_HsPocketN++;
	g_iHsPocketIn[plr] = g_PlRoundNo + 1;
	return 0;
}

hnsseek_route0(plr, bool:bChase = false)
{
	if( g_iHsClimbRound[plr] != g_PlRoundNo )
	{
		g_iHsClimbRound[plr] = g_PlRoundNo;
		new chance = get_pcvar_num(hns_bot_climb_chase), planChance = get_pcvar_num(hns_bot_plan_climb_chase);
		if( chance < 0 )
		{
			chance = g_bChase ? hnschase_climb() : 25;
		}
		if( g_bChase && hnschase_level() >= 0 )
		{
			chance = g_HcClimbAt[hnschase_level()];
		}
		if( hnsplan_fetch(plr) > 0 )
		{
			// (hns_bot_plan_climb_chase -1: the plan's own climb= if it has one, else the draw everyone has)
			if( planChance < 0 )
			{
				planChance = hnsplan_book_climb();
			}
			if( planChance >= 0 )
			{
				chance = planChance;
			}
		}
		g_bHsNoClimb[plr] = random_num(1, 100) > chance;
		// (Classic: someone goes up every round - two when splitting well. The spots only ladders reach were left to the
		// round's climbers, and with one in four climbing some rounds had none: hns_nova's and hns_snowtown's hiders won
		// from spots 3000-5500 up the ladders that no seeker set out for)
		g_bHsForcedUp[plr] = false;
		if( !g_bChase && g_bHsNoClimb[plr] && hnsseek_ladder_spots_left() )
		{
			// (as many as the split calls for: two splitting well, one splitting once a round, none for a pub's overlap -
			// with one always sent, hns_tyo's seekers won 8 in 10 at the weakest level)
			new climbers, need = hnsseek_split();
			for( new s = 1; s <= g_MaxPlayers; s++ )
			{
				if( s != plr && g_bAlive[s] && g_bHsOn[s] && g_iHsClimbRound[s] == g_PlRoundNo && !g_bHsNoClimb[s] )
				{
					climbers++;
				}
			}
			if( climbers < need )
			{
				g_bHsNoClimb[plr] = false;
				g_bHsForcedUp[plr] = true;
			}
		}
	}
	// (a seeker on its side's plan draws the climb as any other: the plan says where to go, not that every seeker
	// goes up - with plan seekers always climbing to their stops, a seekers' plan won 73-74% against 34-48% without.
	// One that doesn't climb goes to its plan's stops down ladders only, never up (gm_botnav BN_LADDOWN, 8); a stop up
	// on a roof is given up "no way" by it. And having been on a plan, down ladders only for the rest of the round:
	// left up somewhere with no ladders in its routes, its only way down was the drop - 15 fell to their death in 34
	// rounds of a seekers' plan on hns_2k12. Seekers off a plan that don't climb keep to routes with no ladders: down
	// ladders for all of them took the hiders' plan's gain on floppytown away, 65% against 50%)
	if( !g_bHsNoClimb[plr] )
	{
		return HS_ROUTE;
	}
	if( !bChase && g_PlRound[plr] == g_PlRoundNo && g_PlAt[plr] < g_PlN[plr] )
	{
		g_iHsUpRound[plr] = g_PlRoundNo;
	}
	// (no ladders, but no drop that hurts badly either - gm_botnav BN_SAFE, 16: on its own level, a roof's edge down to the
	// street was a short cut, and since the route's keys drive the bot at full speed (not its brain's, which kept back
	// from edges) seekers walked off the roofs - 0.5 falls to death a round)
	return (g_iHsUpRound[plr] == g_PlRoundNo) ? (HS_ROUTE | 8) : 16;
}


// A seekers' plan's own climb chance: "plan seekers ... climb=40" in the Tactics file the brain plays here (the
// person's maps/<map>.lsp, else the app's mode book - ls_plans.inc), percent; -1 none. A map's book can say how many of
// its seekers go up ladders when the map needs it: hns_2k12's hiders hold on its upper floors and its lower floor, which
// only ladders reach (with the draw everyone has, 25, its seekers won 11-25%; floppytown's book keeps the draw). The
// brain doesn't read climb= (a plan's settings it doesn't know are kept and skipped). With more than one seekers' plan
// in the file, the first one's climb= counts. Read once a round
hnsplan_book_climb()
{
	if( g_iHsBookClimbRound == g_PlRoundNo )
	{
		return g_iHsBookClimb;
	}
	g_iHsBookClimbRound = g_PlRoundNo;
	g_iHsBookClimb = -1;
	new sPath[128];
	if( !ls_plans_file(sPath, charsmax(sPath)) )
	{
		return -1;
	}
	new f = fopen(sPath, "rt");
	if( !f )
	{
		return -1;
	}
	new sLine[512], sWord[64];
	while( !feof(f) )
	{
		fgets(f, sLine, charsmax(sLine));
		trim(sLine);
		// (the side as its own word or ct)
		new at = equal(sLine, "plan seekers ", 13) ? 13 : (equal(sLine, "plan ct ", 8) ? 8 : 0);
		if( !at )
		{
			continue;
		}
		// (its settings up to name=, which runs to the line's end)
		while( (at = argparse(sLine, at, sWord, charsmax(sWord))) >= 0 )
		{
			if( equal(sWord, "name=", 5) )
			{
				break;
			}
			if( equal(sWord, "climb=", 6) && isdigit(sWord[6]) )
			{
				g_iHsBookClimb = clamp(str_to_num(sWord[6]), 0, 100);
				break;
			}
		}
		if( g_iHsBookClimb >= 0 )
		{
			break;
		}
	}
	fclose(f);
	if( get_pcvar_num(hns_bot_debug) && g_iHsBookClimb >= 0 )
	{
		log_message("HNS_PLAN climb=%d from %s", g_iHsBookClimb, sPath);
	}
	return g_iHsBookClimb;
}

// The part of the side's plan this bot has (asked once a round; none: g_PlN 0)
hnsplan_fetch(plr)
{
	// (Chase: no Tactics plans - they're Classic's hiding and sweeping)
	if( g_bChase )
	{
		return 0;
	}
	if( g_PlRound[plr] == g_PlRoundNo )
	{
		return g_PlN[plr];
	}
	g_PlRound[plr] = g_PlRoundNo;
	hnsplan_unbrain(plr);
	g_PlN[plr] = 0;
	g_PlAt[plr] = 0;
	g_fPlHere[plr] = 0.0;
	new p = get_cvar_pointer("ls_plan_route");
	if( !p )
	{
		return 0;
	}
	// (asked now through the brain's ls_cmd channel, never server_exec: the map change crash)
	if( !ls_brain_now("ls_plan route %d", plr) )
	{
		return 0;
	}
	new sRoute[1024], sWord[16];
	get_pcvar_string(p, sRoute, charsmax(sRoute));
	// "<serial> <group> <in it> <slot> x y z do secs ..."
	new at = argparse(sRoute, 0, sWord, charsmax(sWord));
	at = (at >= 0) ? argparse(sRoute, at, sWord, charsmax(sWord)) : -1;
	if( at < 0 || equal(sWord, "none") )
	{
		return 0;
	}
	g_PlGroup[plr] = str_to_num(sWord);
	at = argparse(sRoute, at, sWord, charsmax(sWord));
	at = (at >= 0) ? argparse(sRoute, at, sWord, charsmax(sWord)) : -1;
	new n;
	while( at >= 0 && n < PL_STOPS )
	{
		new Float:v[3], bool:ok = true;
		for( new k = 0; k < 3 && ok; k++ )
		{
			at = argparse(sRoute, at, sWord, charsmax(sWord));
			ok = at >= 0;
			v[k] = str_to_float(sWord);
		}
		if( !ok )
		{
			break;
		}
		at = argparse(sRoute, at, sWord, charsmax(sWord));
		if( at < 0 )
		{
			break;
		}
		g_PlDo[plr][n] = sWord[0];
		at = argparse(sRoute, at, sWord, charsmax(sWord));
		g_fPlSecs[plr][n] = str_to_float(sWord);
		g_fPl[plr][n] = v;
		n++;
		if( at < 0 )
		{
			break;
		}
	}
	// (the first stop is where the group sets off from: not one to sweep)
	g_PlN[plr] = n;
	g_PlAt[plr] = (n > 1) ? 1 : 0;
	log_message("HNS_PLAN part bot=%d group=%d stops=%d", plr, g_PlGroup[plr], n);
	return n;
}

// Its group's others still on the way to this stop (or behind it)
bool:hnsplan_others_coming(plr)
{
	new Float:fThem[3];
	for( new i = 1; i <= g_MaxPlayers; i++ )
	{
		if( i == plr || !g_bConnected[i] || !g_bAlive[i] || !is_user_bot(i) || cs_get_user_team(i) != cs_get_user_team(plr)
			|| g_PlRound[i] != g_PlRoundNo || !g_PlN[i] || g_PlGroup[i] != g_PlGroup[plr] )
		{
			continue;
		}
		pev(i, pev_origin, fThem);
		if( g_PlAt[i] < g_PlAt[plr] || (g_PlAt[i] == g_PlAt[plr] && get_distance_f(fThem, g_fPl[plr][g_PlAt[plr]]) > 350.0) )
		{
			return true;
		}
	}
	return false;
}

// Its brain's walk to a plan stop over (reached, given up, a chase, a new round)
hnsplan_unbrain(plr)
{
	if( g_bPlBrain[plr] )
	{
		g_bPlBrain[plr] = false;
		ls_brain_now("ls_bot %d release", plr);
	}
}

// A seeker on its plan: true while the plan has it doing something (the clue chase still comes first)
bool:hnsplan_seek(plr, Float:fNow, status)
{
	if( !hnsplan_fetch(plr) || g_PlAt[plr] >= g_PlN[plr] )
	{
		return false;
	}
	new at = g_PlAt[plr];
	new Float:fMe[3];
	pev(plr, pev_origin, fMe);
	new Float:fTo[3];
	fTo = g_fPl[plr][at];
	new Float:fDist = get_distance_f(fMe, fTo);
	// on the way to the stop
	if( g_fPlHere[plr] <= 0.0 )
	{
		if( g_bPlBrain[plr] && fDist >= 140.0 )
		{
			// (the brain walks it there; 30 s and not there: the next one)
			if( fNow - g_fPlBrainAt[plr] < 30.0 )
			{
				return true;
			}
			log_message("HNS_PLAN skip bot=%d stop=%d why=brain off=%.0f dz=%.0f", plr, at, fDist, fTo[2] - fMe[2]);
			hnsplan_unbrain(plr);
			g_PlAt[plr]++;
			g_HsTarget[plr] = -1;
			return g_PlAt[plr] < g_PlN[plr];
		}
		if( fDist < 140.0 )
		{
			hnsplan_unbrain(plr);
			log_message("HNS_PLAN at bot=%d stop=%d", plr, at);
			g_fPlHere[plr] = fNow;
			if( g_PlDo[plr][at] != 'g' )
			{
				botnav_hold(plr, 0);
			}
			return true;
		}
		if( g_HsTarget[plr] != -3 || status == BN_ARRIVED || status == BN_FAILED || status == BN_IDLE || hnsbot_stuck(plr, fNow) )
		{
			// (a stop up off this floor that gm_botnav's route doesn't get to: the brain climbs to it)
			if( g_HsTarget[plr] == -3 && (status == BN_FAILED || hnsbot_stuck(plr, fNow)) && fTo[2] - fMe[2] > 100.0 && !g_bPlBrain[plr]
				&& get_pcvar_num(hns_bot_plan_climb) && ls_brain_now("ls_bot %d goto %.0f %.0f %.0f", plr, fTo[0], fTo[1], fTo[2] + 36.0) )
			{
				botnav_stop(plr);
				botnav_set_speed(plr, 0.0);
				g_bPlBrain[plr] = true;
				g_fPlBrainAt[plr] = fNow;
				g_HsTries[plr] = 0;
				log_message("HNS_PLAN brain bot=%d stop=%d off=%.0f dz=%.0f", plr, at, fDist, fTo[2] - fMe[2]);
				return true;
			}
			if( g_HsTarget[plr] == -3 && (status == BN_FAILED || hnsbot_stuck(plr, fNow)) && ++g_HsTries[plr] > 3 )
			{
				// (no way there: the next one)
				log_message("HNS_PLAN skip bot=%d stop=%d why=%s off=%.0f dz=%.0f", plr, at, status == BN_FAILED ? "no way" : "stuck", fDist, fTo[2] - fMe[2]);
				g_HsTries[plr] = 0;
				g_PlAt[plr]++;
				return g_PlAt[plr] < g_PlN[plr];
			}
			// (a stop up off its level that it can't walk to, and it isn't one that climbs this round: the next one at
			// once, not three tries standing under it)
			new flags = hnsseek_route(plr) & ~32;
			if( !(flags == HS_ROUTE) && fTo[2] - fMe[2] > 100.0 && !botnav_route(fMe, fTo, g_fHbRoute, 1) )
			{
				log_message("HNS_PLAN skip bot=%d stop=%d why=noclimb off=%.0f dz=%.0f", plr, at, fDist, fTo[2] - fMe[2]);
				g_HsTries[plr] = 0;
				g_PlAt[plr]++;
				return g_PlAt[plr] < g_PlN[plr];
			}
			// (a plan leg is a run: the walk for a hiding spot's last steps stays at that spot)
			g_HsTarget[plr] = -3;
			botnav_set_speed(plr, 0.0);
			botnav_path_to(plr, fTo, flags);
			hnsbot_moving(plr);
		}
		return true;
	}
	new Float:fSecs = g_fPlSecs[plr][at];
	new bool:bDone;
	switch( g_PlDo[plr][at] )
	{
		// hold: an exit to block, that long (until= is seconds since the seekers came out), else the round
		case 'h': bDone = (fSecs > 0.0 && fNow - g_fPlHere[plr] > fSecs) || (fSecs < 0.0 && hnsplan_round_secs() > -fSecs);
		// wait: for the group, or that long, 20 s at most
		case 'w': bDone = (fSecs > 0.0) ? (fNow - g_fPlHere[plr] > fSecs) : (!hnsplan_others_coming(plr) || fNow - g_fPlHere[plr] > 20.0);
		// go: the hiding spots round it, nearest first
		default:
		{
			if( g_HsTarget[plr] == -3 || status == BN_ARRIVED || status == BN_FAILED || status == BN_IDLE || hnsbot_stuck(plr, fNow) )
			{
				if( g_HsTarget[plr] >= 0 )
				{
					g_bHsChecked[g_HsTarget[plr]] = true;
				}
				bDone = !hnsseek_near(plr, fTo, 700.0);
			}
		}
	}
	if( bDone )
	{
		log_message("HNS_PLAN stop bot=%d stop=%d do=%c after=%.0f", plr, at, g_PlDo[plr][at], fNow - g_fPlHere[plr]);
		g_PlAt[plr]++;
		g_fPlHere[plr] = 0.0;
		g_HsTarget[plr] = -1;
		return g_PlAt[plr] < g_PlN[plr];
	}
	if( g_PlDo[plr][at] != 'g' )
	{
		// holding: still, watching the way in
		botnav_hold(plr, 0);
	}
	return true;
}

// seconds since the seekers were let out
Float:hnsplan_round_secs()
{
	return get_gametime() - g_fPlOutAt;
}

// Off to the nearest unchecked hiding spot within range of a place (false: none left there)
bool:hnsseek_near(plr, const Float:fAround[3], Float:fRange)
{
	new bool:bSpots;
	new count = min(hnsbot_candidate_count(bSpots), HS_MAX_CAND);
	new Float:fMe[3], Float:fPos[3], area, best = -1, Float:fBest = 999999.0, Float:fTo[3];
	pev(plr, pev_origin, fMe);
	for( new i = 0; i < count; i++ )
	{
		if( g_bHsChecked[i] )
		{
			continue;
		}
		hnsbot_candidate(i, bSpots, fPos, area);
		if( get_distance_f(fPos, fAround) > fRange )
		{
			continue;
		}
		new Float:fDist = get_distance_f(fMe, fPos);
		if( hnsseek_looked(plr, i, fPos, fDist) )
		{
			g_bHsChecked[i] = true;
			continue;
		}
		// (not one another seeker's headed for)
		new bool:bTaken;
		for( new o = 1; o <= g_MaxPlayers && !bTaken; o++ )
		{
			bTaken = o != plr && g_bHsOn[o] && g_HsTarget[o] == i;
		}
		if( !bTaken && fDist < fBest )
		{
			fBest = fDist;
			best = i;
			fTo = fPos;
		}
	}
	if( best < 0 )
	{
		return false;
	}
	g_HsTarget[plr] = best;
	botnav_path_to(plr, fTo, (hnsseek_route(plr) & ~32) | hnsseek_pocket_flags(plr, fTo, false));
	hnsbot_moving(plr);
	return true;
}

// A hider's plan: how near a place is to its part's hiding place (its last stop); 0 no plan
Float:hnsplan_hide_bonus(plr, const Float:fPos[3])
{
	if( !hnsplan_fetch(plr) )
	{
		return 0.0;
	}
	new Float:fDist = get_distance_f(fPos, g_fPl[plr][g_PlN[plr] - 1]);
	return (fDist < 700.0) ? 2500.0 - fDist : 0.0;
}

// ...and its way out when found: near any of its part's stops
Float:hnsplan_flee_bonus(plr, const Float:fPos[3])
{
	if( !hnsplan_fetch(plr) )
	{
		return 0.0;
	}
	new Float:fBest = 0.0;
	for( new k = 0; k < g_PlN[plr]; k++ )
	{
		new Float:fDist = get_distance_f(fPos, g_fPl[plr][k]);
		if( fDist < 500.0 )
		{
			fBest = floatmax(fBest, 500.0 - fDist);
		}
	}
	return fBest;
}

/* AMXX-Studio Notes - DO NOT MODIFY BELOW HERE
*{\\ rtf1\\ ansi\\ deff0{\\ fonttbl{\\ f0\\ fnil Tahoma;}}\n\\ viewkind4\\ uc1\\ pard\\ lang1033\\ f0\\ fs16 \n\\ par }
*/


// ===========================================================================
// Hide and Seek: Chase - bot Ts
// ===========================================================================

// The walk from the nearest seeker to every area of the mesh (slot 2), twice a second once the seekers are out
hnschase_seeker_flood(Float:fNow)
{
	if( g_HideTimer >= 0 )
	{
		g_bHcFlood = false;
		return;
	}
	if( fNow - g_fHcFloodAt < 0.5 )
	{
		return;
	}
	g_fHcFloodAt = fNow;
	new Float:fPts[96], n, Float:fO[3];
	for( new i = 1; i <= g_MaxPlayers && n < 32; i++ )
	{
		if( g_bConnected[i] && g_bAlive[i] && cs_get_user_team(i) == HNS_TEAM_SEEKER )
		{
			pev(i, pev_origin, fO);
			fPts[n * 3] = fO[0];
			fPts[n * 3 + 1] = fO[1];
			fPts[n * 3 + 2] = fO[2];
			n++;
		}
	}
	// (the seekers' reach takes the jump links seekers have seen a hider take)
	botnav_flood_jumps((hnschase_level() >= 0 && hnschase_level() <= 2) ? 1 : 2, 2);
	g_bHcFlood = n > 0 && botnav_flood_multi(2, fPts, n, 1) > 0;
	botnav_flood_jumps(0);
}

// A few more areas' openness (see g_HcOpen), 60 a quarter second
hnschase_openness()
{
	new count = min(botnav_area_count(), HC_AREAS);
	if( g_HcOpenOf != count )
	{
		g_HcOpenOf = count;
		g_HcOpenDone = 0;
	}
	new Float:fPos[3];
	if( g_HcOpenDone == 0 )
	{
		g_HcEscapeDone = 0;
	}
	for( new k = 0; k < 60 && g_HcOpenDone < count; k++, g_HcOpenDone++ )
	{
		botnav_area(g_HcOpenDone, fPos);
		fPos[2] += 20.0;
		g_HcOpen[g_HcOpenDone] = botnav_flood(4, fPos, 1, 500.0);
	}
	if( g_HcEscapeDone == 0 )
	{
		g_fHcIslands = -1.0;
	}
	for( new k = 0; k < 20 && g_HcOpenDone >= count && g_HcEscapeDone < count; k++, g_HcEscapeDone++ )
	{
		botnav_area(g_HcEscapeDone, fPos);
		fPos[2] += 20.0;
		g_HcEscape[g_HcEscapeDone] = botnav_flood(5, fPos, 0);
	}
	if( g_fHcIslands < 0.0 && count > 0 && g_HcEscapeDone >= count )
	{
		new isl;
		for( new a = 0; a < count; a++ )
		{
			if( g_HcEscape[a] < count / 8 )
			{
				isl++;
			}
		}
		g_fHcIslands = float(isl) / float(count);
		log_message("HNS_CHASE map: %d areas, %.0f%% on islands (ladder only), seekers climb %d%%", count, 100.0 * g_fHcIslands, hnschase_climb());
	}
}

// Chase, hns_bot_climb_chase -1: the share of seekers that go up ladders, by the map - all of them where the ground joins
// everything, fewer the more of it is roofs and ledges reached by ladder only (100 - 1.5 x the island share, 30 at least)
hnschase_climb()
{
	if( g_fHcIslands < 0.0 )
	{
		return 100;
	}
	return clamp(floatround(100.0 - 150.0 * g_fHcIslands), 30, 100);
}

// How far the nearest seeker has to walk to an area (-1: no seeker gets there). In hide time: from their spawn
Float:hnschase_seek_dist(area)
{
	if( g_bHcFlood )
	{
		return botnav_flood_dist(2, area);
	}
	return botnav_flood_dist(0, area);
}

// The seeker this T should run from now (0 none): one coming within 650 whatever it sees, one that sees it within
// 1400, or any seeker with a walk under 450 to where it stands
hnschase_threat(plr)
{
	new Float:fMe[3], Float:fThem[3], best, Float:fBest = 999999.0;
	pev(plr, pev_origin, fMe);
	// (by its skill: 650 by eye and 450 by walk at the least, 1100 and 900 at the best)
	new Float:fWarn = g_bChase ? 650.0 + 150.0 * float(g_HbSkill[plr]) : 650.0;
	new Float:fWarnWalk = g_bChase ? 450.0 + 150.0 * float(g_HbSkill[plr]) : 450.0;
	for( new i = 1; i <= g_MaxPlayers; i++ )
	{
		if( !g_bConnected[i] || !g_bAlive[i] || cs_get_user_team(i) != HNS_TEAM_SEEKER )
		{
			continue;
		}
		pev(i, pev_origin, fThem);
		new Float:d = get_distance_f(fMe, fThem);
		if( d >= fBest || d > 1400.0 )
		{
			continue;
		}
		if( d < fWarn || hnsbot_seeker_sees(i, fMe) )
		{
			fBest = d;
			best = i;
		}
	}
	if( !best && g_bHcFlood )
	{
		new area = botnav_area_at(fMe);
		new Float:fWalk = area >= 0 ? botnav_flood_dist(2, area) : -1.0;
		if( fWalk >= 0.0 && fWalk < fWarnWalk )
		{
			// (the nearest seeker by eye, for the flash and the hop)
			for( new i = 1; i <= g_MaxPlayers; i++ )
			{
				if( g_bConnected[i] && g_bAlive[i] && cs_get_user_team(i) == HNS_TEAM_SEEKER )
				{
					pev(i, pev_origin, fThem);
					new Float:d = get_distance_f(fMe, fThem);
					if( d < fBest )
					{
						fBest = d;
						best = i;
					}
				}
			}
		}
	}
	return best;
}

// Somewhere to be: bRun - away from a seeker coming for it now; else a place to wait and watch from
bool:hnschase_go(plr, Float:fNow, bool:bRun, seeker)
{
	new Float:fMe[3];
	pev(plr, pev_origin, fMe);
	// (its own walk to everywhere within reach, ladders too)
	botnav_flood_jumps(1);
	new reached = botnav_flood(3, fMe, 1, 2600.0);
	botnav_flood_jumps(0);
	if( reached <= 0 )
	{
		return false;
	}
	new count = botnav_area_count();
	new step = count / 700 + 1;
	// (other Ts and where they're headed: two in one place are one chase for the seekers)
	new Float:fOthers[32][3], others;
	for( new i = 1; i <= g_MaxPlayers && others < 32; i++ )
	{
		if( i == plr || !g_bConnected[i] || !g_bAlive[i] || cs_get_user_team(i) != HNS_TEAM_HIDER )
		{
			continue;
		}
		if( g_HbState[i] != HB_NONE )
		{
			fOthers[others] = g_fHbSpot[i];
		}
		else
		{
			pev(i, pev_origin, fOthers[others]);
		}
		others++;
	}
	// (anywhere it gets to before the seekers: the lead below says so. A cap to what it could walk in the hide time
	// kept hns_2k12's Ts in their spawn building - joined to the rest by ladders only - where they were caught in ~30 s)
	new fl = hnschase_floor();
	new Float:fReach = 2600.0 - 300.0 * float(fl);
	new Float:fPick[HB_FLEE_PICKS][3], Float:fPickScore[HB_FLEE_PICKS], picks;
	new Float:fPos[3];
	// (pass 3, nothing left that it gets to first: still a run, the farthest from the seekers it can - standing still
	// is the one thing that never works; with a run to where it stood taken away, cornered Ts on hns_floppytown and
	// hns_nova held still and were stabbed)
	// (islands left out first; only when that leaves nothing at all, with them - on a map of roofs joined by ladders,
	// hns_floppytown, nearly everywhere is one, and left out always its runners never moved)
	for( new isl = 0; isl < 2 && !picks; isl++ )
	for( new pass = 0; pass < (bRun ? 4 : 3) && !picks; pass++ )
	for( new a = random(step); a < count; a += step )
	{
		new Float:dMe = botnav_flood_dist(3, a);
		if( dMe < 0.0 || dMe > fReach )
		{
			continue;
		}
		new info = botnav_area(a, fPos);
		new links = info >> 8;
		if( botnav_ladder_near(fPos, 64.0) )
		{
			continue;
		}
		// (a pit with no way back out: not a place to run to while there's anywhere else - picked and then marked down,
		// hns_nova's east pit was still where its runners went; only the last pass, cornered)
		if( pass < 3 && botnav_pocket(fPos) )
		{
			continue;
		}
		// (nor an island - a roof or a ledge whose way off is a ladder: a score alone didn't keep them off it, a pass whose
		// every pick was an island chose one, and hns_nova's and hns_floppytown's runners stood on them till a seeker came
		// up; only the last pass, cornered)
		if( isl == 0 && g_bChase && a < HC_AREAS && a < g_HcEscapeDone && g_HcEscape[a] < count / 8 )
		{
			continue;
		}
		new Float:dSeek = hnschase_seek_dist(a);
		// (out of every seeker's reach - a roof only a jump gets to, a ledge dropped onto: not a place to be in Chase,
		// that's sitting out the round; hns_snowtown's and hns_etheral's Ts won that way)
		if( dSeek < 0.0 )
		{
			continue;
		}
		new Float:fLead = dSeek - dMe;
		if( pass == 0 && (dMe < (bRun ? 350.0 : 150.0) || fLead < (bRun ? 250.0 : 0.0)) )
		{
			continue;
		}
		// (and never a "run" to where it already stands: hns_floppytown's Ts in a corner of narrow strips were sent to the
		// area next to them four times a second, arrived at once, and stood there "moving" until a seeker came)
		if( pass == 1 && bRun && (fLead < 0.0 || dMe < 200.0) )
		{
			continue;
		}
		// (pass 2, cornered: anywhere it can still get to first or nearly - a dash past is better than waiting)
		if( pass == 2 && (dMe < 100.0 || fLead < -200.0) )
		{
			continue;
		}
		if( pass == 3 && dMe < 150.0 )
		{
			continue;
		}
		// (the first pick, in the hide time, is to get away from the seekers' side of the map: open ground counted for so
		// much more than the walk from the seekers that on hns_green_me - open, both spawns along one side - the Ts ran
		// to the middle, toward the seekers, and were caught a few seconds after release)
		new Float:fScore = floatmin(dSeek, bRun ? 1000.0 : 2000.0) + floatmin(fLead, 1500.0) * 0.5 - dMe * 0.1 + random_float(0.0, 200.0 + 300.0 * float(fl));
		// (open ground - ways round, places to break sight - over a far corner: a corner far from the seekers is where
		// they end up, and then there's no way out)
		if( a < HC_AREAS && a < g_HcOpenDone )
		{
			fScore += floatmin(float(g_HcOpen[a]), 60.0) * (bRun ? 25.0 : 10.0);
		}
		// (off islands: somewhere with the run of the map on foot)
		if( a < HC_AREAS && a < g_HcEscapeDone )
		{
			new esc = g_HcEscape[a];
			// (an island is a trap only as far as the seekers climb: with few that do - the weakest learned levels -
			// a roof up a ladder is the safest place there is; hns_green_me's Ts kept to the ground and lost 9 in 10)
			new lvl = hnschase_level();
			new Float:fClimb = float((lvl >= 0) ? g_HcClimbAt[lvl] : hnschase_climb()) / 100.0;
			// (Chase: never - a runner up a ladder is cornered when one comes up after it, and how much the seekers climb is
			// the level's, not the runner's to bet on: hns_nova's ledge over its east pit held a third of its runners caught)
			if( g_bChase )
			{
				fClimb = 1.0;
			}
			// (Chase: as bad as a pit - a roof whose one way off is the ladder a seeker comes up: hns_floppytown's runners
			// stood on one and were stabbed, a -900 outweighed by its open ground)
			fScore += (esc < count / 8) ? (g_bChase ? -3000.0 : (-900.0 * fClimb + 600.0 * (1.0 - fClimb))) : floatmin(float(esc), 300.0) * 3.0;
		}
		// (not straight back to where it ran to last: two spots and the seeker in between)
		if( get_distance_f(fPos, g_fHcLast[plr]) < 250.0 )
		{
			fScore -= 400.0;
		}
		// (a dead end is where a chase ends; a crossing has ways on)
		fScore += (links <= 1) ? -500.0 : ((links >= 3) ? 150.0 : 0.0);
		// (crouch-only: a third of the speed)
		if( info & 1 )
		{
			fScore -= 300.0;
		}
		new Float:fNear = 1500.0;
		for( new o = 0; o < others; o++ )
		{
			fNear = floatmin(fNear, get_distance_f(fPos, fOthers[o]));
		}
		if( fNear < 450.0 )
		{
			fScore -= (450.0 - fNear) * 1.5;
		}
		// (running: not back past the one after it - with him near, never: a T turning back and forth in a corridor
		// between two picks was caught in the middle)
		if( bRun && seeker )
		{
			new Float:fThem[3];
			pev(seeker, pev_origin, fThem);
			if( get_distance_f(fThem, fPos) < get_distance_f(fMe, fPos) )
			{
				if( pass < 2 && get_distance_f(fThem, fMe) < 600.0 )
				{
					continue;
				}
				fScore -= 600.0;
			}
		}
		new slot = -1;
		if( picks < HB_FLEE_PICKS )
		{
			slot = picks++;
		}
		else
		{
			new Float:fWorst = 999999.0;
			for( new k = 0; k < HB_FLEE_PICKS; k++ )
			{
				if( fPickScore[k] < fWorst )
				{
					fWorst = fPickScore[k];
					slot = k;
				}
			}
			if( fScore <= fWorst )
			{
				slot = -1;
			}
		}
		if( slot >= 0 )
		{
			fPick[slot] = fPos;
			fPickScore[slot] = fScore;
		}
	}
	if( !picks )
	{
		// (hns_bot_debug: a runner with nowhere to run - where, and how much of the map its walk reached)
		if( bRun && get_pcvar_num(hns_bot_debug) )
		{
			log_message("HNS_CORNER bot=%d at=%.0f %.0f %.0f reached=%d seeker=%d", plr, fMe[0], fMe[1], fMe[2], reached, seeker);
		}
		return false;
	}
	// out of every seeker's sight counts for a lot (a chase is lost once he's out of sight)
	for( new k = 0; k < picks; k++ )
	{
		fPos = fPick[k];
		fPos[2] += 36.0;
		new bool:bSeen;
		for( new i = 1; i <= g_MaxPlayers && !bSeen; i++ )
		{
			if( g_bConnected[i] && g_bAlive[i] && cs_get_user_team(i) == HNS_TEAM_SEEKER && hnsbot_seeker_sees(i, fPos) )
			{
				bSeen = true;
			}
		}
		if( !bSeen )
		{
			fPickScore[k] += 500.0;
		}
		// (down into a pit with no way back up: no running on from there - one with a seeker already in it is where
		// the round ends; hns_green_me's stream pools held a seeker that had followed one in, and every T that ran
		// in after was knifed there)
		if( botnav_pocket(fPick[k]) )
		{
			// (a dead end in a chase is where it ends: only when there's nowhere else - nova's east pit held a third of
			// its runners caught "moving" on the spot)
			fPickScore[k] -= 3000.0;
			for( new i = 1; i <= g_MaxPlayers; i++ )
			{
				if( g_bConnected[i] && g_bAlive[i] && cs_get_user_team(i) == HNS_TEAM_SEEKER )
				{
					new Float:fS[3];
					pev(i, pev_origin, fS);
					if( get_distance_f(fS, fPick[k]) < 1200.0 && botnav_pocket(fS) )
					{
						fPickScore[k] -= 5000.0;
						break;
					}
				}
			}
		}
	}
	new best = 0;
	for( new k = 1; k < picks; k++ )
	{
		if( fPickScore[k] > fPickScore[best] )
		{
			best = k;
		}
	}
	// (on the run: the best whose way there keeps clear of every seeker it knows of - a route past one is a run into
	// him: "ran at a seeker" was 8-13 of a map's catches on hns_tyo, hns_smario, hns_nova, hns_green_me; none clear,
	// the best anyway)
	if( bRun && seeker && picks > 1 )
	{
		new Float:fThem2[3];
		pev(seeker, pev_origin, fThem2);
		new Float:fGap2 = get_distance_f(fMe, fThem2);
		new Float:fTry[HB_FLEE_PICKS];
		for( new k = 0; k < picks; k++ )
		{
			fTry[k] = fPickScore[k];
		}
		for( new t = 0; t < picks && t < 6; t++ )
		{
			new b2 = 0;
			for( new k = 1; k < picks; k++ )
			{
				if( fTry[k] > fTry[b2] )
				{
					b2 = k;
				}
			}
			if( fTry[b2] < -9000000.0 )
			{
				break;
			}
			if( hnsbot_route_safe(fMe, fPick[b2], fThem2, fGap2) )
			{
				best = b2;
				break;
			}
			fTry[b2] = -9999999.0;
		}
	}
	if( bRun && seeker )
	{
		new Float:fThem[3];
		pev(seeker, pev_origin, fThem);
		hnsbot_flash(plr, seeker, get_distance_f(fMe, fThem));
		hnschase_smoke(plr, seeker, get_distance_f(fMe, fThem));
		g_HcRuns[plr]++;
	}
	g_fHcLast[plr] = g_fHbSpot[plr];
	new Float:fHop = get_pcvar_float(hns_bot_bhop);
	// (Chase runners from skill 2 bunny-hop the straight stretches of a run, the best faster)
	if( g_bChase && g_HbSkill[plr] >= 2 )
	{
		fHop = floatmax(fHop, g_HbSkill[plr] >= 3 ? 290.0 : 270.0);
	}
	botnav_set_bhop(plr, bRun ? fHop : 0.0);
	g_fHbSpot[plr] = fPick[best];
	g_fHbFledAt[plr] = fNow;
	g_bHbSneaking[plr] = false;
	botnav_set_fight(plr, 0.0);
	botnav_set_speed(plr, 0.0);
	g_HbDestHow[plr] = 1;
	botnav_path_to(plr, fPick[best], HS_RUN);
	hnsbot_moving(plr);
	g_HbState[plr] = bRun ? HB_FLEEING : HB_GOING;
	if( get_pcvar_num(hns_bot_debug) )
	{
		new area = botnav_area_at(fPick[best]);
		log_message("HNS_CHASE go bot=%d run=%d seeker=%d to=%.0f %.0f %.0f walk=%.0f seekwalk=%.0f esc=%d of %d (done %d) pocket=%d score=%.0f", plr, bRun, seeker, fPick[best][0], fPick[best][1], fPick[best][2],
			area >= 0 ? botnav_flood_dist(3, area) : -1.0, area >= 0 ? hnschase_seek_dist(area) : -1.0, (area >= 0 && area < g_HcEscapeDone) ? g_HcEscape[area] : -1,
			botnav_area_count(), g_HcEscapeDone, botnav_pocket(fPick[best]), fPickScore[best]);
	}
	return true;
}

// A T in Chase: out to a place to watch from in hide time, away whenever a seeker comes for it, never crouched in a
// corner waiting to be found
hnschase_hider(plr, Float:fNow)
{
	new seeker;
	// (somewhere no seeker can get - sitting the round out - off it, as a player jumps down from a roof; not in hide time's
	// first 2 s, the floods aren't there yet)
	if( fNow < g_fHcLeapUntil[plr] || (fNow - g_fHbSpawnTime[plr] > 2.0 && hnschase_leap_start(plr, fNow)) )
	{
		return;
	}
	// (hns_bot_debug: how a runner comes to be in a pit it can't get out of - a run's pick, the flee's, cornered, or a
	// fall on the way to somewhere else)
	if( get_pcvar_num(hns_bot_debug) && (pev(plr, pev_flags) & FL_ONGROUND) )
	{
		new Float:fMeP[3];
		pev(plr, pev_origin, fMeP);
		new bool:bIn = botnav_pocket(fMeP) != 0;
		if( bIn && !g_bHbInPocket[plr] )
		{
			static const hows[][] = { "?", "run pick", "flee pick", "cornered" };
			log_message("HNS_POCKET bot=%d at=%.0f %.0f %.0f how=%s dest_in_pocket=%d state=%d", plr, fMeP[0], fMeP[1], fMeP[2],
				hows[clamp(g_HbDestHow[plr], 0, 3)], botnav_pocket(g_fHbSpot[plr]), g_HbState[plr]);
		}
		g_bHbInPocket[plr] = bIn;
	}
	switch( g_HbState[plr] )
	{
		case HB_NONE:
		{
			if( fNow - g_fHbSpawnTime[plr] >= 0.6 )
			{
				g_HbTries[plr] = 0;
				g_HcRuns[plr] = 0;
				if( !hnschase_go(plr, fNow, false, 0) )
				{
					botnav_hold(plr, 0);
					g_HbState[plr] = HB_HIDDEN;
					g_fHbHiddenAt[plr] = fNow;
				}
			}
		}
		case HB_GOING, HB_FLEEING:
		{
			new status = botnav_status(plr);
			// (running from someone: a second pinned on a corner is enough to go another way - three were the catch,
			// half of hns_green_me's and hns_minecraft's Ts caught stood "moving" against a pillar or a wall 3-6 s)
			if( status != BN_ARRIVED && hnsbot_stuck(plr, fNow, (g_HbState[plr] == HB_FLEEING && g_HideTimer < 0) ? 1.0 : 3.0) )
			{
				status = BN_FAILED;
			}
			if( status == BN_ARRIVED && g_HideTimer < 0 && (seeker = hnschase_threat(plr)) && hnschase_go(plr, fNow, true, seeker) )
			{
				// (got there with one still after it: straight on to the next place, no stop - each stop was a second
				// stood still and the seeker caught up)
			}
			else if( status == BN_ARRIVED )
			{
				// (there: watching, on its feet - ready to go)
				botnav_hold(plr, 0);
				g_HbState[plr] = HB_HIDDEN;
				g_HbTries[plr] = 0;
				g_fHbHiddenAt[plr] = fNow;
			}
			else if( status == BN_FAILED || status == BN_IDLE )
			{
				seeker = (g_HideTimer < 0) ? hnschase_threat(plr) : 0;
				if( ++g_HbTries[plr] > 3 || !hnschase_go(plr, fNow, seeker != 0, seeker) )
				{
					botnav_hold(plr, 0);
					g_HbState[plr] = HB_HIDDEN;
					g_HbTries[plr] = 0;
					g_fHbHiddenAt[plr] = fNow;
				}
			}
			else if( g_HideTimer < 0 && fNow >= g_fHcCheckAt[plr] )
			{
				// (on the way: still a good place to be? A seeker got nearer to it than it is, or cut across: elsewhere)
				g_fHcCheckAt[plr] = fNow + 0.75 + 0.25 * float(hnschase_floor());
				seeker = hnschase_threat(plr);
				new area = botnav_area_at(g_fHbSpot[plr]), Float:fMe[3];
				pev(plr, pev_origin, fMe);
				new Float:dSeek = area >= 0 ? hnschase_seek_dist(area) : -1.0;
				new Float:dLeft = get_distance_f(fMe, g_fHbSpot[plr]);
				// (or a seeker it can see standing on its way there - nearer the spot than it is and within 250 of the line to
				// it: a new way now, as a player turns off when he sees one ahead. Only one in sight: "ran at a seeker" was
				// 5-17 of a map's catches)
				new ahead = 0;
				if( !seeker || g_HbState[plr] == HB_FLEEING )
				{
					new Float:fS[3];
					for( new i = 1; i <= g_MaxPlayers && !ahead; i++ )
					{
						if( !g_bConnected[i] || !g_bAlive[i] || cs_get_user_team(i) != HNS_TEAM_SEEKER )
						{
							continue;
						}
						pev(i, pev_origin, fS);
						if( get_distance_f(fS, fMe) > 1200.0 || get_distance_f(fS, g_fHbSpot[plr]) >= dLeft
							|| hnschase_seg_dist(fS, fMe, g_fHbSpot[plr]) > 250.0 || !hnsbot_seeker_sees(i, fMe) )
						{
							continue;
						}
						ahead = i;
					}
				}
				if( (seeker && dSeek >= 0.0 && dSeek < dLeft && fNow - g_fHbFledAt[plr] > 1.5)
					|| (seeker && g_HbState[plr] == HB_GOING) )
				{
					hnschase_go(plr, fNow, true, seeker);
				}
				else if( ahead )
				{
					hnschase_go(plr, fNow, true, ahead);
				}
			}
		}
		case HB_HIDDEN:
		{
			// (waiting: a seeker coming - off; and every few seconds, a better place if this one's got near them)
			if( g_HideTimer < 0 && fNow >= g_fHcCheckAt[plr] )
			{
				g_fHcCheckAt[plr] = fNow + 0.4 + 0.3 * float(hnschase_floor());
				seeker = hnschase_threat(plr);
				if( seeker )
				{
					// (nothing to run to: classic's flee - but never crouched, waiting to be stabbed)
					if( !hnschase_go(plr, fNow, true, seeker) )
					{
						hnsbot_flee(plr, seeker);
						if( g_HbState[plr] == HB_HIDDEN )
						{
							botnav_hold(plr, 0);
						}
					}
				}
				else if( fNow - g_fHbHiddenAt[plr] > 2.0 && g_bHcFlood )
				{
					new Float:fMe[3];
					pev(plr, pev_origin, fMe);
					new area = botnav_area_at(fMe);
					new Float:dSeek = area >= 0 ? botnav_flood_dist(2, area) : -1.0;
					// (a seeker within a walk, or it's stood a few seconds: on to somewhere else - Ts who stood and
					// watched were walked up on round a corner, 200 away before they knew; people playing chase keep moving)
					if( (dSeek >= 0.0 && dSeek < 1500.0) || fNow - g_fHbHiddenAt[plr] > random_float(3.0, 7.0) )
					{
						g_fHbHiddenAt[plr] = fNow;
						hnschase_go(plr, fNow, false, 0);
					}
				}
			}
			// (and facing the way the trouble will come from)
			new near = 0, Float:fMe[3], Float:fThem[3], Float:fBest = 99999.0;
			pev(plr, pev_origin, fMe);
			for( new i = 1; i <= g_MaxPlayers; i++ )
			{
				if( g_bConnected[i] && g_bAlive[i] && cs_get_user_team(i) == HNS_TEAM_SEEKER )
				{
					pev(i, pev_origin, fThem);
					new Float:d = get_distance_f(fMe, fThem);
					if( d < fBest )
					{
						fBest = d;
						near = i;
					}
				}
			}
			if( near && fBest < 2000.0 )
			{
				pev(near, pev_origin, fThem);
				fThem[2] += 20.0;
				botnav_look(plr, fThem, 0.5);
			}
		}
	}
}

// A seeker right on it: a hop now and then (a stab aimed at a hider's middle goes under one in the air)
// A runner off somewhere no seeker can get to: the nearest floor below that the seekers do reach, a jump down to it
// (40-420 below, within 300 across). Started when found; the keys are hnschase_leap_cmd's
bool:hnschase_leap_start(plr, Float:fNow)
{
	if( fNow < g_fHcLeapCheck[plr] || fNow < g_fHcLeapUntil[plr] )
	{
		return false;
	}
	g_fHcLeapCheck[plr] = fNow + 2.0;
	new Float:fMe[3], Float:fC[3];
	pev(plr, pev_origin, fMe);
	new here = botnav_area_at(fMe);
	if( here < 0 || hnschase_seek_dist(here) >= 0.0 || !(pev(plr, pev_flags) & FL_ONGROUND) )
	{
		return false;
	}
	new count = botnav_area_count(), best = -1, Float:dBest = 300.0;
	for( new a = 0; a < count; a++ )
	{
		if( a == here || hnschase_seek_dist(a) < 0.0 )
		{
			continue;
		}
		botnav_area(a, fC);
		new Float:dz = fMe[2] - 36.0 - fC[2];
		if( dz < 40.0 || dz > 420.0 )
		{
			continue;
		}
		new Float:dx = fC[0] - fMe[0], Float:dy = fC[1] - fMe[1], Float:d = floatsqroot(dx * dx + dy * dy);
		if( d < dBest )
		{
			dBest = d;
			best = a;
		}
	}
	if( best < 0 )
	{
		return false;
	}
	botnav_area(best, g_fHcLeapTo[plr]);
	g_fHcLeapUntil[plr] = fNow + 3.0;
	botnav_stop(plr);
	if( get_pcvar_num(hns_bot_debug) )
	{
		log_message("HNS_LEAP bot=%d from=%.0f %.0f %.0f to=%.0f %.0f %.0f (no seeker gets where it stands)", plr, fMe[0], fMe[1], fMe[2],
			g_fHcLeapTo[plr][0], g_fHcLeapTo[plr][1], g_fHcLeapTo[plr][2]);
	}
	return true;
}

// The leap's keys: facing the floor it's for, a run at it, the jump at the edge (on the ground and moving), crouched in the
// air - the game moves it. Over once it's on a floor the seekers reach
hnschase_leap_cmd(plr, uc)
{
	new Float:fMe[3], Float:fNow = get_gametime(), Float:ang[3];
	pev(plr, pev_origin, fMe);
	new here = botnav_area_at(fMe);
	new bool:ground = (pev(plr, pev_flags) & FL_ONGROUND) != 0;
	if( ground && here >= 0 && hnschase_seek_dist(here) >= 0.0 )
	{
		g_fHcLeapUntil[plr] = 0.0;
		g_HbState[plr] = HB_NONE;
		return;
	}
	ang[1] = floatatan2(g_fHcLeapTo[plr][1] - fMe[1], g_fHcLeapTo[plr][0] - fMe[0], degrees);
	new buttons = get_uc(uc, UC_Buttons) & ~(IN_JUMP | IN_DUCK | IN_BACK | IN_MOVELEFT | IN_MOVERIGHT | IN_ATTACK | IN_ATTACK2);
	buttons |= IN_FORWARD;
	new Float:fV[3];
	pev(plr, pev_velocity, fV);
	if( ground && fNow >= g_fHcLeapJump[plr] && fV[0] * fV[0] + fV[1] * fV[1] > 150.0 * 150.0 )
	{
		buttons |= IN_JUMP;
		g_fHcLeapJump[plr] = fNow + 0.5;
	}
	if( !ground )
	{
		buttons |= IN_DUCK;
	}
	set_uc(uc, UC_ViewAngles, ang);
	set_uc(uc, UC_ForwardMove, 250.0);
	set_uc(uc, UC_SideMove, 0.0);
	set_uc(uc, UC_Buttons, buttons);
	set_pev(plr, pev_v_angle, ang);
	set_pev(plr, pev_angles, ang);
}

// The team's memory of where it has looked: each area's last time a living seeker was within 500 (every half second)
hnsseek_visits(Float:fNow)
{
	if( g_HsVisitRound != g_PlRoundNo )
	{
		g_HsVisitRound = g_PlRoundNo;
		new count = min(botnav_area_count(), HC_AREAS);
		for( new a = 0; a < count; a++ )
		{
			g_fHsVisit[a] = fNow;
		}
	}
	if( fNow - g_fHsVisitAt < 0.5 )
	{
		return;
	}
	g_fHsVisitAt = fNow;
	new Float:fS[33][3], ns;
	for( new i = 1; i <= g_MaxPlayers; i++ )
	{
		if( g_bConnected[i] && g_bAlive[i] && cs_get_user_team(i) == HNS_TEAM_SEEKER )
		{
			pev(i, pev_origin, fS[ns++]);
		}
	}
	if( !ns )
	{
		return;
	}
	new count = min(botnav_area_count(), HC_AREAS), Float:fC[3];
	for( new a = 0; a < count; a++ )
	{
		botnav_area(a, fC);
		for( new k = 0; k < ns; k++ )
		{
			if( floatabs(fC[0] - fS[k][0]) < 500.0 && floatabs(fC[1] - fS[k][1]) < 500.0 && floatabs(fC[2] + 36.0 - fS[k][2]) < 200.0 )
			{
				g_fHsVisit[a] = fNow;
				break;
			}
		}
	}
}

hnschase_hop_cmd(plr, uc)
{
	new Float:fNow = get_gametime();
	if( fNow < g_fHcHopAt[plr] || !(pev(plr, pev_flags) & FL_ONGROUND) || pev(plr, pev_movetype) == MOVETYPE_FLY )
	{
		return;
	}
	g_fHcHopAt[plr] = fNow + 0.5;
	// (on the run only - a T stuck in a corner hopping every second was never stabbed, five seekers round it for a
	// minute on hns_snowtown)
	new Float:fV[3];
	pev(plr, pev_velocity, fV);
	if( fV[0] * fV[0] + fV[1] * fV[1] > 150.0 * 150.0 && hnsbot_seeker_dist(plr) < 110.0 && random_num(0, 99) < 30 )
	{
		set_uc(uc, UC_Buttons, get_uc(uc, UC_Buttons) | IN_JUMP);
		g_fHcHopAt[plr] = fNow + 2.0;
	}
}

// On the run with a seeker on it that sees it (200-700 back): a smoke dropped just behind, between them - the seekers
// lose sight of it there (bots don't see through smoke, gm_botnav's sight checks neither), and it turns off out of it.
// Not with a flashbang already out; one every 12 s
hnschase_smoke(plr, seeker, Float:fGap)
{
	new Float:fNow = get_gametime();
	if( g_HbFlash[plr] || fNow < g_fHcSmokeNext[plr] || fGap < 200.0 || fGap > 700.0 || !user_has_weapon(plr, CSW_SMOKEGRENADE) )
	{
		return;
	}
	new ammo = cs_get_user_bpammo(plr, CSW_SMOKEGRENADE);
	new Float:fMe[3], Float:fThem[3];
	pev(plr, pev_origin, fMe);
	pev(seeker, pev_origin, fThem);
	fMe[2] += 17.0;
	if( ammo <= 0 || !hnsbot_seeker_sees(seeker, fMe) )
	{
		return;
	}
	g_fHcSmokeNext[plr] = fNow + 12.0;
	g_HbNade[plr] = CSW_SMOKEGRENADE;
	g_HbFlash[plr] = 1;
	g_fHbFlashAt[plr] = fNow;
	g_HbFlashAmmo[plr] = ammo;
	engclient_cmd(plr, "weapon_smokegrenade");
	// (a short lob at the floor a little toward the seeker)
	new Float:fAt[3], Float:d = floatmax(get_distance_f(fMe, fThem), 1.0);
	fAt[0] = fMe[0] + (fThem[0] - fMe[0]) / d * 150.0;
	fAt[1] = fMe[1] + (fThem[1] - fMe[1]) / d * 150.0;
	fAt[2] = fMe[2] - 60.0;
	botnav_look(plr, fAt, 1.8);
}

// ===========================================================================
// Hide and Seek: Chase - seekers' strength learned per map (hns_bot_autobalance)
// ===========================================================================

public eventCtWinBalance()
{
	hnschase_balance_step(true);
}

// The level for this map (-1: off, or not Chase). The first time on a map: from its island share (a map of roofs joined
// by ladders starts with seekers that climb less), else what was learned there before
// The learned level without loading it (-1 not known yet this map)
// How far p is from the segment a-b, across
Float:hnschase_seg_dist(const Float:p[3], const Float:a[3], const Float:b[3])
{
	new Float:dx = b[0] - a[0], Float:dy = b[1] - a[1], Float:l2 = dx * dx + dy * dy;
	new Float:t = l2 > 1.0 ? floatclamp(((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / l2, 0.0, 1.0) : 0.0;
	new Float:qx = a[0] + dx * t - p[0], Float:qy = a[1] + dy * t - p[1];
	return floatsqroot(qx * qx + qy * qy);
}

// The steps below level 0 this map is at (0-3; Chase only)
hnschase_floor()
{
	return (g_bChase && hnschase_level() == 0) ? g_HcFloor : 0;
}

hnschase_level_peek()
{
	if( get_pcvar_num(hns_bot_autobalance) && get_pcvar_num(hns_bot_level_lock) >= 0 )
	{
		return min(get_pcvar_num(hns_bot_level_lock), HC_LEVELS - 1);
	}
	return get_pcvar_num(hns_bot_autobalance) ? g_HcLevel : -1;
}

hnschase_level()
{
	if( !get_pcvar_num(hns_bot_autobalance) )
	{
		return -1;
	}
	// (a test switch: the level held where it's set, 0-12; -1 learned as usual)
	new lock = get_pcvar_num(hns_bot_level_lock);
	if( lock >= 0 )
	{
		return min(lock, HC_LEVELS - 1);
	}
	new map[32];
	get_mapname(map, charsmax(map));
	// (Classic learns its own level, under the map's name with :classic)
	if( !g_bChase )
	{
		add(map, charsmax(map), ":classic");
	}
	if( g_HcLevel < 0 || !equali(map, g_HcLevelMap) )
	{
		copy(g_HcLevelMap, charsmax(g_HcLevelMap), map);
		g_HcLevel = hnschase_balance_load(map);
		new fkey[40];
		formatex(fkey, charsmax(fkey), "%s:floor", map);
		g_HcFloor = g_bChase ? clamp(hnschase_balance_load(fkey), 0, HC_FLOOR) : 0;
		if( g_HcLevel < 0 && !g_bChase )
		{
			g_HcLevel = 4;   // (Classic: as it was tuned)
		}
		else if( g_HcLevel < 0 )
		{
			// (unknown map: the level whose climb share is nearest the island rule's)
			new want = hnschase_climb(), best = 0;
			for( new l = 1; l < HC_LEVELS; l++ )
			{
				if( abs(g_HcClimbAt[l] - want) < abs(g_HcClimbAt[best] - want) )
				{
					best = l;
				}
			}
			g_HcLevel = best;
		}
	}
	return g_HcLevel;
}

hnschase_balance_step(bool:bSeekersWon)
{
	if( hnschase_level() < 0 || !hnsbot_bots_on_both() )
	{
		return;
	}
	// (two steps a round once one side has won three in a row: one step a round from a seed far off took hns_etheral 8
	// rounds to climb from 0 to where it holds, seekers winning 8 in 10 meanwhile)
	g_HcStreak = (bSeekersWon == (g_HcStreak > 0) && g_HcStreak != 0) ? g_HcStreak + (bSeekersWon ? 1 : -1) : (bSeekersWon ? 1 : -1);
	new step = (abs(g_HcStreak) >= 3) ? 2 : 1;
	// (Chase holds where the seekers win about 6 in 10, not 5: chasers may win more often, so long as the catches are
	// real chases - a seekers' win moves the level two thirds of a hiders' win, which settles at 60%. Classic: even)
	if( g_bChase && bSeekersWon )
	{
		g_HcUpAcc += 2 * step;
		step = g_HcUpAcc / 3;
		g_HcUpAcc %= 3;
	}
	// (at the floor: the steps below it first, either way)
	if( g_bChase && ((!bSeekersWon && g_HcLevel == 0) || (bSeekersWon && g_HcFloor > 0)) )
	{
		if( step > 0 )
		{
			g_HcFloor = clamp(g_HcFloor + (bSeekersWon ? -1 : 1), 0, HC_FLOOR);
		}
		new fkey[40];
		formatex(fkey, charsmax(fkey), "%s:floor", g_HcLevelMap);
		hnschase_balance_save(fkey, g_HcFloor);
	}
	else
	{
		g_HcLevel = clamp(g_HcLevel + (bSeekersWon ? step : -step), 0, HC_LEVELS - 1);
		hnschase_balance_save(g_HcLevelMap, g_HcLevel);
	}
	if( get_pcvar_num(hns_bot_debug) )
	{
		log_message("HNS_CHASE balance %s won: level %d floor %d (climb %d%%, fight %.0f)", bSeekersWon ? "seekers" : "hiders", g_HcLevel, g_HcFloor, g_bChase ? g_HcClimbAt[g_HcLevel] : get_pcvar_num(hns_bot_climb_chase), g_bChase ? g_fHcFightAt[g_HcLevel] : g_fHkFightAt[g_HcLevel]);
	}
}

// (bots on both sides: a round of people against people says nothing about the bots)
bool:hnsbot_bots_on_both()
{
	new bool:bT, bool:bCT;
	for( new i = 1; i <= g_MaxPlayers; i++ )
	{
		if( !g_bConnected[i] || !is_user_bot(i) )
		{
			continue;
		}
		new CsTeams:t = cs_get_user_team(i);
		if( t == HNS_TEAM_HIDER )
		{
			bT = true;
		}
		else if( t == HNS_TEAM_SEEKER )
		{
			bCT = true;
		}
	}
	return bT && bCT;
}

hnschase_balance_file(path[], len)
{
	get_datadir(path, len);
	add(path, len, "/hns_chase_balance.ini");
}

hnschase_balance_load(const map[])
{
	new path[192];
	hnschase_balance_file(path, charsmax(path));
	new level = hnschase_balance_read(path, map);
	if( level < 0 )
	{
		// (never played here: the level Loner-Strike's own sims settled on, if it's one of the maps they ran -
		// configs/gamemodes/hns_chase_levels.ini)
		get_configsdir(path, charsmax(path));
		add(path, charsmax(path), "/gamemodes/hns_chase_levels.ini");
		level = hnschase_balance_read(path, map);
	}
	return level;
}

hnschase_balance_read(const path[], const map[])
{
	new line[64], name[32], val[8];
	new f = fopen(path, "rt");
	if( !f )
	{
		return -1;
	}
	new level = -1;
	while( !feof(f) )
	{
		fgets(f, line, charsmax(line));
		trim(line);
		if( !line[0] || line[0] == ';' )
		{
			continue;
		}
		parse(line, name, charsmax(name), val, charsmax(val));
		if( equali(name, map) )
		{
			level = clamp(str_to_num(val), 0, HC_LEVELS - 1);
		}
	}
	fclose(f);
	return level;
}

hnschase_balance_save(const map[], level)
{
	new path[192], tmp[200], line[64], name[32], val[8];
	hnschase_balance_file(path, charsmax(path));
	formatex(tmp, charsmax(tmp), "%s.new", path);
	new out = fopen(tmp, "wt");
	if( !out )
	{
		return;
	}
	fputs(out, "; Hide and Seek - bot seekers' strength learned per map (0 strongest - 12 weakest), hns_bot_autobalance^n");
	new f = fopen(path, "rt");
	if( f )
	{
		while( !feof(f) )
		{
			fgets(f, line, charsmax(line));
			trim(line);
			if( !line[0] || line[0] == ';' )
			{
				continue;
			}
			parse(line, name, charsmax(name), val, charsmax(val));
			if( !equali(name, map) )
			{
				fprintf(out, "%s %s^n", name, val);
			}
		}
		fclose(f);
	}
	fprintf(out, "%s %d^n", map, level);
	fclose(out);
	delete_file(path);
	rename_file(tmp, path, 1);
}
