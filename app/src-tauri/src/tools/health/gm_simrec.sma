/*
	gm_simrec - records what every player does, for comparing bot behaviour between builds.
	Not part of Loner-Strike: a test tool for the bot simulation.

	addons/amxmodx/data/simrec/<map>.csv, one line per row:
	  S,t,id,team,x,y,z,vx,vy,vz,yaw,pitch,duck,ground,weapon,clip,keys,hp,venemy,enemydist,matedist
	      a sample every 0.1 s of game time for each living player (keys: the buttons pressed
	      since the last sample, ORed)
	  F,t,id,weapon,speed,duck,ground         a shot
	  H,t,attacker,victim,damage,hitgroup      a hit
	  K,t,killer,victim,headshot,weapon        a kill
	  R,t,event[,winner]                       round start / end (an end has who won: 1 the
	                                           Terrorists, 2 the CTs, 0 a draw or not known)
	  P,id,name,bot                            who someone is
	  C,t,id,team,text                         chat (team: 1 for say_team; commas in the text become ;)
	  E,t,id,event,detail                      something that happened: plant, planted, defuse (detail
	                                           kit/nokit), defused, bomb_drop, bomb_get, hostage_touch,
	                                           hostage_rescue, hostage_kill, spray, pickup (detail: CSW id)

	In a player's own game the app puts data/gamemodes/simrec_career.ini beside it: there it
	records only a Career night (localinfo ls_career) or a Play game with the coach on
	(localinfo ls_coach: the file is coach_<map>_<time>.csv), and leaves the bots' trace alone.
	There it skips the line-of-sight checks too (venemy 0, enemydist and matedist 99999), so
	a sample costs no traces on the game's frame.

	For the coach (career/coach.rs, playcoach.rs) it also writes, in any game:
	  E,t,id,loadout,<weapons bits>;<armor>;<helmet>;<kit>;<money>;<he>;<flash>;<smoke>
	                                           each living player's gear, 5 s after a round starts
	  E,t,id,throw,<CSW id>                    a grenade thrown (4 HE, 25 flash, 9 smoke)
	  E,t,0,plan,<T|CT>;<name>                 the plan a side's bots picked (the brain's ls_plan_t/_ct)
	  E,t,0,mapend,                            the map ended and the file is whole
	  and an H line's 7th field is 1 for grenade damage.

	It also turns on Loner-Strike's bot trace (bot_ls_trace 1: lstrace.csv in the server's
	folder), each map and round, so a recording comes with what the bots were doing and why.
*/

#include <amxmodx>
#include <fakemeta>
#include <hamsandwich>
#include <cstrike>
#include <amxmisc>

#define SAMPLE 0.1

new g_File
new g_Keys[33]
new bool:g_Named[33]
// who won the round that's ending (the win sound comes just before the Round_End log line)
new g_Winner

new const GUNS[][] = { "weapon_p228", "weapon_scout", "weapon_xm1014", "weapon_mac10", "weapon_aug",
	"weapon_elite", "weapon_fiveseven", "weapon_ump45", "weapon_sg550", "weapon_galil", "weapon_famas",
	"weapon_usp", "weapon_glock18", "weapon_awp", "weapon_mp5navy", "weapon_m249", "weapon_m3",
	"weapon_m4a1", "weapon_tmp", "weapon_g3sg1", "weapon_deagle", "weapon_sg552", "weapon_ak47",
	"weapon_p90", "weapon_knife" }

// a player's own game, for Career nights and Play games with the coach only (simrec_career.ini)
new bool:g_CareerOnly
// a Play game with the coach on (localinfo ls_coach)
new bool:g_Coach
// the brain's plan cvars and the plans last written
new g_PlanCvar[2]
new g_Plan[2][48]

