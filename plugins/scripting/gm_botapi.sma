/*
	gm_botapi - the bot API: natives any AMX Mod X plugin can drive Loner-Strike's bots
	with (include/ls_bots.inc, docs/BOT-API.md), and good bots for mods it recognizes.

	The natives turn into the brain's server commands: ls_bot <bot> enemy / ignore /
	freeze / lookat / nopickup / noreload / knifeonly / fire / query (the game DLL's
	cs_bot_ls_api.cpp) and ls_mode goal / hunt / role / friend / foe / avoid / attract /
	enemyclass / enemyent (cs_bot_ls_modes.cpp). Without the brain (ls_api_ver missing) every
	native does nothing and lsbot_api_version() is 0.

	Mods it recognizes when they run outside the Game Mode Menu (by hand, from GameBanana):
	  Zombie Plague 4.3 (zp_delay), Zombie Plague 5.0 (zp_gamemode_delay), Biohazard
	  (bh_starttime), Zombie Escape (ze_release_time): the mode is set (ls_mode set zp43 /
	  zp50 / biohazard / ze) and every player's zombie state is followed - from the mod's
	  own forwards and natives - as the role "zombie" or "human" (ls_mode role).
	  Another zombie mod, on a zm_ / ze_ / zp_ map: a player with a zombie's model or claws
	  is a zombie (ls_mode set zombie); lsbot_zombie_team 1 or 2 says the zombies' team
	  instead, for a mod whose zombies look like anyone.
	  CSDM (csdm_active 1): ls_mode set csdm and the brain's deathmatch habits (bot_deathmatch).
	  Knife arenas (ka_ and 35hp_ maps): ls_mode set knife_arena and the brain's knife
	  fighting for every bot with a knife out (bot_ls_melee 2).
	Not in the menu's own modes for them (its Zombie Plague, Deathmatch, Knife Arena...),
	which set the bots up themselves, nor where the brain is switched off (bot_ls_fight 0).

	Cvars: lsbot_detect 1 (0: recognize nothing), lsbot_zombie_team 0 (1 T, 2 CT: the zombies'
	team in a zombie mod it doesn't know).
	Console: lsbot_info - the API's version, the mod it found, each bot's state.
*/

#include <amxmodx>
#include <ls_cmd>
#include <fakemeta>
#include <cstrike>

#define LSB_PROVIDER
#define LSB_OWN_PLUGIN_NATIVES
#include <ls_bots>

#define PLUGIN  "GM Bot API"
#define VERSION "1.0"
#define AUTHOR  "Loner-Strike"

#define TICK        0.1
#define TASK_TICK   48310
#define TASK_SLOW   48311
#define MAX_MARKS   32

// other mods' natives, all optional (native_filter): the zombie state from the mod itself
native zp_get_user_zombie(id)       // ZP 4.3
native zp_core_is_zombie(id)        // ZP 5.0
native is_user_zombie(id)           // Biohazard
native ze_is_user_zombie(id)        // Zombie Escape
// the Game Mode Menu's (gamemodes.amxx), optional too
native gm_modes_current()
native gm_modes_info(mode, id[], idlen, name[], namelen)

new bool:g_NoZp43, bool:g_NoZp50, bool:g_NoBh, bool:g_NoZe, bool:g_NoModes

new g_ApiVer
new g_pQuery, g_pDetect, g_pZombieTeam, g_pFight
new g_Mod = LSB_MOD_NONE
new bool:g_SetDm, g_OldDm, bool:g_SetMelee, Float:g_OldMelee

new g_FwSpotted, g_FwDied, g_FwZombie

new bool:g_Zombie[33], bool:g_ZombieKnown[33]
new g_Role[33][16]
new g_LastSpot[33]
// a go-to-entity, re-sent as the entity moves
new g_GoEnt[33], g_GoPrio[33], Float:g_GoUntil[33], Float:g_GoRadius[33]
// marked entities (every bot)
new g_MarkEnt[MAX_MARKS], g_MarkAction[MAX_MARKS], Float:g_MarkValue[MAX_MARKS], Float:g_MarkRadius[MAX_MARKS], Float:g_MarkUntil[MAX_MARKS]

