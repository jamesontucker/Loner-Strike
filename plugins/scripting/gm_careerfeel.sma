/*
	gm_careerfeel - Career "game feel" (Loner-Strike 2.0; docs/notes/CareerFeel.md)

	The in-game moments of a Career night: the scoreboard screenshot ritual, the match report
	in the MOTD, the bots' gg and IRC-style quits, the trophy (and its LAN version), HLTV viewers
	under the radar, clutch callouts and dead chat, lo3 / match point / overtime, coach contracts,
	milestone toasts, the LAN atmosphere, and the queue every Career HUD line goes through
	(ls_hudplan.inc: one layout and channel plan, nothing drawn on top of anything else).

	Career-only:
	- Never in a mode's plugin list: the app adds it to plugins-gamemode.ini for one Career start
	  (every other start rewrites that file).
	- Does nothing unless +localinfo ls_career <id> is set, career_match.ini and career_feel.ini
	  (data/gamemodes) are both for that id, and the night isn't finished (career_result.json).
	- Registers no cvars and changes no server cvars. What it does change it puts back itself:
	  pub plugins it pauses come back with the next map; its entities, sounds, light and camera
	  are undone at the end of the night and in plugin_end; the scoreboard key it presses is
	  always let go (also at disconnect).

	Talks to gm_scrim through callfunc (feel_* below, ls_hudplan.inc's feel_hud/feel_ask) and
	writes career_feel_live.json (each round, each viewer change) and career_feel_result.json
	(the end of the match) for the app.

	Test hook (server console / rcon only): feel_test <what> (scripts/career-feel-tests).
*/

#include <amxmodx>
#include <amxmisc>
#include <cstrike>
#include <fun>
#include <fakemeta>
#include <hamsandwich>
#include <ls_hudplan>
#include <ls_lang>
#include <ls_motd_send>
#include <ls_friends>
#include <ls_placeholder>

#pragma semicolon 0

#define PLUGIN  "Loner-Strike Career game feel"
#define VERSION "2.0.0"

#define MAXP 33
#define TXT 128
#define TASK_HUD     8100
#define TASK_CORNER  8101
#define TASK_HLTV    8102
#define TASK_END     8110
#define TASK_LEAVE   8200   // + slot
#define TASK_SAY     8300   // + n
#define TASK_TICK    8400
#define TASK_FX      8401
#define TASK_LIVE    8402
// a queued line can start the next step of a moment when it actually shows
#define TAG_NONE    0
#define TAG_RITUAL  1
#define TAG_TROPHY  2
#define TAG_DARK    3

// ---- tonight's settings (career_feel.ini) -----------------------------------------------------
#define F_RITUAL 0
#define F_REPORT 1
#define F_LEAVE 2
#define F_TROPHY 3
#define F_HLTV 4
#define F_CLUTCH 5
#define F_MATCHINFO 6
#define F_CONTRACTS 7
#define F_MILESTONES 8
#define F_LAN 9
#define F_QUAKE 10
#define F_SALTY 11
#define F_COUNT 12
// (the goodbyes level is "goodbye": leave= lines are the bots' goodbyes themselves)
new const FEAT_KEY[F_COUNT][] = { "ritual", "report", "goodbye", "trophy", "hltv", "clutch", "matchinfo", "contracts", "milestones", "lan", "quake", "salty" }
new g_Lv[F_COUNT]            // 0 off, 1 light, 2 on, 3 full (on, with what only the Full preset adds)

new bool:g_On
new g_Id[48], g_Data[160]
new g_Night[16], bool:g_Final, bool:g_Big, g_Tag[32], g_Season[48], bool:g_Mute
new g_ReportUrl[192], g_TrophyTitle[TXT], g_TrophySub[TXT]
// co-op nights on the hidden server: the report's link is the host app's own (127.0.0.1), so only
// the host gets the page (report_for=<his SteamID>, report_local=1: whoever joined from this
// computer); everyone else gets the text version
new g_ReportFor[44], bool:g_ReportLocal, bool:g_ReportOnly
new g_Logo[96], g_Banner[6][96], g_BannerN, g_Spray[96]
new g_HltvBase, g_HltvRecord
new g_Clan[2][32]
new g_ClanBots[2][8][32], g_ClanBotN[2], g_Human0 = 0  // human=0: you play for clan 0; -1 you watch

// (one or two per person; co-op nights have up to 5 people)
#define MAXC 10
new g_CtN, g_CtKind[MAXC][12], g_CtTarget[MAXC], g_CtWho[MAXC][32], g_CtText[MAXC][TXT], g_CtDoneText[MAXC][TXT], g_CtReward[MAXC][TXT]
new g_CtCount[MAXC], bool:g_CtDone[MAXC]

#define MAXM 16
new g_MsN, g_MsWho[MAXM][32], g_MsKind[MAXM][16], g_MsBefore[MAXM], g_MsMark[MAXM], g_MsTitle[MAXM][TXT], g_MsSub[MAXM][TXT], g_MsCount[MAXM], bool:g_MsFired[MAXM]

#define MAXL 12
new g_LvN, g_LvBot[MAXL][32], g_LvLine1[MAXL][TXT], g_LvLine2[MAXL][TXT], g_LvQuit[MAXL][64]
// (leave= is the bot's line when his clan won, leave_lost= when it lost; same order)
new g_LlN, g_LlBot[MAXL][32], g_LlLine1[MAXL][TXT], g_LlLine2[MAXL][TXT]
new g_Won = -1
new g_DdN, g_DdBot[MAXL][32], g_DdDuring[MAXL][TXT], g_DdWon[MAXL][TXT], g_DdLost[MAXL][TXT]

#define MAXS 4
new g_SiteN, g_SiteLetter[MAXS][4], Float:g_SitePos[MAXS][3]

// ---- core content -------------------------------------------------------------------------------
new const SND_SHUTTER[] = "lonerstrike/career/shutter.wav"
new const SND_CHEER[] = "lonerstrike/career/cheer.wav"
new const SND_CHEER_LAN[] = "lonerstrike/career/cheer_lan.wav"
new const SND_CROWD[] = "lonerstrike/career/crowd_loop.wav"
new const SND_TICK[] = "lonerstrike/career/clutch_tick.wav"
new const MDL_TROPHY[] = "models/lonerstrike/career/trophy.mdl"
new const MDL_CAM[] = "models/rpgrocket.mdl"
new const SND_SPRAY[] = "player/sprayer.wav"
new const FW_SPRITES[][] = { "sprites/flare1.spr", "sprites/flare3.spr", "sprites/xspark4.spr", "sprites/hotglow.spr" }
new bool:g_Has[8]            // 0 shutter, 1 cheer, 2 cheer_lan, 3 crowd, 4 tick, 5 trophy, 6 cam, 7 spray snd
new g_FwSpr[sizeof FW_SPRITES], g_FwN
new g_LogoSpr, g_BannerSpr[6], g_SpraySpr

// ---- the HUD queue (ls_hudplan.inc) ---------------------------------------------------------
#define MAXQ 24
new g_QTag[MAXQ]   // what starts when it shows (TAG_*)
new g_QN, g_QReg[MAXQ], g_QPrio[MAXQ], g_QRgb[MAXQ][3], Float:g_QHold[MAXQ], Float:g_QDead[MAXQ], g_QText[MAXQ][3][TXT], g_QLines[MAXQ], g_QSeq[MAXQ]
new g_Seq
new Float:g_RegBusy[4], Float:g_RegBox[4][4]
new Float:g_OccUntil[MAXP][13]   // [0] everyone, [id] one player
new Float:g_RegY[4]
new g_SyncCorner, g_SyncTop[2]
new g_TopReg = -1, g_TopPrio, g_TopLines, Float:g_TopUntil, g_TopRgb[3], g_TopText[3][TXT]
new g_CornerText[MAXP][256]

// ---- the match ---------------------------------------------------------------------------------
new bool:g_Live, bool:g_Freeze, bool:g_Over, g_Round, g_Score[2]
new g_RoundKills[MAXP], g_RoundFirst, Float:g_DeathAt[MAXP], g_KilledBy[MAXP]
new Float:g_BlindUntil[MAXP]
new g_Clutcher, g_ClutchVs, g_ClutchClan
new g_Planted, g_PlantSite
new g_Hltv, g_HltvPeak, g_HltvLast, g_HltvSamples[64][2], g_HltvSampleN
new bool:g_Ritual, bool:g_TrophyShown, g_ReportHow[8], g_Left
new g_ClutchLog[16][4], g_ClutchLogN      // round, player slot (name kept below), clan, vs | won in [3] high bit
new g_ClutchName[16][32], bool:g_ClutchWon[16]
new g_AceN, g_AceRound[8], g_AceName[8][32]
new g_MultiN, g_MultiRound[24], g_MultiName[24][32], g_MultiKills[24]
new g_Trophy, g_Cam, g_LogoEnt, g_Ents[48], g_EntN
new bool:g_Crowd, bool:g_Tick, bool:g_Dark
new g_MsgTextMsg, g_MsgHudTextPro, g_MsgStatusText, g_MsgScreenFade
new bool:g_Paused[4]
new g_FxLeft, Float:g_FxSpot[3], g_DarkStep
new g_EndStep, bool:g_EndTrophy, bool:g_CountdownOn
new bool:g_HudLog   // +localinfo ls_feel_log 1 (tests): every line shown, with its box, in the AMXX log

public plugin_precache()
{
	g_On = load_night()
	if (!g_On)
		return
	g_Has[0] = sound_ok(SND_SHUTTER)
	g_Has[1] = sound_ok(SND_CHEER)
	g_Has[2] = sound_ok(SND_CHEER_LAN)
	g_Has[3] = sound_ok(SND_CROWD)
	g_Has[4] = sound_ok(SND_TICK)
	if (g_Final && g_Lv[F_TROPHY] && file_exists(MDL_TROPHY))
	{
		precache_model(MDL_TROPHY)
		g_Has[5] = true
		if (file_exists(MDL_CAM))
		{
			precache_model(MDL_CAM)
			g_Has[6] = true
		}
	}
	if (g_Lv[F_LAN] || g_Lv[F_TROPHY] >= 3)
	{
		for (new i = 0; i < sizeof FW_SPRITES; i++)
			if (file_exists(FW_SPRITES[i]))
				g_FwSpr[g_FwN++] = precache_model(FW_SPRITES[i])
	}
	if (g_Logo[0] && file_exists(g_Logo))
		g_LogoSpr = precache_model(g_Logo)
	if (g_Lv[F_LAN])
	{
		for (new i = 0; i < g_BannerN; i++)
			g_BannerSpr[i] = file_exists(g_Banner[i]) ? precache_model(g_Banner[i]) : 0
		if (g_Spray[0] && file_exists(g_Spray) && g_Lv[F_LAN] >= 2)
		{
			g_SpraySpr = precache_model(g_Spray)
			g_Has[7] = sound_ok(SND_SPRAY)
		}
	}
}

// a sound that's there (precached; a missing one would stop the map loading on some clients)
bool:sound_ok(const s[])
{
	new path[96]
	formatex(path, charsmax(path), "sound/%s", s)
	if (!file_exists(path))
		return false
	precache_sound(s)
	return true
}

public plugin_init()
{
	register_plugin(PLUGIN, VERSION, "Loner-Strike")
	register_srvcmd("feel_test", "srv_test")
	if (!g_On)
		return
	// (data/lang/loner_<code>.txt, every language the game can draw: ls_lang.inc)
	ls_register_dictionaries()
	g_SyncCorner = CreateHudSyncObj()
	g_SyncTop[0] = CreateHudSyncObj()
	g_SyncTop[1] = CreateHudSyncObj()
	for (new r = 0; r < LSR_COUNT; r++)
		g_RegY[r] = LSR_Y[r]
	// pub nights with Quake sounds: miscstats keeps its rows, our MATCH lines go up into BANNER
	if (g_Lv[F_QUAKE])
	{
		// (and the toasts too: miscstats' spectator line sits at 0.60)
		g_RegY[LSR_MATCH] = LSR_Y[LSR_BANNER]
		g_RegY[LSR_TOAST] = LSR_Y[LSR_BANNER]
	}
	register_event("HLTV", "ev_newround", "a", "1=0", "2=0")
	register_logevent("ev_roundstart", 2, "1=Round_Start")
	register_logevent("ev_roundend", 2, "1=Round_End")
	register_event("DeathMsg", "ev_death", "a")
	register_event("SendAudio", "ev_twin", "a", "2&%!MRAD_terwin")
	register_event("SendAudio", "ev_ctwin", "a", "2&%!MRAD_ctwin")
	register_logevent("ev_planted", 3, "2=Planted_The_Bomb")
	register_logevent("ev_defused", 3, "2=Defused_The_Bomb")
	g_MsgScreenFade = get_user_msgid("ScreenFade")
	g_MsgTextMsg = get_user_msgid("TextMsg")
	g_MsgHudTextPro = get_user_msgid("HudTextPro")
	g_MsgStatusText = get_user_msgid("StatusText")
	register_event("ScreenFade", "ev_flash", "be", "4=255", "5=255", "6=255", "7>199")
	// what else is on the screen (ls_hudplan.inc): the queue waits for it
	register_message(g_MsgTextMsg, "msg_textmsg")
	if (g_MsgHudTextPro)
		register_message(g_MsgHudTextPro, "msg_hint")
	if (g_MsgStatusText)
		register_message(g_MsgStatusText, "msg_status")
	// (admin lines: client_command below sees them before adminchat handles them; host lines:
	// gamemodes and gm_extras call feel_host_line first)
	set_task(0.1, "task_hud", TASK_HUD, _, _, "b")
	set_task(1.0, "task_corner", TASK_CORNER, _, _, "b")
	// pub plugins that would draw over the night (server ads, statsx's death boxes): back with the next map
	pause_pub(0, "imessage.amxx")
	pause_pub(1, "scrollmsg.amxx")
	pause_pub(2, "statsx.amxx")
	g_Hltv = g_HltvLast = g_HltvBase
	new lg[4]
	get_localinfo("ls_feel_log", lg, charsmax(lg))
	g_HudLog = lg[0] == '1'
	server_print("[Career feel] night %s (%s): on", g_Id, g_Night)
}

