/*
 * gm_customweapons.sma - Loner-Strike's custom weapons (Weapon Studio; docs/WEAPONS.md).
 *
 * A custom weapon is a stock weapon (its base) dressed up by the server: its own models and
 * sounds, damage, clip and reserve, fire rate, reload time, recoil, spread (laser, cone or a
 * pattern), fire mode (semi, auto, burst, pump, bolt), real projectiles, price and HUD entry.
 * No client mod: players only download the files (models, sounds, sprites).
 *
 *   addons/amxmodx/configs/gamemodes/weapons.ini          the weapons (made in Weapon Studio)
 *   addons/amxmodx/configs/gamemodes/<mode>.weapons.ini   which ones the mode offers:
 *                                                         <name> <price> <any|t|ct> <buy|spawn|off>
 *
 * How it works, per weapon in hand (its entity carries pev_impulse LSW_IMPULSE + number):
 *   - the client's own weapon prediction is switched off while it's in hand (UpdateClientData),
 *     so the client never plays the base's shots: animations and sounds come from the server;
 *   - the base's PrimaryAttack still runs (the clip, the player's animation, the shot timer),
 *     its bullets and its sound event are dropped, and our own bullets go out with our spread,
 *     damage, hit areas and distance falloff (or projectiles fly);
 *   - the post hook sets our fire rate, scales the recoil and runs semi/burst/pump/bolt;
 *   - reloads take our time and fill our clip; the HUD's entry is renamed (WeaponList) to
 *     weapon_lsw_<name> so the slot shows our sprite and our ammo max.
 *
 * Commands: say /weapons (or buyweapons, lsw_buy <name>) to buy;
 * admins: lsw_give <name> [player], lsw_list. Server: lsw_botbuy <bot> <number> (the bots'
 * brain buys this way), lsw_reload (the mode's list again), lsw_debug 1 (a log line per shot
 * and hit, for tests).
 *
 * Natives and forwards: include/ls_weapons.inc.
 */

#include <amxmodx>
#include <amxmisc>
#include <fakemeta>
#include <ls_cmd>
#include <hamsandwich>
#include <cstrike>
#include <fun>
#include <engine>
#include <ls_lang>
/* the shared effects (one system with Game Mode Studio) and behaviors (shared with abilities) */
#include <ls_fx>
#define LSAB_HOST_HURT
#include <ls_abilities>

#pragma semicolon 1
/* (blasts that set off blasts run inside each other) */
#pragma dynamic 16384

#define PLUGIN  "Loner-Strike Weapons"
#define VERSION "0.1"

#define LSW_IMPULSE 47400
/* weapons in weapons.ini, for the whole server (every mode reads the same list; ls_weapons.inc LSW_MAX) */
#define MAX_W       128
#define MAX_PAT     12
#define TASK_SPAWN  7741100
#define TASK_BOTITEMS 7741400
#define TASK_BALANCE  7741500
#define TASK_HINT     7741600

/* ---- pdata (CS 1.6; linux adds 4 on weapons, 5 on players) ---- */
#define XW 4
#define XP 5
#define m_pPlayer             41
#define m_iId                 43
#define m_flNextPrimaryAttack 46
#define m_flNextSecondaryAttack 47
#define m_flTimeWeaponIdle    48
#define m_iPrimaryAmmoType    49
#define m_iClip               51
#define m_fInReload           54
#define m_fInSpecialReload    55
#define m_iShotsFired         64
#define m_iWeaponState        74
#define m_LastHitGroup        75
#define m_flNextAttack        83
#define m_pActiveItem         373
#define m_rgAmmo              376

#define WPNSTATE_USP_SILENCED  (1<<0)
#define WPNSTATE_M4A1_SILENCED (1<<2)

enum { MODE_SEMI = 0, MODE_AUTO, MODE_BURST, MODE_PUMP, MODE_BOLT };
enum { CL_PISTOL = 0, CL_SMG, CL_SHOTGUN, CL_RIFLE, CL_SNIPER, CL_MG };
enum { SP_LASER = 0, SP_CONE, SP_PATTERN };
enum { PJ_NONE = 0, PJ_BOLT, PJ_ROCKET, PJ_GRENADE, PJ_PLASMA };
enum { FX_NONE = 0, FX_TRACER, FX_EXPLODE, FX_FIRE, FX_FREEZE };
enum { GIVE_BUY = 0, GIVE_SPAWN, GIVE_OFF };

new const MODE_WORDS[][] = { "semi", "auto", "burst", "pump", "bolt" };
new const CLASS_WORDS[][] = { "pistol", "smg", "shotgun", "rifle", "sniper", "mg" };
new const SPREAD_WORDS[][] = { "laser", "cone", "pattern" };
new const PROJ_WORDS[][] = { "none", "bolt", "rocket", "grenade", "plasma" };
new const FX_WORDS[][] = { "none", "tracer", "explode", "fire", "freeze" };

/* ---- the creative layer (docs/WEAPONS.md §7) ---- */
/* effect events: fx_<word> = <effects> */
enum { FXE_FIRE = 0, FXE_HIT, FXE_WORLD, FXE_TRAIL, FXE_IMPACT, FXE_BOUNCE, FXE_KILL, FXE_HEADSHOT, FXE_COUNT };
new const FXE_WORDS[FXE_COUNT][] = { "fire", "hit", "world", "trail", "impact", "bounce", "kill", "headshot" };
#define FX_PER 4
/* triggers: on_<word> = <behaviors> */
enum { TRG_PRIMARY = 0, TRG_SECONDARY, TRG_RELOAD, TRG_HELD, TRG_TIMER, TRG_HIT, TRG_KILL, TRG_BOUNCE, TRG_STICK, TRG_PIERCE,
	TRG_SPLIT, TRG_RETURN, TRG_EXPIRE, TRG_PROJ_HIT, TRG_IMPACT, TRG_USE, TRG_PICKUP, TRG_COUNT };
new const TRG_WORDS[TRG_COUNT][] = { "primary", "secondary", "reload", "held", "timer", "hit", "kill", "bounce", "stick", "pierce",
	"split", "return", "expire", "proj_hit", "impact", "use", "pickup" };
enum { STICK_NONE = 0, STICK_WORLD, STICK_PLAYERS, STICK_BOTH };
new const STICK_WORDS[][] = { "none", "world", "players", "both" };
enum { SPLIT_IMPACT = 0, SPLIT_TIMER, SPLIT_EXPIRE, SPLIT_BOUNCE };
new const SPLIT_WORDS[][] = { "impact", "timer", "expire", "bounce" };
enum { ROLE_GUN = 0, ROLE_UTILITY, ROLE_MOVEMENT };
new const ROLE_WORDS[][] = { "gun", "utility", "movement" };
enum { KIND_WEAPON = 0, KIND_ITEM };
new const KIND_WORDS[][] = { "weapon", "item" };
/* how an item is had: on touch, carried and used with the use key */
enum { ITEM_TOUCH = 0, ITEM_CARRY };
new const ITEM_WORDS[][] = { "touch", "carry" };

/* ---- the stock weapons a custom one can stand on ----
   name, CSW id, class, fire mode, seconds between shots, clip, ammo type, ammo max, HUD slot,
   HUD position, walk speed; anims: idle, shoot (first of three, or of two), shoots, reload, draw */
enum _:Base
{
	B_NAME[12], B_ID, B_CLASS, B_MODE, Float:B_RATE, B_CLIP, B_AMMO, B_MAX, B_SLOT, B_POS, Float:B_SPEED,
	B_IDLE, B_SHOOT, B_SHOOTS, B_RELOAD, B_DRAW
};

new const BASES[][Base] =
{
	{ "ak47",      CSW_AK47,      CL_RIFLE,   MODE_AUTO, 0.0955, 30, 2, 90,  0, 1,  221.0, 0, 3, 3, 1, 2 },
	{ "m4a1",      CSW_M4A1,      CL_RIFLE,   MODE_AUTO, 0.0875, 30, 4, 90,  0, 6,  230.0, 7, 8, 3, 11, 12 },
	{ "galil",     CSW_GALIL,     CL_RIFLE,   MODE_AUTO, 0.0875, 35, 4, 90,  0, 17, 240.0, 0, 3, 3, 1, 2 },
	{ "famas",     CSW_FAMAS,     CL_RIFLE,   MODE_AUTO, 0.0825, 25, 4, 90,  0, 18, 240.0, 0, 3, 3, 1, 2 },
	{ "aug",       CSW_AUG,       CL_RIFLE,   MODE_AUTO, 0.0825, 30, 4, 90,  0, 14, 240.0, 0, 3, 3, 1, 2 },
	{ "sg552",     CSW_SG552,     CL_RIFLE,   MODE_AUTO, 0.0825, 30, 4, 90,  0, 10, 235.0, 0, 3, 3, 1, 2 },
	{ "mp5navy",   CSW_MP5NAVY,   CL_SMG,     MODE_AUTO, 0.075,  30, 10, 120, 0, 7, 250.0, 0, 3, 3, 1, 2 },
	{ "p90",       CSW_P90,       CL_SMG,     MODE_AUTO, 0.066,  50, 7, 100, 0, 8,  245.0, 0, 3, 3, 1, 2 },
	{ "ump45",     CSW_UMP45,     CL_SMG,     MODE_AUTO, 0.1,    25, 6, 100, 0, 15, 250.0, 0, 3, 3, 1, 2 },
	{ "mac10",     CSW_MAC10,     CL_SMG,     MODE_AUTO, 0.07,   30, 6, 100, 0, 13, 250.0, 0, 3, 3, 1, 2 },
	{ "tmp",       CSW_TMP,       CL_SMG,     MODE_AUTO, 0.07,   30, 10, 120, 0, 11, 250.0, 0, 3, 3, 1, 2 },
	{ "m249",      CSW_M249,      CL_MG,      MODE_AUTO, 0.1,   100, 3, 200, 0, 4,  220.0, 0, 1, 2, 3, 4 },
	{ "m3",        CSW_M3,        CL_SHOTGUN, MODE_PUMP, 0.875,   8, 5, 32,  0, 5,  230.0, 0, 1, 2, 3, 6 },
	{ "xm1014",    CSW_XM1014,    CL_SHOTGUN, MODE_SEMI, 0.25,    7, 5, 32,  0, 12, 240.0, 0, 1, 2, 3, 6 },
	{ "awp",       CSW_AWP,       CL_SNIPER,  MODE_BOLT, 1.45,   10, 1, 30,  0, 2,  210.0, 0, 1, 3, 4, 5 },
	{ "scout",     CSW_SCOUT,     CL_SNIPER,  MODE_BOLT, 1.25,   10, 2, 90,  0, 9,  260.0, 0, 1, 2, 3, 4 },
	{ "g3sg1",     CSW_G3SG1,     CL_SNIPER,  MODE_SEMI, 0.25,   20, 2, 90,  0, 3,  210.0, 0, 1, 2, 3, 4 },
	{ "sg550",     CSW_SG550,     CL_SNIPER,  MODE_SEMI, 0.25,   30, 4, 90,  0, 16, 210.0, 0, 1, 2, 3, 4 },
	{ "deagle",    CSW_DEAGLE,    CL_PISTOL,  MODE_SEMI, 0.3,     7, 8, 35,  1, 1,  250.0, 0, 1, 2, 4, 5 },
	{ "usp",       CSW_USP,       CL_PISTOL,  MODE_SEMI, 0.225,  12, 6, 100, 1, 4,  250.0, 8, 9, 3, 13, 14 },
	{ "glock18",   CSW_GLOCK18,   CL_PISTOL,  MODE_SEMI, 0.2,    20, 10, 120, 1, 2, 250.0, 0, 3, 3, 7, 8 },
	{ "p228",      CSW_P228,      CL_PISTOL,  MODE_SEMI, 0.2,    13, 9, 52,  1, 3,  250.0, 0, 1, 3, 5, 6 },
	{ "fiveseven", CSW_FIVESEVEN, CL_PISTOL,  MODE_SEMI, 0.2,    20, 7, 100, 1, 6,  250.0, 0, 1, 2, 5, 6 },
	{ "elite",     CSW_ELITE,     CL_PISTOL,  MODE_SEMI, 0.12,   30, 10, 120, 1, 5, 250.0, 0, 2, 5, 14, 15 }
};

/* ---- the weapons (weapons.ini) ---- */
new g_n;
new g_name[MAX_W][25];
new g_disp[MAX_W][48];
new g_base[MAX_W];                 /* index in BASES */
new g_baseWord[MAX_W][24];         /* as written: auto or a base (weapon_fiveseven fits) */
new g_class[MAX_W];
new g_vmodel[MAX_W][96], g_pmodel[MAX_W][96], g_wmodel[MAX_W][96];
new g_sndFire[MAX_W][2][64], g_nSndFire[MAX_W], g_sndReload[MAX_W][64];
new Float:g_damage[MAX_W], Float:g_head[MAX_W], Float:g_rangeMod[MAX_W], Float:g_range[MAX_W];
new g_clip[MAX_W], g_reserve[MAX_W];
new Float:g_rate[MAX_W], Float:g_reload[MAX_W], Float:g_recoil[MAX_W];
new g_spread[MAX_W], Float:g_spreadDeg[MAX_W], g_pellets[MAX_W];
new Float:g_pat[MAX_W][MAX_PAT][2], g_nPat[MAX_W];
new g_mode[MAX_W], g_burst[MAX_W];
new g_proj[MAX_W], Float:g_projSpeed[MAX_W], Float:g_projGrav[MAX_W], g_projModel[MAX_W][96];
new g_fx[MAX_W], Float:g_fxRadius[MAX_W], Float:g_fxDamage[MAX_W];
new Float:g_speed[MAX_W], g_zoom[MAX_W];
new g_cost[MAX_W], g_ammoCost[MAX_W], g_team[MAX_W];
new g_modes[MAX_W][128];
new g_hud[MAX_W][96];
/* effects and behaviors */
/* (flat: weapon * FXE_COUNT + event, weapon * TRG_COUNT + trigger; Pawn takes 3 dimensions) */
new g_fxl[MAX_W * FXE_COUNT][FX_PER][LsFx], g_fxn[MAX_W * FXE_COUNT];
new g_bh[MAX_W * TRG_COUNT][LSAB_PER][LsAb], g_bhn[MAX_W * TRG_COUNT];
#define FXI(%1,%2) ((%1) * FXE_COUNT + (%2))
#define BHI(%1,%2) ((%1) * TRG_COUNT + (%2))
/* projectile physics */
new Float:g_pAccel[MAX_W], Float:g_pDrag[MAX_W], g_pBounces[MAX_W], Float:g_pElastic[MAX_W], Float:g_pFriction[MAX_W];
new g_pSticky[MAX_W], g_pPierce[MAX_W], Float:g_pLife[MAX_W], Float:g_pFuse[MAX_W], Float:g_pArm[MAX_W];
new Float:g_pHoming[MAX_W], Float:g_pHomeCone[MAX_W], Float:g_pRetarget[MAX_W], Float:g_pReturn[MAX_W];
new Float:g_pOrbit[MAX_W], Float:g_pOrbitSpeed[MAX_W];
new g_pSplitName[MAX_W][25], g_pSplit[MAX_W], g_pSplitCount[MAX_W], g_pSplitOn[MAX_W], Float:g_pSplitSpread[MAX_W], Float:g_pSplitTime[MAX_W];
new g_pRemote[MAX_W], Float:g_pSize[MAX_W], Float:g_pSpin[MAX_W], g_pMax[MAX_W], Float:g_pMine[MAX_W];
/* hitscan */
new g_ricochet[MAX_W], Float:g_ricoAngle[MAX_W], Float:g_pen[MAX_W], Float:g_penKeep[MAX_W];
new g_chain[MAX_W], Float:g_chainRange[MAX_W], Float:g_chainKeep[MAX_W], g_beamHeal[MAX_W], Float:g_coneArea[MAX_W], Float:g_coneRange[MAX_W];
/* the rest */
new g_ammoUse[MAX_W], Float:g_altRate[MAX_W], Float:g_timer[MAX_W], g_role[MAX_W], bool:g_part[MAX_W];
/* fired by another weapon's spawn behavior (so it needs a projectile model): plugin_precache */
new bool:g_spawned[MAX_W];
new g_kind[MAX_W], g_itemHow[MAX_W], Float:g_itemTime[MAX_W], g_itemStack[MAX_W], Float:g_dmgMul[MAX_W], g_itemModel[MAX_W][96], g_sndUse[MAX_W][64];
new Float:g_chargeTime[MAX_W], Float:g_chargeMult[MAX_W];
new bool:g_hasHud[MAX_W];

/* ---- this mode's offer ---- */
new bool:g_offer[MAX_W], g_price[MAX_W], g_offerTeam[MAX_W], g_give[MAX_W];
new bool:g_hinted[33], bool:g_dry[33];
new g_modeId[32];
/* a stock weapon to hand the first human at their next spawn (lsw_give weapon_ak47: Skin Studio's
   Test in Play asks while the game is still starting, before anyone has spawned) */
new g_stockGive[32];
#define TASK_STOCKGIVE 9750

/* ---- per player ---- */
new bool:g_inBase[33];             /* the base's own PrimaryAttack is running: its bullets are dropped */
new Float:g_punchBefore[33][3];
new g_clipBefore[33];
new Float:g_due[33];               /* when the next shot was due: a held trigger keeps the exact rate */
new bool:g_held[33];               /* a semi/pump/bolt shot went: wait for the trigger to come up */
new g_burstLeft[33];
new g_remap[33];                   /* bits by CSW id: the HUD entry is ours */
new g_lastW[33], Float:g_lastHitAt[33];
new Float:g_altNext[33], Float:g_timerNext[33], Float:g_chargeAt[33], bool:g_charging[33], bool:g_chargeGo[33], Float:g_shotMul[33];
new g_carry[33][MAX_W];             /* carried items, by weapon index */
new bool:g_useHeld[33], Float:g_useTap[33], Float:g_botItemNext[33], Float:g_hurtAt[33], Float:g_botTaste[33];
new Float:g_heldNext[33], Float:g_hudNext[33];
new g_killW[33], Float:g_killAt[33];
new g_abW[33];                     /* the weapon whose behavior last touched this player (kill credit) */
new g_trDepth;                     /* triggers inside triggers right now */
new g_ctxW = -1;                   /* the weapon whose behaviors are running */
/* live projectiles */
#define MAX_PROJ 256
new g_projs[MAX_PROJ], g_nProjs;
new Float:g_trAt, g_trN, Float:g_refusedSaid;
new g_cProjPlayer, g_cProjServer, g_cEdicts, g_cTraces, g_cCrtServer, g_cCrtPlayer;
/* creatures the weapons brought (ls_creature entities), by owner: the caps count the live ones */
#define MAX_CRT 64
new g_crt[MAX_CRT], g_crtOwner[MAX_CRT], g_nCrt;
new Float:g_roundStart;

new g_sprTrail, g_sprExplode, g_decal;
new g_fwFire, g_fwKill, g_fwBuy, g_fwEvent, g_fwItem, g_hudSync;
/* one forward a trigger for Game Mode Studio's weapon events (lsw_ev_<trigger>), equip, item */
new g_fwEv[TRG_COUNT], g_fwEvEquip, g_fwEvItem, g_fwEvBought;
new g_cDebug, g_cAnywhere, g_cFree;
new g_msgWeaponList;
new bool:g_brain;

/* ---- creatures (Creature Studio, creatures.ini): drops and damage by weapon class ---- */
#define MAX_CT 64
enum { RC_KNIFE = 0, RC_PISTOL, RC_SMG, RC_SHOTGUN, RC_RIFLE, RC_SNIPER, RC_MG, RC_EXPLOSIVE, RC_FIRE, RC_SHOCK, RC_COLD, RC_COUNT };
/* (the same words and order as creatures.rs RESIST_CLASSES; pistol..mg follow CL_*) */
new const RC_WORDS[RC_COUNT][] = { "knife", "pistol", "smg", "shotgun", "rifle", "sniper", "mg", "explosive", "fire", "shock", "cold" };
new g_cBalance, g_balRound;
new g_ctN, g_ctName[MAX_CT][32], g_ctBase[MAX_CT][32], g_ctDrops[MAX_CT][128], g_ctResist[MAX_CT][128];
new Float:g_ctMul[MAX_CT][RC_COUNT], g_ctDrop[MAX_CT][128];
new bool:g_ctAny;

/* ======================================================================================== */

public plugin_natives()
{
	register_library("ls_weapons");
	register_native("lsw_count", "n_count");
	register_native("lsw_find", "n_find");
	register_native("lsw_name", "n_name");
	register_native("lsw_display", "n_display");
	register_native("lsw_give", "n_give");
	register_native("lsw_strip", "n_strip");
	register_native("lsw_in_hand", "n_in_hand");
	register_native("lsw_has", "n_has");
	register_native("lsw_stat", "n_stat");
	register_native("lsw_buy", "n_buy");
	register_native("lsw_menu", "n_menu");
}

public plugin_precache()
{
	read_mode_id();
	/* (the effects' sprites first: a weapon's fx_ keys are read with it) */
	lsfx_precache();
	load_weapons();
	mark_spawned();
	/* the weapons this mode offers first, then the rest (maps, loot and nodes can hand any out): when the
	   engine's 512 models or sounds run short, what the mode sells keeps its own files */
	load_offer();
	for (new pass = 0; pass < 2; pass++)
		for (new w = 0; w < g_n; w++)
			if (g_offer[w] == (pass == 0))
				precache_weapon(w);
	g_sprTrail = g_lsfxBeam;
	/* (some games lack it: ls_fx's stock pick, the same one its effects use) */
	g_sprExplode = g_lsfxExplode;
	precache_sound("items/gunpickup2.wav");
	precache_creatures();
	precache_sound("items/smallmedkit1.wav");
}

public plugin_init()
{
	register_plugin(PLUGIN, VERSION, "Loner-Strike");
	ls_register_dictionaries();

	g_cDebug = register_cvar("lsw_debug", "0");
	/* 1: buy anywhere, any time (deathmatch-style modes set it) */
	g_cAnywhere = register_cvar("lsw_buy_anywhere", "0");
	/* modes where guns are free and picked any time (Deathmatch's /guns): custom ones too */
	g_cFree = register_cvar("lsw_free_modes", "csdm csdm_ffa");
	/* the weapon balance test (the Mode balance tester): "<custom> <stock> [stock...]" */
	g_cBalance = register_cvar("lsw_balance", "");
	set_task(1.0, "task_balance", TASK_BALANCE, _, _, "b");
	register_cvar("lsw_version", VERSION, FCVAR_SERVER | FCVAR_SPONLY);
	/* safety caps (docs/WEAPONS.md §7.3): past one, a spawn is refused and logged, never queued */
	g_cProjPlayer = register_cvar("lsw_proj_player", "24");
	g_cProjServer = register_cvar("lsw_proj_server", "128");
	g_cEdicts = register_cvar("lsw_edict_room", "64");
	g_cTraces = register_cvar("lsw_traces_frame", "192");
	/* creatures weapons may have out at once: on the server, and of one player's (each one is a bot brain) */
	g_cCrtServer = register_cvar("lsw_creatures_server", "16");
	g_cCrtPlayer = register_cvar("lsw_creatures_player", "4");
	lsab_init();
	g_hudSync = CreateHudSyncObj();
	for (new i = 0; i <= 32; i++)
		g_shotMul[i] = 1.0;

	g_msgWeaponList = get_user_msgid("WeaponList");
	g_decal = engfunc(EngFunc_DecalIndex, "{shot1");

	if (g_n)
		hook_game();
	register_logevent("ev_round_start", 2, "1=Round_Start");
	register_event("HLTV", "ev_new_round", "a", "1=0", "2=0");

	register_clcmd("say /weapons", "cmd_menu");
	register_clcmd("say_team /weapons", "cmd_menu");
	register_clcmd("say /wpn", "cmd_menu");
	register_clcmd("buyweapons", "cmd_menu");
	register_clcmd("lsw_buy", "cmd_buy");
	register_clcmd("lsw_use", "cmd_use");
	register_clcmd("say /use", "cmd_use");
	register_clcmd("say_team /use", "cmd_use");
	register_concmd("lsw_give", "cmd_give", ADMIN_CVAR, "<name> [player] - gives a custom weapon (or a stock weapon_*, to the first human, now or at their next spawn)");
	register_concmd("lsw_list", "cmd_list", ADMIN_CVAR, "- the custom weapons and this mode's offer");
	register_srvcmd("lsw_botbuy", "cmd_botbuy");
	register_srvcmd("lsw_reload", "cmd_reload");
	for (new w = 0; w < g_n; w++)
	{
		new cmd[40];
		formatex(cmd, charsmax(cmd), "weapon_lsw_%s", g_name[w]);
		register_clcmd(cmd, "cmd_select");
	}

	g_fwFire = CreateMultiForward("lsw_on_fire", ET_IGNORE, FP_CELL, FP_CELL);
	g_fwKill = CreateMultiForward("lsw_on_kill", ET_IGNORE, FP_CELL, FP_CELL, FP_CELL, FP_CELL);
	g_fwBuy = CreateMultiForward("lsw_on_buy", ET_STOP, FP_CELL, FP_CELL, FP_CELL);
	/* every trigger (fire, alt fire, hit, projectile events...): a weapon's logic graph hears it here */
	g_fwEvent = CreateMultiForward("lsw_on_event", ET_IGNORE, FP_CELL, FP_CELL, FP_CELL, FP_CELL, FP_CELL, FP_ARRAY, FP_ARRAY);
	g_fwItem = CreateMultiForward("lsw_on_item", ET_IGNORE, FP_CELL, FP_CELL, FP_CELL);
	for (new t = 0; t < TRG_COUNT; t++)
	{
		new fn[32];
		formatex(fn, charsmax(fn), "lsw_ev_%s", TRG_WORDS[t]);
		g_fwEv[t] = CreateMultiForward(fn, ET_IGNORE, FP_STRING, FP_CELL, FP_CELL, FP_CELL, FP_CELL, FP_ARRAY, FP_ARRAY, FP_FLOAT);
	}
	g_fwEvEquip = CreateMultiForward("lsw_ev_equip", ET_IGNORE, FP_STRING, FP_CELL, FP_CELL, FP_CELL, FP_CELL, FP_ARRAY, FP_ARRAY, FP_FLOAT);
	g_fwEvItem = CreateMultiForward("lsw_ev_item", ET_IGNORE, FP_STRING, FP_CELL, FP_CELL, FP_CELL, FP_CELL, FP_ARRAY, FP_ARRAY, FP_FLOAT);
	g_fwEvBought = CreateMultiForward("lsw_ev_bought", ET_IGNORE, FP_STRING, FP_CELL, FP_CELL, FP_CELL, FP_CELL, FP_ARRAY, FP_ARRAY, FP_FLOAT);

	load_offer();
	creatures_init();
}