public plugin_natives()
{
	register_library("ls_bots")
	register_native("lsbot_api_version", "n_api_version")
	register_native("lsbot_is_ours", "n_is_ours")
	register_native("lsbot_brain_on", "n_brain_on")
	register_native("lsbot_set_enemy", "n_set_enemy")
	register_native("lsbot_get_enemy", "n_get_enemy")
	register_native("lsbot_clear_enemy", "n_clear_enemy")
	register_native("lsbot_ignore", "n_ignore")
	register_native("lsbot_unignore", "n_unignore")
	register_native("lsbot_set_relation", "n_set_relation")
	register_native("lsbot_freeze", "n_freeze")
	register_native("lsbot_look_at", "n_look_at")
	register_native("lsbot_look_at_entity", "n_look_at_entity")
	register_native("lsbot_go_to", "n_go_to")
	register_native("lsbot_go_to_entity", "n_go_to_entity")
	register_native("lsbot_follow", "n_follow")
	register_native("lsbot_stop", "n_stop")
	register_native("lsbot_block_pickup", "n_block_pickup")
	register_native("lsbot_block_reload", "n_block_reload")
	register_native("lsbot_force_knife", "n_force_knife")
	register_native("lsbot_force_fire", "n_force_fire")
	register_native("lsbot_set_clip", "n_set_clip")
	register_native("lsbot_mark_entity", "n_mark_entity")
	register_native("lsbot_unmark_entity", "n_unmark_entity")
	register_native("lsbot_enemy_class", "n_enemy_class")
	register_native("lsbot_add_avoid", "n_add_avoid")
	register_native("lsbot_add_attract", "n_add_attract")
	register_native("lsbot_remove_area", "n_remove_area")
	register_native("lsbot_set_role", "n_set_role")
	register_native("lsbot_get_role", "n_get_role")
	register_native("lsbot_set_zombie", "n_set_zombie")
	register_native("lsbot_is_zombie", "n_is_zombie")
	register_native("lsbot_detected_mod", "n_detected_mod")
	register_native("lsbot_set_mode", "n_set_mode")
	register_native("lsbot_get_state", "n_get_state")
	register_native("lsbot_get_goal", "n_get_goal")
	register_native("lsbot_get_forced_enemy", "n_get_forced_enemy")
	register_native("lsbot_persona", "n_persona")
	set_native_filter("native_filter")
}

public native_filter(const name[], index, trap)
{
	if (trap)
		return PLUGIN_CONTINUE
	if (equal(name, "zp_get_user_zombie"))
		g_NoZp43 = true
	else if (equal(name, "zp_core_is_zombie"))
		g_NoZp50 = true
	else if (equal(name, "is_user_zombie"))
		g_NoBh = true
	else if (equal(name, "ze_is_user_zombie"))
		g_NoZe = true
	else if (equal(name, "gm_modes_current") || equal(name, "gm_modes_info"))
		g_NoModes = true
	else if (equal(name, "people_arch"))
		return PLUGIN_HANDLED
	else
		return PLUGIN_CONTINUE
	return PLUGIN_HANDLED
}

// gm_people's archetype, optional
native people_arch(id, out[], len)

public plugin_init()
{
	register_plugin(PLUGIN, VERSION, AUTHOR)
	g_pDetect = register_cvar("lsbot_detect", "1")
	g_pZombieTeam = register_cvar("lsbot_zombie_team", "0")
	register_event("DeathMsg", "ev_death", "a")
	register_srvcmd("lsbot_info", "cmd_info")
	g_FwSpotted = CreateMultiForward("lsbot_on_spotted", ET_IGNORE, FP_CELL, FP_CELL)
	g_FwDied = CreateMultiForward("lsbot_on_died", ET_IGNORE, FP_CELL, FP_CELL)
	g_FwZombie = CreateMultiForward("lsbot_on_zombie", ET_IGNORE, FP_CELL, FP_CELL)
}

public plugin_cfg()
{
	g_ApiVer = get_cvar_num("ls_api_ver")
	g_pQuery = get_cvar_pointer("ls_bot_q")
	g_pFight = get_cvar_pointer("bot_ls_fight")
	if (!g_ApiVer)
		return
	set_task(TICK, "task_tick", TASK_TICK, _, _, "b")
	set_task(0.5, "task_slow", TASK_SLOW, _, _, "b")
	// (after every plugin's cfg and the mode's: the menu's cvars are set by then)
	set_task(1.0, "detect")
}

public plugin_end()
{
	// (cvars outlive the map: what this set for a mod goes back)
	if (g_SetDm)
		set_cvar_num("bot_deathmatch", g_OldDm)
	if (g_SetMelee)
		set_cvar_float("bot_ls_melee", g_OldMelee)
}

public client_disconnected(id)
{
	g_Zombie[id] = false
	g_ZombieKnown[id] = false
	g_Role[id][0] = EOS
	g_LastSpot[id] = 0
	g_GoEnt[id] = 0
	// bots walking to this player, and the marks on them, end with them: whoever takes the slot
	// next isn't the one they were for (task_slow would send them after the newcomer)
	for (new b = 1; b <= MaxClients; b++)
	{
		if (g_GoEnt[b] != id)
			continue
		g_GoEnt[b] = 0
		if (ours(b))
			server_cmd("ls_mode goal_clear %d %d", b, id)
	}
	for (new m = 0; m < MAX_MARKS; m++)
		if (g_MarkEnt[m] == id)
			unmark(m)
}

