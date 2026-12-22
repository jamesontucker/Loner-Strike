/*
	gm_extras - the "server extras" from Loner-Strike's Server extras page.

	Map rotation: picks the next map from the rotation and puts it in amx_nextmap,
	  which nextmap.amxx changes to when the map ends ("say nextmap" shows it). The
	  rotation is data/gamemodes/rotation_<mode>.txt for the current Game Mode Menu
	  mode when the host made one, else the game's map cycle (the mapcyclefile cvar,
	  mapcycle.txt). Without nextmap.amxx this plugin changes the map itself.
	  A map vote (mapchooser, rtv) still decides over the rotation.
	  gm_rotation_random 1  a random map from the list instead of the next one
	  gm_rtv_cycle 1        gm_pubserver's rtv and nominations offer only these maps
	Chat messages: data/gamemodes/ads.txt (written by the app), one message every
	  gm_ads_interval minutes (0 = off), in order or at random (gm_ads_random 1).
	  Lines: "prefix <text>" once, then "<color> <message>" with color d (default),
	  g (green), r (red), b (blue) or s (grey). {server} {map} {nextmap} {players}
	  {timeleft} are filled in.
	Away (AFK): no keys pressed for gm_afk_spec seconds while alive on a team moves the
	  player to spectator; gm_afk_kick seconds later (0 = never) they're kicked unless
	  they picked a team again. Someone stuck on the team menu is kicked after both.
	High ping: every 10 seconds the average of the last 3 pings; gm_ping_checks checks
	  in a row above gm_ping_max ms gets a kick, with a warning each time. Not in the
	  first minute of a map, nor a player's first 45 seconds.
	Fast downloads: gm_fastdl "<url>" sets sv_downloadurl, and clears it again when
	  emptied (a value the host set some other way is left alone).
	Joins: "Name (Germany) joined." / "Name left." in chat (gm_joins). The country comes
	  from AMX Mod X's geoip module and its GeoLite2 database when both are there
	  (gm_joins_country); addresses on the local network show none. gm_joins_skipbots 1
	  leaves bots out. A map change isn't a leave and a join: who's here is kept in
	  localinfo by userid.
	Votes: say /votekick or /voteban opens a menu of players; everyone else then votes
	  for 20 seconds. gm_vote_percent of the players who can vote (not the target) must
	  say yes, with at least gm_vote_min players on the server; gm_vote_cooldown minutes
	  between votes. Bans last gm_vote_bantime minutes (by SteamID, else by address).
	  Immune: flag a, the listen-server host and HLTV; bots only to votekick, with
	  gm_vote_bots 1 (and the bot count goes down by one).
	Empty server: gm_empty minutes after the last real player leaves, go back to
	  gm_empty_map (and Game Mode Menu mode gm_empty_mode, through its gm_mode command).
	The host's own words for chat commands (data/gamemodes/chatwords.ini, written by the app:
	  "weapons = guns, buy"): "/guns" or "!guns", in chat or team chat, becomes "/weapons" before
	  any plugin sees it, what follows the word included, so every plugin's commands can have
	  one. The command's own word keeps working. A word a loaded plugin answers itself is that
	  plugin's (cw_load). Read again when the file changes. gm_chatwords lists the ones in use.
	gm_extraswarn <minutes>: the app's daily restart warning (0: restarting now).

	Never acts on bots, HLTV or the listen-server host; flag a (immunity) is never
	moved or kicked, and admins (flag c) aren't kicked for ping. Nothing runs in Tour
	of Duty missions.

	Settings: data/gamemodes/extras.cfg (written by the app), re-read with gm_extrasreload.
	A line saying the server runs Loner-Strike, every 20 minutes while people are on
	(gm_credit 1, the default; 0 turns it off).

	Cvars: gm_rotation_random, gm_rtv_cycle, gm_ads_interval, gm_ads_random, gm_credit, gm_afk,
	       gm_afk_spec, gm_afk_kick, gm_ping, gm_ping_max, gm_ping_checks, gm_fastdl,
	       gm_joins, gm_joins_country, gm_joins_skipbots, gm_votekick, gm_voteban,
	       gm_vote_percent, gm_vote_min, gm_vote_bantime, gm_vote_cooldown, gm_vote_bots,
	       gm_empty, gm_empty_map, gm_empty_mode
	Community roles (docs/ROLES.md): say /link asks for a code to link your SteamID to your
	  Discord account. The plugin adds a line "<unix time> <userid> <SteamID> <name>" to
	  data/gamemodes/lslink/requests.txt (a file only the server writes, so nothing a player says
	  or is called can fake one, and it works with logging off). The host's Loner-Strike (or a
	  Linux server's ls-control) asks Loner-Strike's list service for a code and puts the answer in
	  data/gamemodes/lslink/answers.ini, "<userid> <SteamID> show <code>" or "<userid> <SteamID>
	  fail <away|limit|unclaimed|steamid|error>", which this plugin reads and removes (no RCON, so
	  no console password in the console log). Nothing within 15 seconds: the server can't make
	  codes. (ls_link_show / ls_link_fail <userid> ... still work as server commands.) ls_claim
	  (public, empty) is set by the app for a moment while it claims the server for community roles.
*/

#include <amxmodx>
#include <ls_cmd>
#include <ls_lang>
#include <amxmisc>
#include <cstrike>
#include <fakemeta>
#include <hamsandwich>
#include <geoip>
#include <ls_hudplan>

// gm_botchat (optional): bots react to a vote in chat (they don't vote; people decide)
native botchat_say(id, const section[], other, Float:chance)
// gamemodes.amxx (optional): the maps made for a mode, when it has no rotation of its own
native gm_modes_rotation(const id[], Array:out)

#define PLUGIN  "Server extras"
#define VERSION "1.0"
#define AUTHOR  "gamemodes"

#define TASK_AFK     7200
#define TASK_PING    7300
#define TASK_EMPTY   7400
#define TASK_VOTE    7500
#define TASK_MSGS    7600
#define TASK_OVHINT  7790
#define CREDIT_EVERY 20     // minutes between "this server runs Loner-Strike" lines

#define VOTE_TIME    20

#define AFK_STEP     5
#define PING_STEP    10.0
#define PING_SAMPLES 3
#define MAX_ADS      40
#define AD_LEN       192

#define TAG          "^4[Server]^1"

new bool:g_In[MAX_PLAYERS + 1], g_Uid[MAX_PLAYERS + 1], bool:g_Bot[MAX_PLAYERS + 1], g_Name[MAX_PLAYERS + 1][32]
new g_pRotRandom, g_pAdsInterval, g_pAdsRandom, g_pCredit
new g_pAfk, g_pAfkSpec, g_pAfkKick, g_pPing, g_pPingMax, g_pPingChecks, g_pFastdl
new g_pNextmap, g_pChattime
new g_DataDir[128]
new bool:g_Career
new g_OurNext[32]                // what we put in amx_nextmap (a vote may change it)
new bool:g_ChattimeRaised

new Array:g_Ads, Array:g_AdColors, g_AdPrefix[40], g_AdNext, g_AdLast = -1, g_AdEvery

new bool:g_Watch[33]             // a real player (not a bot, HLTV or the listen host)
new Float:g_Active[33], Float:g_Spawned[33], Float:g_Look[33][3]
new g_Idle[33], g_Away[33], bool:g_Moved[33], bool:g_Warned[33]
new g_Pings[33][PING_SAMPLES], g_PingN[33], g_Strikes[33], Float:g_Joined[33]

new g_pJoins, g_pJoinsCountry, g_pJoinsSkipBots
new g_pVoteKick, g_pVoteBan, g_pVotePct, g_pVoteMin, g_pVoteBanTime, g_pVoteCool, g_pVoteBots
new g_pEmpty, g_pEmptyMap, g_pEmptyMode
new bool:g_Geo

// the vote going on (g_VoteMenu -1: none)
new g_VoteMenu = -1, g_VoteMenuOf[33] = { -1, ... }, bool:g_VoteBan, g_VoteUid, g_VoteName[32], g_VoteAuth[40], g_VoteIp[24]
new g_VoteYes, g_VoteNo, g_VoteVoters, bool:g_CanVote[33], g_Voted[33], Float:g_VoteEnded
// /link (community roles): when each player last asked, and until when to look for answers
#define TASK_LINK 7300
#define TASK_LINK_POLL 7350
#define LINK_COOLDOWN 30.0
new Float:g_LinkAsked[33]
new Float:g_LinkPollUntil
// voice to the bots: the switch, what ls-voice last said of itself and when, when it last asked for
// the engine's voice; per player: when "didn't catch that" was last said and how many running, and
// who has had the note that voice isn't running (userid: whoever's next in the slot hasn't)
new g_pVoiceHeard, g_VoiceState[12], Float:g_VoiceStateAt, Float:g_VoiceFeedAt
new Float:g_VoiceMissAt[33], g_VoiceMisses[33], g_VoiceNoted[33]

