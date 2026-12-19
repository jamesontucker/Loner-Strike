// gm_botvoice: bots talk on the game's voice chat, in voices of their own.
//
// Every bot gets one voice for good (from its name, and from who gm_people says it is: a woman or a
// man, its age, where it's from), and no two bots on a server share one. When bot chat has a bot say a
// line, the bot may say it on the mic instead of typing it: from the voice pack when the pack has it
// ready ("nice one", "one B", "my bad"...), else made on the spot by the voice model where it's
// installed (tts_live, gm_botvoice_live). A line that's said isn't also typed.
//
// Talk vs type (gm_botvoice_talk, percent): with live lines ready, about that share of the bot chat lines
// people can hear is said on the mic, the rest typed. Kept to that share as the game goes on (a line that
// couldn't be said, say the channel was busy, makes the next ones a little likelier). With the pack alone
// (no live lines), every line the pack has is said and the rest typed. Each bot has a mic habit of its
// own (loves talking, sometimes, rarely) that shifts its share around that level: from who it is
// (gm_people: how much it talks, its age, its ego, how warm it is, a clan player), the same every game,
// or from its card (mic.ini, written by the app for Career players and bot friends). "silent" bots never
// talk. One speaker at a time: a line waits (up to 3 s) for the one before it, and for the host while he
// talks to the bots (push to talk, or Play voice hearing him), else it's typed after all.
// Who hears it is the game's own rule (teammates, everyone with sv_alltalk, the dead only the dead), plus:
// with dead bots' chat shown to everyone (gm_botchat_deadchat), a dead bot's voice reaches the living too.
// A line is said only when every person it's for can hear it (an all-chat line with enemies about and no
// all talk is typed).
//
// Languages: bot chat hands over each line with the language it wrote it in (botvoice_say's lang, gm_botchat's
// LS_LANG_DIR code), and a live line is said in that language (ls-tts is told it; it isn't guessed from the
// letters). The voice model speaks English, German, Spanish, Portuguese, French, Italian, Russian, Chinese,
// Japanese and Korean; a line in any other language is never made live (it would come out garbled): it's said
// only when the pack has it (a pack line is a clip of its own words), else typed. A bot that chats in one of
// the model's languages gets a voice of that language's native cast (voices.ini "native": invented voices of
// people from there), from the pack's other voices only when the cast has none left that fits.
//
// The pack: addons/amxmodx/data/gm_botvoice/
//   voices.ini            name sex age language id [native]   (one voice a line; sex m/f; id 1-9999; native:
//                         of that language's native cast, given to bots that chat in it)
//   lines.ini             line = phrase|phrase|...    (as bot chat writes them, lowercase)
// and configs/gamemodes/botvoice-near.ini (with the plugins, not the pack): more phrases for the pack's lines,
// the lines bots type most that are close to one (a line that starts with a pack phrase and says at most 3
// words more uses it too, and filler around a line doesn't count)
//   <voice>/<line>.lsv    the clips (the game's Opus voice packets, made by lsv-encode)
//
// cvars
//   gm_botvoice 1           on
//   gm_botvoice_talk 60     talk vs type: percent of bot chat lines said on the mic (0: never)
//   gm_botvoice_live ""     host:port of tts_live (the voice model) for lines the pack doesn't have
//   gm_botvoice_live_wait 4 seconds to wait for it (then it's typed after all)
//   gm_botvoice_log 0       1: every line said or typed goes to the server log, with why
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
//   gm_botvoice_reload      re-reads voices.ini, lines.ini, assigned.ini, retired.ini, mic.ini
//   gm_botvoice_stats [reset]      lines said and typed so far, and why
//   gm_botvoice_selftest    the age match on made-up packs (before and after the kid and very old voices), PASS or
//                           FAIL each; the real pack is read again after it
//
// Ages: a bot's voice fits the age it says in chat (gm_botchat's botchat_age: "im 13", a grandpa gamer's 84): first a
// voice of its age band (AGE_LO/AGE_HI) near it (NEAR_AGE), then any of its band, then the nearest age there
// is (a pack without kid or very old voices). A bot that got a stand-in before the kid or very old voices came gets
// one of them once they're there (only those two: every other stored voice stays).
//
// assigned.ini: each bot's voice for good ("voice<tab>name"; written here, and by the app for friends and
// Career players from their cards); pinned.ini: the card voices of the game now ("voice<tab>name", the app
// writes it whole before a game: those are never changed; a bot's own voice that isn't of its chat language's
// native cast is picked again from it); retired.ini: "old new" for voices a newer pack dropped; mic.ini:
// "habit<tab>name" (loves, sometimes, rarely), a card's mic habit (the app writes it)

#include <amxmodx>
#include <fakemeta>
#include <sockets>
#include <ls_botlang>
#include <ls_lang>

native people_get(id, const key[])
native botchat_age(id)

#define SVC_VOICEDATA 53
#define MAX_PACKET 400    // (the engine's message buffer is 512 bytes; overflowing it ends the server)
#define GAP 0.45          // after one speaker ends, before the next starts
#define REST 1.5          // a bot's own pause between two lines
#define QUEUE 6
#define QUEUE_WAIT 3.0    // a line waits this long for the channel, then it's typed
#define LEAD 0.12         // sent this early, so a slow frame doesn't make a gap
#define PER_FRAME 3       // at most this many packets a frame, when catching up
#define MAX_VOICES 1024
#define MAX_LINES 320       // (pack 2d: 78 lines and the native casts' own, ~180)
#define MAX_PHRASES 2048
// a live line's answer, "OK<tab>" and the clip in base64: decoded into the clip's file as it comes, so a line is
// never cut by a buffer here (a 16000-byte one cut every live line past ~2.9 s mid-word). "ERR<tab>why" is kept
// up to LIVE_HEAD; a clip past LIVE_CLIP bytes (lsv-encode's 1000 packets of 400 at most) is typed after all.
#define LIVE_HEAD 128
#define LIVE_CLIP 410000
#define LIVE_READS 16     // 1 KB reads a poll (every 0.05 s): a long answer takes a few polls, never one long frame
// a line as gm_botchat hands it over: up to 255 bytes of UTF-8 (a Russian or Chinese AI line; gm_botchat's LANG_LINE)
#define LANG_LINE 256
// a live line's request: "SAY@<ms>\t<voice>\t<lang>\t<line>\n" (~300 bytes with a full line)
#define LIVE_REQ 400

enum { L_EN, L_DE, L_RU, L_PT, L_FR, L_ES, L_IT, L_JA, L_KO, L_ZH }
new const LANG_NAME[][] = { "English", "German", "Russian", "Portuguese", "French", "Spanish", "Italian", "Japanese", "Korean", "Chinese" }
// gm_people's regions (people.ini order) -> the language a bot from there speaks with friends
new const REGIONS[][] = { "us","uk","de","se","pl","ru","br","fr","nl","es","au","fi","dk","lv","tr","ua","cn","ro","bg","rs","hr","cz","sk","hu","lt","it","pt","kz","az","uz","vn","id","mn","gr","ee","by","ph","my","tw","jp","kr" }
// gm_people's ages: kid teen adult old -> the voices' ages that fit (2.0: the kid voices are 12-15 and the very old
// ones 75-90; a pack from before them has none, and a bot then gets the nearest age there is)
new const AGE_LO[] = { 12, 15, 22, 40 }
new const AGE_HI[] = { 16, 21, 45, 90 }
// a bot's age as it says it in chat when gm_botchat isn't there to ask (botchat_age): its band's middle
new const AGE_SAY[] = { 14, 17, 28, 44 }
// a very old voice (75-90) is for a bot that says it's that old (gm_botchat's rare grandpa gamers, 72-88), and
// a bot that old gets one first; a 45-year-old "old" bot never gets one while a voice of its own age is free
#define VERY_OLD 70
// a bot's first pick: a voice of its band within this many years of the age it says (kid teen adult old: a
// 13-year-old gets a 12-15 voice first, not a 16)
new const NEAR_AGE[] = { 2, 3, 10, 12 }

new g_Dir[128]
new g_VName[MAX_VOICES][24], g_VSex[MAX_VOICES], g_VAge[MAX_VOICES], g_VLang[MAX_VOICES], bool:g_VNative[MAX_VOICES], g_VCount
new g_LName[MAX_LINES][16], g_LCount
new g_PText[MAX_PHRASES][40], g_PLine[MAX_PHRASES], g_PCount, g_PackPhrases
new g_Voice[33] = { -1, ... }, g_Habit[33]
new bool:g_TestPick     // (the selftest: its made-up pack, no bot's voice taken, nothing used yet)
new Trie:g_Store, Trie:g_Retired, Trie:g_Index, Trie:g_MicStore, Trie:g_Pinned, g_Used[MAX_VOICES]

