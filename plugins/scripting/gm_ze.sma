/*
	gm_ze - Zombie Escape on Zombie Plague 5.0 (the "ze" mode)

	ZP 5.0 runs its infection round; this adds the escape rules:
	  - the infection starts after a countdown (zp_gamemode_delay), with a HUD count;
	  - the first zombies (one per gm_ze_first_per players, at least one) go back to where they
	    spawned, with high health (gm_ze_zombie_health, the first ones zp_zombie_first_hp_multiplier
	    times that) and strong knockback (gm_ze_knockback scales ZP's, read by zp50_knockback);
	  - a zombie that dies comes back as a zombie (ZP's deathmatch), a human who dies (a fall, a
	    trap, a suicide) comes back as one too; the kill command is blocked (ZP);
	  - the map's end: a trigger_hurt that starts off and does 1000+ damage being switched on is
	    the escape going off - from then nobody comes back, and once no zombie is left the humans
	    have escaped and win; all zombies dead at any time with none to come back also wins;
	  - the zombies win once every human is infected, or when the round time runs out (the humans
	    still out are lost);
	  - zombies don't buy extra items (ZP's menu shows them none);
	  - speeds as classic CS 1.6 ZE servers play them: every zombie (the first ones too) runs at
	    gm_ze_zombie_speed (320) whatever ZP's zombie class says, and humans get gm_ze_human_speed_bonus
	    (20) on top of the gun in their hands (a knife's 250 runs 270). sv_maxspeed is kept at least as
	    high as the fastest of them (ze.cfg sets 9999; base.cfg puts 320 back for the next mode);
	  - classic ZE options, all off by default (as it played before): the first zombies held frozen at
	    their spawn for gm_ze_release seconds after the pick, with a countdown; someone who joins after
	    the pick spawns straight in as a zombie (gm_ze_late_zombie); the first zombies' health set to
	    gm_ze_first_health (0: zp_zombie_first_hp_multiplier times the others'; never below theirs); a crouching zombie's
	    knockback scaled by gm_ze_knockback_duck (read by zp50_knockback, in place of zp_knockback_ducking);
	  - a map whose end is known to kill everywhere (made for a server plugin that rescues the humans
	    there: ze_glacial_facility_dp's "copter" isn't in the map), listed in gm_ze_rescue_maps: the
	    humans within gm_ze_rescue units of whoever set the end off are rescued - the end's hurt
	    passes them by. Any other map plays by its own end, as it always did.
	Rounds are ended here, by ReGameDLL's endround: ze.cfg turns off the game's own team
	extermination check (mp_round_infinite f), which would end the round the moment a lone
	zombie fell, before it came back.

	The bot brain: "ls_mode ze on" each round and "ls_mode ze end" when the escape goes off
	(gm_zpbots tells it who is a zombie).

	Cvars: gm_ze 1, gm_ze_first_per 8, gm_ze_zombie_health 5000, gm_ze_knockback 2.0 (ze.cfg 2.5),
	gm_ze_zombie_speed 320, gm_ze_human_speed_bonus 20, gm_ze_release 0, gm_ze_late_zombie 0, gm_ze_first_health 0,
	gm_ze_knockback_duck 0.25 (ZP's own zp_knockback_ducking default: what played before),
	gm_ze_rescue 900, gm_ze_rescue_maps "" (map names, space-separated; ze.cfg lists the confirmed ones),
	gm_ze_debug 0
*/

#include <amxmodx>
#include <ls_lang>
#include <fakemeta>
#include <hamsandwich>
#include <cstrike>

#define PLUGIN  "GM Zombie Escape"
#define VERSION "1.0"
#define AUTHOR  "Loner-Strike"

native zp_core_is_zombie(id)
native zp_core_infect(id, attacker = 0)
native zp_gamemodes_get_current()
native zp_core_respawn_as_zombie(id, respawn_as_zombie = true)
// (ZP5's cs_maxspeed_api: the speed it puts back each time the game resets a player's speed)
native cs_set_player_maxspeed(id, Float:maxspeed, multiplier = false)

#define ZP_NO_GAME_MODE -2
#define ZP_ITEM_DONT_SHOW 2

#define TASK_COUNT 7100
#define TASK_CHECK 7101
#define TASK_CLOCK 7102
#define TASK_DOORS 7103
#define TASK_RELEASE 7104
#define TASK_ARMOR 7105
#define TASK_ARMORNOTE 7200

// CBaseToggle's m_toggle_state
#define TS_AT_BOTTOM 1
#define TS_GOING_DOWN 3

new g_pOn, g_pFirstPer, g_pHealth, g_pDebug
new g_pDelay, g_pRoundTime, g_pFirstMult
new g_pZombieSpeed, g_pHumanBonus, g_pMaxSpeed
new g_pRelease, g_pLateZombie, g_pFirstHealth
new g_pGravity, g_pHumanHealth
// humans buying armor (gm_ze_buy_armor 0, classic ZE: nobody has armor to stop a claw infecting): the armor a
// human has from the game itself (the spawn's: ZP's Human armor, the general Free armor), and told this round
new g_pBuyArmor, g_armorOk[33] = { 999, ... }, bool:g_helmOk[33], bool:g_armorTold[33]
new bool:g_held[33], g_releaseLeft
new bool:g_spawnedRound[33], Float:g_lateSeen[33]
new bool:g_started, bool:g_escape, bool:g_ended
new g_count
new Float:g_roundStart
new Float:g_spawn[33][3], Float:g_spawnAng[33][3], bool:g_hasSpawn[33]
new bool:g_brain
new g_hud
new g_sentBack, g_sentBots, bool:g_oneTeam
new g_train[64], Float:g_trainSpeed[64], g_trains
new bool:g_saved[33]
new g_pRescue, g_pRescueMaps, bool:g_rescue, Float:g_endAt[3], Float:g_pressAt[3], Float:g_pressTime = -999.0
// (what set each entity off, followed down the map's chain: where the person stood who pressed the button or walked into
// the trigger it started from, and when - for the end's "whoever set it off")
#define CHAIN_MAX 2048
new Float:g_chainAt[CHAIN_MAX][3], Float:g_chainTime[CHAIN_MAX]