/* ---- helpers ------------------------------------------------------------ */

bool:ours(id)
{
	return g_ApiVer > 0 && id >= 1 && id <= MaxClients && is_user_connected(id) && is_user_bot(id)
}

bool:player_ok(id)
{
	return id >= 1 && id <= MaxClients && is_user_connected(id)
}

bool:ent_ok(ent)
{
	return ent > 0 && pev_valid(ent)
}

// seconds as the brain takes them: below 0 till cleared
Float:secs_arg(Float:secs)
{
	return secs < 0.0 ? -1.0 : secs
}

// The bot's state from the brain: true and its fields (ls_bot query, read back at once). Asked
// through ls_cmd, never the command queue (ls_cmd.inc: running the queue here could run a map
// change inside this native). No answer from a brain without ls_cmd, or while the map changes.
bool:query(bot, out[], len)
{
	out[0] = EOS
	if (!ours(bot) || !g_pQuery)
		return false
	set_pcvar_string(g_pQuery, "")
	if (!ls_brain_now("ls_bot %d query", bot))
		return false
	get_pcvar_string(g_pQuery, out, len)
	return out[0] != EOS
}

// The nth space-separated field of a query (0 first); the last one (the name) runs to the end
query_field(const q[], n, out[], len, bool:rest = false)
{
	new pos = 0, i = 0
	out[0] = EOS
	while (i < n && q[pos])
	{
		while (q[pos] && q[pos] != ' ')
			pos++
		while (q[pos] == ' ')
			pos++
		i++
	}
	if (rest)
		return copy(out, len, q[pos])
	new c = 0
	while (q[pos] && q[pos] != ' ' && c < len)
		out[c++] = q[pos++]
	out[c] = EOS
	return c
}

query_int(const q[], n)
{
	new f[16]
	query_field(q, n, f, charsmax(f))
	return str_to_num(f)
}

set_role(id, const role[])
{
	copy(g_Role[id], charsmax(g_Role[]), role)
	server_cmd("ls_mode role %d %s", id, role[0] ? role : "-")
}

set_zombie(id, bool:zombie)
{
	new bool:was = g_Zombie[id], bool:known = g_ZombieKnown[id]
	g_Zombie[id] = zombie
	g_ZombieKnown[id] = true
	if (known && was == zombie)
		return
	if (g_ApiVer)
		set_role(id, zombie ? "zombie" : "human")
	new ret
	ExecuteForward(g_FwZombie, ret, id, zombie)
}

bool:zombie_mod()
{
	return g_Mod == LSB_MOD_ZP43 || g_Mod == LSB_MOD_ZP50 || g_Mod == LSB_MOD_BIOHAZARD || g_Mod == LSB_MOD_ZE || g_Mod == LSB_MOD_ZOMBIE
}

/* ---- the brain's think: spotted, go-to-entity, marks ------------------------ */

public task_tick()
{
	new ret
	for (new id = 1; id <= MaxClients; id++)
	{
		if (!ours(id) || !is_user_alive(id))
		{
			g_LastSpot[id] = 0
			continue
		}
		// (who it's fighting in view, as the brain publishes it: pev->euser4)
		new foe = pev(id, pev_euser4)
		if (foe != g_LastSpot[id])
		{
			g_LastSpot[id] = foe
			if (foe > 0 && foe <= MaxClients)
				ExecuteForward(g_FwSpotted, ret, id, foe)
		}
	}
}

public task_slow()
{
	new Float:now = get_gametime(), Float:o[3]
	for (new id = 1; id <= MaxClients; id++)
	{
		new ent = g_GoEnt[id]
		if (!ent)
			continue
		if (!ours(id) || !ent_ok(ent) || (g_GoUntil[id] > 0.0 && now >= g_GoUntil[id]))
		{
			g_GoEnt[id] = 0
			continue
		}
		send_goal(id, ent, g_GoPrio[id], g_GoUntil[id] > 0.0 ? g_GoUntil[id] - now : -1.0, g_GoRadius[id])
	}
	for (new m = 0; m < MAX_MARKS; m++)
	{
		new ent = g_MarkEnt[m]
		if (!ent)
			continue
		if (!ent_ok(ent) || (g_MarkUntil[m] > 0.0 && now >= g_MarkUntil[m]))
		{
			unmark(m)
			continue
		}
		if (g_MarkAction[m] == LSB_GOTO)
		{
			pev(ent, pev_origin, o)
			// (a short life, renewed: it goes with the entity)
			server_cmd("ls_mode attract lsb_g%d %.0f %.0f %.0f %.0f %.2f 1.5", ent, o[0], o[1], o[2], g_MarkRadius[m], g_MarkValue[m])
		}
	}
	if (zombie_mod())
		zombie_poll()
}

