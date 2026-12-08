/*
	gm_scrim - the "Match (5v5)" game mode: scrims and pick-up games.

	Warmup: free respawns and $16000 until enough players type /ready (or an admin
	  types /start). The HUD shows how many are ready.
	Knife round (optional): knives only; the winners vote to stay or switch sides.
	Live: first to more than half of gm_scrim_maxrounds (MR15 = 30 rounds, MR12 = 24).
	  Teams swap sides (and scores) at half-time. With overtime on, a tie plays MR3
	  blocks with $10000: first to 4 of 6 rounds, swapping after 3.
	Each round starts with the score in chat ("CT 7 - 5 T"); the scoreboard shows the
	  match score, not the game's own (which restarts at half-time).
	Pauses: /pause by a team's captain (a team gets gm_scrim_pauses per match) or an
	  admin. It starts at the next freeze time and holds the whole game (the engine's
	  pause) until /unpause by that team's captain or an admin, or by anyone once
	  gm_scrim_pausetime seconds have passed. Captain: on each team, the player who
	  typed /ready first (else the first human on the team).
	Admin (flag c, or the listen-server host): /start, /restart (the match from 0-0),
	  /warmup (stop the match).
	Results: data/gamemodes/matches.json, one JSON object per line: date, map, both
	  teams' players and scores. data/gamemodes/scrim_status.json (gm_scrimstatus)
	  is the live state for the app.
	Bots: gm_scrim_bots 0 removes them (bot_quota 0); 1 (default) leaves them to the
	  game's own bot settings, like every other mode. Bots count as ready. Hooks use RegisterHamPlayer,
	  so Condition Zero bots (another class) are covered.

	Bot economy (gm_scrim_boteco 1): each live round a team of bots decides like a
	  team of people would: full buy when it can afford rifles and armour, a save
	  ("eco") when it can't, and sometimes a force buy when a save would lose the
	  match anyway. Bots can't be told what to buy, so on a save their money is
	  capped for the buy time (pistol and armour money) and given back after, less
	  what they spent. A bot calls it in team chat now and then.

	Settings: data/gamemodes/scrim.cfg (written by the app), re-read with gm_scrimreload.
	Server commands: gm_scrimreload, gm_scrimstatus, gm_scrim <start|restart|warmup|pause|unpause>
	Cvars: gm_scrim_maxrounds, gm_scrim_overtime, gm_scrim_knife, gm_scrim_bots,
	       gm_scrim_players, gm_scrim_pauses, gm_scrim_pausetime
*/

#include <amxmodx>
#include <ls_cmd>
#include <ls_lang>
#include <amxmisc>
#include <cstrike>
#include <fun>
#include <fakemeta>
#include <hamsandwich>

#define PLUGIN  "Match mode"
#define VERSION "1.0"
#define AUTHOR  "gamemodes"

#define TAG          "^4[Match]^1"
#define TASK_HUD     7600
#define TASK_RESPAWN 7700
#define TASK_STRIP   7800
#define TASK_START   7900
#define TASK_VOTE    7950
#define TASK_NEXT    7960
#define TASK_PAUSABLE 7980
#define OT_MONEY     10000
#define OT_HALF      3
#define MAX_ROSTER   16

enum { PH_NONE, PH_WARMUP, PH_KNIFE, PH_VOTE, PH_LIVE, PH_OVER }
new const PHASE_NAME[][] = { "none", "warmup", "knife", "vote", "live", "over" }

// Cvars changed for warmup and the knife round, put back when the match goes live
new const OVERRIDE[][] = { "mp_round_infinite", "mp_buy_anywhere", "mp_freezetime", "mp_friendlyfire", "mp_weapons_allow_map_placed", "mp_give_player_c4" }
new g_Live[sizeof OVERRIDE][16], bool:g_HaveLive
// what this plugin last set each one to: a different value means the menu or the app changed it
new g_Set[sizeof OVERRIDE][16], bool:g_HaveSet[sizeof OVERRIDE]

new g_pMaxRounds, g_pOvertime, g_pKnife, g_pBots, g_pPlayers, g_pPauses, g_pPauseTime
new g_DataDir[128], g_Hud, g_MsgTeamScore
new bool:g_Career

new g_Phase = PH_NONE
new bool:g_Ready[33], g_ReadyOrder[33], g_ReadyCount

// Live match. Team 0 is the team that was CT when the match went live.
new g_Score[2], CsTeams:g_Side0, g_Rounds, g_Half, g_MaxRounds, bool:g_OtOn
new bool:g_InOt, g_OtRound, g_OtBase[2], g_OtBlock
new bool:g_RoundOver, bool:g_IgnoreEnd, bool:g_InFreeze, bool:g_AnnounceLive
new g_StartMoney[16], bool:g_MoneyChanged
new g_Roster[2][MAX_ROSTER][32], g_RosterN[2]

// Knife round vote
new CsTeams:g_VoteSide, g_Vote[33], g_VoteMenus[33] = { -1, ... }

// Pauses
// bot economy: what each side does this round, and bots' money held back on a save
enum { BUY_FULL, BUY_ECO, BUY_FORCE }
#define TASK_BOTMONEY 6301
#define TASK_CALLBUY  6310
new g_pBotEco, g_SideBuy[3], g_Held[33], g_Cap[33]
// each side's buy this round for Loner-Strike's bot brain (gm_scrim_buy_t / _ct: 0 buy, 1 save, 2 force)
new g_pBuySide[3]
new g_PausesLeft[2], bool:g_PausePending, g_PauseTeam = -1, bool:g_Paused, g_PausedAt, g_PauseBy[32]

set_phase(ph)
{
	g_Phase = ph
	set_cvar_num("gm_scrim_phase", ph == PH_OVER ? PH_NONE : ph)
}