// ZP cvars ze.cfg changes that ZP's own config doesn't set: back to ZP's defaults when the mode
// ends, so the next Zombie Plague mode plays as it always did
new const RESTORE[][][] =
{
	{ "zp_deathmatch", "0" }, { "zp_respawn_delay", "5" }, { "zp_respawn_zombies", "1" },
	{ "zp_respawn_humans", "1" }, { "zp_respawn_on_suicide", "0" }, { "zp_gamemode_delay", "10" },
	{ "zp_infection_allow_respawn", "1" }, { "zp_respawn_after_last_human", "1" },
	{ "zp_zombie_first_hp_multiplier", "2.0" }, { "zp_knockback_distance", "500" },
	{ "zp_human_unlimited_ammo", "0" }, { "zp_buy_custom_time", "15" },
	{ "zp_spawn_protection_time", "3" }, { "zp_zombie_fov", "110" }, { "zp_lighting", "d" },
	{ "zp_infection_chance", "1" }, { "zp_infection_min_players", "0" }, { "zp_human_armor_default", "0" }
}

public plugin_natives()
{
	register_library("gm_ze")
	set_native_filter("native_filter")
}

public native_filter(const name[], index, trap)
{
	return trap ? PLUGIN_CONTINUE : PLUGIN_HANDLED
}

// the links a map's end is set off through (a press or a trigger walked into starts it; these pass it on)
new const CHAIN_CLASSES[][] = { "func_button", "func_rot_button", "button_target", "multi_manager", "trigger_relay", "trigger_once", "trigger_multiple" }

public plugin_init()
{
	ls_register_dictionaries()
	register_plugin(PLUGIN, VERSION, AUTHOR)
	g_pOn = register_cvar("gm_ze", "1")
	g_pFirstPer = register_cvar("gm_ze_first_per", "8")
	g_pHealth = register_cvar("gm_ze_zombie_health", "10000")
	register_cvar("gm_ze_knockback", "2.0")	// (read by zp50_knockback)
	g_pZombieSpeed = register_cvar("gm_ze_zombie_speed", "320")
	g_pHumanBonus = register_cvar("gm_ze_human_speed_bonus", "20")
	g_pRelease = register_cvar("gm_ze_release", "0")
	g_pLateZombie = register_cvar("gm_ze_late_zombie", "0")
	g_pFirstHealth = register_cvar("gm_ze_first_health", "15000")
	register_cvar("gm_ze_knockback_duck", "0.25")	// (read by zp50_knockback)
	// a zombie's gravity (1: the class's own, as always; classic ZE 0.8) and a human's health (100: the class's)
	g_pGravity = register_cvar("gm_ze_zombie_gravity", "1.0")
	g_pHumanHealth = register_cvar("gm_ze_human_health", "100")
	g_pBuyArmor = register_cvar("gm_ze_buy_armor", "0")
	register_clcmd("vest", "cmd_buy_armor")
	register_clcmd("vesthelm", "cmd_buy_armor")
	g_pDebug = register_cvar("gm_ze_debug", "0")
	g_pRescue = register_cvar("gm_ze_rescue", "900")
	g_pRescueMaps = register_cvar("gm_ze_rescue_maps", "")
	register_cvar("gm_ze_version", VERSION, FCVAR_SERVER | FCVAR_SPONLY)

	register_event("HLTV", "ev_new_round", "a", "1=0", "2=0")
	register_logevent("ev_round_start", 2, "1=Round_Start")
	register_logevent("ev_round_end", 2, "1=Round_End")
	register_event("TextMsg", "ev_round_end", "a", "2=#Game_will_restart_in")
	// (RegisterHamPlayer: bots are another class, and RegisterHam on "player" misses them - the first
	// zombies' bots had no spawn noted, so they turned where they stood while people were sent back)
	RegisterHamPlayer(Ham_Spawn, "fw_spawn_post", 1)
	RegisterHamPlayer(Ham_Killed, "fw_killed_post", 1)
	// (after the game and ZP's cs_maxspeed_api: a weapon switch, a zoom, a spawn, an infection all come through here)
	RegisterHamPlayer(Ham_CS_Player_ResetMaxSpeed, "fw_reset_maxspeed_post", 1)
	register_forward(FM_PlayerPreThink, "fw_prethink")
	RegisterHam(Ham_Use, "trigger_hurt", "fw_hurt_use_post", 1)
	RegisterHam(Ham_Use, "func_button", "fw_button_use_post", 1)
	RegisterHam(Ham_Use, "func_rot_button", "fw_button_use_post", 1)
	RegisterHam(Ham_Touch, "trigger_once", "fw_trigger_touch_post", 1)
	RegisterHam(Ham_Touch, "trigger_multiple", "fw_trigger_touch_post", 1)
	for (new i = 0; i < sizeof CHAIN_CLASSES; i++)
		RegisterHam(Ham_Use, CHAIN_CLASSES[i], "fw_chain_use_pre", 0)
	g_hud = CreateHudSyncObj()
	g_oneTeam = engfunc(EngFunc_FindEntityByString, -1, "classname", "info_player_deathmatch") <= 0
		|| engfunc(EngFunc_FindEntityByString, -1, "classname", "info_player_start") <= 0
}

