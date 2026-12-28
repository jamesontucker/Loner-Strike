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
// people from there), from the pack's other voices only when the cast has none left that fits. Pack 2f adds
// native casts for Latvian, Polish, Turkish and Ukrainian (speech-to-text hears them, the model can't say them):
// a bot that chats in one of those gets one of their voices too, and says the pack's lines in it (the rest typed).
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
//   gm_botvoice_selftest    the age match on made-up packs (before and after the kid and very old voices), and pack 2f's
//                           Latvian, Polish, Turkish and Ukrainian casts, PASS or FAIL each; the real pack is read again after it
//
// Ages: a bot's voice fits the age it says in chat (gm_botchat's botchat_age: "im 13", a grandpa gamer's 84): first a
// voice of its age band (AGE_LO/AGE_HI) near it (NEAR_AGE), then any of its band, then the nearest age there
// is (a pack without kid or very old voices). A bot that got a stand-in before the kid or very old voices came gets
// one of them once they're there (only those two: every other stored voice stays).
//
// Mic spammers (gm_micspam 0 off, the default; gm_micspam_bots how many: rare, some, lots; gm_micspam_rate how often
// they play: now and then, often, constantly; a named bot's own micspam= in Bot people: never, music or sound
// clips, over who it is): a few bots, the kind of people who would (young, chatty,
// goofy or trolls, into music), play songs or spam sound clips over the voice chat as 1.6 pub players did with
// HLDJ, HLSS or "Stereo Mix": a song for 20 s to a minute (sometimes typing what it is), or a short clip a few
// times over. In freeze time, after a kill, while dead, while waiting, after a round, and now and then at the
// wrong time; rarely while they're alive in a round, never in a clutch; in a Career match's live rounds only a
// bot whose personality really fits, and rarely. They stop when told ("stop the music", "turn that off", a
// votekick: typed, or said with voice to text through gm_botchat), and other bots react now and then ("turn that
// crap off", "nice song"). One speaker at a time like every bot line (other bots type while a song plays), the
// game's rules for who hears it, and the scoreboard's mute (vban) for this and every bot voice. gm_micspam_music
// and gm_micspam_sounds turn songs or sound spam off. The soundboard: data/gm_micspam/clips.ini
// ("id<tab>music|sound<tab>seconds<tab>name") and <id>.lsv, written by the app (Bots > AI & voice > Mic spammers).
// console: gm_micspam_reload, gm_micspam_who, gm_micspam_play <bot> [clip id] (tests), gm_botvoice_selftest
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
#include <ls_botsay>

native people_get(id, const key[])
native people_voice(const name[], out[], len)
native people_micspam(const name[])
native people_hobby(id, which, out[], len)
// gm_botchat (optional): a line from a section now; one about a thing
native botchat_say_now(id, const section[], other, bool:team)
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
#define MAX_LINES 2048      // (pack 2e: ~600 lines; 2f: 755; 2g: 2f plus eight more native casts' own and core lines, ~1300)
#define MAX_PHRASES 4096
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

// the voices' languages (voices.ini's 4th field): the voice model's ten (L_EN..L_ZH: live lines), then the native casts
// the pack has for speech-to-text languages the model doesn't speak (pack 2f: L_LV..L_UK; pack 2g: L_RO..L_HU; pack lines only)
enum { L_EN, L_DE, L_RU, L_PT, L_FR, L_ES, L_IT, L_JA, L_KO, L_ZH, L_LV, L_PL, L_TR, L_UK, L_RO, L_BG, L_CS, L_SR, L_HR, L_LT, L_KK, L_UZ, L_HU }
new const LANG_NAME[][] = { "English", "German", "Russian", "Portuguese", "French", "Spanish", "Italian", "Japanese", "Korean", "Chinese",
	"Latvian", "Polish", "Turkish", "Ukrainian", "Romanian", "Bulgarian", "Czech", "Serbian", "Croatian", "Lithuanian", "Kazakh", "Uzbek",
	"Hungarian" }
// gm_people's regions (people.ini order) -> the language a bot from there speaks with friends
new const REGIONS[][] = { "us","uk","de","se","pl","ru","br","fr","nl","es","au","fi","dk","lv","tr","ua","cn","ro","bg","rs","hr","cz","sk","hu","lt","it","pt","kz","az","uz","vn","id","mn","gr","ee","by","ph","my","tw","jp","kr","th" }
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
// A live line that didn't come: the model slow (busy card: a game, OBS, Discord on it too) or down. Slow: a short
// pause that grows only while answers keep not coming (g_LiveMiss in a row), and for a while close pack phrases
// are said rather than asking it (g_LiveSlowUntil); down (errors, a closed connection): 10 s, as before.
enum { LF_SLOW, LF_DOWN, LF_LOCAL, LF_CHAT }
#define SLOW_KEEP 30.0
new g_LiveMiss, Float:g_LiveSlowUntil
// Chat lines (banter, replies; not answers to an order) may wait longer while the model is slow, as a real player's
// reply comes a few seconds late: g_ChatWait grows by a second with each chat line that didn't come, and follows how
// long answers really take, up to CHAT_WAIT_MAX. Their timeouts never count toward "down". Answers to an order keep
// the game's own wait, and never wait behind a chat line being made (its pack phrase, else typed at once).
#define CHAT_WAIT_MAX 6.0
#define HOLD_MAX 3.0
new Float:g_ChatWait, bool:g_LiveAck, Float:g_LiveWaitNow
// a chat line's clip that came while another was being said: held until the channel is free (up to HOLD_MAX)
new g_HoldBot, g_HoldUser, bool:g_HoldTeam, g_HoldText[LANG_LINE], g_HoldPath[192], Float:g_HoldUntil
// the answer as it comes: its head ("OK^t" / "ERR^t..."), then (OK) the clip's file being written
new g_LiveHead[LIVE_HEAD], g_LiveHeadLen, bool:g_LiveOk, g_LiveFile, g_LivePath[192], g_LiveAcc, g_LiveBits, g_LiveBytes
new g_LiveOut[1024], g_LiveOutN
// (the request says how long this game waits for the line: "SAY@<ms>"; an ls-tts from before 2.0 answers that with
// "bad request", and then hears plain "SAY" for the rest of the map)
new bool:g_LiveNoMs
#define POLL_EVERY 0.05
new Float:g_QueueNext, Float:g_LiveNext

// the server's frame times, in 2-second windows: live lines pause while its frames are slow (the frames
// while a line is being made apart from the rest: a 0.5 s line on a graphics card is a quarter of a window)
#define WINDOW 2.0
#define CALM_WINDOWS 15     // 30 s of normal frames before live lines come back
#define PAUSE_MIN 60.0      // and at least a minute after they paused
new g_pState, g_pTicrate
new Float:g_WinStart, Float:g_WinSum, g_WinN, Float:g_WinLiveSum, g_WinLive
new Float:g_Base, bool:g_Paused, Float:g_PausedAt, g_Calm

// mic spammers (the section at the end)
#define MAX_CLIPS 120
#define SPAM_TICK 0.25
#define SOUND_MAX 12.0       // a sound clip plays this long at most (the app's SOUND_SECS)
#define TASK_ANNOUNCE 7300
enum { SK_NONE, SK_MUSIC, SK_SOUND }
// when a spammer might start: freeze time, just after its kill, once it's dead, after the round, while
// waiting, and now and then at the wrong time (alive, mid-round)
enum { OPP_FREEZE, OPP_KILL, OPP_DEAD, OPP_END, OPP_WAIT, OPP_WRONG, OPP_COUNT }
new const OPP_NAME[OPP_COUNT][] = { "freeze time", "after a kill", "dead", "after the round", "waiting", "at the wrong time" }
new const Float:OPP_MUSIC[OPP_COUNT] = { 0.22, 0.04, 0.20, 0.14, 0.10, 0.06 }
new const Float:OPP_SOUND[OPP_COUNT] = { 0.25, 0.30, 0.18, 0.12, 0.10, 0.20 }
// how many bots are spammers (gm_micspam_bots: rare, some, lots: a share of the average bot) and how often they
// play (gm_micspam_rate: now and then, often, constantly)
new const Float:SPAM_BASE[] = { 0.0, 0.04, 0.09, 0.20 }
new const Float:SPAM_RATE[] = { 0.0, 0.6, 1.2, 2.2 }
new const SPAM_BOTS_NAME[][] = { "off", "rare", "some", "lots" }
new const SPAM_RATE_NAME[][] = { "", "now and then", "often", "constantly" }

new g_pSpam, g_pSpamBots, g_pSpamRate, g_pSpamMusic, g_pSpamSounds, g_SpamDir[128]
// a named bot's own setting (Bot people: micspam= on its [people] line, gm_people's people_micspam): -1 by
// personality, 0 never, else the kind it plays whatever its traits say
new g_SpamOwn[33] = { -1, ... }, bool:g_NoSpamNative
new g_CId[MAX_CLIPS][24], g_CKind[MAX_CLIPS], Float:g_CSecs[MAX_CLIPS], g_CName[MAX_CLIPS][48], g_CN
// who: the kind it would play (by its traits), its roll (by name: against the level's threshold), its score,
// whether its personality really fits (a Career match's live rounds), its favorite clip
new g_Spam[33], g_SpamRoll[33], g_SpamScore[33], bool:g_SpamFit[33], g_SpamFav[33]
// playing now: a clip of the soundboard, which one, until when
new bool:g_SpamOn[33], g_SpamClip[33], Float:g_SpamEnd[33], g_SpamKindNow[33]
// not again until (its own pace), not again after being told (the rest of the map after a votekick)
new Float:g_SpamCool[33], Float:g_SpamQuiet[33], Float:g_SpamLastEnd[33]
// a sound spammer's run of the same clip
new g_SpreeLeft[33], Float:g_SpreeAt[33], g_SpreeClip[33], g_SpreeN[33]
// a chance coming up
new Float:g_OppAt[33], g_OppWhy[33], Float:g_WrongAt[33]
// told to stop (by whom, a votekick), another bot's reaction to come
new Float:g_StopAt[33], g_StopBy[33], bool:g_StopKick[33]
new Float:g_ReactAt, g_ReactBot
new Float:g_SpamNext, Float:g_SpamGap, Float:g_WaitNext
new bool:g_Freeze, bool:g_RoundOn
// a Tour of Duty mission (the same check as the other plugins): its bots keep CZ's own chatter, and
// say nothing on the mic (the natives still answer: nothing said)
new bool:g_Tod
// the scoreboard's mute: [listener][talker], from the client's vban
new bool:g_Muted[33][33]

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
	spam_init()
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
	new pass[64], team[8]
	get_cvar_string("sv_password", pass, charsmax(pass))
	get_cvar_string("humans_join_team", team, charsmax(team))
	g_Tod = pass[0] && (equali(team, "CT") || equali(team, "T"))
	new mod[16]
	get_modname(mod, charsmax(mod))
	if (equali(mod, "czero") && !g_Tod)
		set_task(5.0, "task_cz_chatter", 0, "", 0, "b")
	else if (g_Tod)
	{
		// (a game before it in the same session turned CZ's chatter down to radio while the voices were on,
		// and the cvar outlives the map: the mission gets CZ's own voices back)
		new p = get_cvar_pointer("bot_chatter"), now[12]
		if (p)
			get_pcvar_string(p, now, charsmax(now))
		if (p && equali(now, "radio") && get_pcvar_num(g_pOn) && g_VCount > 0)
		{
			set_pcvar_string(p, "normal")
			log_amx("[botvoice] Tour of Duty: bot_chatter radio -> normal (CZ's own chatter voices for the mission)")
		}
	}
}

