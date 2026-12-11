// gm_botvoice: bots talk on the game's voice chat, in voices of their own.
//
// Every bot gets one voice for good (from its name, and from who gm_people says it is: a woman or a
// man, its age, where it's from), and no two bots on a server share one. When bot chat has a bot say a
// line the voice pack has ready ("nice one", "one B", "my bad"...), the bot may say it on the mic
// instead of typing it. Lines the pack doesn't have can be made on the spot by the voice model, where
// it's installed (tts_live, gm_botvoice_live), else they're typed as always.
//
// The pack: addons/amxmodx/data/gm_botvoice/
//   voices.ini            name sex age language id    (one voice a line; sex m/f; id 1-9999)
//   lines.ini             line = phrase|phrase|...    (as bot chat writes them, lowercase)
//   <voice>/<line>.lsv    the clips (the game's Opus voice packets, made by lsv-encode)
//
// cvars
//   gm_botvoice 1           on
//   gm_botvoice_p 0.6       chance a line the pack has is said rather than typed
//   gm_botvoice_mics 0.7    share of bots with a mic (the rest only type; "silent" bots never talk)
//   gm_botvoice_replace 1   0: say it and type it too; 1: say it instead of typing when everyone it
//                           was for can hear it (team lines; all lines with sv_alltalk); 2: always
//   gm_botvoice_live ""     host:port of tts_live (the voice model) for lines the pack doesn't have
//   gm_botvoice_live_p 0.3  chance such a line is made and said
//   gm_botvoice_live_wait 4 seconds to wait for it (then it's typed after all)
//   gm_botvoice_log 0       1: every line said goes to the server log
//   gm_botvoice_debug 0     (benches with no people) bots and HLTV count as listeners
//   gm_botvoice_live_state  (read only, for the app) "" live lines not set up, "on", or "paused <frame ms>"
//                           when the server's frames are slow: none are asked for while it's busy (bots use
//                           pack lines and type the rest), and they come back by themselves once it's calm
//
// A Linux server's machine writes data/gamemodes/botvoice.cfg (botvoice/linux.rs): it's run at every map
// start, so the server keeps what its owner set there (gm_botvoice, gm_botvoice_live, gm_botvoice_live_wait).
// console
//   gm_botvoice_who         which bot has which voice
//   gm_botvoice_say <bot> <line>   a bot says a line from the pack now (tests)
//   gm_botvoice_reload      re-reads voices.ini, lines.ini, assigned.ini, retired.ini
//
// assigned.ini: each bot's voice for good ("voice<tab>name"; written here, and by the app for friends and
// Career players from their cards); retired.ini: "old new" for voices a newer pack dropped

#include <amxmodx>
#include <fakemeta>
#include <sockets>

native people_get(id, const key[])

#define SVC_VOICEDATA 53
#define MAX_PACKET 400    // (the engine's message buffer is 512 bytes; overflowing it ends the server)
#define MAX_TALKERS 2
#define LEAD 0.12         // sent this early, so a slow frame doesn't make a gap
#define PER_FRAME 3       // at most this many packets a frame, when catching up
#define MAX_VOICES 1024
#define MAX_LINES 128
#define MAX_PHRASES 512
#define LIVE_MAX 16000    // a live line's answer (base64 of the clip)
#define TASK_LIVE 7300

enum { L_EN, L_DE, L_RU, L_PT, L_FR, L_ES, L_IT }
new const LANG_NAME[][] = { "English", "German", "Russian", "Portuguese", "French", "Spanish", "Italian" }
// gm_people's regions (people.ini order) -> the language a bot from there speaks with friends
new const REGIONS[][] = { "us","uk","de","se","pl","ru","br","fr","nl","es","au","fi","dk","lv","tr","ua","cn","ro","bg","rs","hr","cz","sk","hu","lt","it","pt","kz","az","uz","vn","id","mn","gr","ee","by","ph","my","tw","jp","kr" }
// gm_people's ages: kid teen adult old -> the voices' ages that fit
new const AGE_LO[] = { 16, 17, 22, 40 }
new const AGE_HI[] = { 21, 24, 41, 66 }

new g_Dir[128]
new g_VName[MAX_VOICES][24], g_VSex[MAX_VOICES], g_VAge[MAX_VOICES], g_VLang[MAX_VOICES], g_VCount
new g_LName[MAX_LINES][16], g_LCount
new g_PText[MAX_PHRASES][40], g_PLine[MAX_PHRASES], g_PCount
new g_Voice[33] = { -1, ... }, bool:g_Mic[33]
new Trie:g_Store, Trie:g_Retired, Trie:g_Index, g_Used[MAX_VOICES]