public plugin_init()
{
	ls_register_dictionaries()
	register_plugin(PLUGIN, VERSION, AUTHOR)
	// other plugins read this (gm_extras leaves warmup alone); a new map starts with no match
	set_pcvar_num(register_cvar("gm_scrim_phase", "0"), PH_NONE)
	g_pMaxRounds = register_cvar("gm_scrim_maxrounds", "30")
	g_pOvertime  = register_cvar("gm_scrim_overtime", "1")
	g_pKnife     = register_cvar("gm_scrim_knife", "1")
	g_pBots      = register_cvar("gm_scrim_bots", "1")
	g_pBotEco    = register_cvar("gm_scrim_boteco", "1")
	g_pBuySide[1] = register_cvar("gm_scrim_buy_t", "0")
	g_pBuySide[2] = register_cvar("gm_scrim_buy_ct", "0")
	g_pPlayers   = register_cvar("gm_scrim_players", "10")
	g_pPauses    = register_cvar("gm_scrim_pauses", "2")
	g_pPauseTime = register_cvar("gm_scrim_pausetime", "60")

	register_srvcmd("gm_scrimreload", "srv_reload")
	register_srvcmd("gm_scrimstatus", "srv_status")
	register_srvcmd("gm_scrim", "srv_scrim")

	say_cmd("ready", "cmd_ready")
	say_cmd("r", "cmd_ready")
	say_cmd("notready", "cmd_notready")
	say_cmd("unready", "cmd_notready")
	say_cmd("start", "cmd_start")
	say_cmd("forcestart", "cmd_start")
	say_cmd("pause", "cmd_pause")
	say_cmd("unpause", "cmd_unpause")
	say_cmd("resume", "cmd_unpause")
	say_cmd("restart", "cmd_restart")
	say_cmd("warmup", "cmd_warmup")
	say_cmd("score", "cmd_score")
	say_cmd("stay", "cmd_stay")
	say_cmd("switch", "cmd_switch")
	say_cmd("match", "cmd_help")

	// RegisterHamPlayer also covers Condition Zero bots (a different class)
	RegisterHamPlayer(Ham_Spawn, "fw_spawn_post", 1)
	RegisterHamPlayer(Ham_Killed, "fw_killed_post", 1)
	RegisterHam(Ham_Touch, "weaponbox", "fw_touch_weapon")
	RegisterHam(Ham_Touch, "armoury_entity", "fw_touch_weapon")

	register_event("HLTV", "ev_newround", "a", "1=0", "2=0")
	register_logevent("ev_round_start", 2, "1=Round_Start")
	register_event("SendAudio", "ev_twin", "a", "2&%!MRAD_terwin")
	register_event("SendAudio", "ev_ctwin", "a", "2&%!MRAD_ctwin")
	register_event("SendAudio", "ev_draw", "a", "2&%!MRAD_rounddraw")
	register_event("TeamInfo", "ev_teaminfo", "a")
	g_MsgTeamScore = get_user_msgid("TeamScore")
	register_message(g_MsgTeamScore, "msg_teamscore")

	get_datadir(g_DataDir, charsmax(g_DataDir))
	add(g_DataDir, charsmax(g_DataDir), "/gamemodes")
	g_Hud = CreateHudSyncObj()
}

say_cmd(const name[], const handler[])
{
	register_clcmd(fmt("say /%s", name), handler)
	register_clcmd(fmt("say_team /%s", name), handler)
	register_clcmd(fmt("say .%s", name), handler)
	register_clcmd(fmt("say_team .%s", name), handler)
}

public plugin_cfg()
{
	// Tour of Duty missions play as designed (same check as the other plugins)
	new pass[64], team[8]
	get_cvar_string("sv_password", pass, charsmax(pass))
	get_cvar_string("humans_join_team", team, charsmax(team))
	g_Career = pass[0] && (equali(team, "CT") || equali(team, "T"))
	if (g_Career)
		return
	// The Game Mode Menu puts the mode's and the saved settings back at 4 seconds
	set_task(6.0, "task_begin")
}

public plugin_end()
{
	restore_live()
	restore_money()
	// the next mode isn't a match (cvars outlive the plugin)
	set_cvar_num("gm_scrim_phase", 0)
}

public task_begin()
{
	load_settings()
	apply_bots()
	enter_warmup(false)
	set_task(1.0, "task_hud", TASK_HUD, _, _, "b")
}

load_settings()
{
	new path[160]
	formatex(path, charsmax(path), "%s/scrim.cfg", g_DataDir)
	// (its cvars set now, for what reads them right after: never exec + server_exec, which could
	// run a map change waiting in the queue inside this call - ls_cmd.inc)
	if (file_exists(path))
		ls_apply_cfg(path)
}

public srv_reload()
{
	if (g_Career)
		return PLUGIN_HANDLED
	load_settings()
	apply_bots()
	server_print("[Match] settings reloaded")
	return PLUGIN_HANDLED
}

// gm_scrim <start|restart|warmup|pause|unpause>: the app's buttons (as an admin)
public srv_scrim()
{
	if (g_Career || g_Phase == PH_NONE)
	{
		server_print("[Match] Not running.")
		return PLUGIN_HANDLED
	}
	new a[16]
	read_argv(1, a, charsmax(a))
	if (equal(a, "start"))        admin_start("@HOST@")
	else if (equal(a, "restart")) admin_restart("@HOST@")
	else if (equal(a, "warmup"))  admin_warmup("@HOST@")
	else if (equal(a, "pause"))   request_pause(0, -1, "@HOST@")
	else if (equal(a, "unpause")) do_unpause("@HOST@")
	else                          server_print("[Match] Unknown action.")
	write_status()
	return PLUGIN_HANDLED
}

// a dictionary line in chat for one player or everyone (id 0), each in their own language
// (data/lang/loner_*.txt, SC_). @HOST@ in a value becomes "The host" in that language
// (only as the one who did something: "%s started the match.").
/* msg(0, ...) for a line with a count: each player gets the plural form of their language
 * (ls_pkey), the server console the server's. The line takes the count as its only value. */
msg_count(const base[], n)
{
	for (new p = 1; p <= MaxClients; p++)
		if (is_user_connected(p) && !is_user_bot(p))
			msg(p, ls_pkey(p, base, n), n)
	new tmpl[384], buf[384], key[48]
	copy(key, charsmax(key), ls_pkey(0, base, n))
	if (!ls_lookup(tmpl, charsmax(tmpl), key, LANG_SERVER))
		copy(tmpl, charsmax(tmpl), key)
	formatex(buf, charsmax(buf), tmpl, n)
	markers(LANG_SERVER, buf, charsmax(buf))
	server_print("[Match] %s", buf)
}

msg(id, const key[], any:...)
{
	new tmpl[384], buf[384], tag[48]
	for (new p = id ? id : 1; p <= (id ? id : MaxClients); p++)
	{
		if (!is_user_connected(p) || is_user_bot(p))
			continue
		if (!ls_lookup(tmpl, charsmax(tmpl), key, p))
			copy(tmpl, charsmax(tmpl), key)
		vformat(buf, charsmax(buf), tmpl, 3)
		markers(p, buf, charsmax(buf))
		ls_lookup(tag, charsmax(tag), "SC_TAG", p)
		ls_chat_split(p, tag, buf)
	}
	if (id == 0)
	{
		if (!ls_lookup(tmpl, charsmax(tmpl), key, LANG_SERVER))
			copy(tmpl, charsmax(tmpl), key)
		vformat(buf, charsmax(buf), tmpl, 3)
		markers(LANG_SERVER, buf, charsmax(buf))
		server_print("[Match] %s", buf)
	}
}

markers(lang, buf[], len)
{
	static const MARK[][] = { "@HOST@" }
	static const KEY[][] = { "SC_HOST" }
	new t[64]
	for (new i = 0; i < sizeof MARK; i++)
	{
		if (contain(buf, MARK[i]) == -1)
			continue
		ls_lookup(t, charsmax(t), KEY[i], lang)
		replace_all(buf, len, MARK[i], t)
	}
}

bool:is_admin(id)
{
	// the listen-server host is player 1
	return (get_user_flags(id) & ADMIN_KICK) != 0 || (!is_dedicated_server() && id == 1)
}

bool:on_team(id)
{
	new CsTeams:t = cs_get_user_team(id)
	return t == CS_TEAM_T || t == CS_TEAM_CT
}

bool:is_human(id)
{
	return is_user_connected(id) && !is_user_bot(id) && !is_user_hltv(id)
}

// 0 or 1 (match team) for a side; sides are CS_TEAM_T / CS_TEAM_CT
team_of(CsTeams:side)
{
	return side == g_Side0 ? 0 : 1
}

side_score(CsTeams:side)
{
	return g_Score[team_of(side)]
}

