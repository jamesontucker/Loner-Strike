/*
	GM Fun
	The Fun mode (fun_ maps): classic rules without the objectives, played with what the
	map itself hands out.

	- Buying only where the map has buy zones. A map without any gets CS's automatic ones round
	  the spawns, which on a fun map would hand out guns the map means you to find (or win):
	  there buying is off (mp_buytime 0), every round
	- The map's own equipment stays: its game_player_equips, its guns lying about, its strips
	- A map that takes everyone's guns where they spawn (a trigger over the spawn room firing a
	  player_weaponstrip, as fun_allinone) takes the bots' too. Such a trigger serves one toucher
	  every 0.2 s, and a person moves before the bots each frame, so it's always the person's: the
	  bots spawning inside it are stripped here
	- Bomb and hostage goals stay out of it (fun.cfg: gm_nobomb, bot_deathmatch)
	- The bots read the map's wiring themselves (fun.cfg: bot_ls_mapio): its buttons, teleports,
	  arenas and where it hands out guns
*/

#include <amxmodx>
#include <fakemeta>
#include <hamsandwich>

#define PLUGIN  "GM Fun"
#define VERSION "1.0"
#define AUTHOR  "Loner-Strike"

#define TASK_BUY 6100
#define TASK_STRIP 6200
#define MAX_STRIPS 16

new bool:g_HasBuyZones
new g_pBuyTime
// the triggers that fire a player_weaponstrip, and that strip
new g_StripTrig[MAX_STRIPS], g_StripEnt[MAX_STRIPS], g_Strips

public plugin_init()
{
	register_plugin(PLUGIN, VERSION, AUTHOR)
	g_pBuyTime = get_cvar_pointer("mp_buytime")
	register_event("HLTV", "ev_new_round", "a", "1=0", "2=0")
	find_strips()
	if (g_Strips)
		RegisterHamPlayer(Ham_Spawn, "fw_spawn_post", 1)
}

public plugin_cfg()
{
	// (the same test the game makes: one func_buyzone anywhere)
	g_HasBuyZones = engfunc(EngFunc_FindEntityByString, -1, "classname", "func_buyzone") > 0
	// (after the mode's settings are in: the Game Mode Menu runs them as the map starts)
	set_task(1.0, "task_buy", TASK_BUY)
	set_task(4.0, "task_buy", TASK_BUY + 1)
}

public ev_new_round()
{
	remove_task(TASK_BUY)
	set_task(0.1, "task_buy", TASK_BUY)
}

public task_buy()
{
	if (g_HasBuyZones || !g_pBuyTime)
		return
	if (get_pcvar_float(g_pBuyTime) != 0.0)
	{
		set_pcvar_float(g_pBuyTime, 0.0)
		log_amx("Fun: this map has no buy zones - buying is off (the map hands out the guns)")
	}
}

find_strips()
{
	new t = -1, target[32], cls[32]
	while (g_Strips < MAX_STRIPS && (t = engfunc(EngFunc_FindEntityByString, t, "classname", "trigger_multiple")) > 0)
	{
		pev(t, pev_target, target, charsmax(target))
		if (!target[0])
			continue
		new e = -1
		while ((e = engfunc(EngFunc_FindEntityByString, e, "targetname", target)) > 0)
		{
			pev(e, pev_classname, cls, charsmax(cls))
			if (!equal(cls, "player_weaponstrip"))
				continue
			g_StripTrig[g_Strips] = t
			g_StripEnt[g_Strips++] = e
			break
		}
	}
}

public fw_spawn_post(id)
{
	if (!is_user_alive(id) || !is_user_bot(id))
		return
	// (after its spawn guns are handed over)
	remove_task(TASK_STRIP + id)
	set_task(0.3, "task_strip", TASK_STRIP + id)
}

public task_strip(tid)
{
	new id = tid - TASK_STRIP
	if (!is_user_alive(id))
		return
	new Float:a[3], Float:b[3], Float:lo[3], Float:hi[3]
	pev(id, pev_absmin, a)
	pev(id, pev_absmax, b)
	for (new k = 0; k < g_Strips; k++)
	{
		new t = g_StripTrig[k]
		if (!pev_valid(t) || !pev_valid(g_StripEnt[k]) || pev(t, pev_solid) != SOLID_TRIGGER)
			continue
		pev(t, pev_absmin, lo)
		pev(t, pev_absmax, hi)
		if (a[0] > hi[0] || b[0] < lo[0] || a[1] > hi[1] || b[1] < lo[1] || a[2] > hi[2] || b[2] < lo[2])
			continue
		// (3: USE_TOGGLE, as a trigger fires its target)
		ExecuteHamB(Ham_Use, g_StripEnt[k], id, t, 3, 0.0)
		return
	}
}