send_goal(bot, ent, prio, Float:secs, Float:radius)
{
	new Float:o[3]
	pev(ent, pev_origin, o)
	if (ent <= MaxClients)
		o[2] -= 36.0	// (a player's origin is its middle: the floor under it)
	server_cmd("ls_mode goal %d go_hold %.0f %.0f %.0f %d %d %.1f %.0f", bot, o[0], o[1], o[2], ent, prio, secs < 0.0 ? 0.0 : secs, radius)
}

unmark(m)
{
	new ent = g_MarkEnt[m]
	switch (g_MarkAction[m])
	{
		case LSB_ATTACK: server_cmd("ls_mode enemyent %d 0", ent)
		case LSB_AVOID: server_cmd("ls_mode forget lsb_a%d", ent)
		case LSB_GOTO: server_cmd("ls_mode forget lsb_g%d", ent)
	}
	g_MarkEnt[m] = 0
}

public ev_death()
{
	new killer = read_data(1), victim = read_data(2)
	if (!player_ok(victim))
		return
	g_GoEnt[victim] = 0
	if (ours(victim))
	{
		new ret
		ExecuteForward(g_FwDied, ret, victim, player_ok(killer) ? killer : 0)
	}
}

/* ---- recognizing mods ---------------------------------------------------- */

// The Game Mode Menu's mode now ("" without the menu)
menu_mode(out[], len)
{
	out[0] = EOS
	if (g_NoModes || !LibraryExists("gm_modes", LibType_Library))
		return
	new mode = gm_modes_current()
	if (mode < 0)
		return
	new name[2]
	gm_modes_info(mode, out, len, name, 0)
}

bool:menu_mode_is(const mode[], const a[], const b[] = "", const c[] = "")
{
	return equal(mode, a) || (b[0] && equal(mode, b)) || (c[0] && equal(mode, c))
}

public detect()
{
	g_Mod = LSB_MOD_NONE
	if (!get_pcvar_num(g_pDetect))
		return
	// (the brain switched off: a mode steering the bots itself)
	if (g_pFight && !get_pcvar_num(g_pFight))
		return
	new mode[32], map[32], id[16]
	menu_mode(mode, charsmax(mode))
	get_mapname(map, charsmax(map))
	strtolower(map)

	// (its natives too: a mod's cvars stay when the server goes on to another mode without it)
	if (get_cvar_pointer("zp_gamemode_delay") && !g_NoZp50)
	{
		g_Mod = LSB_MOD_ZP50
		copy(id, charsmax(id), "zp50")
	}
	else if (get_cvar_pointer("zp_delay") && !g_NoZp43)
	{
		g_Mod = LSB_MOD_ZP43
		copy(id, charsmax(id), "zp43")
	}
	else if (get_cvar_pointer("bh_starttime") && !g_NoBh)
	{
		g_Mod = LSB_MOD_BIOHAZARD
		copy(id, charsmax(id), "biohazard")
	}
	else if (get_cvar_pointer("ze_release_time") && !g_NoZe)
	{
		g_Mod = LSB_MOD_ZE
		copy(id, charsmax(id), "ze")
	}
	else if (get_cvar_pointer("csdm_active") && get_cvar_num("csdm_active"))
	{
		g_Mod = LSB_MOD_CSDM
		copy(id, charsmax(id), "csdm")
	}
	else if (equal(map, "ka_", 3) || equal(map, "35hp_", 5))
	{
		g_Mod = LSB_MOD_KNIFE
		copy(id, charsmax(id), "knife_arena")
	}
	else if (equal(map, "zm_", 3) || equal(map, "ze_", 3) || equal(map, "zp_", 3) || get_pcvar_num(g_pZombieTeam))
	{
		// (an unknown zombie mod, maybe: only once a zombie shows - zombie_poll)
		g_Mod = LSB_MOD_ZOMBIE
		id[0] = EOS
	}

	// the menu's own modes for it set the bots up themselves
	if ((zombie_mod() && (menu_mode_is(mode, "zombie", "zp5", "basebuilder") || menu_mode_is(mode, "ze")))
		|| (g_Mod == LSB_MOD_CSDM && menu_mode_is(mode, "csdm", "csdm_ffa"))
		|| (g_Mod == LSB_MOD_KNIFE && menu_mode_is(mode, "knife")))
	{
		g_Mod = LSB_MOD_NONE
		return
	}
	if (id[0])
		server_cmd("ls_mode set %s", id)
	switch (g_Mod)
	{
		case LSB_MOD_CSDM:
		{
			if (!get_cvar_num("bot_deathmatch"))
			{
				g_OldDm = 0
				g_SetDm = true
				set_cvar_num("bot_deathmatch", 1)
			}
		}
		case LSB_MOD_KNIFE:
		{
			new Float:melee = get_cvar_float("bot_ls_melee")
			if (melee > 0.0 && melee < 2.0)
			{
				g_OldMelee = melee
				g_SetMelee = true
				set_cvar_float("bot_ls_melee", 2.0)
			}
		}
	}
	if (g_Mod != LSB_MOD_NONE)
		log_amx("[Loner-Strike] bot API: %s found, the bots play it (lsbot_detect 0 turns this off)", g_Mod == LSB_MOD_ZOMBIE ? "a zombie map" : id)
}