new g_pOn, g_pTalk, g_pLive, g_pLiveWait, g_pLog, g_pDebug, g_pVoice, g_pAllTalk, g_pDeadChat
new bool:g_Hears[33][33]                     // [listener][talker], as the game last set it
new g_File[33], g_Left[33], g_Sent[33], g_Count[33]
new Float:g_Start[33], Float:g_Step[33], g_Reach[33]
new g_Buf[MAX_PACKET]
// the voice channel: free again at (after a clip and a gap), each bot's own rest, the host talking
new Float:g_ChanFree, Float:g_BotRest[33], bool:g_HostTalk, Float:g_HostTalkAt, Float:g_HostQuietAt

// one live line at a time
new g_LiveSock, g_LiveBot, g_LiveUser, bool:g_LiveTeam, g_LiveReq[LIVE_REQ], g_LiveSent, g_LiveText[LANG_LINE]
new Float:g_LiveAt, Float:g_LiveDownUntil, g_LiveN
// the answer as it comes: its head ("OK^t" / "ERR^t..."), then (OK) the clip's file being written
new g_LiveHead[LIVE_HEAD], g_LiveHeadLen, bool:g_LiveOk, g_LiveFile, g_LivePath[192], g_LiveAcc, g_LiveBits, g_LiveBytes
new g_LiveOut[1024], g_LiveOutN
// (the request says how long this game waits for the line: "SAY@<ms>"; an ls-tts from before 2.0 answers that with
// "bad request", and then hears plain "SAY" for the rest of the map)
new bool:g_LiveNoMs
#define POLL_EVERY 0.05
new Float:g_QueueNext, Float:g_LiveNext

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
	g_pTalk = register_cvar("gm_botvoice_talk", "60")
	g_pLive = register_cvar("gm_botvoice_live", "")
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
	register_srvcmd("gm_botvoice_stats", "cmd_stats")
	register_srvcmd("gm_botvoice_selftest", "cmd_selftest")
	// (the queue and a live line's answer are looked at twenty times a second on the server's frames, fw_frame:
	// a line waits 25 ms on average to start, and an empty queue costs nothing. Not set_task: AMXX raises anything
	// under 0.1 s to 0.1)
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
	register_native("botvoice_plan", "n_plan")
	set_native_filter("native_filter")
	set_module_filter("module_filter")
}

// (without gm_people every bot is an adult man from wherever; without sockets no live lines)
public native_filter(const name[], index, trap)
	return (!trap && (equal(name, "people_", 7) || equal(name, "socket_", 7) || equal(name, "botchat_", 8))) ? PLUGIN_HANDLED : PLUGIN_CONTINUE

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
		new name[24], sex[4], age[8], lang[16], vid[8], nat[8]
		while (g_VCount < MAX_VOICES && fgets(f, line, charsmax(line)))
		{
			trim(line)
			if (!line[0] || line[0] == ';' || line[0] == '#')
				continue
			nat[0] = 0
			if (parse(line, name, charsmax(name), sex, charsmax(sex), age, charsmax(age), lang, charsmax(lang), vid, charsmax(vid), nat, charsmax(nat)) < 4)
				continue
			new l = lang_index(lang)
			if (l < 0)
				continue
			copy(g_VName[g_VCount], charsmax(g_VName[]), name)
			g_VSex[g_VCount] = sex[0] == 'f' ? 1 : 0
			g_VAge[g_VCount] = str_to_num(age)
			g_VNative[g_VCount] = equal(nat, "native") != 0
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
	g_PackPhrases = g_PCount
	load_near()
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
	// the card voices of the game now (the app writes pinned.ini whole before a game): "voice<tab>name"
	if (g_Pinned) TrieDestroy(g_Pinned)
	g_Pinned = TrieCreate()
	formatex(path, charsmax(path), "%s/pinned.ini", g_Dir)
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
			if (who[0])
				TrieSetString(g_Pinned, who, line)
		}
		fclose(f)
	}
	// each card's mic habit (the app writes it for Career players and bot friends): "habit<tab>name"
	if (g_MicStore) TrieDestroy(g_MicStore)
	g_MicStore = TrieCreate()
	formatex(path, charsmax(path), "%s/mic.ini", g_Dir)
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
			new h = habit_index(line)
			if (who[0] && h >= 0)
				TrieSetCell(g_MicStore, who, h)
		}
		fclose(f)
	}
	server_print("[botvoice] %d voices, %d lines (%d ways of saying them, %d more close ones), %d bots with a voice of their own", g_VCount, g_LCount, g_PackPhrases, g_PCount - g_PackPhrases, kept)
}

// ---- each bot's mic habit ---------------------------------------------------------------------
// 0 rarely, 1 sometimes, 2 loves talking; -1 never ("silent" bots). From its card (mic.ini) when it has
// one, else from who it is (gm_people), the same every game: how much it talks counts most, then its age
// (the young are on the mic more), ego, how warm it is, a clan player (used to comms) or someone half
// away, a goof; and a little of its own (its name), so two alike aren't always the same. The app works it
// out the same way for a card (botvoice::mic_habit).
new const HABIT_NAME[][] = { "rarely", "sometimes", "loves" }

habit_index(const s[])
{
	for (new i; i < sizeof HABIT_NAME; i++)
		if (equali(s, HABIT_NAME[i]))
			return i
	return -1
}

habit_of(id, const name[])
{
	new h
	if (g_MicStore && TrieGetCell(g_MicStore, name, h))
		return h
	new talk = trait(id, "talk", 2)
	if (talk <= 0)
		return -1
	return habit_from(talk, trait(id, "age", 2), trait(id, "ego", 1), trait(id, "warmth", 1), trait(id, "role", 0), trait(id, "humor", 0), hash(name, "mic"))
}

// (kept the same as botvoice::mic_habit in the app)
habit_from(talk, age, ego, warmth, role, humor, h)
{
	static const TALK[] = { 0, -4, 0, 4, 6 }       // silent quiet normal chatty spammer
	static const AGE[] = { 2, 2, 0, -2 }           // kid teen adult old
	static const EGO[] = { -1, 0, 2 }              // humble normal showoff
	static const WARMTH[] = { -2, 0, 1 }           // cold neutral warm
	static const ROLE[] = { 0, 0, 1, 2, -2 }       // regular drifter admin clan afk
	static const HUMOR[] = { 0, 0, 1, 1 }          // none dry goofy troll
	new score = TALK[clamp(talk, 0, 4)] + AGE[clamp(age, 0, 3)] + EGO[clamp(ego, 0, 2)] + WARMTH[clamp(warmth, 0, 2)]
		+ ROLE[clamp(role, 0, 4)] + HUMOR[clamp(humor, 0, 3)] + h % 7 - 3
	return score >= 3 ? 2 : score <= -3 ? 0 : 1
}

// how much more or less than the level this bot talks (rarely about a third, loves about one and a half)
Float:habit_weight(h)
{
	return h >= 2 ? 1.6 : h == 1 ? 1.0 : h == 0 ? 0.35 : 0.0
}

// configs/gamemodes/botvoice-near.ini: more phrases for lines the pack has (a line it doesn't have is skipped)
load_near()
{
	new path[192], line[1024], f
	get_localinfo("amxx_configsdir", path, charsmax(path))
	add(path, charsmax(path), "/gamemodes/botvoice-near.ini")
	if (!(f = fopen(path, "rt")))
		return
	new id[16], rest[1000], one[40], tmp[1000]
	while (g_PCount < MAX_PHRASES && fgets(f, line, charsmax(line)))
	{
		trim(line)
		if (!line[0] || line[0] == ';' || line[0] == '#')
			continue
		strtok2(line, id, charsmax(id), rest, charsmax(rest), '=', TRIM_FULL)
		new l = -1
		for (new i; i < g_LCount && l < 0; i++)
			if (equal(g_LName[i], id))
				l = i
		if (l < 0)
			continue
		while (rest[0] && g_PCount < MAX_PHRASES)
		{
			copy(tmp, charsmax(tmp), rest)
			strtok2(tmp, one, charsmax(one), rest, charsmax(rest), '|', TRIM_FULL)
			norm(one)
			if (!one[0])
				continue
			copy(g_PText[g_PCount], charsmax(g_PText[]), one)
			g_PLine[g_PCount++] = l
		}
	}
	fclose(f)
}