public plugin_cfg()
{
	g_pDelay = get_cvar_pointer("zp_gamemode_delay")
	g_pRoundTime = get_cvar_pointer("mp_roundtime")
	g_pFirstMult = get_cvar_pointer("zp_zombie_first_hp_multiplier")
	g_pMaxSpeed = get_cvar_pointer("sv_maxspeed")
	hook_cvar_change(g_pZombieSpeed, "speed_changed")
	hook_cvar_change(g_pHumanBonus, "speed_changed")
	hook_cvar_change(g_pGravity, "gravity_changed")
	if (g_pMaxSpeed)
		hook_cvar_change(g_pMaxSpeed, "speed_changed")
	raise_maxspeed()
	new ver = get_cvar_pointer("ls_mode_ver")
	g_brain = ver && get_pcvar_num(ver) >= 5
	set_task(0.5, "task_check", TASK_CHECK, _, _, "b")
	set_task(1.0, "task_clock", TASK_CLOCK, _, _, "b")
	set_task(0.25, "task_armor", TASK_ARMOR, _, _, "b")
	brain("ze on")
	// (an env_explosion takes itself out after it goes off, and a new round doesn't bring it back:
	// made repeatable, it's there again next round - ze_blackmesa_cave's lost its blast after one)
	new x = -1
	while ((x = engfunc(EngFunc_FindEntityByString, x, "classname", "env_explosion")) > 0)
		set_pev(x, pev_spawnflags, pev(x, pev_spawnflags) | 2)
	// (each train's speed as the map made it: a path_corner's speed sticks into the next round)
	new e = -1
	while ((e = engfunc(EngFunc_FindEntityByString, e, "classname", "func_train")) > 0 && g_trains < sizeof g_train)
	{
		g_train[g_trains] = e
		pev(e, pev_speed, g_trainSpeed[g_trains++])
	}
}

public plugin_end()
{
	brain("ze off")
	for (new i = 0; i < sizeof RESTORE; i++)
		if (get_cvar_pointer(RESTORE[i][0]))
			set_cvar_string(RESTORE[i][0], RESTORE[i][1])
}

brain(const what[])
{
	if (g_brain)
		server_cmd("ls_mode %s", what)
}

dbg(const fmt[], any:...)
{
	if (!get_pcvar_num(g_pDebug))
		return
	new line[192]
	vformat(line, charsmax(line), fmt, 2)
	log_amx("%s", line)
}

// this map is one whose end is confirmed to kill everywhere (gm_ze_rescue_maps)
bool:rescue_map()
{
	new list[256], map[64], word[64], pos = 0
	get_pcvar_string(g_pRescueMaps, list, charsmax(list))
	get_mapname(map, charsmax(map))
	while (pos < strlen(list))
	{
		pos = argparse(list, pos, word, charsmax(word))
		if (pos < 0)
			break
		if (equali(word, map))
			return true
	}
	return false
}

/* ---- the round ---- */

// the rescued take damage again
unsave()
{
	for (new id = 1; id <= MaxClients; id++)
		if (g_saved[id])
		{
			g_saved[id] = false
			if (is_user_alive(id))
				set_pev(id, pev_takedamage, DAMAGE_AIM)
		}
}

public ev_new_round()
{
	arrayset(g_armorTold, false, sizeof g_armorTold)
	g_started = false
	g_escape = false
	g_rescue = false
	g_ended = false
	unsave()
	remove_task(TASK_COUNT)
	release_all()
	for (new id = 1; id <= MaxClients; id++)
	{
		g_spawnedRound[id] = false
		g_lateSeen[id] = 0.0
	}
	if (!get_pcvar_num(g_pOn))
		return
	brain("ze on")
	raise_maxspeed()
	g_count = g_pDelay ? get_pcvar_num(g_pDelay) : 10
	set_task(1.0, "task_count", TASK_COUNT, _, _, "a", g_count)
	// (once the game has put the map back: this message comes just before it does)
	set_task(0.1, "task_doors", TASK_DOORS)
}

// The game puts a door back by closing it at its own speed: a slow one stood open into the new
// round for seconds (a hold's door, the escape's). Shut at once instead, as a new round should be;
// and a train gets back its own speed (the last path_corner's stuck: the escape train ran 6x fast)
public task_doors()
{
	new const DOORS[][] = { "func_door", "func_door_rotating" }
	new Float:zero[3], n = 0
	for (new k = 0; k < sizeof DOORS; k++)
	{
		new e = -1
		while ((e = engfunc(EngFunc_FindEntityByString, e, "classname", DOORS[k])) > 0)
		{
			if (ExecuteHam(Ham_GetToggleState, e) != TS_GOING_DOWN)
				continue
			ExecuteHam(Ham_SetToggleState, e, TS_AT_BOTTOM)
			set_pev(e, pev_velocity, zero)
			set_pev(e, pev_avelocity, zero)
			n++
		}
	}
	for (new i = 0; i < g_trains; i++)
		if (pev_valid(g_train[i]))
			set_pev(g_train[i], pev_speed, g_trainSpeed[i])
	if (n)
		dbg("ze: %d doors shut for the new round", n)
}

public ev_round_start()
{
	g_roundStart = get_gametime()
	// (one whose spawn was missed - the very first bot, in before the hook is: where it starts the round)
	for (new id = 1; id <= MaxClients; id++)
		if (!g_hasSpawn[id])
			fw_spawn_post(id)
}

public ev_round_end()
{
	unsave()
	release_all()
	g_ended = true
	g_started = false
	remove_task(TASK_COUNT)
}