/* the game's hooks: only when there's a custom weapon or item to run them for */
stock hook_game()
{
	for (new b = 0; b < sizeof BASES; b++)
	{
		new cls[24];
		formatex(cls, charsmax(cls), "weapon_%s", BASES[b][B_NAME]);
		RegisterHam(Ham_Weapon_PrimaryAttack, cls, "ham_attack");
		RegisterHam(Ham_Weapon_PrimaryAttack, cls, "ham_attack_post", 1);
		RegisterHam(Ham_Weapon_SecondaryAttack, cls, "ham_secondary");
		RegisterHam(Ham_Weapon_Reload, cls, "ham_reload");
		RegisterHam(Ham_Weapon_Reload, cls, "ham_reload_post", 1);
		RegisterHam(Ham_Item_PostFrame, cls, "ham_postframe");
		RegisterHam(Ham_Item_PostFrame, cls, "ham_postframe_post", 1);
		RegisterHam(Ham_Item_Deploy, cls, "ham_deploy_post", 1);
		RegisterHam(Ham_Item_AttachToPlayer, cls, "ham_attach_post", 1);
		RegisterHam(Ham_CS_Item_GetMaxSpeed, cls, "ham_maxspeed_post", 1);
		RegisterHam(Ham_Weapon_WeaponIdle, cls, "ham_idle");
	}
	/* the base's bullets, while its PrimaryAttack runs for a custom weapon */
	RegisterHamPlayer(Ham_TraceAttack, "ham_trace");
	new const OTHERS[][] = { "worldspawn", "func_breakable", "func_wall", "func_door", "func_door_rotating", "func_pushable",
		"hostage_entity", "info_target", "monster_scientist", "func_vehicle", "func_tank" };
	for (new i = 0; i < sizeof OTHERS; i++)
		RegisterHam(Ham_TraceAttack, OTHERS[i], "ham_trace");
	/* (a game without our brain has none: hooking them there would end plugin_init) */
	if (get_cvar_pointer("ls_creature_ver"))
		RegisterHam(Ham_TraceAttack, "ls_creature", "ham_trace");
	RegisterHamPlayer(Ham_Killed, "ham_killed");
	RegisterHamPlayer(Ham_Spawn, "ham_spawn_post", 1);
	RegisterHamPlayer(Ham_RemovePlayerItem, "ham_remove_item_post", 1);
	RegisterHamPlayer(Ham_TakeDamage, "ham_takedamage");
	/* (Ham_Item_PreFrame: ResetMaxSpeed's slot 69 under the one id every plugin we ship uses for it - scripts/check-ham-slots.py) */
	RegisterHamPlayer(Ham_Item_PreFrame, "ham_resetspeed_post", 1);

	register_forward(FM_UpdateClientData, "fm_clientdata_post", 1);
	register_forward(FM_PlaybackEvent, "fm_playback");
	register_forward(FM_CmdStart, "fm_cmdstart");
	register_forward(FM_SetModel, "fm_setmodel");
	register_forward(FM_Think, "fm_think");
	register_message(g_msgWeaponList, "msg_weaponlist");
}

public plugin_cfg()
{
	/* the bots' brain learns every weapon (docs/WEAPONS.md §4) */
	g_brain = get_cvar_pointer("ls_weapon_ver") != 0;
	tell_brain();
}

/* ======================================================================================== */
/* ---- reading the files ---- */

stock read_mode_id()
{
	new path[128];
	get_localinfo("amxx_datadir", path, charsmax(path));
	if (!path[0])
		copy(path, charsmax(path), "addons/amxmodx/data");
	add(path, charsmax(path), "/gamemodes/current.txt");
	g_modeId[0] = 0;
	new f = fopen(path, "rt");
	if (!f)
		return;
	fgets(f, g_modeId, charsmax(g_modeId));
	fclose(f);
	trim(g_modeId);
	strtolower(g_modeId);
}

stock config_path(out[], len, const file[])
{
	get_localinfo("amxx_configsdir", out, len);
	if (!out[0])
		copy(out, len, "addons/amxmodx/configs");
	format(out, len, "%s/gamemodes/%s", out, file);
}

/* (a file full of mistakes: the first 20 are logged) */
new g_badSaid;

/* cuts a line at ; # or // (a value never holds them) */
stock cut_comment(line[])
{
	/* (Notepad's UTF-8 mark at the start of a file) */
	if ((line[0] & 0xFF) == 0xEF && (line[1] & 0xFF) == 0xBB && (line[2] & 0xFF) == 0xBF)
		line[0] = line[1] = line[2] = ' ';
	for (new i = 0; line[i]; i++)
	{
		if (line[i] == ';' || line[i] == '#' || (line[i] == '/' && line[i + 1] == '/'))
		{
			line[i] = 0;
			break;
		}
	}
	trim(line);
}

stock word_index(const value[], const words[][], n, keep)
{
	for (new i = 0; i < n; i++)
		if (equali(value, words[i]))
			return i;
	return keep;
}

/* (a "nan" typed in by hand is no number: it takes the low end, never freezes a timer) */
stock Float:clampf(Float:v, Float:lo, Float:hi)
	return v != v ? lo : (v < lo ? lo : (v > hi ? hi : v));

stock base_by_name(const n[])
{
	new s[24];
	copy(s, charsmax(s), n);
	if (equali(s, "weapon_", 7))
		copy(s, charsmax(s), n[7]);
	for (new b = 0; b < sizeof BASES; b++)
		if (equali(s, BASES[b][B_NAME]))
			return b;
	return -1;
}

stock base_by_csw(csw)
{
	for (new b = 0; b < sizeof BASES; b++)
		if (BASES[b][B_ID] == csw)
			return b;
	return -1;
}

stock defaults(w, const name[])
{
	copy(g_name[w], charsmax(g_name[]), name);
	copy(g_disp[w], charsmax(g_disp[]), name);
	copy(g_baseWord[w], charsmax(g_baseWord[]), "auto");
	g_class[w] = CL_RIFLE;
	g_vmodel[w][0] = g_pmodel[w][0] = g_wmodel[w][0] = 0;
	g_nSndFire[w] = 0;
	g_sndReload[w][0] = 0;
	g_damage[w] = 30.0;
	g_head[w] = 4.0;
	g_rangeMod[w] = 0.97;
	g_range[w] = 8192.0;
	g_clip[w] = 30;
	g_reserve[w] = 90;
	g_rate[w] = 0.1;
	g_reload[w] = 2.5;
	g_recoil[w] = 1.0;
	g_spread[w] = SP_CONE;
	g_spreadDeg[w] = 1.5;
	g_pellets[w] = 1;
	g_nPat[w] = 0;
	g_mode[w] = MODE_AUTO;
	g_burst[w] = 3;
	g_proj[w] = PJ_NONE;
	g_projSpeed[w] = 2000.0;
	g_projGrav[w] = 0.0;
	g_projModel[w][0] = 0;
	g_fx[w] = FX_NONE;
	g_fxRadius[w] = 0.0;
	g_fxDamage[w] = 0.0;
	g_speed[w] = 0.0;
	g_zoom[w] = 0;
	g_cost[w] = 2500;
	g_ammoCost[w] = 60;
	g_team[w] = 0;
	g_modes[w][0] = 0;
	g_hud[w][0] = 0;
	for (new e = 0; e < FXE_COUNT; e++)
		g_fxn[FXI(w, e)] = 0;
	for (new t = 0; t < TRG_COUNT; t++)
		g_bhn[BHI(w, t)] = 0;
	g_pAccel[w] = 0.0;
	g_pDrag[w] = 0.0;
	g_pBounces[w] = 0;
	g_pElastic[w] = 0.6;
	g_pFriction[w] = 0.2;
	g_pSticky[w] = STICK_NONE;
	g_pPierce[w] = 0;
	g_pLife[w] = 8.0;
	g_pFuse[w] = 0.0;
	g_pArm[w] = 0.0;
	g_pHoming[w] = 0.0;
	g_pHomeCone[w] = 60.0;
	g_pRetarget[w] = 0.0;
	g_pReturn[w] = 0.0;
	g_pOrbit[w] = 0.0;
	g_pOrbitSpeed[w] = 180.0;
	g_pSplitName[w][0] = 0;
	g_pSplit[w] = -1;
	g_pSplitCount[w] = 4;
	g_pSplitOn[w] = SPLIT_IMPACT;
	g_pSplitSpread[w] = 30.0;
	g_pSplitTime[w] = 1.0;
	g_pRemote[w] = 0;
	g_pSize[w] = 0.0;
	g_pSpin[w] = 0.0;
	g_pMax[w] = 0;
	g_pMine[w] = 0.0;
	g_ricochet[w] = 0;
	g_ricoAngle[w] = 30.0;
	g_pen[w] = 0.0;
	g_penKeep[w] = 0.6;
	g_chain[w] = 0;
	g_chainRange[w] = 300.0;
	g_chainKeep[w] = 0.7;
	g_beamHeal[w] = 0;
	g_coneArea[w] = 0.0;
	g_coneRange[w] = 300.0;
	g_ammoUse[w] = 1;
	g_altRate[w] = 0.5;
	g_timer[w] = 1.0;
	g_role[w] = ROLE_GUN;
	g_part[w] = false;
	g_kind[w] = KIND_WEAPON;
	g_itemHow[w] = ITEM_TOUCH;
	g_itemTime[w] = 0.0;
	g_itemStack[w] = 0;
	g_dmgMul[w] = 1.0;
	g_itemModel[w][0] = 0;
	g_sndUse[w][0] = 0;
	g_chargeTime[w] = 0.0;
	g_chargeMult[w] = 1.0;
}

stock set_key(w, const key[], const value[])
{
	if (equali(key, "name") || equali(key, "display"))
		copy(g_disp[w], charsmax(g_disp[]), value);
	else if (equali(key, "base"))
		copy(g_baseWord[w], charsmax(g_baseWord[]), value);
	else if (equali(key, "class"))
		g_class[w] = word_index(value, CLASS_WORDS, sizeof CLASS_WORDS, g_class[w]);
	else if (equali(key, "model_v"))
		copy(g_vmodel[w], charsmax(g_vmodel[]), value);
	else if (equali(key, "model_p"))
		copy(g_pmodel[w], charsmax(g_pmodel[]), value);
	else if (equali(key, "model_w"))
		copy(g_wmodel[w], charsmax(g_wmodel[]), value);
	else if (equali(key, "snd_fire"))
	{
		new a[64], b[64];
		parse(value, a, charsmax(a), b, charsmax(b));
		g_nSndFire[w] = 0;
		if (a[0])
			copy(g_sndFire[w][g_nSndFire[w]++], 63, a);
		if (b[0])
			copy(g_sndFire[w][g_nSndFire[w]++], 63, b);
	}
	else if (equali(key, "snd_reload"))
		copy(g_sndReload[w], charsmax(g_sndReload[]), value);
	else if (equali(key, "damage"))
		g_damage[w] = clampf(str_to_float(value), 0.0, 1000.0);
	else if (equali(key, "headshot"))
		g_head[w] = clampf(str_to_float(value), 1.0, 10.0);
	else if (equali(key, "range_mod"))
		g_rangeMod[w] = clampf(str_to_float(value), 0.5, 1.0);
	else if (equali(key, "range"))
		g_range[w] = clampf(str_to_float(value), 64.0, 8192.0);
	else if (equali(key, "clip"))
		g_clip[w] = clamp(str_to_num(value), 1, 250);
	else if (equali(key, "reserve"))
		g_reserve[w] = clamp(str_to_num(value), 0, 250);
	else if (equali(key, "rate"))
		g_rate[w] = clampf(str_to_float(value), 0.03, 5.0);
	else if (equali(key, "reload"))
		g_reload[w] = clampf(str_to_float(value), 0.2, 10.0);
	else if (equali(key, "recoil"))
		g_recoil[w] = clampf(str_to_float(value), 0.0, 5.0);
	else if (equali(key, "spread"))
		g_spread[w] = word_index(value, SPREAD_WORDS, sizeof SPREAD_WORDS, g_spread[w]);
	else if (equali(key, "spread_deg"))
		g_spreadDeg[w] = clampf(str_to_float(value), 0.0, 45.0);
	else if (equali(key, "pellets"))
		g_pellets[w] = clamp(str_to_num(value), 1, 20);
	else if (equali(key, "pattern"))
	{
		/* "yaw pitch, yaw pitch, ..." in degrees */
		new rest[256], pair[32], y[12], p[12];
		copy(rest, charsmax(rest), value);
		g_nPat[w] = 0;
		while (rest[0] && g_nPat[w] < MAX_PAT)
		{
			strtok(rest, pair, charsmax(pair), rest, charsmax(rest), ',');
			trim(pair);
			if (!pair[0])
				continue;
			parse(pair, y, charsmax(y), p, charsmax(p));
			g_pat[w][g_nPat[w]][0] = clampf(str_to_float(y), -45.0, 45.0);
			g_pat[w][g_nPat[w]][1] = clampf(str_to_float(p), -45.0, 45.0);
			g_nPat[w]++;
		}
	}
	else if (equali(key, "fire_mode"))
		g_mode[w] = word_index(value, MODE_WORDS, sizeof MODE_WORDS, g_mode[w]);
	else if (equali(key, "burst"))
		g_burst[w] = clamp(str_to_num(value), 2, 10);
	else if (equali(key, "projectile"))
		g_proj[w] = word_index(value, PROJ_WORDS, sizeof PROJ_WORDS, g_proj[w]);
	else if (equali(key, "proj_speed"))
		g_projSpeed[w] = clampf(str_to_float(value), 100.0, 6000.0);
	else if (equali(key, "proj_gravity"))
		g_projGrav[w] = clampf(str_to_float(value), 0.0, 2.0);
	else if (equali(key, "proj_model"))
		copy(g_projModel[w], charsmax(g_projModel[]), value);
	else if (equali(key, "effect"))
		g_fx[w] = word_index(value, FX_WORDS, sizeof FX_WORDS, g_fx[w]);
	else if (equali(key, "effect_radius"))
		g_fxRadius[w] = clampf(str_to_float(value), 0.0, 1000.0);
	else if (equali(key, "effect_damage"))
		g_fxDamage[w] = clampf(str_to_float(value), 0.0, 1000.0);
	else if (equali(key, "speed"))
		g_speed[w] = clampf(str_to_float(value), 0.0, 400.0);
	else if (equali(key, "zoom"))
		g_zoom[w] = clamp(str_to_num(value), 0, 2);
	else if (equali(key, "cost"))
		g_cost[w] = clamp(str_to_num(value), 0, 16000);
	else if (equali(key, "ammo_cost"))
		g_ammoCost[w] = clamp(str_to_num(value), 0, 16000);
	else if (equali(key, "team"))
		g_team[w] = equali(value, "t") ? 1 : (equali(value, "ct") ? 2 : 0);
	else if (equali(key, "modes"))
		copy(g_modes[w], charsmax(g_modes[]), value);
	else if (equali(key, "hud"))
		copy(g_hud[w], charsmax(g_hud[]), value);
	else
		set_key_more(w, key, value);
}

/* the creative layer's keys (docs/WEAPONS.md §7): effects, physics, hitscan, behaviors, items */
stock set_key_more(w, const key[], const value[])
{
	new Float:f = str_to_float(value), n = str_to_num(value);
	if (equali(key, "fx_", 3))
	{
		for (new e = 0; e < FXE_COUNT; e++)
			if (equali(key[3], FXE_WORDS[e]))
				g_fxn[FXI(w, e)] = lsfx_parse(value, g_fxl[FXI(w, e)], FX_PER);
	}
	else if (equali(key, "on_", 3))
	{
		for (new t = 0; t < TRG_COUNT; t++)
			if (equali(key[3], TRG_WORDS[t]))
			{
				new i = BHI(w, t);
				g_bhn[i] = lsab_parse(value, g_bh[i], LSAB_PER);
				/* a charge on the trigger: the shot waits for the release */
				for (new k = 0; k < g_bhn[i]; k++)
					if (g_bh[i][k][LSAB_KIND] == LSAB_CHARGE && t == TRG_PRIMARY)
					{
						g_chargeTime[w] = floatclamp(g_bh[i][k][LSAB_A], 0.1, 10.0);
						g_chargeMult[w] = floatclamp(g_bh[i][k][LSAB_B], 1.0, 20.0);
					}
			}
	}
	else if (equali(key, "proj_accel"))
		g_pAccel[w] = clampf(f, -5000.0, 5000.0);
	else if (equali(key, "proj_drag"))
		g_pDrag[w] = clampf(f, 0.0, 10.0);
	else if (equali(key, "proj_bounces"))
		g_pBounces[w] = clamp(n, 0, 20);
	else if (equali(key, "proj_elastic"))
		g_pElastic[w] = clampf(f, 0.0, 1.5);
	else if (equali(key, "proj_friction"))
		g_pFriction[w] = clampf(f, 0.0, 1.0);
	else if (equali(key, "proj_sticky"))
		g_pSticky[w] = word_index(value, STICK_WORDS, sizeof STICK_WORDS, g_pSticky[w]);
	else if (equali(key, "proj_pierce"))
		g_pPierce[w] = clamp(n, 0, 10);
	else if (equali(key, "proj_life"))
		g_pLife[w] = clampf(f, 0.1, 120.0);
	else if (equali(key, "proj_fuse"))
		g_pFuse[w] = clampf(f, 0.0, 60.0);
	else if (equali(key, "proj_arm"))
		g_pArm[w] = clampf(f, 0.0, 10.0);
	else if (equali(key, "proj_homing"))
		g_pHoming[w] = clampf(f, 0.0, 20.0);
	else if (equali(key, "proj_home_cone"))
		g_pHomeCone[w] = clampf(f, 5.0, 180.0);
	else if (equali(key, "proj_retarget"))
		g_pRetarget[w] = clampf(f, 0.0, 10.0);
	else if (equali(key, "proj_return"))
		g_pReturn[w] = clampf(f, 0.0, 10.0);
	else if (equali(key, "proj_orbit"))
		g_pOrbit[w] = clampf(f, 0.0, 400.0);
	else if (equali(key, "proj_orbit_speed"))
		g_pOrbitSpeed[w] = clampf(f, -1080.0, 1080.0);
	else if (equali(key, "proj_split"))
	{
		copy(g_pSplitName[w], charsmax(g_pSplitName[]), value);
		strtolower(g_pSplitName[w]);
	}
	else if (equali(key, "proj_split_count"))
		g_pSplitCount[w] = clamp(n, 1, 8);
	else if (equali(key, "proj_split_on"))
		g_pSplitOn[w] = word_index(value, SPLIT_WORDS, sizeof SPLIT_WORDS, g_pSplitOn[w]);
	else if (equali(key, "proj_split_spread"))
		g_pSplitSpread[w] = clampf(f, 0.0, 180.0);
	else if (equali(key, "proj_split_time"))
		g_pSplitTime[w] = clampf(f, 0.05, 30.0);
	else if (equali(key, "proj_remote"))
		g_pRemote[w] = n ? 1 : 0;
	else if (equali(key, "proj_size"))
		g_pSize[w] = clampf(f, 0.0, 32.0);
	else if (equali(key, "proj_spin"))
		g_pSpin[w] = clampf(f, -1440.0, 1440.0);
	else if (equali(key, "proj_max"))
		g_pMax[w] = clamp(n, 0, 24);
	else if (equali(key, "proj_mine"))
		g_pMine[w] = clampf(f, 0.0, 500.0);
	else if (equali(key, "ricochet"))
		g_ricochet[w] = clamp(n, 0, 5);
	else if (equali(key, "ricochet_angle"))
		g_ricoAngle[w] = clampf(f, 1.0, 90.0);
	else if (equali(key, "penetrate"))
		g_pen[w] = clampf(f, 0.0, 64.0);
	else if (equali(key, "penetrate_keep"))
		g_penKeep[w] = clampf(f, 0.0, 1.0);
	else if (equali(key, "chain"))
		g_chain[w] = clamp(n, 0, 8);
	else if (equali(key, "chain_range"))
		g_chainRange[w] = clampf(f, 50.0, 1000.0);
	else if (equali(key, "chain_keep"))
		g_chainKeep[w] = clampf(f, 0.0, 1.0);
	else if (equali(key, "beam_heal"))
		g_beamHeal[w] = n ? 1 : 0;
	else if (equali(key, "cone_area"))
		g_coneArea[w] = clampf(f, 0.0, 90.0);
	else if (equali(key, "cone_range"))
		g_coneRange[w] = clampf(f, 50.0, 1000.0);
	else if (equali(key, "ammo_use"))
		g_ammoUse[w] = clamp(n, 0, 10);
	else if (equali(key, "alt_rate"))
		g_altRate[w] = clampf(f, 0.05, 10.0);
	else if (equali(key, "timer"))
		g_timer[w] = clampf(f, 0.1, 60.0);
	else if (equali(key, "role"))
		g_role[w] = word_index(value, ROLE_WORDS, sizeof ROLE_WORDS, g_role[w]);
	else if (equali(key, "part"))
		g_part[w] = n != 0;
	else if (equali(key, "kind"))
		g_kind[w] = word_index(value, KIND_WORDS, sizeof KIND_WORDS, g_kind[w]);
	else if (equali(key, "item_use"))
		g_itemHow[w] = word_index(value, ITEM_WORDS, sizeof ITEM_WORDS, g_itemHow[w]);
	else if (equali(key, "item_time"))
		g_itemTime[w] = clampf(f, 0.0, 600.0);
	else if (equali(key, "item_stack"))
	{
		/* restart, add or keep (the numbers 0-2 too) */
		static const STACK_WORDS[][] = { "restart", "add", "keep" };
		g_itemStack[w] = isdigit(value[0]) ? clamp(n, 0, 2) : word_index(value, STACK_WORDS, sizeof STACK_WORDS, g_itemStack[w]);
	}
	else if (equali(key, "damage_mult"))
		g_dmgMul[w] = clampf(f, 0.1, 10.0);
	else if (equali(key, "model_item"))
		copy(g_itemModel[w], charsmax(g_itemModel[]), value);
	else if (equali(key, "snd_use"))
		copy(g_sndUse[w], charsmax(g_sndUse[]), value);
}

/* The base a weapon stands on: the one written, or (auto) the stock weapon of its class and
   fire mode whose time between shots is closest to its own (docs/WEAPONS.md §3.3; the app's
   weapons.rs pick_base does the same, so the studio shows what the game will use). */
stock pick_base(w)
{
	new b = base_by_name(g_baseWord[w]);
	if (b >= 0)
		return b;
	new best = -1, Float:bestScore = 99999.0;
	for (new i = 0; i < sizeof BASES; i++)
	{
		if (BASES[i][B_ID] == CSW_ELITE)
			continue;
		new Float:score = floatabs(BASES[i][B_RATE] - g_rate[w]) / floatmax(g_rate[w], 0.05);
		if (BASES[i][B_CLASS] != g_class[w])
			score += 10.0;
		/* the fire mode decides how the base cycles: auto with auto, a pump with a pump, a bolt with a bolt */
		new m = g_mode[w] == MODE_BURST ? MODE_AUTO : g_mode[w];
		new bm = BASES[i][B_MODE];
		if (m != bm && !(m == MODE_SEMI && bm == MODE_AUTO && g_class[w] != CL_PISTOL))
			score += 3.0;
		/* a team's own rifle when the weapon is one side's */
		if (g_team[w] == 1 && (BASES[i][B_ID] == CSW_M4A1 || BASES[i][B_ID] == CSW_FAMAS || BASES[i][B_ID] == CSW_AUG))
			score += 0.5;
		if (g_team[w] == 2 && (BASES[i][B_ID] == CSW_AK47 || BASES[i][B_ID] == CSW_GALIL || BASES[i][B_ID] == CSW_SG552))
			score += 0.5;
		if (score < bestScore)
		{
			bestScore = score;
			best = i;
		}
	}
	return best < 0 ? 0 : best;
}

/* a line of a settings file; one too long for `line` (or for a value) is skipped whole, never read
   in two pieces (its tail would read as a line of its own), and logged */
stock bool:read_line(f, line[], len, const file[])
{
	if (!fgets(f, line, len))
		return false;
	new n = strlen(line);
	if (n >= len - 1 && line[n - 1] != '^n' && !feof(f))
	{
		new rest[128], m;
		while (fgets(f, rest, charsmax(rest)))
		{
			m = strlen(rest);
			if (m && rest[m - 1] == '^n')
				break;
		}
		if (g_badSaid++ < 20)
			log_amx("[weapons] %s: a line over %d characters skipped: %.40s...", file, len - 1, line);
		line[0] = 0;
	}
	return true;
}

stock load_weapons()
{
	new path[160];
	config_path(path, charsmax(path), "weapons.ini");
	g_n = 0;
	new f = fopen(path, "rt");
	if (!f)
		return;
	new line[512], key[32], value[400], cur = -1;
	while (!feof(f))
	{
		/* (nothing read: the end, or not a file at all) */
		if (!read_line(f, line, charsmax(line), "weapons.ini"))
			break;
		cut_comment(line);
		if (!line[0])
			continue;
		if (line[0] == '[')
		{
			new name[32];
			copyc(name, charsmax(name), line[1], ']');
			trim(name);
			strtolower(name);
			cur = -1;
			if (!valid_name(name))
			{
				if (g_badSaid++ < 20)
					log_amx("[weapons] [%s] skipped: names are a-z 0-9 _, 24 letters at most", name);
				continue;
			}
			for (new i = 0; i < g_n; i++)
				if (equal(g_name[i], name))
					cur = i;
			if (cur < 0 && g_n >= MAX_W)
			{
				if (g_badSaid++ < 20)
					log_amx("[weapons] [%s] skipped: %d weapons at most", name, MAX_W);
			}
			else if (cur < 0)
			{
				cur = g_n++;
				defaults(cur, name);
				formatex(g_lsfxFor, charsmax(g_lsfxFor), "weapon %s", name);
			}
			continue;
		}
		if (cur < 0)
			continue;
		new eq = contain(line, "=");
		if (eq <= 0)
			continue;
		copy(key, min(eq, charsmax(key)), line);
		trim(key);
		copy(value, charsmax(value), line[eq + 1]);
		trim(value);
		/* (a value cut short would be read as a shorter list: the key keeps its default instead) */
		if (strlen(line[eq + 1]) > charsmax(value))
		{
			if (g_badSaid++ < 20)
				log_amx("[weapons] [%s] %s: the value is over %d characters, so it's left out", g_name[cur], key, charsmax(value));
			continue;
		}
		set_key(cur, key, value);
	}
	fclose(f);
	for (new w = 0; w < g_n; w++)
	{
		g_base[w] = pick_base(w);
		if (g_speed[w] <= 0.0)
			g_speed[w] = BASES[g_base[w]][B_SPEED];
		if (g_spread[w] == SP_PATTERN)
			g_pellets[w] = max(g_nPat[w], 1);
	}
	/* a split's children: another weapon (a part), by name */
	for (new w = 0; w < g_n; w++)
	{
		g_pSplit[w] = -1;
		if (!g_pSplitName[w][0])
			continue;
		for (new c = 0; c < g_n; c++)
			if (c != w && equal(g_name[c], g_pSplitName[w]))
				g_pSplit[w] = c;
		if (g_pSplit[w] < 0)
			log_amx("[weapons] %s splits into %s, which isn't in weapons.ini: no split", g_name[w], g_pSplitName[w]);
		else if (g_proj[g_pSplit[w]] == PJ_NONE)
		{
			/* (children are projectiles: a hitscan part flies as a bolt) */
			g_proj[g_pSplit[w]] = PJ_BOLT;
		}
	}
}

/* creature types the weapons spawn: loaded with the map (the brain reads ls_creature_precache) */
stock precache_creatures()
{
	if (!get_cvar_pointer("ls_creature_precache"))
		return;
	new cur[256];
	get_cvar_string("ls_creature_precache", cur, charsmax(cur));
	if (equali(cur, "all"))
		return;
	new bool:changed = false;
	for (new w = 0; w < g_n; w++)
		for (new t = 0; t < TRG_COUNT; t++)
			for (new k = 0; k < g_bhn[BHI(w, t)]; k++)
			{
				if (g_bh[BHI(w, t)][k][LSAB_KIND] != LSAB_CREATURE || !g_bh[BHI(w, t)][k][LSAB_WORD][0])
					continue;
				new padded[280], pw[36];
				formatex(padded, charsmax(padded), " %s ", cur);
				formatex(pw, charsmax(pw), " %s ", g_bh[BHI(w, t)][k][LSAB_WORD]);
				if (containi(padded, pw) >= 0)
					continue;
				if (cur[0])
					add(cur, charsmax(cur), " ");
				add(cur, charsmax(cur), g_bh[BHI(w, t)][k][LSAB_WORD]);
				changed = true;
			}
	if (changed)
		set_cvar_string("ls_creature_precache", cur);
}

stock bool:valid_name(const n[])
{
	if (!n[0] || strlen(n) > 24)
		return false;
	for (new i = 0; n[i]; i++)
		if (!(('a' <= n[i] <= 'z') || ('0' <= n[i] <= '9') || n[i] == '_'))
			return false;
	return true;
}