// Condition Zero's own bot chatter plays Valve's recorded voices (radio/bot: men's voices, for every bot, women too) on
// top of the bots' own voices; 1.6 has no such sounds, so its chatter is silent. While bot voices are on, a CZ game's
// chatter (bot_chatter normal or minimal, base.cfg's) goes down to radio only: the standard radio commands, as on 1.6.
// Put back when the voices go off; "off" and "radio" are left as they are. Looked at every 5 s: the mode's configs set
// it again at each map (cz-pass, 2026-12-19)
new g_CzChatterWas[12]
public task_cz_chatter()
{
	new p = get_cvar_pointer("bot_chatter")
	if (!p)
		return
	new now[12]
	get_pcvar_string(p, now, charsmax(now))
	new bool:voices = get_pcvar_num(g_pOn) != 0 && g_VCount > 0
	if (voices && (equali(now, "normal") || equali(now, "minimal")))
	{
		copy(g_CzChatterWas, charsmax(g_CzChatterWas), now)
		set_pcvar_string(p, "radio")
		log_amx("[botvoice] Condition Zero: bot_chatter %s -> radio while bot voices are on (CZ's own chatter voices off, radio commands kept)", now)
	}
	else if (!voices && g_CzChatterWas[0] && equali(now, "radio"))
	{
		set_pcvar_string(p, g_CzChatterWas)
		log_amx("[botvoice] Condition Zero: bot voices off, bot_chatter back to %s", g_CzChatterWas)
		g_CzChatterWas[0] = 0
	}
}

public plugin_natives()
{
	register_library("gm_botvoice")
	register_native("botvoice_say", "n_say")
	register_native("botvoice_plan", "n_plan")
	register_native("botvoice_heard", "n_heard")
	set_native_filter("native_filter")
	set_module_filter("module_filter")
}

// (without gm_people every bot is an adult man from wherever; without sockets no live lines)
public native_filter(const name[], index, trap)
{
	// (an older gm_people without people_micspam: every bot by personality)
	if (!trap && equal(name, "people_micspam"))
		g_NoSpamNative = true
	return (!trap && (equal(name, "people_", 7) || equal(name, "socket_", 7) || equal(name, "botchat_", 8))) ? PLUGIN_HANDLED : PLUGIN_CONTINUE
}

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

// The voices' language for a bot chat language: the model's (model_lang), or one of the pack's own casts for a language the
// model doesn't speak (pack 2f: Latvian, Polish, Turkish, Ukrainian; pack 2g: Romanian, Bulgarian, Czech, Serbian, Croatian,
// Lithuanian, Kazakh, Uzbek, Hungarian; their lines are only ever the pack's clips); -1: none. (LS_LANG_DIR's codes, "cs" and "kk", and
// AMX Mod X's, "cz" and "kz", both)
voice_lang(const code[])
{
	new l = model_lang(code)
	if (l >= 0)
		return l
	if (equali(code, "lv"))
		return L_LV
	if (equali(code, "pl"))
		return L_PL
	if (equali(code, "tr"))
		return L_TR
	if (equali(code, "uk"))
		return L_UK
	if (equali(code, "ro"))
		return L_RO
	if (equali(code, "bg"))
		return L_BG
	if (equali(code, "cs") || equali(code, "cz"))
		return L_CS
	if (equali(code, "sr"))
		return L_SR
	if (equali(code, "hr"))
		return L_HR
	if (equali(code, "lt"))
		return L_LT
	if (equali(code, "kk") || equali(code, "kz"))
		return L_KK
	if (equali(code, "uz"))
		return L_UZ
	if (equali(code, "hu"))
		return L_HU
	return -1
}

// The native cast a bot's voice comes from: its chat language's when the pack has one (-1: none)
native_cast(const name[])
{
	new code[8]
	chat_code(name, code, charsmax(code))
	new l = voice_lang(code)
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
	spam_forget(id)
	if (is_user_bot(id))
		set_task(1.5, "task_assign", id)    // (gm_people works out who it is first)
}

public client_disconnected(id)
{
	stop(id)
	spam_forget(id)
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
	spam_assign(id, name)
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
	// (a named bot's voice, picked in Bot people: kept as a card's voice is)
	if (!pinned && LibraryExists("gm_people", LibType_Library) && people_voice(name, had, charsmax(had)) && voice_index(had) >= 0)
		pinned = true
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
			// (and a voice far from the player's age band: a teen with a man of 55's voice, kept from
			// an older install, is picked again too; a card's or Bot people's pinned voice stays; N-13)
			new age = clamp(trait(id, "age", 2), 0, 3)
			if (pinned || (g_VSex[i] == trait(id, "woman", 0) && g_VAge[i] >= AGE_LO[age] - 8 && g_VAge[i] <= AGE_HI[age] + 8))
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
	return voice_for(id, name, sex, band, stated_age(id, band), region_lang(region), cast)
}

// The voices' language of a bot's country (gm_people's region), for a bot that doesn't chat in a language with a native cast
// of its own: the voice model's main cast where it has voices from there (German, Russian, Portuguese, French, Spanish,
// Italian), else that language's native cast (2.0.1: Chinese, Japanese and Korean from Qwen3-TTS; the pack's recorded
// casts: Polish, Latvian, Turkish, Ukrainian, Romanian, Bulgarian, Serbian, Croatian, Czech, Lithuanian, Kazakh, Uzbek,
// Hungarian); English for the rest (voice_for falls back to English when the pack has none of them)
region_lang(const region[])
{
	static const R[][] = { "de", "ru", "by", "br", "pt", "fr", "es", "it", "cn", "tw", "jp", "kr", "pl", "lv", "tr", "ua", "ro", "bg",
		"rs", "hr", "cz", "lt", "kz", "uz", "hu" }
	static const L[] = { L_DE, L_RU, L_RU, L_PT, L_PT, L_FR, L_ES, L_IT, L_ZH, L_ZH, L_JA, L_KO, L_PL, L_LV, L_TR, L_UK, L_RO, L_BG,
		L_SR, L_HR, L_CS, L_LT, L_KK, L_UZ, L_HU }
	for (new i; i < sizeof R; i++)
		if (equal(region, R[i]))
			return L[i]
	return L_EN
}