// In a player's own game: on anything but a Career night it does nothing
bool:off_here()
{
	new dir[128], path[192], night[48], coach[48]
	get_localinfo("amxx_datadir", dir, charsmax(dir))
	formatex(path, charsmax(path), "%s/gamemodes/simrec_career.ini", dir)
	g_CareerOnly = file_exists(path) != 0
	get_localinfo("ls_career", night, charsmax(night))
	get_localinfo("ls_coach", coach, charsmax(coach))
	g_Coach = g_CareerOnly && coach[0] && !night[0]
	return g_CareerOnly && !night[0] && !coach[0]
}

public plugin_init()
{
	if (off_here())
	{
		register_plugin("Sim recorder", "1.0", "loner-strike")
		return
	}
	register_plugin("Sim recorder", "1.0", "loner-strike")
	register_forward(FM_CmdStart, "fw_cmdstart")
	// (RegisterHamPlayer: Condition Zero bots are a different class)
	RegisterHamPlayer(Ham_TakeDamage, "fw_damage_post", 1)
	for (new i = 0; i < sizeof GUNS; i++)
		RegisterHam(Ham_Weapon_PrimaryAttack, GUNS[i], "fw_shot_post", 1)
	register_event("DeathMsg", "ev_death", "a")
	register_logevent("ev_round_start", 2, "1=Round_Start")
	register_logevent("ev_round_end", 2, "1=Round_End")
	register_event("SendAudio", "ev_win_t", "a", "2&%!MRAD_terwin")
	register_event("SendAudio", "ev_win_ct", "a", "2&%!MRAD_ctwin")
	// (from the log, not the say command: the bots' lines go straight to the game, past
	// AMXX's command hooks)
	register_logevent("ev_say", 3, "1=say")
	register_logevent("ev_say_team", 3, "1=say_team")
	register_logevent("ev_triggered", 3, "1=triggered")
	register_message(SVC_TEMPENTITY, "msg_tempentity")
	RegisterHamPlayer(Ham_AddPlayerItem, "fw_add_item_post", 1)
	// (a thrown grenade gets its world model: the coach's utility count)
	register_forward(FM_SetModel, "fw_setmodel_post", 1)

	new dir[128], map[32], path[192]
	get_localinfo("amxx_datadir", dir, charsmax(dir))
	add(dir, charsmax(dir), "/simrec")
	if (!dir_exists(dir))
		mkdir(dir)
	get_mapname(map, charsmax(map))
	formatex(path, charsmax(path), "%s/%s%s_%d.csv", dir, g_Coach ? "coach_" : "", map, get_systime())
	g_File = fopen(path, "wt")
	set_task(SAMPLE, "task_sample", 1, _, _, "b")
	set_task(1.0, "task_flush", 2, _, _, "b")
}

public plugin_cfg()
{
	if (cvar_exists("bot_ls_trace") && !g_CareerOnly)
		server_cmd("bot_ls_trace 1")
	g_PlanCvar[0] = get_cvar_pointer("ls_plan_t")
	g_PlanCvar[1] = get_cvar_pointer("ls_plan_ct")
}

public ev_say()
{
	chat(0)
}

public ev_say_team()
{
	chat(1)
}

// "Name<uid><STEAM_ID><TEAM>" say "text"
chat(team)
{
	if (!g_File)
		return
	new who[96], name[32], uid, text[192]
	read_logargv(0, who, charsmax(who))
	read_logargv(2, text, charsmax(text))
	parse_loguser(who, name, charsmax(name), uid)
	new id = find_player("k", uid)
	replace_all(text, charsmax(text), ",", ";")
	fprintf(g_File, "C,%.2f,%d,%d,%s^n", get_gametime(), id, team, text)
}

public plugin_end()
{
	if (g_File)
	{
		fprintf(g_File, "E,%.2f,0,mapend,^n", get_gametime())
		fclose(g_File)
		g_File = 0
	}
}