public task_count()
{
	if (--g_count <= 0 || g_started)
		return
	set_hudmessage(255, 160, 40, -1.0, 0.25, 0, 0.0, 1.1, 0.0, 0.0, -1)
	ShowSyncHudMsg(0, g_hud, "%L", LANG_PLAYER, "ZE_INFECTION_IN", g_count)
	if (g_count <= 5)
		client_cmd(0, "spk ^"fvox/%s^"", g_count == 1 ? "one" : g_count == 2 ? "two" : g_count == 3 ? "three" : g_count == 4 ? "four" : "five")
}

public fw_spawn_post(id)
{
	if (!is_user_alive(id))
		return
	armor_note_later(id)
	if (g_oneTeam)
		mend_spawn(id)
	pev(id, pev_origin, g_spawn[id])
	pev(id, pev_v_angle, g_spawnAng[id])
	g_hasSpawn[id] = true
	// (in the round: on a team with a model picked - the game spawns a player once as they connect too)
	new team = get_user_team(id)
	if ((team == 1 || team == 2) && get_ent_data(id, "CBasePlayer", "m_iJoiningState") == 0)
		g_spawnedRound[id] = true
}

// A map with spawns for one team only (ze_dustwood_lb: 84 for the CTs, none for the Ts): the game puts the
// other team's players at the middle of the world, in the floor or the void. To one of the map's spawns
mend_spawn(id)
{
	new Float:at[3], Float:o[3], e, pick, Float:best = 999999.0
	pev(id, pev_origin, o)
	static const CLS[][] = { "info_player_start", "info_player_deathmatch" }
	for (new k = 0; k < sizeof CLS; k++)
	{
		e = -1
		while ((e = engfunc(EngFunc_FindEntityByString, e, "classname", CLS[k])) > 0)
		{
			pev(e, pev_origin, at)
			if (get_distance_f(at, o) < 64.0)
				return
			// (one with nobody on it, any of them)
			new bool:taken
			for (new p = 1; p <= MaxClients && !taken; p++)
			{
				if (p == id || !is_user_alive(p))
					continue
				new Float:po[3]
				pev(p, pev_origin, po)
				taken = get_distance_f(po, at) < 48.0
			}
			new Float:v = (taken ? 1000.0 : 0.0) + random_float(0.0, 100.0)
			if (v < best)
			{
				best = v
				pick = e
			}
		}
	}
	if (!pick)
		return
	pev(pick, pev_origin, at)
	at[2] += 1.0
	engfunc(EngFunc_SetOrigin, id, at)
	new Float:ang[3]
	pev(pick, pev_angles, ang)
	set_pev(id, pev_angles, ang)
	set_pev(id, pev_v_angle, ang)
	set_pev(id, pev_fixangle, 1)
	dbg("ze: no spawn for this team on the map: %d put at one of the others", id)
}

public client_disconnected(id)
{
	g_held[id] = false
	g_spawnedRound[id] = false
	g_lateSeen[id] = 0.0
	g_saved[id] = false
	g_hasSpawn[id] = false
}

// ZP's infection round began: its first zombie is picked; pick the rest, send them all back
public zp_fw_gamemodes_start(game_mode_id)
{
	if (!get_pcvar_num(g_pOn))
		return
	g_started = true
	remove_task(TASK_COUNT)
	new alive[32], n = 0, first = 0
	for (new id = 1; id <= MaxClients; id++)
	{
		if (!is_user_alive(id))
			continue
		if (zp_core_is_zombie(id))
			first = id
		else
			alive[n++] = id
	}
	new per = max(2, get_pcvar_num(g_pFirstPer))
	new want = max(1, (n + 1 + per - 1) / per) - (first ? 1 : 0)
	new Float:mult = g_pFirstMult ? get_pcvar_float(g_pFirstMult) : 2.0
	while (want-- > 0 && n > 1)
	{
		new k = random(n)
		new id = alive[k]
		alive[k] = alive[--n]
		zp_core_infect(id, id)
	}
	g_sentBack = g_sentBots = 0
	// the first zombies' health: the setting's, or (0) ZP's multiplier times the others' - never less than theirs
	new Float:firstHp = get_pcvar_float(g_pFirstHealth)
	if (firstHp <= 0.0)
		firstHp = float(get_pcvar_num(g_pHealth)) * mult
	firstHp = floatmax(firstHp, float(get_pcvar_num(g_pHealth)))
	for (new id = 1; id <= MaxClients; id++)
		if (is_user_alive(id) && zp_core_is_zombie(id))
		{
			send_back(id)
			set_pev(id, pev_health, firstHp)
			hold(id)
		}
	start_release()
	dbg("ze: infection started, %d humans, %d first zombies sent back (%d bots), held %d s, first health %.0f", n, g_sentBack, g_sentBots, get_pcvar_num(g_pRelease), firstHp)
}

send_back(id)
{
	if (!g_hasSpawn[id])
	{
		log_amx("[ze] a first zombie (%d) has no spawn noted: not sent back", id)
		return
	}
	ls_happened("ze_on_first", id)
	g_sentBack++
	if (is_user_bot(id))
		g_sentBots++
	new Float:zero[3]
	set_pev(id, pev_velocity, zero)
	engfunc(EngFunc_SetOrigin, id, g_spawn[id])
	set_pev(id, pev_angles, g_spawnAng[id])
	set_pev(id, pev_v_angle, g_spawnAng[id])
	set_pev(id, pev_fixangle, 1)
}