// The captain: the player on that side who typed /ready first, else its first human
captain_of(CsTeams:side)
{
	new best = 0, order = 0
	for (new p = 1; p <= MaxClients; p++)
	{
		if (!is_human(p) || cs_get_user_team(p) != side)
			continue
		if (g_ReadyOrder[p] && (!order || g_ReadyOrder[p] < order))
		{
			best = p
			order = g_ReadyOrder[p]
		}
		else if (!best)
			best = p
	}
	return best
}

score_line(out[], len)
{
	formatex(out, len, "CT %d - %d T", side_score(CS_TEAM_CT), side_score(CS_TEAM_T))
}

// ---------------------------------------------------------------------------
// Cvars for warmup and the knife round
// ---------------------------------------------------------------------------

save_live()
{
	if (g_HaveLive)
	{
		sync_live()
		return
	}
	for (new i = 0; i < sizeof OVERRIDE; i++)
	{
		g_HaveSet[i] = false
		if (get_cvar_pointer(OVERRIDE[i]))
			get_cvar_string(OVERRIDE[i], g_Live[i], charsmax(g_Live[]))
	}
	g_HaveLive = true
}

// A setting changed (Game Mode Menu, the app) while warmup or the knife round had it
// overridden is the new value for the match: keep it instead of putting the old one back
sync_live()
{
	new cur[16]
	for (new i = 0; i < sizeof OVERRIDE; i++)
	{
		if (!g_HaveSet[i] || !get_cvar_pointer(OVERRIDE[i]))
			continue
		get_cvar_string(OVERRIDE[i], cur, charsmax(cur))
		if (!equal(cur, g_Set[i]))
		{
			copy(g_Live[i], charsmax(g_Live[]), cur)
			g_HaveSet[i] = false
		}
	}
}

restore_live()
{
	if (!g_HaveLive)
		return
	sync_live()
	for (new i = 0; i < sizeof OVERRIDE; i++)
	{
		g_HaveSet[i] = false
		if (get_cvar_pointer(OVERRIDE[i]))
			set_cvar_string(OVERRIDE[i], g_Live[i])
	}
	g_HaveLive = false
}

set_if(const cvar[], const value[])
{
	if (!get_cvar_pointer(cvar))
		return
	if (g_HaveLive)
	{
		for (new i = 0; i < sizeof OVERRIDE; i++)
		{
			if (!equal(OVERRIDE[i], cvar))
				continue
			// a change made meanwhile is kept before this one overwrites it
			sync_live()
			copy(g_Set[i], charsmax(g_Set[]), value)
			g_HaveSet[i] = true
		}
	}
	set_cvar_string(cvar, value)
	// remember it as the engine stores it, so the comparison is like for like
	for (new i = 0; i < sizeof OVERRIDE; i++)
		if (g_HaveSet[i] && equal(OVERRIDE[i], cvar))
			get_cvar_string(cvar, g_Set[i], charsmax(g_Set[]))
}

// Overtime money, put back afterwards
set_ot_money()
{
	if (!g_MoneyChanged)
	{
		get_cvar_string("mp_startmoney", g_StartMoney, charsmax(g_StartMoney))
		g_MoneyChanged = true
	}
	set_cvar_num("mp_startmoney", OT_MONEY)
}

restore_money()
{
	if (!g_MoneyChanged)
		return
	set_cvar_string("mp_startmoney", g_StartMoney)
	g_MoneyChanged = false
}

// ---------------------------------------------------------------------------
// Bots
// ---------------------------------------------------------------------------

// gm_scrim_bots 0: people only. 1: the bots are the game's own bot settings (how many, and
// Fixed / Fill server / Per human), the same as in every other mode; the match doesn't
// change them. Coming back from people only puts the saved bot count back.
apply_bots()
{
	if (!get_cvar_pointer("bot_quota"))
		return
	if (!get_pcvar_num(g_pBots))
	{
		if (get_cvar_num("bot_quota") != 0)
			server_cmd("bot_quota 0")
		return
	}
	new path[160]
	formatex(path, charsmax(path), "%s/global.cfg", g_DataDir)
	if (get_cvar_num("bot_quota") == 0 && file_exists(path))
		server_cmd("exec ^"%s^"", path)
}

// ---------------------------------------------------------------------------
// Warmup and ready
// ---------------------------------------------------------------------------

enter_warmup(bool:restart)
{
	remove_task(TASK_START)
	remove_task(TASK_VOTE)
	remove_task(TASK_NEXT)
	close_vote()
	set_phase(PH_WARMUP)
	g_Paused = false
	g_PausePending = false
	restore_money()
	arrayset(g_Ready, false, sizeof g_Ready)
	arrayset(g_ReadyOrder, 0, sizeof g_ReadyOrder)
	g_ReadyCount = 0
	save_live()
	set_if("mp_round_infinite", "1")
	set_if("mp_buy_anywhere", "1")
	set_if("mp_freezetime", "0")
	set_if("mp_friendlyfire", "0")
	set_if("mp_give_player_c4", "1")
	restore_one("mp_weapons_allow_map_placed")
	if (restart)
	{
		g_IgnoreEnd = true
		server_cmd("sv_restart 1")
	}
	else
		for (new p = 1; p <= MaxClients; p++)
			if (is_user_connected(p) && on_team(p) && !is_user_alive(p))
				queue_respawn(p, 1.0)
	msg_count("SC_WARMUP", needed())
}

restore_one(const cvar[])
{
	for (new i = 0; i < sizeof OVERRIDE; i++)
		if (equal(OVERRIDE[i], cvar) && g_HaveLive)
			set_if(cvar, g_Live[i])
}

// Ready players needed to start. People only: gm_scrim_players. With bots, the game's bot
// settings decide how many play, so it's everyone on a team (bots are always ready), at
// most gm_scrim_players and at least two.
needed()
{
	new want = clamp(get_pcvar_num(g_pPlayers), 1, MaxClients)
	if (!get_pcvar_num(g_pBots))
		return want
	new playing = 0
	for (new p = 1; p <= MaxClients; p++)
		if (is_user_connected(p) && !is_user_hltv(p) && on_team(p))
			playing++
	return clamp(playing, 2, max(want, 2))
}

// Ready players on a team; bots are always ready
ready_count()
{
	new n = 0
	for (new p = 1; p <= MaxClients; p++)
		if (is_user_connected(p) && !is_user_hltv(p) && on_team(p) && (is_user_bot(p) || g_Ready[p]))
			n++
	return n
}

public cmd_ready(id)
{
	if (g_Phase != PH_WARMUP)
		return PLUGIN_HANDLED
	if (!on_team(id))
	{
		msg(id, "SC_JOIN_TEAM")
		return PLUGIN_HANDLED
	}
	if (g_Ready[id])
	{
		msg(id, "SC_ALREADY_READY")
		return PLUGIN_HANDLED
	}
	g_Ready[id] = true
	g_ReadyOrder[id] = ++g_ReadyCount
	new name[32]
	get_user_name(id, name, charsmax(name))
	msg(0, "SC_READY", name, ready_count(), needed())
	check_ready()
	return PLUGIN_HANDLED
}