// The recording closed now, whole (a Career match is over: gm_scrim asks before it writes the
// result, so the app copies a finished file; career/mod.rs take_recording, N-05)
public simrec_close()
{
	if (g_File)
	{
		fprintf(g_File, "E,%.2f,0,close,^n", get_gametime())
		fclose(g_File)
		g_File = 0
	}
}

public task_flush()
{
	if (g_File)
		fflush(g_File)
}

public fw_cmdstart(id, uc)
{
	if (1 <= id <= 32)
		g_Keys[id] |= get_uc(uc, UC_Buttons)
}

public fw_shot_post(weapon)
{
	if (!g_File || !pev_valid(weapon))
		return
	new id = pev(weapon, pev_owner)
	if (!(1 <= id <= 32) || !is_user_alive(id))
		return
	new Float:v[3]
	pev(id, pev_velocity, v)
	new flags = pev(id, pev_flags)
	fprintf(g_File, "F,%.2f,%d,%d,%.0f,%d,%d^n", get_gametime(), id, cs_get_weapon_id(weapon),
		floatsqroot(v[0] * v[0] + v[1] * v[1]), (flags & FL_DUCKING) ? 1 : 0, (flags & FL_ONGROUND) ? 1 : 0)
}

public fw_damage_post(victim, inflictor, attacker, Float:damage, bits)
{
	if (!g_File || !(1 <= attacker <= 32))
		return
	fprintf(g_File, "H,%.2f,%d,%d,%.0f,%d,%d^n", get_gametime(), attacker, victim, damage, get_pdata_int(victim, 75, 5), (bits & DMG_GRENADE) ? 1 : 0)
}

public ev_death()
{
	if (!g_File)
		return
	new weapon[40]
	read_data(4, weapon, charsmax(weapon))
	// (a custom weapon (Weapon Studio) by its own name, lsw_<name>, as the game's log names it)
	new killer = read_data(1)
	if (callfunc_begin("api_kill_weapon_id", "gm_customweapons.amxx") == 1)
	{
		new own[40]
		callfunc_push_int(killer)
		callfunc_push_array(own, charsmax(own), true)
		callfunc_push_int(charsmax(own))
		if (callfunc_end() > 0 && own[0])
			copy(weapon, charsmax(weapon), own)
	}
	fprintf(g_File, "K,%.2f,%d,%d,%d,%s^n", get_gametime(), killer, read_data(2), read_data(3), weapon)
}

public ev_round_start()
{
	if (g_File)
		fprintf(g_File, "R,%.2f,start^n", get_gametime())
	if (cvar_exists("bot_ls_trace") && !g_CareerOnly)
		server_cmd("bot_ls_trace 1")
	// (each side's gear once the buying is mostly done)
	remove_task(3)
	set_task(5.0, "task_loadout", 3)
}

// Each living player's gear: the coach reads each side's buy from it
public task_loadout()
{
	if (!g_File)
		return
	new Float:now = get_gametime()
	for (new id = 1; id <= MaxClients; id++)
	{
		if (!is_user_alive(id))
			continue
		new team = get_user_team(id)
		if (team != 1 && team != 2)
			continue
		new weapons[32], num
		new bits = get_user_weapons(id, weapons, num)
		new CsArmorType:kind
		new armor = cs_get_user_armor(id, kind)
		fprintf(g_File, "E,%.2f,%d,loadout,%d;%d;%d;%d;%d;%d;%d;%d^n", now, id, bits, armor, kind == CS_ARMOR_VESTHELM ? 1 : 0,
			cs_get_user_defuse(id) ? 1 : 0, cs_get_user_money(id), cs_get_user_bpammo(id, CSW_HEGRENADE),
			cs_get_user_bpammo(id, CSW_FLASHBANG), cs_get_user_bpammo(id, CSW_SMOKEGRENADE))
	}
}