new g_pOn, g_pP, g_pMics, g_pReplace, g_pLive, g_pLiveP, g_pLiveWait, g_pLog, g_pDebug, g_pVoice, g_pAllTalk
new bool:g_Hears[33][33]                     // [listener][talker], as the game last set it
new g_File[33], g_Left[33], g_Sent[33], g_Count[33]
new Float:g_Start[33], Float:g_Step[33], g_Reach[33]
new g_Buf[MAX_PACKET]

// one live line at a time
new g_LiveSock, g_LiveBot, g_LiveUser, bool:g_LiveTeam, bool:g_LiveTyped, g_LiveReq[320], g_LiveSent, g_LiveText[192]
new g_LiveGot[LIVE_MAX], g_LiveLen, Float:g_LiveAt, Float:g_LiveDownUntil, g_LiveN

// the server's frame times, in 2-second windows: live lines pause while its frames are slow
#define WINDOW 2.0
#define CALM_WINDOWS 15     // 30 s of normal frames before live lines come back
#define PAUSE_MIN 60.0      // and at least a minute after they paused
new g_pState, g_pTicrate
new Float:g_WinStart, Float:g_WinSum, g_WinN, Float:g_WinMax, g_WinLive
new Float:g_Base, bool:g_Paused, Float:g_PausedAt, g_Calm

public plugin_init()
{
	register_plugin("LS bot voice", "1.0", "Loner-Strike")
	g_pOn = register_cvar("gm_botvoice", "1")
	g_pP = register_cvar("gm_botvoice_p", "0.6")
	g_pMics = register_cvar("gm_botvoice_mics", "0.7")
	g_pReplace = register_cvar("gm_botvoice_replace", "1")
	g_pLive = register_cvar("gm_botvoice_live", "")
	g_pLiveP = register_cvar("gm_botvoice_live_p", "0.3")
	g_pLiveWait = register_cvar("gm_botvoice_live_wait", "4")
	g_pLog = register_cvar("gm_botvoice_log", "0")
	g_pDebug = register_cvar("gm_botvoice_debug", "0")
	g_pState = register_cvar("gm_botvoice_live_state", "")
	g_pTicrate = get_cvar_pointer("sys_ticrate")
	g_pVoice = get_cvar_pointer("sv_voiceenable")
	g_pAllTalk = get_cvar_pointer("sv_alltalk")
	register_srvcmd("gm_botvoice_who", "cmd_who")
	register_srvcmd("gm_botvoice_say", "cmd_say")
	register_srvcmd("gm_botvoice_reload", "cmd_reload")
	register_forward(FM_Voice_SetClientListening, "fw_listen", 0)
	register_forward(FM_StartFrame, "fw_frame", 0)
	get_localinfo("amxx_datadir", g_Dir, charsmax(g_Dir))
	add(g_Dir, charsmax(g_Dir), "/gm_botvoice")
	load_pack()
}

public plugin_cfg()
{
	new cfg[128]
	get_localinfo("amxx_datadir", cfg, charsmax(cfg))
	add(cfg, charsmax(cfg), "/gamemodes/botvoice.cfg")
	if (file_exists(cfg))
		server_cmd("exec ^"%s^"", cfg)
}

public plugin_natives()
{
	register_library("gm_botvoice")
	register_native("botvoice_say", "n_say")
	set_native_filter("native_filter")
	set_module_filter("module_filter")
}

// (without gm_people every bot is an adult man from wherever; without sockets no live lines)
public native_filter(const name[], index, trap)
	return (!trap && (equal(name, "people_", 7) || equal(name, "socket_", 7))) ? PLUGIN_HANDLED : PLUGIN_CONTINUE

public module_filter(const module[])
	return equal(module, "sockets") ? PLUGIN_HANDLED : PLUGIN_CONTINUE

public plugin_end()
{
	for (new i = 1; i <= 32; i++)
		stop(i)
	live_close()
}

public cmd_reload()
{
	load_pack()
	for (new i = 1; i <= MaxClients; i++)
		g_Voice[i] = -1
	for (new i = 1; i <= MaxClients; i++)
		if (is_user_connected(i) && is_user_bot(i))
			task_assign(i)
	return PLUGIN_HANDLED
}