// Is this player a zombie now? 1 yes, 0 no, -1 can't tell
zombie_now(id)
{
	switch (g_Mod)
	{
		case LSB_MOD_ZP43: if (!g_NoZp43) return zp_get_user_zombie(id) ? 1 : 0
		case LSB_MOD_ZP50: if (!g_NoZp50) return zp_core_is_zombie(id) ? 1 : 0
		case LSB_MOD_BIOHAZARD: if (!g_NoBh) return is_user_zombie(id) ? 1 : 0
		case LSB_MOD_ZE: if (!g_NoZe) return ze_is_user_zombie(id) ? 1 : 0
	}
	if (!is_user_alive(id))
		return -1
	// (a mod we don't know: the team it puts zombies on, when the host said; else a zombie's
	// model or claws)
	new team = get_pcvar_num(g_pZombieTeam)
	if (team == 1 || team == 2)
		return _:cs_get_user_team(id) == team ? 1 : 0
	new s[64]
	pev(id, pev_viewmodel2, s, charsmax(s))
	strtolower(s)
	if (contain(s, "claw") != -1 || contain(s, "zombi") != -1)
		return 1
	cs_get_user_model(id, s, charsmax(s))
	strtolower(s)
	if (contain(s, "zombi") != -1)
		return 1
	return 0
}

zombie_poll()
{
	new bool:any = false
	for (new id = 1; id <= MaxClients; id++)
	{
		if (!is_user_connected(id))
			continue
		new z = zombie_now(id)
		if (z < 0)
			continue
		if (z == 1)
			any = true
		// (an unknown mod: the mode only once a zombie shows)
		if (g_Mod == LSB_MOD_ZOMBIE && !g_ZombieKnown[id] && z == 0)
			continue
		set_zombie(id, z == 1)
	}
	static bool:said
	if (g_Mod == LSB_MOD_ZOMBIE && any && !said)
	{
		said = true
		server_cmd("ls_mode set zombie")
	}
}

// the mods' own forwards (each mod calls the ones it has, by name)
mod_says(mod, id, bool:zombie)
{
	if (g_Mod == mod && player_ok(id))
		set_zombie(id, zombie)
}

public zp_user_infected_post(id, infector, nemesis)
{
	mod_says(LSB_MOD_ZP43, id, true)
}

public zp_user_humanized_post(id, survivor)
{
	mod_says(LSB_MOD_ZP43, id, false)
}

public zp_fw_core_infect_post(id, attacker)
{
	mod_says(LSB_MOD_ZP50, id, true)
}

public zp_fw_core_cure_post(id, attacker)
{
	mod_says(LSB_MOD_ZP50, id, false)
}

public event_infect(victim, attacker)
{
	mod_says(LSB_MOD_BIOHAZARD, victim, true)
}

public ze_user_infected(id, infector)
{
	mod_says(LSB_MOD_ZE, id, true)
}

public ze_user_humanized(id)
{
	mod_says(LSB_MOD_ZE, id, false)
}

/* ---- console --------------------------------------------------------------- */

public cmd_info()
{
	static const MODS[][] = { "none", "Zombie Plague 4.3", "Zombie Plague 5.0", "Biohazard", "Zombie Escape", "a zombie mod", "CSDM", "a knife arena" }
	server_print("bot API %d (ls_api_ver), mod found: %s", g_ApiVer, MODS[g_Mod])
	new q[192]
	for (new id = 1; id <= MaxClients; id++)
	{
		if (!ours(id))
			continue
		query(id, q, charsmax(q))
		server_print("  %d: %s%s%s", id, q, g_Role[id][0] ? " role " : "", g_Role[id])
	}
	return PLUGIN_HANDLED
}