lang_index(const s[])
{
	for (new i; i < sizeof LANG_NAME; i++)
		if (equali(s, LANG_NAME[i]))
			return i
	return -1
}

// The voice model's language for a bot chat language (LS_LANG_DIR's code: "de", "pt-BR", "zh-TW"...), -1 when
// the model doesn't speak it ("" counts as English)
model_lang(const code[])
{
	if (!code[0] || equali(code, "en"))
		return L_EN
	if (equali(code, "de"))
		return L_DE
	if (equali(code, "es"))
		return L_ES
	if (equali(code, "pt", 2))
		return L_PT
	if (equali(code, "fr"))
		return L_FR
	if (equali(code, "it"))
		return L_IT
	if (equali(code, "ru"))
		return L_RU
	if (equali(code, "zh", 2))
		return L_ZH
	if (equali(code, "ja"))
		return L_JA
	if (equali(code, "ko"))
		return L_KO
	return -1
}

// The language a bot chats in (gm_botchat's, from its name and the server's settings: ls_botlang.inc)
chat_code(const name[], code[], len)
{
	copy(code, len, LS_LANG_DIR[clamp(ls_bot_lang(name), 0, LS_LANGS - 1)])
}

// The native cast a bot's voice comes from: its chat language's when the pack has one (-1: none)
native_cast(const name[])
{
	new code[8]
	chat_code(name, code, charsmax(code))
	new l = model_lang(code)
	if (l <= L_EN)
		return -1
	for (new v; v < g_VCount; v++)
		if (g_VNative[v] && g_VLang[v] == l)
			return l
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
	g_Habit[id] = -1
	g_BotRest[id] = 0.0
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
	// its mic habit (the same every time for that name); "silent" bots never talk
	new name[32]
	get_user_name(id, name, charsmax(name))
	g_Habit[id] = habit_of(id, name)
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
	new name[32], had[24], v[24], keep = -1
	get_user_name(id, name, charsmax(name))
	// (a card's voice, as the app pinned it for this game: kept whatever the bot chats in)
	new bool:pinned = g_Pinned && TrieGetString(g_Pinned, name, had, charsmax(had))
	if (pinned || TrieGetString(g_Store, name, had, charsmax(had)))
	{
		new i = voice_index(had)
		// (retired: its replacement, followed along a chain of packs)
		copy(v, charsmax(v), had)
		for (new n; i < 0 && n < 8 && TrieGetString(g_Retired, v, v, charsmax(v)); n++)
			i = voice_index(v)
		// (a bot of its own that chats in a language with a native cast gets a voice of it: one stored before
		// the cast came, or while it had none left, is picked again)
		new cast = pinned ? -1 : native_cast(name)
		if (i >= 0 && (cast < 0 || (g_VNative[i] && g_VLang[i] == cast)))
		{
			// (a man's voice stored for a bot that's a woman now, or the other way round: a man or a woman
			// chosen for it in Bot people, or the Men and women slider moved: one that fits is picked again;
			// a card's own voice stays as the person picked it)
			if (pinned || g_VSex[i] == trait(id, "woman", 0))
			{
				// (a kid or a very old bot on a stand-in from before the pack had its ages: one of them now, when the
				// pick finds one; else the stand-in stays)
				new band = age_band(id), said = stated_age(id, band)
				if (!pinned && stand_in(g_VAge[i], band, said))
				{
					new n = pick(id, name)
					if (n >= 0 && age_fits(g_VAge[n], band, said) && !stand_in(g_VAge[n], band, said))
					{
						g_Voice[id] = n
						store(name, n)
						return
					}
				}
				g_Voice[id] = i
				if (!equal(had, g_VName[i]) || pinned)
					store(name, i)
				return
			}
			keep = i
		}
	}
	new i = pick(id, name)
	if (i >= 0)
	{
		g_Voice[id] = i
		store(name, i)
	}
	// (no voice that fits left: the stored one, as before)
	else if (keep >= 0)
		g_Voice[id] = keep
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

// a new bot's voice: its sex, its language (where it's from), its age (its band and the age it says); a voice nobody
// has yet when there's one (then the least used), never one a bot on the server has now
pick(id, const name[])
{
	new region[4]
	new cast = native_cast(name)
	new sex = trait(id, "woman", 0), band = age_band(id), r = trait(id, "region", 0)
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
	return voice_for(id, name, sex, band, stated_age(id, band), lang, cast)
}

// gm_people's age band (kid teen adult old: 0-3; an adult without gm_people)
age_band(id)
{
	return clamp(trait(id, "age", 2), 0, 3)
}

// the age the bot says it is in chat (gm_botchat's made-up life), else its band's middle
stated_age(id, band)
{
	if (id >= 1 && LibraryExists("gm_botchat", LibType_Library))
	{
		new a = botchat_age(id)
		if (a > 0)
			return a
	}
	return AGE_SAY[clamp(band, 0, 3)]
}

// a voice this old fits a bot of this band that says it's this old: in the band, a very old voice only for a bot that
// old (and a bot that old only a very old one)
bool:age_fits(vage, band, said)
{
	return AGE_LO[band] <= vage <= AGE_HI[band] && (vage >= VERY_OLD) == (said >= VERY_OLD)
}

// a voice that stood in for a kid's (past the kid band, or a 16 not near the age it says: the kid voices are 12-15) or
// a very old bot's (younger than VERY_OLD)
bool:stand_in(vage, band, said)
{
	return (band == 0 && (vage > AGE_HI[0] || (vage == AGE_HI[0] && years(vage, said) > NEAR_AGE[0]))) || (said >= VERY_OLD && vage < VERY_OLD)
}

years(a, b)
{
	return a > b ? a - b : b - a
}

// The voice for a bot of this sex, band, stated age, region's language and chat language's native cast (-1: none):
// a bot that chats in a language with a native cast gets one of it (its age, then its band, then the nearest age);
// else one of its age band from its region's voices, then from the English ones (an age that fits counts for more than
// where a voice is from: a fingerprint carries no accent), then the nearest age: its region's within 8 years of its
// band, then any English one. The native casts are kept for the bots that chat in their language.
voice_for(id, const name[], sex, band, said, lang, cast)
{
	new v
	if (cast >= 0)
		for (new pass; pass < 3; pass++)
			if ((v = voice_in(id, name, sex, band, said, cast, true, pass, -1)) >= 0)
				return v
	static const ORDER[][2] = { { 0, 0 }, { 0, 1 }, { 1, 0 }, { 1, 1 }, { 0, 2 }, { 1, 2 } }   // (region 0 / English 1, pass)
	for (new k; k < sizeof ORDER; k++)
	{
		new en = ORDER[k][0]
		if (en == 0 && lang == L_EN)
			continue
		if ((v = voice_in(id, name, sex, band, said, en ? L_EN : lang, false, ORDER[k][1], en ? -1 : 8)) >= 0)
			return v
	}
	return -1
}

// One pass over one group of voices (a native cast, or a language's other voices): pass 0 a voice that fits its age
// (age_fits) near the age it says (NEAR_AGE), 1 any that fits, 2 the nearest age to it (at most `far` years
// from its band; -1 any). The least used first (pass 2: the nearest, then the least used), then the name's own pick.
voice_in(id, const name[], sex, band, said, lang, bool:nat, pass, far)
{
	new best = -1, bu, bh, bd
	for (new v; v < g_VCount; v++)
	{
		if (g_VNative[v] != nat || g_VLang[v] != lang || g_VSex[v] != sex || taken(v, id))
			continue
		new a = g_VAge[v], d = years(a, said)
		if (pass < 2 && !age_fits(a, band, said))
			continue
		if (pass == 0 && d > NEAR_AGE[band])
			continue
		if (pass == 2 && far >= 0 && (a < AGE_LO[band] - far || a > AGE_HI[band] + far))
			continue
		new u = g_TestPick ? 0 : g_Used[v], h = hash(name, g_VName[v])
		if (pass < 2)
			d = 0
		if (best < 0 || d < bd || (d == bd && (u < bu || (u == bu && h < bh))))
		{
			best = v
			bd = d
			bu = u
			bh = h
		}
	}
	return best
}

bool:taken(v, self)
{
	if (g_TestPick)
		return false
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
		{
			new code[8]
			chat_code(name, code, charsmax(code))
			static const BAND[][] = { "kid", "teen", "adult", "old" }
			new band = age_band(i)
			server_print("[botvoice] %s: %s (%s, %d, %s%s), mic %s, chats in %s, %s who says %d", name, g_VName[g_Voice[i]], g_VSex[g_Voice[i]] ? "woman" : "man",
				g_VAge[g_Voice[i]], LANG_NAME[g_VLang[g_Voice[i]]], g_VNative[g_Voice[i]] ? " native" : "", g_Habit[i] < 0 ? "never" : HABIT_NAME[g_Habit[i]], code,
				BAND[band], stated_age(i, band))
		}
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
	if (is_dedicated_server() ? engfunc(EngFunc_GetClientListening, id, bot) != 0 : g_Hears[id][bot])
		return true
	// the dead hear their team, as in CS (the game's own matrix leaves out a dead player who hasn't gone to
	// spectating yet, and every player until the client has said it takes voice)
	new bool:alltalk = g_pAllTalk && get_pcvar_num(g_pAllTalk) != 0
	if (!is_user_alive(id) && is_user_alive(bot) && (alltalk || get_user_team(id) == get_user_team(bot)))
		return true
	// dead bots' chat shown to everyone (gm_botchat_deadchat): its voice reaches the living too, as its
	// typed line would (teammates; everyone with all talk)
	if (!is_user_alive(bot) && is_user_alive(id) && dead_chat_on())
		return alltalk || get_user_team(id) == get_user_team(bot)
	return false
}

bool:dead_chat_on()
{
	if (!g_pDeadChat)
		g_pDeadChat = get_cvar_pointer("gm_botchat_deadchat")
	if (!g_pDeadChat)
		return false
	new v = get_pcvar_num(g_pDeadChat)
	return v < 0 ? !is_dedicated_server() : v != 0
}

listeners(bot)
{
	new n
	for (new i = 1; i <= MaxClients; i++)
		n += hears(i, bot) ? 1 : 0
	return n
}

// Every person the line is for hears the bot: its team's (a team line) or everyone (an all line). False
// when nobody it's for is here, or someone it's for can't hear it (then it's typed).
bool:all_hear(bot, bool:team)
{
	if (get_pcvar_num(g_pDebug))
		return listeners(bot) > 0
	new n
	for (new i = 1; i <= MaxClients; i++)
	{
		if (i == bot || !is_user_connected(i) || is_user_bot(i) || is_user_hltv(i))
			continue
		if (team && get_user_team(i) != get_user_team(bot))
			continue
		if (!hears(i, bot))
			return false
		n++
	}
	return n > 0
}

// ---- bot chat asks: botvoice_say(id, text[], team, lang[]) -> 1 when the bot says it (don't type it) ----
// lang: the line's language (LS_LANG_DIR: "en", "de", "pt-BR"...; "" from an older bot chat: the language the
// bot chats in)

// what happened to each line (gm_botvoice_stats; gm_botvoice_log says each)
enum { ST_PACK, ST_LIVE, ST_TYPED, ST_BUSY, ST_FAIL, ST_UNHEARD, ST_NOVOICE, ST_NOLANG, ST_COUNT }
new const WHY[ST_COUNT][] = { "pack", "live", "talk vs type", "the channel stayed busy",
	"the live line didn't come", "not everyone it's for can hear it", "no voice for it: not in the pack, no live lines",
	"not in the pack, and its language isn't one bots speak aloud" }
new g_St[ST_COUNT], Float:g_Credit

// lines waiting for the channel (one speaker at a time)
new g_QBot[QUEUE], g_QUser[QUEUE], g_QText[QUEUE][LANG_LINE], g_QLang[QUEUE][8], bool:g_QTeam[QUEUE], g_QLine[QUEUE], Float:g_QUntil[QUEUE], bool:g_QAck[QUEUE], bool:g_QFree[QUEUE], g_QN

public n_say(plugin, params)
{
	new id = get_param(1), text[LANG_LINE], code[8]
	get_string(2, text, charsmax(text))
	// (a longer line is cut by get_string byte by byte: never end on half a letter)
	ls_utf8_trim(text)
	line_lang(id, params >= 4 ? 4 : 0, code, charsmax(code))
	return say(id, text, get_param(3) != 0, code)
}

// The line's language from a native's parameter, else the bot's chat language
line_lang(id, param, code[], len)
{
	code[0] = 0
	if (param)
		get_string(param, code, len)
	if (!code[0] && 1 <= id <= MaxClients && is_user_connected(id))
	{
		new name[32]
		get_user_name(id, name, charsmax(name))
		chat_code(name, code, len)
	}
}

// ---- bot chat asks ahead: botvoice_plan(id, text[], team) -> 1 when the bot will say this line on the mic ----
// (an AI Conversation reply: said, it needn't wait the time typing it would take, only a moment to answer.)
// The talk-vs-type choice is made now and kept for that line, when bot chat hands it over (botvoice_say)
// within PLAN_KEEP; who hears it, the channel and the live line are still checked then.
#define PLAN_KEEP 15.0
new g_PlanText[33][LANG_LINE], bool:g_PlanSay[33], Float:g_PlanUntil[33], g_PlanAck[33]

// (a 4th argument, ack: an answer to an order, "ok" / "omw" / "1 sec" - it goes ahead of other bots' waiting
// lines, and with a line already being said or made it may use a close pack phrase rather than wait for a
// live one; an older bot chat passes 3. ack 2: a later taker's answer to an order another bot is already
// answering - a pack phrase or typed, never a live line, so the voice queue stays short and the first
// answer isn't kept waiting)
public n_plan(plugin, params)
{
	new id = get_param(1), text[LANG_LINE], code[8]
	get_string(2, text, charsmax(text))
	ls_utf8_trim(text)
	if (!(1 <= id <= MaxClients))
		return 0
	new ack = params >= 4 ? clamp(get_param(4), 0, 2) : 0
	line_lang(id, params >= 5 ? 5 : 0, code, charsmax(code))
	new line, st, c = choose(id, text, get_param(3) != 0, line, st, -1, ack, code)
	copy(g_PlanText[id], charsmax(g_PlanText[]), text)
	g_PlanSay[id] = c > 0
	g_PlanAck[id] = ack
	g_PlanUntil[id] = get_gametime() + PLAN_KEEP
	return c > 0
}

// The choice made ahead for this line (-1: none); ack: it was planned as an answer to an order
planned(id, const text[], &ack)
{
	ack = 0
	if (!(1 <= id <= MaxClients) || g_PlanUntil[id] < get_gametime() || !equal(g_PlanText[id], text))
		return -1
	g_PlanUntil[id] = 0.0
	ack = g_PlanAck[id]
	return g_PlanSay[id] ? 1 : 0
}

say(id, const text[], bool:team, const code[])
{
	new line, st, ack, plan = planned(id, text, ack)
	new c = choose(id, text, team, line, st, plan, ack, code)
	if (c < 0)
	{
		if (st >= 0)
			decided(id, text, st)
		return 0
	}
	if (!c || !queue_add(id, text, team, line, code, ack != 0, ack == 2 && line >= 0))
	{
		decided(id, text, ST_TYPED)
		return 0
	}
	return 1
}

// Talk or type: 1 said (line: its pack line, or -1 to say it live), 0 typed by choice, -1 it can't be
// said (st: why, -1 when it isn't for the stats). `plan` (a choice made ahead, planned()): 1 or 0 skips
// the dice, the rest is checked as ever. `code`: the line's language; live lines only in the model's own.
choose(id, const text[], bool:team, &line, &st, plan = -1, ack = 0, const code[] = "")
{
	st = -1
	line = -1
	if (!get_pcvar_num(g_pOn) || !(1 <= id <= MaxClients) || !is_user_connected(id) || !is_user_bot(id) || g_Voice[id] < 0)
		return -1
	if (g_pVoice && !get_pcvar_num(g_pVoice))
		return -1
	new n[LANG_LINE]
	copy(n, charsmax(n), text)
	norm(n)
	if (!n[0])
		return -1
	if (!all_hear(id, team))
	{
		st = ST_UNHEARD
		return -1
	}
	new bool:spoken = model_lang(code) >= 0
	new bool:live = live_ready() && spoken
	// (an answer to an order while another line is being said or made, or waits: a close pack phrase - it
	// plays at once - rather than a live line made after the others; on a free channel, the live line's own words)
	line = pack_line(n, live && ack != 2 && !(ack && (g_QN > 0 || !channel_free(get_gametime()))), g_Voice[id])
	// (a later taker's answer: its pack phrase, else typed - never a live line)
	if (ack == 2 && line < 0)
		return 0
	if (line < 0 && !live)
	{
		st = spoken ? ST_NOVOICE : ST_NOLANG
		return -1
	}
	if (plan >= 0)
		return plan
	new Float:talk = get_pcvar_float(g_pTalk) / 100.0, Float:w = habit_weight(g_Habit[id])
	new Float:chance
	if (talk <= 0.0 || w <= 0.0)
		chance = 0.0
	else if (ack == 2)
		chance = floatmin(w, 1.0)    // a later taker's pack phrase: as the pack alone, no live credit spent
	else if (live)
	{
		// kept to the level: what's owed grows by the level with each line and drops by one with each line
		// said, so a line that couldn't be said makes the next ones likelier; the bot's habit shifts it
		g_Credit = floatmin(g_Credit + talk, 3.0)
		chance = floatmin(g_Credit * w, 1.0)
	}
	else
		chance = floatmin(w, 1.0)    // the pack alone: every line it has (from a bot that rarely talks, some)
	return random_float(0.0, 1.0) < chance ? 1 : 0
}

// The pack line for what bot chat typed (normalized): word for word (the pack's phrases, then the near ones),
// else without the filler around it ("lol", "man", "guys"), else a line that starts with a phrase and says
// at most 3 words more ("nice one man", "sorry crashed"); a one-word start only from words that carry a
// line by themselves (nice, sorry, wtf...)
// (exact_only: live lines are ready, and say the line's own words better than a close pack line)
// Only lines the voice has a clip of (v: the bot's voice): a voice without a newer pack's take for a line
// uses the next phrase that fits, a close line of the older pack (botvoice-near.ini), else it's said live
// or typed.
pack_line(const n[], bool:exact_only = false, v = -1)
{
	new l = exact_line(n, exact_only, v)
	if (l >= 0 || exact_only)
		return l
	new t[LANG_LINE]
	copy(t, charsmax(t), n)
	strip_filler(t)
	if (t[0] && !equal(t, n) && (l = exact_line(t, false, v)) >= 0)
		return l
	return lead_line(t[0] ? t : n, v)
}

exact_line(const n[], bool:pack_only = false, v = -1)
{
	for (new p; p < (pack_only ? g_PackPhrases : g_PCount); p++)
		if (equal(n, g_PText[p]) && has_clip(v, g_PLine[p]))
			return g_PLine[p]
	return -1
}

// the voice has this line's clip (v < 0: any voice)
bool:has_clip(v, line)
{
	if (v < 0)
		return true
	new path[192]
	formatex(path, charsmax(path), "%s/%s/%s.lsv", g_Dir, g_VName[v], g_LName[line])
	return bool:file_exists(path)
}

new const FILLER_HEAD[][] = { "lol", "haha", "lmao", "xd", "ok", "oh", "ah", "ahh", "man", "dude", "bro", "omg", "well", "so", "uh", "um", "hmm", "guys", "yo" }
new const FILLER_TAIL[][] = { "lol", "haha", "lmao", "xd", "man", "dude", "bro", "guys", "all", "team", "pls", "plz", "please", "mate", "lads", "boys", "now", "again", "though", "tho", "rn", "p", "d" }
new const LEAD_ONE[][] = { "nice", "ns", "gg", "ty", "thx", "thanks", "sorry", "sry", "mb", "omg", "wtf", "lol", "haha", "lmao", "ugh", "wait", "omw", "coming", "nt", "cmon", "close", "unlucky", "copy", "roger", "dude", "bro", "noway", "lucky", "help", "backup", "careful", "how", "lit", "hit", "tagged", "eco", "planted" }

bool:one_of(const w[], const list[][], n)
{
	for (new i; i < n; i++)
		if (equal(w, list[i]))
			return true
	return false
}

strip_filler(s[])
{
	for (new k; k < 4; k++)
	{
		new sp = contain(s, " ")
		if (sp <= 0)
			break
		new w[16]
		copy(w, min(sp, charsmax(w)), s)
		if (!one_of(w, FILLER_HEAD, sizeof FILLER_HEAD))
			break
		copy(s, 191, s[sp + 1])
	}
	for (new k; k < 4; k++)
	{
		new len = strlen(s), sp = -1
		for (new i = len - 1; i > 0 && sp < 0; i--)
			if (s[i] == ' ')
				sp = i
		if (sp <= 0 || !one_of(s[sp + 1], FILLER_TAIL, sizeof FILLER_TAIL))
			break
		s[sp] = 0
	}
}

words(const s[])
{
	if (!s[0])
		return 0
	new n = 1
	for (new i; s[i]; i++)
		if (s[i] == ' ')
			n++
	return n
}

lead_line(const s[], v = -1)
{
	new best = -1, blen
	for (new p; p < g_PCount; p++)
	{
		new len = strlen(g_PText[p])
		if (len <= blen || s[len] != ' ' || !equal(s, g_PText[p], len) || !has_clip(v, g_PLine[p]))
			continue
		// (at most 3 words after it; a one-word start only from LEAD_ONE)
		if (words(s[len + 1]) > 3)
			continue
		if (contain(g_PText[p], " ") < 0 && !one_of(g_PText[p], LEAD_ONE, sizeof LEAD_ONE))
			continue
		best = g_PLine[p]
		blen = len
	}
	return best
}

// Someone real on the server (not a bot, not HLTV)
bool:people_here()
{
	for (new i = 1; i <= MaxClients; i++)
		if (is_user_connected(i) && !is_user_bot(i) && !is_user_hltv(i))
			return true
	return false
}

bool:live_ready()
{
	// (live lines need someone to hear them: never on a server with bots only - gm_botvoice_debug's
	// bench aside, as all_hear)
	if (!get_pcvar_num(g_pDebug) && !people_here())
		return false
	new addr[8]
	get_pcvar_string(g_pLive, addr, charsmax(addr))
	return addr[0] && !g_Paused && get_gametime() >= g_LiveDownUntil
}

// (free: a later taker's pack phrase, said without spending the credit: it never added to it either, and the
// first answers of the next orders, live or pack, would be typed for it - c13's voice gate: 6 of 12 typed)
decided(id, const text[], st, const what[] = "", bool:free = false)
{
	g_St[st]++
	if ((st == ST_PACK && !free) || st == ST_LIVE)
		g_Credit = floatmax(g_Credit - 1.0, -1.0)
	if (!get_pcvar_num(g_pLog))
		return
	new name[32]
	get_user_name(id, name, charsmax(name))
	if (st == ST_PACK || st == ST_LIVE)
		log_amx("[botvoice] %s (%s, mic %s) says '%s' (%s%s%s, %.1f s), heard by %d", name, g_VName[g_Voice[id]], g_Habit[id] < 0 ? "never" : HABIT_NAME[g_Habit[id]],
			text, WHY[st], what[0] ? " " : "", what, g_Count[id] * g_Step[id], listeners(id))
	else
		log_amx("[botvoice] %s (mic %s) types '%s' (%s)", name, g_Habit[id] < 0 ? "never" : HABIT_NAME[g_Habit[id]], text, WHY[st])
}

public cmd_stats()
{
	new arg[8]
	read_argv(1, arg, charsmax(arg))
	if (equal(arg, "reset"))
	{
		arrayset(g_St, 0, sizeof g_St)
		g_Credit = 0.0
		server_print("[botvoice] stats reset")
		return PLUGIN_HANDLED
	}
	new said = g_St[ST_PACK] + g_St[ST_LIVE], typed = g_St[ST_TYPED] + g_St[ST_BUSY] + g_St[ST_FAIL]
	server_print("[botvoice] stats: said %d (pack %d, live %d), typed %d (by choice %d, channel busy %d, live failed %d): %d%% said; typed as nobody it's for could hear it %d, with no voice for it %d, in a language bots don't speak aloud %d; talk %d%%, live lines %s",
		said, g_St[ST_PACK], g_St[ST_LIVE], typed, g_St[ST_TYPED], g_St[ST_BUSY], g_St[ST_FAIL], said + typed ? said * 100 / (said + typed) : 0,
		g_St[ST_UNHEARD], g_St[ST_NOVOICE], g_St[ST_NOLANG], get_pcvar_num(g_pTalk), live_ready() ? "ready" : "off")
	return PLUGIN_HANDLED
}

// ---- one speaker at a time ------------------------------------------------------------------------

// (free: a later taker's pack phrase, which spends none of the live lines' credit: choose())
bool:queue_add(id, const text[], bool:team, line, const code[], bool:ack = false, bool:free = false)
{
	if (g_QN >= QUEUE)
		return false
	// (one of its own waiting at a time: a second is typed)
	for (new i; i < g_QN; i++)
		if (g_QBot[i] == id)
			return false
	g_QBot[g_QN] = id
	g_QUser[g_QN] = get_user_userid(id)
	copy(g_QText[g_QN], charsmax(g_QText[]), text)
	copy(g_QLang[g_QN], charsmax(g_QLang[]), code)
	g_QTeam[g_QN] = team
	g_QLine[g_QN] = line
	g_QUntil[g_QN] = get_gametime() + QUEUE_WAIT
	g_QAck[g_QN] = ack
	g_QFree[g_QN] = free
	g_QN++
	queue_run()
	return true
}

queue_drop(i)
{
	for (new j = i; j < g_QN - 1; j++)
	{
		g_QBot[j] = g_QBot[j + 1]
		g_QUser[j] = g_QUser[j + 1]
		copy(g_QText[j], charsmax(g_QText[]), g_QText[j + 1])
		copy(g_QLang[j], charsmax(g_QLang[]), g_QLang[j + 1])
		g_QTeam[j] = g_QTeam[j + 1]
		g_QLine[j] = g_QLine[j + 1]
		g_QUntil[j] = g_QUntil[j + 1]
		g_QAck[j] = g_QAck[j + 1]
		g_QFree[j] = g_QFree[j + 1]
	}
	g_QN--
}

// nobody talking: no bot's clip playing or being made, the host not talking to the bots, and a short gap
// since the last one ended
bool:channel_free(Float:now)
{
	if (g_HostTalk && now - g_HostTalkAt > 20.0)
		g_HostTalk = false    // (a key that never said it was let go)
	if (g_LiveSock || g_HostTalk || now < g_ChanFree || now < g_HostQuietAt + GAP)
		return false
	for (new i = 1; i <= MaxClients; i++)
		if (g_File[i])
			return false
	return true
}

public task_queue()
{
	if (g_QN)
		queue_run()
}

queue_run()
{
	new Float:now = get_gametime()
	for (new i = 0; i < g_QN; i++)
	{
		new id = g_QBot[i]
		if (!is_user_connected(id) || get_user_userid(id) != g_QUser[i])
		{
			queue_drop(i--)
			continue
		}
		if (now > g_QUntil[i])
		{
			new text[LANG_LINE], bool:team = g_QTeam[i]
			copy(text, charsmax(text), g_QText[i])
			queue_drop(i--)
			typed_back(id, text, team)
			decided(id, text, ST_BUSY)
		}
	}
	if (!channel_free(now))
		return
	// (answers to an order go first: the person who gave it hears it was taken before the chat waiting
	// behind it, as people on a mic answer a call before going on talking; in order of arrival within each)
	for (new pass = 0; pass < 2; pass++)
	for (new i = 0; i < g_QN; i++)
	{
		new id = g_QBot[i]
		if (now < g_BotRest[id] || g_QAck[i] != (pass == 0))
			continue
		new text[LANG_LINE], code[8], bool:team = g_QTeam[i], line = g_QLine[i], bool:free = g_QFree[i]
		copy(text, charsmax(text), g_QText[i])
		copy(code, charsmax(code), g_QLang[i])
		queue_drop(i)
		// (the people it's for may have died or moved meanwhile)
		if (!all_hear(id, team))
		{
			typed_back(id, text, team)
			decided(id, text, ST_UNHEARD)
		}
		else if (line >= 0 && play_line(id, line))
			decided(id, text, ST_PACK, g_LName[line], free)
		else if (!live_ready() || model_lang(code) < 0 || !live_ask(id, text, team, code))
		{
			typed_back(id, text, team)
			decided(id, text, ST_FAIL)
		}
		return
	}
}

// A line that ends up typed after all: through bot chat (it shows a dead bot's line to the living too, as
// when it types), else typed here
typed_back(id, const text[], bool:team)
{
	if (!is_user_connected(id))
		return
	new t[LANG_LINE]
	copy(t, charsmax(t), text)
	if (callfunc_begin("botvoice_typed", "gm_botchat.amxx") == 1)
	{
		callfunc_push_int(id)
		callfunc_push_str(t, false)
		callfunc_push_int(team ? 1 : 0)
		callfunc_end()
		return
	}
	engclient_cmd(id, team ? "say_team" : "say", t)
}

// The host talks to the bots (gm_extras: Play voice's push-to-talk key, or ls-voice hearing him): bots
// wait for him to finish
public on_host_talk(on)
{
	g_HostTalk = on != 0
	if (g_HostTalk)
		g_HostTalkAt = get_gametime()
	else
		g_HostQuietAt = get_gametime()
}

bool:play_line(bot, line)
{
	new path[192]
	formatex(path, charsmax(path), "%s/%s/%s.lsv", g_Dir, g_VName[g_Voice[bot]], g_LName[line])
	return start(bot, path)
}

// ---- playing a clip: its packets go out as the bot's own voice ---------------------------------

bool:start(bot, const path[])
{
	for (new i = 1; i <= MaxClients; i++)
		if (g_File[i])
			return false
	new head[4], count, ms
	new f = fopen(path, "rb")
	if (!f)
		return false
	if (fread_blocks(f, head, 4, BLOCK_BYTE) != 4 || head[0] != 'L' || head[1] != 'S' || head[2] != 'V' || head[3] != '1'
		|| !fread(f, count, BLOCK_SHORT) || !fread(f, ms, BLOCK_SHORT) || !(1 <= count <= 1000) || !(20 <= ms <= 200)
		|| !lsv_whole(f, count))
	{
		if (get_pcvar_num(g_pLog))
			log_amx("[botvoice] %s isn't a whole clip: not said", path)
		fclose(f)
		return false
	}
	g_File[bot] = f
	g_Left[bot] = g_Count[bot] = count
	g_Sent[bot] = 0
	g_Reach[bot] = 0
	g_Start[bot] = get_gametime()
	g_Step[bot] = ms / 1000.0
	// (the next speaker after a short gap; this one rests a little longer)
	new Float:len = count * g_Step[bot]
	g_ChanFree = g_Start[bot] + len + GAP
	g_BotRest[bot] = g_Start[bot] + len + REST
	return true
}

// Every packet the clip's head counts is in the file (a clip cut short would stop mid-word, the channel
// still held for its whole length); the file is left at the first packet
bool:lsv_whole(f, count)
{
	new len
	for (new i; i < count; i++)
		if (!fread(f, len, BLOCK_SHORT) || !(12 <= len <= MAX_PACKET) || fseek(f, len, SEEK_CUR) != 0)
			return false
	// (fseek past the end isn't an error: the file's own length says it)
	new end = ftell(f)
	fseek(f, 0, SEEK_END)
	if (ftell(f) < end)
		return false
	fseek(f, 8, SEEK_SET)
	return true
}

stop(bot)
{
	if (g_File[bot])
	{
		fclose(g_File[bot])
		if (get_pcvar_num(g_pLog))
		{
			new name[32]
			get_user_name(bot, name, charsmax(name))
			log_amx("[botvoice] %s's clip: %d of %d packets sent (%.2f of %.2f s)", name, g_Sent[bot], g_Count[bot],
				g_Sent[bot] * g_Step[bot], g_Count[bot] * g_Step[bot])
		}
	}
	g_File[bot] = 0
}

public fw_frame()
{
	static Float:now, n
	now = get_gametime()
	frame_watch(now)
	// (the queue and a live line being made: every 0.05 s)
	if (now >= g_QueueNext)
	{
		g_QueueNext = now + POLL_EVERY
		task_queue()
	}
	if (g_LiveSock > 0 && now >= g_LiveNext)
	{
		g_LiveNext = now + POLL_EVERY
		task_live()
	}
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
	// (nobody on the server: no live lines are made - all_hear - so nothing to pause or log either)
	if (!addr[0] || !people_here())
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
// request: "SAY@<ms><tab>voice<tab>line's language code<tab>text<newline>" (ms: how long the game waits for it,
// gm_botvoice_live_wait - ls-tts gives up on it by then; "SAY" without it to an ls-tts from before 2.0); answer: "OK<tab>base64 of the .lsv<newline>"
// or "ERR<tab>why<newline>". Nothing back in time: the line is typed after all, and the model is left
// alone for 10 s.

// The connection to tts_live (0: none, it isn't set or won't connect)
live_open()
{
	new addr[64]
	get_pcvar_string(g_pLive, addr, charsmax(addr))
	new colon = contain(addr, ":")
	if (colon <= 0)
		return 0
	new port = str_to_num(addr[colon + 1]), err
	addr[colon] = 0
	new sock = socket_open(addr, port, SOCKET_TCP, err, SOCK_NON_BLOCKING)
	return sock > 0 ? sock : 0
}

// How long this game waits for a live line (gm_botvoice_live_wait), in ms: told to ls-tts, so it never spends its turn
// on a line the game has already typed
live_wait_ms()
{
	return clamp(floatround(get_pcvar_float(g_pLiveWait) * 1000.0), 100, 60000)
}

bool:live_ask(id, const text[], bool:team, const code[])
{
	new sock = live_open()
	if (!sock)
	{
		g_LiveDownUntil = get_gametime() + 30.0
		return false
	}
	new clean[LANG_LINE]
	copy(clean, charsmax(clean), text)
	for (new i; clean[i]; i++)
		if (clean[i] == '^t' || clean[i] == '^n' || clean[i] == '^r')
			clean[i] = ' '
	// (the line's own language, which the model is told: "de", "pt-BR"...; never guessed from its letters)
	new lc[8] = "en"
	if (code[0])
		copy(lc, charsmax(lc), code)
	if (g_LiveNoMs)
		formatex(g_LiveReq, charsmax(g_LiveReq), "SAY^t%s^t%s^t%s^n", g_VName[g_Voice[id]], lc, clean)
	else
		formatex(g_LiveReq, charsmax(g_LiveReq), "SAY@%d^t%s^t%s^t%s^n", live_wait_ms(), g_VName[g_Voice[id]], lc, clean)
	copy(g_LiveText, charsmax(g_LiveText), text)
	g_LiveSock = sock
	g_LiveBot = id
	g_LiveUser = get_user_userid(id)
	g_LiveTeam = team
	g_LiveSent = 0
	live_answer_reset()
	g_LiveAt = get_gametime()
	if (socket_is_writable(sock, 0))
		g_LiveSent = max(socket_send(sock, g_LiveReq, strlen(g_LiveReq)), 0)
	// (its answer is looked for every 0.05 s: fw_frame)
	g_LiveNext = get_gametime() + POLL_EVERY
	return true
}

live_close()
{
	if (g_LiveSock > 0)
		socket_close(g_LiveSock)
	g_LiveSock = 0
	g_LiveBot = 0
	live_answer_reset()
}

// a new answer: nothing heard yet (a clip's file half written is closed; the next line reuses its name)
live_answer_reset()
{
	if (g_LiveFile)
		fclose(g_LiveFile)
	g_LiveFile = 0
	g_LiveHead[0] = 0
	g_LiveHeadLen = 0
	g_LiveOk = false
	g_LiveAcc = 0
	g_LiveBits = 0
	g_LiveBytes = 0
	g_LiveOutN = 0
}

// the clip's bytes decoded so far, into its file
live_flush()
{
	if (g_LiveFile && g_LiveOutN)
		fwrite_blocks(g_LiveFile, g_LiveOut, g_LiveOutN, BLOCK_BYTE)
	g_LiveOutN = 0
}

// One letter of the answer. Its head first: "OK^t" opens the clip's file (the last few names, reused), and
// from then on each base64 letter goes into it; any other head is kept (up to LIVE_HEAD) for live_heard.
// False: the clip can't be written, or is longer than any clip can be.
bool:live_take(c)
{
	if (!g_LiveOk)
	{
		if (g_LiveHeadLen < LIVE_HEAD - 1)
		{
			g_LiveHead[g_LiveHeadLen++] = c
			g_LiveHead[g_LiveHeadLen] = 0
		}
		if (g_LiveHeadLen == 3 && equal(g_LiveHead, "OK^t"))
		{
			formatex(g_LivePath, charsmax(g_LivePath), "%s/live", g_Dir)
			if (!dir_exists(g_LivePath))
				mkdir(g_LivePath)
			formatex(g_LivePath, charsmax(g_LivePath), "%s/live/%d.lsv", g_Dir, g_LiveN++ % 8)
			g_LiveFile = fopen(g_LivePath, "wb")
			g_LiveOk = true
			return g_LiveFile != 0
		}
		return true
	}
	new v
	if (c >= 'A' && c <= 'Z') v = c - 'A'
	else if (c >= 'a' && c <= 'z') v = c - 'a' + 26
	else if (c >= '0' && c <= '9') v = c - '0' + 52
	else if (c == '+') v = 62
	else if (c == '/') v = 63
	else return true
	g_LiveAcc = ((g_LiveAcc << 6) | v) & 0xFFFFFF
	g_LiveBits += 6
	if (g_LiveBits >= 8)
	{
		g_LiveBits -= 8
		if (++g_LiveBytes > LIVE_CLIP)
			return false
		g_LiveOut[g_LiveOutN++] = (g_LiveAcc >> g_LiveBits) & 0xFF
		if (g_LiveOutN == sizeof g_LiveOut)
			live_flush()
	}
	return true
}

// An ls-tts from before 2.0 didn't know "SAY@<ms>": the same line asked again as plain "SAY" in the time left, and
// so for the rest of the map. False when it can't be
bool:live_plain_again()
{
	new tab = contain(g_LiveReq, "^t")
	if (g_LiveNoMs || !equal(g_LiveReq, "SAY@", 4) || tab < 0)
		return false
	g_LiveNoMs = true
	log_amx("[botvoice] ls-tts is from before 2.0 (it doesn't take the game's wait): lines are asked the older way")
	new rest[LIVE_REQ]
	copy(rest, charsmax(rest), g_LiveReq[tab])
	formatex(g_LiveReq, charsmax(g_LiveReq), "SAY%s", rest)
	socket_close(g_LiveSock)
	g_LiveSock = live_open()
	if (!g_LiveSock)
		return false
	g_LiveSent = 0
	live_answer_reset()
	if (socket_is_writable(g_LiveSock, 0))
		g_LiveSent = max(socket_send(g_LiveSock, g_LiveReq, strlen(g_LiveReq)), 0)
	return true
}

// gave up on it: typed after all, and the model left alone for a little while
live_fail()
{
	new id = g_LiveBot
	if (id && is_user_connected(id) && get_user_userid(id) == g_LiveUser)
	{
		typed_back(id, g_LiveText, g_LiveTeam)
		decided(id, g_LiveText, ST_FAIL)
	}
	g_LiveDownUntil = get_gametime() + 10.0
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
	// (the game's wait is for the line to be made; once its answer has begun coming, a long clip gets a moment more
	// to arrive whole)
	if (get_gametime() - g_LiveAt > get_pcvar_float(g_pLiveWait) + (g_LiveHeadLen ? 2.0 : 0.0))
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
	static chunk[1024]
	for (new reads; reads < LIVE_READS && socket_is_readable(sock, 0); reads++)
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
				live_heard()
				return
			}
			if (!live_take(chunk[i]))
			{
				live_fail()
				return
			}
		}
		live_flush()
	}
}

