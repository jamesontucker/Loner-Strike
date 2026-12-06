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
#include <hamsandwich>
#include <cstrike>
#include <fun>
#include <ls_lang>

#pragma semicolon 1

#define PLUGIN  "Loner-Strike Weapons"
#define VERSION "0.1"

#define LSW_IMPULSE 47400
#define MAX_W       32
#define MAX_PAT     12
#define TASK_SPAWN  7741100
#define TASK_BURN   7741200
#define TASK_THAW   7741300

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
new g_baseWord[MAX_W][12];         /* as written: auto or a base */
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
new bool:g_hasHud[MAX_W];

/* ---- this mode's offer ---- */
new bool:g_offer[MAX_W], g_price[MAX_W], g_offerTeam[MAX_W], g_give[MAX_W];
new g_modeId[32];

/* ---- per player ---- */
new bool:g_inBase[33];             /* the base's own PrimaryAttack is running: its bullets are dropped */
new Float:g_punchBefore[33][3];
new g_clipBefore[33];
new Float:g_due[33];               /* when the next shot was due: a held trigger keeps the exact rate */
new bool:g_held[33];               /* a semi/pump/bolt shot went: wait for the trigger to come up */
new g_burstLeft[33];
new g_remap[33];                   /* bits by CSW id: the HUD entry is ours */
new g_lastW[33], Float:g_lastHitAt[33];
new Float:g_frozenUntil[33];
new g_burnBy[33], g_burnW[33], g_burnTicks[33];
new Float:g_roundStart;

new g_sprTrail, g_sprExplode, g_decal;
new g_fwFire, g_fwKill, g_fwBuy;
new g_cDebug, g_cDefault, g_cAnywhere, g_cNoDefault, g_cFree;
new g_msgWeaponList;
new bool:g_brain;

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
	load_weapons();
	for (new w = 0; w < g_n; w++)
		precache_weapon(w);
	g_sprTrail = precache_model("sprites/laserbeam.spr");
	g_sprExplode = precache_model("sprites/zerogxplode.spr");
}

public plugin_init()
{
	register_plugin(PLUGIN, VERSION, "Loner-Strike");
	ls_register_dictionaries();

	g_cDebug = register_cvar("lsw_debug", "0");
	/* a mode without its own <mode>.weapons.ini: 1 offers every weapon at its own price and team */
	g_cDefault = register_cvar("lsw_default_offer", "1");
	/* modes whose point is one stock weapon: none by default (a <mode>.weapons.ini still wins) */
	g_cNoDefault = register_cvar("lsw_no_default_modes", "knife grenadewar deagle awp scoutz pistols gungame gungame_team gungame_solo hns kreedz surf soccerjam race deathrun jailbreak");
	/* 1: buy anywhere, any time (deathmatch-style modes set it) */
	g_cAnywhere = register_cvar("lsw_buy_anywhere", "0");
	/* modes where guns are free and picked any time (Deathmatch's /guns): custom ones too */
	g_cFree = register_cvar("lsw_free_modes", "csdm csdm_ffa");
	register_cvar("lsw_version", VERSION, FCVAR_SERVER | FCVAR_SPONLY);

	g_msgWeaponList = get_user_msgid("WeaponList");
	g_decal = engfunc(EngFunc_DecalIndex, "{shot1");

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
		RegisterHam(Ham_Item_Deploy, cls, "ham_deploy_post", 1);
		RegisterHam(Ham_Item_AttachToPlayer, cls, "ham_attach_post", 1);
		RegisterHam(Ham_CS_Item_GetMaxSpeed, cls, "ham_maxspeed_post", 1);
		RegisterHam(Ham_Weapon_WeaponIdle, cls, "ham_idle");
	}
	/* the base's bullets, while its PrimaryAttack runs for a custom weapon */
	RegisterHamPlayer(Ham_TraceAttack, "ham_trace");
	new const OTHERS[][] = { "worldspawn", "func_breakable", "func_wall", "func_door", "func_door_rotating", "func_pushable",
		"hostage_entity", "info_target", "ls_creature", "monster_scientist", "func_vehicle", "func_tank" };
	for (new i = 0; i < sizeof OTHERS; i++)
		RegisterHam(Ham_TraceAttack, OTHERS[i], "ham_trace");
	RegisterHamPlayer(Ham_Killed, "ham_killed");
	RegisterHamPlayer(Ham_Spawn, "ham_spawn_post", 1);
	RegisterHamPlayer(Ham_RemovePlayerItem, "ham_remove_item_post", 1);

	register_forward(FM_UpdateClientData, "fm_clientdata_post", 1);
	register_forward(FM_PlaybackEvent, "fm_playback");
	register_forward(FM_CmdStart, "fm_cmdstart");
	register_forward(FM_SetModel, "fm_setmodel");
	register_forward(FM_Touch, "fm_touch");
	register_forward(FM_Think, "fm_think");
	register_message(g_msgWeaponList, "msg_weaponlist");
	register_logevent("ev_round_start", 2, "1=Round_Start");

	register_clcmd("say /weapons", "cmd_menu");
	register_clcmd("say_team /weapons", "cmd_menu");
	register_clcmd("say /wpn", "cmd_menu");
	register_clcmd("buyweapons", "cmd_menu");
	register_clcmd("lsw_buy", "cmd_buy");
	register_concmd("lsw_give", "cmd_give", ADMIN_CVAR, "<name> [player] - gives a custom weapon");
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

	load_offer();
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