/* a sound a weapon names: a safe sound/ path that's there, or one of the game's own on a dedicated
   server, precached (else false) */
stock bool:sound_ok(const p[])
{
	if (!p[0] || containi(p, "..") >= 0)
		return false;
	new full[80];
	formatex(full, charsmax(full), "sound/%s", p);
	/* a dedicated server has none of the game's own sounds (the players have them, in the game's
	   own files): one in the game's own folders is taken as one of those */
	if (!file_exists(full, true) && !(is_dedicated_server() && stock_sound(p)))
		return false;
	return lsfx_sound(p) > 0;
}

stock bool:stock_sound(const p[])
{
	static const DIRS[][] = { "agrunt/", "ambience/", "apache/", "aslave/", "barnacle/", "barney/", "boid/", "bullchicken/",
		"buttons/", "common/", "controller/", "debris/", "doors/", "events/", "fans/", "fvox/", "garg/", "gman/", "gonarch/",
		"hassault/", "headcrab/", "hgrunt/", "holo/", "hornet/", "hostage/", "houndeye/", "ichy/", "items/", "leech/", "misc/",
		"nihilanth/", "plats/", "player/", "radio/", "roach/", "scientist/", "squeek/", "tentacle/", "tride/", "turret/",
		"vox/", "weapons/", "x/", "zombie/" };
	new n = strlen(p);
	if (n < 5 || !equali(p[n - 4], ".wav"))
		return false;
	/* (straight in one of them: the game has no deeper folders there) */
	for (new i = 0; i < sizeof DIRS; i++)
	{
		new d = strlen(DIRS[i]);
		if (n > d && equali(p, DIRS[i], d) && contain(p[d], "/") < 0)
			return true;
	}
	return false;
}

stock bool:precache_file_model(const p[])
{
	if (!p[0] || containi(p, "..") >= 0)
		return false;
	if (!file_exists(p, true))
	{
		log_amx("[weapons] missing %s: the base's own is used", p);
		return false;
	}
	return lsfx_model(p) > 0;
}

/* the weapons another weapon's spawn behavior fires (spawn proj=<it>): they fly, so they need a model
   even with no projectile of their own */
stock mark_spawned()
{
	for (new w = 0; w < g_n; w++)
		g_spawned[w] = false;
	for (new w = 0; w < g_n; w++)
		for (new t = 0; t < TRG_COUNT; t++)
			for (new k = 0; k < g_bhn[BHI(w, t)]; k++)
			{
				if (g_bh[BHI(w, t)][k][LSAB_KIND] != LSAB_SPAWN)
					continue;
				new c = find_weapon(g_bh[BHI(w, t)][k][LSAB_WORD]);
				if (c >= 0)
					g_spawned[c] = true;
			}
}

stock precache_weapon(w)
{
	formatex(g_lsfxFor, charsmax(g_lsfxFor), "weapon %s (%s)", g_disp[w], g_name[w]);
	if (!precache_file_model(g_vmodel[w]))
		g_vmodel[w][0] = 0;
	if (!precache_file_model(g_pmodel[w]))
		g_pmodel[w][0] = 0;
	if (!precache_file_model(g_wmodel[w]))
		g_wmodel[w][0] = 0;
	if (g_itemModel[w][0] && !precache_file_model(g_itemModel[w]))
		g_itemModel[w][0] = 0;
	if (g_sndUse[w][0] && !sound_ok(g_sndUse[w]))
		g_sndUse[w][0] = 0;
	/* anything that can fly (its own projectile, a split, a part, another's spawn) has a model the
	   engine has: its own when it's there, else the stock rocket; nothing else is ever launched with one */
	if (g_proj[w] != PJ_NONE || g_pSplitName[w][0] || g_part[w] || g_spawned[w])
	{
		if (!(g_projModel[w][0] && precache_file_model(g_projModel[w])))
		{
			/* the stock rocket (every game has it) */
			/* (a server without Half-Life's: the grenade the game itself loads) */
			copy(g_projModel[w], charsmax(g_projModel[]), file_exists("models/rpgrocket.mdl", true) ? "models/rpgrocket.mdl" : "models/w_hegrenade.mdl");
			precache_model(g_projModel[w]);
		}
	}
	else
		g_projModel[w][0] = 0;
	/* (the fire sounds that load, kept together: a random pick never lands on an empty one) */
	new kept = 0;
	for (new i = 0; i < g_nSndFire[w]; i++)
	{
		if (!sound_ok(g_sndFire[w][i]))
			continue;
		if (kept != i)
			copy(g_sndFire[w][kept], 63, g_sndFire[w][i]);
		kept++;
	}
	g_nSndFire[w] = kept;
	if (g_sndReload[w][0] && !sound_ok(g_sndReload[w]))
		g_sndReload[w][0] = 0;
	/* the HUD entry: sprites/weapon_lsw_<name>.txt (the studio writes it) and its sheet */
	new txt[64];
	formatex(txt, charsmax(txt), "sprites/weapon_lsw_%s.txt", g_name[w]);
	g_hasHud[w] = file_exists(txt, true) != 0;
	if (g_hasHud[w])
	{
		precache_generic(txt);
		if (g_hud[w][0] && containi(g_hud[w], "..") < 0 && file_exists(g_hud[w], true))
			precache_generic(g_hud[w]);
	}
}

/* <mode>.weapons.ini: "<name> <price> <any|t|ct> <buy|spawn|off>". A weapon is on in the modes that
   list it and nowhere else: no list, none (as classes). A weapon's own modes= turns nothing on. */
stock load_offer()
{
	new path[160], file[48];
	formatex(file, charsmax(file), "%s.weapons.ini", g_modeId[0] ? g_modeId : "classic");
	config_path(path, charsmax(path), file);
	for (new w = 0; w < g_n; w++)
	{
		g_offer[w] = false;
		g_price[w] = g_cost[w];
		g_offerTeam[w] = g_team[w];
		g_give[w] = GIVE_BUY;
	}
	new f = fopen(path, "rt");
	if (f)
	{
		new line[256], name[32], price[16], team[8], give[8];
		while (!feof(f))
		{
			/* (nothing read: the end, or not a file at all) */
			if (!read_line(f, line, charsmax(line), file))
				break;
			cut_comment(line);
			if (!line[0])
				continue;
			price[0] = team[0] = give[0] = 0;
			parse(line, name, charsmax(name), price, charsmax(price), team, charsmax(team), give, charsmax(give));
			strtolower(name);
			new w = find_weapon(name);
			if (w < 0)
			{
				if (g_badSaid++ < 20)
					log_amx("[weapons] %s lists %s, which isn't in weapons.ini", file, name);
				continue;
			}
			g_offer[w] = !equali(give, "off");
			if (price[0] && !equal(price, "-"))
				g_price[w] = clamp(str_to_num(price), 0, 16000);
			if (team[0] && !equal(team, "-"))
				g_offerTeam[w] = equali(team, "t") ? 1 : (equali(team, "ct") ? 2 : 0);
			g_give[w] = equali(give, "spawn") ? GIVE_SPAWN : (equali(give, "off") ? GIVE_OFF : GIVE_BUY);
		}
		fclose(f);
	}
	/* a part (a split's child) is never sold or given */
	for (new w = 0; w < g_n; w++)
		if (g_part[w])
			g_offer[w] = false;
}

/* is word in a space or comma separated list */
stock bool:in_list(const list[], const word[])
{
	if (!word[0])
		return false;
	new rest[512], one[40];
	copy(rest, charsmax(rest), list);
	replace_all(rest, charsmax(rest), ",", " ");
	while (rest[0])
	{
		strtok(rest, one, charsmax(one), rest, charsmax(rest), ' ');
		trim(rest);
		if (one[0] && equali(one, word))
			return true;
	}
	return false;
}

stock find_weapon(const name[])
{
	new n[32];
	copy(n, charsmax(n), name);
	if (equali(n, "lsw:", 4))
		copy(n, charsmax(n), name[4]);
	else if (equali(n, "weapon_lsw_", 11))
		copy(n, charsmax(n), name[11]);
	for (new w = 0; w < g_n; w++)
		if (equali(g_name[w], n))
			return w;
	return -1;
}

/* ======================================================================================== */
/* ---- which weapon is it ---- */

stock custom_of(ent)
{
	if (ent <= 0 || !pev_valid(ent))
		return -1;
	new w = pev(ent, pev_impulse) - LSW_IMPULSE;
	return (0 <= w < g_n) ? w : -1;
}

stock active_item(id)
{
	if (!is_user_alive(id))
		return 0;
	return get_pdata_cbase(id, m_pActiveItem, XP);
}

stock in_hand(id)
	return custom_of(active_item(id));

/* the player's weapon entity of a CSW id */
stock weapon_ent(id, csw)
{
	new cls[24];
	get_weaponname(csw, cls, charsmax(cls));
	new e = -1;
	while ((e = engfunc(EngFunc_FindEntityByString, e, "classname", cls)) > 0)
		if (pev(e, pev_owner) == id)
			return e;
	return 0;
}

/* ======================================================================================== */
/* ---- the HUD entry (WeaponList) ---- */

stock send_weaponlist(id, b, w)
{
	if (!is_user_connected(id) || is_user_bot(id))
		return;
	new name[40];
	if (w >= 0 && g_hasHud[w])
		formatex(name, charsmax(name), "weapon_lsw_%s", g_name[w]);
	else
		formatex(name, charsmax(name), "weapon_%s", BASES[b][B_NAME]);
	message_begin(MSG_ONE, g_msgWeaponList, _, id);
	write_string(name);
	write_byte(BASES[b][B_AMMO]);
	write_byte(w >= 0 ? min(g_reserve[w], 254) : BASES[b][B_MAX]);
	write_byte(-1);
	write_byte(-1);
	write_byte(BASES[b][B_SLOT]);
	write_byte(BASES[b][B_POS]);
	write_byte(BASES[b][B_ID]);
	write_byte(0);
	message_end();
	if (w >= 0 && g_hasHud[w])
		g_remap[id] |= (1 << BASES[b][B_ID]);
	else
		g_remap[id] &= ~(1 << BASES[b][B_ID]);
}

/* the game resends its entries after a full update: ours stays ours */
public msg_weaponlist(msgid, dest, id)
{
	if (!(1 <= id <= MaxClients))
		return PLUGIN_CONTINUE;
	new csw = get_msg_arg_int(8);
	if (!(0 < csw < 32))
		return PLUGIN_CONTINUE;
	new e = weapon_ent(id, csw), w = custom_of(e);
	if (w >= 0 && g_hasHud[w])
	{
		new name[40];
		formatex(name, charsmax(name), "weapon_lsw_%s", g_name[w]);
		set_msg_arg_string(1, name);
		set_msg_arg_int(3, ARG_BYTE, min(g_reserve[w], 254));
	}
	return PLUGIN_CONTINUE;
}

/* picking an entry on the HUD: the base weapon */
public cmd_select(id)
{
	new cmd[40];
	read_argv(0, cmd, charsmax(cmd));
	new w = find_weapon(cmd);
	if (w >= 0 && is_user_alive(id))
	{
		new cls[24];
		formatex(cls, charsmax(cls), "weapon_%s", BASES[g_base[w]][B_NAME]);
		engclient_cmd(id, cls);
	}
	return PLUGIN_HANDLED;
}

/* ======================================================================================== */
/* ---- giving, taking ---- */

stock drop_slot(id, slot)
{
	new weapons[32], num;
	get_user_weapons(id, weapons, num);
	for (new i = 0; i < num; i++)
	{
		new b = base_by_csw(weapons[i]);
		if (b >= 0 && BASES[b][B_SLOT] == slot)
		{
			new cls[24];
			get_weaponname(weapons[i], cls, charsmax(cls));
			engclient_cmd(id, "drop", cls);
		}
	}
}

/* the weapon (CSW_) carried in that slot, 0 for none */
stock slot_weapon(id, slot)
{
	new weapons[32], num;
	get_user_weapons(id, weapons, num);
	for (new i = 0; i < num; i++)
	{
		new b = base_by_csw(weapons[i]);
		if (b >= 0 && BASES[b][B_SLOT] == slot)
			return weapons[i];
	}
	return 0;
}

stock give_weapon(id, w, bool:strip = false)
{
	if (!is_user_alive(id) || !(0 <= w < g_n))
		return 0;
	if (g_part[w])
		return 0;
	if (g_kind[w] == KIND_ITEM)
		return give_item_w(id, w);
	new b = g_base[w];
	/* (a mode that hands weapons out itself, Gun Game: the slot's weapon is taken, not dropped) */
	if (strip)
		strip_slot(id, BASES[b][B_SLOT]);
	else
		drop_slot(id, BASES[b][B_SLOT]);
	/* a weapon of this base still carried (a drop refused): taken */
	new old = weapon_ent(id, BASES[b][B_ID]);
	if (old)
		strip_one(id, old);
	new cls[24];
	formatex(cls, charsmax(cls), "weapon_%s", BASES[b][B_NAME]);
	new ent = give_item(id, cls);
	if (ent <= 0 || !pev_valid(ent))
		ent = weapon_ent(id, BASES[b][B_ID]);
	if (ent <= 0)
		return 0;
	set_pev(ent, pev_impulse, LSW_IMPULSE + w);
	set_pdata_int(ent, m_iClip, g_clip[w], XW);
	cs_set_user_bpammo(id, BASES[b][B_ID], g_reserve[w]);
	send_weaponlist(id, b, w);
	engclient_cmd(id, cls);
	/* (the weapon was already out before the mark: dress it now) */
	if (get_pdata_cbase(id, m_pActiveItem, XP) == ent)
		dress(id, ent, w);
	return ent;
}

stock strip_slot(id, slot)
{
	new weapons[32], num;
	get_user_weapons(id, weapons, num);
	for (new i = 0; i < num; i++)
	{
		new b = base_by_csw(weapons[i]);
		if (b >= 0 && BASES[b][B_SLOT] == slot)
		{
			new e = weapon_ent(id, weapons[i]);
			if (e)
				strip_one(id, e);
		}
	}
}

stock strip_one(id, ent)
{
	new cls[24];
	pev(ent, pev_classname, cls, charsmax(cls));
	ExecuteHamB(Ham_Weapon_RetireWeapon, ent);
	if (ExecuteHamB(Ham_RemovePlayerItem, id, ent))
	{
		user_has_weapon(id, get_pdata_int(ent, m_iId, XW), 0);
		ExecuteHamB(Ham_Item_Kill, ent);
	}
}

public ham_attach_post(ent, id)
{
	new w = custom_of(ent);
	new b = base_by_csw(get_pdata_int(ent, m_iId, XW));
	if (b < 0 || !(1 <= id <= MaxClients))
		return HAM_IGNORED;
	/* a stock weapon of a base whose entry is ours, or a custom one picked up */
	if (w >= 0 || (g_remap[id] & (1 << BASES[b][B_ID])))
		send_weaponlist(id, b, w);
	return HAM_IGNORED;
}

public ham_remove_item_post(id, ent)
{
	if (custom_of(ent) < 0 || !(1 <= id <= MaxClients))
		return HAM_IGNORED;
	new b = base_by_csw(get_pdata_int(ent, m_iId, XW));
	if (b >= 0)
		send_weaponlist(id, b, -1);
	return HAM_IGNORED;
}

/* ======================================================================================== */
/* ---- in hand: models, speed, animations ---- */

stock send_anim(id, anim)
{
	set_pev(id, pev_weaponanim, anim);
	if (is_user_bot(id))
		return;
	message_begin(MSG_ONE, SVC_WEAPONANIM, _, id);
	write_byte(anim);
	write_byte(pev(id, pev_body));
	message_end();
}

stock base_anim(ent, b, what)
{
	/* the silencer variants of the m4a1 and usp */
	new st = get_pdata_int(ent, m_iWeaponState, XW);
	if (BASES[b][B_ID] == CSW_M4A1 && (st & WPNSTATE_M4A1_SILENCED))
		return what == B_DRAW ? 5 : (what == B_RELOAD ? 4 : (what == B_SHOOT ? 1 : 0));
	if (BASES[b][B_ID] == CSW_USP && (st & WPNSTATE_USP_SILENCED))
		return what == B_DRAW ? 6 : (what == B_RELOAD ? 5 : (what == B_SHOOT ? 1 : 0));
	return BASES[b][what];
}

stock dress(id, ent, w)
{
	if (g_vmodel[w][0])
		set_pev(id, pev_viewmodel2, g_vmodel[w]);
	if (g_pmodel[w][0])
		set_pev(id, pev_weaponmodel2, g_pmodel[w]);
	send_anim(id, base_anim(ent, g_base[w], B_DRAW));
	/* (Game Mode Studio's On Weapon Equip) */
	if (g_fwEvEquip > 0)
	{
		new r, Float:o[3], Float:none[3];
		pev(id, pev_origin, o);
		ExecuteForward(g_fwEvEquip, r, g_name[w], w, id, 0, ent, PrepareArray(_:o, 3), PrepareArray(_:none, 3), 0.0);
	}
}

public ham_deploy_post(ent)
{
	new w = custom_of(ent);
	if (w < 0)
		return HAM_IGNORED;
	new id = get_pdata_cbase(ent, m_pPlayer, XW);
	if (!is_user_alive(id))
		return HAM_IGNORED;
	dress(id, ent, w);
	g_burstLeft[id] = 0;
	/* (a charge started on the weapon put away stays with it: this one starts its own) */
	g_charging[id] = false;
	return HAM_IGNORED;
}

public ham_maxspeed_post(ent)
{
	new w = custom_of(ent);
	if (w < 0)
		return HAM_IGNORED;
	SetHamReturnFloat(g_speed[w]);
	return HAM_SUPERCEDE;
}

/* the client's own weapon prediction off while a custom weapon is in hand: it would play the
   base's shots; the server plays ours (a ping's wait online, none for a Play host) */
public fm_clientdata_post(id, sendweapons, cd)
{
	if (!(1 <= id <= MaxClients) || !is_user_alive(id) || in_hand(id) < 0)
		return FMRES_IGNORED;
	set_cd(cd, CD_flNextAttack, get_gametime() + 0.001);
	return FMRES_HANDLED;
}

/* the base's shot event (its sound and shells for everyone else): dropped, ours plays */
public fm_playback(flags, invoker, eventid)
{
	if (1 <= invoker <= MaxClients && g_inBase[invoker])
		return FMRES_SUPERCEDE;
	return FMRES_IGNORED;
}

/* the base's idle animations would show the base's own model's sequences: ours stay calm */
public ham_idle(ent)
{
	new w = custom_of(ent);
	if (w < 0)
		return HAM_IGNORED;
	/* (a shotgun being loaded goes on from here, then pumps) */
	new b = g_base[w];
	if (BASES[b][B_CLASS] == CL_SHOTGUN && get_pdata_int(ent, m_fInSpecialReload, XW))
	{
		new id = get_pdata_cbase(ent, m_pPlayer, XW);
		if (!is_user_alive(id) || get_pdata_float(ent, m_flTimeWeaponIdle, XW) > 0.0)
			return HAM_SUPERCEDE;
		if (get_pdata_int(ent, m_iClip, XW) < g_clip[w] && cs_get_user_bpammo(id, BASES[b][B_ID]) > 0)
		{
			load_shells(id, ent, w);
			return HAM_SUPERCEDE;
		}
		set_pdata_int(ent, m_fInSpecialReload, 0, XW);
		send_anim(id, 4);
	}
	set_pdata_float(ent, m_flTimeWeaponIdle, 20.0, XW);
	return HAM_SUPERCEDE;
}

/* the trigger: semi, pump and bolt wait for it to come up; a burst keeps going by itself */
public fm_cmdstart(id, uc, seed)
{
	if (!(1 <= id <= MaxClients) || !is_user_alive(id))
		return FMRES_IGNORED;
	new buttons = get_uc(uc, UC_Buttons);
	/* (double jumps and wall climbs from items and weapons) */
	lsab_cmd(id, buttons);
	if (!(buttons & IN_ATTACK))
		g_held[id] = false;
	if (g_burstLeft[id] > 0)
	{
		if (in_hand(id) < 0)
			g_burstLeft[id] = 0;
		else
		{
			set_uc(uc, UC_Buttons, buttons | IN_ATTACK);
			return FMRES_HANDLED;
		}
	}
	return FMRES_IGNORED;
}

/* ======================================================================================== */
/* ---- firing ---- */

public ham_attack(ent)
{
	new w = custom_of(ent);
	if (w < 0)
		return HAM_IGNORED;
	new id = get_pdata_cbase(ent, m_pPlayer, XW);
	if (!is_user_alive(id))
		return HAM_IGNORED;
	new clip = get_pdata_int(ent, m_iClip, XW);
	if (clip <= 0)
	{
		g_burstLeft[id] = 0;
		return HAM_IGNORED;
	}
	/* (bots hold the trigger down: the rate alone paces them until the brain taps) */
	if (g_burstLeft[id] <= 0 && g_held[id] && g_mode[w] != MODE_AUTO && !is_user_bot(id) && !g_chargeGo[id])
		return HAM_SUPERCEDE;
	/* a charged shot: holding the trigger charges it, letting go fires (server_frame) */
	if (g_chargeTime[w] > 0.0 && !g_chargeGo[id])
	{
		if (!g_charging[id])
		{
			g_charging[id] = true;
			g_chargeAt[id] = get_gametime();
		}
		return HAM_SUPERCEDE;
	}
	/* pistols count shots to stay semi: an automatic one doesn't */
	if (g_mode[w] == MODE_AUTO || g_burstLeft[id] > 0)
		set_pdata_int(ent, m_iShotsFired, 0, XW);
	g_inBase[id] = true;
	g_clipBefore[id] = clip;
	pev(id, pev_punchangle, g_punchBefore[id]);
	return HAM_IGNORED;
}

public ham_attack_post(ent)
{
	new w = custom_of(ent);
	if (w < 0)
		return HAM_IGNORED;
	new id = get_pdata_cbase(ent, m_pPlayer, XW);
	if (!(1 <= id <= MaxClients) || !g_inBase[id])
		return HAM_IGNORED;
	g_inBase[id] = false;
	new clip = get_pdata_int(ent, m_iClip, XW);
	if (clip >= g_clipBefore[id])
		return HAM_IGNORED;
	/* our rounds per shot, whatever the base takes (the elite, a burst famas); 0: it never runs out */
	set_pdata_int(ent, m_iClip, max(g_clipBefore[id] - g_ammoUse[w], 0), XW);

	/* recoil: the base's kick, scaled */
	new Float:p[3];
	pev(id, pev_punchangle, p);
	for (new i = 0; i < 3; i++)
		p[i] = g_punchBefore[id][i] + (p[i] - g_punchBefore[id][i]) * g_recoil[w];
	set_pev(id, pev_punchangle, p);

	if (get_pcvar_num(g_cDebug))
		log_amx("[weapons] shot %s by %d t %.3f clip %d ammo %d", g_name[w], id, get_gametime(), max(g_clipBefore[id] - g_ammoUse[w], 0), cs_get_user_bpammo(id, BASES[g_base[w]][B_ID]));
	fire(id, ent, w);

	/* the timing */
	new Float:next = g_rate[w];
	if (g_mode[w] == MODE_BURST)
	{
		if (g_burstLeft[id] <= 0)
			g_burstLeft[id] = g_burst[w] - 1;
		else
			g_burstLeft[id]--;
		if (g_burstLeft[id] <= 0 || get_pdata_int(ent, m_iClip, XW) <= 0)
		{
			g_burstLeft[id] = 0;
			next = floatmax(g_rate[w] * 3.0, 0.25);
		}
	}
	/* a held trigger: shots keep to the schedule (a frame late now is a frame sooner next) */
	new Float:now = get_gametime(), Float:late = now - g_due[id];
	if (0.0 <= late < 0.05)
		next -= late;
	g_due[id] = now + next;
	set_pdata_float(ent, m_flNextPrimaryAttack, next, XW);
	set_pdata_float(ent, m_flNextSecondaryAttack, next, XW);
	set_pdata_float(ent, m_flTimeWeaponIdle, next + 1.0, XW);
	if (g_mode[w] != MODE_AUTO)
		g_held[id] = true;

	/* bolt: a scoped shot comes out of the scope */
	if (g_mode[w] == MODE_BOLT && g_zoom[w] && cs_get_user_zoom(id) != CS_SET_NO_ZOOM)
		cs_set_user_zoom(id, CS_RESET_ZOOM, 1);

	new r;
	ExecuteForward(g_fwFire, r, id, w);
	return HAM_IGNORED;
}

/* the base's own bullets while its PrimaryAttack runs: dropped */
public ham_trace(victim, attacker, Float:damage, Float:dir[3], tr, bits)
{
	if (1 <= attacker <= MaxClients && g_inBase[attacker])
		return HAM_SUPERCEDE;
	return HAM_IGNORED;
}

stock Float:spread_now(id, w)
{
	if (g_spread[w] == SP_LASER)
		return 0.0;
	new Float:s = g_spreadDeg[w];
	new flags = pev(id, pev_flags);
	new Float:v[3];
	pev(id, pev_velocity, v);
	v[2] = 0.0;
	if (!(flags & FL_ONGROUND))
		s *= 3.0;
	else if (vector_length(v) > 140.0)
		s *= 1.6;
	else if (flags & FL_DUCKING)
		s *= 0.8;
	/* a scoped sniper is exact */
	if (g_zoom[w] && cs_get_user_zoom(id) != CS_SET_NO_ZOOM)
		s *= 0.2;
	return s;
}

/* one pellet's direction: the aim turned by yaw/pitch degrees */
stock aim_dir(id, Float:yaw, Float:pitch, Float:out[3])
{
	new Float:ang[3], Float:punch[3], Float:fwd[3], Float:right[3], Float:up[3];
	pev(id, pev_v_angle, ang);
	pev(id, pev_punchangle, punch);
	for (new i = 0; i < 3; i++)
		ang[i] += punch[i];
	engfunc(EngFunc_MakeVectors, ang);
	global_get(glb_v_forward, fwd);
	global_get(glb_v_right, right);
	global_get(glb_v_up, up);
	new Float:ty = floattan(yaw, degrees), Float:tp = floattan(pitch, degrees);
	for (new i = 0; i < 3; i++)
		out[i] = fwd[i] + right[i] * ty + up[i] * tp;
	new Float:len = vector_length(out);
	for (new i = 0; i < 3; i++)
		out[i] /= len;
}

stock fire(id, ent, w)
{
	new b = g_base[w];
	/* the shot's animation and sound (the client doesn't play them itself: prediction is off) */
	send_anim(id, base_anim(ent, b, B_SHOOT) + random(max(BASES[b][B_SHOOTS], 1)));
	if (g_nSndFire[w] > 0 && g_sndFire[w][0][0])
		emit_sound(id, CHAN_WEAPON, g_sndFire[w][random(g_nSndFire[w])], VOL_NORM, ATTN_NORM, 0, 94 + random(15));
	else
		play_base_sound(id, b);

	new Float:src[3], Float:ofs[3];
	pev(id, pev_origin, src);
	pev(id, pev_view_ofs, ofs);
	for (new i = 0; i < 3; i++)
		src[i] += ofs[i];

	/* the muzzle's effects, a little in front of the eye */
	/* (a chain weapon keeps half its second for the links) */
	lsfx_shot(id, g_chain[w] > 0 ? 30 : 0);
	new Float:aim[3], Float:muzzle[3], Float:none[3];
	aim_dir(id, 0.0, 0.0, aim);
	for (new i = 0; i < 3; i++)
		muzzle[i] = src[i] + aim[i] * 20.0;
	play_fx(w, FXE_FIRE, muzzle, muzzle, id, id, 0, aim);

	/* a flamethrower: everyone in the cone, no bullets */
	if (g_coneArea[w] > 0.0)
	{
		cone_attack(id, w, src, aim);
		trigger(w, TRG_PRIMARY, id, 0, 0, muzzle, aim);
		#pragma unused none
		return;
	}

	new n = g_spread[w] == SP_PATTERN ? max(g_nPat[w], 1) : g_pellets[w];
	new Float:s = spread_now(id, w);
	for (new k = 0; k < n; k++)
	{
		new Float:yaw, Float:pitch;
		if (g_spread[w] == SP_PATTERN && g_nPat[w] > 0)
		{
			/* the pattern, opened up a little when moving or in the air */
			new Float:scale = g_spreadDeg[w] > 0.0 ? s / g_spreadDeg[w] : 1.0;
			yaw = g_pat[w][k][0] * scale;
			pitch = g_pat[w][k][1] * scale;
		}
		else if (s > 0.0)
		{
			/* even over the cone's area */
			new Float:r = s * floatsqroot(random_float(0.0, 1.0));
			new Float:a = random_float(0.0, 360.0);
			yaw = r * floatcos(a, degrees);
			pitch = r * floatsin(a, degrees);
		}
		new Float:dir[3];
		aim_dir(id, yaw, pitch, dir);
		if (g_proj[w] != PJ_NONE)
			launch(id, w, src, dir);
		else
			bullet(id, ent, w, src, dir, yaw, pitch);
	}
	trigger(w, TRG_PRIMARY, id, 0, 0, muzzle, aim);
}

