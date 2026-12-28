/* hns_probe - test-server only (never shipped): logs every bot's state twice a second for the
   Hide and Seek sims (hns201). Line: HNSP <t> <id> <team> <x> <y> <z> <movetype> <onground> <hp> <botnav state>
   and HNSP_ROUND <t> at each round start (after freeze). analyze: experiments/hns201/hnsan.py */
#include <amxmodx>
#include <fakemeta>

native botnav_status(id)

public plugin_natives()
{
	set_native_filter("probe_filter")
}

public probe_filter(const name[], index, trap)
{
	return trap ? PLUGIN_CONTINUE : PLUGIN_HANDLED
}

public plugin_init()
{
	register_plugin("hns_probe", "1", "hns201")
	register_logevent("ev_round_start", 2, "1=Round_Start")
	register_event("HLTV", "ev_new_round", "a", "1=0", "2=0")
	set_task(0.5, "tick", 0, "", 0, "b")
}

public ev_new_round()
{
	log_message("HNSP_NEWROUND %.1f", get_gametime())
}

public ev_round_start()
{
	log_message("HNSP_ROUND %.1f", get_gametime())
}

public tick()
{
	new Float:o[3], Float:t = get_gametime()
	for (new i = 1; i <= get_maxplayers(); i++)
	{
		if (!is_user_connected(i) || !is_user_alive(i) || !is_user_bot(i))
			continue
		pev(i, pev_origin, o)
		new st = -1
		if (is_plugin_loaded("GM Bot Nav") != -1)
			st = botnav_status(i)
		log_message("HNSP %.1f %d %d %.0f %.0f %.0f %d %d %d %d", t, i, get_user_team(i), o[0], o[1], o[2],
			pev(i, pev_movetype), (pev(i, pev_flags) & FL_ONGROUND) ? 1 : 0, get_user_health(i), st)
	}
}