/* cuts a line at ; # or // (a value never holds them) */
stock cut_comment(line[])
{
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

stock Float:clampf(Float:v, Float:lo, Float:hi)
	return v < lo ? lo : (v > hi ? hi : v);

stock base_by_name(const n[])
{
	new s[16];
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
		fgets(f, line, charsmax(line));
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
				continue;
			for (new i = 0; i < g_n; i++)
				if (equal(g_name[i], name))
					cur = i;
			if (cur < 0 && g_n < MAX_W)
			{
				cur = g_n++;
				defaults(cur, name);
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
		set_key(cur, key, value);
	}
	fclose(f);
	for (new w = 0; w < g_n; w++)
	{
		g_base[w] = pick_base(w);
		if (g_speed[w] <= 0.0)
			g_speed[w] = BASES[g_base[w]][B_SPEED];
		/* a pump base reloads shell by shell up to its own tube */
		if (BASES[g_base[w]][B_CLASS] == CL_SHOTGUN)
			g_clip[w] = min(g_clip[w], BASES[g_base[w]][B_CLIP]);
		if (g_spread[w] == SP_PATTERN)
			g_pellets[w] = max(g_nPat[w], 1);
	}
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

stock bool:precache_file_model(const p[])
{
	if (!p[0] || containi(p, "..") >= 0)
		return false;
	if (!file_exists(p, true))
	{
		log_amx("[weapons] missing %s: the base's own is used", p);
		return false;
	}
	precache_model(p);
	return true;
}

stock precache_weapon(w)
{
	if (!precache_file_model(g_vmodel[w]))
		g_vmodel[w][0] = 0;
	if (!precache_file_model(g_pmodel[w]))
		g_pmodel[w][0] = 0;
	if (!precache_file_model(g_wmodel[w]))
		g_wmodel[w][0] = 0;
	if (g_proj[w] != PJ_NONE && !(g_projModel[w][0] && precache_file_model(g_projModel[w])))
	{
		/* the stock rocket (every game has it) */
		copy(g_projModel[w], charsmax(g_projModel[]), "models/rpgrocket.mdl");
		precache_model(g_projModel[w]);
	}
	for (new i = 0; i < g_nSndFire[w]; i++)
	{
		new full[80];
		formatex(full, charsmax(full), "sound/%s", g_sndFire[w][i]);
		if (file_exists(full, true))
			precache_sound(g_sndFire[w][i]);
		else
			g_sndFire[w][i][0] = 0;
	}
	if (g_sndReload[w][0])
	{
		new full[80];
		formatex(full, charsmax(full), "sound/%s", g_sndReload[w]);
		if (file_exists(full, true))
			precache_sound(g_sndReload[w]);
		else
			g_sndReload[w][0] = 0;
	}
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

/* <mode>.weapons.ini: "<name> <price> <any|t|ct> <buy|spawn|off>"; without it every weapon
   (unless the mode is one of lsw_no_default_modes) at its own price and team */
stock load_offer()
{
	new path[160], file[48], bool:own = false;
	formatex(file, charsmax(file), "%s.weapons.ini", g_modeId);
	config_path(path, charsmax(path), file);
	for (new w = 0; w < g_n; w++)
	{
		g_offer[w] = false;
		g_price[w] = g_cost[w];
		g_offerTeam[w] = g_team[w];
		g_give[w] = GIVE_BUY;
	}
	new f = g_modeId[0] ? fopen(path, "rt") : 0;
	if (f)
	{
		own = true;
		new line[256], name[32], price[16], team[8], give[8];
		while (!feof(f))
		{
			fgets(f, line, charsmax(line));
			cut_comment(line);
			if (!line[0])
				continue;
			price[0] = team[0] = give[0] = 0;
			parse(line, name, charsmax(name), price, charsmax(price), team, charsmax(team), give, charsmax(give));
			strtolower(name);
			new w = find_weapon(name);
			if (w < 0)
				continue;
			g_offer[w] = !equali(give, "off");
			if (price[0] && !equal(price, "-"))
				g_price[w] = clamp(str_to_num(price), 0, 16000);
			if (team[0] && !equal(team, "-"))
				g_offerTeam[w] = equali(team, "t") ? 1 : (equali(team, "ct") ? 2 : 0);
			g_give[w] = equali(give, "spawn") ? GIVE_SPAWN : (equali(give, "off") ? GIVE_OFF : GIVE_BUY);
		}
		fclose(f);
	}
	if (!own && get_pcvar_num(g_cDefault))
	{
		new skip[512];
		get_pcvar_string(g_cNoDefault, skip, charsmax(skip));
		if (!in_list(skip, g_modeId))
			for (new w = 0; w < g_n; w++)
				g_offer[w] = !g_modes[w][0] || in_list(g_modes[w], g_modeId);
	}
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

stock give_weapon(id, w, bool:strip = false)
{
	if (!is_user_alive(id) || !(0 <= w < g_n))
		return 0;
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
	return HAM_IGNORED;
}

public ham_maxspeed_post(ent)
{
	new w = custom_of(ent);
	if (w < 0)
		return HAM_IGNORED;
	new id = get_pdata_cbase(ent, m_pPlayer, XW);
	new Float:s = g_speed[w];
	if (1 <= id <= MaxClients && g_frozenUntil[id] > get_gametime())
		s *= 0.5;
	SetHamReturnFloat(s);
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
	if (custom_of(ent) < 0)
		return HAM_IGNORED;
	set_pdata_float(ent, m_flTimeWeaponIdle, 20.0, XW);
	return HAM_SUPERCEDE;
}

/* the trigger: semi, pump and bolt wait for it to come up; a burst keeps going by itself */
public fm_cmdstart(id, uc, seed)
{
	if (!(1 <= id <= MaxClients) || !is_user_alive(id))
		return FMRES_IGNORED;
	new buttons = get_uc(uc, UC_Buttons);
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
	if (g_burstLeft[id] <= 0 && g_held[id] && g_mode[w] != MODE_AUTO && !is_user_bot(id))
		return HAM_SUPERCEDE;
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
	/* one round per shot, whatever the base takes (the elite, a burst famas) */
	set_pdata_int(ent, m_iClip, g_clipBefore[id] - 1, XW);

	/* recoil: the base's kick, scaled */
	new Float:p[3];
	pev(id, pev_punchangle, p);
	for (new i = 0; i < 3; i++)
		p[i] = g_punchBefore[id][i] + (p[i] - g_punchBefore[id][i]) * g_recoil[w];
	set_pev(id, pev_punchangle, p);

	if (get_pcvar_num(g_cDebug))
		log_amx("[weapons] shot %s by %d t %.3f clip %d ammo %d", g_name[w], id, get_gametime(), g_clipBefore[id] - 1, cs_get_user_bpammo(id, BASES[g_base[w]][B_ID]));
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

stock bullet(id, ent, w, Float:src[3], Float:dir[3], Float:yaw, Float:pitch)
{
	new Float:end[3];
	for (new i = 0; i < 3; i++)
		end[i] = src[i] + dir[i] * g_range[w];
	new tr = create_tr2();
	engfunc(EngFunc_TraceLine, src, end, DONT_IGNORE_MONSTERS, id, tr);
	new Float:frac, Float:hit[3];
	get_tr2(tr, TR_flFraction, frac);
	get_tr2(tr, TR_vecEndPos, hit);
	new victim = get_tr2(tr, TR_pHit);
	new group = get_tr2(tr, TR_iHitgroup);
	new Float:dist = get_distance_f(src, hit);
	new Float:dmg = g_damage[w] * floatpower(g_rangeMod[w], dist / 500.0);

	if (g_fx[w] == FX_TRACER || g_fx[w] == FX_NONE && g_pellets[w] == 1 && random(3) == 0)
		tracer(src, hit);

	if (frac < 1.0)
	{
		if (victim > 0 && pev_valid(victim) && pev(victim, pev_takedamage) != DAMAGE_NO)
		{
			new Float:d = dmg;
			if (1 <= victim <= MaxClients)
			{
				d *= hit_mult(w, group);
				set_pdata_int(victim, m_LastHitGroup, group, XP);
				g_lastW[victim] = w;
				g_lastHitAt[victim] = get_gametime();
			}
			ExecuteHamB(Ham_TraceBleed, victim, d, dir, tr, DMG_BULLET);
			if (get_pcvar_num(g_cDebug))
				log_amx("[weapons] hit %s by %d on %d group %d dist %.0f dmg %.1f yaw %.2f pitch %.2f", g_name[w], id, victim, group, dist, d, yaw, pitch);
			ExecuteHamB(Ham_TakeDamage, victim, ent, id, d, DMG_BULLET | DMG_NEVERGIB);
			hit_effect(id, w, victim, hit);
		}
		else
		{
			decal(hit, victim);
			if (get_pcvar_num(g_cDebug))
				log_amx("[weapons] wall %s by %d dist %.0f yaw %.2f pitch %.2f", g_name[w], id, dist, yaw, pitch);
			hit_effect(id, w, 0, hit);
		}
	}
	free_tr2(tr);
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

/* explode, fire, freeze where a bullet or projectile lands */
stock hit_effect(id, w, victim, const Float:at[3])
{
	switch (g_fx[w])
	{
		case FX_EXPLODE: explode(id, w, at);
		case FX_FIRE:
		{
			if (1 <= victim <= MaxClients && is_user_alive(victim))
			{
				g_burnBy[victim] = id;
				g_burnW[victim] = w;
				g_burnTicks[victim] = 5;
				if (!task_exists(TASK_BURN + victim))
					set_task(0.5, "task_burn", TASK_BURN + victim, _, _, "b");
			}
		}
		case FX_FREEZE:
		{
			if (1 <= victim <= MaxClients && is_user_alive(victim))
			{
				g_frozenUntil[victim] = get_gametime() + 2.0;
				set_user_rendering(victim, kRenderFxGlowShell, 0, 120, 255, kRenderNormal, 12);
				ExecuteHamB(Ham_CS_Player_ResetMaxSpeed, victim);
				remove_task(TASK_THAW + victim);
				set_task(2.0, "task_thaw", TASK_THAW + victim);
			}
		}
	}
}

public task_burn(task)
{
	new v = task - TASK_BURN;
	if (!is_user_alive(v) || g_burnTicks[v] <= 0)
	{
		remove_task(task);
		return;
	}
	g_burnTicks[v]--;
	new w = g_burnW[v], by = g_burnBy[v];
	new Float:d = floatmax(g_fxDamage[w], 2.0) / 5.0;
	g_lastW[v] = w;
	g_lastHitAt[v] = get_gametime();
	ExecuteHamB(Ham_TakeDamage, v, is_user_connected(by) ? by : 0, is_user_connected(by) ? by : 0, d, DMG_BURN);
}

public task_thaw(task)
{
	new v = task - TASK_THAW;
	if (!is_user_connected(v))
		return;
	set_user_rendering(v);
	if (is_user_alive(v))
		ExecuteHamB(Ham_CS_Player_ResetMaxSpeed, v);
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
		if (1 <= e <= MaxClients && !is_user_alive(e))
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

/* ---- projectiles: they fly at proj_speed and land with the weapon's effect ---- */

stock launch(id, w, const Float:src[3], const Float:dir[3])
{
	new e = engfunc(EngFunc_CreateNamedEntity, engfunc(EngFunc_AllocString, "info_target"));
	if (!pev_valid(e))
		return;
	set_pev(e, pev_classname, "lsw_proj");
	engfunc(EngFunc_SetModel, e, g_projModel[w]);
	engfunc(EngFunc_SetSize, e, Float:{ -1.0, -1.0, -1.0 }, Float:{ 1.0, 1.0, 1.0 });
	new Float:o[3], Float:v[3], Float:ang[3];
	for (new i = 0; i < 3; i++)
	{
		o[i] = src[i] + dir[i] * 16.0;
		v[i] = dir[i] * g_projSpeed[w];
	}
	engfunc(EngFunc_SetOrigin, e, o);
	engfunc(EngFunc_VecToAngles, v, ang);
	set_pev(e, pev_angles, ang);
	set_pev(e, pev_velocity, v);
	set_pev(e, pev_owner, id);
	set_pev(e, pev_solid, SOLID_BBOX);
	set_pev(e, pev_movetype, g_projGrav[w] > 0.0 ? MOVETYPE_TOSS : MOVETYPE_FLY);
	set_pev(e, pev_gravity, g_projGrav[w]);
	set_pev(e, pev_iuser1, w);
	set_pev(e, pev_impulse, LSW_IMPULSE + w);
	set_pev(e, pev_nextthink, get_gametime() + 8.0);
	if (g_proj[w] == PJ_PLASMA || g_proj[w] == PJ_ROCKET)
	{
		set_pev(e, pev_effects, EF_LIGHT);
		message_begin(MSG_BROADCAST, SVC_TEMPENTITY);
		write_byte(TE_BEAMFOLLOW);
		write_short(e);
		write_short(g_sprTrail);
		write_byte(8);
		write_byte(3);
		write_byte(g_proj[w] == PJ_PLASMA ? 80 : 220);
		write_byte(g_proj[w] == PJ_PLASMA ? 200 : 200);
		write_byte(g_proj[w] == PJ_PLASMA ? 255 : 160);
		write_byte(180);
		message_end();
	}
}

public fm_think(e)
{
	if (!pev_valid(e))
		return FMRES_IGNORED;
	new cls[12];
	pev(e, pev_classname, cls, charsmax(cls));
	if (!equal(cls, "lsw_proj"))
		return FMRES_IGNORED;
	engfunc(EngFunc_RemoveEntity, e);
	return FMRES_SUPERCEDE;
}

public fm_touch(e, other)
{
	if (!pev_valid(e))
		return FMRES_IGNORED;
	new cls[12];
	pev(e, pev_classname, cls, charsmax(cls));
	if (!equal(cls, "lsw_proj"))
		return FMRES_IGNORED;
	new id = pev(e, pev_owner);
	if (other == id)
		return FMRES_SUPERCEDE;
	new w = pev(e, pev_iuser1);
	if (!(0 <= w < g_n))
	{
		engfunc(EngFunc_RemoveEntity, e);
		return FMRES_SUPERCEDE;
	}
	new Float:at[3];
	pev(e, pev_origin, at);
	if (other > 0 && pev_valid(other) && pev(other, pev_takedamage) != DAMAGE_NO && g_damage[w] > 0.0)
	{
		if (1 <= other <= MaxClients)
		{
			g_lastW[other] = w;
			g_lastHitAt[other] = get_gametime();
			set_pdata_int(other, m_LastHitGroup, HIT_CHEST, XP);
		}
		if (get_pcvar_num(g_cDebug))
			log_amx("[weapons] proj %s by %d on %d dmg %.1f", g_name[w], id, other, g_damage[w]);
		new att = is_user_connected(id) ? id : 0;
		ExecuteHamB(Ham_TakeDamage, other, att, att, g_damage[w], DMG_BULLET | DMG_NEVERGIB);
	}
	else if (g_fx[w] != FX_EXPLODE)
		decal(at, other);
	hit_effect(id, w, other, at);
	engfunc(EngFunc_RemoveEntity, e);
	return FMRES_SUPERCEDE;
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
	new ammo = cs_get_user_bpammo(id, BASES[b][B_ID]);
	if (clip >= g_clip[w] || ammo <= 0)
	{
		/* (a pump base would keep loading shells past our tube) */
		set_pdata_int(ent, m_fInSpecialReload, 0, XW);
		return HAM_SUPERCEDE;
	}
	if (BASES[b][B_CLASS] == CL_SHOTGUN)
		return HAM_IGNORED;
	if (get_pdata_int(ent, m_fInReload, XW))
		return HAM_SUPERCEDE;
	/* the base won't reload a clip it thinks is full: our own then */
	set_pdata_int(ent, m_fInReload, 1, XW);
	set_pdata_float(id, m_flNextAttack, g_reload[w], XP);
	set_pdata_float(ent, m_flTimeWeaponIdle, g_reload[w] + 0.5, XW);
	set_pdata_float(ent, m_flNextPrimaryAttack, g_reload[w], XW);
	send_anim(id, base_anim(ent, b, B_RELOAD));
	if (g_sndReload[w][0])
		emit_sound(id, CHAN_ITEM, g_sndReload[w], VOL_NORM, ATTN_NORM, 0, PITCH_NORM);
	/* the player's own reload animation */
	set_pev(id, pev_frame, 0.0);
	if (get_pcvar_num(g_cDebug))
		log_amx("[weapons] reload %s by %d clip %d ammo %d", g_name[w], id, clip, ammo);
	return HAM_SUPERCEDE;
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

/* ---- zoom on the right button (weapons with zoom on a base without a scope) ---- */
public ham_secondary(ent)
{
	new w = custom_of(ent);
	if (w < 0)
		return HAM_IGNORED;
	new b = g_base[w];
	new id = get_pdata_cbase(ent, m_pPlayer, XW);
	if (!is_user_alive(id))
		return HAM_IGNORED;
	/* the bases with a scope keep it; a weapon with zoom 0 on them has none */
	if (BASES[b][B_CLASS] == CL_SNIPER || BASES[b][B_ID] == CSW_AUG || BASES[b][B_ID] == CSW_SG552)
		return g_zoom[w] ? HAM_IGNORED : HAM_SUPERCEDE;
	if (!g_zoom[w])
		return HAM_SUPERCEDE;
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
	remove_task(TASK_BURN + victim);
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
	new r;
	ExecuteForward(g_fwKill, r, killer, victim, w, head);
	return HAM_IGNORED;
}

public ham_spawn_post(id)
{
	if (!is_user_alive(id))
		return HAM_IGNORED;
	g_held[id] = false;
	g_burstLeft[id] = 0;
	g_frozenUntil[id] = 0.0;
	remove_task(TASK_SPAWN + id);
	for (new w = 0; w < g_n; w++)
		if (g_offer[w] && g_give[w] == GIVE_SPAWN)
		{
			/* after the mode's own loadout */
			set_task(0.3, "task_spawn_give", TASK_SPAWN + id);
			break;
		}
	return HAM_IGNORED;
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

public ev_round_start()
	g_roundStart = get_gametime();

stock bool:has_custom(id, w)
{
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

stock buy(id, w, bool:quiet)
{
	if (!(0 <= w < g_n))
		return 0;
	new reason[32], price = free_mode() ? 0 : g_price[w];
	if (why_not(id, w, price, reason, charsmax(reason)))
	{
		if (!quiet && !is_user_bot(id))
			client_print(id, print_center, "%L", id, reason);
		return 0;
	}
	new r;
	ExecuteForward(g_fwBuy, r, id, w, price);
	if (r == PLUGIN_HANDLED)
		return 0;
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
	if (!give_weapon(id, w))
		return 0;
	cs_set_user_money(id, cs_get_user_money(id) - price);
	if (get_pcvar_num(g_cDebug))
		log_amx("[weapons] bought %s by %d for %d", g_name[w], id, price);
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
	server_cmd("ls_weapon clear");
	for (new w = 0; w < g_n; w++)
	{
		server_cmd("ls_weapon def %d %s class=%s dmg=%.1f pellets=%d rate=%.3f spread=%.2f range=%.0f rmod=%.3f clip=%d reload=%.2f proj=%.0f mode=%s cost=%d team=%d fx=%s fxr=%.0f",
			w, BASES[g_base[w]][B_NAME], CLASS_WORDS[g_class[w]], g_damage[w], g_spread[w] == SP_PATTERN ? max(g_nPat[w], 1) : g_pellets[w],
			g_rate[w], g_spread[w] == SP_LASER ? 0.0 : g_spreadDeg[w], g_range[w], g_rangeMod[w], g_clip[w], g_reload[w],
			g_proj[w] != PJ_NONE ? g_projSpeed[w] : 0.0, MODE_WORDS[g_mode[w]], g_price[w], g_offerTeam[w], FX_WORDS[g_fx[w]], g_fxRadius[w]);
		server_cmd("ls_weapon offer %d %d", w, g_offer[w] && g_give[w] == GIVE_BUY ? 1 : 0);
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