/* a base sound for a weapon without its own (weapons/<base>-1.wav) */
stock play_base_sound(id, b)
{
	static const SND[][] = { "weapons/ak47-1.wav", "weapons/m4a1_unsil-1.wav", "weapons/galil-1.wav", "weapons/famas-1.wav",
		"weapons/aug-1.wav", "weapons/sg552-1.wav", "weapons/mp5-1.wav", "weapons/p90-1.wav", "weapons/ump45-1.wav",
		"weapons/mac10-1.wav", "weapons/tmp-1.wav", "weapons/m249-1.wav", "weapons/m3-1.wav", "weapons/xm1014-1.wav",
		"weapons/awp1.wav", "weapons/scout_fire-1.wav", "weapons/g3sg1-1.wav", "weapons/sg550-1.wav", "weapons/deagle-1.wav",
		"weapons/usp_unsil-1.wav", "weapons/glock18-1.wav", "weapons/p228-1.wav", "weapons/fiveseven-1.wav", "weapons/elite_fire.wav" };
	if (0 <= b < sizeof SND)
		emit_sound(id, CHAN_WEAPON, SND[b], VOL_NORM, ATTN_NORM, 0, 94 + random(15));
}

stock Float:hit_mult(w, group)
{
	switch (group)
	{
		case HIT_HEAD: return g_head[w];
		case HIT_STOMACH: return 1.25;
		case HIT_LEFTLEG, HIT_RIGHTLEG: return 0.75;
	}
	return 1.0;
}

/* a cone of fire: every one that takes damage within the angle and range, seen from the eye */
stock cone_attack(id, w, const Float:src[3], const Float:aim[3])
{
	/* the flame itself first: the trail effects along the aim */
	new Float:end[3];
	for (new i = 0; i < 3; i++)
		end[i] = src[i] + aim[i] * g_coneRange[w];
	play_shot(w, src, end, id, aim);
	new Float:c = floatcos(g_coneArea[w], degrees);
	new e = -1;
	while ((e = engfunc(EngFunc_FindEntityInSphere, e, src, g_coneRange[w])) > 0)
	{
		if (e == id || !pev_valid(e) || pev(e, pev_takedamage) == DAMAGE_NO)
			continue;
		if (1 <= e <= MaxClients && !is_user_alive(e))
			continue;
		new Float:o[3], Float:d[3];
		pev(e, pev_origin, o);
		for (new i = 0; i < 3; i++)
			d[i] = o[i] - src[i];
		new Float:l = vector_length(d);
		if (l < 1.0 || (d[0] * aim[0] + d[1] * aim[1] + d[2] * aim[2]) / l < c || !trace_room())
			continue;
		engfunc(EngFunc_TraceLine, src, o, IGNORE_MONSTERS, id, 0);
		new Float:f;
		get_tr2(0, TR_flFraction, f);
		if (f < 1.0)
			continue;
		new Float:dmg = g_damage[w] * (1.0 - 0.5 * l / g_coneRange[w]) * g_shotMul[id];
		if (get_pcvar_num(g_cDebug))
			log_amx("[weapons] cone %s by %d on %d dist %.0f dmg %.1f", g_name[w], id, e, l, dmg);
		if (1 <= e <= MaxClients)
		{
			credit(e, w);
			set_pdata_int(e, m_LastHitGroup, HIT_CHEST, XP);
		}
		ExecuteHamB(Ham_TakeDamage, e, id, id, dmg, DMG_BURN);
		new Float:dn[3];
		for (new i = 0; i < 3; i++)
			dn[i] = d[i] / l;
		play_fx(w, FXE_HIT, o, o, 0, id, e, dn);
		hit_effect(id, w, e, o);
		trigger(w, TRG_HIT, id, e, 0, o, dn, dmg);
	}
}

/* one bullet: up to its ricochets and wall passes, each leg its own trace */
stock bullet(id, ent, w, Float:src[3], Float:dir[3], Float:yaw, Float:pitch)
{
	new Float:from[3], Float:d[3], Float:mul = g_shotMul[id], Float:left = g_range[w], Float:gone = 0.0;
	from = src;
	d = dir;
	new ricos = 0, passes = 0, skip = id;
	for (new leg = 0; leg < 8 && left > 1.0; leg++)
	{
		new Float:end[3];
		for (new i = 0; i < 3; i++)
			end[i] = from[i] + d[i] * left;
		if (!trace_room() && leg > 0)
			break;
		new tr = create_tr2();
		engfunc(EngFunc_TraceLine, from, end, DONT_IGNORE_MONSTERS, skip, tr);
		new Float:frac, Float:hit[3], Float:nrm[3];
		get_tr2(tr, TR_flFraction, frac);
		get_tr2(tr, TR_vecEndPos, hit);
		get_tr2(tr, TR_vecPlaneNormal, nrm);
		new victim = get_tr2(tr, TR_pHit);
		new group = get_tr2(tr, TR_iHitgroup);
		new Float:legLen = get_distance_f(from, hit);
		gone += legLen;
		left -= legLen;
		new Float:dmg = g_damage[w] * floatpower(g_rangeMod[w], gone / 500.0) * mul;

		/* the trail: the weapon's own, else the old tracer */
		if (g_fxn[FXI(w, FXE_TRAIL)])
		{
			if (leg == 0)
				play_shot(w, src, hit, id, d);
			else
				play_line(w, from, hit, 0, id, d);
		}
		else if (g_fx[w] == FX_TRACER || (g_fx[w] == FX_NONE && g_pellets[w] == 1 && random(3) == 0))
		{
			new Float:at[3];
			at = from;
			if (leg == 0)
				lsfx_gun_at(id, src, hit, at);
			tracer(at, hit);
		}

		if (frac >= 1.0)
		{
			free_tr2(tr);
			break;
		}
		if (victim > 0 && pev_valid(victim) && pev(victim, pev_takedamage) != DAMAGE_NO && pev(victim, pev_solid) != SOLID_BSP)
		{
			new Float:dd = dmg;
			new bool:mate = 1 <= victim <= MaxClients && !lsab_may_hurt(victim, id);
			if (g_beamHeal[w])
			{
				/* a healing beam: teammates get the damage as health, nobody's hurt */
				if (1 <= victim <= MaxClients && lsab_mates(victim, id))
				{
					lsab_heal(victim, dd, 100.0);
					play_fx(w, FXE_HIT, hit, hit, 0, id, victim, nrm);
					trigger(w, TRG_HIT, id, victim, 0, hit, d, 0.0);
				}
				free_tr2(tr);
				break;
			}
			if (1 <= victim <= MaxClients)
			{
				dd *= hit_mult(w, group);
				set_pdata_int(victim, m_LastHitGroup, group, XP);
				credit(victim, w);
			}
			ExecuteHamB(Ham_TraceBleed, victim, dd, d, tr, DMG_BULLET);
			if (get_pcvar_num(g_cDebug))
				log_amx("[weapons] hit %s by %d on %d group %d dist %.0f dmg %.1f yaw %.2f pitch %.2f", g_name[w], id, victim, group, gone, dd, yaw, pitch);
			ExecuteHamB(Ham_TakeDamage, victim, ent, id, dd, DMG_BULLET | DMG_NEVERGIB);
			play_fx(w, FXE_HIT, hit, hit, 0, id, victim, nrm);
			hit_effect(id, w, victim, hit);
			trigger(w, TRG_HIT, id, victim, 0, hit, d, dd);
			if (g_chain[w] > 0 && !mate)
				chain_from(id, w, victim, dd);
			free_tr2(tr);
			break;
		}
		/* the world */
		decal(hit, victim);
		play_fx(w, FXE_WORLD, hit, hit, 0, id, victim, nrm);
		if (get_pcvar_num(g_cDebug))
		{
			new cls[32];
			if (victim > 0 && pev_valid(victim))
				pev(victim, pev_classname, cls, charsmax(cls));
			log_amx("[weapons] wall %s by %d dist %.0f yaw %.2f pitch %.2f (%s %d) at %.0f %.0f %.0f", g_name[w], id, gone, yaw, pitch, cls, victim, hit[0], hit[1], hit[2]);
		}
		hit_effect(id, w, 0, hit);
		free_tr2(tr);
		/* a ricochet when it comes in flat enough */
		new Float:dn = d[0] * nrm[0] + d[1] * nrm[1] + d[2] * nrm[2];
		new Float:graze = 90.0 - floatacos(floatclamp(-dn, -1.0, 1.0), degrees);
		if (ricos < g_ricochet[w] && graze <= g_ricoAngle[w])
		{
			ricos++;
			for (new i = 0; i < 3; i++)
			{
				d[i] = d[i] - 2.0 * dn * nrm[i];
				from[i] = hit[i] + nrm[i] * 1.0;
			}
			mul *= 0.8;
			skip = 0;
			play_fx(w, FXE_BOUNCE, hit, hit, 0, id, 0, nrm);
			trigger(w, TRG_BOUNCE, id, 0, 0, hit, nrm);
			continue;
		}
		/* through a thin wall: find where it comes out within penetrate units */
		if (g_pen[w] > 0.0 && passes < 2)
		{
			new Float:probe[3], bool:out = false;
			for (new step = 4; step <= floatround(g_pen[w]); step += 4)
			{
				for (new i = 0; i < 3; i++)
					probe[i] = hit[i] + d[i] * float(step);
				if (engfunc(EngFunc_PointContents, probe) != CONTENTS_SOLID)
				{
					out = true;
					break;
				}
			}
			if (out)
			{
				passes++;
				from = probe;
				mul *= g_penKeep[w];
				skip = 0;
				trigger(w, TRG_PIERCE, id, 0, 0, probe, d);
				continue;
			}
		}
		break;
	}
}

/* chain lightning: from the one hit to the nearest enemies in reach, each link weaker */
stock chain_from(id, w, first, Float:dmg)
{
	new done[33], last = first, n = 0;
	if (1 <= first <= MaxClients)
		done[first] = 1;
	while (n < g_chain[w])
	{
		new Float:lo[3];
		pev(last, pev_origin, lo);
		new best = 0, Float:bd = g_chainRange[w];
		for (new p = 1; p <= MaxClients; p++)
		{
			if (done[p] || p == id || !is_user_alive(p) || !lsab_may_hurt(p, id))
				continue;
			new Float:o[3];
			pev(p, pev_origin, o);
			new Float:dist = get_distance_f(lo, o);
			if (dist >= bd || !trace_room())
				continue;
			engfunc(EngFunc_TraceLine, lo, o, IGNORE_MONSTERS, last, 0);
			new Float:f;
			get_tr2(0, TR_flFraction, f);
			if (f < 1.0)
				continue;
			bd = dist;
			best = p;
		}
		if (get_pcvar_num(g_cDebug))
			log_amx("[weapons] chain %s from %d to %d (link %d)", g_name[w], last, best, n + 1);
		if (!best)
			break;
		done[best] = 1;
		dmg *= g_chainKeep[w];
		new Float:o[3], Float:dn[3];
		pev(best, pev_origin, o);
		for (new i = 0; i < 3; i++)
			dn[i] = (o[i] - lo[i]) / floatmax(bd, 1.0);
		/* the link: the trail effects between the two, else a stock blue beam (as a line, and ahead of
		   the damage and its effects: every link is seen) */
		if (g_fxn[FXI(w, FXE_TRAIL)])
			play_line(w, lo, o, 0, id, dn);
		else
		{
			new fx[1][LsFx];
			lsfx_defaults(fx[0], LSFX_BEAM);
			fx[0][LSFX_R] = 120;
			fx[0][LSFX_G] = 170;
			fx[0][LSFX_B] = 255;
			fx[0][LSFX_SIZE] = 25;
			lsfx_play_line(fx, 1, lo, o, 0, id, dn);
		}
		credit(best, w);
		set_pdata_int(best, m_LastHitGroup, HIT_CHEST, XP);
		ExecuteHamB(Ham_TakeDamage, best, id, id, dmg, DMG_SHOCK);
		play_fx(w, FXE_HIT, o, o, 0, id, best, dn);
		trigger(w, TRG_HIT, id, best, 0, o, dn, dmg);
		last = best;
		n++;
	}
}

stock tracer(const Float:a[3], const Float:b[3])
{
	engfunc(EngFunc_MessageBegin, MSG_PVS, SVC_TEMPENTITY, a, 0);
	write_byte(TE_TRACER);
	engfunc(EngFunc_WriteCoord, a[0]);
	engfunc(EngFunc_WriteCoord, a[1]);
	engfunc(EngFunc_WriteCoord, a[2]);
	engfunc(EngFunc_WriteCoord, b[0]);
	engfunc(EngFunc_WriteCoord, b[1]);
	engfunc(EngFunc_WriteCoord, b[2]);
	message_end();
}

stock decal(const Float:at[3], ent)
{
	if (ent < 0 || (ent > 0 && !pev_valid(ent)))
		ent = 0;
	engfunc(EngFunc_MessageBegin, MSG_PVS, SVC_TEMPENTITY, at, 0);
	write_byte(TE_GUNSHOTDECAL);
	engfunc(EngFunc_WriteCoord, at[0]);
	engfunc(EngFunc_WriteCoord, at[1]);
	engfunc(EngFunc_WriteCoord, at[2]);
	write_short(ent);
	write_byte(g_decal);
	message_end();
}

/* explode, fire, freeze where a bullet or projectile lands (the old one-word effect) */
stock hit_effect(id, w, victim, const Float:at[3])
{
	switch (g_fx[w])
	{
		case FX_EXPLODE: explode(id, w, at);
		case FX_FIRE:
		{
			if (1 <= victim <= MaxClients && is_user_alive(victim))
			{
				g_abW[victim] = w;
				lsab_dot(victim, id, 0, floatmax(g_fxDamage[w], 2.0) / 2.5, 2.5);
			}
		}
		case FX_FREEZE:
		{
			if (1 <= victim <= MaxClients && is_user_alive(victim))
				lsab_freeze(victim, 2.0);
		}
	}
}

stock explode(id, w, const Float:at[3])
{
	engfunc(EngFunc_MessageBegin, MSG_PVS, SVC_TEMPENTITY, at, 0);
	write_byte(TE_EXPLOSION);
	engfunc(EngFunc_WriteCoord, at[0]);
	engfunc(EngFunc_WriteCoord, at[1]);
	engfunc(EngFunc_WriteCoord, at[2] + 20.0);
	write_short(g_sprExplode);
	write_byte(20);
	write_byte(15);
	write_byte(0);
	message_end();
	new Float:r = floatmax(g_fxRadius[w], 32.0), Float:most = g_fxDamage[w] > 0.0 ? g_fxDamage[w] : g_damage[w];
	new e = -1;
	while ((e = engfunc(EngFunc_FindEntityInSphere, e, at, r)) > 0)
	{
		if (!pev_valid(e) || pev(e, pev_takedamage) == DAMAGE_NO)
			continue;
		if (1 <= e <= MaxClients && (!is_user_alive(e) || !lsab_may_hurt(e, id)))
			continue;
		new Float:o[3];
		pev(e, pev_origin, o);
		new Float:d = most * (1.0 - get_distance_f(at, o) / r);
		if (d <= 0.0)
			continue;
		if (1 <= e <= MaxClients)
		{
			g_lastW[e] = w;
			g_lastHitAt[e] = get_gametime();
			set_pdata_int(e, m_LastHitGroup, HIT_GENERIC, XP);
		}
		ExecuteHamB(Ham_TakeDamage, e, is_user_connected(id) ? id : 0, is_user_connected(id) ? id : 0, d, DMG_BLAST);
	}
}

/* ======================================================================================== */
/* ---- events: effects, behaviors, the logic graph's forward ---- */

/* one event's effects (fx_<event>) */
stock play_fx(w, e, const Float:at[3], const Float:to[3], ent, owner, target, const Float:normal[3])
{
	if (!(0 <= w < g_n))
		return 0;
	new i = FXI(w, e);
	return g_fxn[i] ? lsfx_play_all(g_fxl[i], g_fxn[i], at, to, ent, owner, target, normal) : 0;
}

/* fx_trail for a shot's first stretch: seen from the gun (lsfx_play_shot) */
stock play_shot(w, const Float:eye[3], const Float:to[3], owner, const Float:normal[3])
{
	new i = FXI(w, FXE_TRAIL);
	return g_fxn[i] ? lsfx_play_shot(g_fxl[i], g_fxn[i], eye, to, owner, normal) : 0;
}

/* fx_trail where a shot went (its first beam, trail or tracer doesn't wait for room: lsfx_play_line) */
stock play_line(w, const Float:at[3], const Float:to[3], ent, owner, const Float:normal[3])
{
	new i = FXI(w, FXE_TRAIL);
	return g_fxn[i] ? lsfx_play_line(g_fxl[i], g_fxn[i], at, to, ent, owner, normal) : 0;
}

/* a trigger happened: its behaviors run (on_<trigger>), then plugins hear it (lsw_on_event:
   a weapon's logic graph listens there). Returns how many behaviors ran. */
stock trigger(w, t, owner, target, ent, const Float:pos[3], const Float:normal[3], Float:dmg = 0.0)
{
	if (!(0 <= w < g_n))
		return 0;
	new ran = 0, i = BHI(w, t);
	if (get_pcvar_num(g_cDebug) && (g_bhn[i] || t >= TRG_BOUNCE))
		log_amx("[weapons] event %s %s owner %d target %d at %.0f %.0f %.0f", g_name[w], TRG_WORDS[t], owner, target, pos[0], pos[1], pos[2]);
	/* (a blast's kills set off blasts whose kills...: four deep at most) */
	if (g_bhn[i] && g_trDepth < 4)
	{
		new ctx[LsAbCtx];
		ctx[LSAB_OWNER] = owner;
		ctx[LSAB_TARGET] = target;
		ctx[LSAB_ENT] = ent;
		for (new k = 0; k < 3; k++)
		{
			ctx[LSAB_POS + k] = _:pos[k];
			ctx[LSAB_NORMAL + k] = _:normal[k];
		}
		ctx[LSAB_DMG] = dmg;
		new was = g_ctxW;
		g_ctxW = w;
		g_trDepth++;
		for (new k = 0; k < g_bhn[i]; k++)
			ran += run_behavior(w, t, g_bh[i][k], ctx);
		g_trDepth--;
		g_ctxW = was;
	}
	new r, Float:p[3], Float:nn[3];
	p = pos;
	nn = normal;
	if (g_fwEvent > 0)
		ExecuteForward(g_fwEvent, r, w, t, owner, target, ent, PrepareArray(_:p, 3), PrepareArray(_:nn, 3));
	/* Game Mode Studio's weapon events: items' pickup and use go to lsw_ev_item (target: used) */
	if (t == TRG_USE || t == TRG_PICKUP)
		ExecuteForward(g_fwEvItem, r, g_name[w], w, owner, t == TRG_USE, ent, PrepareArray(_:p, 3), PrepareArray(_:nn, 3), dmg);
	else if (g_fwEv[t] > 0)
		ExecuteForward(g_fwEv[t], r, g_name[w], w, owner, target, ent, PrepareArray(_:p, 3), PrepareArray(_:nn, 3), dmg);
	return ran;
}

stock Float:ctx_vec(const ctx[LsAbCtx], at, k)
	return Float:ctx[at + k];

/* the aim's end: where the owner looks (8192 units), the player there in hit */
stock aim_end(id, Float:out[3], &hit)
{
	new Float:src[3], Float:ofs[3], Float:dir[3], Float:end[3];
	pev(id, pev_origin, src);
	pev(id, pev_view_ofs, ofs);
	for (new i = 0; i < 3; i++)
		src[i] += ofs[i];
	aim_dir(id, 0.0, 0.0, dir);
	for (new i = 0; i < 3; i++)
		end[i] = src[i] + dir[i] * 8192.0;
	engfunc(EngFunc_TraceLine, src, end, DONT_IGNORE_MONSTERS, id, 0);
	get_tr2(0, TR_vecEndPos, out);
	hit = get_tr2(0, TR_pHit);
	/* (a step off the wall: room for whatever happens there) */
	new Float:n[3];
	get_tr2(0, TR_vecPlaneNormal, n);
	for (new i = 0; i < 3; i++)
		out[i] += n[i] * 8.0;
}

/* the owner's newest live projectile of a weapon (0 none) */
stock newest_proj(owner, w)
{
	new best = 0, Float:born = -1.0;
	for (new i = 0; i < g_nProjs; i++)
	{
		new e = g_projs[i];
		if (!proj_ok(e) || pev(e, pev_owner) != owner || pev(e, pev_iuser1) != w)
			continue;
		new Float:b;
		pev(e, pev_fuser1, b);
		if (b > born)
		{
			born = b;
			best = e;
		}
	}
	return best;
}