// The plan each side's bots picked, when it changes (polled with the samples: two cvar reads)
plans_now()
{
	for (new s = 0; s < 2; s++)
	{
		if (!g_PlanCvar[s])
			continue
		new v[48]
		get_pcvar_string(g_PlanCvar[s], v, charsmax(v))
		if (!equal(v, g_Plan[s]))
		{
			copy(g_Plan[s], charsmax(g_Plan[]), v)
			if (v[0])
			{
				replace_all(v, charsmax(v), ",", " ")
				fprintf(g_File, "E,%.2f,0,plan,%s;%s^n", get_gametime(), s ? "CT" : "T", v)
			}
		}
	}
}

// A grenade thrown: the world model a live grenade gets (a dropped one is a weaponbox, not a "grenade")
public fw_setmodel_post(ent, const model[])
{
	if (!g_File || !equal(model, "models/w_", 9) || !pev_valid(ent))
		return FMRES_IGNORED
	new csw
	if (equal(model, "models/w_hegrenade.mdl"))
		csw = CSW_HEGRENADE
	else if (equal(model, "models/w_flashbang.mdl"))
		csw = CSW_FLASHBANG
	else if (equal(model, "models/w_smokegrenade.mdl"))
		csw = CSW_SMOKEGRENADE
	else
		return FMRES_IGNORED
	new cls[16]
	pev(ent, pev_classname, cls, charsmax(cls))
	if (!equal(cls, "grenade"))
		return FMRES_IGNORED
	new owner = pev(ent, pev_owner)
	if (1 <= owner <= 32)
	{
		new d[4]
		num_to_str(csw, d, charsmax(d))
		event(owner, "throw", d)
	}
	return FMRES_IGNORED
}

public ev_win_t()
{
	g_Winner = 1
}

public ev_win_ct()
{
	g_Winner = 2
}

public ev_round_end()
{
	if (g_File)
		fprintf(g_File, "R,%.2f,end,%d^n", get_gametime(), g_Winner)
	g_Winner = 0
}

// Can a see b (eye to eye, and roughly in front: within 75 degrees of where a looks)?
bool:sees(a, b, Float:eye[3], Float:fwd[3])
{
	new Float:o[3], Float:ofs[3]
	pev(b, pev_origin, o)
	pev(b, pev_view_ofs, ofs)
	o[2] += ofs[2]
	new Float:d[3]
	d[0] = o[0] - eye[0]; d[1] = o[1] - eye[1]; d[2] = o[2] - eye[2]
	new Float:len = floatsqroot(d[0] * d[0] + d[1] * d[1] + d[2] * d[2])
	if (len < 1.0)
		return true
	if ((d[0] * fwd[0] + d[1] * fwd[1] + d[2] * fwd[2]) / len < 0.26)
		return false
	new tr = create_tr2()
	engfunc(EngFunc_TraceLine, eye, o, IGNORE_MONSTERS, a, tr)
	new Float:frac
	get_tr2(tr, TR_flFraction, frac)
	free_tr2(tr)
	return frac >= 1.0
}