public cmd_notready(id)
{
	if (g_Phase != PH_WARMUP || !g_Ready[id])
		return PLUGIN_HANDLED
	g_Ready[id] = false
	g_Held[id] = g_Cap[id] = 0
	g_ReadyOrder[id] = 0
	new name[32]
	get_user_name(id, name, charsmax(name))
	msg(0, "SC_NOT_READY", name, ready_count(), needed())
	if (task_exists(TASK_START))
	{
		remove_task(TASK_START)
		msg(0, "SC_START_CANCELED")
	}
	return PLUGIN_HANDLED
}

check_ready()
{
	if (g_Phase != PH_WARMUP || task_exists(TASK_START))
		return
	if (ready_count() >= needed())
	{
		msg(0, "SC_ALL_READY")
		set_task(5.0, "task_start", TASK_START)
	}
}

public task_start()
{
	if (g_Phase != PH_WARMUP)
		return
	start_match()
}

start_match()
{
	if (get_pcvar_num(g_pKnife))
		start_knife()
	else
		go_live(false)
}

public cmd_start(id)
{
	if (!is_admin(id))
	{
		msg(id, "SC_ADMIN_START")
		return PLUGIN_HANDLED
	}
	new name[32]
	get_user_name(id, name, charsmax(name))
	admin_start(name)
	return PLUGIN_HANDLED
}

admin_start(const who[])
{
	if (g_Phase != PH_WARMUP)
	{
		server_print("[Match] The match has already started.")
		return
	}
	remove_task(TASK_START)
	msg(0, "SC_STARTED", who)
	start_match()
}

// ---------------------------------------------------------------------------
// Knife round and the side vote
// ---------------------------------------------------------------------------

start_knife()
{
	set_phase(PH_KNIFE)
	save_live()
	set_if("mp_round_infinite", "0")
	set_if("mp_buy_anywhere", "0")
	set_if("mp_freezetime", "3")
	set_if("mp_friendlyfire", "0")
	set_if("mp_weapons_allow_map_placed", "0")
	set_if("mp_give_player_c4", "0")
	g_IgnoreEnd = true
	server_cmd("sv_restart 1")
	msg(0, "SC_KNIFE")
}

knife_won(CsTeams:side)
{
	set_phase(PH_VOTE)
	g_VoteSide = side
	arrayset(g_Vote, 0, sizeof g_Vote)
	new voters = 0
	for (new p = 1; p <= MaxClients; p++)
	{
		if (!is_human(p) || cs_get_user_team(p) != side)
			continue
		show_vote(p)
		voters++
	}
	msg(0, side == CS_TEAM_CT ? "SC_KNIFE_WON_CT" : "SC_KNIFE_WON_T")
	set_task(voters ? 15.0 : 3.0, "task_vote_end", TASK_VOTE)
}

show_vote(id)
{
	// each player's own, in their language
	if (g_VoteMenus[id] == -1)
	{
		new menu = menu_create(fmt("%L", id, "SC_VOTE_TITLE"), "menu_vote")
		menu_additem(menu, fmt("%L", id, g_VoteSide == CS_TEAM_CT ? "SC_STAY_CT" : "SC_STAY_T"), "1")
		menu_additem(menu, fmt("%L", id, g_VoteSide == CS_TEAM_CT ? "SC_SWITCH_T" : "SC_SWITCH_CT"), "2")
		menu_setprop(menu, MPROP_EXIT, MEXIT_NEVER)
		g_VoteMenus[id] = menu
	}
	menu_display(id, g_VoteMenus[id])
}

close_vote()
{
	for (new p = 1; p <= MaxClients; p++)
	{
		if (g_VoteMenus[p] == -1)
			continue
		new menu, newmenu
		if (is_human(p) && player_menu_info(p, menu, newmenu) && newmenu == g_VoteMenus[p])
			menu_cancel(p)
		menu_destroy(g_VoteMenus[p])
		g_VoteMenus[p] = -1
	}
}

public menu_vote(id, menu, item)
{
	if (item < 0 || g_Phase != PH_VOTE)
		return PLUGIN_HANDLED
	cast_vote(id, item == 0 ? 1 : 2)
	return PLUGIN_HANDLED
}

public cmd_stay(id)
{
	cast_vote(id, 1)
	return PLUGIN_HANDLED
}

public cmd_switch(id)
{
	cast_vote(id, 2)
	return PLUGIN_HANDLED
}

cast_vote(id, choice)
{
	if (g_Phase != PH_VOTE || cs_get_user_team(id) != g_VoteSide)
		return
	g_Vote[id] = choice
	new name[32]
	get_user_name(id, name, charsmax(name))
	for (new p = 1; p <= MaxClients; p++)
		if (is_human(p) && cs_get_user_team(p) == g_VoteSide)
			msg(p, choice == 1 ? "SC_VOTES_STAY" : "SC_VOTES_SWITCH", name)
	// everyone on the team has voted: no need to wait
	new left = 0
	for (new p = 1; p <= MaxClients; p++)
		if (is_human(p) && cs_get_user_team(p) == g_VoteSide && !g_Vote[p])
			left++
	if (!left)
	{
		remove_task(TASK_VOTE)
		set_task(1.0, "task_vote_end", TASK_VOTE)
	}
}

public task_vote_end()
{
	if (g_Phase != PH_VOTE)
		return
	new stay = 0, swap = 0
	for (new p = 1; p <= MaxClients; p++)
	{
		if (!is_human(p) || cs_get_user_team(p) != g_VoteSide)
			continue
		if (g_Vote[p] == 1) stay++
		else if (g_Vote[p] == 2) swap++
	}
	close_vote()
	new bool:sw = swap > stay
	msg(0, sw ? "SC_SWITCH" : "SC_STAY")
	go_live(sw)
}

// ---------------------------------------------------------------------------
// Live
// ---------------------------------------------------------------------------

go_live(bool:swap)
{
	if (swap)
		swap_teams()
	restore_live()
	restore_money()
	// the match decides when it's over, not the map
	set_cvar_num("mp_maxrounds", 0)
	set_cvar_num("mp_winlimit", 0)
	set_cvar_num("mp_timelimit", 0)

	set_phase(PH_LIVE)
	g_Side0 = CS_TEAM_CT
	g_Score[0] = g_Score[1] = 0
	g_Rounds = 0
	g_Half = 1
	g_MaxRounds = get_pcvar_num(g_pMaxRounds) == 24 ? 24 : 30
	g_OtOn = get_pcvar_num(g_pOvertime) != 0
	g_InOt = false
	g_OtRound = g_OtBlock = 0
	g_PausesLeft[0] = g_PausesLeft[1] = clamp(get_pcvar_num(g_pPauses), 0, 10)
	g_PausePending = false
	g_RosterN[0] = g_RosterN[1] = 0
	g_AnnounceLive = true
	g_IgnoreEnd = true
	server_cmd("sv_restart 1")
	msg(0, g_OtOn ? "SC_GOING_LIVE_OT" : "SC_GOING_LIVE", g_MaxRounds / 2 + 1, g_MaxRounds / 2)
}

// Everyone on T goes CT and back, keeping a matching player model
swap_teams()
{
	for (new p = 1; p <= MaxClients; p++)
	{
		if (!is_user_connected(p) || is_user_hltv(p))
			continue
		new CsInternalModel:model
		new CsTeams:t = cs_get_user_team(p, model)
		if (t == CS_TEAM_T)
			cs_set_user_team(p, CS_TEAM_CT, swap_model(model, true))
		else if (t == CS_TEAM_CT)
			cs_set_user_team(p, CS_TEAM_T, swap_model(model, false))
	}
}