pause_pub(i, const file[])
{
	if (is_plugin_loaded(file, true) != -1)
	{
		pause("ac", file)
		g_Paused[i] = true
	}
}

public plugin_end()
{
	if (g_On)
		undo_all()
}

// everything this plugin left in the world goes
undo_all()
{
	stop_loops()
	if (g_Dark)
		engfunc(EngFunc_LightStyle, 0, "m")
	g_Dark = false
	for (new p = 1; p < MAXP; p++)
	{
		if (!is_user_connected(p))
			continue
		if (g_Cam && pev_valid(g_Cam))
			engfunc(EngFunc_SetView, p, p)
		if (!is_user_bot(p))
			client_cmd(p, "-showscores")
	}
	remove_ents()
}

stop_loops()
{
	if (g_Crowd)
		engfunc(EngFunc_EmitAmbientSound, 0, Float:{0.0, 0.0, 0.0}, SND_CROWD, 0.0, ATTN_NONE, SND_STOP, PITCH_NORM)
	if (g_Tick)
		engfunc(EngFunc_EmitAmbientSound, 0, Float:{0.0, 0.0, 0.0}, SND_TICK, 0.0, ATTN_NONE, SND_STOP, PITCH_NORM)
	g_Crowd = g_Tick = false
	remove_task(TASK_TICK)
}

remove_ents()
{
	for (new i = 0; i < g_EntN; i++)
		if (g_Ents[i] && pev_valid(g_Ents[i]))
			engfunc(EngFunc_RemoveEntity, g_Ents[i])
	g_EntN = 0
	g_Trophy = g_Cam = g_LogoEnt = 0
}

public client_disconnected(id)
{
	g_CornerText[id][0] = 0
	for (new o = 0; o < LSO_COUNT; o++)
		g_OccUntil[id][o] = 0.0
}

public client_putinserver(id)
{
	if (!g_On || is_user_bot(id))
		return
	// gamemodes' welcome lines come a moment after joining (LSO_WELCOME)
	occupy(id, LSO_WELCOME, 15.0)
}

// ---- career_feel.ini -------------------------------------------------------------------------

bool:load_night()
{
	new want[48]
	get_localinfo("ls_career", want, charsmax(want))
	if (!want[0])
		return false
	get_localinfo("amxx_datadir", g_Data, charsmax(g_Data))
	if (!g_Data[0])
		copy(g_Data, charsmax(g_Data), "addons/amxmodx/data")
	add(g_Data, charsmax(g_Data), "/gamemodes")
	// career_match.ini must be tonight's too (gm_scrim's night)
	new mid[48]
	if (!ini_value("career_match.ini", "id", mid, charsmax(mid)) || !equal(mid, want))
		return false
	if (!read_feel(want))
		return false
	// a finished night (the result is in) stays finished: a map change later plays normally
	if (result_done(want))
	{
		log_amx("[Career feel] night %s is over: off", want)
		return false
	}
	copy(g_Id, charsmax(g_Id), want)
	read_match()
	return true
}

bool:ini_value(const file[], const key[], out[], len)
{
	new path[200]
	formatex(path, charsmax(path), "%s/%s", g_Data, file)
	new f = fopen(path, "rt")
	if (!f)
		return false
	new line[256], k[32], bool:got = false
	while (!feof(f) && !got)
	{
		fgets(f, line, charsmax(line))
		trim(line)
		new eq = contain(line, "=")
		if (eq <= 0 || line[0] == ';')
			continue
		copy(k, min(eq, charsmax(k)), line)
		trim(k)
		if (equal(k, key))
		{
			copy(out, len, line[eq + 1])
			trim(out)
			got = true
		}
	}
	fclose(f)
	return got
}

bool:result_done(const id[])
{
	new path[200]
	formatex(path, charsmax(path), "%s/career_result.json", g_Data)
	new f = fopen(path, "rt")
	if (!f)
		return false
	new buf[512]
	fgets(f, buf, charsmax(buf))
	fclose(f)
	new want[64]
	formatex(want, charsmax(want), "^"id^":^"%s^"", id)
	return contain(buf, want) != -1 && contain(buf, "^"complete^":1") != -1
}

// the clans and their players (career_match.ini)
read_match()
{
	ini_value("career_match.ini", "team0", g_Clan[0], charsmax(g_Clan[]))
	ini_value("career_match.ini", "team1", g_Clan[1], charsmax(g_Clan[]))
	new list[300], h[8]
	if (ini_value("career_match.ini", "human", h, charsmax(h)))
		g_Human0 = str_to_num(h)
	for (new t = 0; t < 2; t++)
	{
		g_ClanBotN[t] = 0
		if (!ini_value("career_match.ini", t ? "bots1" : "bots0", list, charsmax(list)))
			continue
		new parts[8][32], n = split_list(list, ',', parts, 8)
		for (new i = 0; i < n; i++)
			copy(g_ClanBots[t][g_ClanBotN[t]++], 31, parts[i])
	}
}

split_list(const s[], sep, parts[][32], max)
{
	new n = 0, k = 0
	for (new i = 0; ; i++)
	{
		new c = s[i]
		if (c == sep || !c)
		{
			if (n < max)
			{
				parts[n][k] = 0
				trim(parts[n])
				n++
			}
			k = 0
			if (!c)
				break
		}
		else if (n < max && k < 31)
			parts[n][k++] = c
	}
	return n
}

// "a|b|c" into fields (up to 6, each up to TXT-1)
split_fields(const s[], f[][TXT], max)
{
	new n = 0, k = 0
	for (new i = 0; i < max; i++)
		f[i][0] = 0
	for (new i = 0; ; i++)
	{
		new c = s[i]
		if (c == '|' || !c)
		{
			if (n < max)
			{
				f[n][k] = 0
				trim(f[n])
			}
			n++
			k = 0
			if (!c)
				break
		}
		else if (n < max && k < TXT - 1)
			f[n][k++] = c
	}
	return min(n, max)
}

level_of(const v[])
{
	if (equali(v, "full"))
		return 3
	if (equali(v, "on"))
		return 2
	if (equali(v, "light"))
		return 1
	return 0
}

bool:read_feel(const want[])
{
	new path[200]
	formatex(path, charsmax(path), "%s/career_feel.ini", g_Data)
	new f = fopen(path, "rt")
	if (!f)
		return false
	new line[512], key[24], val[480], fl[6][TXT], id[48]
	for (new i = 0; i < F_COUNT; i++)
		g_Lv[i] = 0
	g_Lv[F_MATCHINFO] = 2
	while (!feof(f))
	{
		fgets(f, line, charsmax(line))
		trim(line)
		new eq = contain(line, "=")
		if (!line[0] || line[0] == ';' || eq <= 0)
			continue
		copy(key, min(eq, charsmax(key)), line)
		copy(val, charsmax(val), line[eq + 1])
		trim(key)
		trim(val)
		new feat = -1
		for (new i = 0; i < F_COUNT; i++)
			if (equal(key, FEAT_KEY[i]))
				feat = i
		if (feat >= 0)                       g_Lv[feat] = level_of(val)
		else if (equal(key, "id"))           copy(id, charsmax(id), val)
		else if (equal(key, "night"))        copy(g_Night, charsmax(g_Night), val)
		else if (equal(key, "final"))        g_Final = str_to_num(val) != 0
		else if (equal(key, "big"))          g_Big = str_to_num(val) != 0
		else if (equal(key, "tag"))          copy(g_Tag, charsmax(g_Tag), val)
		else if (equal(key, "season"))       copy(g_Season, charsmax(g_Season), val)
		else if (equal(key, "mute"))         g_Mute = str_to_num(val) != 0
		else if (equal(key, "report_url"))   copy(g_ReportUrl, charsmax(g_ReportUrl), val)
		else if (equal(key, "report_for"))   { copy(g_ReportFor, charsmax(g_ReportFor), val); g_ReportOnly = true; }
		else if (equal(key, "report_local")) { g_ReportLocal = str_to_num(val) != 0; g_ReportOnly = true; }
		else if (equal(key, "trophy_title")) copy(g_TrophyTitle, charsmax(g_TrophyTitle), val)
		else if (equal(key, "trophy_sub"))   copy(g_TrophySub, charsmax(g_TrophySub), val)
		else if (equal(key, "logo"))         safe_path(val, g_Logo, charsmax(g_Logo))
		else if (equal(key, "spray"))        safe_path(val, g_Spray, charsmax(g_Spray))
		else if (equal(key, "banner") && g_BannerN < sizeof g_Banner)
		{
			if (safe_path(val, g_Banner[g_BannerN], charsmax(g_Banner[])))
				g_BannerN++
		}
		else if (equal(key, "viewers"))
		{
			new a[12], b[12]
			strtok(val, a, charsmax(a), b, charsmax(b), ',')
			g_HltvBase = max(str_to_num(a), 0)
			g_HltvRecord = max(str_to_num(b), 0)
		}
		else if (equal(key, "contract") && g_CtN < MAXC)
		{
			split_fields(val, fl, 6)
			new c = g_CtN++
			copy(g_CtKind[c], charsmax(g_CtKind[]), fl[0])
			g_CtTarget[c] = max(str_to_num(fl[1]), 1)
			copy(g_CtWho[c], charsmax(g_CtWho[]), fl[2])
			copy(g_CtText[c], charsmax(g_CtText[]), fl[3])
			copy(g_CtDoneText[c], charsmax(g_CtDoneText[]), fl[4])
			copy(g_CtReward[c], charsmax(g_CtReward[]), fl[5])
		}
		else if (equal(key, "milestone") && g_MsN < MAXM)
		{
			split_fields(val, fl, 6)
			new m = g_MsN++
			copy(g_MsWho[m], charsmax(g_MsWho[]), fl[0])
			copy(g_MsKind[m], charsmax(g_MsKind[]), fl[1])
			g_MsBefore[m] = str_to_num(fl[2])
			g_MsMark[m] = str_to_num(fl[3])
			copy(g_MsTitle[m], charsmax(g_MsTitle[]), fl[4])
			copy(g_MsSub[m], charsmax(g_MsSub[]), fl[5])
		}
		else if (equal(key, "leave") && g_LvN < MAXL)
		{
			split_fields(val, fl, 4)
			new l = g_LvN++
			copy(g_LvBot[l], charsmax(g_LvBot[]), fl[0])
			copy(g_LvLine1[l], charsmax(g_LvLine1[]), fl[1])
			copy(g_LvLine2[l], charsmax(g_LvLine2[]), fl[2])
			copy(g_LvQuit[l], charsmax(g_LvQuit[]), fl[3])
		}
		else if (equal(key, "leave_lost") && g_LlN < MAXL)
		{
			split_fields(val, fl, 4)
			new l = g_LlN++
			copy(g_LlBot[l], charsmax(g_LlBot[]), fl[0])
			copy(g_LlLine1[l], charsmax(g_LlLine1[]), fl[1])
			copy(g_LlLine2[l], charsmax(g_LlLine2[]), fl[2])
		}
		else if (equal(key, "dead") && g_DdN < MAXL)
		{
			split_fields(val, fl, 4)
			new d = g_DdN++
			copy(g_DdBot[d], charsmax(g_DdBot[]), fl[0])
			copy(g_DdDuring[d], charsmax(g_DdDuring[]), fl[1])
			copy(g_DdWon[d], charsmax(g_DdWon[]), fl[2])
			copy(g_DdLost[d], charsmax(g_DdLost[]), fl[3])
		}
		else if (equal(key, "site") && g_SiteN < MAXS)
		{
			split_fields(val, fl, 4)
			new s = g_SiteN++
			copy(g_SiteLetter[s], charsmax(g_SiteLetter[]), fl[0])
			g_SitePos[s][0] = str_to_float(fl[1])
			g_SitePos[s][1] = str_to_float(fl[2])
			g_SitePos[s][2] = str_to_float(fl[3])
		}
	}
	fclose(f)
	if (!equal(id, want))
		return false
	if (!g_Tag[0])
		copy(g_Tag, charsmax(g_Tag), "Match")
	return true
}