public task_sample()
{
	if (!g_File)
		return
	new Float:now = get_gametime()
	plans_now()
	for (new id = 1; id <= MaxClients; id++)
	{
		if (!is_user_connected(id))
			continue
		if (!g_Named[id])
		{
			new name[32]
			get_user_name(id, name, charsmax(name))
			replace_all(name, charsmax(name), ",", " ")
			fprintf(g_File, "P,%d,%s,%d^n", id, name, is_user_bot(id) ? 1 : 0)
			g_Named[id] = true
		}
		if (!is_user_alive(id))
		{
			g_Keys[id] = 0
			continue
		}
		new Float:o[3], Float:v[3], Float:ang[3], Float:ofs[3], Float:fwd[3]
		pev(id, pev_origin, o)
		pev(id, pev_velocity, v)
		pev(id, pev_v_angle, ang)
		pev(id, pev_view_ofs, ofs)
		new Float:eye[3]
		eye[0] = o[0]; eye[1] = o[1]; eye[2] = o[2] + ofs[2]
		engfunc(EngFunc_MakeVectors, ang)
		global_get(glb_v_forward, fwd)

		new team = get_user_team(id)
		new venemy, Float:enemyDist = 99999.0, Float:mateDist = 99999.0
		// (in a player's own game: no line-of-sight traces on its frame)
		for (new j = 1; j <= MaxClients && !g_CareerOnly; j++)
		{
			if (j == id || !is_user_alive(j))
				continue
			new Float:p[3]
			pev(j, pev_origin, p)
			new Float:dist = get_distance_f(o, p)
			if (get_user_team(j) == team && !get_cvar_num("mp_freeforall"))
			{
				if (dist < mateDist)
					mateDist = dist
			}
			else if (sees(id, j, eye, fwd))
			{
				venemy++
				if (dist < enemyDist)
					enemyDist = dist
			}
		}
		new clip, ammo
		new weapon = get_user_weapon(id, clip, ammo)
		new flags = pev(id, pev_flags)
		fprintf(g_File, "S,%.2f,%d,%d,%.0f,%.0f,%.0f,%.0f,%.0f,%.0f,%.1f,%.1f,%d,%d,%d,%d,%d,%d,%d,%.0f,%.0f^n",
			now, id, team, o[0], o[1], o[2], v[0], v[1], v[2], ang[1], ang[0],
			(flags & FL_DUCKING) ? 1 : 0, (flags & FL_ONGROUND) ? 1 : 0, weapon, clip, g_Keys[id],
			get_user_health(id), venemy, enemyDist, mateDist)
		g_Keys[id] = 0
	}
}

public client_disconnected(id)
{
	g_Named[id] = false
	g_Keys[id] = 0
}

event(id, const what[], const detail[] = "")
{
	if (g_File)
		fprintf(g_File, "E,%.2f,%d,%s,%s^n", get_gametime(), id, what, detail)
}

// "Name<uid><STEAM_ID><TEAM>" triggered "What"
public ev_triggered()
{
	new who[96], what[48], name[32], uid
	read_logargv(0, who, charsmax(who))
	read_logargv(2, what, charsmax(what))
	parse_loguser(who, name, charsmax(name), uid)
	new id = find_player("k", uid)
	if (equal(what, "Planted_The_Bomb"))
		event(id, "planted")
	else if (equal(what, "Begin_Bomb_Defuse_With_Kit"))
		event(id, "defuse", "kit")
	else if (equal(what, "Begin_Bomb_Defuse_Without_Kit"))
		event(id, "defuse", "nokit")
	else if (equal(what, "Defused_The_Bomb"))
		event(id, "defused")
	else if (equal(what, "Dropped_The_Bomb"))
		event(id, "bomb_drop")
	else if (equal(what, "Got_The_Bomb"))
		event(id, "bomb_get")
	else if (equal(what, "Touched_A_Hostage"))
		event(id, "hostage_touch")
	else if (equal(what, "Rescued_A_Hostage"))
		event(id, "hostage_rescue")
	else if (equal(what, "Killed_A_Hostage"))
		event(id, "hostage_kill")
}

// a spray (the engine's impulse 201 and the bots' plugin sprays both send TE_PLAYERDECAL)
public msg_tempentity()
{
	if (get_msg_arg_int(1) == 112)
		event(get_msg_arg_int(2), "spray")
	return PLUGIN_CONTINUE
}

public fw_add_item_post(id, item)
{
	if (!g_File || !pev_valid(item) || !is_user_alive(id))
		return
	// (detail: the CSW id, and ;b in a buy zone: a buy or the spawn's own guns, most likely)
	new detail[12]
	formatex(detail, charsmax(detail), "%d%s", cs_get_weapon_id(item), cs_get_user_buyzone(id) ? ";b" : "")
	event(id, "pickup", detail)
}