stock run_behavior(w, t, const ab[LsAb], const ctx[LsAbCtx])
{
	new owner = ctx[LSAB_OWNER], target = ctx[LSAB_TARGET], ent = ctx[LSAB_ENT];
	new Float:pos[3], Float:nrm[3];
	for (new k = 0; k < 3; k++)
	{
		pos[k] = ctx_vec(ctx, LSAB_POS, k);
		nrm[k] = ctx_vec(ctx, LSAB_NORMAL, k);
	}
	/* who=self: the owner; else the target (a player) */
	new who = ab[LSAB_FLAG] ? owner : target;
	new bool:whoOk = 1 <= who <= MaxClients && is_user_alive(who);
	if (whoOk && who != owner)
		g_abW[who] = w;
	/* (no freezing, burning or shoving a teammate, unless friendly fire is on) */
	if (1 <= target <= MaxClients && target != owner && !lsab_may_hurt(target, owner) && lsab_harms(ab[LSAB_KIND]) && !ab[LSAB_FLAG]
		&& !(ab[LSAB_KIND] == LSAB_DAMAGE && ab[LSAB_B] > 0.0))
		return 0;
	switch (ab[LSAB_KIND])
	{
		case LSAB_TELEPORT:
		{
			new Float:to[3], e = 0;
			if (equal(ab[LSAB_WORD], "aim"))
			{
				new h;
				aim_end(owner, to, h);
			}
			else if (equal(ab[LSAB_WORD], "hit"))
				to = pos;
			else
			{
				/* to=proj (the default): the projectile of this trigger, or the owner's newest */
				e = proj_ok(ent) ? ent : newest_proj(owner, w);
				if (!e)
				{
					if (!is_user_bot(owner))
						client_print(owner, print_center, "%L", owner, "LSW_NOTHING_OUT");
					return 0;
				}
				/* (in flight it may be in a wall till its next look: where it was last seen clear) */
				new Float:was[3], Float:at[3];
				pev(e, pev_vuser1, was);
				pev(e, pev_origin, at);
				engfunc(EngFunc_TraceLine, was, at, IGNORE_MONSTERS, e, 0);
				get_tr2(0, TR_vecEndPos, to);
			}
			new Float:from[3];
			pev(owner, pev_origin, from);
			if (!lsab_teleport(owner, to, ab[LSAB_FLAG]))
			{
				if (!is_user_bot(owner))
					client_print(owner, print_center, "%L", owner, "LSW_NO_ROOM");
				return 0;
			}
			if (e)
				proj_remove(e);
			play_fx(w, FXE_BOUNCE, from, to, 0, owner, 0, Float:{ 0.0, 0.0, 0.0 });
			return 1;
		}
		case LSAB_KNOCKBACK:
		{
			if (target <= 0 || !pev_valid(target))
				return 0;
			/* (a class's knockback: a tank barely moves) */
			new Float:kb = class_knockback(target);
			return lsab_push(target, pos, ab[LSAB_A] * kb, ab[LSAB_B] * kb);
		}
		case LSAB_BOOST:
		{
			/* only when the blast is near (a rocket jump), from where it happened */
			new Float:o[3];
			pev(owner, pev_origin, o);
			if (t != TRG_PRIMARY && t != TRG_SECONDARY && get_distance_f(o, pos) > 200.0)
				return 0;
			return lsab_push(owner, pos, ab[LSAB_A], ab[LSAB_B]);
		}
		case LSAB_PULL:
		{
			if (ab[LSAB_FLAG])
				return lsab_pull_to(owner, pos, ab[LSAB_A]);
			if (!whoOk)
				return 0;
			new Float:o[3];
			pev(owner, pev_origin, o);
			return lsab_pull_to(target, o, ab[LSAB_A]);
		}
		case LSAB_GRAPPLE:
			return lsab_grapple(owner, pos, ab[LSAB_A], ab[LSAB_B]);
		case LSAB_RELEASE:
		{
			lsab_release(owner);
			for (new i = g_nProjs - 1; i >= 0; i--)
				if (proj_ok(g_projs[i]) && pev(g_projs[i], pev_owner) == owner && pev(g_projs[i], pev_iuser1) == w)
					proj_remove(g_projs[i]);
			return 1;
		}
		case LSAB_FREEZE:
			return whoOk ? lsab_freeze(who, ab[LSAB_A]) : 0;
		case LSAB_SLOW:
			return whoOk ? lsab_slow(who, ab[LSAB_A], ab[LSAB_B]) : 0;
		case LSAB_BURN:
			return whoOk ? lsab_dot(who, owner, 0, ab[LSAB_A], ab[LSAB_B]) : 0;
		case LSAB_POISON:
			return whoOk ? lsab_dot(who, owner, 1, ab[LSAB_A], ab[LSAB_B]) : 0;
		case LSAB_HEAL:
		{
			if (!whoOk)
				return 0;
			if (ab[LSAB_B] > 0.0)
				return lsab_dot(who, owner, 2, ab[LSAB_A], ab[LSAB_B]);
			return lsab_heal(who, ab[LSAB_A], ab[LSAB_C]);
		}
		case LSAB_LIFESTEAL:
			return ctx[LSAB_DMG] > 0.0 ? lsab_heal(owner, ctx[LSAB_DMG] * floatclamp(ab[LSAB_A], 0.0, 2.0), 100.0) : 0;
		case LSAB_MINE:
		{
			if (!proj_ok(ent))
				return 0;
			/* it waits where it is and goes off when an enemy comes near (after arming) */
			new Float:v4[3];
			pev(ent, pev_vuser4, v4);
			v4[0] = floatclamp(ab[LSAB_A], 16.0, 500.0);
			set_pev(ent, pev_vuser4, v4);
			set_pev(ent, pev_fuser4, get_gametime() + floatclamp(ab[LSAB_B], 0.0, 10.0));
			proj_stop(ent);
			return 1;
		}
		case LSAB_DETONATE:
		{
			new n = 0;
			for (new i = g_nProjs - 1; i >= 0; i--)
			{
				new e = g_projs[i];
				if (proj_ok(e) && pev(e, pev_owner) == owner && (pev(e, pev_iuser1) == w || g_pSplit[w] == pev(e, pev_iuser1)))
				{
					proj_impact(e, 0, Float:{ 0.0, 0.0, 1.0 });
					n++;
				}
			}
			return n;
		}
		case LSAB_HOMING:
		{
			new e = proj_ok(ent) ? ent : newest_proj(owner, w);
			if (!e)
				return 0;
			new Float:v4[3];
			pev(e, pev_vuser4, v4);
			v4[1] = floatclamp(ab[LSAB_A], 0.1, 20.0);
			set_pev(e, pev_vuser4, v4);
			return 1;
		}
		case LSAB_GRAVITY:
			return whoOk ? lsab_gravity(who, ab[LSAB_A], ab[LSAB_B]) : 0;
		case LSAB_SHIELD:
			return lsab_shield(owner, ab[LSAB_A], ab[LSAB_B], ab[LSAB_C] > 0.0);
		case LSAB_CREATURE:
		{
			/* a Creature Studio type, spawned by the bot brain (ls_creature; precached at map start) */
			if (!get_cvar_pointer("ls_creature_ver") || !ab[LSAB_WORD][0])
				return 0;
			new count = clamp(floatround(ab[LSAB_B]), 1, 4), made = 0;
			new mineN, liveN = crt_count(owner, mineN);
			for (new i = 0; i < count; i++)
			{
				if (global_get(glb_maxEntities) - engfunc(EngFunc_NumberOfEntities) < max(get_pcvar_num(g_cEdicts), 16))
				{
					refused("the server is near its entity limit (lsw_edict_room)");
					break;
				}
				if (liveN >= min(get_pcvar_num(g_cCrtServer), MAX_CRT))
				{
					refused("too many weapons' creatures on the server (lsw_creatures_server)");
					break;
				}
				if (1 <= owner <= MaxClients && mineN >= get_pcvar_num(g_cCrtPlayer))
				{
					refused("too many of one player's creatures (lsw_creatures_player)");
					break;
				}
				new e = create_entity("ls_creature");
				if (e <= 0)
					break;
				DispatchKeyValue(e, "type", ab[LSAB_WORD]);
				new Float:o[3];
				o[0] = pos[0] + float(i % 2) * 40.0 - 20.0 * float(count > 1);
				o[1] = pos[1] + float(i / 2) * 40.0;
				o[2] = pos[2] + 16.0;
				entity_set_origin(e, o);
				DispatchSpawn(e);
				if (is_valid_ent(e) && !(entity_get_int(e, EV_INT_flags) & FL_KILLME))
				{
					made++;
					liveN++;
					mineN++;
					if (g_nCrt < MAX_CRT)
					{
						g_crt[g_nCrt] = e;
						g_crtOwner[g_nCrt++] = owner;
					}
				}
			}
			return made;
		}
		case LSAB_ZOOM:
		{
			new z = cs_get_user_zoom(owner), lvl = clamp(floatround(ab[LSAB_A]), 1, 2);
			if (z == CS_SET_NO_ZOOM)
				cs_set_user_zoom(owner, lvl == 2 ? CS_SET_FIRST_ZOOM : CS_SET_AUGSG552_ZOOM, 1);
			else if (z == CS_SET_FIRST_ZOOM && lvl == 2)
				cs_set_user_zoom(owner, CS_SET_SECOND_ZOOM, 1);
			else
				cs_set_user_zoom(owner, CS_RESET_ZOOM, 1);
			return 1;
		}
		case LSAB_CHARGE:
			return 0;
		case LSAB_MODE:
		{
			new to = find_weapon(ab[LSAB_WORD]), e = active_item(owner);
			if (to < 0 || custom_of(e) != w || g_base[to] != g_base[w])
				return 0;
			set_pev(e, pev_impulse, LSW_IMPULSE + to);
			if (get_pdata_int(e, m_iClip, XW) > g_clip[to])
				set_pdata_int(e, m_iClip, g_clip[to], XW);
			send_weaponlist(owner, g_base[to], to);
			dress(owner, e, to);
			if (!is_user_bot(owner))
				client_print(owner, print_center, "%s", g_disp[to]);
			return 1;
		}
		case LSAB_STEALAMMO:
		{
			if (!whoOk || who == owner)
				return 0;
			new their = active_item(who), mine = active_item(owner);
			if (their <= 0 || mine <= 0)
				return 0;
			new tid = get_pdata_int(their, m_iId, XW), mid = get_pdata_int(mine, m_iId, XW);
			if (!has_spare_ammo(tid) || !has_spare_ammo(mid))
				return 0;
			new take = min(cs_get_user_bpammo(who, tid), clamp(floatround(ab[LSAB_A]), 1, 100));
			if (take <= 0)
				return 0;
			cs_set_user_bpammo(who, tid, cs_get_user_bpammo(who, tid) - take);
			new mw = custom_of(mine), most = mw >= 0 ? g_reserve[mw] : 250;
			cs_set_user_bpammo(owner, mid, min(cs_get_user_bpammo(owner, mid) + take, most));
			return 1;
		}
		case LSAB_MARK:
			return whoOk ? lsab_mark(who, ab[LSAB_A], ab[LSAB_COLOR]) : 0;
		case LSAB_DAMAGE:
		{
			if (ab[LSAB_B] > 0.0)
				return area_damage(owner, w, pos, ab[LSAB_B], ab[LSAB_A]);
			if (target > 0 && pev_valid(target))
			{
				credit(target, w);
				return lsab_deal(target, owner, ab[LSAB_A], DMG_GENERIC, 2);
			}
			return 0;
		}
		case LSAB_EXPLODE:
		{
			play_fx(w, FXE_IMPACT, pos, pos, 0, owner, 0, nrm);
			return area_damage(owner, w, pos, ab[LSAB_A], ab[LSAB_B]);
		}
		case LSAB_SPAWN:
		{
			new c = find_weapon(ab[LSAB_WORD]);
			if (c < 0)
				return 0;
			new depth = proj_ok(ent) ? (pev(ent, pev_iuser4) & 15) + 1 : 1;
			return split_out(owner, c, pos, nrm, clamp(floatround(ab[LSAB_B]), 1, 8), ab[LSAB_C], depth);
		}
		case LSAB_DASH:
			return lsab_dash(owner, ab[LSAB_A], ab[LSAB_B]);
		case LSAB_JETPACK:
			return lsab_jetpack(owner, ab[LSAB_A], ab[LSAB_B]);
		case LSAB_SPEED:
			return whoOk ? lsab_speedup(who, ab[LSAB_B], ab[LSAB_A], g_itemStack[w]) : 0;
		case LSAB_INVISIBLE:
			return whoOk ? lsab_invisible(who, ab[LSAB_A], floatround(ab[LSAB_B]), g_itemStack[w]) : 0;
		case LSAB_POWER:
			return whoOk ? lsab_power(who, ab[LSAB_B], ab[LSAB_A], g_itemStack[w]) : 0;
		case LSAB_ARMOR:
			return whoOk ? lsab_armor(who, ab[LSAB_A], ab[LSAB_C]) : 0;
		case LSAB_AMMO:
		{
			if (!whoOk)
				return 0;
			new e = active_item(who);
			if (e <= 0)
				return 0;
			new csw = get_pdata_int(e, m_iId, XW), cw = custom_of(e);
			if (!has_spare_ammo(csw))
				return 0;
			new clip = cw >= 0 ? g_clip[cw] : 30, most = cw >= 0 ? g_reserve[cw] : 200;
			new have = cs_get_user_bpammo(who, csw);
			if (have >= most)
				return 0;
			cs_set_user_bpammo(who, csw, min(have + clip * clamp(floatround(ab[LSAB_A]), 1, 10), most));
			return 1;
		}
		/* (Class Studio's movement and area behaviors: always on the owner) */
		case LSAB_DOUBLEJUMP:
			return lsab_double_jump(owner, floatround(ab[LSAB_A]), ab[LSAB_B], ab[LSAB_C]);
		case LSAB_WALLCLIMB:
			return lsab_wall_climb(owner, ab[LSAB_A], ab[LSAB_B]);
		case LSAB_AURA:
			return lsab_aura(owner, ab[LSAB_A], ab[LSAB_C], ab[LSAB_B], ab[LSAB_FLAG]);
		case LSAB_SCREAM:
			return lsab_scream(owner, ab[LSAB_A], ab[LSAB_C], ab[LSAB_B]);
	}
	return 0;
}

/* a gun (a knife, the bomb and grenades have no clips to give or take) */
stock bool:has_spare_ammo(csw)
	return 0 < csw <= 30 && csw != 2 && csw != CSW_KNIFE && csw != CSW_C4 && csw != CSW_HEGRENADE && csw != CSW_FLASHBANG && csw != CSW_SMOKEGRENADE;

/* how hard a push moves a player: their class's knockback (gm_classes), 1.0 otherwise */
stock Float:class_knockback(id)
{
	if (!(1 <= id <= MaxClients) || callfunc_begin("api_knockback", "gm_classes.amxx") != 1)
		return 1.0;
	callfunc_push_int(id);
	return Float:callfunc_end();
}

/* kill credit: a player hurt by this weapon's doing */
stock credit(victim, w)
{
	if (1 <= victim <= MaxClients)
	{
		g_lastW[victim] = w;
		g_lastHitAt[victim] = get_gametime();
		g_abW[victim] = w;
	}
}

/* (ls_abilities: a behavior's damage over time, or a telefrag, is about to land) */
stock lsab_host_hurt(victim, by, kind)
{
	#pragma unused by
	if (!(1 <= victim <= MaxClients))
		return;
	new w = kind == 3 ? g_ctxW : g_abW[victim];
	if (0 <= w < g_n)
	{
		g_lastW[victim] = w;
		g_lastHitAt[victim] = get_gametime();
	}
}

/* damage falling off over a radius (at the middle: most) */
stock area_damage(id, w, const Float:at[3], Float:r, Float:most)
{
	r = floatmax(r, 16.0);
	new e = -1, n = 0;
	while ((e = engfunc(EngFunc_FindEntityInSphere, e, at, r)) > 0)
	{
		if (!pev_valid(e) || pev(e, pev_takedamage) == DAMAGE_NO)
			continue;
		if (1 <= e <= MaxClients && (!is_user_alive(e) || !lsab_may_hurt(e, id)))
			continue;
		new Float:o[3];
		pev(e, pev_origin, o);
		new Float:d = most * (1.0 - get_distance_f(at, o) / r);
		if (d <= 0.0)
			continue;
		if (1 <= e <= MaxClients)
		{
			credit(e, w);
			set_pdata_int(e, m_LastHitGroup, HIT_GENERIC, XP);
		}
		new att = is_user_connected(id) ? id : 0;
		ExecuteHamB(Ham_TakeDamage, e, att, att, d, DMG_BLAST);
		n++;
	}
	return n;
}

/* ======================================================================================== */
/* ---- projectiles: one entity class, one think loop, general physics (§7.3) ---- */

#define PF_STUCK    16
#define PF_RETURN   32
#define PF_STOPPED  64
#define PF_SPLIT    128
#define PF_GOING    256         /* going off right now (its own impact can't set it off again) */
#define PROJ_THINK  0.02

stock bool:proj_ok(e)
{
	if (e <= 0 || !pev_valid(e))
		return false;
	new w = pev(e, pev_impulse) - LSW_IMPULSE;
	if (!(0 <= w < g_n))
		return false;
	new cls[12];
	pev(e, pev_classname, cls, charsmax(cls));
	return equal(cls, "lsw_proj") != 0;
}

/* the weapons' creatures still out (the list keeps only those), all and `owner`'s */
stock crt_count(owner, &mine)
{
	new n = 0;
	mine = 0;
	for (new i = 0; i < g_nCrt; i++)
	{
		new e = g_crt[i];
		if (!pev_valid(e) || pev(e, pev_flags) & FL_KILLME || pev(e, pev_deadflag) != DEAD_NO)
			continue;
		new cls[16];
		pev(e, pev_classname, cls, charsmax(cls));
		if (!equal(cls, "ls_creature"))
			continue;
		g_crt[n] = e;
		g_crtOwner[n] = g_crtOwner[i];
		if (g_crtOwner[n] == owner)
			mine++;
		n++;
	}
	g_nCrt = n;
	return n;
}

stock refused(const why[])
{
	new Float:now = get_gametime();
	if (now - g_refusedSaid >= 1.0)
	{
		g_refusedSaid = now;
		log_amx("[weapons] not made (a safety cap): %s", why);
	}
}

/* the live list without what's gone; counts for a player and a weapon */
stock proj_count(owner, w, &mine, &mineW, &oldestW)
{
	new k = 0;
	mine = 0;
	mineW = 0;
	oldestW = 0;
	new Float:oldest = 999999.0;
	for (new i = 0; i < g_nProjs; i++)
	{
		new e = g_projs[i];
		if (!proj_ok(e))
			continue;
		g_projs[k++] = e;
		if (pev(e, pev_owner) == owner)
		{
			mine++;
			if (pev(e, pev_iuser1) == w)
			{
				mineW++;
				new Float:b;
				pev(e, pev_fuser1, b);
				if (b < oldest)
				{
					oldest = b;
					oldestW = e;
				}
			}
		}
	}
	g_nProjs = k;
	return k;
}

/* a trace for a projectile, within the frame's budget */
stock bool:trace_room()
{
	new Float:now = get_gametime();
	if (now != g_trAt)
	{
		g_trAt = now;
		g_trN = 0;
	}
	if (g_trN >= max(get_pcvar_num(g_cTraces), 8))
		return false;
	g_trN++;
	return true;
}

/* a new projectile of weapon w (depth: 0 a shot, 1+ a split's children). 0: refused */
stock launch(id, w, const Float:src[3], const Float:dir[3], depth = 0)
{
	/* (one without a precached model never flies: the engine would stop the map) */
	if (!(0 <= w < g_n) || !g_projModel[w][0])
		return 0;
	new mine, mineW, oldestW;
	new live = proj_count(id, w, mine, mineW, oldestW);
	/* a weapon's own limit (a translocator's one disc): the oldest goes */
	if (g_pMax[w] > 0 && mineW >= g_pMax[w] && oldestW)
	{
		proj_remove(oldestW);
		live--;
		mine--;
	}
	if (live >= min(get_pcvar_num(g_cProjServer), MAX_PROJ))
	{
		refused("too many on the server (lsw_proj_server)");
		return 0;
	}
	if (1 <= id <= MaxClients && mine >= get_pcvar_num(g_cProjPlayer))
	{
		refused("too many of one player's (lsw_proj_player)");
		return 0;
	}
	if (global_get(glb_maxEntities) - engfunc(EngFunc_NumberOfEntities) < max(get_pcvar_num(g_cEdicts), 16))
	{
		refused("the server is near its entity limit (lsw_edict_room)");
		return 0;
	}
	new e = engfunc(EngFunc_CreateNamedEntity, engfunc(EngFunc_AllocString, "info_target"));
	if (!pev_valid(e))
	{
		refused("the engine had no entity to give");
		return 0;
	}
	set_pev(e, pev_classname, "lsw_proj");
	engfunc(EngFunc_SetModel, e, g_projModel[w]);
	engfunc(EngFunc_SetSize, e, Float:{ -1.0, -1.0, -1.0 }, Float:{ 1.0, 1.0, 1.0 });
	new Float:o[3], Float:v[3], Float:ang[3];
	for (new i = 0; i < 3; i++)
	{
		o[i] = src[i] + dir[i] * (depth ? 4.0 : 16.0);
		v[i] = dir[i] * g_projSpeed[w];
	}
	engfunc(EngFunc_SetOrigin, e, o);
	engfunc(EngFunc_VecToAngles, v, ang);
	set_pev(e, pev_angles, ang);
	set_pev(e, pev_velocity, v);
	set_pev(e, pev_vuser3, v);
	set_pev(e, pev_vuser1, o);
	set_pev(e, pev_owner, id);
	/* our think does every collision: the engine only carries it along between thinks */
	set_pev(e, pev_solid, SOLID_NOT);
	set_pev(e, pev_movetype, MOVETYPE_NOCLIP);
	set_pev(e, pev_iuser1, w);
	set_pev(e, pev_iuser2, 0);
	set_pev(e, pev_iuser3, 0);
	set_pev(e, pev_iuser4, clamp(depth, 0, 15));
	set_pev(e, pev_impulse, LSW_IMPULSE + w);
	new Float:now = get_gametime();
	set_pev(e, pev_fuser1, now);
	set_pev(e, pev_fuser2, now);
	set_pev(e, pev_fuser3, 0.0);
	set_pev(e, pev_fuser4, 0.0);
	set_pev(e, pev_dmg, (1 <= id <= MaxClients) ? g_shotMul[id] : 1.0);
	new Float:v4[3];
	v4[0] = g_pMine[w];
	v4[1] = g_pHoming[w];
	v4[2] = 0.0;
	set_pev(e, pev_vuser4, v4);
	if (g_pSpin[w] != 0.0)
	{
		new Float:av[3];
		av[1] = g_pSpin[w];
		set_pev(e, pev_avelocity, av);
	}
	set_pev(e, pev_nextthink, now + PROJ_THINK);
	if (g_nProjs < MAX_PROJ)
		g_projs[g_nProjs++] = e;
	/* the look: the old presets' light and trail, or the weapon's own trail effects */
	if (g_fxn[FXI(w, FXE_TRAIL)])
		play_line(w, o, o, e, id, Float:{ 0.0, 0.0, 0.0 });
	else if (g_proj[w] == PJ_PLASMA || g_proj[w] == PJ_ROCKET)
	{
		set_pev(e, pev_effects, EF_LIGHT);
		g_lsfxLine = true;
		new room = lsfx_room("Trail", 1, id);
		g_lsfxLine = false;
		if (room)
		{
			message_begin(MSG_BROADCAST, SVC_TEMPENTITY);
			write_byte(TE_BEAMFOLLOW);
			write_short(e);
			write_short(g_sprTrail);
			write_byte(8);
			write_byte(3);
			write_byte(g_proj[w] == PJ_PLASMA ? 80 : 220);
			write_byte(200);
			write_byte(g_proj[w] == PJ_PLASMA ? 255 : 160);
			write_byte(180);
			message_end();
		}
	}
	return e;
}

stock proj_remove(e)
{
	if (!pev_valid(e))
		return;
	set_pev(e, pev_impulse, 0);
	set_pev(e, pev_flags, pev(e, pev_flags) | FL_KILLME);
	set_pev(e, pev_nextthink, get_gametime() + 0.01);
	set_pev(e, pev_effects, EF_NODRAW);
	set_pev(e, pev_velocity, Float:{ 0.0, 0.0, 0.0 });
}

/* it stays where it is (stuck to the world, a mine waiting, a remote charge) */
stock proj_stop(e)
{
	set_pev(e, pev_velocity, Float:{ 0.0, 0.0, 0.0 });
	set_pev(e, pev_vuser3, Float:{ 0.0, 0.0, 0.0 });
	set_pev(e, pev_avelocity, Float:{ 0.0, 0.0, 0.0 });
	set_pev(e, pev_iuser4, pev(e, pev_iuser4) | PF_STOPPED);
}

/* the children of a split: count projectiles of weapon c fanned out around the normal */
stock split_out(id, c, const Float:at[3], const Float:normal[3], count, Float:spread, depth)
{
	if (depth > 3)
	{
		refused("splits go 3 deep at most");
		return 0;
	}
	count = clamp(count, 1, 8);
	new Float:base[3];
	base = normal;
	if (vector_length(base) < 0.1)
		base = Float:{ 0.0, 0.0, 1.0 };
	new Float:ang[3], Float:fwd[3], Float:right[3], Float:up[3];
	engfunc(EngFunc_VecToAngles, base, ang);
	ang[0] = -ang[0];
	engfunc(EngFunc_MakeVectors, ang);
	global_get(glb_v_forward, fwd);
	global_get(glb_v_right, right);
	global_get(glb_v_up, up);
	new made = 0;
	for (new k = 0; k < count; k++)
	{
		/* evenly round the normal, a little random */
		new Float:a = 360.0 * float(k) / float(count) + random_float(-10.0, 10.0);
		new Float:r = floattan(floatclamp(spread, 0.0, 179.0) * 0.5, degrees);
		new Float:d[3];
		for (new i = 0; i < 3; i++)
			d[i] = fwd[i] + (right[i] * floatcos(a, degrees) + up[i] * floatsin(a, degrees)) * r;
		new Float:l = vector_length(d);
		for (new i = 0; i < 3; i++)
			d[i] /= l;
		new Float:o[3];
		for (new i = 0; i < 3; i++)
			o[i] = at[i] + normal[i] * 4.0;
		if (launch(id, c, o, d, depth))
			made++;
	}
	return made;
}

stock proj_split(e, const Float:at[3], const Float:normal[3])
{
	new w = pev(e, pev_iuser1), f = pev(e, pev_iuser4);
	if (g_pSplit[w] < 0 || (f & PF_SPLIT))
		return 0;
	set_pev(e, pev_iuser4, f | PF_SPLIT);
	new id = pev(e, pev_owner);
	new made = split_out(id, g_pSplit[w], at, normal, g_pSplitCount[w], g_pSplitSpread[w], (f & 15) + 1);
	if (made)
		trigger(w, TRG_SPLIT, id, 0, e, at, normal);
	return made;
}

/* it goes off here: the impact effects, the weapon's effect (explode, fire, freeze), a split,
   on_impact, and it's gone */
stock proj_impact(e, other, const Float:normal[3])
{
	if (!proj_ok(e) || (pev(e, pev_iuser4) & PF_GOING))
		return;
	set_pev(e, pev_iuser4, pev(e, pev_iuser4) | PF_GOING);
	new w = pev(e, pev_iuser1), id = pev(e, pev_owner);
	new Float:at[3];
	pev(e, pev_origin, at);
	/* (what it does here isn't the shot's any more: a cluster's bomblets each have their own room) */
	lsfx_shot(id);
	play_fx(w, FXE_IMPACT, at, at, 0, id, other, normal);
	hit_effect(id, w, other, at);
	if (g_pSplitOn[w] == SPLIT_IMPACT || g_pSplitOn[w] == SPLIT_EXPIRE)
		proj_split(e, at, normal);
	trigger(w, TRG_IMPACT, id, other, e, at, normal);
	if (get_pcvar_num(g_cDebug))
		log_amx("[weapons] impact %s by %d at %.0f %.0f %.0f", g_name[w], id, at[0], at[1], at[2]);
	proj_remove(e);
}

/* a player or anything that takes damage hit by a projectile */
stock proj_hurt(e, w, id, other, const Float:at[3], const Float:dir[3])
{
	new Float:d = g_damage[w] * floatmax(pev_float(e, pev_dmg), 0.1);
	if (d <= 0.0 || pev(other, pev_takedamage) == DAMAGE_NO)
		return 0;
	/* (no friendly fire: the game's own rule decides, through TakeDamage) */
	if (1 <= other <= MaxClients)
	{
		credit(other, w);
		set_pdata_int(other, m_LastHitGroup, HIT_CHEST, XP);
	}
	if (get_pcvar_num(g_cDebug))
		log_amx("[weapons] proj %s by %d on %d dmg %.1f", g_name[w], id, other, d);
	new att = is_user_connected(id) ? id : 0;
	ExecuteHamB(Ham_TakeDamage, other, e, att, d, DMG_BULLET | DMG_NEVERGIB);
	lsfx_shot(id);
	play_fx(w, FXE_HIT, at, at, 0, id, other, dir);
	trigger(w, TRG_PROJ_HIT, id, other, e, at, dir, d);
	trigger(w, TRG_HIT, id, other, e, at, dir, d);
	return 1;
}

stock Float:pev_float(e, f)
{
	new Float:v;
	pev(e, f, v);
	return v;
}

/* a homing target: the enemy most in front within the cone, seen from the projectile */
stock find_target(e, id, const Float:at[3], const Float:dir[3], Float:cone)
{
	new best = 0, Float:bestDot = floatcos(cone * 0.5, degrees);
	for (new p = 1; p <= MaxClients; p++)
	{
		if (p == id || !is_user_alive(p) || !lsab_may_hurt(p, id))
			continue;
		new Float:o[3], Float:d[3];
		pev(p, pev_origin, o);
		for (new i = 0; i < 3; i++)
			d[i] = o[i] - at[i];
		new Float:l = vector_length(d);
		if (l < 1.0 || l > 3000.0)
			continue;
		new Float:dot = (d[0] * dir[0] + d[1] * dir[1] + d[2] * dir[2]) / l;
		if (dot <= bestDot || !trace_room())
			continue;
		engfunc(EngFunc_TraceLine, at, o, IGNORE_MONSTERS, e, 0);
		new Float:f;
		get_tr2(0, TR_flFraction, f);
		if (f < 1.0)
			continue;
		bestDot = dot;
		best = p;
	}
	return best;
}

public fm_think(e)
{
	if (!pev_valid(e))
		return FMRES_IGNORED;
	new w = pev(e, pev_impulse) - LSW_IMPULSE;
	if (!(0 <= w < g_n))
	{
		/* (one of ours, removed: the engine takes it now) */
		if (pev(e, pev_flags) & FL_KILLME)
		{
			new cls[12];
			pev(e, pev_classname, cls, charsmax(cls));
			if (equal(cls, "lsw_proj"))
			{
				engfunc(EngFunc_RemoveEntity, e);
				return FMRES_SUPERCEDE;
			}
		}
		return FMRES_IGNORED;
	}
	if (!proj_ok(e))
		return FMRES_IGNORED;
	proj_think(e, w);
	return FMRES_SUPERCEDE;
}