live_heard()
{
	new id = g_LiveBot
	if (!g_LiveOk && equal(g_LiveHead, "ERR^tbad request") && live_plain_again())
		return
	if (!g_LiveOk || !g_LiveFile || !is_user_connected(id) || get_user_userid(id) != g_LiveUser)
	{
		live_fail()
		return
	}
	// the clip's file, whole (start() plays it only when every packet its head counts is in it)
	live_flush()
	fclose(g_LiveFile)
	g_LiveFile = 0
	if (!start(id, g_LivePath))
	{
		live_fail()
		return
	}
	decided(id, g_LiveText, ST_LIVE)
	live_close()
}

// ---- selftest ----------------------------------------------------------------------------------------------------
// gm_botvoice_selftest: the age match on two made-up packs, today's (youngest 16, oldest 66) and the 2.0 remake's (kid
// voices 12-15, very old ones 75-90), PASS or FAIL each. The real pack is read again after it (load_pack).
st_voice(const name[], sex, age, lang, bool:nat)
{
	if (g_VCount >= MAX_VOICES)
		return
	copy(g_VName[g_VCount], charsmax(g_VName[]), name)
	g_VSex[g_VCount] = sex
	g_VAge[g_VCount] = age
	g_VLang[g_VCount] = lang
	g_VNative[g_VCount++] = nat
}