load_pack()
{
	g_VCount = g_LCount = g_PCount = 0
	new path[192], line[256], f
	formatex(path, charsmax(path), "%s/voices.ini", g_Dir)
	if ((f = fopen(path, "rt")))
	{
		new name[24], sex[4], age[8], lang[16]
		while (g_VCount < MAX_VOICES && fgets(f, line, charsmax(line)))
		{
			trim(line)
			if (!line[0] || line[0] == ';' || line[0] == '#')
				continue
			if (parse(line, name, charsmax(name), sex, charsmax(sex), age, charsmax(age), lang, charsmax(lang)) < 4)
				continue
			new l = lang_index(lang)
			if (l < 0)
				continue
			copy(g_VName[g_VCount], charsmax(g_VName[]), name)
			g_VSex[g_VCount] = sex[0] == 'f' ? 1 : 0
			g_VAge[g_VCount] = str_to_num(age)
			g_VLang[g_VCount++] = l
		}
		fclose(f)
	}
	formatex(path, charsmax(path), "%s/lines.ini", g_Dir)
	if ((f = fopen(path, "rt")))
	{
		new id[16], rest[220], one[40], tmp[220]
		while (g_LCount < MAX_LINES && fgets(f, line, charsmax(line)))
		{
			trim(line)
			if (!line[0] || line[0] == ';' || line[0] == '#')
				continue
			strtok2(line, id, charsmax(id), rest, charsmax(rest), '=', TRIM_FULL)
			if (!id[0] || !rest[0])
				continue
			copy(g_LName[g_LCount], charsmax(g_LName[]), id)
			while (rest[0] && g_PCount < MAX_PHRASES)
			{
				copy(tmp, charsmax(tmp), rest)
				strtok2(tmp, one, charsmax(one), rest, charsmax(rest), '|', TRIM_FULL)
				norm(one)
				if (!one[0])
					continue
				copy(g_PText[g_PCount], charsmax(g_PText[]), one)
				g_PLine[g_PCount++] = g_LCount
			}
			g_LCount++
		}
		fclose(f)
	}
	if (g_Index) TrieDestroy(g_Index)
	if (g_Store) TrieDestroy(g_Store)
	if (g_Retired) TrieDestroy(g_Retired)
	g_Index = TrieCreate(); g_Store = TrieCreate(); g_Retired = TrieCreate()
	for (new v; v < g_VCount; v++)
	{
		TrieSetCell(g_Index, g_VName[v], v)
		g_Used[v] = 0
	}
	new kept, v[24], who[40]
	formatex(path, charsmax(path), "%s/retired.ini", g_Dir)
	if ((f = fopen(path, "rt")))
	{
		new old[24]
		while (fgets(f, line, charsmax(line)))
		{
			trim(line)
			if (line[0] && line[0] != ';' && parse(line, old, charsmax(old), v, charsmax(v)) == 2)
				TrieSetString(g_Retired, old, v)
		}
		fclose(f)
	}
	formatex(path, charsmax(path), "%s/assigned.ini", g_Dir)
	if ((f = fopen(path, "rt")))
	{
		while (fgets(f, line, charsmax(line)))
		{
			replace(line, charsmax(line), "^n", "")
			replace(line, charsmax(line), "^r", "")
			new tab = contain(line, "^t")
			if (tab <= 0 || line[0] == ';')
				continue
			copy(who, charsmax(who), line[tab + 1])
			line[tab] = 0
			copy(v, charsmax(v), line)
			if (!who[0])
				continue
			new old[24]
			if (TrieGetString(g_Store, who, old, charsmax(old)) && voice_index(old) >= 0)
				g_Used[voice_index(old)]--
			else if (!TrieKeyExists(g_Store, who))
				kept++
			TrieSetString(g_Store, who, v)
			if (voice_index(v) >= 0)
				g_Used[voice_index(v)]++
		}
		fclose(f)
	}
	server_print("[botvoice] %d voices, %d lines (%d ways of saying them), %d bots with a voice of their own", g_VCount, g_LCount, g_PCount, kept)
}

lang_index(const s[])
{
	for (new i; i < sizeof LANG_NAME; i++)
		if (equali(s, LANG_NAME[i]))
			return i
	return -1
}