// a zombie's health and speed: ZE's, not the class's (the first zombie's multiplier comes after, from ZP).
// (zp50_class_zombie set its class's speed in this same forward, before this plugin's turn: ZE's
// replaces it in cs_maxspeed_api, which puts it back on every reset whichever hook runs first)
public zp_fw_core_infect_post(id, attacker)
{
	ze_infected(id, attacker)
	if (!get_pcvar_num(g_pOn) || !is_user_alive(id))
		return
	set_pev(id, pev_health, float(get_pcvar_num(g_pHealth)))
	apply_gravity(id)
	apply_speed(id)
}

// a human (each spawn, and an antidote): ZE's health when it isn't the class's 100
public zp_fw_core_cure_post(id, attacker)
{
	armor_note_later(id)
	if (!get_pcvar_num(g_pOn) || !is_user_alive(id))
		return
	new hp = get_pcvar_num(g_pHumanHealth)
	if (hp > 0 && hp != 100)
		set_pev(id, pev_health, float(clamp(hp, 1, 2000)))
}

/* ---- gravity ---- */

// a zombie's gravity: ZE's when it isn't 1 (the class's own, Classic Zombie's 1.0, as it always played)
apply_gravity(id)
{
	new Float:g = get_pcvar_float(g_pGravity)
	if (g > 0.0 && floatabs(g - 1.0) > 0.001 && zp_core_is_zombie(id))
		set_pev(id, pev_gravity, floatclamp(g, 0.1, 2.0))
}

// changed while ZE plays (the Rules page): the zombies now (back to 1.0 when it goes back to 1)
public gravity_changed(pcvar, const old[], const now[])
{
	new Float:g = floatclamp(str_to_float(now), 0.1, 2.0)
	for (new id = 1; id <= MaxClients; id++)
		if (is_user_alive(id) && zp_core_is_zombie(id))
			set_pev(id, pev_gravity, g)
}

/* ---- speeds ---- */

Float:zombie_speed()
	return floatclamp(get_pcvar_float(g_pZombieSpeed), 100.0, 2000.0)

Float:human_bonus()
	return floatclamp(get_pcvar_float(g_pHumanBonus), 0.0, 500.0)

// sv_maxspeed caps everyone's run: at least the fastest speed here (a zombie, or a human with a scout's 260)
raise_maxspeed()
{
	if (!g_pMaxSpeed || !get_pcvar_num(g_pOn))
		return
	new Float:need = floatmax(zombie_speed(), 260.0 + human_bonus())
	if (get_pcvar_float(g_pMaxSpeed) < need)
	{
		log_amx("[ze] sv_maxspeed %.0f raised to %.0f: ZE's speeds need it", get_pcvar_float(g_pMaxSpeed), need)
		set_pcvar_float(g_pMaxSpeed, need)
	}
}

// a zombie: ZE's speed, kept by cs_maxspeed_api; then the speed worked out again now
apply_speed(id)
{
	if (zp_core_is_zombie(id))
		cs_set_player_maxspeed(id, zombie_speed(), false)
	ExecuteHamB(Ham_CS_Player_ResetMaxSpeed, id)
}

// The game has just put this player's speed back (its gun's, or 1 in freeze time or frozen by a frost
// grenade - those stay): a zombie runs at ZE's speed, a human gets the bonus on top of the gun's
public fw_reset_maxspeed_post(id)
{
	if (!get_pcvar_num(g_pOn) || !is_user_alive(id))
		return
	new Float:m
	pev(id, pev_maxspeed, m)
	if (m <= 1.0)
		return
	new Float:s = zp_core_is_zombie(id) ? zombie_speed() : m + human_bonus()
	if (s == m)
		return
	set_pev(id, pev_maxspeed, s)
	engfunc(EngFunc_SetClientMaxspeed, id, s)
}

// a setting changed while ZE plays (the Rules page): everyone at the new speed now
public speed_changed(pcvar, const old[], const now[])
{
	if (pcvar == g_pMaxSpeed)
	{
		// (someone lowered it below ZE's speeds: up again, next frame - not inside its own change)
		set_task(0.1, "raise_maxspeed_task")
		return
	}
	raise_maxspeed()
	for (new id = 1; id <= MaxClients; id++)
		if (is_user_alive(id))
			apply_speed(id)
}

public raise_maxspeed_task()
	raise_maxspeed()

// once the escape went off nobody comes back
public zp_fw_deathmatch_respawn_pre(id)
{
	return (g_escape || g_ended) ? PLUGIN_HANDLED : PLUGIN_CONTINUE
}

public zp_fw_items_select_pre(id, itemid, ignorecost)
{
	return (get_pcvar_num(g_pOn) && zp_core_is_zombie(id)) ? ZP_ITEM_DONT_SHOW : PLUGIN_CONTINUE
}