/* ---- natives ------------------------------------------------------------------ */

public n_api_version(plugin, params)
{
	return g_ApiVer
}

public bool:n_is_ours(plugin, params)
{
	return ours(get_param(1))
}

public bool:n_brain_on(plugin, params)
{
	return g_ApiVer > 0 && (!g_pFight || get_pcvar_num(g_pFight) != 0)
}

// lsbot_set_enemy(bot, target, Float:secs, flags)
public n_set_enemy(plugin, params)
{
	new bot = get_param(1), target = get_param(2), flags = get_param(4)
	new Float:secs = secs_arg(get_param_f(3))
	if (!ours(bot) || !player_ok(target) || bot == target)
		return 0
	server_cmd("ls_bot %d enemy %d %.2f %d", bot, target, secs, (flags & LSB_ENEMY_ONLY) ? 1 : 0)
	if (flags & LSB_ENEMY_HUNT)
		server_cmd("ls_mode hunt %d %d 90 %.1f", bot, target, secs < 0.0 ? 0.0 : secs)
	return 1
}

public n_get_enemy(plugin, params)
{
	new q[192]
	return query(get_param(1), q, charsmax(q)) ? query_int(q, 0) : 0
}

public n_clear_enemy(plugin, params)
{
	new bot = get_param(1)
	if (!ours(bot))
		return 0
	server_cmd("ls_bot %d enemy 0", bot)
	server_cmd("ls_mode goal_clear %d hunt", bot)
	return 1
}

// lsbot_ignore(bot, target, Float:secs)
public n_ignore(plugin, params)
{
	new bot = get_param(1), target = get_param(2)
	new Float:secs = secs_arg(get_param_f(3))
	if (!ours(bot) || (target && !player_ok(target)))
		return 0
	if (target)
		server_cmd("ls_bot %d ignore %d %.2f", bot, target, secs)
	else
		server_cmd("ls_bot %d ignore all %.2f", bot, secs)
	return 1
}

public n_unignore(plugin, params)
{
	new bot = get_param(1), target = get_param(2)
	if (!ours(bot))
		return 0
	if (target)
		server_cmd("ls_bot %d ignore %d 0", bot, target)
	else
		server_cmd("ls_bot %d ignore 0", bot)
	return 1
}

// lsbot_set_relation(id, other, relation)
public n_set_relation(plugin, params)
{
	new id = get_param(1), other = get_param(2), rel = get_param(3)
	if (!g_ApiVer || !player_ok(id) || !player_ok(other) || id == other)
		return 0
	switch (rel)
	{
		case LSB_FRIEND: server_cmd("ls_mode friend %d %d 1", id, other)
		case LSB_FOE: server_cmd("ls_mode foe %d %d 1", id, other)
		default:
		{
			server_cmd("ls_mode friend %d %d 0", id, other)
			server_cmd("ls_mode foe %d %d 0", id, other)
		}
	}
	return 1
}

public n_freeze(plugin, params)
{
	new bot = get_param(1)
	if (!ours(bot))
		return 0
	server_cmd("ls_bot %d freeze %.2f", bot, secs_arg(get_param_f(2)))
	return 1
}

public n_look_at(plugin, params)
{
	new bot = get_param(1), Float:o[3]
	if (!ours(bot))
		return 0
	get_array_f(2, o, 3)
	server_cmd("ls_bot %d lookat %.0f %.0f %.0f %.2f", bot, o[0], o[1], o[2], secs_arg(get_param_f(3)))
	return 1
}

public n_look_at_entity(plugin, params)
{
	new bot = get_param(1), ent = get_param(2)
	if (!ours(bot) || !ent_ok(ent))
		return 0
	server_cmd("ls_bot %d lookent %d %.2f", bot, ent, secs_arg(get_param_f(3)))
	return 1
}

// lsbot_go_to(bot, Float:origin[3], prio, Float:secs, Float:radius)
public n_go_to(plugin, params)
{
	new bot = get_param(1), Float:o[3]
	if (!ours(bot))
		return 0
	get_array_f(2, o, 3)
	new Float:secs = secs_arg(get_param_f(4))
	g_GoEnt[bot] = 0
	server_cmd("ls_mode goal %d go_hold %.0f %.0f %.0f 0 %d %.1f %.0f", bot, o[0], o[1], o[2], clamp(get_param(3), 0, 100),
		secs < 0.0 ? 0.0 : secs, floatmax(get_param_f(5), 0.0))
	return 1
}