stock proj_think(e, w)
{
	new Float:now = get_gametime();
	new id = pev(e, pev_owner), f = pev(e, pev_iuser4);
	new Float:born = pev_float(e, pev_fuser1), Float:last = pev_float(e, pev_fuser2);
	new Float:dt = floatclamp(now - last, 0.001, 0.2);
	set_pev(e, pev_fuser2, now);
	set_pev(e, pev_nextthink, now + PROJ_THINK);
	new Float:age = now - born;
	new Float:at[3], Float:prev[3], Float:v[3], Float:v4[3];
	pev(e, pev_origin, at);
	pev(e, pev_vuser1, prev);
	pev(e, pev_vuser3, v);
	pev(e, pev_vuser4, v4);
	new Float:up[3] = { 0.0, 0.0, 1.0 };

	/* the owner gone: so is it (a shot without a shooter) */
	if (!is_user_connected(id))
	{
		proj_remove(e);
		return;
	}
	/* fuse: it goes off; life: it's gone (expire) */
	if (g_pFuse[w] > 0.0 && age >= g_pFuse[w])
	{
		trigger(w, TRG_EXPIRE, id, 0, e, at, up);
		proj_impact(e, 0, up);
		return;
	}
	if (age >= g_pLife[w])
	{
		if (g_pSplitOn[w] == SPLIT_EXPIRE)
			proj_split(e, at, up);
		trigger(w, TRG_EXPIRE, id, 0, e, at, up);
		/* a remote charge or a waiting mine just fades; anything else ends as it would land */
		proj_remove(e);
		return;
	}
	if (g_pSplitOn[w] == SPLIT_TIMER && age >= g_pSplitTime[w] && !(f & PF_SPLIT))
	{
		if (proj_split(e, at, up))
		{
			proj_remove(e);
			return;
		}
	}
	new bool:armed = age >= g_pArm[w];

	/* stuck to a player: it rides along */
	if (f & PF_STUCK)
	{
		new p = pev(e, pev_euser2);
		if (p > 0)
		{
			if (!is_user_alive(p))
			{
				proj_impact(e, 0, up);
				return;
			}
			new Float:o[3], Float:ofs[3];
			pev(p, pev_origin, o);
			pev(e, pev_vuser2, ofs);
			for (new i = 0; i < 3; i++)
				o[i] += ofs[i];
			engfunc(EngFunc_SetOrigin, e, o);
			set_pev(e, pev_vuser1, o);
			at = o;
		}
	}
	/* a waiting mine: an enemy near once armed */
	if ((f & PF_STOPPED) && v4[0] > 0.0)
	{
		if (now >= pev_float(e, pev_fuser4) && armed)
		{
			for (new p = 1; p <= MaxClients; p++)
			{
				if (p == id || !is_user_alive(p) || !lsab_may_hurt(p, id))
					continue;
				new Float:o[3];
				pev(p, pev_origin, o);
				if (get_distance_f(o, at) <= v4[0])
				{
					proj_impact(e, p, up);
					return;
				}
			}
		}
		/* (a mine lying in wait looks around ten times a second, not every think: a server can hold 128) */
		set_pev(e, pev_nextthink, now + 0.1);
		return;
	}
	if (f & (PF_STOPPED | PF_STUCK))
		return;

	/* ---- moving: orbit, return, homing, then gravity, drag, speed-up ---- */
	if (g_pOrbit[w] > 0.0)
	{
		new Float:o[3];
		pev(id, pev_origin, o);
		new Float:a = pev_float(e, pev_fuser4) + g_pOrbitSpeed[w] * dt;
		set_pev(e, pev_fuser4, a);
		new Float:want[3];
		want[0] = o[0] + floatcos(a, degrees) * g_pOrbit[w];
		want[1] = o[1] + floatsin(a, degrees) * g_pOrbit[w];
		want[2] = o[2] + 10.0;
		for (new i = 0; i < 3; i++)
			v[i] = (want[i] - at[i]) / PROJ_THINK;
	}
	else
	{
		new Float:speed = vector_length(v);
		if (g_pReturn[w] > 0.0 && (age >= g_pReturn[w] || (f & PF_RETURN)))
		{
			if (!(f & PF_RETURN))
			{
				f |= PF_RETURN;
				set_pev(e, pev_iuser4, f);
			}
			new Float:o[3], Float:ofs[3], Float:d[3];
			pev(id, pev_origin, o);
			pev(id, pev_view_ofs, ofs);
			for (new i = 0; i < 3; i++)
				d[i] = o[i] + ofs[i] * 0.5 - at[i];
			new Float:l = vector_length(d);
			if (l < 40.0)
			{
				trigger(w, TRG_RETURN, id, id, e, at, up);
				proj_remove(e);
				return;
			}
			new Float:sp = floatmax(speed, g_projSpeed[w]);
			for (new i = 0; i < 3; i++)
				v[i] = d[i] / l * sp;
		}
		else if (v4[1] > 0.0 && speed > 1.0)
		{
			/* homing: turn toward the target, a bit each think (strength: turns a second) */
			new t = pev(e, pev_euser1);
			new Float:dir[3];
			for (new i = 0; i < 3; i++)
				dir[i] = v[i] / speed;
			new bool:lost = !(1 <= t <= MaxClients) || !is_user_alive(t);
			if (lost)
				t = 0;
			/* (a look around at most every quarter second, with or without a target: each one is traces) */
			if ((lost || g_pRetarget[w] > 0.0) && now >= pev_float(e, pev_fuser3))
			{
				t = find_target(e, id, at, dir, g_pHomeCone[w]);
				set_pev(e, pev_euser1, t);
				set_pev(e, pev_fuser3, now + floatmax(g_pRetarget[w], 0.25));
			}
			if (t)
			{
				new Float:o[3], Float:d[3];
				pev(t, pev_origin, o);
				for (new i = 0; i < 3; i++)
					d[i] = o[i] - at[i];
				new Float:l = vector_length(d);
				if (l > 1.0)
				{
					new Float:k = floatmin(v4[1] * dt, 1.0);
					for (new i = 0; i < 3; i++)
						dir[i] = dir[i] + (d[i] / l - dir[i]) * k;
					new Float:dl = vector_length(dir);
					for (new i = 0; i < 3; i++)
						v[i] = dir[i] / dl * speed;
				}
			}
		}
		if (g_projGrav[w] > 0.0 && !(f & PF_RETURN))
			v[2] -= get_cvar_float("sv_gravity") * g_projGrav[w] * dt;
		if (g_pDrag[w] > 0.0)
		{
			new Float:k = floatmax(1.0 - g_pDrag[w] * dt, 0.0);
			for (new i = 0; i < 3; i++)
				v[i] *= k;
		}
		if (g_pAccel[w] != 0.0)
		{
			speed = vector_length(v);
			if (speed > 1.0)
			{
				new Float:ns = floatclamp(speed + g_pAccel[w] * dt, 0.0, 6000.0);
				for (new i = 0; i < 3; i++)
					v[i] = v[i] / speed * ns;
			}
		}
	}

	/* ---- collisions along what it moved since the last think ---- */
	if (!trace_room())
	{
		/* (over the frame's traces: it waits here a frame rather than pass through unseen) */
		engfunc(EngFunc_SetOrigin, e, prev);
		set_pev(e, pev_velocity, Float:{ 0.0, 0.0, 0.0 });
		set_pev(e, pev_vuser3, v);
		return;
	}
	new tr = create_tr2();
	engfunc(EngFunc_TraceLine, prev, at, DONT_IGNORE_MONSTERS, id, tr);
	new Float:frac, Float:hit[3], Float:nrm[3];
	get_tr2(tr, TR_flFraction, frac);
	get_tr2(tr, TR_vecEndPos, hit);
	get_tr2(tr, TR_vecPlaneNormal, nrm);
	new other = max(get_tr2(tr, TR_pHit), 0);
	free_tr2(tr);
	/* a bigger projectile: a player near its path counts as hit */
	if ((frac >= 1.0 || other <= 0) && g_pSize[w] > 0.0)
	{
		for (new p = 1; p <= MaxClients; p++)
		{
			if (p == id || !is_user_alive(p) || p == pev(e, pev_euser3))
				continue;
			new Float:o[3];
			pev(p, pev_origin, o);
			if (floatabs(o[2] - at[2]) <= 36.0 + g_pSize[w] && floatsqroot((o[0] - at[0]) * (o[0] - at[0]) + (o[1] - at[1]) * (o[1] - at[1])) <= 16.0 + g_pSize[w])
			{
				other = p;
				frac = 0.5;
				hit = at;
				for (new i = 0; i < 3; i++)
					nrm[i] = -v[i];
				new Float:l = vector_length(nrm);
				if (l > 0.0)
					for (new i = 0; i < 3; i++)
						nrm[i] /= l;
				break;
			}
		}
	}
	if (frac < 1.0)
	{
		new bool:player = other > 0 && pev_valid(other) && pev(other, pev_takedamage) != DAMAGE_NO && pev(other, pev_solid) != SOLID_BSP;
		if (player && other == pev(e, pev_euser3))
		{
			player = false;
			frac = 1.0;
		}
		if (player && armed)
		{
			/* a shield that deflects: it goes back the way it came */
			if (1 <= other <= MaxClients && lsab_deflects(other))
			{
				for (new i = 0; i < 3; i++)
					v[i] = -v[i];
				set_pev(e, pev_owner, other);
				set_pev(e, pev_vuser3, v);
				set_pev(e, pev_velocity, v);
				set_pev(e, pev_vuser1, hit);
				engfunc(EngFunc_SetOrigin, e, hit);
				return;
			}
			new Float:dir[3];
			new Float:sp = vector_length(v);
			for (new i = 0; i < 3; i++)
				dir[i] = sp > 0.0 ? v[i] / sp : 0.0;
			proj_hurt(e, w, id, other, hit, dir);
			if (!pev_valid(e) || !proj_ok(e))
				return;
			new pierced = pev(e, pev_iuser3);
			if (pierced < g_pPierce[w])
			{
				set_pev(e, pev_iuser3, pierced + 1);
				set_pev(e, pev_euser3, other);
				trigger(w, TRG_PIERCE, id, other, e, hit, nrm);
				/* (on through: it keeps its way) */
				frac = 1.0;
			}
			else if ((g_pSticky[w] == STICK_PLAYERS || g_pSticky[w] == STICK_BOTH) && 1 <= other <= MaxClients)
			{
				new Float:o[3], Float:ofs[3];
				pev(other, pev_origin, o);
				for (new i = 0; i < 3; i++)
					ofs[i] = hit[i] - o[i];
				set_pev(e, pev_vuser2, ofs);
				set_pev(e, pev_euser2, other);
				proj_stop(e);
				set_pev(e, pev_iuser4, pev(e, pev_iuser4) | PF_STUCK);
				engfunc(EngFunc_SetOrigin, e, hit);
				trigger(w, TRG_STICK, id, other, e, hit, nrm);
				return;
			}
			else
			{
				engfunc(EngFunc_SetOrigin, e, hit);
				proj_impact(e, other, nrm);
				return;
			}
		}
		if (frac < 1.0)
		{
			/* the world (or a player before it's armed): bounce, stick, wait or land */
			new bounced = pev(e, pev_iuser2);
			new Float:sp = vector_length(v);
			if (bounced < g_pBounces[w] && sp > 40.0)
			{
				new Float:dn = v[0] * nrm[0] + v[1] * nrm[1] + v[2] * nrm[2];
				for (new i = 0; i < 3; i++)
				{
					new Float:vn = dn * nrm[i];
					new Float:vt = v[i] - vn;
					v[i] = vt * (1.0 - g_pFriction[w]) - vn * g_pElastic[w];
				}
				set_pev(e, pev_iuser2, bounced + 1);
				for (new i = 0; i < 3; i++)
					hit[i] += nrm[i] * 2.0;
				engfunc(EngFunc_SetOrigin, e, hit);
				at = hit;
				lsfx_shot(id);
				play_fx(w, FXE_BOUNCE, hit, hit, 0, id, other, nrm);
				if (g_pSplitOn[w] == SPLIT_BOUNCE)
					proj_split(e, hit, nrm);
				trigger(w, TRG_BOUNCE, id, player ? other : 0, e, hit, nrm);
				if (!proj_ok(e))
					return;
			}
			else if (g_pSticky[w] == STICK_WORLD || g_pSticky[w] == STICK_BOTH || g_pRemote[w] || (v4[0] > 0.0 && !player)
				|| (g_pBounces[w] > 0 && g_pFuse[w] > 0.0))
			{
				/* sticks (or, a bouncing grenade on a fuse, rests) where it is */
				for (new i = 0; i < 3; i++)
					hit[i] += nrm[i] * 1.0;
				engfunc(EngFunc_SetOrigin, e, hit);
				set_pev(e, pev_vuser1, hit);
				proj_stop(e);
				if (g_pSticky[w] != STICK_NONE)
					set_pev(e, pev_iuser4, pev(e, pev_iuser4) | PF_STUCK);
				if (v4[0] > 0.0 && pev_float(e, pev_fuser4) <= 0.0)
					set_pev(e, pev_fuser4, now + g_pArm[w]);
				trigger(w, TRG_STICK, id, 0, e, hit, nrm);
				return;
			}
			else
			{
				engfunc(EngFunc_SetOrigin, e, hit);
				if (!player)
				{
					lsfx_shot(id);
					play_fx(w, FXE_WORLD, hit, hit, 0, id, other, nrm);
					if (!g_fxn[FXI(w, FXE_IMPACT)] && g_fx[w] != FX_EXPLODE)
						decal(hit, other);
				}
				proj_impact(e, player ? 0 : other, nrm);
				return;
			}
		}
	}
	set_pev(e, pev_vuser1, at);
	set_pev(e, pev_vuser3, v);
	set_pev(e, pev_velocity, v);
	if (vector_length(v) > 1.0 && g_pSpin[w] == 0.0)
	{
		new Float:ang[3];
		engfunc(EngFunc_VecToAngles, v, ang);
		set_pev(e, pev_angles, ang);
	}
}

/* ======================================================================================== */
/* ---- reloading ---- */

public ham_reload(ent)
{
	new w = custom_of(ent);
	if (w < 0)
		return HAM_IGNORED;
	new id = get_pdata_cbase(ent, m_pPlayer, XW);
	if (!is_user_alive(id))
		return HAM_IGNORED;
	new b = g_base[w];
	new clip = get_pdata_int(ent, m_iClip, XW);
	/* the reload key with on_reload behaviors: those instead (an empty clip still reloads by itself).
	   Players only: a bot presses it to reload, after every few shots (as with alt fire) */
	if (g_bhn[BHI(w, TRG_RELOAD)] && !is_user_bot(id) && (pev(id, pev_button) & IN_RELOAD) && clip > 0)
	{
		new Float:now = get_gametime();
		if (now >= g_altNext[id])
		{
			g_altNext[id] = now + g_altRate[w];
			new Float:at[3], hit, Float:aim[3];
			aim_end(id, at, hit);
			aim_dir(id, 0.0, 0.0, aim);
			lsfx_shot(id);
			trigger(w, TRG_RELOAD, id, (1 <= hit <= MaxClients) ? hit : 0, 0, at, aim);
		}
		return HAM_SUPERCEDE;
	}
	new ammo = cs_get_user_bpammo(id, BASES[b][B_ID]);
	if (clip >= g_clip[w] || ammo <= 0)
	{
		/* (a pump base would keep loading shells past our tube) */
		set_pdata_int(ent, m_fInSpecialReload, 0, XW);
		return HAM_SUPERCEDE;
	}
	if (BASES[b][B_CLASS] == CL_SHOTGUN)
	{
		load_shells(id, ent, w);
		return HAM_SUPERCEDE;
	}
	if (get_pdata_int(ent, m_fInReload, XW))
		return HAM_SUPERCEDE;
	/* the base won't reload a clip it thinks is full: our own then */
	set_pdata_int(ent, m_fInReload, 1, XW);
	set_pdata_float(id, m_flNextAttack, g_reload[w], XP);
	set_pdata_float(ent, m_flTimeWeaponIdle, g_reload[w] + 0.5, XW);
	set_pdata_float(ent, m_flNextPrimaryAttack, g_reload[w], XW);
	send_anim(id, base_anim(ent, b, B_RELOAD));
	if (g_fwEv[TRG_RELOAD] > 0)
	{
		new r, Float:o[3], Float:none[3];
		pev(id, pev_origin, o);
		ExecuteForward(g_fwEv[TRG_RELOAD], r, g_name[w], w, id, 0, 0, PrepareArray(_:o, 3), PrepareArray(_:none, 3), 0.0);
	}
	if (g_sndReload[w][0])
		emit_sound(id, CHAN_ITEM, g_sndReload[w], VOL_NORM, ATTN_NORM, 0, PITCH_NORM);
	/* the player's own reload animation */
	set_pev(id, pev_frame, 0.0);
	if (get_pcvar_num(g_cDebug))
		log_amx("[weapons] reload %s by %d clip %d ammo %d", g_name[w], id, clip, ammo);
	return HAM_SUPERCEDE;
}

/* a shotgun base, shell by shell: up (1), a shell going in (2), till our own clip is full (the base
   stops at its own size, and goes on only from the idle we keep from it) */
stock load_shells(id, ent, w)
{
	if (get_pdata_float(ent, m_flNextPrimaryAttack, XW) > 0.0)
		return;
	new b = g_base[w], stage = get_pdata_int(ent, m_fInSpecialReload, XW);
	if (!stage)
	{
		send_anim(id, 5);
		set_pdata_int(ent, m_fInSpecialReload, 1, XW);
		set_pdata_float(id, m_flNextAttack, 0.55, XP);
		set_pdata_float(ent, m_flTimeWeaponIdle, 0.55, XW);
		set_pdata_float(ent, m_flNextPrimaryAttack, 0.55, XW);
		set_pdata_float(ent, m_flNextSecondaryAttack, 0.55, XW);
		if (g_fwEv[TRG_RELOAD] > 0)
		{
			new r, Float:o[3], Float:none[3];
			pev(id, pev_origin, o);
			ExecuteForward(g_fwEv[TRG_RELOAD], r, g_name[w], w, id, 0, 0, PrepareArray(_:o, 3), PrepareArray(_:none, 3), 0.0);
		}
		if (g_sndReload[w][0])
			emit_sound(id, CHAN_ITEM, g_sndReload[w], VOL_NORM, ATTN_NORM, 0, PITCH_NORM);
		return;
	}
	if (get_pdata_float(ent, m_flTimeWeaponIdle, XW) > 0.0)
		return;
	if (stage == 1)
	{
		set_pdata_int(ent, m_fInSpecialReload, 2, XW);
		send_anim(id, base_anim(ent, b, B_RELOAD));
		if (!g_sndReload[w][0])
			emit_sound(id, CHAN_ITEM, "weapons/reload1.wav", VOL_NORM, ATTN_NORM, 0, 85 + random(31));
		set_pdata_float(ent, m_flTimeWeaponIdle, BASES[b][B_ID] == CSW_M3 ? 0.45 : 0.3, XW);
		return;
	}
	set_pdata_int(ent, m_iClip, get_pdata_int(ent, m_iClip, XW) + 1, XW);
	cs_set_user_bpammo(id, BASES[b][B_ID], cs_get_user_bpammo(id, BASES[b][B_ID]) - 1);
	set_pdata_int(ent, m_fInSpecialReload, 1, XW);
}

public ham_reload_post(ent)
{
	return HAM_IGNORED;
}

public ham_postframe(ent)
{
	new w = custom_of(ent);
	if (w < 0)
		return HAM_IGNORED;
	new id = get_pdata_cbase(ent, m_pPlayer, XW);
	if (!is_user_alive(id))
		return HAM_IGNORED;
	new b = g_base[w];
	own_secondary(ent, w, id);
	/* (these four bases don't fire under water: a custom weapon's the same on every base) */
	if (pev(id, pev_waterlevel) == 3 && (BASES[b][B_CLASS] == CL_SHOTGUN || BASES[b][B_ID] == CSW_FAMAS || BASES[b][B_ID] == CSW_GALIL))
	{
		set_pev(id, pev_waterlevel, 2);
		set_ent_data(id, "CBasePlayer", "m_bCanShoot", true);
		g_dry[id] = true;
	}
	/* (a shield going up stops a reload: the game takes the wait away, which isn't the end of it) */
	if (get_pdata_int(ent, m_fInReload, XW) && (pev(id, pev_button) & IN_ATTACK2) && cs_get_user_shield(id))
		return HAM_IGNORED;
	if (BASES[b][B_CLASS] == CL_SHOTGUN)
		return HAM_IGNORED;
	if (get_pdata_int(ent, m_fInReload, XW) && get_pdata_float(id, m_flNextAttack, XP) <= 0.0)
	{
		new clip = get_pdata_int(ent, m_iClip, XW);
		new ammo = cs_get_user_bpammo(id, BASES[b][B_ID]);
		new take = min(g_clip[w] - clip, ammo);
		if (take > 0)
		{
			set_pdata_int(ent, m_iClip, clip + take, XW);
			cs_set_user_bpammo(id, BASES[b][B_ID], ammo - take);
		}
		set_pdata_int(ent, m_fInReload, 0, XW);
		if (get_pcvar_num(g_cDebug))
			log_amx("[weapons] reloaded %s by %d clip %d", g_name[w], id, clip + take);
	}
	return HAM_IGNORED;
}

public ham_postframe_post(ent)
{
	new id = custom_of(ent) < 0 ? 0 : get_pdata_cbase(ent, m_pPlayer, XW);
	if (1 <= id <= MaxClients && g_dry[id])
	{
		g_dry[id] = false;
		set_pev(id, pev_waterlevel, 3);
	}
	return HAM_IGNORED;
}

/* ReGameDLL drops the right button of every gun that has none of its own (the Deagle, the SMGs, the
   AK...), so SecondaryAttack never comes for a weapon built on one: from here, for every base. The
   button's taken as the game takes it, so a base that has one doesn't do it twice */
stock own_secondary(ent, w, id)
{
	if (!(pev(id, pev_button) & IN_ATTACK2) || is_user_bot(id))
		return;
	new b = g_base[w];
	if (!g_bhn[BHI(w, TRG_SECONDARY)] && !g_pRemote[w]
		&& (!g_zoom[w] || BASES[b][B_CLASS] == CL_SNIPER || BASES[b][B_ID] == CSW_AUG || BASES[b][B_ID] == CSW_SG552))
		return;
	if (get_pdata_int(ent, m_fInReload, XW) || get_pdata_float(id, m_flNextAttack, XP) > 0.0 || get_pdata_float(ent, m_flNextSecondaryAttack, XW) > 0.0
		|| get_ent_data(id, "CBasePlayer", "m_bIsDefusing"))
		return;
	ham_secondary(ent);
	set_pev(id, pev_button, pev(id, pev_button) & ~IN_ATTACK2);
}

/* ---- the right button: the weapon's alt-fire behaviors, a remote charge's detonation, or zoom ---- */
public ham_secondary(ent)
{
	new w = custom_of(ent);
	if (w < 0)
		return HAM_IGNORED;
	new b = g_base[w];
	new id = get_pdata_cbase(ent, m_pPlayer, XW);
	if (!is_user_alive(id))
		return HAM_IGNORED;
	if (g_bhn[BHI(w, TRG_SECONDARY)] || g_pRemote[w])
	{
		/* (a bot's right button is its own habit, not a choice: alt-fire behaviors - a translocator's
		   teleport - only from players) */
		if (is_user_bot(id))
			return HAM_SUPERCEDE;
		set_pdata_float(ent, m_flNextSecondaryAttack, g_altRate[w], XW);
		new Float:now = get_gametime();
		if (now < g_altNext[id])
			return HAM_SUPERCEDE;
		g_altNext[id] = now + g_altRate[w];
		new Float:at[3], hit, Float:aim[3];
		aim_end(id, at, hit);
		aim_dir(id, 0.0, 0.0, aim);
		lsfx_shot(id);
		if (!trigger(w, TRG_SECONDARY, id, (1 <= hit <= MaxClients) ? hit : 0, 0, at, aim) && g_pRemote[w])
		{
			/* a remote weapon without alt-fire behaviors: alt fire sets its charges off */
			new ab[LsAb], ctx[LsAbCtx];
			lsab_defaults(ab, LSAB_DETONATE);
			ctx[LSAB_OWNER] = id;
			run_behavior(w, TRG_SECONDARY, ab, ctx);
		}
		return HAM_SUPERCEDE;
	}
	/* the bases with a scope keep it; a weapon with zoom 0 on them has none */
	if (BASES[b][B_CLASS] == CL_SNIPER || BASES[b][B_ID] == CSW_AUG || BASES[b][B_ID] == CSW_SG552)
		return g_zoom[w] ? HAM_IGNORED : HAM_SUPERCEDE;
	/* (a pistol with no right button of its own raises the shield) */
	if (!g_zoom[w])
		return cs_get_user_shield(id) ? HAM_IGNORED : HAM_SUPERCEDE;
	new z = cs_get_user_zoom(id);
	if (z == CS_SET_NO_ZOOM)
		cs_set_user_zoom(id, g_zoom[w] == 2 ? CS_SET_FIRST_ZOOM : CS_SET_AUGSG552_ZOOM, 1);
	else if (z == CS_SET_FIRST_ZOOM && g_zoom[w] == 2)
		cs_set_user_zoom(id, CS_SET_SECOND_ZOOM, 1);
	else
		cs_set_user_zoom(id, CS_RESET_ZOOM, 1);
	set_pdata_float(ent, m_flNextSecondaryAttack, 0.3, XW);
	return HAM_SUPERCEDE;
}

/* ---- the w_ model on the ground ---- */
public fm_setmodel(ent, const model[])
{
	if (!pev_valid(ent) || !equal(model, "models/w_", 9))
		return FMRES_IGNORED;
	new cls[12];
	pev(ent, pev_classname, cls, charsmax(cls));
	if (!equal(cls, "weaponbox"))
		return FMRES_IGNORED;
	for (new b = 0; b < sizeof BASES; b++)
	{
		new wcls[24];
		formatex(wcls, charsmax(wcls), "weapon_%s", BASES[b][B_NAME]);
		new e = engfunc(EngFunc_FindEntityByString, -1, "classname", wcls);
		while (e > 0)
		{
			if (pev(e, pev_owner) == ent)
			{
				new w = custom_of(e);
				if (w >= 0 && g_wmodel[w][0])
				{
					engfunc(EngFunc_SetModel, ent, g_wmodel[w]);
					return FMRES_SUPERCEDE;
				}
				return FMRES_IGNORED;
			}
			e = engfunc(EngFunc_FindEntityByString, e, "classname", wcls);
		}
	}
	return FMRES_IGNORED;
}

/* ======================================================================================== */
/* ---- kills, spawns, rounds ---- */

public ham_killed(victim, killer, gib)
{
	if (!(1 <= victim <= MaxClients))
		return HAM_IGNORED;
	lsab_reset(victim);
	g_charging[victim] = false;
	arrayset(g_carry[victim], 0, MAX_W);
	new w = -1;
	if (1 <= killer <= MaxClients)
	{
		if (g_lastHitAt[victim] > get_gametime() - 0.2)
			w = g_lastW[victim];
		else if (killer != victim)
		{
			new h = in_hand(killer);
			if (h >= 0 && g_lastHitAt[victim] > get_gametime() - 6.0 && g_lastW[victim] == h)
				w = h;
		}
	}
	g_lastHitAt[victim] = 0.0;
	if (w < 0 || killer == victim)
		return HAM_IGNORED;
	new head = get_pdata_int(victim, m_LastHitGroup, XP) == HIT_HEAD;
	/* the kill feed shows the base's icon (the client's hud.txt can't get new ones); the log and
	   the one who died get the weapon's name */
	new kn[32], vn[32], ka[32], va[32], kt[16], vt[16];
	get_user_name(killer, kn, charsmax(kn));
	get_user_name(victim, vn, charsmax(vn));
	get_user_authid(killer, ka, charsmax(ka));
	get_user_authid(victim, va, charsmax(va));
	get_user_team(killer, kt, charsmax(kt));
	get_user_team(victim, vt, charsmax(vt));
	log_message("^"%s<%d><%s><%s>^" triggered ^"lsw_kill^" against ^"%s<%d><%s><%s>^" (weapon ^"lsw_%s^") (headshot ^"%d^")",
		kn, get_user_userid(killer), ka, kt, vn, get_user_userid(victim), va, vt, g_name[w], head);
	if (!is_user_bot(victim))
		client_print(victim, print_center, "%L", victim, "LSW_KILLED_BY", kn, g_disp[w]);
	/* the kill's and headshot's effects, then on_kill */
	new Float:at[3], Float:none[3];
	pev(victim, pev_origin, at);
	lsfx_shot(killer);
	play_fx(w, FXE_KILL, at, at, 0, killer, victim, none);
	if (head)
		play_fx(w, FXE_HEADSHOT, at, at, 0, killer, victim, none);
	trigger(w, TRG_KILL, killer, victim, 0, at, none);
	g_killW[killer] = w;
	g_killAt[killer] = get_gametime();
	new r;
	ExecuteForward(g_fwKill, r, killer, victim, w, head);
	return HAM_IGNORED;
}

/* (replays and stats: the custom weapon a player just killed with as lsw_<name>; 0 otherwise) */
public api_kill_weapon_id(killer, out[], len)
{
	out[0] = 0;
	if (!(1 <= killer <= MaxClients) || get_gametime() - g_killAt[killer] > 1.0 || !(0 <= g_killW[killer] < g_n))
		return 0;
	formatex(out, len, "lsw_%s", g_name[g_killW[killer]]);
	return 1;
}

/* (bot chat, the AI Conversation card, stats: the custom weapon a player just killed with, by
   its shown name; 0 when the last kill wasn't one, or was over a second ago) */
public api_kill_weapon(killer, out[], len)
{
	out[0] = 0;
	if (!(1 <= killer <= MaxClients) || get_gametime() - g_killAt[killer] > 1.0 || !(0 <= g_killW[killer] < g_n))
		return 0;
	copy(out, len, g_disp[g_killW[killer]]);
	return 1;
}

/* every player's damage taken: a shield in front takes its share, a power-up multiplies */
public ham_takedamage(victim, inflictor, attacker, Float:damage, bits)
{
	new Float:d = damage;
	if (1 <= victim <= MaxClients)
		g_hurtAt[victim] = get_gametime();
	if (1 <= attacker <= MaxClients && attacker != victim)
		d *= lsab_power_now(attacker);
	if (1 <= victim <= MaxClients && pev_valid(inflictor))
	{
		new Float:from[3];
		pev(is_user_connected(attacker) ? attacker : inflictor, pev_origin, from);
		d = lsab_shielded(victim, d, from);
	}
	if (d != damage)
	{
		SetHamParamFloat(4, d);
		return HAM_HANDLED;
	}
	return HAM_IGNORED;
}