st_pack(bool:after)
{
	g_VCount = 0
	static const EN_M[] = { 16, 17, 19, 23, 30, 41, 55, 66 }
	static const EN_F[] = { 18, 24, 50 }
	static const DE_M[] = { 17, 24, 41, 56 }
	static const DE_F[] = { 18, 30 }
	for (new i; i < sizeof EN_M; i++) st_voice(fmt("en_m%d", EN_M[i]), 0, EN_M[i], L_EN, false)
	for (new i; i < sizeof EN_F; i++) st_voice(fmt("en_f%d", EN_F[i]), 1, EN_F[i], L_EN, false)
	for (new i; i < sizeof DE_M; i++) st_voice(fmt("de_m%d", DE_M[i]), 0, DE_M[i], L_DE, true)
	for (new i; i < sizeof DE_F; i++) st_voice(fmt("de_f%d", DE_F[i]), 1, DE_F[i], L_DE, true)
	if (!after)
		return
	static const KID_M[] = { 12, 13, 14, 15 }
	static const KID_F[] = { 13, 14 }
	static const OLD_M[] = { 76, 84, 89 }
	static const OLD_F[] = { 79, 86 }
	for (new i; i < sizeof KID_M; i++) st_voice(fmt("en_k_m%d", KID_M[i]), 0, KID_M[i], L_EN, false)
	for (new i; i < sizeof KID_F; i++) st_voice(fmt("en_k_f%d", KID_F[i]), 1, KID_F[i], L_EN, false)
	for (new i; i < sizeof OLD_M; i++) st_voice(fmt("en_o_m%d", OLD_M[i]), 0, OLD_M[i], L_EN, false)
	for (new i; i < sizeof OLD_F; i++) st_voice(fmt("en_o_f%d", OLD_F[i]), 1, OLD_F[i], L_EN, false)
	st_voice("de_k_m13", 0, 13, L_DE, true)
	st_voice("de_k_m14", 0, 14, L_DE, true)
	st_voice("de_k_f12", 1, 12, L_DE, true)
	st_voice("de_o_m80", 0, 80, L_DE, true)
	st_voice("de_o_f82", 1, 82, L_DE, true)
}