public plugin_init()
{
	ls_register_dictionaries()
	register_plugin(PLUGIN, VERSION, AUTHOR)
	g_pRotRandom   = register_cvar("gm_rotation_random", "0")
	register_cvar("gm_rtv_cycle", "0")                      // read by gm_pubserver
	g_pAdsInterval = register_cvar("gm_ads_interval", "0")
	g_pAdsRandom   = register_cvar("gm_ads_random", "0")
	g_pCredit      = register_cvar("gm_credit", "1")
	g_pAfk         = register_cvar("gm_afk", "0")
	g_pAfkSpec     = register_cvar("gm_afk_spec", "120")
	g_pAfkKick     = register_cvar("gm_afk_kick", "0")
	g_pPing        = register_cvar("gm_ping", "0")
	g_pPingMax     = register_cvar("gm_ping_max", "250")
	g_pPingChecks  = register_cvar("gm_ping_checks", "5")
	g_pFastdl      = register_cvar("gm_fastdl", "")
	// public (in the server's rules): the Loner-Strike server list only lists servers set to 1,
	// which the app does through friends.cfg when the host asks for it
	register_cvar("ls_list", "0", FCVAR_SERVER)
	// public too: the list service reads it back while the app claims the server (community roles)
	register_cvar("ls_claim", "", FCVAR_SERVER)
	g_pJoins         = register_cvar("gm_joins", "0")
	g_pJoinsCountry  = register_cvar("gm_joins_country", "1")
	g_pJoinsSkipBots = register_cvar("gm_joins_skipbots", "1")
	g_pVoteKick      = register_cvar("gm_votekick", "0")
	g_pVoteBan       = register_cvar("gm_voteban", "0")
	g_pVotePct       = register_cvar("gm_vote_percent", "60")
	g_pVoteMin       = register_cvar("gm_vote_min", "3")
	g_pVoteBanTime   = register_cvar("gm_vote_bantime", "30")
	g_pVoteCool      = register_cvar("gm_vote_cooldown", "3")
	g_pVoteBots      = register_cvar("gm_vote_bots", "0")
	g_pEmpty         = register_cvar("gm_empty", "0")
	g_pEmptyMap      = register_cvar("gm_empty_map", "")
	g_pEmptyMode     = register_cvar("gm_empty_mode", "")
	// voice to the bots: what was heard (or that nothing was) shown to the one who said it (off)
	g_pVoiceHeard    = register_cvar("gm_voice_heard", "0")
	g_pChattime    = get_cvar_pointer("mp_chattime")

	register_srvcmd("gm_extrasreload", "srv_reload")
	register_srvcmd("gm_extraswarn", "srv_warn")
	register_srvcmd("gm_chatwords", "srv_chatwords")
	register_srvcmd("gm_chatwords_selftest", "srv_chatwords_selftest")
	register_srvcmd("ls_link_show", "srv_link_show")
	register_srvcmd("ls_link_fail", "srv_link_fail")
	// community roles: who's here and "reload admins", through files (no RCON echoed into the console log)
	set_task(10.0, "task_lslink_files", TASK_LINK_POLL + 1, _, _, "b")
	// the bots' voice helper (ls-voice): its requests come as files too (no RCON echoed into the console log)
	// (twenty times a second: a heard line waits 25 ms on average for it, not 50; a folder with nothing in it
	// costs next to nothing to look at. The server's frames drive it, fw_lsvoice_frame: AMXX's set_task raises
	// anything under 0.1 s to 0.1)
	register_forward(FM_StartFrame, "fw_lsvoice_frame")
	// Play voice's push to talk: the host's voice key says when it's held (cmd_ls_ptt)
	register_clcmd("ls_ptt", "cmd_ls_ptt")
	// the app's overlay over the game (Loner-Strike's own window, nothing in the game): a key bound to
	// ls_overlay, or /overlay in chat, from the host of a game on this computer
	// (with the app's "menu key in the game" setting, for fullscreen, lsoverlay/menu.on: the
	// Loner-Strike menu in the game instead, gamemodes' lsmenu). Anyone else (a dedicated server, a
	// co-op night's hidden one): the app's key alias said it in his own console with his app's secret,
	// where his app reads it (overlay.rs CONSOLE_MARK); a server can't say it for him, so /overlay
	// there is only chat
	register_clcmd("ls_overlay", "cmd_ls_overlay")
	register_clcmd("say /overlay", "cmd_say_overlay")
	register_clcmd("say_team /overlay", "cmd_say_overlay")
	register_event("30", "ev_intermission", "a")
	register_forward(FM_CmdStart, "fw_cmdstart")
	// the game's own disconnect: not called on a map change (AMX Mod X's client_disconnected is)
	register_forward(FM_ClientDisconnect, "fw_disconnect")
	for (new i = 0; i < 2; i++)
	{
		new say[12]
		copy(say, charsmax(say), i ? "say_team" : "say")
		register_clcmd(fmt("%s /votekick", say), "cmd_votekick")
		register_clcmd(fmt("%s votekick", say), "cmd_votekick")
		register_clcmd(fmt("%s /voteban", say), "cmd_voteban")
		register_clcmd(fmt("%s voteban", say), "cmd_voteban")
		register_clcmd(fmt("%s /link", say), "cmd_link")
	}
	// RegisterHamPlayer also covers Condition Zero bots; the callback ignores them
	RegisterHamPlayer(Ham_Spawn, "fw_spawn_post", 1)

	get_datadir(g_DataDir, charsmax(g_DataDir))
	add(g_DataDir, charsmax(g_DataDir), "/gamemodes")
	g_Ads = ArrayCreate(AD_LEN)
	g_AdColors = ArrayCreate(1)

	set_task(float(AFK_STEP), "task_afk", TASK_AFK, _, _, "b")
	set_task(PING_STEP, "task_ping", TASK_PING, _, _, "b")
	// chat messages and the credit line: checked once a minute against the time they
	// last showed, which outlasts the map change (a timer would restart every map)
	set_task(60.0, "task_messages", TASK_MSGS, _, _, "b")
}

public plugin_cfg()
{
	// Tour of Duty missions play as designed (same check as the other plugins)
	new pass[64], team[8]
	get_cvar_string("sv_password", pass, charsmax(pass))
	get_cvar_string("humans_join_team", team, charsmax(team))
	g_Career = pass[0] && (equali(team, "CT") || equali(team, "T"))

	// nextmap.amxx (loaded earlier) made amx_nextmap; without it, we keep our own
	g_pNextmap = get_cvar_pointer("amx_nextmap")
	if (!g_pNextmap)
		g_pNextmap = register_cvar("amx_nextmap", "", FCVAR_SERVER|FCVAR_SPONLY)

	new ad[8]
	get_localinfo("gm_adnext", ad, charsmax(ad))
	g_AdNext = str_to_num(ad)
	g_Geo = bool:LibraryExists("geoip", LibType_Library)
	load(true)
}

// The geoip module is optional: without it, joins show no country
public plugin_natives()
{
	set_module_filter("module_filter")
	set_native_filter("native_filter")
}

public module_filter(const module[], LibType:type)
{
	return equali(module, "geoip") ? PLUGIN_HANDLED : PLUGIN_CONTINUE
}

public native_filter(const name[], index, trap)
{
	return (!trap && (equali(name, "geoip_", 6) || equali(name, "botchat_", 8) || equali(name, "gm_modes_", 9))) ? PLUGIN_HANDLED : PLUGIN_CONTINUE
}

public plugin_end()
{
	if (g_ChattimeRaised && g_pChattime)
		set_pcvar_float(g_pChattime, get_pcvar_float(g_pChattime) - 2.0)
	new ad[8]
	num_to_str(g_AdNext, ad, charsmax(ad))
	set_localinfo("gm_adnext", ad)
}

public srv_reload()
{
	load(false)
	server_print("[extras] settings reloaded")
	return PLUGIN_HANDLED
}

load(bool:first)
{
	new path[160]
	formatex(path, charsmax(path), "%s/extras.cfg", g_DataDir)
	if (file_exists(path))
	{
	// at map start the exec just goes in the queue; on a reload the cvars are set now (ls_apply_cfg).
	// Never server_exec: running the queue could run a map change waiting in it inside this call
		if (first)
			server_cmd("exec ^"%s^"", path)
		else
			ls_apply_cfg(path)
	}
	if (first)
		set_task(0.1, "task_loaded")
	else
		loaded(false)
}

public task_loaded()
	loaded(true)

loaded(bool:first)
{
	apply_fastdl()
	load_ads()
	if (!g_Career)
		pick_next(first)
	check_empty(0)
}

read_line(const path[], out[], len)
{
	out[0] = 0
	new f = fopen(path, "rt")
	if (f)
	{
		fgets(f, out, len)
		trim(out)
		fclose(f)
	}
}

bool:watched(id)
{
	return id >= 1 && id <= MaxClients && g_Watch[id] && is_user_connected(id)
}

// ---------------------------------------------------------------------------
// Map rotation
// ---------------------------------------------------------------------------

bool:plain_name(const name[])
{
	for (new i = 0; name[i]; i++)
		if (!isalnum(name[i]) && name[i] != '_' && name[i] != '-' && name[i] != '.')
			return false
	return name[0] != 0
}

// Maps in a rotation file (one per line; ; and // comments; a trailing .bsp is fine)
read_maps(const path[], Array:into)
{
	new f = fopen(path, "rt")
	if (!f)
		return
	new line[64], map[32]
	while (fgets(f, line, charsmax(line)))
	{
		trim(line)
		if (!line[0] || line[0] == ';' || (line[0] == '/' && line[1] == '/'))
			continue
		parse(line, map, charsmax(map))
		new len = strlen(map)
		if (len > 4 && equali(map[len - 4], ".bsp"))
			map[len - 4] = 0
		if (plain_name(map) && is_map_valid(map))
			ArrayPushString(into, map)
	}
	fclose(f)
}

// The rotation in use: the current mode's own; else, for a mode played on maps made for it
// (Deathrun, Base Builder, zombies...), those maps, so a switch to it never lands on de_dust2;
// else the game's map cycle
rotation(Array:into)
{
	new mode[32]
	read_line(fmt("%s/current.txt", g_DataDir), mode, charsmax(mode))
	if (mode[0] && plain_name(mode))
		read_maps(fmt("%s/rotation_%s.txt", g_DataDir, mode), into)
	if (!ArraySize(into) && mode[0] && plain_name(mode) && LibraryExists("gm_modes", LibType_Library))
		gm_modes_rotation(mode, into)
	if (!ArraySize(into))
	{
		new cycle[64]
		get_cvar_string("mapcyclefile", cycle, charsmax(cycle))
		read_maps(cycle[0] ? cycle : "mapcycle.txt", into)
	}
}

bool:recently_played(const map[], count)
{
	if (count <= 0)
		return false
	new f = fopen(fmt("%s/recent.txt", g_DataDir), "rt")
	if (!f)
		return false
	new line[40], bool:found
	while (count-- > 0 && fgets(f, line, charsmax(line)))
	{
		trim(line)
		if (equali(line, map))
		{
			found = true
			break
		}
	}
	fclose(f)
	return found
}

pick_next(bool:first)
{
	// on a reload, a vote's result stays (and a mode vote's or the rotation's next mode and map,
	// which gm_pubserver notes for this map)
	if (!first)
	{
		new set[32], here[32]
		get_localinfo("gm_nextset", set, charsmax(set))
		get_mapname(here, charsmax(here))
		if (set[0] && equali(set, here))
			return
		new now[32]
		get_pcvar_string(g_pNextmap, now, charsmax(now))
		if (g_OurNext[0] && !equali(now, g_OurNext))
			return
	}
	new Array:list = ArrayCreate(32)
	rotation(list)
	new n = ArraySize(list)
	if (!n)
	{
		ArrayDestroy(list)
		return          // nothing to go on: nextmap.amxx's own choice stays
	}
	new cur[32], map[32], next[32], pos = -1
	get_mapname(cur, charsmax(cur))

	if (get_pcvar_num(g_pRotRandom) && n > 1)
	{
		// skip the current map, and the last few played while there's choice
		new avoid = min(5, (n - 1) / 2)
		for (new tries = 0; tries < 60; tries++)
		{
			new i = random(n)
			ArrayGetString(list, i, map, charsmax(map))
			if (equali(map, cur) || (tries < 40 && recently_played(map, avoid + 1)))
				continue
			copy(next, charsmax(next), map)
			break
		}
	}
	if (!next[0])
	{
		for (new i = 0; i < n; i++)
		{
			ArrayGetString(list, i, map, charsmax(map))
			if (equali(map, cur))
			{
				pos = (i + 1) % n
				break
			}
		}
		// not in the rotation (picked by hand or by a vote): carry on where it left off
		if (pos < 0)
		{
			new saved[8]
			get_localinfo("gm_rotpos", saved, charsmax(saved))
			pos = str_to_num(saved) % n
		}
		ArrayGetString(list, pos, next, charsmax(next))
		new saved[8]
		num_to_str((pos + 1) % n, saved, charsmax(saved))
		set_localinfo("gm_rotpos", saved)
	}
	ArrayDestroy(list)
	copy(g_OurNext, charsmax(g_OurNext), next)
	set_pcvar_string(g_pNextmap, next)
}