/* freeze, slow and speed-ups on whatever's in hand */
public ham_resetspeed_post(id)
{
	if (!is_user_alive(id))
		return HAM_IGNORED;
	new Float:m;
	pev(id, pev_maxspeed, m);
	new Float:s = lsab_speed(id, m);
	if (s != m)
		set_pev(id, pev_maxspeed, s);
	return HAM_IGNORED;
}

public ham_spawn_post(id)
{
	if (!is_user_alive(id))
		return HAM_IGNORED;
	g_held[id] = false;
	g_burstLeft[id] = 0;
	g_charging[id] = false;
	g_shotMul[id] = 1.0;
	lsab_reset(id);
	remove_task(TASK_SPAWN + id);
	/* a bot buys a useful item just after its guns and armor (the brain buys those at once) */
	remove_task(TASK_BOTITEMS + id);
	if (is_user_bot(id))
		set_task(random_float(0.8, 1.8), "task_bot_items", TASK_BOTITEMS + id);
	else if (g_stockGive[0])
		/* after the mode's own loadout */
		set_task(0.4, "task_stock_give", TASK_STOCKGIVE + id);
	else if (!g_hinted[id] && !task_exists(TASK_HINT + id))
		set_task(4.0, "task_hint", TASK_HINT + id);
	for (new w = 0; w < g_n; w++)
		if (g_offer[w] && g_give[w] == GIVE_SPAWN)
		{
			/* after the mode's own loadout */
			set_task(0.3, "task_spawn_give", TASK_SPAWN + id);
			break;
		}
	return HAM_IGNORED;
}

/* once a map, when there's something for their team to buy: how */
public task_hint(id)
{
	id -= TASK_HINT;
	if (!is_user_connected(id) || is_user_bot(id) || is_user_hltv(id) || g_hinted[id])
		return;
	new team = get_user_team(id);
	for (new w = 0; w < g_n; w++)
		if (g_offer[w] && g_give[w] == GIVE_BUY && (!g_offerTeam[w] || g_offerTeam[w] == team))
		{
			g_hinted[id] = true;
			client_print(id, print_chat, "%s", ls_cmd_text(id, "LSW_HINT"));
			return;
		}
}

public task_stock_give(task)
{
	new id = task - TASK_STOCKGIVE;
	if (!g_stockGive[0] || !is_user_alive(id) || is_user_bot(id))
		return;
	stock_give(id, g_stockGive);
	g_stockGive[0] = 0;
}

/* a stock weapon in the player's hands: the gun in its slot is dropped first (a second rifle
   wouldn't be picked up), then it's the one held */
#define STOCK_PRIMARY ((1 << CSW_SCOUT) | (1 << CSW_XM1014) | (1 << CSW_MAC10) | (1 << CSW_AUG) | (1 << CSW_UMP45) | (1 << CSW_SG550) | (1 << CSW_GALIL) | (1 << CSW_FAMAS) | (1 << CSW_AWP) | (1 << CSW_MP5NAVY) | (1 << CSW_M249) | (1 << CSW_M3) | (1 << CSW_M4A1) | (1 << CSW_TMP) | (1 << CSW_G3SG1) | (1 << CSW_SG552) | (1 << CSW_AK47) | (1 << CSW_P90))
#define STOCK_PISTOL ((1 << CSW_P228) | (1 << CSW_ELITE) | (1 << CSW_FIVESEVEN) | (1 << CSW_USP) | (1 << CSW_GLOCK18) | (1 << CSW_DEAGLE))
stock stock_give(id, const name[])
{
	new wid = get_weaponid(name);
	if (wid <= 0)
		return;
	if (!user_has_weapon(id, wid))
	{
		new bits = ((1 << wid) & STOCK_PRIMARY) ? STOCK_PRIMARY : ((1 << wid) & STOCK_PISTOL) ? STOCK_PISTOL : 0;
		if (bits)
		{
			new list[32], n, cls[32];
			get_user_weapons(id, list, n);
			for (new i = 0; i < n; i++)
				if ((1 << list[i]) & bits)
				{
					get_weaponname(list[i], cls, charsmax(cls));
					engclient_cmd(id, "drop", cls);
				}
		}
		give_item(id, name);
	}
	engclient_cmd(id, name);
}

public task_spawn_give(task)
{
	new id = task - TASK_SPAWN;
	if (!is_user_alive(id))
		return;
	new team = get_user_team(id);
	for (new w = 0; w < g_n; w++)
		if (g_offer[w] && g_give[w] == GIVE_SPAWN && (!g_offerTeam[w] || g_offerTeam[w] == team) && !has_custom(id, w))
			give_weapon(id, w);
}

/* a mode that strips and equips players itself (Jailbreak's guards) hands them their spawn weapons */
public api_spawn_give(id)
{
	task_spawn_give(TASK_SPAWN + id);
	return 1;
}


/* ======================================================================================== */
/* ---- items and power-ups (kind = item): on touch at once, or carried and used ---- */

/* an item to a player: a touch item works now, a carried one goes in the pocket. 1: had */
stock give_item_w(id, w)
{
	if (!is_user_alive(id))
		return 0;
	if (g_itemHow[w] == ITEM_CARRY)
	{
		new most = max(g_clip[w], 1);
		if (g_carry[id][w] >= most)
			return 0;
		g_carry[id][w]++;
		emit_sound(id, CHAN_ITEM, "items/gunpickup2.wav", VOL_NORM, ATTN_NORM, 0, PITCH_NORM);
		if (!is_user_bot(id))
			client_print(id, print_center, "%s", ls_cmd_text(id, "LSW_ITEM_GOT", g_disp[w]));
		g_hudNext[id] = 0.0;
		return 1;
	}
	return use_item(id, w) ? 1 : 0;
}

/* an item's behaviors on its player (on_pickup for touch items, on_use for carried ones) */
stock use_item(id, w)
{
	new Float:at[3], Float:up[3] = { 0.0, 0.0, 1.0 };
	pev(id, pev_origin, at);
	lsfx_shot(id);
	new t = g_itemHow[w] == ITEM_CARRY ? TRG_USE : TRG_PICKUP;
	/* (an item without behaviors on its trigger: those of the other one) */
	if (!g_bhn[BHI(w, t)])
		t = t == TRG_USE ? TRG_PICKUP : TRG_USE;
	new ran = trigger(w, t, id, id, 0, at, up);
	if (!ran)
		return 0;
	play_fx(w, FXE_FIRE, at, at, id, id, id, up);
	if (g_sndUse[w][0])
		emit_sound(id, CHAN_ITEM, g_sndUse[w], VOL_NORM, ATTN_NORM, 0, PITCH_NORM);
	else
		emit_sound(id, CHAN_ITEM, "items/smallmedkit1.wav", VOL_NORM, ATTN_NORM, 0, PITCH_NORM);
	new r;
	ExecuteForward(g_fwItem, r, id, w, t == TRG_USE);
	if (get_pcvar_num(g_cDebug))
		log_amx("[weapons] item %s on %d (%d behaviors)", g_name[w], id, ran);
	g_hudNext[id] = 0.0;
	return 1;
}

/* the first carried item (or one by name) used */
public cmd_use(id)
{
	if (!is_user_alive(id))
		return PLUGIN_HANDLED;
	new arg[32], want = -1;
	read_argv(1, arg, charsmax(arg));
	if (arg[0])
		want = find_weapon(arg);
	use_carried(id, want);
	return PLUGIN_HANDLED;
}

stock use_carried(id, want)
{
	for (new w = 0; w < g_n; w++)
	{
		if (g_kind[w] != KIND_ITEM || g_carry[id][w] <= 0 || (want >= 0 && w != want))
			continue;
		if (use_item(id, w))
		{
			g_carry[id][w]--;
			return 1;
		}
		/* (nothing to do now, e.g. full health: kept) */
		if (!is_user_bot(id))
			client_print(id, print_center, "%L", id, "LSW_ITEM_NOT_NOW", g_disp[w]);
		return 0;
	}
	return 0;
}

stock bool:carries_any(id)
{
	for (new w = 0; w < g_n; w++)
		if (g_kind[w] == KIND_ITEM && g_carry[id][w] > 0)
			return true;
	return false;
}

/* the use key uses a carried item only on a quick double tap, and never when the key may mean
   something else: facing any entity, near a planted bomb, a hostage, a ball (SoccerJam), a
   mounted gun or a vehicle, or riding one. say /use and lsw_use always work. */
stock bool:use_free(id)
{
	/* riding or driving something (its view is another entity's, or it's parented) */
	if (pev(id, pev_aiment) > 0 || pev(id, pev_movetype) == MOVETYPE_FOLLOW)
		return false;
	new Float:src[3], Float:ofs[3], Float:dir[3], Float:end[3];
	pev(id, pev_origin, src);
	pev(id, pev_view_ofs, ofs);
	for (new i = 0; i < 3; i++)
		src[i] += ofs[i];
	aim_dir(id, 0.0, 0.0, dir);
	for (new i = 0; i < 3; i++)
		end[i] = src[i] + dir[i] * 96.0;
	engfunc(EngFunc_TraceLine, src, end, DONT_IGNORE_MONSTERS, id, 0);
	new hit = get_tr2(0, TR_pHit);
	/* (any entity in front: a door, a button, a hostage, a gun, a vehicle, a player...) */
	if (hit > 0 && pev_valid(hit))
		return false;
	static const NEAR[][] = { "grenade", "hostage_entity", "monster_scientist", "func_tank", "func_tankmortar", "func_vehicle",
		"func_pushable", "func_button", "func_door", "func_rot_button", "momentary_rot_button", "ls_vehicle", "ls_mounted", "lsg_ball", "sj_ball", "soccerjam", "ball" };
	new e = -1;
	while ((e = engfunc(EngFunc_FindEntityInSphere, e, src, 140.0)) > 0)
	{
		if (!pev_valid(e) || e == id)
			continue;
		new cls[32];
		pev(e, pev_classname, cls, charsmax(cls));
		for (new k = 0; k < sizeof NEAR; k++)
			if (equal(cls, NEAR[k]) || (k >= 13 && containi(cls, NEAR[k]) >= 0) || containi(cls, "vehicle") >= 0 || containi(cls, "mounted") >= 0)
			{
				/* a grenade counts only when it's the planted bomb */
				if (k == 0)
				{
					new m[32];
					pev(e, pev_model, m, charsmax(m));
					if (containi(m, "c4") < 0)
						continue;
				}
				return false;
			}
	}
	return true;
}

/* a bot uses a carried item when it helps: healing when hurt, armor when it has little, a
   power-up (damage, speed, invisible, shield) when it's in a fight (hurt in the last 2 s) */
/* a bot's remote charges (alt fire sets them off; a bot's alt fire is never taken): one goes off when
   an enemy is in its blast and the bot isn't */
stock bot_remote(id)
{
	for (new i = g_nProjs - 1; i >= 0; i--)
	{
		new e = g_projs[i];
		if (!proj_ok(e) || pev(e, pev_owner) != id)
			continue;
		new pw = pev(e, pev_iuser1);
		if (!(0 <= pw < g_n) || !g_pRemote[pw] || g_bhn[BHI(pw, TRG_SECONDARY)])
			continue;
		new Float:at[3], Float:o[3], Float:r = floatmax(g_fxRadius[pw], 96.0);
		pev(e, pev_origin, at);
		pev(id, pev_origin, o);
		if (get_distance_f(at, o) < r)
			continue;
		for (new p = 1; p <= MaxClients; p++)
		{
			if (p == id || !is_user_alive(p) || !lsab_may_hurt(p, id))
				continue;
			pev(p, pev_origin, o);
			if (get_distance_f(at, o) < r * 0.8)
			{
				proj_impact(e, 0, Float:{ 0.0, 0.0, 1.0 });
				break;
			}
		}
	}
}

stock bot_items(id, Float:now)
{
	bot_remote(id);
	new Float:hp, Float:ar;
	pev(id, pev_health, hp);
	pev(id, pev_armorvalue, ar);
	new bool:fight = now - g_hurtAt[id] < 2.0;
	for (new w = 0; w < g_n; w++)
	{
		if (g_kind[w] != KIND_ITEM || g_carry[id][w] <= 0)
			continue;
		new i = BHI(w, TRG_USE);
		if (!g_bhn[i])
			i = BHI(w, TRG_PICKUP);
		new bool:helps = false;
		for (new k = 0; k < g_bhn[i] && !helps; k++)
		{
			switch (g_bh[i][k][LSAB_KIND])
			{
				case LSAB_HEAL: helps = hp <= 55.0;
				case LSAB_ARMOR: helps = ar < 40.0;
				case LSAB_POWER, LSAB_SPEED, LSAB_INVISIBLE, LSAB_SHIELD, LSAB_JETPACK, LSAB_SCREAM, LSAB_AURA: helps = fight;
				case LSAB_AMMO: helps = true;
			}
		}
		if (helps && use_item(id, w))
		{
			g_carry[id][w]--;
			return;
		}
	}
}

/* the HUD line: carried items and running power-ups with their seconds */
stock show_hud(id)
{
	if (is_user_bot(id) || !is_user_alive(id))
		return;
	new line[192], len = 0;
	for (new w = 0; w < g_n; w++)
		if (g_kind[w] == KIND_ITEM && g_carry[id][w] > 0)
			len += formatex(line[len], charsmax(line) - len, "%s x%d^n", g_disp[w], g_carry[id][w]);
	static const KINDS[] = { LSAB_POWER, LSAB_SPEED, LSAB_INVISIBLE, LSAB_SHIELD, LSAB_GRAVITY };
	static const KEYS[][] = { "LSW_HUD_POWER", "LSW_HUD_SPEED", "LSW_HUD_INVISIBLE", "LSW_HUD_SHIELD", "LSW_HUD_GRAVITY" };
	for (new k = 0; k < sizeof KINDS; k++)
	{
		new Float:left = lsab_left(id, KINDS[k]);
		if (left > 0.0)
			len += formatex(line[len], charsmax(line) - len, "%L %d^n", id, KEYS[k], floatround(left, floatround_ceil));
	}
	if (!len)
		return;
	set_hudmessage(120, 220, 255, 0.02, 0.62, 0, 0.0, 1.1, 0.0, 0.0, -1);
	ShowSyncHudMsg(id, g_hudSync, "%s", line);
}

/* ======================================================================================== */
/* ---- every frame: behaviors over time, held and timer triggers, charged shots, the HUD ---- */

public server_frame()
{
	if (!g_n)
		return;
	/* (a run time error inside a trigger leaves it high) */
	g_trDepth = 0;
	lsab_think();
	new Float:now = get_gametime();
	for (new id = 1; id <= MaxClients; id++)
	{
		if (!is_user_alive(id))
			continue;
		new buttons = pev(id, pev_button);
		/* the use key on nothing usable: a carried item */
		if ((buttons & IN_USE) && !g_useHeld[id] && carries_any(id))
		{
			/* a second tap within a third of a second */
			if (now - g_useTap[id] <= 0.35 && use_free(id))
			{
				g_useTap[id] = 0.0;
				use_carried(id, -1);
			}
			else
				g_useTap[id] = now;
		}
		g_useHeld[id] = (buttons & IN_USE) != 0;
		if (is_user_bot(id) && now >= g_botItemNext[id])
		{
			g_botItemNext[id] = now + 0.5;
			bot_items(id, now);
		}
		if (now >= g_hudNext[id])
		{
			g_hudNext[id] = now + 1.0;
			show_hud(id);
		}
		new ent = active_item(id), w = custom_of(ent);
		if (w < 0)
		{
			g_charging[id] = false;
			continue;
		}
		/* a charged shot goes when the trigger is let go (a bot lets go when it's full) */
		if (g_charging[id] && g_chargeTime[w] <= 0.0)
			g_charging[id] = false;
		if (g_charging[id])
		{
			new Float:held = now - g_chargeAt[id];
			if (!(buttons & IN_ATTACK) || (is_user_bot(id) && held >= g_chargeTime[w]))
			{
				g_charging[id] = false;
				g_shotMul[id] = 1.0 + (g_chargeMult[w] - 1.0) * floatmin(held / g_chargeTime[w], 1.0);
				g_chargeGo[id] = true;
				g_held[id] = false;
				ExecuteHamB(Ham_Weapon_PrimaryAttack, ent);
				g_chargeGo[id] = false;
				g_shotMul[id] = 1.0;
			}
			else if (!is_user_bot(id) && now >= g_heldNext[id])
				client_print(id, print_center, "%L", id, "LSW_CHARGE", floatround(floatmin(held / g_chargeTime[w], 1.0) * 100.0));
		}
		if (now >= g_heldNext[id])
		{
			g_heldNext[id] = now + 0.1;
			/* (a bot holds the trigger to fight: a gadget's or a movement tool's held power isn't for that) */
			if ((buttons & IN_ATTACK) && g_bhn[BHI(w, TRG_HELD)] && !(is_user_bot(id) && g_role[w] != ROLE_GUN))
			{
				new Float:at[3], hit, Float:aim[3];
				aim_end(id, at, hit);
				aim_dir(id, 0.0, 0.0, aim);
				trigger(w, TRG_HELD, id, (1 <= hit <= MaxClients) ? hit : 0, 0, at, aim);
			}
		}
		if (g_bhn[BHI(w, TRG_TIMER)] && now >= g_timerNext[id])
		{
			g_timerNext[id] = now + g_timer[w];
			new Float:at[3], Float:up[3] = { 0.0, 0.0, 1.0 };
			pev(id, pev_origin, at);
			trigger(w, TRG_TIMER, id, 0, 0, at, up);
		}
	}
}

/* a new round's freeze time: the buy time is open again, and what the last round left flying,
   stuck or waiting (rockets, mines, charges) is gone, as the game's own grenades are */
public ev_new_round()
{
	g_roundStart = get_gametime();
	new e = -1;
	while ((e = engfunc(EngFunc_FindEntityByString, e, "classname", "lsw_proj")) > 0)
		proj_remove(e);
	g_nProjs = 0;
}

public ev_round_start()
{
	g_roundStart = get_gametime();
	g_balRound++;
}

/* ======================================================================================== */
/* ---- the weapon balance test (docs/WEAPONS.md §7.10; the app's health/balance.rs reads it back) ----
   lsw_balance "<custom> <stock> [stock...]": every round, one side holds the custom weapon and the
   other one stock weapon, and nothing else in that slot. Round n (counted from the map's first):
   the Terrorists hold the custom weapon on odd rounds, the CTs on even ones; the stock weapon is
   the ((n - 1) / 2)th of the list, so each one meets the custom weapon from both sides. A bot that
   buys or picks up something else gets its loadout back within a second. */

stock bal_stock(n, out[], len)
{
	new list[160], word[24], i = 0, want;
	get_pcvar_string(g_cBalance, list, charsmax(list));
	/* (the first word is the custom weapon) */
	argbreak(list, word, charsmax(word), list, charsmax(list));
	new count = 0, tmp[160];
	copy(tmp, charsmax(tmp), list);
	while (tmp[0])
	{
		argbreak(tmp, word, charsmax(word), tmp, charsmax(tmp));
		if (word[0])
			count++;
	}
	if (!count)
		return 0;
	want = ((max(n, 1) - 1) / 2) % count;
	while (list[0])
	{
		argbreak(list, word, charsmax(word), list, charsmax(list));
		if (!word[0])
			continue;
		if (i++ == want)
		{
			copy(out, len, word);
			return 1;
		}
	}
	return 0;
}

public task_balance()
{
	new list[160], name[25];
	get_pcvar_string(g_cBalance, list, charsmax(list));
	if (!list[0])
		return;
	argbreak(list, name, charsmax(name), list, charsmax(list));
	new w = find_weapon(name);
	new stk[24];
	if (w < 0 || !bal_stock(g_balRound, stk, charsmax(stk)))
	{
		static Float:said;
		if (get_gametime() > said)
		{
			log_amx("[weapons] lsw_balance: %s isn't a custom weapon here, or no stock weapon was named", name);
			said = get_gametime() + 60.0;
		}
		return;
	}
	new b = base_by_name(stk);
	if (b < 0)
		return;
	new side = (g_balRound % 2 == 1) ? 1 : 2;
	for (new id = 1; id <= MaxClients; id++)
	{
		if (!is_user_alive(id))
			continue;
		new team = get_user_team(id);
		if (team != 1 && team != 2)
			continue;
		if (team == side)
		{
			if (!has_custom(id, w))
			{
				give_weapon(id, w, true);
				if (get_pcvar_num(g_cDebug))
					log_amx("[weapons] balance round %d: %d gets %s", g_balRound, id, g_name[w]);
			}
			continue;
		}
		/* the stock side: that weapon, unmarked (not a custom one on the same base) */
		new e = weapon_ent(id, BASES[b][B_ID]);
		if (e && custom_of(e) < 0)
			continue;
		strip_slot(id, BASES[b][B_SLOT]);
		new cls[24];
		formatex(cls, charsmax(cls), "weapon_%s", BASES[b][B_NAME]);
		give_item(id, cls);
		cs_set_user_bpammo(id, BASES[b][B_ID], BASES[b][B_MAX]);
		engclient_cmd(id, cls);
		if (get_pcvar_num(g_cDebug))
			log_amx("[weapons] balance round %d: %d gets %s", g_balRound, id, stk);
	}
}

/* each bot: with money to spare, a carried item it'd want (healing or armor; a power-up for the
   bolder ones), the way it takes grenades. Its own taste decides how often (made once a map) */
public task_bot_items(task)
{
	new id = task - TASK_BOTITEMS;
	{
		if (!is_user_alive(id) || !is_user_bot(id))
			return;
		if (g_botTaste[id] <= 0.0)
			g_botTaste[id] = random_float(0.25, 0.95);
		new money = cs_get_user_money(id);
		if (get_pcvar_num(g_cDebug))
			log_amx("[weapons] bot %d items: money %d taste %.2f", id, money, g_botTaste[id]);
		for (new w = 0; w < g_n; w++)
		{
			if (g_kind[w] != KIND_ITEM || g_itemHow[w] != ITEM_CARRY || !g_offer[w] || g_give[w] != GIVE_BUY || g_carry[id][w] > 0)
				continue;
			new i = BHI(w, TRG_USE), want = 0;
			for (new k = 0; k < g_bhn[i]; k++)
			{
				switch (g_bh[i][k][LSAB_KIND])
				{
					case LSAB_HEAL, LSAB_ARMOR: want = 2;
					case LSAB_POWER, LSAB_SPEED, LSAB_INVISIBLE, LSAB_SHIELD, LSAB_AMMO: want = max(want, 1);
				}
			}
			/* (money left for next round: 1000 kept; a power-up only for the bolder tastes) */
			if (!want || money - g_price[w] < 1000 || random_float(0.0, 1.0) > g_botTaste[id] * (want == 2 ? 1.0 : 0.6))
				continue;
			if (buy(id, w, true))
			{
				money = cs_get_user_money(id);
				if (get_pcvar_num(g_cDebug))
					log_amx("[weapons] bot %d bought item %s", id, g_name[w]);
			}
		}
	}
}

stock bool:has_custom(id, w)
{
	if (g_kind[w] == KIND_ITEM)
		return g_carry[id][w] > 0;
	new e = weapon_ent(id, BASES[g_base[w]][B_ID]);
	return custom_of(e) == w;
}

/* ======================================================================================== */
/* ---- buying ---- */

/* 0: can buy; else a reason (dictionary key) */
stock why_not(id, w, price, reason[], len)
{
	reason[0] = 0;
	if (!is_user_alive(id))
		return copy(reason, len, "LSW_NOT_ALIVE");
	if (!g_offer[w] || g_give[w] == GIVE_OFF)
		return copy(reason, len, "LSW_NOT_HERE");
	if (g_offerTeam[w] && g_offerTeam[w] != get_user_team(id))
		return copy(reason, len, "LSW_OTHER_TEAM");
	if (!get_pcvar_num(g_cAnywhere) && !free_mode())
	{
		if (!cs_get_user_buyzone(id))
			return copy(reason, len, "LSW_NO_BUYZONE");
		new Float:bt = get_cvar_float("mp_buytime") * 60.0;
		if (bt > 0.0 && g_roundStart > 0.0 && get_gametime() - g_roundStart > bt)
			return copy(reason, len, "LSW_BUYTIME");
	}
	if (cs_get_user_money(id) < price)
		return copy(reason, len, "LSW_NO_MONEY");
	return 0;
}

/* a weapon or item was bought and paid for (not its ammo): Game Mode Studio's On Custom Weapon
   Bought, the price as its number */
stock tell_bought(id, w, price)
{
	if (g_fwEvBought <= 0)
		return;
	new r, Float:o[3], Float:none[3];
	pev(id, pev_origin, o);
	ExecuteForward(g_fwEvBought, r, g_name[w], w, id, id, 0, PrepareArray(_:o, 3), PrepareArray(_:none, 3), float(price));
}

stock buy(id, w, bool:quiet)
{
	if (!(0 <= w < g_n))
		return 0;
	new reason[32], price = free_mode() ? 0 : g_price[w];
	if (why_not(id, w, price, reason, charsmax(reason)))
	{
		if (!quiet && !is_user_bot(id))
			client_print(id, print_center, "%L", id, reason);
		if (get_pcvar_num(g_cDebug))
			log_amx("[weapons] %d can't buy %s: %s", id, g_name[w], reason);
		return 0;
	}
	new r;
	ExecuteForward(g_fwBuy, r, id, w, price);
	if (r == PLUGIN_HANDLED)
		return 0;
	/* an item: in the pocket, or used at once (nothing to do now: not sold) */
	if (g_kind[w] == KIND_ITEM)
	{
		if (!give_item_w(id, w))
		{
			if (!quiet && !is_user_bot(id))
				client_print(id, print_center, "%L", id, "LSW_ITEM_NOT_NOW", g_disp[w]);
			return 0;
		}
		cs_set_user_money(id, cs_get_user_money(id) - price);
		tell_bought(id, w, price);
		return 1;
	}
	/* already holding it: ammo instead */
	if (has_custom(id, w))
	{
		new b = g_base[w];
		new ammo = cs_get_user_bpammo(id, BASES[b][B_ID]);
		if (ammo >= g_reserve[w] || cs_get_user_money(id) < g_ammoCost[w])
			return 0;
		cs_set_user_bpammo(id, BASES[b][B_ID], min(ammo + g_clip[w], g_reserve[w]));
		cs_set_user_money(id, cs_get_user_money(id) - g_ammoCost[w]);
		emit_sound(id, CHAN_ITEM, "items/9mmclip1.wav", VOL_NORM, ATTN_NORM, 0, PITCH_NORM);
		return 1;
	}
	/* one weapon a slot, as in the game: the one carried is dropped at the feet first (never just
	   taken), and the player's told which, or it looks like the new one ate it. One that can't be
	   dropped now: not sold */
	new slot = BASES[g_base[w]][B_SLOT], had = slot_weapon(id, slot), was[48];
	if (had)
	{
		new hw = custom_of(weapon_ent(id, had));
		if (hw >= 0)
			copy(was, charsmax(was), g_disp[hw]);
		else
		{
			get_weaponname(had, was, charsmax(was));
			copy(was, charsmax(was), was[7]);
			strtoupper(was);
		}
		drop_slot(id, slot);
		/* (a free weapon, or a knife, which nobody can drop: give_weapon takes it, as it did) */
		if (price > 0 && BASES[g_base[w]][B_ID] != CSW_KNIFE && slot_weapon(id, slot))
		{
			if (!quiet && !is_user_bot(id))
				client_print(id, print_center, "%L", id, "LSW_CANT_SWAP", was);
			return 0;
		}
	}
	if (!give_weapon(id, w))
		return 0;
	if (had && had != CSW_KNIFE && price > 0 && !is_user_bot(id))
		client_print(id, print_chat, "%L", id, "LSW_SWAPPED", was, g_disp[w]);
	cs_set_user_money(id, cs_get_user_money(id) - price);
	if (get_pcvar_num(g_cDebug))
		log_amx("[weapons] bought %s by %d for %d", g_name[w], id, price);
	tell_bought(id, w, price);
	return 1;
}