// lowercase, letters/digits/apostrophes and single spaces (bytes above 127, other alphabets, kept)
norm(s[])
{
	new j, bool:sp = true
	for (new i; s[i]; i++)
	{
		new c = s[i]
		if (c >= 'A' && c <= 'Z')
			c += 32
		if ((c >= 'a' && c <= 'z') || (c >= '0' && c <= '9') || c == 39 || c > 127)
		{
			s[j++] = c
			sp = false
		}
		else if (!sp)
		{
			s[j++] = ' '
			sp = true
		}
	}
	if (j && s[j - 1] == ' ')
		j--
	s[j] = 0
}

hash(const a[], const b[])
{
	new h = 0x811C9DC5
	for (new i; a[i]; i++)
		h = (h ^ (a[i] & 0xFF)) * 16777619
	for (new i; b[i]; i++)
		h = (h ^ (b[i] & 0xFF)) * 16777619
	return h & 0x7FFFFFFF
}

public client_putinserver(id)
{
	forget(id)
	g_Voice[id] = -1
	if (is_user_bot(id))
		set_task(1.5, "task_assign", id)    // (gm_people works out who it is first)
}

public client_disconnected(id)
{
	stop(id)
	forget(id)
	g_Voice[id] = -1
	remove_task(id)
}

public client_infochanged(id)
{
	if (is_user_bot(id) && g_Voice[id] >= 0)
	{
		new old[32], now[32]
		get_user_name(id, old, charsmax(old))
		get_user_info(id, "name", now, charsmax(now))
		if (!equal(old, now))
			set_task(0.5, "task_assign", id)
	}
}

public task_assign(id)
{
	if (!is_user_connected(id) || !is_user_bot(id))
		return
	assign(id)
	// a mic or not (the same every time for that name); "silent" bots never talk
	new name[32]
	get_user_name(id, name, charsmax(name))
	g_Mic[id] = hash(name, "mic") % 1000 < floatround(get_pcvar_float(g_pMics) * 1000.0) && trait(id, "talk", 2) > 0
}

trait(id, const key[], def)
{
	if (!LibraryExists("gm_people", LibType_Library))
		return def
	new v = people_get(id, key)
	return v < 0 ? def : v
}

// the bot's voice, for good: who a bot is comes from its name (gm_people), so its voice is stored by name in
// data/gm_botvoice/assigned.ini ("voice<tab>name", the last line for a name wins) the first time it's picked,
// and that's its voice in every game after, whatever voices the pack gains (only new bots get new ones). The
// app writes the lines for friends and Career players from their cards (.lsplayer "voice"), and reads them back
// to put the voice on a card. A stored voice the pack no longer has: retired.ini ("old new", from the pack
// builder: the closest voice by fingerprint) says what replaces it, once; that's stored too.
assign(id)
{
	g_Voice[id] = -1
	if (!g_VCount)
		return
	new name[32], had[24], v[24]
	get_user_name(id, name, charsmax(name))
	if (TrieGetString(g_Store, name, had, charsmax(had)))
	{
		new i = voice_index(had)
		// (retired: its replacement, followed along a chain of packs)
		copy(v, charsmax(v), had)
		for (new n; i < 0 && n < 8 && TrieGetString(g_Retired, v, v, charsmax(v)); n++)
			i = voice_index(v)
		if (i >= 0)
		{
			g_Voice[id] = i
			if (!equal(had, g_VName[i]))
				store(name, i)
			return
		}
	}
	new i = pick(id, name)
	if (i >= 0)
	{
		g_Voice[id] = i
		store(name, i)
	}
}

voice_index(const v[])
{
	new i
	return TrieGetCell(g_Index, v, i) ? i : -1
}

store(const name[], v)
{
	new old[24]
	if (TrieGetString(g_Store, name, old, charsmax(old)))
	{
		if (equal(old, g_VName[v]))
			return
		new o = voice_index(old)
		if (o >= 0)
			g_Used[o]--
	}
	TrieSetString(g_Store, name, g_VName[v])
	g_Used[v]++
	new path[192]
	formatex(path, charsmax(path), "%s/assigned.ini", g_Dir)
	new f = fopen(path, "at")
	if (f)
	{
		fprintf(f, "%s^t%s^n", g_VName[v], name)
		fclose(f)
	}
}