// a region language's voices are its native cast when the pack has no main-cast voices of it (voice_for)
bool:region_native(lang)
{
	for (new v; v < g_VCount; v++)
		if (g_VLang[v] == lang && !g_VNative[v])
			return false
	return true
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
// band, then any English one. A region's voices are the main cast's from there, or (2.0.1) its language's native cast
// when the main cast has none from there (region_lang: a Japanese bot chatting in English gets a Japanese voice).
voice_for(id, const name[], sex, band, said, lang, cast)
{
	new v
	if (cast >= 0)
		for (new pass; pass < 3; pass++)
			if ((v = voice_in(id, name, sex, band, said, cast, true, pass, -1)) >= 0)
				return v
	static const ORDER[][2] = { { 0, 0 }, { 0, 1 }, { 1, 0 }, { 1, 1 }, { 0, 2 }, { 1, 2 } }   // (region 0 / English 1, pass)
	new bool:rnat = lang != L_EN && region_native(lang)
	for (new k; k < sizeof ORDER; k++)
	{
		new en = ORDER[k][0]
		if (en == 0 && lang == L_EN)
			continue
		if ((v = voice_in(id, name, sex, band, said, en ? L_EN : lang, en ? false : rnat, ORDER[k][1], en ? -1 : 8)) >= 0)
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
	// (muted on the scoreboard: the game's own matrix says so on a dedicated server, but not in the
	// fallbacks below, nor on a listen server before its next update)
	if (1 <= bot <= 32 && g_Muted[id][bot])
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

// ---- bot chat asks: botvoice_say(id, text[], team, lang[], call) -> 1 when the bot says it (don't type it) ----
// call 1: a caller's call (gm_tactics' plan, gm_scrim's buy / rotate / spot calls): said whenever it can be, its pack
// clip or else a live line, never left to the talk-vs-type dice. Its plugin types it too (ls_bot_say: the chat keeps
// every call), so it's never typed back here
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
	return say(id, text, get_param(3) != 0, code, params >= 5 && get_param(5) != 0)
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

// a caller's call its plugin types itself as well (gm_scrim, gm_tactics: the chat keeps every call): when its voice
// can't be said after all, it isn't typed a second time (typed_back)
new g_CallTyped[33][LANG_LINE]

say(id, const text[], bool:team, const code[], bool:call = false)
{
	if (1 <= id <= MaxClients)
		copy(g_CallTyped[id], charsmax(g_CallTyped[]), call ? text : "")
	new line, st, ack, plan = planned(id, text, ack)
	new c = choose(id, text, team, line, st, plan, ack, code, call)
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

// a caller's call is said whenever there's something to say it with: the voice's pack clip, else a live line
bool:call_said(bool:call, line, bool:live)
{
	return call && (line >= 0 || live)
}

// Talk or type: 1 said (line: its pack line, or -1 to say it live), 0 typed by choice, -1 it can't be
// said (st: why, -1 when it isn't for the stats). `plan` (a choice made ahead, planned()): 1 or 0 skips
// the dice, the rest is checked as ever. `code`: the line's language; live lines only in the model's own.
choose(id, const text[], bool:team, &line, &st, plan = -1, ack = 0, const code[] = "", bool:call = false)
{
	st = -1
	line = -1
	if (g_Tod || !get_pcvar_num(g_pOn) || !(1 <= id <= MaxClients) || !is_user_connected(id) || !is_user_bot(id) || g_Voice[id] < 0)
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
	// (a mic spammer's song or clip has the channel: typed now rather than waiting it out)
	if (spam_playing())
	{
		st = ST_BUSY
		return -1
	}
	new bool:spoken = model_lang(code) >= 0
	new bool:live = live_ready() && spoken
	// (an answer to an order while another line is being said or made, or waits: a close pack phrase - it
	// plays at once - rather than a live line made after the others; on a free channel, the live line's own words)
	// (the model slow lately: a close pack phrase too, rather than a live line that may not come in time)
	line = pack_line(n, live && ack != 2 && !live_slow() && !(ack && (g_QN > 0 || !channel_free(get_gametime()))), g_Voice[id])
	// (the pack's "one left." only when one is: a line that came near it, "1 more" or "last", is said in its
	// own words, or typed, when the scoreboard has more than one alive - 2026-12-18)
	if (line >= 0 && equal(g_LName[line], "oneleft") && enemies_alive(id) != 1)
		line = -1
	// (a later taker's answer: its pack phrase, else typed - never a live line)
	if (ack == 2 && line < 0)
		return 0
	if (line < 0 && !live)
	{
		st = spoken ? ST_NOVOICE : ST_NOLANG
		return -1
	}
	if (call_said(call, line, live))
		return 1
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

// the living on the other side from this bot (-1: on no side)
enemies_alive(id)
{
	new t = get_user_team(id), n
	if (t != 1 && t != 2)
		return -1
	for (new i = 1; i <= MaxClients; i++)
		if (is_user_alive(i) && get_user_team(i) == 3 - t)
			n++
	return n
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
// (but_live: a live line being made doesn't count - the channel itself is still quiet)
bool:channel_free(Float:now, bool:but_live = false)
{
	if (g_HostTalk && now - g_HostTalkAt > 20.0)
		g_HostTalk = false    // (a key that never said it was let go)
	if ((g_LiveSock && !but_live) || g_HoldBot || g_HostTalk || now < g_ChanFree || now < g_HostQuietAt + GAP)
		return false
	for (new i = 1; i <= MaxClients; i++)
		if (g_File[i])
			return false
	return true
}

bool:clip_playing()
{
	for (new i = 1; i <= MaxClients; i++)
		if (g_File[i])
			return true
	return false
}

// The held chat clip: said once the channel is free, typed if that takes longer than HOLD_MAX
hold_run(Float:now)
{
	new id = g_HoldBot
	if (!id)
		return
	if (!is_user_connected(id) || get_user_userid(id) != g_HoldUser)
	{
		g_HoldBot = 0
		return
	}
	if (!clip_playing() && now >= g_ChanFree && start(id, g_HoldPath))
	{
		g_HoldBot = 0
		decided(id, g_HoldText, ST_LIVE)
		return
	}
	if (now > g_HoldUntil)
	{
		g_HoldBot = 0
		typed_back(id, g_HoldText, g_HoldTeam)
		decided(id, g_HoldText, ST_FAIL)
	}
}

public task_queue()
{
	hold_run(get_gametime())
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
	// (an answer to an order never waits behind a chat line being made: the channel is still quiet then, so its
	// pack phrase is said now, or it's typed now)
	if (g_LiveSock && !g_LiveAck && channel_free(now, true))
		acks_now()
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
		else if (!live_ready() || model_lang(code) < 0 || !live_ask(id, text, team, code, pass == 0))
		{
			typed_back(id, text, team)
			decided(id, text, ST_FAIL)
		}
		return
	}
}

// Answers to an order waiting while a chat line is being made: a pack phrase now (one, the channel is then busy),
// else typed now
acks_now()
{
	for (new i = 0; i < g_QN; i++)
	{
		if (!g_QAck[i])
			continue
		new id = g_QBot[i]
		if (get_gametime() < g_BotRest[id])
			continue
		new text[LANG_LINE], bool:team = g_QTeam[i], line = g_QLine[i], bool:free = g_QFree[i]
		copy(text, charsmax(text), g_QText[i])
		queue_drop(i--)
		if (!all_hear(id, team))
		{
			typed_back(id, text, team)
			decided(id, text, ST_UNHEARD)
		}
		else if (line >= 0 && play_line(id, line))
		{
			decided(id, text, ST_PACK, g_LName[line], free)
			return
		}
		else
		{
			typed_back(id, text, team)
			decided(id, text, ST_FAIL)
		}
	}
}

// A line that ends up typed after all: through bot chat (it shows a dead bot's line to the living too, as
// when it types), else typed here
typed_back(id, const text[], bool:team)
{
	if (!is_user_connected(id))
		return
	// (a call its plugin typed already)
	if (g_CallTyped[id][0] && equal(g_CallTyped[id], text))
	{
		g_CallTyped[id][0] = 0
		return
	}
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
	// (without bot chat: through ls_botsay.inc, put off while too soon after the bot's last line, tried again if the
	// game didn't take it - a caller's call that couldn't be said is still typed)
	ls_bot_say(id, team, t)
}

// The host talks to the bots (gm_extras: Play voice's push-to-talk key, or ls-voice hearing him): bots
// wait for him to finish
public on_host_talk(on)
{
	g_HostTalk = on != 0
	// (the host talking to the bots: a mic spammer lets go of the key, so they're heard)
	if (g_HostTalk)
		spam_stop_all(false)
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
	if (g_File[bot] && g_SpamOn[bot])
		spam_ended(bot)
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
	if (now >= g_SpamNext)
	{
		g_SpamNext = now + SPAM_TICK
		spam_tick(now)
	}
	for (new bot = 1; bot <= MaxClients; bot++)
	{
		// (a song played for as long as this spammer wanted, or a spammer told to stop)
		if (g_File[bot] && g_SpamOn[bot] && now >= g_SpamEnd[bot])
			stop(bot)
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
// Each 2 s window's mean frame time, the frames while a live line was being made apart from the others.
// Paused when the server can't keep its own rate even without them (busy), or when making a line slows
// its frames clearly (a processor or graphics card shared with the game). Back on after 30 s of normal
// frames, at least a minute after pausing. The app shows it (gm_botvoice_live_state); players only hear
// fewer live lines (pack lines instead). Before 2.0.1 a window only counted as making a line when it took
// most of the window, so a line on a graphics card (about 0.5 s) never did: its slow frames went into
// the server's normal instead, and a listen server never paused for them.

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
		if (g_LiveSock)
		{
			g_WinLiveSum += ft
			g_WinLive++
		}
		else
		{
			g_WinSum += ft
			g_WinN++
		}
	}
	if (now - g_WinStart < WINDOW)
		return
	if (g_WinN + g_WinLive >= 20)
		window_done(g_WinN >= 10 ? g_WinSum / g_WinN : 0.0, g_WinLive >= 5 ? g_WinLiveSum / g_WinLive : 0.0, now)
	g_WinStart = now
	g_WinSum = g_WinLiveSum = 0.0
	g_WinN = g_WinLive = 0
}

frame_reset()
{
	g_Paused = false
	g_Calm = 0
	g_Base = 0.0
	g_WinN = g_WinLive = 0
	g_WinSum = g_WinLiveSum = 0.0
	set_pcvar_string(g_pState, "")
}

// mean: the window's frames without a line being made, live: those while one was (0.0: too few to tell)
window_done(Float:mean, Float:live, Float:now)
{
	// the frame time the server aims for (sys_ticrate; 300 when it can't be read)
	new Float:rate = g_pTicrate ? get_pcvar_float(g_pTicrate) : 300.0
	new Float:aim = 1000.0 / (rate > 10.0 ? rate : 300.0)
	if (mean > 0.0)
	{
		// (the server's own normal, from the frames without a line being made)
		g_Base = g_Base > 0.0 ? g_Base * 0.8 + mean * 0.2 : mean
	}
	// (a listen server runs at the player's own frame rate, not sys_ticrate: only "hurt" counts there)
	new bool:busy = mean > 0.0 && is_dedicated_server() && mean > floatmax(aim * 2.0, aim + 4.0)
	new bool:hurt = live > 0.0 && g_Base > 0.0 && live > floatmax(g_Base * 1.5, g_Base + 1.5)
	if (busy || hurt)
	{
		g_Calm = 0
		if (!g_Paused)
		{
			g_Paused = true
			g_PausedAt = now
			new st[24]
			formatex(st, charsmax(st), "paused %.1f", hurt ? live : mean)
			set_pcvar_string(g_pState, st)
			log_amx("[botvoice] live lines paused: server busy (frame time %.1f ms%s); bots use pack lines until it calms down", hurt ? live : mean, hurt ? " while making a line" : "")
		}
		return
	}
	if (!g_Paused)
	{
		set_pcvar_string(g_pState, "on")
		return
	}
	if (live == 0.0 && mean > 0.0 && ++g_Calm >= CALM_WINDOWS && now - g_PausedAt >= PAUSE_MIN)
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

// (told to ls-tts with the line, SAY@<ms>, so it never spends its turn on a line the game has already typed)
// The wait for one live line, in seconds: an answer to an order, or the model not slow lately, the game's own
// (gm_botvoice_live_wait); a chat line while it's slow, the chat wait it has grown to (up to CHAT_WAIT_MAX)
Float:live_wait_for(bool:ack)
{
	new Float:base = get_pcvar_float(g_pLiveWait)
	if (ack || !live_slow())
		return base
	return floatclamp(g_ChatWait, base, floatmax(base, CHAT_WAIT_MAX))
}

// A chat line that didn't come in its wait: the next may wait a second longer
live_chat_missed(Float:waited)
{
	g_ChatWait = floatmin(floatmax(g_ChatWait, waited) + 1.0, CHAT_WAIT_MAX)
}

// An answer that took `took` seconds while the model was slow: chat lines wait a little over that
live_took(Float:took)
{
	if (live_slow())
		g_ChatWait = floatmin(floatmax(took * 1.3 + 0.5, get_pcvar_float(g_pLiveWait)), CHAT_WAIT_MAX)
}

bool:live_ask(id, const text[], bool:team, const code[], bool:ack = false)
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
	g_LiveAck = ack
	g_LiveWaitNow = live_wait_for(ack)
	if (g_LiveNoMs)
		formatex(g_LiveReq, charsmax(g_LiveReq), "SAY^t%s^t%s^t%s^n", g_VName[g_Voice[id]], lc, clean)
	else
		formatex(g_LiveReq, charsmax(g_LiveReq), "SAY@%d^t%s^t%s^t%s^n", floatround(g_LiveWaitNow * 1000.0), g_VName[g_Voice[id]], lc, clean)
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

// How long live lines pause after `miss` slow answers in a row: 2.5 s for one, doubling while they keep not
// coming (5, 10), 20 s from the fourth: then it's as good as down
Float:live_backoff(miss)
{
	if (miss <= 1)
		return 2.5
	if (miss >= 4)
		return 20.0
	return 2.5 * float(1 << (miss - 1))
}

// An "ERR" answer that means the model is there but slow or unlucky this time (its turn was taken, the game
// stopped waiting, no take good enough), not down
bool:live_err_slow(const head[])
{
	return equal(head, "ERR^tbusy") || equal(head, "ERR^tgone") || equal(head, "ERR^tstopped") || equal(head, "ERR^tno usable take")
}

// The pause after a live line that didn't come (kind LF_*), from `now`
live_note(kind, Float:now)
{
	if (kind == LF_DOWN)
		g_LiveDownUntil = floatmax(g_LiveDownUntil, now + 10.0)
	else if (kind == LF_SLOW)
	{
		g_LiveMiss++
		g_LiveDownUntil = floatmax(g_LiveDownUntil, now + live_backoff(g_LiveMiss))
		g_LiveSlowUntil = now + SLOW_KEEP
	}
	else if (kind == LF_CHAT)
	{
		// (a chat line that came late: the model is slow, not down; no pause, no miss counted, the next chat
		// line may wait longer)
		g_LiveSlowUntil = now + SLOW_KEEP
		live_chat_missed(g_LiveWaitNow)
	}
	else
		g_LiveDownUntil = floatmax(g_LiveDownUntil, now + 2.5)
}

// The model answered: no pause; close pack phrases stay preferred for a while after it was slow
live_answered()
{
	g_LiveMiss = 0
}

// Slow lately: a close pack phrase is said rather than asking the model (it plays at once)
bool:live_slow()
{
	return get_gametime() < g_LiveSlowUntil
}

// gave up on it: a close pack phrase when the voice has one and the channel is free, else typed after all; the
// model left alone for a moment (kind LF_*: how long)
live_fail(kind = LF_DOWN)
{
	new id = g_LiveBot, bool:team = g_LiveTeam
	new text[LANG_LINE]
	copy(text, charsmax(text), g_LiveText)
	new bool:mine = id && is_user_connected(id) && get_user_userid(id) == g_LiveUser
	live_note(kind, get_gametime())
	live_close()
	if (!mine)
		return
	new n[LANG_LINE], line = -1
	copy(n, charsmax(n), text)
	norm(n)
	if (n[0] && g_Voice[id] >= 0 && all_hear(id, team) && channel_free(get_gametime()))
		line = pack_line(n, false, g_Voice[id])
	// (the pack's "one left." only when one is, as in choose(): a failed live line falls back here too)
	if (line >= 0 && equal(g_LName[line], "oneleft") && enemies_alive(id) != 1)
		line = -1
	if (line >= 0 && play_line(id, line))
	{
		decided(id, text, ST_PACK, g_LName[line])
		return
	}
	typed_back(id, text, team)
	decided(id, text, ST_FAIL)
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
	if (get_gametime() - g_LiveAt > g_LiveWaitNow + (g_LiveHeadLen ? 2.0 : 0.0))
	{
		live_fail(g_LiveAck ? LF_SLOW : LF_CHAT)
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
			live_fail(LF_DOWN)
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
			live_fail(LF_DOWN)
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
				live_fail(LF_LOCAL)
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
	if (!g_LiveOk)
	{
		live_fail(!live_err_slow(g_LiveHead) ? LF_DOWN : g_LiveAck ? LF_SLOW : LF_CHAT)
		return
	}
	live_answered()
	live_took(get_gametime() - g_LiveAt)
	if (!g_LiveFile || !is_user_connected(id) || get_user_userid(id) != g_LiveUser)
	{
		live_fail(LF_LOCAL)
		return
	}
	// the clip's file, whole (start() plays it only when every packet its head counts is in it)
	live_flush()
	fclose(g_LiveFile)
	g_LiveFile = 0
	// (an answer to an order took the channel meanwhile: this chat line waits for it, a moment at most)
	if (clip_playing() && !g_HoldBot)
	{
		g_HoldBot = id
		g_HoldUser = g_LiveUser
		g_HoldTeam = g_LiveTeam
		copy(g_HoldText, charsmax(g_HoldText), g_LiveText)
		copy(g_HoldPath, charsmax(g_HoldPath), g_LivePath)
		g_HoldUntil = get_gametime() + HOLD_MAX
		live_close()
		return
	}
	if (!start(id, g_LivePath))
	{
		live_fail(LF_LOCAL)
		return
	}
	decided(id, g_LiveText, ST_LIVE)
	live_close()
}

// ---- mic spammers ----------------------------------------------------------------------------------
// A rare kind of person: the 1.6 pub player with HLDJ, HLSS or "Stereo Mix" on, playing a song for a while
// or spamming a clip. Who is one comes from who the bot is (gm_people's traits, a music hobby) and its name,
// against the level (gm_micspam: 1 rare, 2 normal, 3 lots): the same bots every game, more of them at a
// higher level. Its clips: the app's soundboard, data/gm_micspam (see the top).


spam_init()
{
	g_pSpam = register_cvar("gm_micspam", "0")
	g_pSpamBots = register_cvar("gm_micspam_bots", "1")
	g_pSpamRate = register_cvar("gm_micspam_rate", "1")
	g_pSpamMusic = register_cvar("gm_micspam_music", "1")
	g_pSpamSounds = register_cvar("gm_micspam_sounds", "1")
	register_srvcmd("gm_micspam_reload", "cmd_spam_reload")
	register_srvcmd("gm_micspam_who", "cmd_spam_who")
	register_srvcmd("gm_micspam_play", "cmd_spam_play")
	register_srvcmd("gm_botvoice_selftest", "cmd_selftest")
	register_event("HLTV", "ev_spam_newround", "a", "1=0", "2=0")
	register_logevent("ev_spam_roundstart", 2, "1=Round_Start")
	register_logevent("ev_spam_roundend", 2, "1=Round_End")
	register_event("DeathMsg", "ev_spam_death", "a")
	register_clcmd("say", "cmd_spam_say")
	register_clcmd("say_team", "cmd_spam_say")
	register_clcmd("vban", "cmd_vban")
	get_localinfo("amxx_datadir", g_SpamDir, charsmax(g_SpamDir))
	add(g_SpamDir, charsmax(g_SpamDir), "/gm_micspam")
	load_clips()
}

public cmd_spam_reload()
{
	load_clips()
	return PLUGIN_HANDLED
}

// clips.ini: "id<tab>music|sound<tab>seconds<tab>name"; a clip whose file isn't there is left out
load_clips()
{
	g_CN = 0
	new path[192], line[192], f
	formatex(path, charsmax(path), "%s/clips.ini", g_SpamDir)
	if ((f = fopen(path, "rt")))
	{
		while (g_CN < MAX_CLIPS && fgets(f, line, charsmax(line)))
		{
			new kind, Float:secs
			if (!clip_line(line, g_CId[g_CN], charsmax(g_CId[]), kind, secs, g_CName[g_CN], charsmax(g_CName[])))
				continue
			formatex(path, charsmax(path), "%s/%s.lsv", g_SpamDir, g_CId[g_CN])
			if (!file_exists(path))
				continue
			g_CKind[g_CN] = kind
			g_CSecs[g_CN++] = secs
		}
		fclose(f)
	}
	server_print("[botvoice] mic spam: %d clips on the soundboard", g_CN)
}

bool:clip_line(const raw[], id[], idlen, &kind, &Float:secs, name[], namelen)
{
	new line[192], k[8], s[12]
	copy(line, charsmax(line), raw)
	replace(line, charsmax(line), "^n", "")
	replace(line, charsmax(line), "^r", "")
	if (!line[0] || line[0] == ';' || line[0] == '#')
		return false
	new a = contain(line, "^t")
	if (a <= 0)
		return false
	new b = contain(line[a + 1], "^t")
	if (b <= 0)
		return false
	b += a + 1
	new c = contain(line[b + 1], "^t")
	if (c <= 0)
		return false
	c += b + 1
	line[a] = line[b] = line[c] = 0
	copy(id, idlen, line)
	copy(k, charsmax(k), line[a + 1])
	copy(s, charsmax(s), line[b + 1])
	copy(name, namelen, line[c + 1])
	if (!id[0] || strlen(id) > 23)
		return false
	for (new i; id[i]; i++)
		if (!((id[i] >= 'a' && id[i] <= 'z') || (id[i] >= '0' && id[i] <= '9') || id[i] == '_'))
			return false
	kind = equal(k, "music") ? SK_MUSIC : equal(k, "sound") ? SK_SOUND : SK_NONE
	secs = str_to_float(s)
	return kind != SK_NONE && secs > 0.2 && name[0] != 0
}

spam_forget(id)
{
	if (g_ReactBot == id)
		g_ReactAt = 0.0
	g_Spam[id] = SK_NONE
	g_SpamOwn[id] = -1
	g_SpamOn[id] = false
	g_SpamCool[id] = g_SpamQuiet[id] = g_SpamLastEnd[id] = g_OppAt[id] = g_WrongAt[id] = g_StopAt[id] = 0.0
	g_SpreeLeft[id] = 0
	remove_task(TASK_ANNOUNCE + id)
	for (new i = 1; i <= 32; i++)
		g_Muted[id][i] = g_Muted[i][id] = false
}

// ---- who is a mic spammer ---------------------------------------------------------------------------

// How much the bot is the kind (higher: more): chatty, goofy or a troll, young, a show-off, a bit tilty,
// into music; an admin, a clan player or someone older hardly ever. (talk humor age ego role temper: gm_people)
spam_score_from(talk, humor, age, ego, role, temper, bool:music)
{
	static const TALK[] = { -20, -3, 0, 2, 4 }      // silent quiet normal chatty spammer
	static const HUMOR[] = { -1, 0, 2, 3 }          // none dry goofy troll
	static const AGE[] = { 3, 2, 0, -3 }            // kid teen adult old
	static const EGO[] = { -1, 0, 1 }               // humble normal showoff
	static const ROLE[] = { 0, 0, -4, -2, -1 }      // regular drifter admin clan afk
	static const TEMPER[] = { 0, 0, 1 }             // chill normal tilty
	return TALK[clamp(talk, 0, 4)] + HUMOR[clamp(humor, 0, 3)] + AGE[clamp(age, 0, 3)] + EGO[clamp(ego, 0, 2)]
		+ ROLE[clamp(role, 0, 4)] + TEMPER[clamp(temper, 0, 2)] + (music ? 3 : 0)
}

// Out of 10000: a bot of this score is a spammer at this level when its roll is under it
spam_threshold(level, score)
{
	if (level <= 0)
		return 0
	new Float:f = floatmin(floatmax(floatpower(2.0, float(score) / 3.0), 0.1), 4.0)
	return min(floatround(SPAM_BASE[clamp(level, 0, 3)] * f * 10000.0), 6000)
}

// The kind it plays, with songs or sounds off: the other kind, or none
spam_kind_pick(pref, bool:music, bool:sounds)
{
	if (pref == SK_MUSIC)
		return music ? SK_MUSIC : sounds ? SK_SOUND : SK_NONE
	if (pref == SK_SOUND)
		return sounds ? SK_SOUND : music ? SK_MUSIC : SK_NONE
	return SK_NONE
}

// A mic spammer here: mic spam on, and the bot's own setting (Bot people) a kind, or by personality (-1) with
// its roll under the threshold; Never (0) never, and nobody while it's off
bool:spam_member(bool:on, own, roll, thresh)
{
	return on && own != 0 && (own > 0 || roll < thresh)
}

// Mic spam is on (gm_micspam), how many bots (gm_micspam_bots: 1 rare, 2 some, 3 lots), how often they play
// (gm_micspam_rate: 1 now and then, 2 often, 3 constantly)
bool:spam_on()
{
	return get_pcvar_num(g_pSpam) != 0
}

spam_bots()
{
	return clamp(get_pcvar_num(g_pSpamBots), 1, 3)
}

Float:spam_rate()
{
	return SPAM_RATE[clamp(get_pcvar_num(g_pSpamRate), 1, 3)]
}

bool:has_hobby(id, const what[])
{
	if (!LibraryExists("gm_people", LibType_Library))
		return false
	new h[16]
	for (new w; w < 2; w++)
	{
		people_hobby(id, w, h, charsmax(h))
		if (equal(h, what))
			return true
	}
	return false
}

spam_assign(id, const name[])
{
	g_Spam[id] = SK_NONE
	g_SpamFit[id] = false
	// (a named bot's own setting in Bot people: Never, Music or Sound clips, over who it is)
	g_SpamOwn[id] = LibraryExists("gm_people", LibType_Library) && !g_NoSpamNative ? clamp(people_micspam(name), -1, SK_SOUND) : -1
	if (g_SpamOwn[id] == 0)
		return
	if (g_SpamOwn[id] > 0)
	{
		new h = hash(name, "micspam")
		g_Spam[id] = g_SpamOwn[id]
		g_SpamFit[id] = true    // (its owner chose it: it fits)
		g_SpamScore[id] = 0
		g_SpamRoll[id] = h % 10000
		g_SpamFav[id] = (h >> 14) & 0xFFFF
		return
	}
	if (g_Habit[id] < 0)
		return    // ("silent" bots never use the mic)
	new bool:music = has_hobby(id, "music")
	new score = spam_score_from(trait(id, "talk", 2), trait(id, "humor", 0), trait(id, "age", 2), trait(id, "ego", 1), trait(id, "role", 0), trait(id, "temper", 1), music)
	new h = hash(name, "micspam")
	g_SpamScore[id] = score
	g_SpamFit[id] = score >= 7
	g_SpamRoll[id] = h % 10000
	g_SpamFav[id] = (h >> 14) & 0xFFFF
	// (into music: songs; a troll: sounds; else either, by name)
	g_Spam[id] = music ? SK_MUSIC : trait(id, "humor", 0) >= 3 ? SK_SOUND : ((h >> 8) % 100 < 55 ? SK_MUSIC : SK_SOUND)
}

bool:clips_of(kind)
{
	for (new c; c < g_CN; c++)
		if (g_CKind[c] == kind)
			return true
	return false
}

// What this bot plays at the server's settings now (SK_NONE: it isn't a spammer here)
// The settings still let a clip of this kind play: bot voice and mic spam on, and its kind's switch
bool:spam_kind_allowed(kind)
{
	if (g_Tod || !get_pcvar_num(g_pOn) || (g_pVoice && !get_pcvar_num(g_pVoice)) || !spam_on())
		return false
	return kind == SK_MUSIC ? get_pcvar_num(g_pSpamMusic) != 0 : kind == SK_SOUND ? get_pcvar_num(g_pSpamSounds) != 0 : false
}

spam_kind(id)
{
	if (g_Tod || !g_Spam[id] || !get_pcvar_num(g_pOn) || (g_pVoice && !get_pcvar_num(g_pVoice)))
		return SK_NONE
	if (!spam_member(spam_on(), g_SpamOwn[id], g_SpamRoll[id], spam_threshold(spam_bots(), g_SpamScore[id])))
		return SK_NONE
	return spam_kind_pick(g_Spam[id], get_pcvar_num(g_pSpamMusic) != 0 && clips_of(SK_MUSIC), get_pcvar_num(g_pSpamSounds) != 0 && clips_of(SK_SOUND))
}

bool:spam_playing()
{
	for (new i = 1; i <= MaxClients; i++)
		if (g_SpamOn[i] && g_File[i])
			return true
	return false
}

// A Career match from the app (+localinfo ls_career) and its rounds are live (gm_scrim: phase 4)
bool:career_live()
{
	new c[8]
	get_localinfo("ls_career", c, charsmax(c))
	if (!c[0])
		return false
	return !get_cvar_pointer("gm_scrim_phase") || get_cvar_num("gm_scrim_phase") == 4
}

// In a Career match's live rounds only a bot whose personality really fits plays at all
bool:spam_allowed(bool:live, bool:fit)
{
	return !live || fit
}

// The last one alive on its team, with enemies left
bool:clutch(id)
{
	if (!is_user_alive(id))
		return false
	new team = get_user_team(id), mates, enemies
	for (new i = 1; i <= MaxClients; i++)
	{
		if (i == id || !is_user_alive(i))
			continue
		if (get_user_team(i) == team)
			mates++
		else if (1 <= get_user_team(i) <= 2)
			enemies++
	}
	return !mates && enemies > 0
}

// ---- when ---------------------------------------------------------------------------------------

opp(id, why, Float:at)
{
	if (!g_Spam[id] || g_OppAt[id] > 0.0)
		return
	g_OppAt[id] = at
	g_OppWhy[id] = why
}

public ev_spam_newround()
{
	g_Freeze = true
	g_RoundOn = false
	new Float:now = get_gametime()
	for (new i = 1; i <= MaxClients; i++)
	{
		g_WrongAt[i] = 0.0
		if (is_user_connected(i) && is_user_bot(i) && g_Spam[i])
			opp(i, OPP_FREEZE, now + random_float(0.4, 3.0))
	}
}

public ev_spam_roundstart()
{
	g_Freeze = false
	g_RoundOn = true
	new Float:now = get_gametime()
	for (new i = 1; i <= MaxClients; i++)
		if (is_user_connected(i) && is_user_bot(i) && g_Spam[i] && random(2))
			g_WrongAt[i] = now + random_float(8.0, 70.0)
}

public ev_spam_roundend()
{
	g_RoundOn = false
	new Float:now = get_gametime()
	for (new i = 1; i <= MaxClients; i++)
		if (is_user_connected(i) && is_user_bot(i) && g_Spam[i])
			opp(i, OPP_END, now + random_float(0.5, 2.5))
}

public ev_spam_death()
{
	new killer = read_data(1), victim = read_data(2)
	new Float:now = get_gametime()
	if (1 <= victim <= MaxClients && is_user_bot(victim) && g_Spam[victim])
	{
		g_OppAt[victim] = 0.0
		opp(victim, OPP_DEAD, now + random_float(1.5, 5.0))
	}
	if (1 <= killer <= MaxClients && killer != victim && is_user_bot(killer) && g_Spam[killer])
		opp(killer, OPP_KILL, now + random_float(0.3, 1.2))
}

// The chance a spammer takes one: by the moment and its kind, the level; rarer while it's alive in a
// round (focused), none in a clutch; a Career match's live rounds rarer still
bool:spam_roll(id, why, kind)
{
	new Float:p = (kind == SK_MUSIC ? OPP_MUSIC[why] : OPP_SOUND[why]) * spam_rate()
	if (is_user_alive(id) && g_RoundOn && why != OPP_WRONG && why != OPP_KILL)
		p *= 0.25
	if (g_RoundOn && clutch(id))
		p = 0.0
	if (career_live())
		p *= 0.15
	return random_float(0.0, 1.0) < p
}

// Free to start: its own pace, not told off, the channel free, nobody else's line waiting, and a person
// to hear it
bool:spam_can(id, Float:now)
{
	if (!is_user_connected(id) || !is_user_bot(id) || (g_Habit[id] < 0 && g_SpamOwn[id] <= 0) || !spam_kind(id))
		return false
	if (now < g_SpamCool[id] || now < g_SpamQuiet[id] || now < g_SpamGap || now < g_BotRest[id])
		return false
	if (!spam_allowed(career_live(), g_SpamFit[id]))
		return false
	if (g_QN || !channel_free(now))
		return false
	return listeners(id) > 0
}

spam_tick(Float:now)
{
	// told to stop (a moment to react)
	for (new i = 1; i <= MaxClients; i++)
		if (g_StopAt[i] > 0.0 && now >= g_StopAt[i])
			spam_told(i, now)
	if (g_ReactAt > 0.0 && now >= g_ReactAt)
		spam_react(now)
	// waiting (dead, or no round on): a look every 15 s
	new bool:wait = now >= g_WaitNext
	if (wait)
		g_WaitNext = now + 15.0
	for (new i = 1; i <= MaxClients; i++)
	{
		// (mic spam, or this clip's kind, turned off: the clip playing stops now, not up to a minute later)
		if (g_SpamOn[i] && g_File[i] && !spam_kind_allowed(g_SpamKindNow[i]))
		{
			g_SpreeLeft[i] = 0
			stop(i)
		}
		if (!g_Spam[i] || !is_user_connected(i))
			continue
		// a sound spammer's run: the clip again, when the channel lets it (dropped after a while, and at once when
		// mic spam or its sounds were turned off, or this bot is no longer a sound spammer at the setting now)
		if (g_SpreeLeft[i] > 0 && !g_File[i] && now >= g_SpreeAt[i])
		{
			if (now - g_SpreeAt[i] > 6.0 || now < g_SpamQuiet[i] || spam_kind(i) != SK_SOUND)
				spree_end(i, now)
			else if (!g_QN && channel_free(now) && listeners(i) > 0)
			{
				g_SpreeLeft[i]--
				g_SpreeN[i]++
				if (!spam_start(i, g_SpreeClip[i], now))
					spree_end(i, now)
				// (the second time round, someone may have had enough)
				else if (g_SpreeN[i] == 2 && random_float(0.0, 1.0) < 0.35 * spam_rate() && g_ReactAt <= 0.0)
				{
					g_ReactAt = now + random_float(0.6, 2.0)
					g_ReactBot = i
				}
			}
			continue
		}
		if (g_WrongAt[i] > 0.0 && now >= g_WrongAt[i])
		{
			g_WrongAt[i] = 0.0
			if (g_RoundOn && is_user_alive(i))
				opp(i, OPP_WRONG, now)
		}
		if (wait && (!is_user_alive(i) || (!g_RoundOn && !g_Freeze)))
			opp(i, OPP_WAIT, now + random_float(0.0, 3.0))
		if (g_OppAt[i] > 0.0 && now >= g_OppAt[i])
		{
			new why = g_OppWhy[i]
			g_OppAt[i] = 0.0
			new kind = spam_kind(i)
			if (kind && spam_can(i, now) && spam_roll(i, why, kind))
			{
				if (get_pcvar_num(g_pLog))
				{
					new name[32]
					get_user_name(i, name, charsmax(name))
					log_amx("[botvoice] mic spam: %s starts (%s)", name, OPP_NAME[why])
				}
				spam_start(i, -1, now)
			}
		}
	}
}

// The clip it picks: its favorite more often than not (people play the same few), else any of its kind
pick_clip(id, kind)
{
	new list[MAX_CLIPS], n
	for (new c; c < g_CN; c++)
		if (g_CKind[c] == kind)
			list[n++] = c
	if (!n)
		return -1
	if (random_float(0.0, 1.0) < (kind == SK_MUSIC ? 0.55 : 0.7))
		return list[g_SpamFav[id] % n]
	return list[random(n)]
}

// Starts a clip (clip -1: one it picks). For a song: how long it plays (20 s to a minute), maybe typing what it
// is, and maybe another bot's reaction later; for a sound: a run of a few times over.
bool:spam_start(id, clip, Float:now)
{
	new kind = clip >= 0 ? g_CKind[clip] : spam_kind(id)
	if (clip < 0)
		clip = pick_clip(id, kind)
	if (clip < 0 || clip >= g_CN)
		return false
	new path[192]
	formatex(path, charsmax(path), "%s/%s.lsv", g_SpamDir, g_CId[clip])
	if (!start(id, path))
		return false
	g_SpamOn[id] = true
	g_SpamClip[id] = clip
	g_SpamKindNow[id] = g_CKind[clip]
	new Float:len = g_Count[id] * g_Step[id]
	if (g_CKind[clip] == SK_MUSIC)
	{
		g_SpamEnd[id] = now + floatmin(len, random_float(20.0, 58.0))
		if (random_float(0.0, 1.0) < 0.45)
			set_task(random_float(0.8, 2.5), "task_announce", TASK_ANNOUNCE + id)
		if (g_ReactAt <= 0.0 && random_float(0.0, 1.0) < 0.35 * spam_rate())
		{
			g_ReactAt = now + random_float(5.0, floatmax(5.5, floatmin(16.0, g_SpamEnd[id] - now - 2.0)))
			g_ReactBot = id
		}
	}
	else
	{
		g_SpamEnd[id] = now + floatmin(len, SOUND_MAX) + 0.05
		if (g_SpreeLeft[id] <= 0 && g_SpreeN[id] == 0)
		{
			// (once, twice, three or four times)
			new r = random(100)
			g_SpreeLeft[id] = r < 35 ? 0 : r < 65 ? 1 : r < 85 ? 2 : 3
			g_SpreeClip[id] = random_float(0.0, 1.0) < 0.8 ? clip : -1
			g_SpreeN[id] = 1
		}
	}
	if (get_pcvar_num(g_pLog))
	{
		new name[32]
		get_user_name(id, name, charsmax(name))
		log_amx("[botvoice] mic spam: %s plays %s '%s' (%.1f s of %.1f), heard by %d", name, g_CKind[clip] == SK_MUSIC ? "song" : "sound",
			g_CName[clip], g_SpamEnd[id] - now, len, listeners(id))
	}
	return true
}

spree_end(id, Float:now)
{
	g_SpreeLeft[id] = 0
	g_SpreeN[id] = 0
	g_SpamCool[id] = now + random_float(25.0, 80.0) / spam_rate()
}

// (stop() calls it: the clip ended, ran its time or was cut off)
spam_ended(id)
{
	new Float:now = get_gametime()
	g_SpamOn[id] = false
	remove_task(TASK_ANNOUNCE + id)
	if (g_ChanFree > now + GAP)
		g_ChanFree = now + GAP
	g_BotRest[id] = now + REST
	g_SpamLastEnd[id] = now
	if (g_ReactBot == id && g_ReactAt > now)
		g_ReactAt = 0.0
	if (g_SpamKindNow[id] == SK_MUSIC)
	{
		g_SpamCool[id] = now + random_float(100.0, 260.0) / spam_rate()
		g_SpamGap = now + 15.0
	}
	else
	{
		g_SpamGap = now + 4.0
		if (g_SpreeLeft[id] > 0)
			g_SpreeAt[id] = now + random_float(0.8, 3.0)
		else
			spree_end(id, now)
	}
}

spam_stop_all(bool:quiet)
{
	for (new i = 1; i <= MaxClients; i++)
		if (g_SpamOn[i] && g_File[i])
		{
			g_SpreeLeft[i] = 0
			if (quiet)
				g_SpamQuiet[i] = get_gametime() + 300.0
			stop(i)
		}
}

// HLDJ's "now playing", typed (or a line of bot chat's about it)
public task_announce(task)
{
	new id = task - TASK_ANNOUNCE
	if (!(1 <= id <= MaxClients) || !g_SpamOn[id] || !is_user_connected(id) || g_SpamClip[id] < 0)
		return
	if (get_cvar_pointer("gm_botchat") && !get_cvar_num("gm_botchat"))
		return
	if (random(2) && LibraryExists("gm_botchat", LibType_Library) && botchat_say_now(id, "micspam_play", 0, false))
		return
	static const NOW[][] = { "Now playing: %s", "now playing: %s", "np: %s", "Now Playing - %s", "%s :D" }
	new text[96]
	formatex(text, charsmax(text), NOW[random(sizeof NOW)], g_CName[g_SpamClip[id]])
	typed_back(id, text, false)
}

// ---- told to stop --------------------------------------------------------------------------------

new const STOP_WORDS[][] = {
	"stop the music", "stop music", "stop the song", "stop that music", "stop ur music", "stop your music", "stop playing music",
	"stop playing", "stop the mic", "stop mic spam", "stop micspam", "stop mic spamming", "stop spamming", "stop the spam", "stop spam",
	"stop that sound", "stop that noise", "stop the noise", "turn that off", "turn it off", "turn off the music", "turn the music off",
	"turn off music", "turn music off", "turn that music off", "turn off ur mic", "turn off your mic", "turn ur mic off", "turn your mic off",
	"turn that crap off", "turn that shit off", "turn off that crap", "turn it down", "no music", "no mic spam", "no micspam", "music off",
	"kill the music", "cut the music", "enough music", "mute the music", "shut the music off", "nobody wants to hear that",
	"stop it with the music", "wtf is this music", "who is playing music", "whos playing music"
}
// (only while a song or clip is playing now: on their own these mean other things)
new const STOP_WEAK[][] = { "stop", "stop it", "stfu", "shut up", "omg stop", "pls stop", "please stop", "stop pls", "stop plz", "enough", "stoooop", "stopp" }
new const KICK_WORDS[][] = { "votekick", "vote kick", "kick him", "kick that guy", "kick the spammer", "kick this guy", "kick spammer", "ban him", "ban the spammer", "votekick him", "vote to kick" }

// 1: asked to stop; 2: a word that means stop only while a clip plays; 0 neither (`t` normalized: norm())
spam_stop_words(const t[])
{
	new p[200]
	formatex(p, charsmax(p), " %s ", t)
	for (new i; i < sizeof STOP_WORDS; i++)
	{
		new w[48]
		formatex(w, charsmax(w), " %s ", STOP_WORDS[i])
		if (contain(p, w) != -1)
			return 1
	}
	for (new i; i < sizeof STOP_WEAK; i++)
		if (equal(t, STOP_WEAK[i]))
			return 2
	return 0
}

bool:spam_kick_words(const t[])
{
	new p[200]
	formatex(p, charsmax(p), " %s ", t)
	for (new i; i < sizeof KICK_WORDS; i++)
	{
		new w[48]
		formatex(w, charsmax(w), " %s ", KICK_WORDS[i])
		if (contain(p, w) != -1)
			return true
	}
	return false
}

public cmd_spam_say(id)
{
	if (!is_user_connected(id) || is_user_bot(id))
		return PLUGIN_CONTINUE
	new msg[192]
	read_args(msg, charsmax(msg))
	remove_quotes(msg)
	spam_heard(id, msg)
	return PLUGIN_CONTINUE
}

// botvoice_heard(id, text[]): what a person said with voice, as text (gm_botchat's voice to text)
public n_heard(plugin, params)
{
	new id = get_param(1), text[192]
	get_string(2, text, charsmax(text))
	if (1 <= id <= MaxClients && is_user_connected(id) && !is_user_bot(id))
		spam_heard(id, text)
	return 1
}

spam_heard(id, const said[])
{
	new t[192]
	copy(t, charsmax(t), said)
	norm(t)
	if (!t[0])
		return
	new asked = spam_stop_words(t), bool:kick = spam_kick_words(t)
	new Float:now = get_gametime(), target, Float:best
	// a spammer's name with "kick" in the line
	if (!kick && contain(t, "kick") != -1)
		for (new i = 1; i <= MaxClients; i++)
			if (g_Spam[i] && is_user_connected(i) && (g_SpamOn[i] || now - g_SpamLastEnd[i] < 30.0))
			{
				new name[32]
				get_user_name(i, name, charsmax(name))
				norm(name)
				if (name[0] && contain(t, name) != -1)
					kick = true
			}
	if (!asked && !kick)
		return
	// whom: the one playing now (that this person hears), else the one who stopped last (in the last 20 s)
	for (new i = 1; i <= MaxClients; i++)
		if (g_SpamOn[i] && g_File[i] && (hears(id, i) || get_pcvar_num(g_pDebug)))
			target = i
	if (!target && asked != 2)
		for (new i = 1; i <= MaxClients; i++)
			if (g_Spam[i] && is_user_connected(i) && now - g_SpamLastEnd[i] < 20.0 && g_SpamLastEnd[i] > best)
			{
				best = g_SpamLastEnd[i]
				target = i
			}
	if (!target)
		return
	g_StopAt[target] = now + random_float(0.4, 1.5)
	g_StopBy[target] = id
	g_StopKick[target] = kick
}

spam_told(id, Float:now)
{
	g_StopAt[id] = 0.0
	if (!is_user_connected(id))
		return
	g_SpreeLeft[id] = 0
	new bool:was = g_SpamOn[id] && g_File[id]
	if (was)
		stop(id)
	g_SpreeN[id] = 0
	// (quiet for a good while; the rest of the map after a votekick was mentioned)
	g_SpamQuiet[id] = now + (g_StopKick[id] ? 100000.0 : random_float(360.0, 720.0))
	if (get_pcvar_num(g_pLog))
	{
		new name[32], by[32]
		get_user_name(id, name, charsmax(name))
		if (is_user_connected(g_StopBy[id]))
			get_user_name(g_StopBy[id], by, charsmax(by))
		log_amx("[botvoice] mic spam: %s stops (told by %s%s)", name, by, g_StopKick[id] ? ", a votekick" : "")
	}
	new other = is_user_connected(g_StopBy[id]) ? g_StopBy[id] : 0
	if (random_float(0.0, 1.0) < (g_StopKick[id] ? 0.8 : 0.55) && LibraryExists("gm_botchat", LibType_Library))
		botchat_say_now(id, g_StopKick[id] ? "micspam_kick" : "micspam_stopped", other, false)
}

// ---- other bots' reactions ------------------------------------------------------------------------

// Whether another bot would hear it, as the game's rules go (teammates; everyone with all talk; the dead
// only the dead)
bool:bot_could_hear(b, talker)
{
	if (!is_user_connected(b) || b == talker || !is_user_bot(b))
		return false
	new bool:alltalk = g_pAllTalk && get_pcvar_num(g_pAllTalk) != 0
	if (!alltalk && get_user_team(b) != get_user_team(talker))
		return false
	return is_user_alive(talker) || !is_user_alive(b) || dead_chat_on()
}

spam_react(Float:now)
{
	new id = g_ReactBot
	g_ReactAt = 0.0
	if (!(1 <= id <= MaxClients) || !g_SpamOn[id] || !g_File[id] || !LibraryExists("gm_botchat", LibType_Library))
		return
	new list[32], n
	for (new b = 1; b <= MaxClients; b++)
		if (bot_could_hear(b, id) && !g_SpamOn[b])
			list[n++] = b
	if (!n)
		return
	new b = list[random(n)]
	new bool:music = g_SpamKindNow[id] == SK_MUSIC
	// (who likes it: into music, goofy, young, warm; who doesn't: the rest, more so the tilty and the old)
	new Float:like = 0.25 + (has_hobby(b, "music") ? 0.25 : 0.0) + (trait(b, "humor", 0) == 2 ? 0.1 : 0.0) + (trait(b, "age", 2) <= 1 ? 0.1 : 0.0)
		+ (trait(b, "warmth", 1) == 2 ? 0.05 : 0.0) - (trait(b, "temper", 1) == 2 ? 0.15 : 0.0) - (trait(b, "age", 2) == 3 ? 0.1 : 0.0)
	new bool:good = random_float(0.0, 1.0) < like
	botchat_say_now(b, good ? (music ? "micspam_good" : "micspam_funny") : (music ? "micspam_bad" : "micspam_spam"), id, false)
	// (told off by another bot: about half the time it stops)
	if (!good && random_float(0.0, 1.0) < 0.45)
	{
		g_StopAt[id] = now + random_float(1.5, 3.5)
		g_StopBy[id] = b
		g_StopKick[id] = false
	}
}

// ---- the scoreboard's mute ----------------------------------------------------------------------
// The client says whom it muted: "vban <hex> <hex> <hex> <hex>", bit (player - 1) of the first. The game uses it
// for its own voice; bot voices are sent here, so they're held to it too (hears()).

hex_value(const s[])
{
	new v
	for (new i; s[i]; i++)
	{
		new c = s[i], d
		if (c >= '0' && c <= '9')
			d = c - '0'
		else if (c >= 'a' && c <= 'f')
			d = c - 'a' + 10
		else if (c >= 'A' && c <= 'F')
			d = c - 'A' + 10
		else
			break
		v = (v << 4) | d
	}
	return v
}

public cmd_vban(id)
{
	if (!(1 <= id <= 32))
		return PLUGIN_CONTINUE
	new arg[16]
	read_argv(1, arg, charsmax(arg))
	new mask = hex_value(arg)
	for (new t = 1; t <= 32; t++)
		g_Muted[id][t] = ((mask >> (t - 1)) & 1) != 0
	// (a bot muted while its song plays: what's left of it isn't sent to them)
	return PLUGIN_CONTINUE
}

// ---- console -------------------------------------------------------------------------------------

public cmd_spam_who()
{
	new any
	for (new i = 1; i <= MaxClients; i++)
	{
		if (!is_user_connected(i) || !is_user_bot(i) || (!g_Spam[i] && g_SpamOwn[i] != 0))
			continue
		new name[32]
		get_user_name(i, name, charsmax(name))
		new k = spam_kind(i)
		if (g_SpamOwn[i] == 0)
		{
			server_print("[botvoice] %s: never (set in Bot people)", name)
			continue
		}
		new own[64]
		if (g_SpamOwn[i] > 0)
			formatex(own, charsmax(own), "set in Bot people: %s", g_SpamOwn[i] == SK_MUSIC ? "music" : "sound clips")
		else
			formatex(own, charsmax(own), "by personality: score %d, %d of %d to be one", g_SpamScore[i], g_SpamRoll[i], spam_threshold(spam_on() ? spam_bots() : 0, g_SpamScore[i]))
		server_print("[botvoice] %s: %s (would be %s; %s%s)%s", name, k == SK_MUSIC ? "plays music" : k == SK_SOUND ? "spams sounds" : spam_on() ? "not a mic spammer at this level" : "mic spam is off",
			g_Spam[i] == SK_MUSIC ? "music" : "sounds", own, g_SpamFit[i] ? ", fits a Career night" : "", g_SpamOn[i] ? ", playing now" : "")
		any += k ? 1 : 0
	}
	server_print("[botvoice] mic spam %s: %s bots, plays %s; %d mic spammers, %d clips", spam_on() ? "on" : "off", SPAM_BOTS_NAME[spam_on() ? spam_bots() : 0],
		SPAM_RATE_NAME[clamp(get_pcvar_num(g_pSpamRate), 1, 3)], any, g_CN)
	return PLUGIN_HANDLED
}

// gm_micspam_play <bot> [clip id]: that bot plays now (tests; a bot that isn't a spammer too)
public cmd_spam_play()
{
	new who[32], cid[24]
	read_argv(1, who, charsmax(who))
	read_argv(2, cid, charsmax(cid))
	new bot = who[0] == '#' ? find_player("k", str_to_num(who[1])) : find_player("bl", who)
	if (!bot || !is_user_bot(bot))
	{
		server_print("[botvoice] no bot called '%s'", who)
		return PLUGIN_HANDLED
	}
	new clip = -1
	for (new c; c < g_CN; c++)
		if (equal(g_CId[c], cid) || (!cid[0] && clip < 0))
			clip = c
	if (clip < 0)
	{
		server_print("[botvoice] no clip '%s' on the soundboard (%d clips)", cid, g_CN)
		return PLUGIN_HANDLED
	}
	if (!spam_on())
	{
		server_print("[botvoice] mic spam is off (gm_micspam 0)")
		return PLUGIN_HANDLED
	}
	if (spam_playing() || !channel_free(get_gametime()))
	{
		server_print("[botvoice] the voice channel is busy")
		return PLUGIN_HANDLED
	}
	g_SpreeLeft[bot] = 0
	g_SpreeN[bot] = 1
	g_SpamQuiet[bot] = 0.0
	if (!spam_start(bot, clip, get_gametime()))
		server_print("[botvoice] %s can't play %s", who, g_CId[clip])
	else
		server_print("[botvoice] %s plays '%s' (%s, %.1f s), heard by %d", who, g_CName[clip], g_CKind[clip] == SK_MUSIC ? "music" : "sound", g_SpamEnd[bot] - get_gametime(), listeners(bot))
	return PLUGIN_HANDLED
}

// ---- selftest ------------------------------------------------------------------------------------

new g_StPass, g_StFail

st_check(bool:ok, const what[])
{
	if (ok)
		g_StPass++
	else
		g_StFail++
	server_print("[selftest] %s %s", ok ? "PASS" : "FAIL", what)
}

st_stop(const said[], want)
{
	new t[192]
	copy(t, charsmax(t), said)
	norm(t)
	new got = spam_stop_words(t)
	st_check(got == want, fmt("stop words '%s' -> %d (want %d)", said, got, want))
}

st_kick(const said[], bool:want)
{
	new t[192]
	copy(t, charsmax(t), said)
	norm(t)
	st_check(spam_kick_words(t) == want, fmt("kick words '%s' -> %s", said, want ? "yes" : "no"))
}

// a slow model pauses live lines briefly (longer only while answers keep not coming), a down one for 10 s
st_live_pause()
{
	new miss = g_LiveMiss, Float:down = g_LiveDownUntil, Float:slow = g_LiveSlowUntil
	st_check(live_backoff(1) == 2.5 && live_backoff(2) == 5.0 && live_backoff(3) == 10.0 && live_backoff(4) == 20.0 && live_backoff(9) == 20.0,
		fmt("backoff 2.5 / 5 / 10 / 20 / 20 s (got %.1f %.1f %.1f %.1f %.1f)", live_backoff(1), live_backoff(2), live_backoff(3), live_backoff(4), live_backoff(9)))
	st_check(live_err_slow("ERR^tbusy") && live_err_slow("ERR^tgone") && live_err_slow("ERR^tno usable take") && live_err_slow("ERR^tstopped")
		&& !live_err_slow("ERR^tcan't load the model") && !live_err_slow("ERR^ta packet of 500 bytes") && !live_err_slow("garbage"), "ERR answers: busy/gone/no take/stopped are slow, the rest down")
	g_LiveMiss = 0
	g_LiveDownUntil = 0.0
	g_LiveSlowUntil = 0.0
	live_note(LF_SLOW, 100.0)
	st_check(g_LiveMiss == 1 && floatabs(g_LiveDownUntil - 102.5) < 0.01 && floatabs(g_LiveSlowUntil - 130.0) < 0.01, fmt("one slow answer: paused 2.5 s, pack preferred 30 s (%.1f, %.1f)", g_LiveDownUntil, g_LiveSlowUntil))
	live_note(LF_SLOW, 103.0)
	live_note(LF_SLOW, 109.0)
	st_check(g_LiveMiss == 3 && floatabs(g_LiveDownUntil - 119.0) < 0.01, fmt("three in a row: 10 s (%.1f)", g_LiveDownUntil))
	live_answered()
	live_note(LF_SLOW, 130.0)
	st_check(g_LiveMiss == 1 && floatabs(g_LiveDownUntil - 132.5) < 0.01, "an answer in between: the next slow one is short again")
	live_note(LF_DOWN, 140.0)
	st_check(floatabs(g_LiveDownUntil - 150.0) < 0.01, "down (an error, a closed connection): 10 s")
	live_note(LF_LOCAL, 200.0)
	st_check(g_LiveMiss == 1 && floatabs(g_LiveDownUntil - 202.5) < 0.01, "a line of its own (its bot left, a clip that can't be played): 2.5 s, no miss counted")
	// chat lines while slow: a longer wait that grows a second a miss up to 6 s, never counted toward "down";
	// answers to an order keep the game's wait
	new Float:cw = g_ChatWait, Float:wn = g_LiveWaitNow, Float:base = get_pcvar_float(g_pLiveWait)
	g_LiveMiss = 0
	g_LiveDownUntil = 0.0
	g_ChatWait = 0.0
	g_LiveSlowUntil = get_gametime() + 30.0
	st_check(live_wait_for(true) == base && live_wait_for(false) == base, "slow, nothing missed yet: every line the game's wait")
	g_LiveWaitNow = base
	live_note(LF_CHAT, 300.0)
	g_LiveSlowUntil = get_gametime() + 30.0
	st_check(g_LiveMiss == 0 && g_LiveDownUntil == 0.0 && floatabs(live_wait_for(false) - floatmin(base + 1.0, 6.0)) < 0.01 && live_wait_for(true) == base,
		fmt("a chat line late: no pause, no miss, chat waits %.1f s, answers to orders %.1f s", live_wait_for(false), live_wait_for(true)))
	for (new k; k < 6; k++)
	{
		g_LiveWaitNow = live_wait_for(false)
		live_note(LF_CHAT, 301.0 + k)
	}
	g_LiveSlowUntil = get_gametime() + 30.0
	st_check(floatabs(live_wait_for(false) - floatmax(base, 6.0)) < 0.01 && g_LiveMiss == 0 && g_LiveDownUntil == 0.0, fmt("chat lines late again and again: 6 s at most (%.1f), live lines never paused", live_wait_for(false)))
	live_took(1.5)
	st_check(floatabs(live_wait_for(false) - floatmax(base, 1.5 * 1.3 + 0.5)) < 0.01, fmt("an answer in 1.5 s: chat waits %.2f s", live_wait_for(false)))
	g_LiveSlowUntil = 0.0
	st_check(live_wait_for(false) == base, "not slow: chat lines the game's wait again")
	g_ChatWait = cw
	g_LiveWaitNow = wn
	g_LiveMiss = miss
	g_LiveDownUntil = down
	g_LiveSlowUntil = slow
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
	g_StPass = g_StFail = 0
	// (pack 2e: a caller's call is said when it can be; a plan's name as gm_tactics types it reaches the pack's phrase)
	st_check(call_said(true, 3, false) && call_said(true, -1, true) && !call_said(true, -1, false) && !call_said(false, 3, true), "a caller's call: its clip or a live line, never the dice")
	new nt[64]
	copy(nt, charsmax(nt), "era-style: Fake B, take A")
	norm(nt)
	st_check(equal(nt, "era style fake b take a") != 0, fmt("a plan's name as typed: ^"%s^"", nt))
	copy(nt, charsmax(nt), "rotate bombsite a")
	norm(nt)
	st_check(equal(nt, "rotate bombsite a") != 0, "a caller's rotate as typed")
	st_stop("stop the music", 1)
	st_stop("TURN THAT CRAP OFF!!", 1)
	st_stop("lol turn it off pls", 1)
	st_stop("can u stop playing", 1)
	st_stop("stop", 2)
	st_stop("STOP IT", 2)
	st_stop("stop rushing b", 0)
	st_stop("nice shot", 0)
	st_stop("go b", 0)
	st_kick("votekick him", true)
	st_kick("/votekick", true)
	st_kick("kick the spammer pls", true)
	st_kick("kick ass", false)
	st_kick("kickass round", false)
	// more spammers at each level, none when off, and a capped share
	new bool:mono = true
	for (new s = -12; s <= 16; s++)
	{
		if (spam_threshold(0, s) != 0 || spam_threshold(1, s) > spam_threshold(2, s) || spam_threshold(2, s) > spam_threshold(3, s) || spam_threshold(3, s) > 6000)
			mono = false
	}
	st_check(mono, "the levels: none off, rare < normal < lots, at most 60%")
	// the kind of person: a young chatty troll into music fits; an old quiet admin hardly ever
	new kid = spam_score_from(4, 3, 0, 2, 0, 2, true), old = spam_score_from(1, 1, 3, 0, 2, 0, false), avg = spam_score_from(2, 1, 2, 1, 0, 1, false)
	st_check(kid >= 7 && old < 0 && avg == 0, fmt("scores: kid troll %d, old admin %d, average %d", kid, old, avg))
	st_check(spam_threshold(1, avg) == 400 && spam_threshold(1, old) < 50, fmt("rare: %d of 10000 for an average bot (1 in 25), %d for an old admin", spam_threshold(1, avg), spam_threshold(1, old)))
	st_check(spam_threshold(1, -20) == 40, "a silent one is at the floor (and silent bots never play at all)")
	st_check(SPAM_RATE[1] < SPAM_RATE[2] && SPAM_RATE[2] < SPAM_RATE[3], "how often: now and then < often < constantly")
	// off means nobody, a named bot's own setting over its roll
	st_check(!spam_member(false, 1, 0, 10000) && !spam_member(false, -1, 0, 10000) && !spam_member(false, 2, 0, 10000), "off: no mic spammers at all, a named one set to a kind included")
	st_check(spam_member(true, 1, 9999, 0) && spam_member(true, 2, 9999, 0) && !spam_member(true, 0, 0, 10000), "on: a named bot set to music or sound clips plays whatever its roll; one set to Never never")
	st_check(spam_member(true, -1, 100, 400) && !spam_member(true, -1, 400, 400), "by personality: its roll against the threshold")
	// songs or sounds off
	st_check(spam_kind_pick(SK_MUSIC, false, true) == SK_SOUND && spam_kind_pick(SK_SOUND, true, false) == SK_MUSIC && spam_kind_pick(SK_MUSIC, false, false) == SK_NONE && spam_kind_pick(SK_SOUND, true, true) == SK_SOUND, "music or sounds off: the other kind, or none")
	// turned off while a clip plays or a sound run has repeats left (PL-5): neither may go on
	{
		new on = get_pcvar_num(g_pOn), sp = get_pcvar_num(g_pSpam), mu = get_pcvar_num(g_pSpamMusic), so = get_pcvar_num(g_pSpamSounds)
		new vo = g_pVoice ? get_pcvar_num(g_pVoice) : 1
		set_pcvar_num(g_pOn, 1)
		set_pcvar_num(g_pSpam, 1)
		set_pcvar_num(g_pSpamMusic, 1)
		set_pcvar_num(g_pSpamSounds, 1)
		new bool:both = spam_kind_allowed(SK_MUSIC) && spam_kind_allowed(SK_SOUND)
		set_pcvar_num(g_pSpamSounds, 0)
		new bool:nosounds = spam_kind_allowed(SK_MUSIC) && !spam_kind_allowed(SK_SOUND)
		set_pcvar_num(g_pSpamSounds, 1)
		set_pcvar_num(g_pSpam, 0)
		new bool:off = !spam_kind_allowed(SK_MUSIC) && !spam_kind_allowed(SK_SOUND)
		set_pcvar_num(g_pSpam, 1)
		set_pcvar_num(g_pOn, 0)
		new bool:voiceoff = !spam_kind_allowed(SK_SOUND)
		set_pcvar_num(g_pOn, on)
		set_pcvar_num(g_pSpam, sp)
		set_pcvar_num(g_pSpamMusic, mu)
		set_pcvar_num(g_pSpamSounds, so)
		// (sv_voiceenable 0 on this server: nothing plays at all)
		st_check((vo ? both && nosounds : !both) && off && voiceoff && !spam_kind_allowed(SK_NONE), "mic spam, its sounds or bot voice turned off: a clip playing and a sound run's repeats stop")
	}
	// a Career match's live rounds
	st_check(spam_allowed(false, false) && spam_allowed(true, true) && !spam_allowed(true, false), "Career live rounds: only a bot whose personality fits")
	// the scoreboard's mute
	st_check(hex_value("0000000a") == 10 && hex_value("ffffffff") == -1 && hex_value("80000000") == 0x80000000 && hex_value("") == 0, "vban masks")
	// clips.ini lines
	new id[24], kind, Float:secs, name[48]
	st_check(clip_line("u0a1b2c3d4e^tmusic^t31.5^tMy Song^n", id, charsmax(id), kind, secs, name, charsmax(name)) && equal(id, "u0a1b2c3d4e") && kind == SK_MUSIC && floatabs(secs - 31.5) < 0.01 && equal(name, "My Song"), "a clips.ini line")
	st_check(!clip_line("../x^tmusic^t3^tA", id, charsmax(id), kind, secs, name, charsmax(name)) && !clip_line("u1^tnoise^t3^tA", id, charsmax(id), kind, secs, name, charsmax(name))
		&& !clip_line("u1^tsound^t3", id, charsmax(id), kind, secs, name, charsmax(name)) && !clip_line("; a comment", id, charsmax(id), kind, secs, name, charsmax(name)), "bad clips.ini lines are left out")
	st_live_pause()
	server_print("[selftest] gm_botvoice: %d passed, %d failed", g_StPass, g_StFail)
	selftest_ages()
	selftest_langs()
	return PLUGIN_HANDLED
}

// pack 2f's and 2g's part of gm_botvoice_selftest: the casts of the languages the model doesn't speak (pack lines, never live)
selftest_langs()
{
	new pass, fail
	new const CODE[][] = { "lv", "pl", "tr", "uk", "ro", "bg", "cs", "sr", "hr", "lt", "kk", "uz", "hu", "cz", "kz" }
	new const NAME[][] = { "Latvian", "Polish", "Turkish", "Ukrainian", "Romanian", "Bulgarian", "Czech", "Serbian", "Croatian", "Lithuanian",
		"Kazakh", "Uzbek", "Hungarian", "Czech", "Kazakh" }
	new const L[] = { L_LV, L_PL, L_TR, L_UK, L_RO, L_BG, L_CS, L_SR, L_HR, L_LT, L_KK, L_UZ, L_HU, L_CS, L_KK }
	for (new i; i < sizeof CODE; i++)
	{
		new bool:ok = voice_lang(CODE[i]) == L[i] && model_lang(CODE[i]) < 0 && lang_index(NAME[i]) == L[i] && equal(LANG_NAME[L[i]], NAME[i])
		if (ok) pass++
		else fail++
		server_print("[selftest] %s %s: its own cast (%s in voices.ini), no live lines", ok ? "PASS" : "FAIL", CODE[i], NAME[i])
	}
	new bool:ok = voice_lang("de") == L_DE && voice_lang("sk") < 0 && voice_lang("mn") < 0 && voice_lang("") == L_EN && model_lang("de") == L_DE
	if (ok) pass++
	else fail++
	server_print("[selftest] %s the model's languages as before; Slovak and Mongolian have no cast", ok ? "PASS" : "FAIL")
	// 2.0.1's countries: each one's voices
	ok = region_lang("jp") == L_JA && region_lang("kr") == L_KO && region_lang("cn") == L_ZH && region_lang("tw") == L_ZH
		&& region_lang("hu") == L_HU && region_lang("rs") == L_SR && region_lang("cz") == L_CS && region_lang("ua") == L_UK
		&& region_lang("de") == L_DE && region_lang("th") == L_EN && region_lang("us") == L_EN && equal(REGIONS[41], "th")
	if (ok) pass++
	else fail++
	server_print("[selftest] %s countries -> voices: jp kr cn tw the native casts, hu rs cz ua the pack's, th and us English", ok ? "PASS" : "FAIL")
	// a made-up pack with a Polish and a Turkish cast: their chatters get them, by age
	g_TestPick = true
	st_pack(true)
	st_voice("pl_m27", 0, 27, L_PL, true)
	st_voice("pl_f24", 1, 24, L_PL, true)
	st_voice("pl_km14", 0, 14, L_PL, true)
	st_voice("pl_om80", 0, 80, L_PL, true)
	st_voice("tr_m29", 0, 29, L_TR, true)
	st_case(pass, fail, "Polish adult -> the Polish cast (27)", 0, 2, 26, L_EN, L_PL, 27, 27, true)
	st_case(pass, fail, "Polish woman -> the Polish cast (24)", 1, 2, 30, L_EN, L_PL, 24, 24, true)
	st_case(pass, fail, "Polish kid -> the Polish cast's kid (14)", 0, 0, 13, L_EN, L_PL, 14, 14, true)
	st_case(pass, fail, "Polish grandpa -> the Polish cast's very old (80)", 0, 3, 84, L_EN, L_PL, 80, 80, true)
	st_case(pass, fail, "Turkish adult -> the Turkish cast (29)", 0, 2, 30, L_EN, L_TR, 29, 29, true)
	st_case(pass, fail, "an English chatter never gets a Polish voice", 0, 2, 27, L_EN, -1, 22, 41, false)
	st_case(pass, fail, "a bot from Poland chatting in English -> the Polish cast (27)", 0, 2, 27, L_PL, -1, 27, 27, true)
	st_case(pass, fail, "a bot from Hungary with no Hungarian cast -> English", 0, 2, 27, L_HU, -1, 22, 41, false)
	g_TestPick = false
	load_pack()
	server_print("[selftest] botvoice languages: %d passed, %d failed", pass, fail)
}

// the 2.0 age groups' part of gm_botvoice_selftest
selftest_ages()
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
}