// the map's end: a kill-everyone trigger_hurt switched on
// (Ham hands Use's own order on: who set it off first, then what passed it on)
public fw_hurt_use_post(ent, activator, caller, use_type, Float:value)
{
	if (!pev_valid(ent) || g_escape || !g_started)
		return
	new Float:dmg
	pev(ent, pev_dmg, dmg)
	if (dmg < 1000.0 || pev(ent, pev_solid) != SOLID_TRIGGER)
		return
	g_escape = true
	new name[32]
	pev(ent, pev_targetname, name, charsmax(name))
	// (an end that kills everywhere: the humans by whoever set it off are rescued)
	g_rescue = false
	if (rescue_map() && get_pcvar_float(g_pRescue) > 0.0)
	{
		// (whoever set it off: where the press or the trigger walked into stood that the map's chain started from -
		// the presser may have moved on or been taken since; else the person the chain passed along, where they are;
		// else what passed it on, or the link that names this end as its target (a delayed one comes in a stand-in);
		// else the last press or trigger walked into - a minute or two before, the end's countdown. ze_glacial_facility_dp's
		// end came round the last trigger a straggler walked into, 1300 units off, and saved one)
		if (chain_from(caller, g_endAt))
			g_rescue = true
		else if (activator >= 1 && activator <= MaxClients && is_user_alive(activator) && !zp_core_is_zombie(activator))
		{
			g_rescue = true
			pev(activator, pev_origin, g_endAt)
		}
		else if (chain_from(activator, g_endAt) || chain_naming(name, g_endAt))
			g_rescue = true
		else if (get_gametime() - g_pressTime < 150.0)
		{
			g_rescue = true
			g_endAt = g_pressAt
		}
	}
	if (g_rescue && get_pcvar_num(g_pDebug))
	{
		new who[32] = "-"
		if (activator >= 1 && activator <= MaxClients && is_user_connected(activator))
			get_user_name(activator, who, charsmax(who))
		new cc[32], cn[32]
		if (pev_valid(caller)) { pev(caller, pev_classname, cc, charsmax(cc)); pev(caller, pev_targetname, cn, charsmax(cn)); }
		dbg("ze: rescue center %.0f %.0f %.0f (set off by %d %s, passed on by %d %s %s, chain from %s, last press/trigger %.0f s ago at %.0f %.0f %.0f)", g_endAt[0], g_endAt[1], g_endAt[2],
			activator, who, caller, cc, cn, caller > 0 && caller < CHAIN_MAX && g_chainTime[caller] >= g_roundStart ? "its start" : "elsewhere",
			get_gametime() - g_pressTime, g_pressAt[0], g_pressAt[1], g_pressAt[2])
	}
	new saved = 0
	if (g_rescue)
	{
		// (out of harm's way: the hurt doesn't take them, nor anything else, till the round is over)
		new Float:o[3], Float:r = get_pcvar_float(g_pRescue)
		for (new id = 1; id <= MaxClients; id++)
		{
			if (!is_user_alive(id) || zp_core_is_zombie(id))
				continue
			pev(id, pev_origin, o)
			if (get_distance_f(o, g_endAt) > r)
				continue
			set_pev(id, pev_takedamage, DAMAGE_NO)
			g_saved[id] = true
			saved++
		}
	}
	dbg("ze: the escape went off (%s, %.0f damage)%s %d", name, dmg, g_rescue ? ", humans rescued by it:" : "", saved)
	ls_happened("ze_on_escape", is_user_connected(activator) ? activator : 0)
	brain("ze end")
}

public fw_killed_post(victim, attacker, shouldgib)
{
	fw_killed_held(victim)
	set_task(0.1, "task_check", TASK_CHECK + 100)
	if (g_started && get_pcvar_num(g_pDebug))
	{
		new Float:o[3], name[32], cls[32]
		pev(victim, pev_origin, o)
		get_user_name(victim, name, charsmax(name))
		if (pev_valid(attacker))
			pev(attacker, pev_classname, cls, charsmax(cls))
		dbg("ze: died %s (%s) by %s at %.0f %.0f %.0f (%.0f s in)", name, zp_core_is_zombie(victim) ? "zombie" : "human", cls, o[0], o[1], o[2], get_gametime() - g_roundStart)
	}
}

public zp_fw_core_infect(id, attacker)
{
	set_task(0.1, "task_check", TASK_CHECK + 100)
	if (g_started && get_pcvar_num(g_pDebug) && is_user_alive(id))
	{
		new Float:o[3], name[32]
		pev(id, pev_origin, o)
		get_user_name(id, name, charsmax(name))
		dbg("ze: infected %s at %.0f %.0f %.0f (%.0f s in)", name, o[0], o[1], o[2], get_gametime() - g_roundStart)
	}
}

// (gm_ze_debug: who pressed what, for the sims)
public fw_button_use_post(ent, caller, activator, use_type, Float:value)
{
	if (!is_user_connected(activator) || !pev_valid(ent))
		return
	if (is_user_alive(activator) && !zp_core_is_zombie(activator))
	{
		ls_happened("ze_on_button", activator, ent)
		pev(activator, pev_origin, g_pressAt)
		g_pressTime = get_gametime()
	}
	if (!get_pcvar_num(g_pDebug))
		return
	new tgt[32], name[32]
	pev(ent, pev_target, tgt, charsmax(tgt))
	get_user_name(activator, name, charsmax(name))
	dbg("ze: %s pressed %d (%s) %.0f s in", name, ent, tgt, get_gametime() - g_roundStart)
}

// a human walking into a trigger that sets something off (an end that goes off on arrival)
public fw_trigger_touch_post(ent, toucher)
{
	if (!g_started || toucher < 1 || toucher > MaxClients || !is_user_alive(toucher) || zp_core_is_zombie(toucher) || !pev_valid(ent))
		return
	new tgt[2]
	pev(ent, pev_target, tgt, charsmax(tgt))
	if (!tgt[0])
		return
	pev(toucher, pev_origin, g_pressAt)
	g_pressTime = get_gametime()
}

// (an entity of the chain set off this round: where its start was pressed)
bool:chain_from(ent, Float:at[3])
{
	if (ent <= 0 || ent >= CHAIN_MAX || g_chainTime[ent] < g_roundStart || g_chainTime[ent] <= 0.0)
		return false
	at = g_chainAt[ent]
	return true
}