// a new bot's voice: its sex, its language (where it's from), its age band; a voice nobody has yet when there's
// one (then the least used), never one a bot on the server has now
pick(id, const name[])
{
	new region[4]
	new sex = trait(id, "woman", 0), age = clamp(trait(id, "age", 2), 0, 3), r = trait(id, "region", 0)
	copy(region, charsmax(region), REGIONS[clamp(r, 0, sizeof REGIONS - 1)])
	new lang = L_EN
	if (equal(region, "de"))
		lang = L_DE
	else if (equal(region, "ru") || equal(region, "ua") || equal(region, "by") || equal(region, "kz"))
		lang = L_RU
	else if (equal(region, "br") || equal(region, "pt"))
		lang = L_PT
	else if (equal(region, "fr"))
		lang = L_FR
	else if (equal(region, "es"))
		lang = L_ES
	else if (equal(region, "it"))
		lang = L_IT
	static const SLACK[] = { 0, 8, 0, 10, 40 }
	for (new pass; pass < sizeof SLACK; pass++)
	{
		new want = pass < 2 ? lang : L_EN, best = -1, bu, bh
		for (new v; v < g_VCount; v++)
		{
			if (g_VSex[v] != sex || g_VLang[v] != want || g_VAge[v] < AGE_LO[age] - SLACK[pass] || g_VAge[v] > AGE_HI[age] + SLACK[pass] || taken(v, id))
				continue
			new h = hash(name, g_VName[v])
			if (best < 0 || g_Used[v] < bu || (g_Used[v] == bu && h < bh))
			{
				best = v
				bu = g_Used[v]
				bh = h
			}
		}
		if (best >= 0)
			return best
	}
	return -1
}

bool:taken(v, self)
{
	for (new i = 1; i <= MaxClients; i++)
		if (i != self && g_Voice[i] == v && is_user_connected(i))
			return true
	return false
}

public cmd_who()
{
	for (new i = 1; i <= MaxClients; i++)
	{
		if (!is_user_connected(i) || !is_user_bot(i))
			continue
		new name[32]
		get_user_name(i, name, charsmax(name))
		if (g_Voice[i] < 0)
			server_print("[botvoice] %s: no voice", name)
		else
			server_print("[botvoice] %s: %s (%s, %d, %s)%s", name, g_VName[g_Voice[i]], g_VSex[g_Voice[i]] ? "woman" : "man",
				g_VAge[g_Voice[i]], LANG_NAME[g_VLang[g_Voice[i]]], g_Mic[i] ? "" : ", no mic")
	}
	return PLUGIN_HANDLED
}

public cmd_say()
{
	new who[32], line[32]
	read_argv(1, who, charsmax(who))
	read_argv(2, line, charsmax(line))
	new bot = who[0] == '#' ? find_player("k", str_to_num(who[1])) : find_player("bl", who)
	if (!bot || !is_user_bot(bot) || g_Voice[bot] < 0)
	{
		server_print("[botvoice] no bot with a voice called '%s'", who)
		return PLUGIN_HANDLED
	}
	for (new l; l < g_LCount; l++)
		if (equal(g_LName[l], line))
		{
			if (!play_line(bot, l))
				server_print("[botvoice] %s can't say %s now", who, line)
			return PLUGIN_HANDLED
		}
	server_print("[botvoice] no line '%s' in lines.ini", line)
	return PLUGIN_HANDLED
}

// ---- who hears whom: the game's own rules --------------------------------------------------------

forget(id)
{
	for (new i = 1; i <= 32; i++)
		g_Hears[id][i] = g_Hears[i][id] = false
}

public fw_listen(listener, talker, bool:on)
{
	if (1 <= listener <= 32 && 1 <= talker <= 32)
		g_Hears[listener][talker] = on
	return FMRES_IGNORED
}

bool:hears(id, bot)
{
	if (!is_user_connected(id) || id == bot)
		return false
	if ((is_user_bot(id) || is_user_hltv(id)) && !get_pcvar_num(g_pDebug))
		return false
	if (g_pVoice && !get_pcvar_num(g_pVoice))
		return false
	if (get_pcvar_num(g_pDebug) && (is_user_hltv(id) || is_user_bot(id)))
		return true
	if (is_dedicated_server())
		return engfunc(EngFunc_GetClientListening, id, bot) != 0
	return g_Hears[id][bot]
}

listeners(bot)
{
	new n
	for (new i = 1; i <= MaxClients; i++)
		n += hears(i, bot) ? 1 : 0
	return n
}

talkers()
{
	new n
	for (new i = 1; i <= MaxClients; i++)
		n += g_File[i] ? 1 : 0
	return n
}