// a game file path the app wrote: relative, no "..", only what a sprite path needs
bool:safe_path(const v[], out[], len)
{
	out[0] = 0
	if (!v[0] || v[0] == '/' || v[0] == '\' || contain(v, "..") != -1 || contain(v, ":") != -1)
		return false
	for (new i = 0; v[i]; i++)
	{
		new c = v[i]
		if (!(c >= 'a' && c <= 'z' || c >= 'A' && c <= 'Z' || c >= '0' && c <= '9' || c == '_' || c == '-' || c == '/' || c == '.'))
			return false
	}
	copy(out, len, v)
	return true
}

// ---- who is who ---------------------------------------------------------------------------------

// the clan (0 yours, 1 theirs) of a player, -1 none
clan_of(id)
{
	if (!is_user_connected(id) || is_user_hltv(id))
		return -1
	if (!is_user_bot(id))
		return g_Human0 == 0 ? 0 : -1
	new name[32]
	get_user_name(id, name, charsmax(name))
	for (new t = 0; t < 2; t++)
		for (new i = 0; i < g_ClanBotN[t]; i++)
			if (equal(name, g_ClanBots[t][i]))
				return t
	// (named another way: by the side the clan is on now)
	new CsTeams:side = cs_get_user_team(id)
	for (new p = 1; p < MAXP; p++)
	{
		if (p == id || !is_user_connected(p) || cs_get_user_team(p) != side)
			continue
		new pn[32]
		get_user_name(p, pn, charsmax(pn))
		for (new t = 0; t < 2; t++)
			for (new i = 0; i < g_ClanBotN[t]; i++)
				if (equal(pn, g_ClanBots[t][i]))
					return t
	}
	return -1
}

the_human()
{
	for (new p = 1; p < MAXP; p++)
		if (is_user_connected(p) && !is_user_bot(p) && !is_user_hltv(p))
			return p
	return 0
}

by_name(const name[])
{
	for (new p = 1; p < MAXP; p++)
	{
		if (!is_user_connected(p))
			continue
		new n[32]
		get_user_name(p, n, charsmax(n))
		if (equal(n, name))
			return p
	}
	return 0
}

// "you" in a contract or milestone means the person
bool:is_who(id, const who[])
{
	if (!who[0])
		return true
	if (equali(who, "you"))
		return !is_user_bot(id)
	new n[32]
	get_user_name(id, n, charsmax(n))
	return equal(n, who) ? true : false
}

// ---- the HUD queue ------------------------------------------------------------------------------

occupy(id, o, Float:secs)
{
	new Float:until = get_gametime() + secs
	if (g_HudLog)
		log_amx("[feelhud] occupied o=%d p=%d t=%.2f until=%.2f", o, id, get_gametime(), until)
	if (until > g_OccUntil[id][o])
		g_OccUntil[id][o] = until
}

// gm_scrim and others (ls_hudplan.inc feel_hud): 1 queued
public feel_hud_ext(region, prio, rgb, Float:hold, Float:wait, const text[])
{
	if (!g_On || region < 0 || region >= LSR_COUNT)
		return 0
	queue_text(region, prio, rgb, hold, wait, text)
	return 1
}

queue_text(region, prio, rgb, Float:hold, Float:wait, const text[], rgb2 = -1, tag = TAG_NONE)
{
	if (g_QN >= MAXQ)
	{
		// (the lowest, oldest one makes room)
		new low = 0
		for (new i = 1; i < g_QN; i++)
			if (g_QPrio[i] < g_QPrio[low])
				low = i
		if (g_QPrio[low] > prio)
			return
		q_remove(low)
	}
	new q = g_QN++
	g_QReg[q] = region
	g_QPrio[q] = prio
	g_QHold[q] = hold
	g_QDead[q] = get_gametime() + wait
	g_QSeq[q] = ++g_Seq
	g_QTag[q] = tag
	g_QRgb[q][0] = rgb
	g_QRgb[q][1] = rgb2 < 0 ? rgb : rgb2
	g_QRgb[q][2] = rgb2 < 0 ? rgb : rgb2
	// the lines (^n or a real newline)
	new n = 0, k = 0
	for (new i = 0; text[i] && n < 3; i++)
	{
		if (text[i] == '^n' || text[i] == 10)
		{
			g_QText[q][n][k] = 0
			n++
			k = 0
			continue
		}
		if (k < TXT - 1)
			g_QText[q][n][k++] = text[i]
	}
	if (n < 3)
	{
		g_QText[q][n][k] = 0
		n++
	}
	g_QLines[q] = min(n, LSR_LINES[region])
}

q_remove(q)
{
	for (new i = q; i < g_QN - 1; i++)
	{
		g_QReg[i] = g_QReg[i + 1]
		g_QPrio[i] = g_QPrio[i + 1]
		g_QHold[i] = g_QHold[i + 1]
		g_QDead[i] = g_QDead[i + 1]
		g_QSeq[i] = g_QSeq[i + 1]
		g_QTag[i] = g_QTag[i + 1]
		g_QLines[i] = g_QLines[i + 1]
		for (new l = 0; l < 3; l++)
		{
			g_QRgb[i][l] = g_QRgb[i + 1][l]
			copy(g_QText[i][l], TXT - 1, g_QText[i + 1][l])
		}
	}
	g_QN--
}

// a box is free for everyone who sees the HUD
bool:box_free(const Float:box[4])
{
	new Float:now = get_gametime()
	for (new p = 0; p < MAXP; p++)
	{
		if (p && (!is_user_connected(p) || is_user_bot(p)))
			continue
		for (new o = 0; o < LSO_COUNT; o++)
		{
			if (g_OccUntil[p][o] <= now && !(p && o == LSO_MENU && in_menu(p)))
				continue
			if (lshud_meets(box, LSO_BOX[o]))
				return false
		}
	}
	return true
}

bool:in_menu(id)
{
	new menu, newmenu
	return player_menu_info(id, menu, newmenu) && (menu > 0 || newmenu >= 0)
}

public task_hud()
{
	new Float:now = get_gametime()
	// stale ones go
	for (new i = g_QN - 1; i >= 0; i--)
		if (g_QDead[i] < now)
			q_remove(i)
	for (new r = 0; r < LSR_CORNER; r++)
	{
		if (now < g_RegBusy[r])
			continue
		// MATCH and TOAST share BANNER's place on Quake nights: one at a time there
		if (shares_place(r, now))
			continue
		// the best waiting one for this region
		new best = -1
		for (new i = 0; i < g_QN; i++)
			if (g_QReg[i] == r && (best < 0 || g_QPrio[i] > g_QPrio[best] || g_QPrio[i] == g_QPrio[best] && g_QSeq[i] < g_QSeq[best]))
				best = i
		if (best < 0)
			continue
		new Float:box[4]
		region_box(r, best, box)
		if (!box_free(box))
			continue
		show_region(r, best)
		if (g_HudLog)
			log_amx("[feelhud] show r=%d t=%.2f until=%.2f box=%.3f,%.3f,%.3f,%.3f text=%s|%s|%s", r, now, now + g_QHold[best] + 0.5, box[0], box[1], box[2], box[3], g_QText[best][0], g_QLines[best] > 1 ? g_QText[best][1] : "", g_QLines[best] > 2 ? g_QText[best][2] : "")
		g_RegBox[r] = box
		g_RegBusy[r] = now + 0.15 + g_QHold[best] + 0.35 + 0.15
		new tag = g_QTag[best]
		q_remove(best)
		if (tag == TAG_RITUAL)
			ritual_countdown()
		else if (tag == TAG_TROPHY)
			set_task(equal(g_Night, "lan") ? 7.0 : 5.5, "task_dark", TASK_END + 30)
		else if (tag == TAG_DARK)
			set_task(4.8, "task_light", TASK_END + 32)
	}
}

// another region at the same place is showing something now
bool:shares_place(r, Float:now)
{
	if (r == LSR_BANNER && now < g_RegBusy[LSR_MATCH] || r == LSR_MATCH && now < g_RegBusy[LSR_BANNER])
		return true
	for (new o = 0; o < LSR_CORNER; o++)
		if (o != r && g_RegY[o] == g_RegY[r] && now < g_RegBusy[o])
			return true
	return false
}

region_box(r, q, Float:box[4])
{
	new lines[3][TXT]
	for (new l = 0; l < g_QLines[q]; l++)
		copy(lines[l], TXT - 1, g_QText[q][l])
	lshud_box(r, lines, g_QLines[q], box)
	new Float:dy = g_RegY[r] - LSR_Y[r]
	box[1] += dy
	box[3] += dy
}

// BANNER and MATCH: two channels (the first line, then the rest in its own color), so an admin's
// center line that comes while one shows can take its place at once (top_yield); TOAST: DHUD (no
// game or admin text can come over its place)
show_region(r, q)
{
	if (r == LSR_BANNER || r == LSR_MATCH)
	{
		new Float:hold = g_QHold[q]
		for (new k = 0; k < 2; k++)
		{
			if (k == 1 && g_QLines[q] < 2)
				break
			new rgb = g_QRgb[q][k], text[2 * TXT + 2]
			if (k == 0)
				copy(text, charsmax(text), g_QText[q][0])
			else if (g_QLines[q] > 2)
				formatex(text, charsmax(text), "%s^n%s", g_QText[q][1], g_QText[q][2])
			else
				copy(text, charsmax(text), g_QText[q][1])
			set_hudmessage((rgb >> 16) & 255, (rgb >> 8) & 255, rgb & 255, LSR_X[r], g_RegY[r] + LSR_STEP * float(k), 0, 0.0, hold, 0.15, 0.35, -1)
			for (new p = 1; p < MAXP; p++)
				if (is_user_connected(p) && !is_user_bot(p))
					ShowSyncHudMsg(p, g_SyncTop[k], "%s", text)
		}
		// (kept, to show the rest again after an admin's line)
		g_TopReg = r
		g_TopPrio = g_QPrio[q]
		g_TopLines = g_QLines[q]
		g_TopUntil = get_gametime() + hold
		for (new l = 0; l < 3; l++)
		{
			g_TopRgb[l] = g_QRgb[q][l]
			copy(g_TopText[l], TXT - 1, g_QText[q][l])
		}
		return
	}
	for (new l = 0; l < g_QLines[q]; l++)
	{
		new rgb = g_QRgb[q][l]
		set_dhudmessage((rgb >> 16) & 255, (rgb >> 8) & 255, rgb & 255, LSR_X[r], g_RegY[r] + LSR_STEP * float(l), 0, 0.0, g_QHold[q], 0.15, 0.35)
		for (new p = 1; p < MAXP; p++)
			if (is_user_connected(p) && !is_user_bot(p))
				show_dhudmessage(p, "%s", g_QText[q][l])
	}
}

// the corner: HLTV viewers and the coach's contracts, while alive, live and without a menu
public task_corner()
{
	new text[256], n = 0
	if (g_Live && !g_Over)
	{
		if (hltv_shown())
		{
			n += formatex(text[n], charsmax(text) - n, "HLTV: %s", thousands(g_Hltv))
			if (g_Hltv > g_HltvLast + 20)
				n += formatex(text[n], charsmax(text) - n, "  +%d", g_Hltv - g_HltvLast)
			if (g_Big && g_HltvRecord)
				n += formatex(text[n], charsmax(text) - n, "^n%L", LANG_SERVER, "CF_HLTV_RECORD", thousands(g_HltvRecord))
		}
		for (new c = 0; c < g_CtN; c++)
		{
			if (!g_Lv[F_CONTRACTS])
				break
			new row[48]
			copy(row, 28, g_CtText[c])
			n += formatex(text[n], charsmax(text) - n, "%s%L", n ? "^n" : "", LANG_SERVER, g_CtDone[c] ? "CF_CONTRACT_ROW_DONE" : "CF_CONTRACT_ROW", row, min(g_CtCount[c], g_CtTarget[c]), g_CtTarget[c])
		}
	}
	new Float:box[4], lines[3][TXT], k = 0, l = 0
	for (new i = 0; i <= n && l < 3; i++)
	{
		if (text[i] == '^n' || !text[i])
		{
			lines[l][k] = 0
			l++
			k = 0
		}
		else if (k < TXT - 1)
			lines[l][k++] = text[i]
	}
	lshud_box(LSR_CORNER, lines, l, box)
	// (tests: what the corner says, whoever can see it)
	static last[256]
	if (g_HudLog && n && !equal(last, text))
	{
		copy(last, charsmax(last), text)
		log_amx("[feelhud] corner p=0 t=%.2f box=%.3f,%.3f,%.3f,%.3f text=%s", get_gametime(), box[0], box[1], box[2], box[3], text)
	}
	for (new p = 1; p < MAXP; p++)
	{
		if (!is_user_connected(p) || is_user_bot(p))
			continue
		new bool:show = n > 0 && is_user_alive(p) && !in_menu(p) && corner_free(p, box)
		if (!show)
		{
			if (g_CornerText[p][0])
				ClearSyncHud(p, g_SyncCorner)
			g_CornerText[p][0] = 0
			continue
		}
		if (g_HudLog && !equal(g_CornerText[p], text))
			log_amx("[feelhud] corner p=%d t=%.2f box=%.3f,%.3f,%.3f,%.3f text=%s", p, get_gametime(), box[0], box[1], box[2], box[3], text)
		set_hudmessage(170, 170, 170, LSR_X[LSR_CORNER], LSR_Y[LSR_CORNER], 0, 0.0, 1.25, 0.0, 0.1, -1)
		ShowSyncHudMsg(p, g_SyncCorner, "%s", text)
		copy(g_CornerText[p], charsmax(g_CornerText[]), text)
	}
}

bool:corner_free(p, const Float:box[4])
{
	new Float:now = get_gametime()
	for (new o = 0; o < LSO_COUNT; o++)
		if ((g_OccUntil[0][o] > now || g_OccUntil[p][o] > now) && lshud_meets(box, LSO_BOX[o]))
			return false
	return true
}

thousands(n)
{
	new s[16], out[20], len, k = 0
	num_to_str(n, s, charsmax(s))
	len = strlen(s)
	for (new i = 0; i < len; i++)
	{
		if (i && (len - i) % 3 == 0)
			out[k++] = ','
		out[k++] = s[i]
	}
	out[k] = 0
	return out
}

// ---- what else is on the screen -------------------------------------------------------------

public msg_textmsg(msgid, dest, id)
{
	// 4 = HUD_PRINTCENTER
	if (get_msg_arg_int(1) == 4)
		occupy(dest == MSG_ONE || dest == MSG_ONE_UNRELIABLE ? id : 0, LSO_CENTER, LSO_SECS[LSO_CENTER])
	return PLUGIN_CONTINUE
}

public msg_hint(msgid, dest, id)
{
	occupy(dest == MSG_ONE || dest == MSG_ONE_UNRELIABLE ? id : 0, LSO_HINT, LSO_SECS[LSO_HINT])
	return PLUGIN_CONTINUE
}

public msg_status(msgid, dest, id)
{
	occupy(dest == MSG_ONE || dest == MSG_ONE_UNRELIABLE ? id : 0, LSO_STATUS, LSO_SECS[LSO_STATUS])
	return PLUGIN_CONTINUE
}

// every command a person types, before any plugin handles it: an admin's HUD lines
public client_command(id)
{
	if (!g_On || is_user_bot(id))
		return PLUGIN_CONTINUE
	new cmd[16]
	read_argv(0, cmd, charsmax(cmd))
	if (!(get_user_flags(id) & ADMIN_CHAT))
		return PLUGIN_CONTINUE
	if (equali(cmd, "amx_csay"))
		cmd_csay(id)
	else if (equali(cmd, "amx_tsay"))
		cmd_tsay(id)
	else if (equali(cmd, "say") || equali(cmd, "say_team"))
		cmd_say(id)
	return PLUGIN_CONTINUE
}

// gamemodes (gm_announce) and gm_extras (restart warning, phone link code): a host line at 0.30
public feel_host_line(a, b, c, d, e, f)
{
	if (!g_On)
		return 0
	cmd_host()
	return 1
}

public cmd_tsay(id)
{
	occupy(0, LSO_TSAY, LSO_SECS[LSO_TSAY])
	return PLUGIN_CONTINUE
}

// an admin's or the host's center line came while BANNER/MATCH shows: ours goes now (the same
// frame), and what was left of it comes back when the line is gone
top_yield()
{
	new Float:now = get_gametime()
	if (g_TopReg < 0 || now >= g_TopUntil)
		return
	for (new p = 1; p < MAXP; p++)
		if (is_user_connected(p) && !is_user_bot(p))
		{
			ClearSyncHud(p, g_SyncTop[0])
			ClearSyncHud(p, g_SyncTop[1])
		}
	new Float:left = g_TopUntil - now
	g_RegBusy[LSR_BANNER] = g_RegBusy[LSR_MATCH] = now
	if (left > 1.0)
	{
		new t[3 * TXT + 3]
		formatex(t, charsmax(t), "%s%s%s%s%s", g_TopText[0], g_TopLines > 1 ? "^n" : "", g_TopLines > 1 ? g_TopText[1] : "", g_TopLines > 2 ? "^n" : "", g_TopLines > 2 ? g_TopText[2] : "")
		queue_text(g_TopReg, g_TopPrio, g_TopRgb[0], left, 12.0, t, g_TopRgb[1])
	}
	if (g_HudLog)
		log_amx("[feelhud] yield r=%d t=%.2f left=%.1f", g_TopReg, now, left)
	g_TopReg = -1
}

public cmd_csay(id)
{
	occupy(0, LSO_CSAY, LSO_SECS[LSO_CSAY])
	top_yield()
	return PLUGIN_CONTINUE
}

public cmd_host()
{
	occupy(0, LSO_HOST, LSO_SECS[LSO_HOST])
	top_yield()
	return PLUGIN_CONTINUE
}

// say @ / @@ / @@@ from an admin is a HUD line (adminchat)
public cmd_say(id)
{
	new said[8]
	read_argv(1, said, charsmax(said))
	// gm_extras' phone link code line (0.30, 12 s) after say /link
	if (equali(said, "/link", 5))
	{
		occupy(id, LSO_HOST, 13.0)
		top_yield()
	}
	if (said[0] != '@' || !(get_user_flags(id) & ADMIN_CHAT))
		return PLUGIN_CONTINUE
	new n = said[1] == '@' ? (said[2] == '@' ? 3 : 2) : 1
	occupy(0, n == 1 ? LSO_TSAY : (n == 2 ? LSO_AT2 : LSO_AT3), LSO_SECS[LSO_TSAY])
	if (n == 2)
	{
		occupy(0, LSO_CSAY, LSO_SECS[LSO_CSAY])
		top_yield()
	}
	return PLUGIN_CONTINUE
}

// ---- rounds -------------------------------------------------------------------------------------

public ev_newround()
{
	g_Freeze = true
	end_clutch(false, false)
	arrayset(g_RoundKills, 0, sizeof g_RoundKills)
	g_RoundFirst = 0
	g_Planted = 0
	g_PlantSite = -1
	if (g_Lv[F_QUAKE])
		occupy(0, LSO_MISCROUND, LSO_SECS[LSO_MISCROUND])
	if (g_Live && !g_Over && g_Lv[F_LAN])
		set_task(1.0, "task_lan_dress")
}

public ev_roundstart()
{
	g_Freeze = false
}

new g_RoundWin = -1  // the clan that won the round, -1 none yet
public ev_twin()  { round_won(CS_TEAM_T); }
public ev_ctwin() { round_won(CS_TEAM_CT); }

round_won(CsTeams:side)
{
	if (!g_Live || g_Over)
		return
	g_RoundWin = clan_on(side)
}

// the clan on a side right now (-1 unknown)
clan_on(CsTeams:side)
{
	for (new p = 1; p < MAXP; p++)
		if (is_user_connected(p) && cs_get_user_team(p) == side)
		{
			new c = clan_of(p)
			if (c >= 0)
				return c
		}
	return -1
}

public ev_roundend()
{
	if (g_Live && !g_Over)
		set_task(0.2, "task_roundend")
}

public task_roundend()
{
	if (!g_Live || g_Over)
		return
	new won = g_RoundWin
	g_RoundWin = -1
	// contracts that count rounds
	for (new c = 0; c < g_CtN; c++)
	{
		if (equal(g_CtKind[c], "pistol") && won == 0 && (g_Round == 1 || g_Round == half_first()))
			ct_add(c)
		else if (equal(g_CtKind[c], "siteheld") && won == 0 && clan_side(0) == CS_TEAM_CT && !site_planted(g_CtWho[c]))
			ct_add(c)
		else if (equal(g_CtKind[c], "multi"))
		{
			for (new p = 1; p < MAXP; p++)
				if (g_RoundKills[p] >= 3 && is_user_connected(p) && clan_of(p) == 0 && is_who(p, g_CtWho[c]))
				{
					ct_add(c)
					break
				}
		}
	}
	// multi-kills and aces for the result
	for (new p = 1; p < MAXP; p++)
	{
		if (!is_user_connected(p) || g_RoundKills[p] < 3)
			continue
		if (g_MultiN < sizeof g_MultiRound)
		{
			g_MultiRound[g_MultiN] = g_Round
			get_user_name(p, g_MultiName[g_MultiN], 31)
			g_MultiKills[g_MultiN] = g_RoundKills[p]
			g_MultiN++
		}
	}
	end_clutch(true, g_ClutchClan >= 0 && won == g_ClutchClan)
	write_live()
}

new g_HalfFirst = 16
half_first() { return g_HalfFirst; }

CsTeams:clan_side(c)
{
	for (new p = 1; p < MAXP; p++)
		if (is_user_connected(p) && clan_of(p) == c)
		{
			new CsTeams:t = cs_get_user_team(p)
			if (t == CS_TEAM_T || t == CS_TEAM_CT)
				return t
		}
	return CS_TEAM_UNASSIGNED
}

bool:site_planted(const letter[])
{
	if (!g_Planted)
		return false
	if (!letter[0] || g_PlantSite < 0)
		return true
	return equali(g_SiteLetter[g_PlantSite], letter) ? true : false
}

public ev_planted()
{
	new id = get_loguser_index()
	g_Planted = 1
	g_PlantSite = -1
	if (id && g_SiteN)
	{
		new Float:o[3], Float:best = 99999.0
		pev(id, pev_origin, o)
		for (new s = 0; s < g_SiteN; s++)
		{
			new Float:d = get_distance_f(o, g_SitePos[s])
			if (d < best)
			{
				best = d
				g_PlantSite = s
			}
		}
	}
	if (id && clan_of(id) == 0)
		for (new c = 0; c < g_CtN; c++)
			if (equal(g_CtKind[c], "plant") && is_who(id, g_CtWho[c]))
				ct_add(c)
}

public ev_defused()
{
	new id = get_loguser_index()
	if (id && clan_of(id) == 0)
		for (new c = 0; c < g_CtN; c++)
			if (equal(g_CtKind[c], "defuse") && is_who(id, g_CtWho[c]))
				ct_add(c)
}

get_loguser_index()
{
	new arg[96], name[32]
	read_logargv(0, arg, charsmax(arg))
	parse_loguser(arg, name, charsmax(name))
	return get_user_index(name)
}

public ev_flash(id)
{
	new Float:dur = float(read_data(1) + read_data(2)) / 4096.0
	g_BlindUntil[id] = get_gametime() + floatmin(dur, 6.0)
}

// ---- kills ---------------------------------------------------------------------------------------

public ev_death()
{
	new killer = read_data(1), victim = read_data(2), hs = read_data(3)
	new weapon[24]
	read_data(4, weapon, charsmax(weapon))
	new Float:now = get_gametime()
	occupy(0, LSO_FEED, LSO_SECS[LSO_FEED])
	if (g_Lv[F_QUAKE])
		occupy(0, LSO_MISCKILL, LSO_SECS[LSO_MISCKILL])
	if (!g_Live || g_Over || g_Freeze)
		return
	g_DeathAt[victim] = now
	g_KilledBy[victim] = killer
	new kc = (killer >= 1 && killer < MAXP) ? clan_of(killer) : -1
	new vc = clan_of(victim)
	new bool:enemy = kc >= 0 && vc >= 0 && kc != vc
	if (enemy)
	{
		g_RoundKills[killer]++
		new first = !g_RoundFirst
		if (first)
			g_RoundFirst = killer
		new bool:flashed = g_BlindUntil[victim] > now
		// a trade: the victim had just killed one of the killer's mates
		new bool:traded = false
		for (new p = 1; p < MAXP; p++)
			if (g_KilledBy[p] == victim && p != killer && now - g_DeathAt[p] <= 3.0 && is_user_connected(p) && clan_of(p) == kc)
				traded = true
		if (kc == 0)
		{
			for (new c = 0; c < g_CtN; c++)
			{
				new bool:who = is_who(killer, g_CtWho[c])
				if (equal(g_CtKind[c], "opening") && first && who
				 || equal(g_CtKind[c], "trade") && traded && who
				 || equal(g_CtKind[c], "flashkill") && flashed && who
				 || equal(g_CtKind[c], "hs") && hs && who)
					ct_add(c)
			}
		}
		milestones(killer, weapon, hs != 0)
		if (g_RoundKills[killer] == 5 && g_AceN < sizeof g_AceRound)
		{
			g_AceRound[g_AceN] = g_Round
			get_user_name(killer, g_AceName[g_AceN], 31)
			g_AceN++
			ms_count(killer, "ace", 1)
		}
	}
	if (g_Clutcher && victim == g_Clutcher)
		stop_tick()
	set_task(0.1, "task_check_clutch")
}

milestones(killer, const weapon[], bool:hs)
{
	ms_count(killer, "kills", 1)
	new k[24]
	formatex(k, charsmax(k), "w:%s", weapon)
	ms_count(killer, k, 1)
	if (hs)
		ms_count(killer, "hs", 1)
	if (equal(weapon, "knife"))
		ms_count(killer, "knife", 1)
}

ms_count(id, const kind[], add)
{
	if (!g_Lv[F_MILESTONES])
		return
	for (new m = 0; m < g_MsN; m++)
	{
		if (!equal(g_MsKind[m], kind) || !is_who(id, g_MsWho[m]))
			continue
		g_MsCount[m] += add
		if (!g_MsFired[m] && g_MsBefore[m] + g_MsCount[m] >= g_MsMark[m])
		{
			g_MsFired[m] = true
			new t[2 * TXT + 2]
			formatex(t, charsmax(t), "%s^n%s", g_MsTitle[m], g_MsSub[m])
			queue_text(LSR_TOAST, LSP_NORMAL, 0xFFCC33, 3.0, 12.0, t, 0xD8C070)
		}
	}
}

ct_add(c)
{
	if (!g_Lv[F_CONTRACTS] || g_CtDone[c])
		return
	g_CtCount[c]++
	if (g_CtCount[c] >= g_CtTarget[c])
	{
		g_CtDone[c] = true
		new t[2 * TXT + 2]
		formatex(t, charsmax(t), "%s^n%s", g_CtDoneText[c], g_CtReward[c])
		queue_text(LSR_TOAST, LSP_NORMAL, 0x99FF99, 3.5, 15.0, t, 0x8FC88F)
	}
	write_live()
}

// ---- clutch (moment 6) ---------------------------------------------------------------------------

public task_check_clutch()
{
	if (!g_Lv[F_CLUTCH] || !g_Live || g_Over || g_Freeze || g_Clutcher)
		return
	new alive[2], last[2]
	for (new p = 1; p < MAXP; p++)
	{
		if (!is_user_alive(p))
			continue
		new c = clan_of(p)
		if (c < 0)
			continue
		alive[c]++
		last[c] = p
	}
	for (new c = 0; c < 2; c++)
	{
		if (alive[c] == 1 && alive[1 - c] >= 2)
		{
			g_Clutcher = last[c]
			g_ClutchVs = alive[1 - c]
			g_ClutchClan = c
			start_clutch()
			return
		}
	}
}

start_clutch()
{
	new name[32], t[80]
	get_user_name(g_Clutcher, name, charsmax(name))
	formatex(t, charsmax(t), "1 v %d^n%s", g_ClutchVs, name)
	queue_text(LSR_BANNER, LSP_HIGH, 0xFFFFFF, 3.0, 4.0, t, g_ClutchClan == 0 ? 0x99CCFF : 0xFF8080)
	// the tension cue (Full), and the dead talk (Standard and up); Focused: the callout only
	if (g_Lv[F_CLUTCH] >= 3 && g_Has[4] && !g_Mute)
	{
		engfunc(EngFunc_EmitAmbientSound, 0, Float:{0.0, 0.0, 0.0}, SND_TICK, 0.55, ATTN_NONE, 0, PITCH_NORM)
		g_Tick = true
	}
	if (g_Lv[F_CLUTCH] >= 2)
		dead_chat(0)
}

stop_tick()
{
	if (g_Tick)
		engfunc(EngFunc_EmitAmbientSound, 0, Float:{0.0, 0.0, 0.0}, SND_TICK, 0.0, ATTN_NONE, SND_STOP, PITCH_NORM)
	g_Tick = false
}

end_clutch(bool:ended, bool:won)
{
	stop_tick()
	if (!g_Clutcher)
		return
	if (ended)
	{
		new name[32]
		get_user_name(g_Clutcher, name, charsmax(name))
		if (g_ClutchLogN < sizeof g_ClutchLog)
		{
			new i = g_ClutchLogN++
			g_ClutchLog[i][0] = g_Round
			g_ClutchLog[i][1] = g_ClutchClan
			g_ClutchLog[i][2] = g_ClutchVs
			copy(g_ClutchName[i], 31, name)
			g_ClutchWon[i] = won
		}
		if (won)
		{
			new t[96]
			formatex(t, charsmax(t), "%L", LANG_SERVER, "CF_CLUTCH_WON", name, g_ClutchVs)
			queue_text(LSR_BANNER, LSP_HIGH, 0xFFCC33, 3.0, 3.0, t)
			if (g_ClutchClan == 0)
				for (new c = 0; c < g_CtN; c++)
					if (equal(g_CtKind[c], "clutch") && is_who(g_Clutcher, g_CtWho[c]))
						ct_add(c)
			ms_count(g_Clutcher, "clutch", 1)
		}
		if (g_Lv[F_CLUTCH] >= 2)
			dead_chat(won ? 1 : 2)
	}
	g_Clutcher = 0
}

// the dead talk in character (the game shows dead chat to the dead only): 0 during, 1 won, 2 lost
dead_chat(what)
{
	// (career_feel.ini's dead lines keep "{n}" for the clutcher: the app picks them before the night,
	// so only now is it known who that is: "nt {n}" is "nt Nap" for [bH]Nap)
	new clutcher[32]
	if (g_Clutcher && is_user_connected(g_Clutcher))
	{
		new full[32]
		get_user_name(g_Clutcher, full, charsmax(full))
		lsf_bare(full, clutcher, charsmax(clutcher))
	}
	new said = 0
	for (new d = 0; d < g_DdN && said < 3; d++)
	{
		new id = by_name(g_DdBot[d])
		if (!id || !is_user_bot(id) || is_user_alive(id))
			continue
		// the clutcher's mates root for him; the others watch
		new line[TXT]
		new bool:mate = clan_of(id) == g_ClutchClan
		if (what == 0)
		{
			if (!mate)
				continue
			copy(line, charsmax(line), g_DdDuring[d])
		}
		else if (what == 1)
			copy(line, charsmax(line), mate ? g_DdWon[d] : g_DdLost[d])
		else
			copy(line, charsmax(line), mate ? g_DdLost[d] : g_DdWon[d])
		// ("{n}" is the clutcher to his mates; a line of the other side's about him isn't theirs to say)
		if (contain(line, "{n}") != -1)
		{
			if (!mate || !clutcher[0])
				continue
			replace_string(line, charsmax(line), "{n}", clutcher)
		}
		// ("{left}": how many the clutcher still has against him, as the scoreboard shows it, not a
		// written "1 left" when 3 are: 2026-12-18)
		if (contain(line, "{left}") != -1)
		{
			new them = clutch_left()
			if (!them)
				continue
			replace_string(line, charsmax(line), "{left}", fmt("%d", them))
		}
		if (!line[0])
			continue
		bot_say_later(id, line, 0.8 + 1.4 * float(said) + random_float(0.0, 0.6))
		said++
	}
}

// the living on the other side from the clutcher (0: no clutch, or nobody left)
clutch_left()
{
	if (!g_Clutcher || !is_user_connected(g_Clutcher))
		return 0
	new t = get_user_team(g_Clutcher), n
	if (t != 1 && t != 2)
		return 0
	for (new i = 1; i <= MaxClients; i++)
		if (is_user_alive(i) && get_user_team(i) == 3 - t)
			n++
	return n
}

new g_SayBot[64], g_SayText[64][TXT], g_SayN
bot_say_later(id, const text[], Float:delay)
{
	new n = g_SayN % sizeof g_SayBot
	g_SayN++
	g_SayBot[n] = get_user_userid(id)
	copy(g_SayText[n], TXT - 1, text)
	set_task(delay, "task_bot_say", TASK_SAY + n)
}

public task_bot_say(taskid)
{
	new n = taskid - TASK_SAY
	new id = find_player("k", g_SayBot[n])
	if (id && is_user_bot(id) && say_ok(id, g_SayText[n]))
	{
		if (g_HudLog)
			log_amx("[feelhud] say %d %s", id, g_SayText[n])
		engclient_cmd(id, "say", g_SayText[n])
	}
}

// Never a line with a slot nobody filled ("{n} is a god"): let go, and the log says so (ls_placeholder.inc)
bool:say_ok(id, const text[])
{
	new at = ls_placeholder_at(text)
	if (at < 0)
		return true
	new name[32], slot[LS_SLOT_MAX + 3]
	get_user_name(id, name, charsmax(name))
	ls_placeholder_word(text, at, slot, charsmax(slot))
	log_amx("[careerfeel] %s's line has %s nobody filled in, not said: ^"%s^"", name, slot, text)
	return false
}

// ---- HLTV viewers (moment 5) -----------------------------------------------------------------

bool:hltv_shown()
{
	return g_HltvBase > 0 && (g_Lv[F_HLTV] >= 2 || g_Lv[F_HLTV] == 1 && g_Big)
}

public task_hltv()
{
	if (!g_Live || g_Over || !g_HltvBase)
		return
	// invented numbers (never real HLTV): the base, more when it's close and late, a little drift
	new diff = abs(g_Score[0] - g_Score[1])
	new Float:close = diff <= 2 ? 1.25 : (diff <= 4 ? 1.1 : 0.92)
	new Float:late = 1.0 + floatmin(float(g_Round) / 30.0, 1.0) * 0.35
	new Float:big = g_Big ? 1.2 : 1.0
	new target = floatround(float(g_HltvBase) * close * late * big)
	g_HltvLast = g_Hltv
	g_Hltv = max(1, g_Hltv + (target - g_Hltv) / 3 + random_num(-g_HltvBase / 40 - 1, g_HltvBase / 40 + 1))
	if (g_Hltv > g_HltvPeak)
		g_HltvPeak = g_Hltv
	if (g_HltvSampleN < sizeof g_HltvSamples)
	{
		g_HltvSamples[g_HltvSampleN][0] = g_Round
		g_HltvSamples[g_HltvSampleN][1] = g_Hltv
		g_HltvSampleN++
	}
	write_live()
}

// ---- gm_scrim's calls (moment 7) ------------------------------------------------------------

// 1 tonight is a Career night with the game feel on (gm_scrim routes its HUD lines here)
public feel_active(a, b, c, d, e, f)
{
	return g_On ? 1 : 0
}

// how many restarts the match goes live with (lo3), 0: gm_scrim's own one
public feel_lo3(a, b, c, d, e, f)
{
	return g_On && g_Lv[F_MATCHINFO] ? 3 : 0
}

// each of the three restarts, said big as it happens: LIVE ON 3, LIVE ON 2, LIVE ON 1, then
// feel_live's LIVE! LIVE! LIVE! (only a chat line before, the restarts looked like the game
// misbehaving). Held 1.5 s, about the restarts' pace, and waiting up to 9 s for room: the warmup's
// kill feed keeps the place taken for up to 6 s after its last kill (its box meets ours), and
// LIVE ON 3 ran out waiting at 6 s (bench, 2026-12-11)
public feel_lo3_step(n, b, c, d, e, f)
{
	if (!g_On)
		return 0
	new left = clamp(4 - n, 1, 3)
	new t[TXT]
	formatex(t, charsmax(t), "%L", LANG_SERVER, "CF_LO3_HUD", left)
	queue_text(LSR_MATCH, LSP_TOP, 0x33FF33, 1.5, 9.0, t)
	tag_chat("%L", LANG_SERVER, "CF_LO3_CHAT", left, n, 3)
	if (g_HudLog)
	{
		new Float:now = get_gametime()
		log_amx("[feelhud] lo3 step %d t=%.2f queue %d busy %.2f %.2f %.2f", n, now, g_QN, g_RegBusy[0] - now, g_RegBusy[1] - now, g_RegBusy[2] - now)
		for (new o = 0; o < LSO_COUNT; o++)
			if (g_OccUntil[0][o] > now)
				log_amx("[feelhud] lo3 step %d: occupied %d for %.2f", n, o, g_OccUntil[0][o] - now)
	}
	return 1
}

public feel_live(a, b, c, d, e, f)
{
	if (!g_On)
		return 0
	g_Live = true
	g_Over = false
	g_Round = 0
	g_Score[0] = g_Score[1] = 0
	new t[3 * TXT]
	formatex(t, charsmax(t), "%L^n%L^n%L", LANG_SERVER, "CF_LIVE_1", LANG_SERVER, "CF_LIVE_2", LANG_SERVER, "CF_LIVE_3")
	queue_text(LSR_MATCH, LSP_TOP, 0x33FF33, 5.0, 8.0, t, 0xB6FFB6)
	tag_chat("%L", LANG_SERVER, "CF_LIVE_CHAT")
	remove_task(TASK_HLTV)
	if (g_HltvBase)
		set_task(20.0, "task_hltv", TASK_HLTV, _, _, "b")
	write_live()
	return 1
}

// a live round starts (freeze time): s0 your clan's score, need the rounds that win it now,
// ot 0 regulation / 1 an overtime's first round / 2 in overtime, maxr the regulation rounds
new g_OtN
public feel_round(round, s0, s1, need, ot, maxr)
{
	if (!g_On)
		return 0
	g_Live = true
	g_Round = round
	g_Score[0] = s0
	g_Score[1] = s1
	g_HalfFirst = maxr / 2 + 1
	if (!g_Lv[F_MATCHINFO])
		return 1
	new t[2 * TXT]
	// overtime: its first round
	if (ot == 1)
	{
		g_OtN++
		formatex(t, charsmax(t), "%L^n%L", LANG_SERVER, "CF_OVERTIME", LANG_SERVER, "CF_OVERTIME_SUB", s0, s1)
		queue_text(LSR_MATCH, LSP_HIGH, 0xFFCC33, 4.0, 6.0, t, 0xF0D890)
		tag_chat("%L", LANG_SERVER, "CF_OVERTIME_CHAT", g_OtN)
		write_live()
		return 1
	}
	if (need > 0 && (s0 == need - 1 || s1 == need - 1))
	{
		formatex(t, charsmax(t), "%L^n%s", LANG_SERVER, "CF_MATCH_POINT", score_line(s0, s1))
		queue_text(LSR_MATCH, LSP_HIGH, 0xFF4040, 4.0, 6.0, t, 0xFFB0A0)
	}
	write_live()
	return 1
}

// "Basement Heroes 15 - 12 Night Shift", or with short names when that's too wide for MATCH
// (it must stay clear of the kill feed on the right and the corner on the left at 800x600)
score_line(s0, s1)
{
	new out[TXT]
	formatex(out, charsmax(out), "%s %d - %d %s", g_Clan[0], s0, s1, g_Clan[1])
	if (lshud_width(out) > 0.34)
	{
		new a[8], b[8]
		initials(g_Clan[0], a, charsmax(a))
		initials(g_Clan[1], b, charsmax(b))
		formatex(out, charsmax(out), "%s %d - %d %s", a, s0, s1, b)
	}
	return out
}

initials(const name[], out[], len)
{
	new k = 0
	for (new i = 0; name[i] && k < len; i++)
		if ((i == 0 || name[i - 1] == ' ') && name[i] != ' ')
			out[k++] = name[i]
	out[k] = 0
	if (k < 2)
		copy(out, len, name)
}

// the knife round's winners keep or swap: chat in the league's style
public feel_knife(clan, side, b, c, d, e)
{
	if (!g_On || !g_Lv[F_MATCHINFO])
		return 0
	tag_chat("%L", LANG_SERVER, side == 1 ? "CF_KNIFE_KEEP_T" : "CF_KNIFE_KEEP_CT", g_Clan[clamp(clan, 0, 1)])
	return 1
}

// Quake sounds tonight (a pub night with the add-on set up): gm_scrim keeps miscstats
public feel_quake(a, b, c, d, e, f)
{
	return g_On && g_Lv[F_QUAKE] ? 1 : 0
}

tag_chat(const fmt[], any:...)
{
	new msg[190]
	vformat(msg, charsmax(msg), fmt, 2)
	client_print_color(0, print_team_default, "^4[%s]^1 %s", g_Tag, msg)
}

// ---- the end (moments 1, 2, 3, 4) ----------------------------------------------------------

// gm_scrim: the match is over (won: your clan 0, theirs 1, -1 a draw). 1: we do the end
public feel_over(won, s0, s1, d, e, f)
{
	if (!g_On || g_Over)
		return 0
	g_Over = true
	g_Won = won
	g_Score[0] = s0
	g_Score[1] = s1
	remove_task(TASK_HLTV)
	end_clutch(false, false)
	stop_tick()
	// one step after another: trophy, ritual (or the plain line), report, goodbyes
	g_EndStep = 0
	g_EndTrophy = g_Final && won == 0 && g_Lv[F_TROPHY]
	set_task(0.5, "end_next", TASK_END + 40)
	write_result()
	return 1
}

// the next step of the end of the match
public end_next()
{
	remove_task(TASK_END + 41)
	for (;;)
	{
		g_EndStep++
		if (g_EndStep == 1 && g_EndTrophy)
		{
			task_trophy()
			// (task_light goes on to the next step)
			set_task(25.0, "end_next", TASK_END + 41)
			return
		}
		if (g_EndStep == 2)
		{
			if (ritual_tonight())
			{
				g_CountdownOn = false
				task_ritual()
				set_task(13.0, "task_ritual_force", TASK_END + 42)
				set_task(25.0, "end_next", TASK_END + 41)
			}
			else
			{
				new line[TXT]
				over_line(g_Won, line, charsmax(line))
				queue_text(LSR_MATCH, LSP_TOP, 0xFFDC50, 6.0, 10.0, line)
				set_task(2.0, "end_next", TASK_END + 41)
			}
			return
		}
		if (g_EndStep == 3 && g_Lv[F_REPORT])
		{
			task_report()
			set_task(1.5, "end_next", TASK_END + 41)
			return
		}
		if (g_EndStep == 4)
		{
			task_leave_start()
			return
		}
		if (g_EndStep > 4)
			return
	}
}

// the ritual's line never got its turn: the countdown goes on without it
public task_ritual_force()
{
	if (!g_CountdownOn)
		ritual_countdown()
}

bool:ritual_tonight()
{
	return g_Lv[F_RITUAL] >= 2 || g_Lv[F_RITUAL] == 1 && !equal(g_Night, "scrim") && !equal(g_Night, "pub") && !equal(g_Night, "tryout")
}

over_line(won, out[], len)
{
	if (won < 0)
		formatex(out, len, "%L", LANG_SERVER, "CF_OVER_DRAW", g_Clan[0], g_Score[0], g_Score[1], g_Clan[1])
	else
		formatex(out, len, "%L", LANG_SERVER, "CF_OVER", g_Clan[0], g_Score[0], g_Score[1], g_Clan[1])
}

// 1. everyone frozen, TAB up, a countdown, the shutter and a white flash, the scrapbook line
public task_ritual()
{
	new line[TXT], t[2 * TXT + 4]
	over_line(g_Score[0] > g_Score[1] ? 0 : (g_Score[0] < g_Score[1] ? 1 : -1), line, charsmax(line))
	formatex(t, charsmax(t), "%s^n%L", line, LANG_SERVER, "CF_RITUAL_FREEZE")
	// (everyone is frozen: it may wait for the last kills to leave the corner)
	queue_text(LSR_BANNER, LSP_TOP, 0xFFD23C, 3.4, 12.0, t, -1, TAG_RITUAL)
}

ritual_countdown()
{
	if (g_CountdownOn)
		return
	g_CountdownOn = true
	remove_task(TASK_END + 42)
	for (new p = 1; p < MAXP; p++)
		if (is_user_connected(p) && !is_user_bot(p))
			client_cmd(p, "+showscores")
	set_task(1.2, "task_ritual_n", TASK_END + 10 + 2)
	set_task(2.3, "task_ritual_n", TASK_END + 10 + 1)
	set_task(3.6, "task_ritual_click", TASK_END + 20)
	set_task(5.6, "task_ritual_done", TASK_END + 21)
}

public task_ritual_n(taskid)
{
	new n = taskid - TASK_END - 10
	new t[64]
	formatex(t, charsmax(t), "%d...", n)
	// (on the countdown's own line, under the first: TOAST is free while frozen)
	queue_text(LSR_TOAST, LSP_TOP, 0xFFD23C, 0.6, 1.5, t)
}

public task_ritual_click()
{
	g_Ritual = true
	for (new p = 1; p < MAXP; p++)
	{
		if (!is_user_connected(p) || is_user_bot(p))
			continue
		if (g_Has[0] && !g_Mute)
			emit_sound(p, CHAN_STATIC, SND_SHUTTER, 1.0, ATTN_NONE, 0, PITCH_NORM)
		message_begin(MSG_ONE, g_MsgScreenFade, _, p)
		write_short(1 << 10)     // 0.25 s
		write_short(1 << 9)
		write_short(0)           // FFADE_IN
		write_byte(255)
		write_byte(255)
		write_byte(255)
		write_byte(230)
		message_end()
	}
}

public task_ritual_done()
{
	new t[2 * TXT]
	formatex(t, charsmax(t), "%L^n%L", LANG_SERVER, "CF_SCRAPBOOK", LANG_SERVER, "CF_SCRAPBOOK_WHERE")
	queue_text(LSR_TOAST, LSP_TOP, 0x99FF99, 3.0, 4.0, t, 0x7FB07F)
	for (new p = 1; p < MAXP; p++)
		if (is_user_connected(p) && !is_user_bot(p))
			client_cmd(p, "-showscores")
	write_result()
	set_task(1.0, "end_next", TASK_END + 41)
}

// 2. the match report: the app's page, or a short text version
public task_report()
{
	for (new id = 1; id < MAXP; id++)
	{
		if (!is_user_connected(id) || is_user_bot(id) || is_user_hltv(id))
			continue
		if (g_ReportUrl[0] && report_link_for(id))
			query_client_cvar(id, "cl_disablehtmlmotd", "cb_motd")
		else
			motd_text(id)
	}
}

// Whether this person may open the report's link (always, unless the night says only the host can)
bool:report_link_for(id)
{
	if (!g_ReportOnly)
		return true
	if (g_ReportFor[0])
	{
		new auth[44]
		get_user_authid(id, auth, charsmax(auth))
		if (equali(auth, g_ReportFor))
			return true
	}
	if (g_ReportLocal)
	{
		new ip[24]
		get_user_ip(id, ip, charsmax(ip), 1)
		if (equal(ip, "127.", 4) || equal(ip, "loopback"))
			return true
	}
	return false
}

public cb_motd(id, const cvar[], const value[])
{
	if (!is_user_connected(id))
		return
	if (equal(value, "1"))
		motd_text(id)
	else
	{
		new title[64]
		report_title(title, charsmax(title))
		// (sent as it is: show_motd would open the link as a file, and a listen server's game stops
		// on the ':' in it - the 2.0 Career match end crash; ls_motd_send.inc)
		ls_motd_send(id, g_ReportUrl, title)
		copy(g_ReportHow, charsmax(g_ReportHow), "url")
		write_result()
	}
}

// The report window's title. The game shows only REPORT_TITLE_MAX bytes of it (it goes as the server's name:
// "Match report: Ascension vs Hiis" on the r64 bench), so: "Match report: A vs B" when that fits, else
// "A vs B", else both again with initials for names of two words or more ("Velocity Gaming" -> "VG"),
// and last "A vs B" cut at a whole character - a title is never cut in the middle of a name it could show.
#define REPORT_TITLE_MAX 31
report_title(title[], len)
{
	new a[32], b[32]
	initials(g_Clan[0], a, charsmax(a))
	initials(g_Clan[1], b, charsmax(b))
	formatex(title, len, "%L", LANG_SERVER, "CF_REPORT_TITLE", g_Clan[0], g_Clan[1])
	if (strlen(title) <= REPORT_TITLE_MAX)
		return
	formatex(title, len, "%s vs %s", g_Clan[0], g_Clan[1])
	if (strlen(title) <= REPORT_TITLE_MAX)
		return
	formatex(title, len, "%L", LANG_SERVER, "CF_REPORT_TITLE", a, b)
	if (strlen(title) <= REPORT_TITLE_MAX)
		return
	formatex(title, len, "%s vs %s", a, b)
	if (strlen(title) <= REPORT_TITLE_MAX)
		return
	// (cut on a character's first byte, never inside a UTF-8 sequence)
	new n = REPORT_TITLE_MAX
	while (n > 0 && (title[n] & 0xC0) == 0x80)
		n--
	title[n] = 0
}

// the text version (an inline MOTD holds about 1,536 bytes): score, the players, the contracts
motd_text(id)
{
	new buf[1400], n = 0
	n += formatex(buf[n], charsmax(buf) - n, "%s %d : %d %s^n^n", g_Clan[0], g_Score[0], g_Score[1], g_Clan[1])
	for (new c = 0; c < 2 && n < sizeof buf - 120; c++)
	{
		n += formatex(buf[n], charsmax(buf) - n, "%s^n", g_Clan[c])
		for (new p = 1; p < MAXP && n < sizeof buf - 80; p++)
		{
			if (!is_user_connected(p) || clan_of(p) != c)
				continue
			new name[32]
			get_user_name(p, name, charsmax(name))
			n += formatex(buf[n], charsmax(buf) - n, "  %-22s %3d / %d^n", name, get_user_frags(p), cs_get_user_deaths(p))
		}
		n += formatex(buf[n], charsmax(buf) - n, "^n")
	}
	for (new c = 0; c < g_CtN && g_Lv[F_CONTRACTS] && n < sizeof buf - 140; c++)
		n += formatex(buf[n], charsmax(buf) - n, "%L^n", LANG_SERVER, g_CtDone[c] ? "CF_CONTRACT_ROW_DONE" : "CF_CONTRACT_ROW", g_CtText[c], min(g_CtCount[c], g_CtTarget[c]), g_CtTarget[c])
	n += formatex(buf[n], charsmax(buf) - n, "^n%L", LANG_SERVER, "CF_REPORT_IN_APP")
	new title[64]
	report_title(title, charsmax(title))
	ls_motd_send(id, buf, title)
	copy(g_ReportHow, charsmax(g_ReportHow), "text")
	write_result()
}

// a leave entry's line (1 or 2) for how his clan did tonight
leave_line(l, which, out[], len)
{
	copy(out, len, which == 1 ? g_LvLine1[l] : g_LvLine2[l])
	new id = by_name(g_LvBot[l])
	if (!id || g_Won < 0 || clan_of(id) == g_Won)
		return
	for (new k = 0; k < g_LlN; k++)
		if (equal(g_LlBot[k], g_LvBot[l]))
		{
			copy(out, len, which == 1 ? g_LlLine1[k] : g_LlLine2[k])
			return
		}
}

// 3. the gg wave, then one by one, IRC style
public task_leave_start()
{
	if (!g_LvN || !g_Lv[F_LEAVE])
	{
		// gm_scrim's own goodbyes (it left them to us tonight)
		if (callfunc_begin("feel_leave_plain", "gm_scrim.amxx") == 1)
			callfunc_end()
		set_task(45.0, "task_night_done", TASK_END + 50)
		return
	}
	new Float:t = 0.4
	for (new l = 0; l < g_LvN; l++)
	{
		new id = by_name(g_LvBot[l])
		if (!id || !is_user_bot(id))
			continue
		new line[TXT]
		leave_line(l, 1, line, charsmax(line))
		if (line[0])
		{
			bot_say_later(id, line, t)
			t += random_float(0.5, 1.3)
		}
	}
	// then the quits, every few seconds
	new Float:q = t + 2.5
	for (new l = 0; l < g_LvN; l++)
	{
		set_task(q, "task_quit", TASK_LEAVE + l)
		q += random_float(2.5, 4.5)
	}
	set_task(q + 3.0, "task_night_done", TASK_END + 50)
}

// the goodbyes are over: the night's things leave the map (the trophy, banners, sprays, the crowd)
public task_night_done()
{
	undo_all()
	for (new p = 1; p < MAXP; p++)
		if (is_user_connected(p) && !is_user_bot(p))
			ClearSyncHud(p, g_SyncCorner)
	if (g_HudLog)
		log_amx("[feelhud] night done: entities removed, loops stopped")
}

public task_quit(taskid)
{
	new l = taskid - TASK_LEAVE
	new id = by_name(g_LvBot[l])
	if (!id || !is_user_bot(id))
		return
	new line[TXT]
	leave_line(l, 2, line, charsmax(line))
	if (line[0] && g_Lv[F_LEAVE] >= 2 && say_ok(id, line))
		engclient_cmd(id, "say", line)
	set_task(0.9, "task_quit_now", TASK_LEAVE + 50 + l)
}

public task_quit_now(taskid)
{
	new l = taskid - TASK_LEAVE - 50
	new id = by_name(g_LvBot[l])
	if (!id || !is_user_bot(id))
		return
	client_print_color(0, print_team_grey, "^3* %s disconnected (Quit: %s)", g_LvBot[l], g_Lv[F_LEAVE] >= 2 ? g_LvQuit[l] : "")
	new left = 0
	for (new i = 1; i < MAXP; i++)
		if (is_user_connected(i) && is_user_bot(i))
			left++
	set_cvar_num("bot_quota", max(0, left - 1))
	if (g_HudLog)
		log_amx("[feelhud] quit %s (Quit: %s)", g_LvBot[l], g_LvQuit[l])
	server_cmd("kick #%d", get_user_userid(id))
	g_Left++
	write_result()
}

// 4. the trophy: at the person's feet with the winners around it, the cheer, fireworks at a
// LAN, then the room goes dark and the clan's logo stays
public task_trophy()
{
	g_TrophyShown = true
	new id = the_human()
	new Float:o[3], Float:ang[3], Float:fwd[3]
	if (id)
	{
		pev(id, pev_origin, o)
		pev(id, pev_v_angle, ang)
	}
	ang[0] = 0.0
	engfunc(EngFunc_MakeVectors, ang)
	global_get(glb_v_forward, fwd)
	new Float:spot[3]
	spot[0] = o[0] + fwd[0] * 120.0
	spot[1] = o[1] + fwd[1] * 120.0
	spot[2] = o[2]
	floor_at(spot)
	if (g_Has[5])
	{
		g_Trophy = make_ent("info_target", "ls_feel_trophy")
		if (g_Trophy)
		{
			engfunc(EngFunc_SetModel, g_Trophy, MDL_TROPHY)
			engfunc(EngFunc_SetOrigin, g_Trophy, spot)
			new Float:face[3]
			face[1] = ang[1] + 180.0
			set_pev(g_Trophy, pev_angles, face)
			set_pev(g_Trophy, pev_solid, SOLID_NOT)
			set_pev(g_Trophy, pev_movetype, MOVETYPE_NONE)
			set_pev(g_Trophy, pev_sequence, 0)
			set_pev(g_Trophy, pev_framerate, 1.0)
		}
	}
	gather_winners(spot, ang)
	new t[2 * TXT + 4]
	formatex(t, charsmax(t), "%s^n%s", g_TrophyTitle[0] ? g_TrophyTitle : g_Clan[0], g_TrophySub)
	queue_text(LSR_BANNER, LSP_TOP, 0xFFCC33, 5.5, 12.0, t, 0xD8B860, TAG_TROPHY)
	new bool:lan = equal(g_Night, "lan") ? true : false
	if (g_Lv[F_TROPHY] >= 2 && !g_Mute)
	{
		new snd = lan && g_Has[2] ? 2 : (g_Has[1] ? 1 : 0)
		if (snd)
			for (new p = 1; p < MAXP; p++)
				if (is_user_connected(p) && !is_user_bot(p))
					emit_sound(p, CHAN_STATIC, snd == 2 ? SND_CHEER_LAN : SND_CHEER, 1.0, ATTN_NONE, 0, PITCH_NORM)
	}
	if (lan && g_Lv[F_TROPHY] >= 3 && g_FwN)
	{
		g_FxLeft = 9
		g_FxSpot = spot
		set_task(0.3, "task_fireworks", TASK_FX)
	}
}

public task_fireworks()
{
	if (g_FxLeft-- <= 0)
		return
	new Float:p[3]
	p[0] = g_FxSpot[0] + random_float(-260.0, 260.0)
	p[1] = g_FxSpot[1] + random_float(-260.0, 260.0)
	p[2] = g_FxSpot[2] + random_float(180.0, 320.0)
	new spr = g_FwSpr[random(g_FwN)]
	// a burst: sparks, a glowing ball and a ring of small trails falling
	message_begin(MSG_BROADCAST, SVC_TEMPENTITY)
	write_byte(TE_SPRITETRAIL)
	engfunc(EngFunc_WriteCoord, p[0])
	engfunc(EngFunc_WriteCoord, p[1])
	engfunc(EngFunc_WriteCoord, p[2])
	engfunc(EngFunc_WriteCoord, p[0])
	engfunc(EngFunc_WriteCoord, p[1])
	engfunc(EngFunc_WriteCoord, p[2] + 20.0)
	write_short(spr)
	write_byte(40)    // count
	write_byte(20)    // life
	write_byte(3)     // scale
	write_byte(60)    // speed
	write_byte(40)    // random speed
	message_end()
	message_begin(MSG_BROADCAST, SVC_TEMPENTITY)
	write_byte(TE_SPARKS)
	engfunc(EngFunc_WriteCoord, p[0])
	engfunc(EngFunc_WriteCoord, p[1])
	engfunc(EngFunc_WriteCoord, p[2])
	message_end()
	set_task(random_float(0.35, 0.7), "task_fireworks", TASK_FX)
}

// the winners (your clan) stand around the trophy, frozen
gather_winners(const Float:spot[3], const Float:ang[3])
{
	new n = 0
	for (new p = 1; p < MAXP; p++)
	{
		if (!is_user_connected(p) || !is_user_bot(p) || clan_of(p) != 0)
			continue
		if (!is_user_alive(p))
			ExecuteHamB(Ham_CS_RoundRespawn, p)
		if (!is_user_alive(p))
			continue
		// in an arc behind the trophy (seen from the person), facing the person
		new Float:a = ang[1] + float(n - 2) * 30.0
		new Float:at[3]
		at[0] = spot[0] + floatcos(a, degrees) * 72.0
		at[1] = spot[1] + floatsin(a, degrees) * 72.0
		at[2] = spot[2] + 37.0
		if (hull_free(at, p))
		{
			engfunc(EngFunc_SetOrigin, p, at)
			new Float:look[3]
			look[1] = ang[1] + 180.0
			set_pev(p, pev_angles, look)
			set_pev(p, pev_v_angle, look)
			set_pev(p, pev_fixangle, 1)
		}
		set_user_godmode(p, 1)
		set_pev(p, pev_flags, pev(p, pev_flags) | FL_FROZEN)
		set_pev(p, pev_velocity, Float:{0.0, 0.0, 0.0})
		n++
	}
}

bool:hull_free(const Float:at[3], skip)
{
	engfunc(EngFunc_TraceHull, at, at, 0, HULL_HUMAN, skip, 0)
	return !get_tr2(0, TR_StartSolid) && !get_tr2(0, TR_AllSolid) && get_tr2(0, TR_InOpen)
}

floor_at(Float:v[3])
{
	new Float:down[3]
	down[0] = v[0]
	down[1] = v[1]
	down[2] = v[2] - 400.0
	engfunc(EngFunc_TraceLine, v, down, IGNORE_MONSTERS, 0, 0)
	new Float:f
	get_tr2(0, TR_flFraction, f)
	if (f < 1.0)
		get_tr2(0, TR_vecEndPos, v)
}

make_ent(const cls[], const name[])
{
	if (g_EntN >= sizeof g_Ents)
		return 0
	new e = engfunc(EngFunc_CreateNamedEntity, engfunc(EngFunc_AllocString, cls))
	if (!pev_valid(e))
		return 0
	set_pev(e, pev_classname, name)
	g_Ents[g_EntN++] = e
	return e
}

// the room goes dark (light style), a camera looks at the floor, the logo glows in front of it
public task_dark()
{
	new id = the_human()
	if (!id)
	{
		// (nobody to show it to: on with the rest)
		set_task(0.5, "task_light", TASK_END + 32)
		return
	}
	new t[2 * TXT + 4]
	formatex(t, charsmax(t), "%L^n%s", LANG_SERVER, equal(g_Night, "lan") ? "CF_TROPHY_WORLD" : "CF_TROPHY_CHAMPS", g_Season)
	if (g_LogoSpr && g_Has[6])
	{
		new Float:eye[3], Float:vo[3], Float:ang[3], Float:fwd[3]
		pev(id, pev_origin, eye)
		pev(id, pev_view_ofs, vo)
		eye[2] += vo[2]
		ang[0] = 35.0     // looking down at the floor: no sky in view
		pev(id, pev_v_angle, fwd)
		ang[1] = fwd[1]
		g_Cam = make_ent("info_target", "ls_feel_camera")
		if (g_Cam)
		{
			engfunc(EngFunc_SetModel, g_Cam, MDL_CAM)
			engfunc(EngFunc_SetOrigin, g_Cam, eye)
			set_pev(g_Cam, pev_angles, ang)
			set_pev(g_Cam, pev_v_angle, ang)
			set_pev(g_Cam, pev_rendermode, kRenderTransTexture)
			set_pev(g_Cam, pev_renderamt, 0.0)
			set_pev(g_Cam, pev_solid, SOLID_NOT)
			set_pev(g_Cam, pev_movetype, MOVETYPE_NONE)
			engfunc(EngFunc_MakeVectors, ang)
			global_get(glb_v_forward, fwd)
			new Float:at[3]
			at[0] = eye[0] + fwd[0] * 72.0
			at[1] = eye[1] + fwd[1] * 72.0
			at[2] = eye[2] + fwd[2] * 72.0
			g_LogoEnt = make_ent("env_sprite", "ls_feel_logo")
			if (g_LogoEnt)
			{
				engfunc(EngFunc_SetModel, g_LogoEnt, g_Logo)
				engfunc(EngFunc_SetOrigin, g_LogoEnt, at)
				set_pev(g_LogoEnt, pev_rendermode, kRenderTransAdd)
				set_pev(g_LogoEnt, pev_renderamt, 255.0)
				set_pev(g_LogoEnt, pev_scale, 0.22)
				set_pev(g_LogoEnt, pev_solid, SOLID_NOT)
				set_pev(g_LogoEnt, pev_movetype, MOVETYPE_NONE)
			}
			engfunc(EngFunc_SetView, id, g_Cam)
		}
	}
	g_Dark = true
	g_DarkStep = 0
	set_task(0.12, "task_dark_step", TASK_END + 31, _, _, "a", 6)
	queue_text(LSR_BANNER, LSP_TOP, 0xFFCC33, 3.5, 6.0, t, 0xD8B860, TAG_DARK)
	// (in case the title never shows: the light comes back anyway)
	set_task(12.0, "task_light", TASK_END + 33)
}

public task_dark_step()
{
	static const STEPS[][] = { "k", "i", "g", "e", "c", "a" }
	engfunc(EngFunc_LightStyle, 0, STEPS[min(g_DarkStep++, sizeof STEPS - 1)])
}

public task_light()
{
	engfunc(EngFunc_LightStyle, 0, "m")
	g_Dark = false
	for (new p = 1; p < MAXP; p++)
		if (is_user_connected(p) && g_Cam)
			engfunc(EngFunc_SetView, p, p)
	if (g_LogoEnt && pev_valid(g_LogoEnt))
		set_pev(g_LogoEnt, pev_effects, pev(g_LogoEnt, pev_effects) | EF_NODRAW)
	remove_task(TASK_END + 33)
	remove_task(TASK_END + 32)
	if (g_Over && g_EndStep == 1)
		set_task(1.0, "end_next", TASK_END + 41)
}

// ---- LAN atmosphere (moment 10) -------------------------------------------------------------

new bool:g_Dressed
public task_lan_dress()
{
	if (!g_Lv[F_LAN] || g_Over)
		return
	if (!g_Dressed)
	{
		g_Dressed = true
		place_banners()
		if (g_HudLog)
			log_amx("[feelhud] lan banners=%d crowd=%d", g_EntN, g_Lv[F_LAN] >= 2 && g_Has[3] && !g_Mute)
		if (g_Lv[F_LAN] >= 2 && g_Has[3] && !g_Mute)
		{
			engfunc(EngFunc_EmitAmbientSound, 0, Float:{0.0, 0.0, 0.0}, SND_CROWD, 0.32, ATTN_NONE, 0, PITCH_NORM)
			g_Crowd = true
		}
	}
	// a bot of yours sprays the clan logo at the round's start, now and then
	if (g_SpraySpr && random_num(0, 2) == 0)
		set_task(random_float(4.0, 9.0), "task_spray")
}

// the event and sponsor banners on walls near the spawns and the middle
place_banners()
{
	new Float:o[3], k = 0
	new const CLS[][] = { "info_player_start", "info_player_deathmatch" }
	for (new c = 0; c < 2 && k < g_BannerN; c++)
	{
		new e = engfunc(EngFunc_FindEntityByString, -1, "classname", CLS[c])
		if (!e)
			continue
		pev(e, pev_origin, o)
		// three walls around each spawn
		for (new dir = 0; dir < 4 && k < g_BannerN; dir++)
		{
			if (!g_BannerSpr[k])
			{
				k++
				continue
			}
			if (banner_on_wall(o, float(dir * 90 + 45 * c), g_Banner[k]))
				k++
		}
	}
}

bool:banner_on_wall(const Float:from[3], Float:yaw, const spr[])
{
	new Float:a[3], Float:fwd[3], Float:to[3], Float:start[3]
	a[1] = yaw
	engfunc(EngFunc_MakeVectors, a)
	global_get(glb_v_forward, fwd)
	start = from
	start[2] += 40.0
	to[0] = start[0] + fwd[0] * 900.0
	to[1] = start[1] + fwd[1] * 900.0
	to[2] = start[2]
	engfunc(EngFunc_TraceLine, start, to, IGNORE_MONSTERS, 0, 0)
	new Float:f, Float:end[3], Float:n[3]
	get_tr2(0, TR_flFraction, f)
	if (f >= 1.0 || f * 900.0 < 96.0)
		return false
	get_tr2(0, TR_vecEndPos, end)
	get_tr2(0, TR_vecPlaneNormal, n)
	if (floatabs(n[2]) > 0.3)
		return false
	put_flat_sprite(end, n, spr, 0.5)
	return true
}

put_flat_sprite(const Float:at[3], const Float:normal[3], const spr[], Float:scale)
{
	new e = make_ent("env_sprite", "ls_feel_banner")
	if (!e)
		return
	new Float:o[3], Float:ang[3]
	o[0] = at[0] + normal[0] * 1.5
	o[1] = at[1] + normal[1] * 1.5
	o[2] = at[2] + 30.0
	engfunc(EngFunc_VecToAngles, normal, ang)
	engfunc(EngFunc_SetModel, e, spr)
	engfunc(EngFunc_SetOrigin, e, o)
	set_pev(e, pev_angles, ang)
	set_pev(e, pev_rendermode, kRenderTransAlpha)
	set_pev(e, pev_renderamt, 255.0)
	set_pev(e, pev_scale, scale)
	set_pev(e, pev_solid, SOLID_NOT)
	set_pev(e, pev_movetype, MOVETYPE_NONE)
}

public task_spray()
{
	if (g_Over || !g_Live)
		return
	for (new p = 1; p < MAXP; p++)
	{
		if (!is_user_alive(p) || !is_user_bot(p) || clan_of(p) != 0)
			continue
		new Float:eye[3], Float:vo[3], Float:ang[3], Float:fwd[3], Float:to[3]
		pev(p, pev_origin, eye)
		pev(p, pev_view_ofs, vo)
		eye[2] += vo[2]
		pev(p, pev_v_angle, ang)
		ang[0] = 0.0
		engfunc(EngFunc_MakeVectors, ang)
		global_get(glb_v_forward, fwd)
		to[0] = eye[0] + fwd[0] * 128.0
		to[1] = eye[1] + fwd[1] * 128.0
		to[2] = eye[2]
		engfunc(EngFunc_TraceLine, eye, to, IGNORE_MONSTERS, p, 0)
		new Float:f, Float:end[3], Float:n[3]
		get_tr2(0, TR_flFraction, f)
		if (f >= 1.0)
			continue
		get_tr2(0, TR_vecEndPos, end)
		get_tr2(0, TR_vecPlaneNormal, n)
		if (floatabs(n[2]) > 0.3)
			continue
		end[2] -= 30.0
		put_flat_sprite(end, n, g_Spray, 0.35)
		if (g_HudLog)
			log_amx("[feelhud] spray by %d", p)
		if (g_Has[7])
			emit_sound(p, CHAN_ITEM, SND_SPRAY, 0.8, ATTN_NORM, 0, PITCH_NORM)
		return
	}
}

// ---- files for the app ----------------------------------------------------------------------

json_str(const s[], out[], len)
{
	new k = 0
	for (new i = 0; s[i] && k < len - 2; i++)
	{
		new c = s[i]
		if (c == '"' || c == '\')
		{
			out[k++] = '\'
			out[k++] = c
		}
		else if (c >= 32)
			out[k++] = c
	}
	out[k] = 0
}

put_file(const tmp[], const final[])
{
	if (file_exists(final))
		delete_file(final)
	rename_file(tmp, final, 1)
}

write_contracts(f)
{
	fprintf(f, "^"contracts^":[")
	for (new c = 0; c < g_CtN; c++)
	{
		new kind[24], who[64], text[2 * TXT]
		json_str(g_CtKind[c], kind, charsmax(kind))
		json_str(g_CtWho[c], who, charsmax(who))
		json_str(g_CtText[c], text, charsmax(text))
		fprintf(f, "%s{^"kind^":^"%s^",^"who^":^"%s^",^"text^":^"%s^",^"count^":%d,^"target^":%d,^"done^":%d}", c ? "," : "", kind, who, text, min(g_CtCount[c], g_CtTarget[c]), g_CtTarget[c], g_CtDone[c])
	}
	fprintf(f, "]")
}

write_live()
{
	if (!g_On)
		return
	new tmp[200], path[200]
	formatex(tmp, charsmax(tmp), "%s/career_feel_live.tmp", g_Data)
	formatex(path, charsmax(path), "%s/career_feel_live.json", g_Data)
	new f = fopen(tmp, "wt")
	if (!f)
		return
	fprintf(f, "{^"id^":^"%s^",^"round^":%d,^"hltv^":%d,^"hltv_up^":%d,^"hltv_shown^":%d,", g_Id, g_Round, hltv_shown() ? g_Hltv : 0, g_Hltv > g_HltvLast, hltv_shown())
	write_contracts(f)
	fprintf(f, "}^n")
	fclose(f)
	put_file(tmp, path)
}

write_result()
{
	new tmp[200], path[200]
	formatex(tmp, charsmax(tmp), "%s/career_feel_result.tmp", g_Data)
	formatex(path, charsmax(path), "%s/career_feel_result.json", g_Data)
	new f = fopen(tmp, "wt")
	if (!f)
		return
	fprintf(f, "{^"id^":^"%s^",^"complete^":1,^"ritual^":%d,^"trophy^":%d,^"report^":^"%s^",", g_Id, g_Ritual, g_TrophyShown, g_ReportHow)
	write_contracts(f)
	fprintf(f, ",^"milestones^":[")
	for (new m = 0, k = 0; m < g_MsN; m++)
	{
		if (!g_MsCount[m])
			continue
		new who[64], kind[32]
		json_str(g_MsWho[m], who, charsmax(who))
		json_str(g_MsKind[m], kind, charsmax(kind))
		fprintf(f, "%s{^"who^":^"%s^",^"kind^":^"%s^",^"count^":%d,^"crossed^":[%s]}", k++ ? "," : "", who, kind, g_MsCount[m], g_MsFired[m] ? fmt("%d", g_MsMark[m]) : "")
	}
	fprintf(f, "],^"clutches^":[")
	for (new i = 0; i < g_ClutchLogN; i++)
	{
		new who[64]
		json_str(g_ClutchName[i], who, charsmax(who))
		fprintf(f, "%s{^"round^":%d,^"who^":^"%s^",^"team^":%d,^"vs^":%d,^"won^":%d}", i ? "," : "", g_ClutchLog[i][0], who, g_ClutchLog[i][1], g_ClutchLog[i][2], g_ClutchWon[i])
	}
	fprintf(f, "],^"aces^":[")
	for (new i = 0; i < g_AceN; i++)
	{
		new who[64]
		json_str(g_AceName[i], who, charsmax(who))
		fprintf(f, "%s{^"round^":%d,^"who^":^"%s^"}", i ? "," : "", g_AceRound[i], who)
	}
	fprintf(f, "],^"multis^":[")
	for (new i = 0; i < g_MultiN; i++)
	{
		new who[64]
		json_str(g_MultiName[i], who, charsmax(who))
		fprintf(f, "%s{^"round^":%d,^"who^":^"%s^",^"kills^":%d}", i ? "," : "", g_MultiRound[i], who, g_MultiKills[i])
	}
	fprintf(f, "],^"hltv^":{^"peak^":%d,^"samples^":[", g_HltvPeak)
	for (new i = 0; i < g_HltvSampleN; i++)
		fprintf(f, "%s[%d,%d]", i ? "," : "", g_HltvSamples[i][0], g_HltvSamples[i][1])
	fprintf(f, "]},^"left^":%d}^n", g_Left)
	fclose(f)
	put_file(tmp, path)
}

// ---- the test hook (scripts/career-feel-tests) ---------------------------------------------
// feel_test all      every region at once, plus what the queue waits for
// feel_test <region> one region alone with its longest test text (banner|match|toast|corner)
// feel_test state    the queue, the regions and what's showing, in the server console
// feel_test end <won> the end of the match as gm_scrim would call it
// feel_test dead <0|1|2> <clutcher>  the dead chat around his clutch (during, won, lost); everyone else alive is
//                    killed first, as the dead talk
public srv_test()
{
	new what[16], arg[16]
	read_argv(1, what, charsmax(what))
	read_argv(2, arg, charsmax(arg))
	if (!g_On)
	{
		server_print("[Career feel] off tonight")
		return PLUGIN_HANDLED
	}
	if (equal(what, "all") || equal(what, "banner"))
		queue_text(LSR_BANNER, LSP_HIGH, 0xFFFFFF, 6.0, 30.0, "1 v 3^n[bH]Squishy", 0x99CCFF)
	if (equal(what, "all") || equal(what, "match"))
		queue_text(LSR_MATCH, LSP_TOP, 0x33FF33, 6.0, 30.0, "--- LIVE ON 3 RESTARTS ---^nLIVE! LIVE! LIVE!^nGood luck, have fun", 0xB6FFB6)
	if (equal(what, "all") || equal(what, "toast"))
		queue_text(LSR_TOAST, LSP_NORMAL, 0xFFCC33, 6.0, 30.0, "100th career AWP kill^n[bH]Nap - engraved AWP 100 / 500", 0xD8C070)
	if (equal(what, "all") || equal(what, "corner"))
	{
		g_Live = true
		g_Lv[F_HLTV] = 2
		g_Lv[F_CONTRACTS] = 2
		if (!g_HltvBase)
			g_HltvBase = g_Hltv = g_HltvLast = 1284
		if (!g_CtN)
		{
			g_CtN = 1
			copy(g_CtKind[0], charsmax(g_CtKind[]), "siteheld")
			g_CtTarget[0] = 3
			copy(g_CtText[0], charsmax(g_CtText[]), "Coach: hold B with two")
		}
	}
	if (equal(what, "queue2"))
	{
		// two for one region at once: the second must wait for the first
		queue_text(LSR_TOAST, LSP_NORMAL, 0xFFCC33, 3.0, 30.0, "FIRST ACE^n[bH]You - unlocked: ace decal for your AK", 0xD8C070)
		queue_text(LSR_TOAST, LSP_NORMAL, 0x99FF99, 3.0, 30.0, "Contract done: B held with two, three times^nSquishy +morale", 0x8FC88F)
	}
	if (equal(what, "end"))
	{
		// (as gm_scrim's end does: everyone frozen, nobody can be hurt)
		for (new p = 1; p < MAXP; p++)
			if (is_user_alive(p))
			{
				set_user_godmode(p, 1)
				set_pev(p, pev_flags, pev(p, pev_flags) | FL_FROZEN)
			}
		server_cmd("bot_stop 1")
		feel_over(str_to_num(arg), 16, 14, 0, 0, 0)
	}
	if (equal(what, "dead"))
	{
		new who[32]
		read_argv(3, who, charsmax(who))
		new c = by_name(who)
		if (!c)
		{
			server_print("[Career feel] no player called %s", who)
			return PLUGIN_HANDLED
		}
		for (new p = 1; p < MAXP; p++)
			if (p != c && is_user_alive(p))
				user_kill(p, 1)
		new keep = g_Clutcher, keepClan = g_ClutchClan
		g_Clutcher = c
		g_ClutchClan = clan_of(c)
		dead_chat(str_to_num(arg))
		g_Clutcher = keep
		g_ClutchClan = keepClan
		server_print("[Career feel] dead chat %s for %s (clan %d)", arg, who, clan_of(c))
	}
	if (equal(what, "state"))
	{
		new Float:now = get_gametime()
		server_print("[Career feel] queue %d, live %d, over %d, round %d, hltv %d", g_QN, g_Live, g_Over, g_Round, g_Hltv)
		for (new r = 0; r < LSR_COUNT; r++)
			server_print("  region %d busy %.1f s", r, floatmax(g_RegBusy[r] - now, 0.0))
		for (new o = 0; o < LSO_COUNT; o++)
			if (g_OccUntil[0][o] > now)
				server_print("  occupied %d for %.1f s", o, g_OccUntil[0][o] - now)
	}
	return PLUGIN_HANDLED
}