// The map ended. nextmap.amxx changes to amx_nextmap; without it, we do.
public ev_intermission()
{
	if (g_Career || is_plugin_loaded("nextmap.amxx", true) != -1)
		return
	new map[32]
	get_pcvar_string(g_pNextmap, map, charsmax(map))
	if (!plain_name(map) || !is_map_valid(map))
		return
	new Float:wait = g_pChattime ? get_pcvar_float(g_pChattime) : 0.0
	if (g_pChattime && !g_ChattimeRaised)
	{
		set_pcvar_float(g_pChattime, wait + 2.0)     // so the game doesn't change first
		g_ChattimeRaised = true
	}
	set_task(floatmax(wait, 0.5), "task_change", 0, map, sizeof map)
}

public task_change(const map[])
{
	engine_changelevel(map)
}

// ---------------------------------------------------------------------------
// Chat messages
// ---------------------------------------------------------------------------

load_ads()
{
	ArrayClear(g_Ads)
	ArrayClear(g_AdColors)
	g_AdPrefix[0] = 0
	new f = fopen(fmt("%s/ads.txt", g_DataDir), "rt")
	if (f)
	{
		new line[AD_LEN + 16], word[8], rest[AD_LEN]
		while (fgets(f, line, charsmax(line)) && ArraySize(g_Ads) < MAX_ADS)
		{
			trim(line)
			if (!line[0] || line[0] == ';')
				continue
			strtok2(line, word, charsmax(word), rest, charsmax(rest), ' ', TRIM_FULL)
			if (equal(word, "prefix"))
				copy(g_AdPrefix, charsmax(g_AdPrefix), rest)
			else if (rest[0] && strlen(word) == 1 && containi("dgrbs", word) >= 0)
			{
				ArrayPushString(g_Ads, rest)
				ArrayPushCell(g_AdColors, word[0])
			}
		}
		fclose(f)
	}
	new every = g_Career ? 0 : clamp(get_pcvar_num(g_pAdsInterval), 0, 60)
	if (!ArraySize(g_Ads))
		every = 0
	g_AdEvery = every
}

// Real players on the server (not bots or HLTV), leaving out `skip`
humans(skip = 0)
{
	new n
	for (new i = 1; i <= MaxClients; i++)
		if (i != skip && is_user_connected(i) && !is_user_bot(i) && !is_user_hltv(i))
			n++
	return n
}

fill(text[], len)
{
	new value[64]
	if (contain(text, "{server}") >= 0)
	{
		get_cvar_string("hostname", value, charsmax(value))
		replace_string(text, len, "{server}", value)
	}
	if (contain(text, "{map}") >= 0)
	{
		get_mapname(value, charsmax(value))
		replace_string(text, len, "{map}", value)
	}
	if (contain(text, "{nextmap}") >= 0)
	{
		get_pcvar_string(g_pNextmap, value, charsmax(value))
		if (!value[0])
			copy(value, charsmax(value), "not decided yet")
		replace_string(text, len, "{nextmap}", value)
	}
	if (contain(text, "{players}") >= 0)
	{
		formatex(value, charsmax(value), "%d/%d", get_playersnum(), MaxClients)
		replace_string(text, len, "{players}", value)
	}
	if (contain(text, "{timeleft}") >= 0)
	{
		new left = get_timeleft()
		if (get_cvar_float("mp_timelimit") <= 0.0 || left < 0)
			copy(value, charsmax(value), "no time limit")
		else
			formatex(value, charsmax(value), "%d:%02d", left / 60, left % 60)
		replace_string(text, len, "{timeleft}", value)
	}
}

public task_messages()
{
	if (g_Career)
		return
	if (g_AdEvery > 0 && humans() && due("gm_adat", g_AdEvery * 60))
	{
		show_ad()
		mark_shown("gm_adat")
	}
	// on a listen server the host is one of the humans, and already knows
	if (get_pcvar_num(g_pCredit) && humans() - (is_dedicated_server() ? 0 : 1) > 0 && due("gm_creditat", CREDIT_EVERY * 60))
	{
		show_credit()
		mark_shown("gm_creditat")
	}
}

// Has `secs` passed since the time kept in localinfo `key`? A fresh server starts
// counting now.
bool:due(const key[], secs)
{
	new buf[16]
	get_localinfo(key, buf, charsmax(buf))
	new last = str_to_num(buf), now = get_systime()
	if (last <= 0 || last > now)
	{
		mark_shown(key)
		return false
	}
	return now - last >= secs
}

mark_shown(const key[])
{
	new buf[16]
	num_to_str(get_systime(), buf, charsmax(buf))
	set_localinfo(key, buf)
}

show_ad()
{
	new n = ArraySize(g_Ads)
	if (!n)
		return
	new i
	if (get_pcvar_num(g_pAdsRandom) && n > 1)
	{
		do
		{
			i = random(n)
		}
		while (i == g_AdLast)
	}
	else
		i = g_AdNext++ % n
	g_AdLast = i

	new text[AD_LEN + 64]
	ArrayGetString(g_Ads, i, text, charsmax(text))
	fill(text, charsmax(text))
	new sender = print_team_default, code = 1
	switch (ArrayGetCell(g_AdColors, i))
	{
		case 'g': code = 4
		case 'r': { code = 3; sender = print_team_red; }
		case 'b': { code = 3; sender = print_team_blue; }
		case 's': { code = 3; sender = print_team_grey; }
	}
	// the text goes in as an argument, never as the format: a % in it is just a %
	if (g_AdPrefix[0])
		client_print_color(0, sender, "^4%s %c%s", g_AdPrefix, code, text)
	else
		client_print_color(0, sender, "%c%s", code, text)
}

// Now and then, while people other than the host are on: where the server comes from
// (gm_credit 0 turns it off; the app's Chat messages page has the switch)
show_credit()
{
	ls_tell(0, print_team_default, "EX_LS_TAG", "EX_LONER_STRIKE_THIS_SERVER")
}

// ---------------------------------------------------------------------------
// Away (AFK) and high ping
// ---------------------------------------------------------------------------

public client_putinserver(id)
{
	// the listen-server host is player 1 and is never moved or kicked
	g_Watch[id] = !is_user_bot(id) && !is_user_hltv(id) && !(id == 1 && !is_dedicated_server())
	g_Active[id] = get_gametime()
	g_Joined[id] = get_gametime()
	g_Idle[id] = 0
	g_Away[id] = 0
	g_Moved[id] = false
	g_Warned[id] = false
	g_PingN[id] = 0
	g_Strikes[id] = 0
	g_CanVote[id] = false
	// kept for fw_disconnect: by the time it runs the player may already count as gone
	g_In[id] = !is_user_hltv(id)
	g_Uid[id] = get_user_userid(id)
	g_Bot[id] = is_user_bot(id) != 0
	get_user_name(id, g_Name[id], charsmax(g_Name[]))
	joined(id)
	if (!is_user_bot(id) && !is_user_hltv(id))
		remove_task(TASK_EMPTY)
	// (the host, a moment after he's in: the overlay key, once a game)
	if (id == 1 && !is_dedicated_server() && !is_user_bot(id))
	{
		remove_task(TASK_OVHINT)
		set_task(12.0, "task_overlay_hint", TASK_OVHINT)
	}
}

public client_disconnected(id)
{
	g_Watch[id] = false
	g_LinkAsked[id] = 0.0
	remove_task(TASK_LINK + id)
}

// ---- /link (community roles) ----------------------------------------------------------------

public cmd_link(id)
{
	if (is_user_bot(id) || is_user_hltv(id))
		return PLUGIN_HANDLED
	new auth[40]
	get_user_authid(id, auth, charsmax(auth))
	if (!equal(auth, "STEAM_", 6) || containi(auth, "ID_") != -1)
	{
		ls_tell(id, print_team_default, "EX_LS_TAG", "EX_LONER_STRIKE_LINKING_NEEDS", auth)
		return PLUGIN_HANDLED
	}
	new Float:now = get_gametime()
	if (g_LinkAsked[id] > 0.0 && now - g_LinkAsked[id] < LINK_COOLDOWN)
	{
		ls_tell(id, print_team_default, "EX_LS_TAG", "EX_LONER_STRIKE_WAIT_A")
		return PLUGIN_HANDLED
	}
	g_LinkAsked[id] = now
	new name[32], dir[160]
	get_user_name(id, name, charsmax(name))
	formatex(dir, charsmax(dir), "%s/lslink", g_DataDir)
	if (!dir_exists(dir))
		mkdir(dir)
	if (!dir_exists(dir))
	{
		ls_tell(id, print_team_default, "EX_LS_TAG", "EX_LONER_STRIKE_THIS_SERVER_2")
		return PLUGIN_HANDLED
	}
	// the name goes last (it may hold spaces); nothing in it can start a new line
	replace_all(name, charsmax(name), "^n", " ")
	replace_all(name, charsmax(name), "^r", " ")
	new line[160]
	formatex(line, charsmax(line), "%d %d %s %s", get_systime(), get_user_userid(id), auth, name)
	new req[180]
	formatex(req, charsmax(req), "%s/requests.txt", dir)
	// kept small: the relays only look at the last half minute anyway
	if (file_exists(req) && file_size(req) > 65536)
		delete_file(req)
	write_file(req, line)
	ls_tell(id, print_team_default, "EX_LS_TAG", "EX_LONER_STRIKE_GETTING_YOUR")
	remove_task(TASK_LINK + id)
	set_task(15.0, "task_link_none", TASK_LINK + id)
	// answers come in a file: look every second for a while
	g_LinkPollUntil = get_gametime() + 20.0
	if (!task_exists(TASK_LINK_POLL))
		set_task(1.0, "task_link_poll", TASK_LINK_POLL, _, _, "b")
	return PLUGIN_HANDLED
}

public task_link_poll()
{
	new path[180]
	formatex(path, charsmax(path), "%s/lslink/answers.ini", g_DataDir)
	if (file_exists(path))
	{
		new line[96], len, uid[12], auth[40], what[8], arg[16]
		for (new i = 0; read_file(path, i, line, charsmax(line), len); i++)
		{
			trim(line)
			if (!line[0] || parse(line, uid, charsmax(uid), auth, charsmax(auth), what, charsmax(what), arg, charsmax(arg)) < 4)
				continue
			new id = link_player(uid)
			// still the same player (a userid isn't reused within a map, but a SteamID check costs nothing)
			new now_auth[40]
			if (!id)
				continue
			get_user_authid(id, now_auth, charsmax(now_auth))
			if (!equal(now_auth, auth))
				continue
			if (equal(what, "show"))
				link_show(id, arg)
			else if (equal(what, "fail"))
				link_fail(id, arg)
		}
		delete_file(path)
	}
	if (get_gametime() > g_LinkPollUntil)
		remove_task(TASK_LINK_POLL)
}

public task_link_none(taskid)
{
	new id = taskid - TASK_LINK
	if (is_user_connected(id))
		ls_tell(id, print_team_default, "EX_LS_TAG", "EX_LONER_STRIKE_THIS_SERVER_2")
}