public n_go_to_entity(plugin, params)
{
	new bot = get_param(1), ent = get_param(2)
	if (!ours(bot) || !ent_ok(ent) || ent == bot)
		return 0
	new Float:secs = secs_arg(get_param_f(4))
	g_GoEnt[bot] = ent
	g_GoPrio[bot] = clamp(get_param(3), 0, 100)
	g_GoUntil[bot] = secs > 0.0 ? get_gametime() + secs : 0.0
	g_GoRadius[bot] = floatmax(get_param_f(5), 0.0)
	send_goal(bot, ent, g_GoPrio[bot], secs, g_GoRadius[bot])
	return 1
}

public n_follow(plugin, params)
{
	new bot = get_param(1), leader = get_param(2)
	if (!ours(bot) || !player_ok(leader) || bot == leader)
		return 0
	server_cmd("ls_bot %d follow %d %.0f", bot, leader, floatmax(get_param_f(3), 1.0))
	return 1
}

public n_stop(plugin, params)
{
	new bot = get_param(1)
	if (!ours(bot))
		return 0
	g_GoEnt[bot] = 0
	server_cmd("ls_bot %d api_clear", bot)
	server_cmd("ls_mode goal_clear %d", bot)
	server_cmd("ls_bot %d release", bot)
	return 1
}

public n_block_pickup(plugin, params)
{
	new bot = get_param(1)
	if (!ours(bot))
		return 0
	server_cmd("ls_bot %d nopickup %.2f", bot, secs_arg(get_param_f(2)))
	return 1
}

public n_block_reload(plugin, params)
{
	new bot = get_param(1)
	if (!ours(bot))
		return 0
	server_cmd("ls_bot %d noreload %.2f", bot, secs_arg(get_param_f(2)))
	return 1
}

public n_force_knife(plugin, params)
{
	new bot = get_param(1)
	if (!ours(bot))
		return 0
	server_cmd("ls_bot %d knifeonly %.2f", bot, secs_arg(get_param_f(2)))
	return 1
}

public n_force_fire(plugin, params)
{
	new bot = get_param(1)
	if (!ours(bot))
		return 0
	server_cmd("ls_bot %d fire %.2f %d", bot, secs_arg(get_param_f(2)), get_param(3) ? 2 : 1)
	return 1
}

public n_set_clip(plugin, params)
{
	new id = get_param(1)
	if (!player_ok(id) || !is_user_alive(id))
		return 0
	new weapon = cs_get_user_weapon_entity(id)
	if (weapon <= 0 || !pev_valid(weapon))
		return 0
	cs_set_weapon_ammo(weapon, max(get_param(2), 0))
	return 1
}

// lsbot_mark_entity(ent, action, Float:value, Float:radius, Float:secs)
public n_mark_entity(plugin, params)
{
	new ent = get_param(1), action = get_param(2)
	new Float:value = get_param_f(3), Float:radius = floatmax(get_param_f(4), 16.0), Float:secs = secs_arg(get_param_f(5))
	if (!g_ApiVer || !ent_ok(ent) || action < LSB_ATTACK || action > LSB_GOTO)
		return 0
	if (action == LSB_ATTACK && ent <= MaxClients)
		return 0	// (a player: lsbot_set_enemy, per bot)
	new m = -1, free = -1
	for (new i = 0; i < MAX_MARKS && m < 0; i++)
	{
		if (g_MarkEnt[i] == ent && g_MarkAction[i] == action)
			m = i
		else if (!g_MarkEnt[i] && free < 0)
			free = i
	}
	if (m < 0)
		m = free
	if (m < 0)
		return 0
	g_MarkEnt[m] = ent
	g_MarkAction[m] = action
	g_MarkValue[m] = value
	g_MarkRadius[m] = radius
	g_MarkUntil[m] = secs > 0.0 ? get_gametime() + secs : 0.0
	switch (action)
	{
		case LSB_ATTACK: server_cmd("ls_mode enemyent %d %.2f", ent, value > 0.0 ? value : 1.0)
		case LSB_AVOID: server_cmd("ls_mode avoid_ent lsb_a%d %d %.0f %.1f %.1f 0", ent, ent, radius, value, secs < 0.0 ? 0.0 : secs)
		case LSB_GOTO:
		{
			new Float:o[3]
			pev(ent, pev_origin, o)
			server_cmd("ls_mode attract lsb_g%d %.0f %.0f %.0f %.0f %.2f 1.5", ent, o[0], o[1], o[2], radius, value)
		}
	}
	return 1
}

public n_unmark_entity(plugin, params)
{
	new ent = get_param(1)
	for (new m = 0; m < MAX_MARKS; m++)
		if (g_MarkEnt[m] == ent)
			unmark(m)
	return 1
}