CsInternalModel:swap_model(CsInternalModel:model, bool:to_ct)
{
	switch (model)
	{
		case CS_T_TERROR:   return CS_CT_URBAN
		case CS_T_LEET:     return CS_CT_GSG9
		case CS_T_ARCTIC:   return CS_CT_SAS
		case CS_T_GUERILLA: return CS_CT_GIGN
		case CS_CT_URBAN:   return CS_T_TERROR
		case CS_CT_GSG9:    return CS_T_LEET
		case CS_CT_SAS:     return CS_T_ARCTIC
		case CS_CT_GIGN:    return CS_T_GUERILLA
		case CZ_T_MILITIA:  return CZ_CT_SPETSNAZ
		case CZ_CT_SPETSNAZ: return CZ_T_MILITIA
	}
	return to_ct ? CS_CT_URBAN : CS_T_TERROR
}

send_scores()
{
	message_begin(MSG_ALL, g_MsgTeamScore)
	write_string("CT")
	write_short(side_score(CS_TEAM_CT))
	message_end()
	message_begin(MSG_ALL, g_MsgTeamScore)
	write_string("TERRORIST")
	write_short(side_score(CS_TEAM_T))
	message_end()
}

// The scoreboard shows the match score
public msg_teamscore(msgid, dest, id)
{
	if (g_Phase != PH_LIVE && g_Phase != PH_OVER)
		return PLUGIN_CONTINUE
	new team[16]
	get_msg_arg_string(1, team, charsmax(team))
	if (team[0] == 'C')
		set_msg_arg_int(2, get_msg_argtype(2), side_score(CS_TEAM_CT))
	else if (team[0] == 'T')
		set_msg_arg_int(2, get_msg_argtype(2), side_score(CS_TEAM_T))
	return PLUGIN_CONTINUE
}

public ev_newround()
{
	g_InFreeze = true
	g_RoundOver = false
	g_IgnoreEnd = false
	give_back_money()
	if (g_Phase == PH_LIVE)
	{
		add_roster()
		// after the round's money is paid out
		set_task(0.2, "task_bot_buy")
		if (g_AnnounceLive)
		{
			g_AnnounceLive = false
			set_hudmessage(80, 220, 120, -1.0, 0.3, 0, 0.0, 5.0, 0.2, 0.5, -1)
			ShowSyncHudMsg(0, g_Hud, "%L", LANG_PLAYER, "SC_HUD_LIVE")
			msg(0, "SC_LIVE")
		}
		new line[32]
		score_line(line, charsmax(line))
		new round = g_Rounds + 1
		if (g_InOt)
			msg(0, "SC_OT_ROUND", g_OtBlock + 1, g_OtRound + 1, line)
		else
			msg(0, "SC_ROUND", round, g_MaxRounds, line)
		send_scores()
		if (g_PausePending)
			set_task(0.3, "task_pause_now")
	}
}

public ev_round_start()
{
	g_InFreeze = false
	// buy time runs from here
	remove_task(TASK_BOTMONEY)
	set_task(floatmax(get_cvar_float("mp_buytime"), 0.1) * 60.0 + 1.0, "task_give_back", TASK_BOTMONEY)
}

// ---- bot economy -------------------------------------------------------------------


// the side (1 T, 2 CT) that won the last pistol round, for the round after it
new g_PistolWon

bool:pistol_round()
{
	return !g_InOt && (g_Rounds == 0 || g_Rounds == g_MaxRounds / 2)
}

public task_bot_buy()
{
	if (g_Phase != PH_LIVE || !get_pcvar_num(g_pBotEco))
	{
		set_pcvar_num(g_pBuySide[1], BUY_FULL)
		set_pcvar_num(g_pBuySide[2], BUY_FULL)
		return
	}
	for (new t = 1; t <= 2; t++)
		plan_side(t)
}

// What a side does this round, from its bots' money (people on it choose for themselves)
plan_side(t)
{
	new bots[32], n, total
	for (new p = 1; p <= MaxClients; p++)
	{
		if (is_user_connected(p) && is_user_bot(p) && get_user_team(p) == t)
		{
			bots[n++] = p
			total += cs_get_user_money(p)
		}
	}
	g_SideBuy[t] = BUY_FULL
	set_pcvar_num(g_pBuySide[t], BUY_FULL)
	if (!n || pistol_round() || g_InOt)
		return
	new avg = total / n
	// rifle and armour (the CT rifles cost more); the round after a won pistol round is
	// never a save: SMGs and armour on the pistol-round money, the way people play it
	new full = t == 1 ? 3150 : 3750
	if (avg >= full || g_PistolWon == t)
		g_SideBuy[t] = BUY_FULL
	else
	{
		// one round from losing the match: saving doesn't help, buy what you can
		new CsTeams:side = t == 1 ? CS_TEAM_T : CS_TEAM_CT
		new them = side_score(side == CS_TEAM_T ? CS_TEAM_CT : CS_TEAM_T)
		new last = them >= g_MaxRounds / 2
		g_SideBuy[t] = (last || (avg >= 2500 && random_num(1, 100) <= 30)) ? BUY_FORCE : BUY_ECO
	}
	// (the bot brain reads it when the bots buy: 0.5 s or more into the round, after this)
	set_pcvar_num(g_pBuySide[t], g_SideBuy[t])
	if (g_SideBuy[t] == BUY_ECO)
	{
		for (new i = 0; i < n; i++)
		{
			new p = bots[i], money = cs_get_user_money(p)
			// pistol and armour money, a bit different per bot
			new cap = random_num(650, 1050)
			if (money > cap)
			{
				g_Held[p] = money
				g_Cap[p] = cap
				cs_set_user_money(p, cap, 0)
			}
		}
	}
	// someone calls it, not every round
	if (random_num(1, 100) <= 55)
		set_task(random_float(1.0, 4.0), "task_call_buy", TASK_CALLBUY + bots[random_num(0, n - 1)])
}

public task_call_buy(task)
{
	new p = task - TASK_CALLBUY
	if (!is_user_connected(p) || g_Phase != PH_LIVE)
		return
	new t = get_user_team(p)
	if (t < 1 || t > 2)
		return
	static const ECO[][] = { "eco", "save", "eco this one", "eco pls", "lets save" }
	static const FORCE[][] = { "force buy", "force", "lets force", "full force" }
	static const FULL[][] = { "buy up", "full buy", "buy", "nades too" }
	switch (g_SideBuy[t])
	{
		case BUY_ECO: engclient_cmd(p, "say_team", ECO[random_num(0, sizeof ECO - 1)])
		case BUY_FORCE: engclient_cmd(p, "say_team", FORCE[random_num(0, sizeof FORCE - 1)])
		default: if (random_num(1, 100) <= 30) engclient_cmd(p, "say_team", FULL[random_num(0, sizeof FULL - 1)])
	}
}

public task_give_back()
{
	give_back_money()
}

// After the buy time: the money held back, plus anything earned since, less what was spent
give_back_money()
{
	for (new p = 1; p <= MaxClients; p++)
	{
		if (!g_Cap[p])
			continue
		if (is_user_connected(p))
			cs_set_user_money(p, min(16000, max(0, g_Held[p] + cs_get_user_money(p) - g_Cap[p])), 0)
		g_Held[p] = g_Cap[p] = 0
	}
}