// Every 10 s: the SteamIDs of the people here, for the supporters check (lslink/players.txt),
// and admins reloaded when the relay put supporters in users.ini (lslink/reload-admins).
public task_lslink_files()
{
	new dir[160]
	formatex(dir, charsmax(dir), "%s/lsvoice", g_DataDir)
	if (dir_exists(dir))
	{
		voice_status(dir)
		// (Play voice that can't run: the host hears of it without having to talk)
		if (!is_dedicated_server() && !equal(g_VoiceState, "starting") && is_user_alive(1))
			voice_talked(1)
	}
	formatex(dir, charsmax(dir), "%s/lslink", g_DataDir)
	if (!dir_exists(dir))
		return
	new flag[180]
	formatex(flag, charsmax(flag), "%s/reload-admins", dir)
	if (file_exists(flag))
	{
		delete_file(flag)
		server_cmd("amx_reloadadmins")
	}
	new path[180], tmp[180], auth[40]
	formatex(path, charsmax(path), "%s/players.txt", dir)
	formatex(tmp, charsmax(tmp), "%s/players.txt.new", dir)
	if (file_exists(tmp))
		delete_file(tmp)
	new f = fopen(tmp, "wt")
	if (!f)
		return
	for (new id = 1; id <= MaxClients; id++)
	{
		if (!is_user_connected(id) || is_user_bot(id) || is_user_hltv(id))
			continue
		get_user_authid(id, auth, charsmax(auth))
		if (equal(auth, "STEAM_", 6) && containi(auth, "ID_") == -1)
			fprintf(f, "%s^n", auth)
	}
	fclose(f)
	if (file_exists(path))
		delete_file(path)
	rename_file(tmp, path, 1)
}

// ---- ls-voice's requests, through data/gamemodes/lsvoice ----------------------------------
// (looked at twenty times a second, so a heard line reaches the bots within 0.05 s: on the server's frames, as
// set_task can't go below 0.1 s; one time check a frame in between)
// ls-voice (the bots' voice helper) writes one file per request, "<number>.cmd": "feed <port>"
// (where the engine sends players' voice), "ask <userid> <words>" (a line the bots answer), "heard
// <userid> <words>" or "miss <userid>" (shown to that player alone), or "state <starting|ready|
// missing|stopped>" (how voice is doing; the app writes the last two), or "talk host <1|0>" (Play voice hears the
// host talking, or not). Only these, checked here; this plugin writes status.txt (the map, then the bots' names)
// as soon as the folder is there on a new map, then every 10 s
// for it. The folder only exists when voice is on.

#define LSVOICE_EVERY 0.05
new Float:g_LsVoiceNext

public fw_lsvoice_frame()
{
	new Float:now = get_gametime()
	if (now >= g_LsVoiceNext)
	{
		g_LsVoiceNext = now + LSVOICE_EVERY
		task_lsvoice()
	}
	return FMRES_IGNORED
}

public task_lsvoice()
{
	new dir[160]
	formatex(dir, charsmax(dir), "%s/lsvoice", g_DataDir)
	if (!dir_exists(dir))
		return
	// (status.txt at once on a new map, not 10 s in: ls-voice keeps what it hears until the game answers)
	static bool:status_written
	if (!status_written)
	{
		status_written = true
		voice_status(dir)
	}
	new file[64], FileType:type, line[256], path[240]
	new h = open_dir(dir, file, charsmax(file), type)
	if (!h)
		return
	do
	{
		new len = strlen(file)
		if (len < 5 || !equal(file[len - 4], ".cmd"))
			continue
		formatex(path, charsmax(path), "%s/%s", dir, file)
		new f = fopen(path, "rt")
		line[0] = 0
		if (f)
		{
			fgets(f, line, charsmax(line))
			fclose(f)
		}
		delete_file(path)
		trim(line)
		voice_request(line)
	}
	while (next_file(h, file, charsmax(file), type))
	close_dir(h)
}