// (the chain link used most lately this round that names this as its target - a delayed use comes in a stand-in
// "DelayedUse" that carries no person when a relay set it off)
bool:chain_naming(const name[], Float:at[3])
{
	if (!name[0])
		return false
	new best = 0, e = -1
	while ((e = engfunc(EngFunc_FindEntityByString, e, "target", name)) > 0)
		if (e < CHAIN_MAX && g_chainTime[e] >= g_roundStart && g_chainTime[e] > 0.0 && (!best || g_chainTime[e] > g_chainTime[best]))
			best = e
	return best ? chain_from(best, at) : false
}

// each link used: where it was set off from - the start of what passed it on, else the person (alive, a human)
// who pressed or walked in, else the start of who it was passed for. Before the link runs: a button that fires at
// once passes it on inside its own use (ze_glacial_facility_dp's end button, then the chain was lost)
public fw_chain_use_pre(ent, activator, caller, use_type, Float:value)
{
	if (ent <= 0 || ent >= CHAIN_MAX)
		return
	new Float:at[3]
	if (chain_from(caller, at)) {}
	else if (activator >= 1 && activator <= MaxClients && is_user_alive(activator) && !zp_core_is_zombie(activator))
		pev(activator, pev_origin, at)
	else if (!chain_from(activator, at))
		return
	g_chainAt[ent] = at
	g_chainTime[ent] = get_gametime()
	if (get_pcvar_num(g_pDebug) > 1)
	{
		new c[32], n[32]
		pev(ent, pev_classname, c, charsmax(c))
		pev(ent, pev_targetname, n, charsmax(n))
		dbg("ze: chain %d %s %s used (by %d, passed on by %d) from %.0f %.0f %.0f", ent, c, n, activator, caller, at[0], at[1], at[2])
	}
}

/* ---- the first zombies held after the pick (gm_ze_release) ---- */

// frozen where they were sent back: no moving, no jumping (they can look round)
hold(id)
{
	if (get_pcvar_num(g_pRelease) <= 0)
		return
	g_held[id] = true
	set_pev(id, pev_flags, pev(id, pev_flags) | FL_FROZEN)
	new Float:zero[3]
	set_pev(id, pev_velocity, zero)
}

start_release()
{
	remove_task(TASK_RELEASE)
	g_releaseLeft = get_pcvar_num(g_pRelease)
	if (g_releaseLeft <= 0)
		return
	show_release()
	set_task(1.0, "task_release", TASK_RELEASE, _, _, "b")
}

show_release()
{
	set_hudmessage(255, 80, 40, -1.0, 0.25, 0, 0.0, 1.1, 0.0, 0.0, -1)
	ShowSyncHudMsg(0, g_hud, "%L", LANG_PLAYER, "ZE_RELEASE_IN", g_releaseLeft)
	if (g_releaseLeft <= 5)
		client_cmd(0, "spk ^"fvox/%s^"", g_releaseLeft == 1 ? "one" : g_releaseLeft == 2 ? "two" : g_releaseLeft == 3 ? "three" : g_releaseLeft == 4 ? "four" : "five")
}

public task_release()
{
	if (--g_releaseLeft > 0)
	{
		show_release()
		return
	}
	release_all()
	dbg("ze: the first zombies are released")
}

release_all()
{
	remove_task(TASK_RELEASE)
	g_releaseLeft = 0
	for (new id = 1; id <= MaxClients; id++)
	{
		if (!g_held[id])
			continue
		g_held[id] = false
		if (is_user_connected(id))
			set_pev(id, pev_flags, pev(id, pev_flags) & ~FL_FROZEN)
	}
}

// (kept still while held: a shot's knockback isn't a way out early - FL_FROZEN stops the keys, not a push)
public fw_prethink(id)
{
	if (g_releaseLeft <= 0 || !g_held[id])
		return
	new Float:v[3]
	pev(id, pev_velocity, v)
	if (v[0] != 0.0 || v[1] != 0.0)
	{
		v[0] = v[1] = 0.0
		if (v[2] > 0.0)
			v[2] = 0.0
		set_pev(id, pev_velocity, v)
	}
}

// a held one that dies (a trap at the spawn) comes back free
public fw_killed_held(id)
{
	if (g_held[id])
	{
		g_held[id] = false
		set_pev(id, pev_flags, pev(id, pev_flags) & ~FL_FROZEN)
	}
}

/* ---- late joiners as zombies (gm_ze_late_zombie) ---- */

// Someone on a team who hasn't spawned this round, after the pick and before the escape went off: the game would
// keep them out till the next round (20 s in, with both sides filled); in classic ZE they come straight in as a zombie
late_joiners()
{
	if (!get_pcvar_num(g_pLateZombie) || !g_started || g_escape || g_ended)
		return
	new Float:now = get_gametime()
	for (new id = 1; id <= MaxClients; id++)
	{
		if (!is_user_connected(id) || is_user_alive(id) || g_spawnedRound[id] || is_user_hltv(id))
			continue
		new team = get_user_team(id)
		// (joined: a team and a model picked)
		if ((team != 1 && team != 2) || get_ent_data(id, "CBasePlayer", "m_iJoiningState") != 0)
		{
			g_lateSeen[id] = 0.0
			continue
		}
		// (a moment on the team first)
		if (g_lateSeen[id] <= 0.0)
		{
			g_lateSeen[id] = now
			continue
		}
		if (now - g_lateSeen[id] < 1.0)
			continue
		g_lateSeen[id] = 0.0
		g_spawnedRound[id] = true
		zp_core_respawn_as_zombie(id, true)
		ExecuteHamB(Ham_CS_RoundRespawn, id)
		new name[32]
		get_user_name(id, name, charsmax(name))
		dbg("ze: %s joined after the pick: in as a zombie", name)
	}
}

/* ---- who won ---- */