public ev_twin()
{
	round_won(CS_TEAM_T)
}

public ev_ctwin()
{
	round_won(CS_TEAM_CT)
}

public ev_draw()
{
	round_won(CS_TEAM_UNASSIGNED)
}

round_won(CsTeams:side)
{
	if (g_IgnoreEnd || g_RoundOver)
		return
	g_RoundOver = true
	if (g_Phase == PH_KNIFE)
	{
		if (side == CS_TEAM_T || side == CS_TEAM_CT)
			knife_won(side)
		else
			msg(0, "SC_KNIFE_DRAW")
		return
	}
	if (g_Phase != PH_LIVE)
		return
	g_PistolWon = pistol_round() ? (_:side) : 0
	g_Rounds++
	if (side == CS_TEAM_T || side == CS_TEAM_CT)
		g_Score[team_of(side)]++
	send_scores()
	new line[32]
	score_line(line, charsmax(line))
	if (side == CS_TEAM_UNASSIGNED)
		msg(0, "SC_ROUND_DRAWN", line)
	else
		msg(0, side == CS_TEAM_CT ? "SC_CTS_WIN" : "SC_TS_WIN", line)
	check_progress()
}

// After each live round: half-time, overtime or the end
check_progress()
{
	new a = g_Score[0], b = g_Score[1], half = g_MaxRounds / 2
	if (!g_InOt)
	{
		if (a > half || b > half)
			return finish()
		if (g_Rounds == half)
			return halftime()
		if (g_Rounds >= g_MaxRounds)
		{
			if (a != b || !g_OtOn)
				return finish()
			start_overtime_block()
		}
		return 0
	}
	g_OtRound++
	new da = a - g_OtBase[0], db = b - g_OtBase[1]
	if (da > OT_HALF || db > OT_HALF)
		return finish()
	if (g_OtRound == OT_HALF)
		return halftime()
	if (g_OtRound >= OT_HALF * 2)
	{
		if (da != db)
			return finish()
		g_OtBlock++
		start_overtime_block()
	}
	return 0
}

start_overtime_block()
{
	g_InOt = true
	g_OtRound = 0
	g_OtBase[0] = g_Score[0]
	g_OtBase[1] = g_Score[1]
	msg(0, "SC_TIED", g_OtBlock + 1, OT_MONEY)
	set_task(3.0, "task_ot_start", TASK_NEXT)
}

public task_ot_start()
{
	if (g_Phase != PH_LIVE)
		return
	set_ot_money()
	g_IgnoreEnd = true
	server_cmd("sv_restart 1")
}

halftime()
{
	new line[32]
	score_line(line, charsmax(line))
	msg(0, "SC_HALFTIME", line)
	set_hudmessage(255, 255, 255, -1.0, 0.3, 0, 0.0, 4.0, 0.2, 0.5, -1)
	ShowSyncHudMsg(0, g_Hud, "Half-time^n%s", line)
	set_task(3.0, "task_halftime", TASK_NEXT)
	return 0
}

public task_halftime()
{
	if (g_Phase != PH_LIVE)
		return
	swap_teams()
	g_Side0 = g_Side0 == CS_TEAM_CT ? CS_TEAM_T : CS_TEAM_CT
	g_Half++
	g_IgnoreEnd = true
	server_cmd("sv_restart 1")
	send_scores()
}

// Who played for each team (anyone on it at the start of a live round)
add_roster()
{
	new name[32]
	for (new p = 1; p <= MaxClients; p++)
	{
		if (!is_user_connected(p) || is_user_hltv(p) || !on_team(p))
			continue
		new t = team_of(cs_get_user_team(p))
		get_user_name(p, name, charsmax(name))
		new bool:known = false
		for (new i = 0; i < g_RosterN[t]; i++)
			if (equal(g_Roster[t][i], name))
				known = true
		if (!known && g_RosterN[t] < MAX_ROSTER)
			copy(g_Roster[t][g_RosterN[t]++], charsmax(g_Roster[][]), name)
	}
}

// the captain's name of match team t (0 or 1); false when it has none
bool:team_captain(t, name[], len)
{
	new CsTeams:side = t == 0 ? g_Side0 : (g_Side0 == CS_TEAM_CT ? CS_TEAM_T : CS_TEAM_CT)
	new c = captain_of(side)
	if (!c)
		return false
	get_user_name(c, name, len)
	return true
}

// a team's name for matches.json (data the app reads, English on purpose); chat and the
// HUD use SC_OVER_WIN_CAPTAIN / _NUMBER instead
team_label(t, out[], len)
{
	new name[32]
	if (team_captain(t, name, charsmax(name)))
		formatex(out, len, "Team %s", name)
	else
		formatex(out, len, "Team %d", t + 1)
}

finish()
{
	set_phase(PH_OVER)
	remove_task(TASK_NEXT)
	new l0[40], l1[40]
	team_label(0, l0, charsmax(l0))
	team_label(1, l1, charsmax(l1))
	new a = g_Score[0], b = g_Score[1]
	set_hudmessage(255, 220, 80, -1.0, 0.28, 0, 0.0, 10.0, 0.2, 0.5, -1)
	if (a == b)
	{
		msg(0, "SC_OVER_DRAW", a, b)
		ShowSyncHudMsg(0, g_Hud, "%L", LANG_PLAYER, "SC_HUD_OVER_DRAW", a, b)
	}
	else
	{
		// a team is named after its captain, or numbered when it has none
		new w = a > b ? 0 : 1, cap[32]
		if (team_captain(w, cap, charsmax(cap)))
		{
			msg(0, "SC_OVER_WIN_CAPTAIN", cap, max(a, b), min(a, b))
			ShowSyncHudMsg(0, g_Hud, "%L", LANG_PLAYER, "SC_HUD_OVER_WIN_CAPTAIN", cap, max(a, b), min(a, b))
		}
		else
		{
			msg(0, "SC_OVER_WIN_NUMBER", w + 1, max(a, b), min(a, b))
			ShowSyncHudMsg(0, g_Hud, "%L", LANG_PLAYER, "SC_HUD_OVER_WIN_NUMBER", w + 1, max(a, b), min(a, b))
		}
	}
	write_result(l0, l1)
	write_status()
	msg(0, "SC_BACK_TO_WARMUP")
	set_task(20.0, "task_after_match", TASK_NEXT)
	return 0
}

public task_after_match()
{
	if (g_Phase == PH_OVER)
		enter_warmup(true)
}

// ---------------------------------------------------------------------------
// Admin: restart and stop
// ---------------------------------------------------------------------------

public cmd_restart(id)
{
	if (!is_admin(id))
	{
		msg(id, "SC_ADMIN_RESTART")
		return PLUGIN_HANDLED
	}
	new name[32]
	get_user_name(id, name, charsmax(name))
	admin_restart(name)
	return PLUGIN_HANDLED
}

admin_restart(const who[])
{
	if (g_Paused)
		do_unpause(who)
	remove_task(TASK_NEXT)
	if (g_Phase == PH_KNIFE || g_Phase == PH_VOTE)
	{
		remove_task(TASK_VOTE)
		close_vote()
		msg(0, "SC_RESTARTED_KNIFE", who)
		start_knife()
	}
	else if (g_Phase == PH_LIVE || g_Phase == PH_OVER)
	{
		msg(0, "SC_RESTARTED", who)
		go_live(false)
	}
	else
		msg(0, "SC_NO_MATCH")
}