// one bot (sex, band, the age it says, its region's language, its cast) on every name of a few: each pick's age in lo..hi,
// a native one when `native`
st_case(&pass, &fail, const what[], sex, band, said, lang, cast, lo, hi, bool:nat)
{
	static const NAMES[][] = { "Rocco", "Pip", "xXKillerXx", "Leek", "Oma", "Sven", "kid123", "Opa Heinz" }
	new bad[24]
	for (new n; n < sizeof NAMES; n++)
	{
		new v = voice_for(0, NAMES[n], sex, band, said, lang, cast)
		if (v < 0 || g_VAge[v] < lo || g_VAge[v] > hi || g_VNative[v] != nat)
		{
			if (v < 0)
				copy(bad, charsmax(bad), "none")
			else
				copy(bad, charsmax(bad), g_VName[v])
			break
		}
	}
	if (bad[0])
	{
		fail++
		server_print("[selftest] FAIL %s: %s (want %d-%d%s)", what, bad, lo, hi, nat ? " native" : "")
	}
	else
	{
		pass++
		server_print("[selftest] PASS %s", what)
	}
}

public cmd_selftest()
{
	new pass, fail
	g_TestPick = true
	// a pack from before the remake: the nearest age there is
	st_pack(false)
	st_case(pass, fail, "before: kid boy says 13 -> the youngest (16)", 0, 0, 13, L_EN, -1, 16, 16, false)
	st_case(pass, fail, "before: kid girl says 14 -> nearest (18)", 1, 0, 14, L_EN, -1, 18, 18, false)
	st_case(pass, fail, "before: grandpa says 84 -> the oldest (66)", 0, 3, 84, L_EN, -1, 66, 66, false)
	st_case(pass, fail, "before: grandma says 80 -> the oldest (50)", 1, 3, 80, L_EN, -1, 50, 50, false)
	st_case(pass, fail, "before: old man says 44 -> 40-56", 0, 3, 44, L_EN, -1, 40, 56, false)
	st_case(pass, fail, "before: teen says 17 -> 15-21", 0, 1, 17, L_EN, -1, 15, 21, false)
	st_case(pass, fail, "before: German kid -> German cast's youngest (17)", 0, 0, 14, L_DE, L_DE, 17, 17, true)
	st_case(pass, fail, "before: German grandpa -> German cast's oldest (56)", 0, 3, 81, L_DE, L_DE, 56, 56, true)
	st_voice("dereg_m19", 0, 19, L_DE, false)
	st_case(pass, fail, "before: German kid in English -> the English 16 (in the kid band) before his region's 19", 0, 0, 14, L_DE, -1, 16, 16, false)
	// the remake's pack: kids and the very old get their own
	st_pack(true)
	st_case(pass, fail, "after: kid boy says 13 -> 12-15", 0, 0, 13, L_EN, -1, 12, 15, false)
	st_case(pass, fail, "after: kid boy says 15 -> 13-16", 0, 0, 15, L_EN, -1, 13, 16, false)
	st_case(pass, fail, "after: kid girl says 14 -> 13-14", 1, 0, 14, L_EN, -1, 13, 14, false)
	st_case(pass, fail, "after: grandpa says 84 -> 75-90", 0, 3, 84, L_EN, -1, 75, 90, false)
	st_case(pass, fail, "after: grandma says 78 -> 75-90", 1, 3, 78, L_EN, -1, 75, 90, false)
	st_case(pass, fail, "after: old man says 44 -> 40-56, never very old", 0, 3, 44, L_EN, -1, 40, 56, false)
	st_case(pass, fail, "after: old woman says 47 -> 50, never very old", 1, 3, 47, L_EN, -1, 50, 50, false)
	st_case(pass, fail, "after: adult says 28 -> 22-41", 0, 2, 28, L_EN, -1, 22, 41, false)
	st_case(pass, fail, "after: teen says 16 -> 15-19", 0, 1, 16, L_EN, -1, 15, 19, false)
	st_case(pass, fail, "after: German kid boy -> German cast 13-14", 0, 0, 13, L_DE, L_DE, 13, 14, true)
	st_case(pass, fail, "after: German kid girl -> German cast 12", 1, 0, 14, L_DE, L_DE, 12, 12, true)
	st_case(pass, fail, "after: German grandpa -> German cast 80", 0, 3, 85, L_DE, L_DE, 80, 80, true)
	st_case(pass, fail, "after: German old man says 40 -> German cast 41", 0, 3, 40, L_DE, L_DE, 41, 41, true)
	// (a German bot that chats in English: a kid's or a grandpa's English voice before a German one of another age)
	st_voice("dereg_m17", 0, 17, L_DE, false)
	st_voice("dereg_m30", 0, 30, L_DE, false)
	st_voice("dereg_m60", 0, 60, L_DE, false)
	st_case(pass, fail, "after: German kid in English -> an English kid voice", 0, 0, 13, L_DE, -1, 12, 15, false)
	st_case(pass, fail, "after: German grandpa in English -> an English very old voice", 0, 3, 80, L_DE, -1, 75, 90, false)
	st_case(pass, fail, "after: German adult in English -> his region's own (30)", 0, 2, 31, L_DE, -1, 30, 30, false)
	// a stand-in is swapped for a fitting voice only for kids and the very old
	new const SI[][] = { { 17, 0, 13, 1 }, { 16, 0, 13, 1 }, { 16, 0, 15, 0 }, { 17, 0, 15, 1 }, { 13, 0, 15, 0 }, { 66, 3, 84, 1 }, { 66, 3, 44, 0 }, { 19, 2, 20, 0 },
		{ 24, 1, 17, 0 } }
	for (new i; i < sizeof SI; i++)
	{
		new bool:ok = stand_in(SI[i][0], SI[i][1], SI[i][2]) == (SI[i][3] != 0)
		if (ok)
			pass++
		else
			fail++
		server_print("[selftest] %s stand-in voice %d, band %d, says %d -> %s", ok ? "PASS" : "FAIL", SI[i][0], SI[i][1], SI[i][2], SI[i][3] ? "re-picked" : "kept")
	}
	// the table: every kid's stated age (gm_botchat: 13-15) is in the kid band; a very old voice never fits a bot under 70
	new bool:ok = true
	for (new a = 13; a <= 15; a++)
		ok = ok && AGE_LO[0] <= a <= AGE_HI[0]
	for (new a = 35; a < VERY_OLD; a++)
		ok = ok && !age_fits(80, 3, a)
	if (ok)
		pass++
	else
		fail++
	server_print("[selftest] %s table: kids 13-15 in %d-%d, no very old voice under %d", ok ? "PASS" : "FAIL", AGE_LO[0], AGE_HI[0], VERY_OLD)
	g_TestPick = false
	load_pack()
	server_print("[selftest] botvoice ages: %d passed, %d failed", pass, fail)
	return PLUGIN_HANDLED
}