voice_request(line[])
{
	new word[8], rest[240]
	strtok2(line, word, charsmax(word), rest, charsmax(rest), ' ', TRIM_FULL)
	if (equal(word, "feed"))
	{
		new port = str_to_num(rest)
		if (port >= 0 && port <= 65535 && get_cvar_pointer("sv_ls_voice_feed"))
			set_cvar_num("sv_ls_voice_feed", port)
		g_VoiceFeedAt = get_gametime()
	}
	else if (equal(word, "heard") || equal(word, "miss"))
	{
		new uid[12], words[224]
		strtok2(rest, uid, charsmax(uid), words, charsmax(words), ' ', TRIM_FULL)
		new who = find_player("k", equal(uid, "host") ? voice_host_userid() : str_to_num(uid))
		if (who && !is_user_bot(who))
		{
			if (word[0] == 'h')
				voice_heard(who, words)
			else
				voice_missed(who)
		}
	}
	else if (equal(word, "state"))
	{
		copy(g_VoiceState, charsmax(g_VoiceState), rest)
		g_VoiceStateAt = get_gametime()
	}
	// "talk host 1|0" (Play voice hearing the host talk, always on): bots wait for him to finish
	else if (equal(word, "talk"))
	{
		new who[8], on[4]
		strtok2(rest, who, charsmax(who), on, charsmax(on), ' ', TRIM_FULL)
		if (equal(who, "host") && !is_dedicated_server())
			host_talks(str_to_num(on) != 0)
	}
	else if (equal(word, "ask"))
	{
		new uid[12], words[224]
		strtok2(rest, uid, charsmax(uid), words, charsmax(words), ' ', TRIM_FULL)
		// plain words only: nothing that could end the command or start another
		replace_all(words, charsmax(words), "^"", "")
		replace_all(words, charsmax(words), ";", " ")
		// ("host": Play voice, the host's own microphone)
		new who = equal(uid, "host") ? voice_host_userid() : str_to_num(uid)
		if (who > 0 && words[0])
			server_cmd("gm_botchat_ask %d ^"%s^" team", who, words)
	}
}

// ---- voice to the bots: shown to the one talking, and nobody else ----

// `Heard: "Reaper, go B"`
voice_heard(id, words[])
{
	g_VoiceMisses[id] = 0
	voice_plain(words)
	if (words[0] && get_pcvar_num(g_pVoiceHeard))
		client_print_color(id, print_team_default, "%L", id, "EX_VOICE_HEARD", words)
}

// The key was held and nothing came of it. Not over and over: a noisy open microphone gets it three
// times, then no more until something's heard
voice_missed(id)
{
	new Float:now = get_gametime()
	if (!get_pcvar_num(g_pVoiceHeard) || g_VoiceMisses[id] >= 3 || (g_VoiceMissAt[id] > 0.0 && now - g_VoiceMissAt[id] < 5.0))
		return
	g_VoiceMissAt[id] = now
	g_VoiceMisses[id]++
	client_print_color(id, print_team_default, "%L", id, "EX_VOICE_MISSED")
}

// Plain text to show: no control or color codes, nothing the game's chat reads as its own (% and #),
// no invisible or direction-changing letters; at most 110 bytes
voice_plain(s[])
{
	new k
	for (new i = 0; s[i] && k < 110; i++)
	{
		new c = s[i] & 0xFF
		if (c < 32 || c == 127 || c == '%' || c == '#' || c == '"')
			continue
		new c2 = s[i + 1] & 0xFF, c3 = c2 ? s[i + 2] & 0xFF : 0
		// U+0080-009F; U+200B-200F, U+2028-202E, U+2060-206F; U+FEFF
		if (c == 0xC2 && 0x80 <= c2 <= 0x9F)
		{
			i++
			continue
		}
		if ((c == 0xE2 && ((c2 == 0x80 && ((0x8B <= c3 <= 0x8F) || (0xA8 <= c3 <= 0xAE))) || (c2 == 0x81 && 0xA0 <= c3 <= 0xAF)))
			|| (c == 0xEF && c2 == 0xBB && c3 == 0xBF))
		{
			i += 2
			continue
		}
		s[k++] = s[i]
	}
	s[k] = 0
	ls_utf8_trim(s)
	trim(s)
}

// Someone talks to the bots (gm_botchat, from the engine; Play's push-to-talk key) and voice is on but
// not running: says so, once each
public voice_talked(id)
{
	if (id < 1 || id > MaxClients || !is_user_connected(id) || is_user_bot(id) || g_VoiceNoted[id] == get_user_userid(id))
		return
	new Float:now = get_gametime()
	new bool:starting = equal(g_VoiceState, "starting") && now - g_VoiceStateAt < 90.0
	new bool:down
	if (is_dedicated_server())
	{
		// (the engine still sends voice, but ls-voice, which says so every 30 s, has gone quiet)
		new feed = get_cvar_pointer("sv_ls_voice_feed")
		down = feed && get_pcvar_num(feed) > 0 && now > 90.0 && now - g_VoiceFeedAt > 75.0
	}
	else
		down = equal(g_VoiceState, "missing") || equal(g_VoiceState, "stopped")
	if (!starting && !down)
		return
	g_VoiceNoted[id] = get_user_userid(id)
	client_print_color(id, print_team_default, "%L", id, down ? "EX_VOICE_DOWN" : "EX_VOICE_STARTING")
}

// ---- Play voice (the app's microphone, playvoice.rs) -------------------------------------
// In a game hosted from Play the engine has no voice feed, so the app listens to the host's
// microphone itself (ls-voice --mic) and its lines come as "ask host <words>". With push to
// talk, the host's voice key runs "ls_ptt 1" when pressed and "ls_ptt 0" when let go (an alias
// the app writes into userconfig.cfg); that goes to lsvoice/ptt.txt for ls-voice. Only on a
// listen server, only from the host, only while the folder is there (voice on).

// the listen server's host, by userid (0: a dedicated server, or nobody in slot 1)
voice_host_userid()
{
	if (is_dedicated_server())
	{
		// (a dedicated server has no host of its own. The Career night tests' server copy, standing in for the
		// person's listen server, names the stand-in playing its host: +localinfo ls_voice_host <name>; never set
		// by the app, so a real dedicated server has no host here, as before)
		new name[32]
		get_localinfo("ls_voice_host", name, charsmax(name))
		new id = name[0] ? find_player("ah", name) : 0
		return id ? get_user_userid(id) : 0
	}
	if (!is_user_connected(1) || is_user_bot(1))
		return 0
	return get_user_userid(1)
}

public cmd_ls_overlay(id)
{
	// (not the host here: the key's alias already said it in his own console)
	if (id != 1 || is_dedicated_server())
		return PLUGIN_HANDLED
	if (file_exists(fmt("%s/lsoverlay/menu.on", g_DataDir)))
	{
		client_cmd(id, "lsmenu")
		return PLUGIN_HANDLED
	}
	new dir[160], path[180]
	formatex(dir, charsmax(dir), "%s/lsoverlay", g_DataDir)
	if (!dir_exists(dir))
		mkdir(dir)
	formatex(path, charsmax(path), "%s/toggle.cmd", dir)
	new f = fopen(path, "wt")
	if (f)
	{
		fprintf(f, "toggle^n")
		fclose(f)
	}
	return PLUGIN_HANDLED
}

public cmd_say_overlay(id)
{
	if (id != 1 || is_dedicated_server())
		return PLUGIN_CONTINUE
	return cmd_ls_overlay(id)
}

// The overlay key, said once a game to the host of a game on this computer, while the app asks for
// it (lsoverlay/hint.txt: the key's name, written for a player's first games, overlay.rs)
public task_overlay_hint()
{
	if (!is_user_connected(1) || is_user_bot(1) || is_dedicated_server())
		return
	new once[4]
	get_localinfo("ls_ovhint", once, charsmax(once))
	if (once[0])
		return
	new path[180], key[24]
	formatex(path, charsmax(path), "%s/lsoverlay/hint.txt", g_DataDir)
	new f = fopen(path, "rt")
	if (!f)
		return
	fgets(f, key, charsmax(key))
	fclose(f)
	trim(key)
	if (!key[0])
		return
	set_localinfo("ls_ovhint", "1")
	new menu = file_exists(fmt("%s/lsoverlay/menu.on", g_DataDir))
	client_print_color(1, print_team_default, "^4[%L]^1 %L", 1, "EX_LS_TAG", 1, menu ? "EX_OVERLAY_HINT_MENU" : "EX_OVERLAY_HINT", key)
}

public cmd_ls_ptt(id)
{
	if (id != 1 || is_dedicated_server())
		return PLUGIN_HANDLED
	new dir[160], path[180], tmp[180], arg[4]
	formatex(dir, charsmax(dir), "%s/lsvoice", g_DataDir)
	if (!dir_exists(dir))
		return PLUGIN_HANDLED
	read_argv(1, arg, charsmax(arg))
	if (str_to_num(arg))
		voice_talked(id)
	host_talks(str_to_num(arg) != 0)
	formatex(path, charsmax(path), "%s/ptt.txt", dir)
	formatex(tmp, charsmax(tmp), "%s/ptt.txt.new", dir)
	new f = fopen(tmp, "wt")
	if (!f)
		return PLUGIN_HANDLED
	fprintf(f, "%d^n", str_to_num(arg) ? 1 : 0)
	fclose(f)
	if (file_exists(path))
		delete_file(path)
	rename_file(tmp, path, 1)
	return PLUGIN_HANDLED
}

// The host is talking to the bots or has stopped: gm_botvoice's bots wait for him (one voice at a time)
host_talks(bool:on)
{
	if (callfunc_begin("on_host_talk", "gm_botvoice.amxx") == 1)
	{
		callfunc_push_int(on ? 1 : 0)
		callfunc_end()
	}
}

voice_status(const dir[])
{
	new path[180], tmp[180], map[64], name[32]
	formatex(path, charsmax(path), "%s/status.txt", dir)
	formatex(tmp, charsmax(tmp), "%s/status.txt.new", dir)
	new f = fopen(tmp, "wt")
	if (!f)
		return
	get_mapname(map, charsmax(map))
	fprintf(f, "map %s^n", map)
	// what the engine's voice feed is set to now (0 or none: not sending), and this plugin's channel version
	new feed = get_cvar_pointer("sv_ls_voice_feed")
	fprintf(f, "feed %d^nchannel 1^n", feed ? get_pcvar_num(feed) : -1)
	for (new id = 1; id <= MaxClients; id++)
	{
		if (is_user_connected(id) && is_user_bot(id))
		{
			get_user_name(id, name, charsmax(name))
			fprintf(f, "bot %s^n", name)
		}
	}
	fclose(f)
	if (file_exists(path))
		delete_file(path)
	rename_file(tmp, path, 1)
}

// the player a server command names by userid (0: gone)
link_player(const arg[])
{
	new uid = str_to_num(arg)
	if (uid <= 0)
		return 0
	return find_player("k", uid)
}

public srv_link_show()
{
	new arg[12], code[16]
	read_argv(1, arg, charsmax(arg))
	read_argv(2, code, charsmax(code))
	new id = link_player(arg)
	if (id)
		link_show(id, code)
	return PLUGIN_HANDLED
}

link_show(id, const code[])
{
	// XXXX-XXXX: letters, digits and the hyphen only
	if (strlen(code) != 9)
		return
	for (new i = 0; code[i]; i++)
		if (!isalnum(code[i]) && code[i] != '-')
			return
	remove_task(TASK_LINK + id)
	ls_tell(id, print_team_default, "EX_LS_TAG", "EX_LONER_STRIKE_YOUR_LINK", code, code)
	client_print(id, print_console, "%L", id, "EX_LINK_CONSOLE", code, code)
	set_hudmessage(80, 255, 80, -1.0, 0.3, 0, 0.0, 12.0, 0.2, 0.5, -1)
	feel_ask("feel_host_line")
	show_hudmessage(id, "%L", id, "EX_LINK_CODE_IN_THE", code, code)
}

public srv_link_fail()
{
	new arg[12], why[16]
	read_argv(1, arg, charsmax(arg))
	read_argv(2, why, charsmax(why))
	new id = link_player(arg)
	if (id)
		link_fail(id, why)
	return PLUGIN_HANDLED
}

link_fail(id, const why[])
{
	remove_task(TASK_LINK + id)
	if (equal(why, "away"))
		ls_tell(id, print_team_default, "EX_LS_TAG", "EX_LONER_STRIKE_THE_LIST")
	else if (equal(why, "limit"))
		ls_tell(id, print_team_default, "EX_LS_TAG", "EX_LONER_STRIKE_TOO_MANY")
	else if (equal(why, "unclaimed"))
		ls_tell(id, print_team_default, "EX_LS_TAG", "EX_LONER_STRIKE_THIS_SERVER_3")
	else if (equal(why, "steamid"))
		ls_tell(id, print_team_default, "EX_LS_TAG", "EX_LONER_STRIKE_YOUR_STEAMID")
	else
		ls_tell(id, print_team_default, "EX_LS_TAG", "EX_LONER_STRIKE_COULDN_T")
}

public client_infochanged(id)
{
	if (g_In[id])
		get_user_info(id, "name", g_Name[id], charsmax(g_Name[]))
}

// Someone left (or was kicked). Bots also come through here at every map change,
// so with gm_joins_skipbots 0 each bot "leaves" as the map ends.
public fw_disconnect(id)
{
	if (id < 1 || id > MaxClients || !g_In[id])
		return FMRES_IGNORED
	g_In[id] = false
	left(id)
	vote_left(id)
	check_empty(id)
	return FMRES_IGNORED
}

public fw_spawn_post(id)
{
	if (watched(id))
		g_Spawned[id] = get_gametime()
}

// Any key, movement or mouse look counts as being there
public fw_cmdstart(id, uc)
{
	if (id < 1 || id > MaxClients || !g_Watch[id])
		return FMRES_IGNORED
	new Float:look[3], Float:now = get_gametime()
	get_uc(uc, UC_ViewAngles, look)
	new bool:looked = floatabs(look[0] - g_Look[id][0]) > 0.5 || floatabs(look[1] - g_Look[id][1]) > 0.5
	g_Look[id] = look
	// a spawn turns the view by itself
	if (looked && now - g_Spawned[id] < 1.5)
		looked = false
	new Float:fwd, Float:side
	get_uc(uc, UC_ForwardMove, fwd)
	get_uc(uc, UC_SideMove, side)
	if (looked || get_uc(uc, UC_Buttons) || fwd != 0.0 || side != 0.0)
		g_Active[id] = now
	return FMRES_IGNORED
}

kick(id, const reason[])
{
	server_cmd("kick #%d ^"%s^"", get_user_userid(id), reason)
}

to_spec(id, kick_after)
{
	if (is_user_alive(id))
		user_kill(id, 1)              // 1: no frag lost
	engclient_cmd(id, "jointeam", "6")
	if (cs_get_user_team(id) != CS_TEAM_SPECTATOR)   // spectators not allowed: do it anyway
		cs_set_user_team(id, CS_TEAM_SPECTATOR)
	g_Moved[id] = true
	g_Idle[id] = 0
	g_Away[id] = 0
	g_Warned[id] = false
	new name[32]
	get_user_name(id, name, charsmax(name))
	client_print_color(0, print_team_grey, "^4[%L]^1 %L", LANG_PLAYER, "EX_TAG", LANG_PLAYER, "EX_WAS_MOVED_TO_SPECTATOR", name)
	if (kick_after > 0)
		client_print_color(id, print_team_default, "^4[%L]^1 %L", id, "EX_TAG", id, "EX_PICK_A_TEAM_WITHIN", kick_after)
}

public task_afk()
{
	if (g_Career || !get_pcvar_num(g_pAfk))
		return
	// a match (gm_scrim) is on: players wait in warmup on purpose, and spectator would undo their ready
	if (get_cvar_num("gm_scrim_phase"))
		return
	new spec = clamp(get_pcvar_num(g_pAfkSpec), 30, 3600)
	new kick_after = get_pcvar_num(g_pAfkKick)
	if (kick_after > 0)
		kick_after = clamp(kick_after, 30, 3600)
	new Float:now = get_gametime()
	for (new id = 1; id <= MaxClients; id++)
	{
		if (!watched(id))
			continue
		if (get_user_flags(id) & ADMIN_IMMUNITY)
		{
			g_Idle[id] = 0
			g_Away[id] = 0
			continue
		}
		new CsTeams:team = cs_get_user_team(id)
		new bool:active = now - g_Active[id] < float(AFK_STEP) + 0.5
		if (team == CS_TEAM_T || team == CS_TEAM_CT)
		{
			g_Moved[id] = false
			g_Away[id] = 0
			if (active)
			{
				g_Idle[id] = 0
				g_Warned[id] = false
				continue
			}
			if (!is_user_alive(id))       // waiting to respawn isn't being away
				continue
			g_Idle[id] += AFK_STEP
			if (g_Idle[id] >= spec)
				to_spec(id, kick_after)
			else if (!g_Warned[id] && g_Idle[id] + 15 >= spec)
			{
				g_Warned[id] = true
				client_print_color(id, print_team_red, "^4[%L]^1 %L", id, "EX_TAG", id, "EX_ARE_YOU_THERE_MOVE", spec - g_Idle[id])
			}
		}
		else if (kick_after > 0 && (g_Moved[id] || team == CS_TEAM_UNASSIGNED))
		{
			g_Away[id] += AFK_STEP
			new limit = g_Moved[id] ? kick_after : spec + kick_after
			if (g_Away[id] >= limit)
				kick(id, fmt("%L", id, "EX_KICK_AFK"))
			else if (!g_Warned[id] && g_Away[id] + 20 >= limit)
			{
				g_Warned[id] = true
				client_print_color(id, print_team_red, "^4[%L]^1 %L", id, "EX_TAG", id, "EX_PICK_A_TEAM_OR", limit - g_Away[id])
			}
		}
		else
			g_Away[id] = 0
	}
}

public task_ping()
{
	if (g_Career || !get_pcvar_num(g_pPing))
		return
	// everyone's ping jumps while a map loads
	if (get_gametime() < 60.0)
		return
	new limit = clamp(get_pcvar_num(g_pPingMax), 50, 1000)
	new checks = clamp(get_pcvar_num(g_pPingChecks), 2, 20)
	new Float:now = get_gametime()
	for (new id = 1; id <= MaxClients; id++)
	{
		if (!watched(id))
			continue
		if ((get_user_flags(id) & (ADMIN_IMMUNITY | ADMIN_KICK)) || now - g_Joined[id] < 45.0)
		{
			g_PingN[id] = 0
			g_Strikes[id] = 0
			continue
		}
		new ping, loss
		get_user_ping(id, ping, loss)
		g_Pings[id][g_PingN[id] % PING_SAMPLES] = ping
		g_PingN[id]++
		if (g_PingN[id] < PING_SAMPLES)
			continue
		new sum
		for (new i = 0; i < PING_SAMPLES; i++)
			sum += g_Pings[id][i]
		new avg = sum / PING_SAMPLES
		if (avg <= limit)
		{
			g_Strikes[id] = 0
			continue
		}
		if (++g_Strikes[id] >= checks)
		{
			new reason[96]
			formatex(reason, charsmax(reason), "%L", id, "EX_KICK_PING", avg, limit)
			kick(id, reason)
		}
		else
			client_print_color(id, print_team_red, "^4[%L]^1 %L", id, "EX_TAG", id, "EX_YOUR_PING_IS_HIGH", avg, limit, g_Strikes[id], checks - 1)
	}
}

// ---------------------------------------------------------------------------
// Fast downloads
// ---------------------------------------------------------------------------

apply_fastdl()
{
	new url[128], was[4]
	get_pcvar_string(g_pFastdl, url, charsmax(url))
	get_localinfo("gm_fastdl", was, charsmax(was))
	if (url[0])
	{
		set_cvar_string("sv_downloadurl", url)
		// players may download at all (a server.cfg that turned it off would leave the
		// address unused)
		set_cvar_num("sv_allowdownload", 1)
		set_localinfo("gm_fastdl", "1")
	}
	else if (was[0] == '1')
	{
		// only clear what we set: a URL from server.cfg stays
		set_cvar_string("sv_downloadurl", "")
		set_localinfo("gm_fastdl", "")
	}
	// With fast downloads (ours, or a URL from server.cfg) players get files over HTTP, so the
	// engine's own file requests (dlfile) are turned off: nothing in the game folder can be
	// fetched that way (ReHLDS's sv_allow_dlfile). Back on once the address is gone.
	new dl = get_cvar_pointer("sv_allow_dlfile")
	if (dl)
	{
		new now[128], off[4]
		get_cvar_string("sv_downloadurl", now, charsmax(now))
		get_localinfo("gm_nodlfile", off, charsmax(off))
		if (now[0])
		{
			set_pcvar_num(dl, 0)
			set_localinfo("gm_nodlfile", "1")
		}
		else if (off[0] == '1')
		{
			set_pcvar_num(dl, 1)
			set_localinfo("gm_nodlfile", "")
		}
	}
}

// ---------------------------------------------------------------------------
// Join and leave messages
// ---------------------------------------------------------------------------

// Who's on the server, by userid, kept over map changes (",12,15,")
bool:was_here(uid)
{
	new list[320]
	get_localinfo("gm_here", list, charsmax(list))
	return contain(list, fmt(",%d,", uid)) >= 0
}

set_here(uid, bool:on)
{
	new list[320], key[16]
	get_localinfo("gm_here", list, charsmax(list))
	formatex(key, charsmax(key), ",%d,", uid)
	replace_string(list, charsmax(list), key, ",")
	// a fresh server, or a list too long for localinfo (the engine refuses 127+ characters)
	if (!list[0] || strlen(list) > 110)
		copy(list, charsmax(list), ",")
	if (on)
		add(list, charsmax(list), key[1])
	set_localinfo("gm_here", list)
}

// No country for this computer and the local network (or playit.gg, which arrives as local)
bool:lan_ip(const ip[])
{
	if (!ip[0] || equal(ip, "loopback") || equal(ip, "127.", 4) || equal(ip, "10.", 3) || equal(ip, "192.168.", 8) || equal(ip, "169.254.", 8))
		return true
	if (equal(ip, "172.", 4))
	{
		new second = str_to_num(ip[4])
		return second >= 16 && second <= 31
	}
	return false
}

bool:show_joins(id)
{
	if (g_Career || !get_pcvar_num(g_pJoins) || is_user_hltv(id))
		return false
	return !(is_user_bot(id) && get_pcvar_num(g_pJoinsSkipBots))
}

joined(id)
{
	if (is_user_hltv(id))
		return
	new uid = get_user_userid(id)
	if (was_here(uid))          // back after a map change
		return
	// bots get a new userid every map, so they're never "back"
	if (!is_user_bot(id))
		set_here(uid, true)
	if (!show_joins(id))
		return
	new name[32], ip[24], country[48]
	get_user_name(id, name, charsmax(name))
	if (g_Geo && !is_user_bot(id) && get_pcvar_num(g_pJoinsCountry))
	{
		get_user_ip(id, ip, charsmax(ip), 1)
		if (!lan_ip(ip) && geoip_country_ex(ip, country, charsmax(country)) <= 0)
			country[0] = 0
	}
	if (country[0])
		client_print_color(0, print_team_grey, "^4[%L]^1 %L", LANG_PLAYER, "EX_TAG", LANG_PLAYER, "EX_JOINED", name, country)
	else
		client_print_color(0, print_team_grey, "^4[%L]^1 %L", LANG_PLAYER, "EX_TAG", LANG_PLAYER, "EX_JOINED_2", name)
}

// from what was kept at join: the player is on the way out
left(id)
{
	set_here(g_Uid[id], false)
	if (g_Career || !get_pcvar_num(g_pJoins) || (g_Bot[id] && get_pcvar_num(g_pJoinsSkipBots)))
		return
	client_print_color(0, print_team_grey, "^4[%L]^1 %L", LANG_PLAYER, "EX_TAG", LANG_PLAYER, "EX_LEFT", g_Name[id])
}

// ---------------------------------------------------------------------------
// Vote kick and vote ban
// ---------------------------------------------------------------------------

public cmd_votekick(id)
{
	vote_menu(id, false)
	return PLUGIN_CONTINUE
}

public cmd_voteban(id)
{
	vote_menu(id, true)
	return PLUGIN_CONTINUE
}

bool:is_host(id)
{
	return id == 1 && !is_dedicated_server()
}

bool:can_target(id, bool:ban, starter)
{
	if (id == starter || !is_user_connected(id) || is_user_hltv(id) || is_host(id))
		return false
	if (get_user_flags(id) & ADMIN_IMMUNITY)
		return false
	if (is_user_bot(id))
		return !ban && get_pcvar_num(g_pVoteBots) != 0
	return true
}

// Whether `id` may start a vote now; tells them why not
bool:may_start(id, bool:ban)
{
	if (g_Career || !is_user_connected(id) || is_user_bot(id) || is_user_hltv(id))
		return false
	if (!get_pcvar_num(ban ? g_pVoteBan : g_pVoteKick))
	{
		client_print_color(id, print_team_default, "^4[%L]^1 %L", id, "EX_TAG", id, ban ? "EX_VOTE_BAN_OFF" : "EX_VOTE_KICK_OFF")
		return false
	}
	if (g_VoteMenu != -1)
	{
		client_print_color(id, print_team_default, "^4[%L]^1 %L", id, "EX_TAG", id, "EX_A_VOTE_IS_GOING")
		return false
	}
	new need = clamp(get_pcvar_num(g_pVoteMin), 2, 32)
	if (humans() < need)
	{
		client_print_color(id, print_team_default, "^4[%L]^1 %L", id, "EX_TAG", id, ls_pkey(id, ban ? "EX_VOTE_BAN_NEEDS" : "EX_VOTE_KICK_NEEDS", need), need)
		return false
	}
	new wait = floatround(g_VoteEnded + clamp(get_pcvar_num(g_pVoteCool), 0, 60) * 60.0 - get_gametime(), floatround_ceil)
	if (g_VoteEnded > 0.0 && wait > 0)
	{
		client_print_color(id, print_team_default, "^4[%L]^1 %L", id, "EX_TAG", id, "EX_THE_NEXT_VOTE_CAN", wait / 60, wait % 60)
		return false
	}
	return true
}

vote_menu(id, bool:ban)
{
	if (!may_start(id, ban))
		return
	new menu = menu_create(fmt("%L", id, ban ? "EX_VOTE_BAN_WHO" : "EX_VOTE_KICK_WHO"), "pick_handler")
	new name[32], info[16], n
	for (new i = 1; i <= MaxClients; i++)
	{
		if (!can_target(i, ban, id))
			continue
		get_user_name(i, name, charsmax(name))
		formatex(info, charsmax(info), "%d %d", ban, get_user_userid(i))
		menu_additem(menu, name, info)
		n++
	}
	if (!n)
	{
		menu_destroy(menu)
		client_print_color(id, print_team_default, "^4[%L]^1 %L", id, "EX_TAG", id, ban ? "EX_NOBODY_BAN" : "EX_NOBODY_KICK")
		return
	}
	menu_display(id, menu)
}

by_userid(uid)
{
	for (new i = 1; i <= MaxClients; i++)
		if (is_user_connected(i) && get_user_userid(i) == uid)
			return i
	return 0
}

public pick_handler(id, menu, item)
{
	if (item < 0)
	{
		menu_destroy(menu)
		return PLUGIN_HANDLED
	}
	new info[16], access, cb, a[4], b[12]
	menu_item_getinfo(menu, item, access, info, charsmax(info), _, _, cb)
	menu_destroy(menu)
	parse(info, a, charsmax(a), b, charsmax(b))
	new bool:ban = str_to_num(a) != 0
	new target = by_userid(str_to_num(b))
	// everything again: time passed while the menu was open
	if (!may_start(id, ban))
		return PLUGIN_HANDLED
	if (!target || !can_target(target, ban, id))
	{
		client_print_color(id, print_team_default, "^4[%L]^1 %L", id, "EX_TAG", id, "EX_THAT_PLAYER_CAN_T")
		return PLUGIN_HANDLED
	}
	start_vote(id, target, ban)
	return PLUGIN_HANDLED
}

start_vote(starter, target, bool:ban)
{
	g_VoteBan = ban
	g_VoteUid = get_user_userid(target)
	get_user_name(target, g_VoteName, charsmax(g_VoteName))
	get_user_authid(target, g_VoteAuth, charsmax(g_VoteAuth))
	get_user_ip(target, g_VoteIp, charsmax(g_VoteIp), 1)
	g_VoteYes = 0
	g_VoteNo = 0
	g_VoteVoters = 0

	new title[96]
	if (ban)
		formatex(title, charsmax(title), "\yBan %s for %d minutes?", g_VoteName, clamp(get_pcvar_num(g_pVoteBanTime), 1, 10080))
	else
		formatex(title, charsmax(title), "\yKick %s?", g_VoteName)
	// (g_VoteMenu: the vote going on; each voter gets their own copy in their language)
	g_VoteMenu = menu_create(title, "vote_handler")
	menu_additem(g_VoteMenu, "Yes")
	menu_additem(g_VoteMenu, "No")
	menu_setprop(g_VoteMenu, MPROP_EXIT, MEXIT_NEVER)

	new name[32]
	get_user_name(starter, name, charsmax(name))
	client_print_color(0, print_team_grey, "^4[%L]^1 %L", LANG_PLAYER, "EX_TAG", LANG_PLAYER, ban ? "EX_VOTE_BAN_STARTED" : "EX_VOTE_KICK_STARTED", name, g_VoteName)
	for (new i = 1; i <= MaxClients; i++)
	{
		g_Voted[i] = 0
		g_CanVote[i] = i != target && is_user_connected(i) && !is_user_bot(i) && !is_user_hltv(i)
		if (!g_CanVote[i])
			continue
		g_VoteVoters++
		if (i == starter)
		{
			g_Voted[i] = 1
			g_VoteYes++
		}
		else
		{
			new m
			if (ban)
				m = menu_create(fmt("%L", i, "EX_VOTE_BAN_TITLE", g_VoteName, clamp(get_pcvar_num(g_pVoteBanTime), 1, 10080)), "vote_handler")
			else
				m = menu_create(fmt("%L", i, "EX_VOTE_KICK_TITLE", g_VoteName), "vote_handler")
			menu_additem(m, fmt("%L", i, "EX_YES"))
			menu_additem(m, fmt("%L", i, "EX_NO"))
			menu_setprop(m, MPROP_EXIT, MEXIT_NEVER)
			g_VoteMenuOf[i] = m
			menu_display(i, m, 0, VOTE_TIME)
		}
	}
	set_task(VOTE_TIME + 1.0, "task_vote_end", TASK_VOTE)
	// a couple of bots say what they think: a bot being voted on gets more yeses
	if (get_cvar_num("gm_botvotes") && LibraryExists("gm_botchat", LibType_Library))
		for (new i = 1; i <= MaxClients; i++)
			if (i != target && is_user_connected(i) && is_user_bot(i) && random(100) < 25)
				set_task(random_float(2.0, 10.0), "task_bot_vote_say", 30000 + i * 64 + target)
	if (g_VoteYes + g_VoteNo >= g_VoteVoters)
		end_vote()
}

public task_bot_vote_say(code)
{
	code -= 30000
	new id = code / 64, target = code % 64
	if (g_VoteMenu == -1 || !is_user_connected(id) || !is_user_connected(target))
		return
	new bool:yes = random(100) < (is_user_bot(target) ? 55 : 20)
	botchat_say(id, yes ? "votekick_yes" : "votekick_no", target, 0.9)
}

public vote_handler(id, menu, item)
{
	if ((menu != g_VoteMenu && menu != g_VoteMenuOf[id]) || item < 0 || id < 1 || id > MaxClients || !g_CanVote[id] || g_Voted[id])
		return PLUGIN_HANDLED
	g_Voted[id] = item == 0 ? 1 : 2
	if (item == 0)
		g_VoteYes++
	else
		g_VoteNo++
	if (g_VoteYes + g_VoteNo >= g_VoteVoters)
		end_vote()
	return PLUGIN_HANDLED
}

// A voter left: they no longer count. The target left: a kick vote is over.
vote_left(id)
{
	if (g_VoteMenu == -1)
		return
	if (g_Uid[id] == g_VoteUid && !g_VoteBan)
	{
		close_vote()
		client_print_color(0, print_team_grey, "^4[%L]^1 %L", LANG_PLAYER, "EX_TAG", LANG_PLAYER, "EX_LEFT_SO_THE_VOTE", g_VoteName)
		return
	}
	if (g_CanVote[id])
	{
		g_CanVote[id] = false
		g_VoteVoters--
		// their vote goes with them
		if (g_Voted[id] == 1)
			g_VoteYes--
		else if (g_Voted[id] == 2)
			g_VoteNo--
		g_Voted[id] = 0
		if (g_VoteVoters <= 0 || g_VoteYes + g_VoteNo >= g_VoteVoters)
			end_vote()
	}
}

close_vote()
{
	if (g_VoteMenu == -1)
		return
	new menu = g_VoteMenu
	g_VoteMenu = -1
	remove_task(TASK_VOTE)
	g_VoteEnded = get_gametime()
	for (new i = 1; i <= MaxClients; i++)
	{
		new old, open
		if (is_user_connected(i) && player_menu_info(i, old, open) && (open == menu || (open != -1 && open == g_VoteMenuOf[i])))
			menu_cancel(i)
		if (g_VoteMenuOf[i] != -1)
		{
			menu_destroy(g_VoteMenuOf[i])
			g_VoteMenuOf[i] = -1
		}
	}
	menu_destroy(menu)
}

public task_vote_end()
{
	end_vote()
}

bool:steam_id(const auth[])
{
	if (!equal(auth, "STEAM_", 6) || equal(auth, "STEAM_ID", 8))
		return false
	for (new i = 0; auth[i]; i++)
		if (!isdigit(auth[i]) && !(auth[i] >= 'A' && auth[i] <= 'Z') && auth[i] != '_' && auth[i] != ':')
			return false
	return true
}

bool:plain_ip(const ip[])
{
	for (new i = 0; ip[i]; i++)
		if (!isdigit(ip[i]) && ip[i] != '.')
			return false
	return ip[0] != 0
}

end_vote()
{
	if (g_VoteMenu == -1)
		return
	close_vote()
	new pct = clamp(get_pcvar_num(g_pVotePct), 30, 100)
	new voters = max(g_VoteVoters, 1)
	new need = (pct * voters + 99) / 100
	if (g_VoteYes < need)
	{
		client_print_color(0, print_team_grey, "^4[%L]^1 %L", LANG_PLAYER, "EX_TAG", LANG_PLAYER, "EX_THE_VOTE_FAILED_OF", g_VoteYes, voters, need, g_VoteName)
		return
	}
	new target = by_userid(g_VoteUid)
	if (g_VoteBan)
	{
		new minutes = clamp(get_pcvar_num(g_pVoteBanTime), 1, 10080)
		// a player through playit.gg or on this computer shares the local address: kick only
		if (steam_id(g_VoteAuth))
			server_cmd("banid %d %s", minutes, g_VoteAuth)
		else if (plain_ip(g_VoteIp) && !equal(g_VoteIp, "127.", 4))
			server_cmd("addip %d %s", minutes, g_VoteIp)
		if (target)
			kick(target, fmt("%L", target, "EX_KICK_BANNED", minutes))
		client_print_color(0, print_team_grey, "^4[%L]^1 %L", LANG_PLAYER, "EX_TAG", LANG_PLAYER, "EX_THE_VOTE_PASSED_OF", g_VoteYes, voters, g_VoteName, minutes)
		return
	}
	if (!target)
	{
		client_print_color(0, print_team_grey, "^4[%L]^1 %L", LANG_PLAYER, "EX_TAG", LANG_PLAYER, "EX_THE_VOTE_PASSED_BUT", g_VoteName)
		return
	}
	if (is_user_bot(target))
	{
		// one bot fewer, instead of the game adding a new one
		new quota = get_cvar_pointer("bot_quota")
		if (quota && get_pcvar_num(quota) > 0)
			set_pcvar_num(quota, get_pcvar_num(quota) - 1)
	}
	kick(target, fmt("%L", target, "EX_KICK_VOTED"))
	client_print_color(0, print_team_grey, "^4[%L]^1 %L", LANG_PLAYER, "EX_TAG", LANG_PLAYER, "EX_THE_VOTE_PASSED_OF_2", g_VoteYes, voters, g_VoteName)
}

// ---------------------------------------------------------------------------
// Empty server: back to a default map (and mode)
// ---------------------------------------------------------------------------

// true when there's nothing to go back to, or the server is there already
bool:at_default()
{
	new map[32], cur[32], mode[32], now[32]
	get_pcvar_string(g_pEmptyMap, map, charsmax(map))
	if (!plain_name(map) || !is_map_valid(map))
		return true
	get_mapname(cur, charsmax(cur))
	if (!equali(map, cur))
		return false
	get_pcvar_string(g_pEmptyMode, mode, charsmax(mode))
	if (!mode[0] || is_plugin_loaded("gamemodes.amxx", true) == -1)
		return true
	read_line(fmt("%s/current.txt", g_DataDir), now, charsmax(now))
	return equali(mode, now) != 0
}

// `leaving`: a player on their way out (still counted as connected)
check_empty(leaving)
{
	remove_task(TASK_EMPTY)
	new minutes = get_pcvar_num(g_pEmpty)
	if (g_Career || minutes <= 0 || humans(leaving) > 0 || at_default())
		return
	set_task(clamp(minutes, 1, 120) * 60.0, "task_empty", TASK_EMPTY)
}

public task_empty()
{
	if (g_Career || get_pcvar_num(g_pEmpty) <= 0 || humans() > 0 || at_default())
		return
	// someone still loading in counts too: try again later
	for (new i = 1; i <= MaxClients; i++)
	{
		if (is_user_connecting(i) && !is_user_bot(i) && !is_user_hltv(i))
		{
			set_task(60.0, "task_empty", TASK_EMPTY)
			return
		}
	}
	new map[32], mode[32]
	get_pcvar_string(g_pEmptyMap, map, charsmax(map))
	get_pcvar_string(g_pEmptyMode, mode, charsmax(mode))
	new bool:menu = is_plugin_loaded("gamemodes.amxx", true) != -1
	server_print("[extras] nobody is playing: back to %s", map)
	if (menu && mode[0] && plain_name(mode))
		server_cmd("gm_mode %s %s", mode, map)
	else if (menu)
		server_cmd("gm_map %s", map)
	else
		engine_changelevel(map)
}

// ---------------------------------------------------------------------------
// Daily restart warning (sent by the app)
// ---------------------------------------------------------------------------

public srv_warn()
{
	new arg[8]
	read_argv(1, arg, charsmax(arg))
	new minutes = str_to_num(arg)
	new key[48]
	// (a Career night's top lines make room first: ls_hudplan.inc)
	feel_ask("feel_host_line")
	set_hudmessage(255, 220, 80, -1.0, 0.3, 0, 0.0, 8.0, 0.3, 0.5, -1)
	for (new p = 1; p <= MaxClients; p++)	// (per person: the count's plural form is per language)
	{
		if (!is_user_connected(p) || is_user_bot(p))
			continue
		if (minutes <= 0)
			copy(key, charsmax(key), "EX_RESTART_NOW")
		else
			copy(key, charsmax(key), ls_pkey(p, "EX_RESTART_IN", minutes))
		show_hudmessage(p, "%L", p, key, minutes)
		client_print_color(p, print_team_red, "^4[%L]^1 ^3%L", p, "EX_TAG", p, key, minutes)
	}
	return PLUGIN_HANDLED
}

// ---------------------------------------------------------------------------
// The host's own words for chat commands
// ---------------------------------------------------------------------------

#define CW_WORD 32               // bytes of a word, with the end
#define CW_SAY  1
#define CW_TEAM 2

new Trie:g_CwTo                  // word -> command ("guns" -> "weapons")
new Trie:g_CwFirst               // command -> its first word in use
new Trie:g_CwTaken               // words loaded plugins answer themselves
new Trie:g_CwSay                 // "say /x" registrations: CW_SAY and CW_TEAM
new g_CwTime = -1, g_CwSize = -1, Float:g_CwNext
new bool:g_CwBusy

// Every plugin's "client_command" comes before every registered command, so this one place
// sees a line first. amxclient_cmd then runs the same player's line again with the real
// command in it, through all plugins and on to the game, as if they'd typed that: on the
// server, so nothing is sent to the player. The first line stops here (nothing hears both).
public client_command(id)
{
	if (g_CwBusy)
		return PLUGIN_CONTINUE
	new cmd[12]
	read_argv(0, cmd, charsmax(cmd))
	new bool:team = bool:equali(cmd, "say_team")
	if (!team && !equali(cmd, "say"))
		return PLUGIN_CONTINUE
	new text[192]
	read_args(text, charsmax(text))
	remove_quotes(text)
	trim(text)
	if ((text[0] != '/' && text[0] != '!') || !is_user_connected(id) || !cw_load())
		return PLUGIN_CONTINUE
	new word[CW_WORD + 8], to[CW_WORD], len = 0
	while (text[len + 1] && text[len + 1] != ' ' && len < charsmax(word))
	{
		word[len] = text[len + 1]
		len++
	}
	if (!cw_clean(word) || !TrieGetString(g_CwTo, word, to, charsmax(to)))
		return PLUGIN_CONTINUE
	new line[128], bits
	formatex(line, charsmax(line), "/%s%s", to, text[len + 1])
	ls_utf8_trim(line)
	// a command a plugin only has in all chat works in team chat too
	TrieGetCell(g_CwSay, to, bits)
	g_CwBusy = true
	amxclient_cmd(id, (team && bits == CW_SAY) ? "say" : cmd, line)
	g_CwBusy = false
	return PLUGIN_HANDLED
}

// A word as it's kept: lowercase, no / or ! before it; letters (any alphabet, UTF-8), digits
// and _ only. False: not a word.
bool:cw_clean(word[])
{
	trim(word)
	if (word[0] == '/' || word[0] == '!')
		copy(word, strlen(word), word[1])
	mb_strtolower(word)
	new i
	for (i = 0; word[i]; i++)
	{
		new c = word[i] & 0xFF
		if (i >= CW_WORD - 1 || !(c >= 0x80 || c == '_' || ('0' <= c <= '9') || ('a' <= c <= 'z')))
			return false
	}
	return i > 0
}

// The words, read again when the file changed (looked at every 2 seconds at most). True when
// there are any. Not in a map's first seconds, while plugins are still registering theirs.
bool:cw_load()
{
	new Float:now = get_gametime()
	if (now >= 3.0 && now >= g_CwNext)
	{
		g_CwNext = now + 2.0
		new path[160]
		formatex(path, charsmax(path), "%s/chatwords.ini", g_DataDir)
		new t = file_exists(path) ? GetFileTime(path, FileTime_LastChange) : -1
		new size = t == -1 ? -1 : filesize(path)
		if (t != g_CwTime || size != g_CwSize)
		{
			g_CwTime = t
			g_CwSize = size
			cw_read(path)
		}
	}
	return g_CwTo && TrieGetSize(g_CwTo) > 0
}

cw_empty()
{
	if (!g_CwTo)
	{
		g_CwTo = TrieCreate()
		g_CwFirst = TrieCreate()
	}
	TrieClear(g_CwTo)
	TrieClear(g_CwFirst)
	if (!g_CwTaken)
		cw_find_taken()
}

cw_read(const path[])
{
	cw_empty()
	new f = fopen(path, "rt")
	if (!f)
		return
	new line[256]
	while (fgets(f, line, charsmax(line)))
		cw_line(line)
	fclose(f)
}

// "weapons = guns, buy"
cw_line(line[])
{
	if ((line[0] & 0xFF) == 0xEF && (line[1] & 0xFF) == 0xBB)
		copy(line, strlen(line), line[3])
	trim(line)
	if (line[0] == ';' || line[0] == '#')
		return
	new cmd[64], rest[256], word[64]
	if (strtok2(line, cmd, charsmax(cmd), rest, charsmax(rest), '=', TRIM_FULL) == -1 || !cw_clean(cmd))
		return
	while (rest[0])
	{
		strtok2(rest, word, charsmax(word), rest, charsmax(rest), ',', TRIM_FULL)
		if (!cw_clean(word) || equal(word, cmd) || TrieKeyExists(g_CwTaken, word) || TrieKeyExists(g_CwTo, word))
			continue
		TrieSetString(g_CwTo, word, cmd)
		TrieSetString(g_CwFirst, cmd, word, false)
	}
}

// Which words loaded plugins answer themselves: configs/gamemodes/chatcmds.ini (the plugins
// that read all chat), and every registered "say /word". A Game Mode Studio mode reads all
// chat too, so it registers "ls_chatword /word" for each of its Chat Command nodes.
cw_find_taken()
{
	g_CwTaken = TrieCreate()
	g_CwSay = TrieCreate()
	new line[256], word[64], rest[256]
	get_configsdir(line, charsmax(line))
	add(line, charsmax(line), "/gamemodes/chatcmds.ini")
	new f = fopen(line, "rt")
	if (f)
	{
		new bool:on = false
		while (fgets(f, line, charsmax(line)))
		{
			trim(line)
			if (line[0] == ';')
				continue
			if (line[0] == '[')
			{
				copyc(word, charsmax(word), line[1], line[1] == '*' ? ']' : ' ')
				on = word[0] == '*' || is_plugin_loaded(word, true) != -1
				continue
			}
			copy(rest, charsmax(rest), line)
			while (on && rest[0])
			{
				strtok2(rest, word, charsmax(word), rest, charsmax(rest), ' ', TRIM_FULL)
				if (word[0])
					TrieSetCell(g_CwTaken, word, 1)
			}
		}
		fclose(f)
	}
	// command ids go down from -1, hidden commands included: ours, the newest, is the last
	new last = register_clcmd("ls_chatwords", "cmd_chatwords_none"), flags, bits
	for (new i = -1; i >= last; i--)
	{
		if (!get_clcmd(i, line, charsmax(line), flags, rest, charsmax(rest), -1))
			continue
		strtok2(line, word, charsmax(word), rest, charsmax(rest), ' ', TRIM_FULL)
		new bit = equali(word, "say") ? CW_SAY : equali(word, "say_team") ? CW_TEAM : 0
		if ((!bit && !equali(word, "ls_chatword")) || (rest[0] != '/' && rest[0] != '!'))
			continue
		copy(word, charsmax(word), rest[1])
		if (!cw_clean(word))
			continue
		TrieSetCell(g_CwTaken, word, 1)
		bits = 0
		TrieGetCell(g_CwSay, word, bits)
		TrieSetCell(g_CwSay, word, bits | bit)
	}
}

public cmd_chatwords_none(id)
{
	return PLUGIN_HANDLED
}

// Called by the other plugins (ls_lang.inc's ls_chat_words): "/weapons" in a text becomes the
// host's first word for it.
public chatwords_fill(text[], size)
{
	if (cw_load())
		cw_fill(text, size)
}

bool:cw_ascii(c)
{
	return c == '_' || ('0' <= c <= '9') || ('a' <= c <= 'z') || ('A' <= c <= 'Z')
}

cw_fill(text[], size)
{
	static out[1600]
	new key[CW_WORD], word[CW_WORD], o = 0, i = 0
	while (text[i] && o < charsmax(out))
	{
		// (not inside a word, an address, "</td>" or "and/or")
		if (text[i] == '/' && (!i || (!cw_ascii(text[i - 1]) && text[i - 1] != '<' && text[i - 1] != '/' && text[i - 1] != ':')))
		{
			new j = i + 1, k = 0
			while (k < charsmax(key) && cw_ascii(text[j]))
				key[k++] = tolower(text[j++])
			key[k] = 0
			if (k && !cw_ascii(text[j]) && TrieGetString(g_CwFirst, key, word, charsmax(word)))
			{
				out[o++] = '/'
				o += copy(out[o], charsmax(out) - o, word)
				i = j
				continue
			}
		}
		out[o++] = text[i++]
	}
	out[o] = 0
	copy(text, size - 1, out)
	ls_utf8_trim(text)
}

public srv_chatwords()
{
	g_CwNext = 0.0
	if (!cw_load())
	{
		server_print("[chatwords] none")
		return PLUGIN_HANDLED
	}
	new word[CW_WORD], to[CW_WORD], TrieIter:it = TrieIterCreate(g_CwTo)
	for (; !TrieIterEnded(it); TrieIterNext(it))
	{
		TrieIterGetKey(it, word, charsmax(word))
		TrieIterGetString(it, to, charsmax(to))
		server_print("[chatwords] /%s runs /%s", word, to)
	}
	TrieIterDestroy(it)
	return PLUGIN_HANDLED
}

public srv_chatwords_selftest()
{
	static const LINES[][] = { "; a comment", "  Weapons = Guns , /arms,rtv, bad word, guns", "class=arms,!pick", "no equals", "=x", "shop = ^"a;quit^", оружие" }
	// {word, the command it runs ("" none)}
	static const WANT[][] = { "guns", "weapons", "arms", "weapons", "rtv", "", "bad", "", "bad word", "", "pick", "class", "x", "", "a;quit", "", "оружие", "shop" }
	static const TEXT[][] = {
		"Say /weapons to buy.", "Say /guns to buy.",
		"(/CLASS)", "(/pick)",
		"and/weapons </class> http://weapons /weapons2", "and/weapons </class> http://weapons /weapons2"
	}
	new fails, line[256], to[CW_WORD]
	cw_empty()
	for (new i = 0; i < sizeof LINES; i++)
	{
		copy(line, charsmax(line), LINES[i])
		cw_line(line)
	}
	for (new i = 0; i < sizeof WANT; i += 2)
	{
		to[0] = 0
		TrieGetString(g_CwTo, WANT[i], to, charsmax(to))
		if (!equal(to, WANT[i + 1]))
		{
			fails++
			server_print("[chatwords] FAIL /%s runs '%s', not '%s'", WANT[i], to, WANT[i + 1])
		}
	}
	for (new i = 0; i < sizeof TEXT; i += 2)
	{
		copy(line, charsmax(line), TEXT[i])
		cw_fill(line, sizeof line)
		if (!equal(line, TEXT[i + 1]))
		{
			fails++
			server_print("[chatwords] FAIL '%s' reads '%s'", TEXT[i], line)
		}
	}
	server_print("[chatwords] selftest: %d failed", fails)
	// back to the host's own
	g_CwTime = g_CwSize = -2
	g_CwNext = 0.0
	cw_load()
	return PLUGIN_HANDLED
}