public cmd_warmup(id)
{
	if (!is_admin(id))
	{
		msg(id, "SC_ADMIN_STOP")
		return PLUGIN_HANDLED
	}
	new name[32]
	get_user_name(id, name, charsmax(name))
	admin_warmup(name)
	return PLUGIN_HANDLED
}

admin_warmup(const who[])
{
	if (g_Phase == PH_WARMUP)
		return
	if (g_Paused)
		do_unpause(who)
	msg(0, "SC_STOPPED", who)
	enter_warmup(true)
}

// ---------------------------------------------------------------------------
// Pauses
// ---------------------------------------------------------------------------

public cmd_pause(id)
{
	new name[32]
	get_user_name(id, name, charsmax(name))
	if (is_admin(id))
	{
		request_pause(id, -1, name)
		return PLUGIN_HANDLED
	}
	new CsTeams:side = cs_get_user_team(id)
	if (side != CS_TEAM_T && side != CS_TEAM_CT)
		return PLUGIN_HANDLED
	if (captain_of(side) != id)
	{
		new cap = captain_of(side), cname[32]
		get_user_name(cap, cname, charsmax(cname))
		msg(id, "SC_CAPTAIN_PAUSE", cname)
		return PLUGIN_HANDLED
	}
	request_pause(id, team_of(side), name)
	return PLUGIN_HANDLED
}

// team: 0/1 for a captain's tactical pause, -1 for an admin
request_pause(id, team, const who[])
{
	if (g_Phase != PH_LIVE)
	{
		if (id) msg(id, "SC_PAUSE_LIVE")
		else server_print("[Match] Pauses are for live matches.")
		return
	}
	if (g_Paused || g_PausePending)
	{
		if (id) msg(id, "SC_PAUSE_ON")
		return
	}
	if (team >= 0)
	{
		if (g_PausesLeft[team] <= 0)
		{
			msg(id, "SC_NO_PAUSES")
			return
		}
		g_PausesLeft[team]--
	}
	g_PauseTeam = team
	copy(g_PauseBy, charsmax(g_PauseBy), who)
	if (g_InFreeze)
		pause_now()
	else
	{
		g_PausePending = true
		msg(0, "SC_PAUSE_CALLED", who)
	}
}

public task_pause_now()
{
	if (g_PausePending && g_Phase == PH_LIVE)
		pause_now()
}

pause_now()
{
	g_PausePending = false
	g_Paused = true
	g_PausedAt = get_systime()
	new secs = max(10, get_pcvar_num(g_pPauseTime))
	if (g_PauseTeam >= 0)
		msg(0, "SC_PAUSED", g_PauseBy, g_PausesLeft[g_PauseTeam], secs)
	else
		msg(0, equal(g_PauseBy, "@HOST@") ? "SC_PAUSED_HOST" : "SC_PAUSED_ADMIN", g_PauseBy)
	write_status()
	set_cvar_num("pausable", 1)
	// setpause/unpause don't toggle, so this stays in step with the game's own pause.
	// A dedicated server takes it from a player, a listen server from the host.
	server_cmd("setpause")
	new p = any_human()
	if (p)
		client_cmd(p, "setpause")
}

any_human()
{
	for (new p = 1; p <= MaxClients; p++)
		if (is_human(p))
			return p
	return 0
}

public cmd_unpause(id)
{
	if (!g_Paused)
	{
		if (g_PausePending && (is_admin(id) || (on_team(id) && team_of(cs_get_user_team(id)) == g_PauseTeam && captain_of(cs_get_user_team(id)) == id)))
		{
			g_PausePending = false
			if (g_PauseTeam >= 0)
				g_PausesLeft[g_PauseTeam]++
			msg(0, "SC_PAUSE_OFF")
		}
		return PLUGIN_HANDLED
	}
	new name[32]
	get_user_name(id, name, charsmax(name))
	new bool:mine = on_team(id) && team_of(cs_get_user_team(id)) == g_PauseTeam && captain_of(cs_get_user_team(id)) == id
	new waited = get_systime() - g_PausedAt
	new limit = max(10, get_pcvar_num(g_pPauseTime))
	if (is_admin(id) || mine || (g_PauseTeam >= 0 && waited >= limit))
		do_unpause(name)
	else if (g_PauseTeam >= 0)
		msg(id, "SC_PAUSE_LEFT", limit - waited)
	else
		msg(id, "SC_ADMIN_PAUSED")
	return PLUGIN_HANDLED
}

do_unpause(const who[])
{
	if (!g_Paused)
	{
		g_PausePending = false
		return
	}
	g_Paused = false
	msg(0, "SC_PAUSE_ENDED", who)
	server_cmd("unpause")
	new p = any_human()
	if (p)
		client_cmd(p, "unpause")
	// pausable has to stay on until the unpause arrives; tasks only run again once
	// play does, so this switches it off right after (clients can't pause on their own)
	remove_task(TASK_PAUSABLE)
	set_task(0.5, "task_pausable_off", TASK_PAUSABLE)
}

public task_pausable_off()
{
	if (!g_Paused)
		set_cvar_num("pausable", 0)
}

// ---------------------------------------------------------------------------
// Players: respawn in warmup, knives in the knife round
// ---------------------------------------------------------------------------

public client_disconnected(id)
{
	g_Ready[id] = false
	g_ReadyOrder[id] = 0
	g_Vote[id] = 0
	// held money from a bot eco round: the next player in this slot starts clean
	g_Held[id] = g_Cap[id] = 0
	remove_task(id + TASK_RESPAWN)
	remove_task(id + TASK_STRIP)
}

public fw_spawn_post(id)
{
	if (!is_user_alive(id))
		return
	if (g_Phase == PH_WARMUP)
		cs_set_user_money(id, max(get_cvar_num("mp_maxmoney"), 16000), 0)
	else if (g_Phase == PH_KNIFE || g_Phase == PH_VOTE)
		set_task(0.2, "task_strip", id + TASK_STRIP)
}

public task_strip(taskid)
{
	new id = taskid - TASK_STRIP
	if (!is_user_alive(id) || (g_Phase != PH_KNIFE && g_Phase != PH_VOTE))
		return
	strip_user_weapons(id)
	give_item(id, "weapon_knife")
	cs_set_user_money(id, 0, 0)
}

public fw_touch_weapon(ent, toucher)
{
	if ((g_Phase == PH_KNIFE || g_Phase == PH_VOTE) && toucher >= 1 && toucher <= MaxClients)
		return HAM_SUPERCEDE
	return HAM_IGNORED
}

public fw_killed_post(victim, attacker, gib)
{
	if (g_Phase != PH_WARMUP)
		return
	// the dropped guns' own think frees them (deleting the box leaks edicts)
	new ent = -1
	while ((ent = engfunc(EngFunc_FindEntityByString, ent, "classname", "weaponbox")) > 0)
		if (pev(ent, pev_owner) == victim)
			set_pev(ent, pev_nextthink, get_gametime() + 0.1)
	queue_respawn(victim, 2.0)
}

// Someone who picks a team in warmup shouldn't wait for a round that never ends
public ev_teaminfo()
{
	new id = read_data(1)
	if (g_Phase == PH_WARMUP && is_user_connected(id) && !is_user_alive(id))
		queue_respawn(id, 1.0)
}