// ---- bot chat asks: botvoice_say(id, text[], team) -> 1 when the bot says it (don't type it) ----

public n_say(plugin, params)
{
	new id = get_param(1), text[192]
	get_string(2, text, charsmax(text))
	return say(id, text, get_param(3) != 0)
}

say(id, const text[], bool:team)
{
	if (!get_pcvar_num(g_pOn) || !(1 <= id <= MaxClients) || !is_user_connected(id) || !is_user_bot(id) || g_Voice[id] < 0 || !g_Mic[id])
		return 0
	if (g_pVoice && !get_pcvar_num(g_pVoice))
		return 0
	if (g_File[id] || talkers() >= MAX_TALKERS || g_LiveBot == id || !listeners(id))
		return 0
	new n[192]
	copy(n, charsmax(n), text)
	norm(n)
	new bool:replace = get_pcvar_num(g_pReplace) == 2 || (get_pcvar_num(g_pReplace) == 1 && (team || (g_pAllTalk && get_pcvar_num(g_pAllTalk))))
	for (new p; p < g_PCount; p++)
	{
		if (!equal(n, g_PText[p]))
			continue
		if (random_float(0.0, 1.0) >= get_pcvar_float(g_pP) || !play_line(id, g_PLine[p]))
			return 0
		return replace ? 1 : 0
	}
	// not in the pack: the voice model makes it, where it's installed
	if (n[0] && !g_LiveSock && !g_Paused && get_gametime() >= g_LiveDownUntil && random_float(0.0, 1.0) < get_pcvar_float(g_pLiveP) && live_ask(id, text, team, replace))
		return replace ? 1 : 0
	return 0
}

bool:play_line(bot, line)
{
	new path[192]
	formatex(path, charsmax(path), "%s/%s/%s.lsv", g_Dir, g_VName[g_Voice[bot]], g_LName[line])
	if (!start(bot, path))
		return false
	log_said(bot, g_LName[line], "pack")
	return true
}

log_said(bot, const what[], const how[])
{
	if (!get_pcvar_num(g_pLog))
		return
	new name[32]
	get_user_name(bot, name, charsmax(name))
	log_amx("[botvoice] %s (%s) says '%s' (%s, %.1f s), heard by %d", name, g_VName[g_Voice[bot]], what, how, g_Count[bot] * g_Step[bot], listeners(bot))
}

// ---- playing a clip: its packets go out as the bot's own voice ---------------------------------

bool:start(bot, const path[])
{
	if (g_File[bot] || talkers() >= MAX_TALKERS)
		return false
	new head[4], count, ms
	new f = fopen(path, "rb")
	if (!f)
		return false
	if (fread_blocks(f, head, 4, BLOCK_BYTE) != 4 || head[0] != 'L' || head[1] != 'S' || head[2] != 'V' || head[3] != '1'
		|| !fread(f, count, BLOCK_SHORT) || !fread(f, ms, BLOCK_SHORT) || !(1 <= count <= 1000) || !(20 <= ms <= 200))
	{
		fclose(f)
		return false
	}
	g_File[bot] = f
	g_Left[bot] = g_Count[bot] = count
	g_Sent[bot] = 0
	g_Reach[bot] = 0
	g_Start[bot] = get_gametime()
	g_Step[bot] = ms / 1000.0
	return true
}

stop(bot)
{
	if (g_File[bot])
		fclose(g_File[bot])
	g_File[bot] = 0
}

public fw_frame()
{
	static Float:now, n
	now = get_gametime()
	frame_watch(now)
	for (new bot = 1; bot <= MaxClients; bot++)
	{
		n = 0
		while (g_File[bot] && n < PER_FRAME && now >= g_Start[bot] + g_Sent[bot] * g_Step[bot] - LEAD)
		{
			if (!packet(bot))
				break
			n++
		}
	}
	return FMRES_IGNORED
}

bool:packet(bot)
{
	new len
	if (!is_user_connected(bot) || !fread(g_File[bot], len, BLOCK_SHORT) || !(12 <= len <= MAX_PACKET)
		|| fread_blocks(g_File[bot], g_Buf, len, BLOCK_BYTE) != len)
	{
		stop(bot)
		return false
	}
	for (new id = 1; id <= MaxClients; id++)
	{
		if (!hears(id, bot))
			continue
		message_begin(MSG_ONE_UNRELIABLE, SVC_VOICEDATA, _, id)
		write_byte(bot - 1)
		write_short(len)
		for (new i; i < len; i++)
			write_byte(g_Buf[i] & 0xFF)
		message_end()
		g_Reach[bot]++
	}
	g_Sent[bot]++
	if (--g_Left[bot] <= 0)
	{
		stop(bot)
		return false
	}
	return true
}

