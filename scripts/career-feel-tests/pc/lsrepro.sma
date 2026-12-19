/* matchend-crash-120 repro: gm_careerfeel's match report on a server whose filesystem_stdio.dll is
   the game's own (the client's, with its asserts): show_motd(id, link) vs ls_motd_send(id, link) */
#include <amxmodx>
#include <ls_motd_send>

new const URL[] = "http://127.0.0.1:8027/career-report/yvyck2qryb3v4qmjuhct6verestsyjsr"

public plugin_init()
{
	register_plugin("lsrepro", "1", "matchend")
	register_srvcmd("lsrepro_old", "c_old")
	register_srvcmd("lsrepro_new", "c_new")
	/* (sent by the stand-in person: the server's rcon password is the app's) */
	register_clcmd("lsrepro_old", "c_old")
	register_clcmd("lsrepro_new", "c_new")
}

first_person()
{
	for (new p = 1; p <= MaxClients; p++)
		if (is_user_connected(p) && !is_user_bot(p))
			return p
	return 0
}

public c_old()
{
	new id = first_person()
	server_print("[lsrepro] old: show_motd(%d, link) - gm_careerfeel 2.0 cb_motd", id)
	log_amx("[lsrepro] old: show_motd(%d, link)", id)
	show_motd(id, URL, "Basement Heroes vs Sauna Rush")
	server_print("[lsrepro] old: show_motd returned")
	log_amx("[lsrepro] old: show_motd returned")
	return PLUGIN_HANDLED
}

public c_new()
{
	new id = first_person()
	server_print("[lsrepro] new: ls_motd_send(%d, link)", id)
	log_amx("[lsrepro] new: ls_motd_send(%d, link)", id)
	ls_motd_send(id, URL, "Basement Heroes vs Sauna Rush")
	server_print("[lsrepro] new: ls_motd_send returned")
	log_amx("[lsrepro] new: ls_motd_send returned")
	return PLUGIN_HANDLED
}