queue_respawn(id, Float:delay)
{
	remove_task(id + TASK_RESPAWN)
	set_task(delay, "task_respawn", id + TASK_RESPAWN)
}

public task_respawn(taskid)
{
	new id = taskid - TASK_RESPAWN
	if (g_Phase != PH_WARMUP || !is_user_connected(id) || is_user_alive(id) || !on_team(id))
		return
	ExecuteHamB(Ham_CS_RoundRespawn, id)
}

// ---------------------------------------------------------------------------
// HUD and chat
// ---------------------------------------------------------------------------

public task_hud()
{
	if (g_Phase == PH_WARMUP)
	{
		new notready[160], name[32], n = 0
		for (new p = 1; p <= MaxClients; p++)
		{
			if (!is_human(p) || !on_team(p) || g_Ready[p])
				continue
			get_user_name(p, name, charsmax(name))
			if (n < 5)
				format(notready, charsmax(notready), "%s%s%s", notready, n ? ", " : "", name)
			n++
		}
		set_hudmessage(120, 200, 255, 0.02, 0.2, 0, 0.0, 1.1, 0.0, 0.0, -1)
		for (new p = 1; p <= MaxClients; p++)
		{
			if (!is_human(p))
				continue
			if (!n)
				ShowSyncHudMsg(p, g_Hud, "%s", ls_cmd_text(p, "SC_HUD_WARMUP", ready_count(), needed()))
			else if (n > 5)
				ShowSyncHudMsg(p, g_Hud, "%s", ls_cmd_text(p, "SC_HUD_WARMUP_WAIT_MORE", ready_count(), needed(), notready, n - 5))
			else
				ShowSyncHudMsg(p, g_Hud, "%s", ls_cmd_text(p, "SC_HUD_WARMUP_WAIT", ready_count(), needed(), notready))
		}
	}
	else if (g_Phase == PH_VOTE)
	{
		set_hudmessage(255, 220, 80, -1.0, 0.2, 0, 0.0, 1.1, 0.0, 0.0, -1)
		ShowSyncHudMsg(0, g_Hud, "%L", LANG_PLAYER, g_VoteSide == CS_TEAM_CT ? "SC_HUD_KNIFE_CTS" : "SC_HUD_KNIFE_TS")
	}
}

public cmd_score(id)
{
	if (g_Phase == PH_LIVE || g_Phase == PH_OVER)
	{
		new line[32]
		score_line(line, charsmax(line))
		msg(id, g_InOt ? "SC_SCORE_OT" : "SC_SCORE", line, g_Rounds, g_MaxRounds)
	}
	else if (g_Phase == PH_WARMUP)
		msg(id, "SC_SCORE_WARMUP", ready_count(), needed())
	else
		msg(id, "SC_SCORE_KNIFE")
	return PLUGIN_HANDLED
}

public cmd_help(id)
{
	msg(id, "SC_HELP")
	return PLUGIN_HANDLED
}

// ---------------------------------------------------------------------------
// Files for the app
// ---------------------------------------------------------------------------

json_escape(const src[], out[], len)
{
	new j
	for (new i = 0; src[i] && j < len - 2; i++)
	{
		new c = src[i]
		if (c == '"' || c == '\')
		{
			out[j++] = '\'
			out[j++] = c
		}
		else if (c >= 32)
			out[j++] = c
	}
	out[j] = 0
}

write_names(f, t)
{
	new esc[72]
	for (new i = 0; i < g_RosterN[t]; i++)
	{
		json_escape(g_Roster[t][i], esc, charsmax(esc))
		fprintf(f, "%s^"%s^"", i ? "," : "", esc)
	}
}

// matches.json: one finished match per line
write_result(const l0[], const l1[])
{
	add_roster()
	new f = fopen(fmt("%s/matches.json", g_DataDir), "at")
	if (!f)
		return
	new map[32], date[24], e0[80], e1[80]
	get_mapname(map, charsmax(map))
	get_time("%Y-%m-%d %H:%M", date, charsmax(date))
	json_escape(l0, e0, charsmax(e0))
	json_escape(l1, e1, charsmax(e1))
	new a = g_Score[0], b = g_Score[1]
	fprintf(f, "{^"date^":^"%s^",^"ts^":%d,^"map^":^"%s^",^"maxrounds^":%d,^"rounds^":%d,^"overtime^":%d,^"winner^":%d,^"teams^":[",
		date, get_systime(), map, g_MaxRounds, g_Rounds, g_InOt, a > b ? 1 : (b > a ? 2 : 0))
	fprintf(f, "{^"name^":^"%s^",^"score^":%d,^"players^":[", e0, a)
	write_names(f, 0)
	fprintf(f, "]},{^"name^":^"%s^",^"score^":%d,^"players^":[", e1, b)
	write_names(f, 1)
	fprintf(f, "]}]}^n")
	fclose(f)
}

public srv_status()
{
	write_status()
	server_print("Scrim status written")
	return PLUGIN_HANDLED
}

write_status()
{
	new f = fopen(fmt("%s/scrim_status.json", g_DataDir), "wt")
	if (!f)
		return
	new map[32], esc[72], name[32]
	get_mapname(map, charsmax(map))
	new live = g_Phase == PH_LIVE || g_Phase == PH_OVER
	new left = g_Paused ? max(0, max(10, get_pcvar_num(g_pPauseTime)) - (get_systime() - g_PausedAt)) : 0
	fprintf(f, "{^"phase^":^"%s^",^"map^":^"%s^",^"ready^":%d,^"needed^":%d,^"ct^":%d,^"t^":%d,^"round^":%d,^"maxrounds^":%d,^"half^":%d,^"overtime^":%d,^"paused^":%d,^"pause_pending^":%d,^"pause_left^":%d,^"vote_side^":^"%s^",^"players^":[",
		PHASE_NAME[g_Phase], map, ready_count(), needed(), live ? side_score(CS_TEAM_CT) : 0, live ? side_score(CS_TEAM_T) : 0,
		live ? g_Rounds + (g_Phase == PH_LIVE && !g_RoundOver ? 1 : 0) : 0, live ? g_MaxRounds : get_pcvar_num(g_pMaxRounds),
		live ? g_Half : 0, g_InOt, g_Paused, g_PausePending, left,
		g_Phase == PH_VOTE ? (g_VoteSide == CS_TEAM_CT ? "CT" : "T") : "")
	new first = true, capct = captain_of(CS_TEAM_CT), capt = captain_of(CS_TEAM_T)
	for (new p = 1; p <= MaxClients; p++)
	{
		if (!is_user_connected(p) || is_user_hltv(p))
			continue
		new CsTeams:t = cs_get_user_team(p)
		get_user_name(p, name, charsmax(name))
		json_escape(name, esc, charsmax(esc))
		fprintf(f, "%s{^"name^":^"%s^",^"team^":^"%s^",^"bot^":%d,^"ready^":%d,^"captain^":%d}", first ? "" : ",", esc,
			t == CS_TEAM_CT ? "CT" : (t == CS_TEAM_T ? "T" : "SPEC"), is_user_bot(p), is_user_bot(p) || g_Ready[p], p == capct || p == capt)
		first = false
	}
	fprintf(f, "]}^n")
	fclose(f)
}