// ---- the server's frames: live lines pause while it's busy -----------------------------------------
// Each 2 s window's mean frame time, apart for windows where a live line was being made. Paused when the
// server can't keep its own rate even without them (busy), or when making a line slows its frames
// clearly (on a processor that's shared with the game). Back on after 30 s of normal frames, at least a
// minute after pausing. The app shows it (gm_botvoice_live_state); players only hear fewer live lines.

frame_watch(Float:now)
{
	new addr[8]
	get_pcvar_string(g_pLive, addr, charsmax(addr))
	if (!addr[0])
	{
		if (g_Paused || g_WinN)
			frame_reset()
		return
	}
	// (a frame's length: the game's clock moves on by each frame's time)
	static Float:last
	new Float:ft = (now - last) * 1000.0
	last = now
	if (ft > 0.0 && ft < 1000.0)
	{
		g_WinSum += ft
		g_WinN++
		if (ft > g_WinMax)
			g_WinMax = ft
		if (g_LiveSock)
			g_WinLive++
	}
	if (now - g_WinStart < WINDOW)
		return
	if (g_WinN >= 20)
		window_done(g_WinSum / g_WinN, g_WinLive * 2 > g_WinN, now)
	g_WinStart = now
	g_WinSum = g_WinMax = 0.0
	g_WinN = g_WinLive = 0
}

frame_reset()
{
	g_Paused = false
	g_Calm = 0
	g_Base = 0.0
	g_WinN = g_WinLive = 0
	g_WinSum = g_WinMax = 0.0
	set_pcvar_string(g_pState, "")
}

window_done(Float:mean, bool:live, Float:now)
{
	// the frame time the server aims for (sys_ticrate; 300 when it can't be read)
	new Float:rate = g_pTicrate ? get_pcvar_float(g_pTicrate) : 300.0
	new Float:aim = 1000.0 / (rate > 10.0 ? rate : 300.0)
	if (!live)
	{
		// (the server's own normal, from windows without a line being made)
		g_Base = g_Base > 0.0 ? g_Base * 0.8 + mean * 0.2 : mean
	}
	// (a listen server runs at the player's own frame rate, not sys_ticrate: only "hurt" counts there)
	new bool:busy = !live && is_dedicated_server() && mean > floatmax(aim * 2.0, aim + 4.0)
	new bool:hurt = live && g_Base > 0.0 && mean > floatmax(g_Base * 1.5, g_Base + 1.5)
	if (busy || hurt)
	{
		g_Calm = 0
		if (!g_Paused)
		{
			g_Paused = true
			g_PausedAt = now
			new st[24]
			formatex(st, charsmax(st), "paused %.1f", mean)
			set_pcvar_string(g_pState, st)
			log_amx("[botvoice] live lines paused: server busy (frame time %.1f ms%s); bots use pack lines until it calms down", mean, hurt ? " while making a line" : "")
		}
		return
	}
	if (!g_Paused)
	{
		set_pcvar_string(g_pState, "on")
		return
	}
	if (!live && ++g_Calm >= CALM_WINDOWS && now - g_PausedAt >= PAUSE_MIN)
	{
		g_Paused = false
		g_Calm = 0
		set_pcvar_string(g_pState, "on")
		log_amx("[botvoice] live lines back on: the server's frames are normal again (%.1f ms)", mean)
	}
}

// ---- live lines: tts_live (the voice model) makes the clip ---------------------------------------
// request: "SAY<tab>voice<tab>language<tab>text<newline>"; answer: "OK<tab>base64 of the .lsv<newline>"
// or "ERR<tab>why<newline>". Nothing back in time: the line is typed after all, and the model is left
// alone for half a minute.