public cmd_menu(id)
{
	show_menu_w(id);
	return PLUGIN_HANDLED;
}

stock show_menu_w(id)
{
	if (!is_user_connected(id) || is_user_bot(id))
		return;
	new title[96];
	formatex(title, charsmax(title), "%L", id, "LSW_MENU_TITLE");
	new menu = menu_create(title, "menu_handler");
	new team = get_user_team(id), any = 0;
	for (new w = 0; w < g_n; w++)
	{
		if (!g_offer[w] || g_give[w] == GIVE_OFF || (g_offerTeam[w] && g_offerTeam[w] != team))
			continue;
		new item[96], info[8];
		if (free_mode())
			copy(item, charsmax(item), g_disp[w]);
		else
			formatex(item, charsmax(item), "%s \y$%d", g_disp[w], g_price[w]);
		num_to_str(w, info, charsmax(info));
		menu_additem(menu, item, info);
		any++;
	}
	if (!any)
	{
		menu_destroy(menu);
		client_print(id, print_chat, "%L", id, "LSW_NONE_HERE");
		return;
	}
	menu_display(id, menu);
}

public menu_handler(id, menu, item)
{
	if (item == MENU_EXIT)
	{
		menu_destroy(menu);
		return PLUGIN_HANDLED;
	}
	new info[8], access, cb;
	menu_item_getinfo(menu, item, access, info, charsmax(info), _, _, cb);
	menu_destroy(menu);
	buy(id, str_to_num(info), false);
	return PLUGIN_HANDLED;
}

public cmd_buy(id)
{
	new name[32];
	read_argv(1, name, charsmax(name));
	buy(id, find_weapon(name), false);
	return PLUGIN_HANDLED;
}

/* lsw_botbuy <bot> <number>: the brain's buy */
public cmd_botbuy()
{
	new a[8], b[8];
	read_argv(1, a, charsmax(a));
	read_argv(2, b, charsmax(b));
	new id = str_to_num(a);
	if (!(1 <= id <= MaxClients) || !is_user_alive(id))
		return PLUGIN_HANDLED;
	new w = isdigit(b[0]) ? str_to_num(b) : find_weapon(b);
	buy(id, w, true);
	return PLUGIN_HANDLED;
}

public cmd_give(id, level, cid)
{
	if (!cmd_access(id, level, cid, 2))
		return PLUGIN_HANDLED;
	new name[32], who[32];
	read_argv(1, name, charsmax(name));
	read_argv(2, who, charsmax(who));
	new w = find_weapon(name);
	if (w < 0 && equal(name, "weapon_", 7) && get_weaponid(name) > 0)
	{
		/* a stock weapon, for the first human (not "#1": a bot can have that userid): now when
		   they're alive, else at their next spawn */
		for (new p = 1; p <= MaxClients; p++)
			if (is_user_alive(p) && !is_user_bot(p) && !is_user_hltv(p))
			{
				stock_give(p, name);
				console_print(id, "[weapons] %s -> %d: now", name, p);
				return PLUGIN_HANDLED;
			}
		copy(g_stockGive, charsmax(g_stockGive), name);
		console_print(id, "[weapons] %s -> next spawn", name);
		return PLUGIN_HANDLED;
	}
	if (w < 0)
	{
		console_print(id, "[weapons] no weapon %s", name);
		return PLUGIN_HANDLED;
	}
	new target = id;
	if (who[0])
	{
		if (equal(who, "@all") || equal(who, "@bots"))
		{
			for (new p = 1; p <= MaxClients; p++)
				if (is_user_alive(p) && (who[1] == 'a' || is_user_bot(p)))
					give_weapon(p, w);
			return PLUGIN_HANDLED;
		}
		target = cmd_target(id, who, CMDTARGET_ALLOW_SELF);
	}
	if (target > 0)
		console_print(id, "[weapons] %s -> %d: %d", g_name[w], target, give_weapon(target, w));
	return PLUGIN_HANDLED;
}

public cmd_list(id, level, cid)
{
	if (!cmd_access(id, level, cid, 1))
		return PLUGIN_HANDLED;
	console_print(id, "[weapons] mode %s, %d weapons", g_modeId, g_n);
	for (new w = 0; w < g_n; w++)
		console_print(id, "%2d %-24s base %-9s %s dmg %.0f rate %.3f clip %d/%d spread %s %.1f x%d %s $%d team %d %s",
			w, g_name[w], BASES[g_base[w]][B_NAME], CLASS_WORDS[g_class[w]], g_damage[w], g_rate[w], g_clip[w], g_reserve[w],
			SPREAD_WORDS[g_spread[w]], g_spreadDeg[w], g_pellets[w], MODE_WORDS[g_mode[w]], g_price[w], g_offerTeam[w],
			g_offer[w] ? (g_give[w] == GIVE_SPAWN ? "spawn" : "buy") : "off");
	return PLUGIN_HANDLED;
}

public cmd_reload()
{
	read_mode_id();
	load_offer();
	tell_brain();
	server_print("[weapons] mode %s: the offer read again", g_modeId);
	return PLUGIN_HANDLED;
}

/* ======================================================================================== */
/* ---- the bots' brain (docs/WEAPONS.md §4) ---- */

stock tell_brain()
{
	if (!g_brain)
		return;
	/* (each line straight to the brain, run now, alone (ls_cmd.inc): two lines a weapon, some 230 letters,
	   queued with server_cmd overflow the engine's command buffer at about 70 weapons and the rest never
	   reached the brain; and running the whole queue would run a waiting map change inside this plugin. A brain
	   without ls_cmd gets them queued, as before) */
	ls_brain_now("ls_weapon clear");
	for (new w = 0; w < g_n; w++)
	{
		/* what a hit takes in all: a rocket's blast counts too, and half of a chain's first link */
		new Float:hit = g_damage[w];
		if (g_fx[w] == FX_EXPLODE && g_fxDamage[w] > 0.0)
			hit += g_fxDamage[w];
		if (g_chain[w] > 0)
			hit *= 1.0 + 0.5 * g_chainKeep[w];
		ls_brain_now("ls_weapon def %d %s class=%s dmg=%.1f pellets=%d rate=%.3f spread=%.2f range=%.0f rmod=%.3f clip=%d reload=%.2f proj=%.0f mode=%s cost=%d team=%d fx=%s fxr=%.0f role=%s kind=%s",
			w, BASES[g_base[w]][B_NAME], CLASS_WORDS[g_class[w]], hit, g_spread[w] == SP_PATTERN ? max(g_nPat[w], 1) : g_pellets[w],
			g_rate[w], g_spread[w] == SP_LASER ? 0.0 : g_spreadDeg[w], g_range[w], g_rangeMod[w], g_clip[w], g_reload[w],
			g_proj[w] != PJ_NONE ? g_projSpeed[w] : 0.0, MODE_WORDS[g_mode[w]], g_price[w], g_offerTeam[w], FX_WORDS[g_fx[w]], g_fxRadius[w], ROLE_WORDS[g_role[w]], KIND_WORDS[g_kind[w]]);
		ls_brain_now("ls_weapon offer %d %d", w, g_offer[w] && g_give[w] == GIVE_BUY ? 1 : 0);
	}
}

/* ======================================================================================== */
/* ---- natives ---- */

public n_count(plugin, params)
	return g_n;

public n_find(plugin, params)
{
	new name[40];
	get_string(1, name, charsmax(name));
	return find_weapon(name);
}

public n_name(plugin, params)
{
	new w = get_param(1);
	if (!(0 <= w < g_n))
		return 0;
	return set_string(2, g_name[w], get_param(3));
}

public n_display(plugin, params)
{
	new w = get_param(1);
	if (!(0 <= w < g_n))
		return 0;
	return set_string(2, g_disp[w], get_param(3));
}

public n_give(plugin, params)
	return give_weapon(get_param(1), get_param(2));

public n_strip(plugin, params)
{
	new id = get_param(1), w = get_param(2);
	if (!is_user_alive(id) || !(0 <= w < g_n))
		return 0;
	new e = weapon_ent(id, BASES[g_base[w]][B_ID]);
	if (custom_of(e) != w)
		return 0;
	strip_one(id, e);
	return 1;
}

public n_in_hand(plugin, params)
	return in_hand(get_param(1));

public n_has(plugin, params)
{
	new w = get_param(2);
	return (0 <= w < g_n) && is_user_alive(get_param(1)) && has_custom(get_param(1), w);
}

public Float:n_stat(plugin, params)
{
	new w = get_param(1);
	if (!(0 <= w < g_n))
		return 0.0;
	switch (get_param(2))
	{
		case 0: return g_damage[w];
		case 1: return g_head[w];
		case 2: return g_rangeMod[w];
		case 3: return g_range[w];
		case 4: return float(g_clip[w]);
		case 5: return float(g_reserve[w]);
		case 6: return g_rate[w];
		case 7: return g_reload[w];
		case 8: return g_recoil[w];
		case 9: return g_spread[w] == SP_LASER ? 0.0 : g_spreadDeg[w];
		case 10: return float(g_spread[w] == SP_PATTERN ? max(g_nPat[w], 1) : g_pellets[w]);
		case 11: return float(g_mode[w]);
		case 12: return float(g_burst[w]);
		case 13: return g_proj[w] != PJ_NONE ? g_projSpeed[w] : 0.0;
		case 14: return g_speed[w];
		case 15: return float(g_cost[w]);
		case 16: return float(g_ammoCost[w]);
		case 17: return float(g_team[w]);
		case 18: return float(BASES[g_base[w]][B_ID]);
		case 19: return float(g_class[w]);
		case 20: return float(g_price[w]);
		case 21: return g_offer[w] ? 1.0 : 0.0;
		case 22: return float(g_fx[w]);
		case 23: return g_fxRadius[w];
		case 24: return g_fxDamage[w];
	}
	return 0.0;
}

public n_buy(plugin, params)
	return buy(get_param(1), get_param(2), false);

public n_menu(plugin, params)
{
	show_menu_w(get_param(1));
	return 1;
}

stock bool:free_mode()
{
	new list[256];
	get_pcvar_string(g_cFree, list, charsmax(list));
	return in_list(list, g_modeId);
}

/* Deathmatch's /guns: how many this mode offers the player, and the menu (callfunc, no native) */
public api_offered_count(id)
{
	new team = is_user_connected(id) ? get_user_team(id) : 0, n = 0;
	for (new w = 0; w < g_n; w++)
		if (g_offer[w] && g_give[w] != GIVE_OFF && (!g_offerTeam[w] || g_offerTeam[w] == team))
			n++;
	return n;
}

public api_menu(id)
{
	show_menu_w(id);
	return 1;
}

/* other plugins (the ZP bridge, Jailbreak) by callfunc, no native needed: how many weapons, and
   one's name, shown name and [offered, price, team, class, slot] */
public api_count()
	return g_n;

public api_weapon(w, name[], disp[], info[])
{
	if (!(0 <= w < g_n))
		return 0;
	copy(name, 31, g_name[w]);
	copy(disp, 47, g_disp[w]);
	info[0] = g_offer[w] && g_give[w] != GIVE_OFF;
	info[1] = g_price[w];
	info[2] = g_offerTeam[w];
	info[3] = g_class[w];
	info[4] = BASES[g_base[w]][B_SLOT];
	return 1;
}

/* Jailbreak's custom weapon duel (last request): the weapons this mode offers that can fight one, a
   gun in hand (no item, part or gadget); their numbers in out, how many */
public api_lr_weapons(out[], max)
{
	new n = 0;
	for (new w = 0; w < g_n && n < max; w++)
		if (g_offer[w] && g_give[w] != GIVE_OFF && g_kind[w] != KIND_ITEM && !g_part[w] && g_role[w] == ROLE_GUN)
			out[n++] = w;
	return n;
}

/* Gun Game: a level's custom weapon in the base's place, and the base a custom weapon stands on */
public api_give_strip(id, const name[])
{
	new w = find_weapon(name);
	if (w < 0)
		return -1;
	return give_weapon(id, w, true) > 0 ? 1 : 0;
}

public api_base(const name[], out[])
{
	new w = find_weapon(name);
	if (w < 0)
		return 0;
	copy(out, 15, BASES[g_base[w]][B_NAME]);
	return 1;
}

/* gm_components' give_thing: "lsw:<name>" or a weapon's name (callfunc, no native needed) */
public api_give(id, const name[])
{
	new w = find_weapon(name);
	if (w < 0)
		return -1;
	return give_weapon(id, w) > 0 ? 1 : 0;
}

/* ---- bot orders naming a custom weapon (gm_botchat: "drop me a plasma", "buy me a plasma",
   "buy plasma"): callfunc, no native needed ---- */

/* is `word` (lower case, letters and digits) at a word's edges in `line` from i? */
stock bool:word_at(const line[], i, const word[])
{
	new n = strlen(word);
	if (!n || !equal(line[i], word, n))
		return false;
	if (i > 0 && (isalnum(line[i - 1]) || line[i - 1] == '_'))
		return false;
	return !isalnum(line[i + n]) && line[i + n] != '_';
}

stock bool:line_has(const line[], const word[])
{
	for (new i = 0; line[i]; i++)
		if (word_at(line, i, word))
			return true;
	return false;
}

/* The custom weapon (not an item or a part) a chat line names, by its name ("plasma_rifle",
   or "plasma rifle") or its shown name ("Plasma rifle"), longest first; -1 for none. `line` is
   lower case (as gm_botchat reads lines). */
public api_named(const line[])
{
	new best = -1, bestLen = 0;
	for (new w = 0; w < g_n; w++)
	{
		if (g_part[w] || g_kind[w] == KIND_ITEM)
			continue;
		new cands[3][48];
		copy(cands[0], charsmax(cands[]), g_name[w]);
		copy(cands[1], charsmax(cands[]), g_name[w]);
		replace_all(cands[1], charsmax(cands[]), "_", " ");
		copy(cands[2], charsmax(cands[]), g_disp[w]);
		strtolower(cands[2]);
		for (new c = 0; c < 3; c++)
		{
			new n = strlen(cands[c]);
			if (n >= 3 && n > bestLen && line_has(line, cands[c]))
			{
				best = w;
				bestLen = n;
			}
		}
	}
	return best;
}

/* does `id` carry custom weapon w? */
public api_has_w(id, w)
	return (1 <= id <= MaxClients) && is_user_alive(id) && (0 <= w < g_n) && has_custom(id, w);

/* `id` drops custom weapon w (it keeps its mark on the floor); 1 when it went */
public api_drop_w(id, w)
{
	if (!api_has_w(id, w) || g_kind[w] == KIND_ITEM)
		return 0;
	new cls[24];
	formatex(cls, charsmax(cls), "weapon_%s", BASES[g_base[w]][B_NAME]);
	engclient_cmd(id, cls);
	engclient_cmd(id, "drop", cls);
	return !has_custom(id, w);
}

/* `id` drops custom weapon w toward `target` (the weapon box is sent their way, as a stock gun
   handed to a teammate is: gm_botfun); 1 when it went */
public api_drop_toward(id, w, target)
{
	if (!api_has_w(id, w) || g_kind[w] == KIND_ITEM)
		return 0;
	new ent = weapon_ent(id, BASES[g_base[w]][B_ID]);
	if (!api_drop_w(id, w))
		return 0;
	new box = ent && pev_valid(ent) ? pev(ent, pev_owner) : 0;
	if (box > MaxClients && pev_valid(box) && 1 <= target <= MaxClients && is_user_alive(target))
	{
		new cls[16];
		pev(box, pev_classname, cls, charsmax(cls));
		if (equal(cls, "weaponbox"))
		{
			new Float:from[3], Float:to[3], Float:vel[3];
			pev(box, pev_origin, from);
			pev(target, pev_origin, to);
			new Float:dx = to[0] - from[0], Float:dy = to[1] - from[1];
			new Float:d = floatsqroot(dx * dx + dy * dy);
			if (d > 1.0)
			{
				new Float:speed = floatclamp(d * 1.1, 120.0, 380.0);
				vel[0] = dx / d * speed;
				vel[1] = dy / d * speed;
				vel[2] = 160.0;
				set_pev(box, pev_velocity, vel);
			}
		}
	}
	return 1;
}

/* `id` buys custom weapon w for itself, as the menu would: 1 bought; else 0 with why in
   `why` (money, zone, time, mode, team or no) */
public api_buy_w(id, w, why[])
{
	why[0] = 0;
	if (!(0 <= w < g_n) || !is_user_alive(id))
		return copy(why, 15, "no") * 0;
	new reason[32];
	if (why_not(id, w, free_mode() ? 0 : g_price[w], reason, charsmax(reason)))
	{
		copy(why, 15, equal(reason, "LSW_NO_MONEY") ? "money" : equal(reason, "LSW_NO_BUYZONE") ? "zone" : equal(reason, "LSW_BUYTIME") ? "time"
			: equal(reason, "LSW_OTHER_TEAM") ? "team" : equal(reason, "LSW_NOT_HERE") ? "mode" : "no");
		return 0;
	}
	if (has_custom(id, w))
		return copy(why, 15, "has") * 0;
	return buy(id, w, true);
}

/* its shown name */
public api_disp(w, out[])
{
	out[0] = 0;
	if (!(0 <= w < g_n))
		return 0;
	copy(out, 47, g_disp[w]);
	return 1;
}

/* ---- Game Mode Studio's weapon nodes (callfunc, no native needed) ---- */

/* the name of the custom weapon in their hands; 0 and "" for none (or a dead player) */
public api_held(id, out[])
{
	out[0] = 0;
	new w = (1 <= id <= MaxClients) ? in_hand(id) : -1;
	if (w < 0)
		return 0;
	copy(out, 31, g_name[w]);
	return 1;
}

/* do they carry this custom weapon, or this item in the pocket? */
public api_has(id, const name[])
	return api_has_w(id, find_weapon(name)) ? 1 : 0;

/* takes it away (all of an item); 1 when they had it. A custom knife leaves the game's own */
public api_take(id, const name[])
{
	new w = find_weapon(name);
	if (!api_has_w(id, w))
		return 0;
	if (g_kind[w] == KIND_ITEM)
	{
		g_carry[id][w] = 0;
		g_hudNext[id] = 0.0;
		return 1;
	}
	new csw = BASES[g_base[w]][B_ID], ent = weapon_ent(id, csw);
	strip_one(id, ent);
	if (user_has_weapon(id, csw))
		return 0;
	/* (the game removes it a moment later: theirs no more until then) */
	if (pev_valid(ent))
	{
		set_pev(ent, pev_owner, 0);
		set_pev(ent, pev_impulse, 0);
	}
	if (csw == CSW_KNIFE)
		give_item(id, "weapon_knife");
	return 1;
}

public client_disconnected(id)
{
	if (1 <= id <= 32)
	{
		arrayset(g_carry[id], 0, MAX_W);
		g_hinted[id] = false;
		remove_task(TASK_HINT + id);
		g_charging[id] = false;
		g_botTaste[id] = 0.0;
		/* (the next player in this slot starts clean: no HUD entry of ours, no kill credit, no timers) */
		g_remap[id] = 0;
		g_lastW[id] = -1;
		g_lastHitAt[id] = 0.0;
		g_killW[id] = -1;
		g_killAt[id] = 0.0;
		g_altNext[id] = 0.0;
		g_botItemNext[id] = 0.0;
		remove_task(TASK_SPAWN + id);
		remove_task(TASK_BOTITEMS + id);
		remove_task(TASK_STOCKGIVE + id);
		lsab_reset(id);
	}
}

/* ======================================================================================== */
/* ---- creatures: drops and damage by weapon class (Creature Studio; docs/WEAPONS.md §7.10) ----
   creatures.ini (yours and installed blocks alike), per type:
     drops = <item> <percent> ...     a stock item or lsw:<name>, each rolled on its own when it's
                                      killed, left where it fell (gm_components: api_drop_item)
     resist = <class> <times> ...     damage by weapon class (knife pistol smg shotgun rifle sniper
                                      mg explosive fire shock cold): a custom weapon counts as its
                                      class, fire/shock/cold/explosions by how they hurt
   A type without its own takes its base's (as the brain's base = copies every key). */

stock creatures_init()
{
	if (!get_cvar_pointer("ls_creature_ver"))
		return;
	load_creature_keys();
	if (!g_ctAny)
		return;
	RegisterHam(Ham_TakeDamage, "ls_creature", "ham_creature_damage");
	RegisterHam(Ham_Killed, "ls_creature", "ham_creature_killed", 1);
}

stock ct_find(const name[])
{
	for (new t = 0; t < g_ctN; t++)
		if (equali(g_ctName[t], name))
			return t;
	return -1;
}

stock load_creature_keys()
{
	new path[192];
	config_path(path, charsmax(path), "creatures.ini");
	new f = fopen(path, "rt");
	if (!f)
		return;
	new line[512], cur = -1;
	while (!feof(f))
	{
		/* (nothing read: the end, or not a file at all) */
		if (!read_line(f, line, charsmax(line), "creatures.ini"))
			break;
		cut_comment(line);
		if (!line[0])
			continue;
		if (line[0] == '[')
		{
			new name[32];
			copyc(name, charsmax(name), line[1], ']');
			trim(name);
			cur = ct_find(name);
			if (cur < 0 && g_ctN < MAX_CT && name[0])
			{
				cur = g_ctN++;
				copy(g_ctName[cur], charsmax(g_ctName[]), name);
			}
			continue;
		}
		if (cur < 0)
			continue;
		new key[24], value[480];
		strtok(line, key, charsmax(key), value, charsmax(value), '=');
		trim(key);
		trim(value);
		if (equali(key, "base"))
			copy(g_ctBase[cur], charsmax(g_ctBase[]), value);
		else if (equali(key, "drops"))
			copy(g_ctDrops[cur], charsmax(g_ctDrops[]), value);
		else if (equali(key, "resist"))
			copy(g_ctResist[cur], charsmax(g_ctResist[]), value);
	}
	fclose(f);
	/* each type's own, else its base's (up to 8 steps) */
	for (new t = 0; t < g_ctN; t++)
	{
		new d = t, r = t;
		for (new i = 0; i < 8 && !g_ctDrops[d][0] && g_ctBase[d][0]; i++)
		{
			new b = ct_find(g_ctBase[d]);
			if (b < 0 || b == d)
				break;
			d = b;
		}
		for (new i = 0; i < 8 && !g_ctResist[r][0] && g_ctBase[r][0]; i++)
		{
			new b = ct_find(g_ctBase[r]);
			if (b < 0 || b == r)
				break;
			r = b;
		}
		copy(g_ctDrop[t], charsmax(g_ctDrop[]), g_ctDrops[d]);
		for (new c = 0; c < RC_COUNT; c++)
			g_ctMul[t][c] = 1.0;
		new rest[128], word[16], num[16];
		copy(rest, charsmax(rest), g_ctResist[r]);
		while (rest[0])
		{
			argbreak(rest, word, charsmax(word), rest, charsmax(rest));
			argbreak(rest, num, charsmax(num), rest, charsmax(rest));
			if (!num[0])
				break;
			new c = word_index(word, RC_WORDS, RC_COUNT, -1);
			if (c >= 0)
				g_ctMul[t][c] = clampf(str_to_float(num), 0.0, 4.0);
		}
		if (g_ctDrop[t][0])
			g_ctAny = true;
		for (new c = 0; c < RC_COUNT; c++)
			if (g_ctMul[t][c] != 1.0)
				g_ctAny = true;
	}
}

stock creature_type(ent)
{
	new type[32];
	pev(ent, pev_netname, type, charsmax(type));
	return type[0] ? ct_find(type) : -1;
}

/* the weapon class a hit on a creature counts as (RC_*), -1 when it can't be told */
stock damage_class(inflictor, attacker, bits)
{
	if (bits & DMG_BURN)
		return RC_FIRE;
	if (bits & DMG_SHOCK)
		return RC_SHOCK;
	if (bits & DMG_FREEZE)
		return RC_COLD;
	if (bits & DMG_BLAST)
		return RC_EXPLOSIVE;
	/* a custom weapon's bullet or projectile (the inflictor is the weapon or projectile), a
	   behavior that's running, or the custom weapon in hand */
	new w = custom_of(inflictor);
	if (w < 0 && 0 <= g_ctxW < g_n)
		w = g_ctxW;
	if (w < 0 && inflictor > 0 && inflictor != attacker && pev_valid(inflictor))
	{
		new cls[16];
		pev(inflictor, pev_classname, cls, charsmax(cls));
		if (equal(cls, "grenade"))
			return RC_EXPLOSIVE;
	}
	if (!(1 <= attacker <= MaxClients) || !is_user_connected(attacker))
		return (0 <= w < g_n) ? RC_PISTOL + g_class[w] : -1;
	if (w < 0)
		w = in_hand(attacker);
	if (0 <= w < g_n)
		return RC_PISTOL + g_class[w];
	new csw = get_user_weapon(attacker);
	if (csw == CSW_KNIFE)
		return RC_KNIFE;
	new b = base_by_csw(csw);
	return b >= 0 ? RC_PISTOL + BASES[b][B_CLASS] : -1;
}

public ham_creature_damage(victim, inflictor, attacker, Float:damage, bits)
{
	new t = creature_type(victim);
	if (t < 0)
		return HAM_IGNORED;
	new c = damage_class(inflictor, attacker, bits);
	if (c < 0 || g_ctMul[t][c] == 1.0)
		return HAM_IGNORED;
	if (get_pcvar_num(g_cDebug))
		log_amx("[weapons] creature %d (%s) takes %s damage x%.2f: %.1f -> %.1f", victim, g_ctName[t], RC_WORDS[c], g_ctMul[t][c], damage, damage * g_ctMul[t][c]);
	SetHamParamFloat(4, damage * g_ctMul[t][c]);
	return HAM_HANDLED;
}

public ham_creature_killed(victim, killer, gib)
{
	new t = creature_type(victim);
	if (t < 0 || !g_ctDrop[t][0])
		return HAM_IGNORED;
	new Float:o[3];
	pev(victim, pev_origin, o);
	new rest[128], item[48], num[16], n = 0;
	copy(rest, charsmax(rest), g_ctDrop[t]);
	while (rest[0] && n < 4)
	{
		argbreak(rest, item, charsmax(item), rest, charsmax(rest));
		argbreak(rest, num, charsmax(num), rest, charsmax(rest));
		if (!num[0])
			break;
		if (random_num(1, 100) > clamp(str_to_num(num), 1, 100))
			continue;
		/* (a little apart, so two drops don't sit in one spot) */
		new Float:x = o[0] + float(n % 2) * 20.0 - 10.0, Float:y = o[1] + float(n / 2) * 20.0 - 10.0, Float:z = o[2] + 8.0;
		n++;
		if (callfunc_begin("api_drop_item", "gm_components.amxx") != 1)
		{
			static bool:said;
			if (!said)
				log_amx("[weapons] creature drops need gm_components (it isn't running): %s's drop wasn't left", g_ctName[t]);
			said = true;
			return HAM_IGNORED;
		}
		callfunc_push_str(item);
		callfunc_push_float(x);
		callfunc_push_float(y);
		callfunc_push_float(z);
		new made = callfunc_end();
		if (get_pcvar_num(g_cDebug))
			log_amx("[weapons] creature %d (%s) dropped %s: %s", victim, g_ctName[t], item, made ? "left" : "refused");
	}
	return HAM_IGNORED;
}


/* Game Mode Studio's Clear Powers and Has Power (kind "": all of them): the effects this plugin runs */
public api_power_end(id, const kind[])
	return kind[0] && lsab_kind(kind) == LSAB_NONE ? 0 : lsab_end(id, lsab_kind(kind));

public api_power_has(id, const kind[])
	return kind[0] && lsab_on(id, lsab_kind(kind)) ? 1 : 0;