public task_check()
{
	if (!g_started || g_ended || !get_pcvar_num(g_pOn) || zp_gamemodes_get_current() == ZP_NO_GAME_MODE)
		return
	late_joiners()
	new humans, zombies, waiting
	for (new id = 1; id <= MaxClients; id++)
	{
		if (!is_user_connected(id))
			continue
		new team = get_user_team(id)
		if (team != 1 && team != 2)
			continue
		if (is_user_alive(id))
		{
			if (zp_core_is_zombie(id))
				zombies++
			else
				humans++
		}
		else if (!g_escape)
			waiting++	// (comes back as a zombie)
	}
	if (!humans)
		end_round("T", "all humans infected")
	else if (!zombies && !waiting)
		end_round("CT", g_escape ? "escaped" : "no zombies left")
}

end_round(const side[], const why[])
{
	if (g_ended)
		return
	g_ended = true
	ze_over(side, why)
	new out = 0, total = 0
	for (new id = 1; id <= MaxClients; id++)
	{
		if (!is_user_connected(id) || (get_user_team(id) != 1 && get_user_team(id) != 2))
			continue
		total++
		if (is_user_alive(id) && !zp_core_is_zombie(id))
			out++
	}
	dbg("ze: round over, %s win (%s), %d of %d players human at the end, %.0f s in", side[0] == 'T' ? "zombies" : "humans", why, out, total, get_gametime() - g_roundStart)
	server_cmd("endround %s", side)
}

// time's up: the humans still out there are lost
public task_clock()
{
	if (!g_started || g_ended || !g_pRoundTime || g_roundStart <= 0.0)
		return
	new Float:left = get_pcvar_float(g_pRoundTime) * 60.0 - (get_gametime() - g_roundStart)
	if (left > 1.5)
		return
	for (new id = 1; id <= MaxClients; id++)
		if (is_user_alive(id) && !zp_core_is_zombie(id))
			user_silentkill(id)
	end_round("T", "time ran out")
}

/* ---- Game Mode Studio's Zombie Escape nodes (callfunc, no native needed; events: ls_happened.inc) ---- */
#include <ls_happened>

public api_zombie(id)
	return id >= 1 && id <= MaxClients && is_user_alive(id) && zp_core_is_zombie(id) ? 1 : 0

// (bitten by a zombie: not the first ones, nor one that died and came back)
ze_infected(id, attacker)
{
	if (g_started && attacker != id && attacker >= 1 && attacker <= MaxClients && is_user_connected(attacker))
		ls_happened("ze_on_infected", id, attacker)
}

ze_over(const side[], const why[])
{
	new bool:humans = side[0] == 'C'
	ls_happened("ze_on_end", humans ? 1 : 0, 0, why)
	if (humans && g_escape)
		for (new id = 1; id <= MaxClients; id++)
			if (is_user_alive(id) && !zp_core_is_zombie(id))
				ls_happened("ze_on_escaped", id)
}

/* ---- armor (gm_ze_buy_armor) ---- */

// Off (classic ZE, as z0h1r-LK/Zombie_Escape: no buy zone, ze_human_armor 0): a human can't buy kevlar or a
// helmet, whichever way - the buy menu's command, autobuy, rebuy or a bot's own buying, which never comes
// through here - so a claw infects. The commands are refused; whatever got through is taken back, with the money.
public cmd_buy_armor(id)
{
	if (get_pcvar_num(g_pBuyArmor) || !get_pcvar_num(g_pOn) || !is_user_alive(id) || zp_core_is_zombie(id))
		return PLUGIN_CONTINUE
	armor_told(id)
	return PLUGIN_HANDLED
}

armor_told(id)
{
	if (g_armorTold[id] || is_user_bot(id))
		return
	g_armorTold[id] = true
	client_print(id, print_center, "%L", id, "ZE_NO_ARMOR")
}

// the armor the spawn (or an antidote) gave: noted a moment later, after ZP's class, Human armor and Free armor
armor_note_later(id)
{
	g_armorOk[id] = 999
	remove_task(id + TASK_ARMORNOTE)
	set_task(0.5, "task_armor_note", id + TASK_ARMORNOTE)
}

public task_armor_note(taskid)
{
	new id = taskid - TASK_ARMORNOTE
	if (!is_user_alive(id))
		return
	new CsArmorType:t
	g_armorOk[id] = cs_get_user_armor(id, t)
	g_helmOk[id] = t == CS_ARMOR_VESTHELM
}

public task_armor()
{
	if (get_pcvar_num(g_pBuyArmor) || !get_pcvar_num(g_pOn))
		return
	for (new id = 1; id <= MaxClients; id++)
	{
		if (!is_user_alive(id) || g_armorOk[id] == 999 || zp_core_is_zombie(id))
			continue
		new CsArmorType:t, ar = cs_get_user_armor(id, t)
		new bool:helm = t == CS_ARMOR_VESTHELM
		new bool:vest = ar > g_armorOk[id]
		if (!vest && !(helm && !g_helmOk[id]))
			continue
		// a vest and helmet $1000, a vest $650, a helmet on a vest $350
		new price = vest ? ((helm && !g_helmOk[id]) ? 1000 : 650) : 350
		cs_set_user_armor(id, g_armorOk[id], g_armorOk[id] ? (g_helmOk[id] ? CS_ARMOR_VESTHELM : CS_ARMOR_KEVLAR) : CS_ARMOR_NONE)
		cs_set_user_money(id, min(cs_get_user_money(id) + price, 16000))
		dbg("ze: armor bought by %d taken back (%d armor, helmet %d), $%d refunded", id, ar, helm, price)
		armor_told(id)
	}
}
