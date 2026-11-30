/*
	GM Fun
	The Fun mode (fun_ and jail_ maps): classic rules without the objectives, played with what the
	map itself hands out.

	- Buying only where the map has buy zones. A map without any gets CS's automatic ones round
	  the spawns, which on a fun map would hand out guns the map means you to find (or win):
	  there buying is off (mp_buytime 0), every round
	- The map's own equipment stays: its game_player_equips, its guns lying about, its strips
	- Bomb and hostage goals stay out of it (fun.cfg: gm_nobomb, bot_deathmatch)
	- The bots read the map's wiring themselves (fun.cfg: bot_ls_mapio): its buttons, teleports,
	  arenas and where it hands out guns
*/

#include <amxmodx>
#include <fakemeta>

#define PLUGIN  "GM Fun"
#define VERSION "1.0"
#define AUTHOR  "Loner-Strike"

#define TASK_BUY 6100

new bool:g_HasBuyZones
new g_pBuyTime

public plugin_init()
{
	register_plugin(PLUGIN, VERSION, AUTHOR)
	g_pBuyTime = get_cvar_pointer("mp_buytime")
	register_event("HLTV", "ev_new_round", "a", "1=0", "2=0")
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