public n_enemy_class(plugin, params)
{
	new name[32]
	get_string(1, name, charsmax(name))
	// (a Studio mode's text can come from a map or a player: one console word, like the tags)
	clean_tag(name)
	if (!g_ApiVer || !name[0] || equal(name, "player"))
		return 0
	server_cmd("ls_mode enemyclass %s %.2f", name, get_param_f(2))
	return 1
}

// a tag the console takes as one word
clean_tag(tag[])
{
	for (new i = 0; tag[i]; i++)
		if (tag[i] <= ' ' || tag[i] == '"' || tag[i] == ';')
			tag[i] = '_'
}

public n_add_avoid(plugin, params)
{
	new tag[24], Float:o[3]
	get_string(1, tag, charsmax(tag))
	get_array_f(2, o, 3)
	clean_tag(tag)
	if (!g_ApiVer || !tag[0])
		return 0
	new Float:secs = secs_arg(get_param_f(5))
	server_cmd("ls_mode avoid %s %.0f %.0f %.0f %.0f %.1f %.1f %d", tag, o[0], o[1], o[2], floatmax(get_param_f(3), 16.0), get_param_f(4),
		secs < 0.0 ? 0.0 : secs, clamp(get_param(6), 0, 2))
	return 1
}

public n_add_attract(plugin, params)
{
	new tag[24], Float:o[3]
	get_string(1, tag, charsmax(tag))
	get_array_f(2, o, 3)
	clean_tag(tag)
	if (!g_ApiVer || !tag[0])
		return 0
	new Float:secs = secs_arg(get_param_f(5))
	server_cmd("ls_mode attract %s %.0f %.0f %.0f %.0f %.2f %.1f %d", tag, o[0], o[1], o[2], floatmax(get_param_f(3), 16.0), get_param_f(4),
		secs < 0.0 ? 0.0 : secs, clamp(get_param(6), 0, 2))
	return 1
}

public n_remove_area(plugin, params)
{
	new tag[24]
	get_string(1, tag, charsmax(tag))
	clean_tag(tag)
	if (!g_ApiVer || !tag[0])
		return 0
	server_cmd("ls_mode forget %s", tag)
	return 1
}

public n_set_role(plugin, params)
{
	new id = get_param(1), role[16]
	get_string(2, role, charsmax(role))
	clean_tag(role)
	if (!g_ApiVer || !player_ok(id))
		return 0
	set_role(id, role)
	return 1
}

public n_get_role(plugin, params)
{
	new id = get_param(1)
	if (!player_ok(id))
		return set_string(2, "", get_param(3))
	return set_string(2, g_Role[id], get_param(3))
}

public n_set_zombie(plugin, params)
{
	new id = get_param(1)
	if (!player_ok(id))
		return 0
	set_zombie(id, bool:get_param(2))
	return 1
}

public bool:n_is_zombie(plugin, params)
{
	new id = get_param(1)
	return player_ok(id) && g_Zombie[id]
}

public n_detected_mod(plugin, params)
{
	return g_Mod
}

public n_set_mode(plugin, params)
{
	new id[32]
	get_string(1, id, charsmax(id))
	clean_tag(id)
	if (!g_ApiVer)
		return 0
	server_cmd("ls_mode set %s", id[0] ? id : "off")
	return 1
}

// lsbot_get_state(bot, state[], len, &task)
public n_get_state(plugin, params)
{
	new q[192], st[32]
	if (!query(get_param(1), q, charsmax(q)))
	{
		set_string(2, "", get_param(3))
		return 0
	}
	query_field(q, 2, st, charsmax(st))
	set_string(2, st, get_param(3))
	set_param_byref(4, query_int(q, 3))
	return 1
}

public n_get_goal(plugin, params)
{
	new q[192], Float:o[3], f[16]
	if (!query(get_param(1), q, charsmax(q)) || !query_int(q, 4))
		return 0
	for (new i = 0; i < 3; i++)
	{
		query_field(q, 5 + i, f, charsmax(f))
		o[i] = str_to_float(f)
	}
	set_array_f(2, o, 3)
	return 1
}

public n_get_forced_enemy(plugin, params)
{
	new q[192]
	return query(get_param(1), q, charsmax(q)) ? query_int(q, 8) : 0
}

public n_persona(plugin, params)
{
	new bot = get_param(1), len = get_param(3), out[64]
	if (!ours(bot))
		return set_string(2, "", len)
	// (gm_people's archetype, when it runs)
	if (LibraryExists("gm_people", LibType_Library))
	{
		people_arch(bot, out, charsmax(out))
		if (out[0])
			return set_string(2, out, len)
	}
	new q[192]
	if (query(bot, q, charsmax(q)))
		query_field(q, 9, out, charsmax(out), true)
	if (!out[0])
		get_user_name(bot, out, charsmax(out))
	return set_string(2, out, len)
}