bool:live_ask(id, const text[], bool:team, bool:replace)
{
	new addr[64]
	get_pcvar_string(g_pLive, addr, charsmax(addr))
	new colon = contain(addr, ":")
	if (colon <= 0)
		return false
	new port = str_to_num(addr[colon + 1]), err
	addr[colon] = 0
	new sock = socket_open(addr, port, SOCKET_TCP, err, SOCK_NON_BLOCKING)
	if (sock <= 0)
	{
		g_LiveDownUntil = get_gametime() + 30.0
		return false
	}
	new clean[192]
	copy(clean, charsmax(clean), text)
	for (new i; clean[i]; i++)
		if (clean[i] == '^t' || clean[i] == '^n' || clean[i] == '^r')
			clean[i] = ' '
	formatex(g_LiveReq, charsmax(g_LiveReq), "SAY^t%s^t%s^t%s^n", g_VName[g_Voice[id]], LANG_NAME[g_VLang[g_Voice[id]]], clean)
	copy(g_LiveText, charsmax(g_LiveText), text)
	g_LiveSock = sock
	g_LiveBot = id
	g_LiveUser = get_user_userid(id)
	g_LiveTeam = team
	g_LiveTyped = !replace
	g_LiveSent = 0
	g_LiveLen = 0
	g_LiveAt = get_gametime()
	if (socket_is_writable(sock, 0))
		g_LiveSent = max(socket_send(sock, g_LiveReq, strlen(g_LiveReq)), 0)
	set_task(0.05, "task_live", TASK_LIVE, _, _, "b")
	return true
}

live_close()
{
	if (g_LiveSock > 0)
		socket_close(g_LiveSock)
	g_LiveSock = 0
	g_LiveBot = 0
	remove_task(TASK_LIVE)
}

// gave up on it: typed after all (when it wasn't already)
live_fail()
{
	new id = g_LiveBot
	if (!g_LiveTyped && id && is_user_connected(id) && get_user_userid(id) == g_LiveUser)
		engclient_cmd(id, g_LiveTeam ? "say_team" : "say", g_LiveText)
	g_LiveDownUntil = get_gametime() + 30.0
	live_close()
}

public task_live()
{
	new id = g_LiveBot, sock = g_LiveSock
	if (sock <= 0 || !id)
	{
		live_close()
		return
	}
	if (get_gametime() - g_LiveAt > get_pcvar_float(g_pLiveWait))
	{
		live_fail()
		return
	}
	new total = strlen(g_LiveReq)
	if (g_LiveSent < total)
	{
		if (!socket_is_writable(sock, 0))
			return
		new sent = socket_send(sock, g_LiveReq[g_LiveSent], total - g_LiveSent)
		if (sent < 0)
		{
			live_fail()
			return
		}
		g_LiveSent += sent
		return
	}
	new chunk[512]
	while (socket_is_readable(sock, 0))
	{
		new got = socket_recv(sock, chunk, charsmax(chunk))
		if (got <= 0)
		{
			live_fail()
			return
		}
		for (new i; i < got && chunk[i]; i++)
		{
			if (chunk[i] == '^n')
			{
				g_LiveGot[g_LiveLen] = 0
				live_heard()
				return
			}
			if (g_LiveLen < LIVE_MAX - 1)
				g_LiveGot[g_LiveLen++] = chunk[i]
		}
	}
}

live_heard()
{
	new id = g_LiveBot
	if (!equal(g_LiveGot, "OK^t", 3) || !is_user_connected(id) || get_user_userid(id) != g_LiveUser)
	{
		live_fail()
		return
	}
	// the clip, decoded from base64 into a file of its own (the last few, reused)
	new path[192]
	formatex(path, charsmax(path), "%s/live", g_Dir)
	if (!dir_exists(path))
		mkdir(path)
	formatex(path, charsmax(path), "%s/live/%d.lsv", g_Dir, g_LiveN++ % 8)
	new f = fopen(path, "wb")
	if (!f)
	{
		live_fail()
		return
	}
	new acc, bits, b
	for (new i = 3; g_LiveGot[i]; i++)
	{
		new c = g_LiveGot[i], v
		if (c >= 'A' && c <= 'Z') v = c - 'A'
		else if (c >= 'a' && c <= 'z') v = c - 'a' + 26
		else if (c >= '0' && c <= '9') v = c - '0' + 52
		else if (c == '+') v = 62
		else if (c == '/') v = 63
		else continue
		acc = (acc << 6) | v
		bits += 6
		if (bits >= 8)
		{
			bits -= 8
			b = (acc >> bits) & 0xFF
			fputc(f, b)
		}
	}
	fclose(f)
	if (!start(id, path))
	{
		live_fail()
		return
	}
	log_said(id, g_LiveText, "live")
	live_close()
}
