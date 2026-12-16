/*
	gm_botchat - bots talk like people on a public server.

	Every bot gets a chat personality from its name, so a regular keeps the same one
	every time it shows up:
	  f friendly    t tryhard    s salty    j joker
	  q quiet       n new player c chill    o old-timer
	  k kid         x English isn't their first language     h hype
	  z zoomer      p streamer wannabe   b backseat gamer    i the team's caller
	  d half asleep u blames themselves  w wholesome         r military roleplay
	  m meme lord   and in capitals: A anime fan, B Brit, C conspiracy theorist, D dad
	  gamer, E esports wannabe, F foodie, G grammar nerd, H hacker-accuser, L lurker,
	  M music guy, N stats nerd, O overconfident, P pacifist, S movement nerd,
	  T map tourist, Y yapper
	On top of that each bot has its own habits, also from its name: how chatty it is,
	its laugh (lol, lmao, xD, kkkk, jajaja, mdr, www...), a word it keeps using (bro,
	mate, dude...), text-speak or not, an emoticon, how often it makes typos and shouts.
	So no two bots in a lobby type alike, and a regular always types the same way.
	What they say comes from configs/gamemodes/botchat.ini: sections per event (a
	headshot, a knife kill, a teamkill, a round won, a map ending, someone saying gg...),
	each line marked with the personalities that would say it. A line can ask for a
	reply ("nice shot" gets "ty" or "lucky lol" from the one it was about), so short
	conversations happen. Bots answer people too: say a bot's name and that one answers.

	Moods: dying again and again tilts a bot (salty lines), and a long run of deaths
	makes it crash out: a few angry lines in a row, sometimes in capitals, and a salty
	one may rage quit (the game fills its slot). Friendly and chill bots cheer up a
	teammate who keeps dying, in team chat. A line starting with @ goes to team chat.

	They type like people: a delay that depends on how long the line is, lowercase and
	the odd typo for the casual ones, and not every time. Most of the time nobody says
	anything, like a real pub. How often is gm_botchat:
	  0 off, 1 now and then, 2 normal, 3 chatty
	At 3 it's a busy pub: bots answer each other, a line said to everyone ("you guys awake",
	"anyone from cali") gets two to four answers a few seconds apart, and personal questions get
	answers from each bot's made-up life (persona(): age, city, job; {age} {city} {job} in lines).
	gm_botchat_selftest runs the filter, distress and classify checks.
	gm_personality (0-200, percent, from gm_humanbots) scales it: at 0 bots only say gg
	and answer when spoken to, at 200 they talk about twice as much and lines that fit
	their personality come up more. Lines marked * are anyone's; lines marked with
	personality letters are the "characterful" ones.
	No repeats: a line said in the last while isn't picked again (short ones like "gg"
	or "lol" are fine), and a theme (noscopes, lag, hackers, the map...) rests for a few
	minutes once someone brings it up.
	In a match (and with the Matchmaking style on Classic) they talk less, callouts aside.
	Callouts: a bot just killed may tell its team where the killer was, with what, or that
	they're low ([callout], [callout_low]); the team-minded ones mostly.
	gm_botchat_stop 1: with Loner-Strike's game DLL, a bot typing a long line in the round
	now and then stands still for the last few seconds of it (not in deathmatch, a match, or
	modes a plugin steers bots through).
	Other cvars: gm_botchat_humans 1 (bots answer what people say: greetings, gg/gl,
	"ns", insults, "bots?", lag, "rush b"/"wait", their name. One bot answers, now and
	then two, and not every time; the one addressed, nearby or involved answers first)
	Answers use the game: "where is he" gets where their killer was or where the team last
	saw someone (the radar's place names, from the map's nav file), "wheres the bomb" who
	has it or where it's planted, "score?" the score, "timeleft" / "next map" / "what map"
	the real ones, "how" after dying what a teammate saw (the gun, a headshot, the place).
	Moods: lines can be marked for a bot that's tilted (-), on a streak (+), new (^) or one
	that has played the person before (=).
	Threads: when a person answers the bot that just spoke to them (within 20 seconds, by
	name, or quoting it), that bot carries on, two more lines at most; it stops when it's
	fighting or the round ends, and no other bot joins in.

	Clans: bots that share a clan tag ("[XyZ] Name", "XyZ|Name") are clanmates. They
	talk to each other in team chat ([clan]: a clanmate's kill, a clanmate joining),
	and back each other up when one keeps dying.

	Rivals: a player who keeps killing a bot this map becomes its nemesis ([nemesis],
	and [nemesis_won] when it finally gets them).
	Memory: bots remember the people they've played with on earlier days (data/vault
	gm_botmemory) and greet them like old faces ([remember], [remember_rival]).
	Leaving: a bot that leaves mid-map says so ([leave]); one that left may come back
	later ([rejoin]). Other plugins use the botchat_say / botchat_say_now / botchat_persona
	natives.

	Questions with real answers (teammates, in team chat; never in free for all): "money?"
	(what it has), "what gun u got", "hp?" / "u hurt?", "how many left", "where'd he go" (the
	place and how long ago; dead teammates were watching), "where u at" (its own place),
	"who has awp", "wheres the bomb", "time?". Requests a bot carries out, or doesn't, as it
	is (botchat-requests.ini): "cover me" / "follow me", "wait" / "hold", "go b" / "rush a" /
	"go mid" / "go long" (any place someone has stood in) / "go there" (where the person
	aims), "come here", "spray that wall", "jump", "crouch", "drop pls" (gm_botfun), "kys"
	(a toxic or goofy one now and then, only with rude bots on or a toxic lobby); "ok go" /
	"nvm" lets it go again. Warm and team-minded bots mostly do it, cold or tilted ones say
	no now and then, one in a fight says it's busy or "1 sec". Nothing silly in a match,
	nothing in modes a plugin steers. Text-speak and typos are read as the words people mean
	("wat u got", "wehre r they"), several things in one line work ("money? and cover me"),
	names can be shortened or misspelt a little, and "you" is the bot that just spoke.
	Follow-ups to the bot just asked: "where?", "how many?", "u sure?", "ok go".
	gm_botchat_ask <userid> "<text>" [team]: as if that person said it (voice, later).

	Placeholders in lines: {name} the bot, {other} who it's about or answering,
	{map} the map, {tag} the bot's clan tag; in answers {money}, {gun}, {hp}, {left},
	{ago}, {site}, {place}. Conditions also take mode=<mode id> (a prefix: mode=csdm is both
	deathmatches), round=pistol|eco|force|full|last, enemies<n> (enemies alive),
	clanmate=1. Edit botchat.ini to add your own; gm_botchat_reload re-reads it.
*/

#include <amxmodx>
#include <ls_lang>
#include <ls_botlang>
#include <amxmisc>
#include <nvault>
#include <cstrike>
// (room for the trained model's prompt building, a few calls deep under chat handling)
#pragma dynamic 16384
#include <fakemeta>
#include <hamsandwich>
// sockets (optional, for gm_ai_url): without the module the plugin still loads, the
// feature just stays off (module_filter / native_filter)
#include <sockets>
// regex (optional, for gm_ai_model's banned-word filter): without it the trained model stays off
#include <regex>
#include <ls_jail>

// gm_community: true for chat that never shows (muted player, filtered out)
native gm_chat_blocked(id, const text[])
native gm_voice_blocked(id, const text[])

// gm_people (optional): who the bots are and what they remember. people_match: 1 the
// condition holds, 0 it doesn't, -1 it doesn't know the key
native people_match(id, other, const key[], const op[], const value[])
native people_letter(id)
native people_hobby(id, which, out[], len)
native people_note(bot, other, const kind[])
native people_get(id, const key[])
// gm_botvoice (optional): a bot says a line on the mic instead of typing it (its own voice)
// lang: the line's language as LS_LANG_DIR names it ("en", "de", "pt-BR"...): the voice says it in that
// language (bot voices say lines only in the languages the voice model speaks; the rest are typed)
native botvoice_say(id, const text[], team, const lang[] = "")
native botvoice_plan(id, const text[], team, ack = 0, const lang[] = "")
native people_mood()
native people_name(id, out[], len)
native people_arch(id, out[], len)
// gm_people (optional): your bot friends (docs/notes/BotFriends.md): a friend bot, its kind,
// who "you" are, how many friends are in the game
native people_is_friend(id)
native people_friend_kind(id)
native people_you()
native people_friends_you()
new bool:g_NoFriends                // (an older gm_people without them: no friends)
// gm_people (optional): moments and nicknames, what a bot remembers of a person from other days
// (memory step 1): how many, pick the one a line is about, read it, its nickname for them, the
// strongest two in words for the chat model
native people_moments(bot, other)
native people_moment_pick(bot, other, const kind[])
native people_moment(bot, other, kind[], klen, map[], mlen, &days, &detail)
native people_nickname(bot, other, out[], len)
native people_memory_text(bot, other, out[], len)
native people_moment_add(bot, other, const kind[], detail)
new bool:g_NoMoments                // (an older gm_people without them: no moments)
new g_MemHiMap                      // memory lines said on joining this map (a few at most)

// gm_humanbots (optional): the bot is afk; the enemy it has in view (0 none)
native hb_bot_afk(id)
native hb_bot_target(id)

// gm_botfun (optional): danger around the bot (shots, someone hurt, an enemy seen lately);
// a drop for someone who asked (1: one's on its way)
native bf_danger(id)
native bf_ask_drop(asker, want, prefer)
// (1: a bot is on its way to drop that person a gun)
native bf_drop_coming(asker)
// gm_pubserver (optional): what a person said by voice ("vote dust2" in a vote)
native pb_heard(id, const text[])
// gm_humanbots (optional): the bot sprays its logo there (normal all 0: a wall it finds)
native hb_spray(id, const Float:at[3], const Float:normal[3])
// gm_humanbots (optional): its own hold, crouch and afk on the bot end (a person's order comes first)
native hb_release(id)
// gm_humanbots (optional): a hacker (0 no, else its level + 1; +10 an occasional one in another lobby)
native hb_bot_hacker(id)

#define PLUGIN  "Bot chat"
#define VERSION "1.0"
#define AUTHOR  "gamemodes"

#define MAX_SECTIONS 1024
#define TASK_SAY     8100
#define TASK_STOP    8200                 // standing still to type (+ slot)
#define TASK_RAGEQUIT 2100000             // a rage quit (+ userid)
#define MAX_PENDING  16
#define FACTS_N      8     // g_AiFact: hp, kills, deaths, money, us, them, round, alive
#define MAX_CHAIN    3

new g_pAskTest		// gm_botchat_test (the bot simulation only)
new const PERSONAS[] = "ftsjqncokxhzpbiduwrmABCDEFGHLMNOPSTYIJKQRUVWXZ0123aeglvy456789"
// how much each personality talks (same order as PERSONAS)
new const Float:CHATTY[] = { 1.0, 0.8, 1.2, 1.4, 0.3, 1.0, 0.7, 0.8, 1.5, 0.8, 1.6, 1.2, 1.3, 1.3, 1.1, 0.6, 0.9, 1.0, 1.0, 1.3,
	1.1, 1.0, 1.1, 0.8, 1.0, 1.0, 1.0, 1.2, 0.15, 1.0, 1.0, 1.3, 0.9, 1.0, 1.0, 1.6,
	1.0, 1.0, 1.2, 1.0, 0.9, 1.0, 1.0, 0.8, 1.2, 0.6, 1.0, 1.0, 1.0, 1.1,
	1.0, 1.1, 1.0, 1.1, 1.3, 1.0, 0.6, 0.9, 0.4, 1.2, 1.2, 0.9 }
// how common each personality is (per 1000; same order): most people on a pub are
// ordinary players who say little; the gimmicks (pirates, anime fans, streamers...) are
// left out, they read like someone wrote them
new const WEIGHT[] = { 90, 70, 70, 35, 120, 60, 100, 70, 12, 40, 5, 0, 0, 20, 30, 30, 35, 10, 0, 0,
	0, 25, 0, 20, 3, 0, 3, 15, 110, 0, 5, 10, 0, 8, 0, 3,
	0, 0, 4, 0, 5, 0, 0, 0, 0, 0, 0, 0, 0, 2,
	0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0 }

// habits, picked per bot from its name
// the first ones are for anyone; the last six only for people whose English isn't first
new const LAUGHS[][] = { "lol", "lol", "lol", "lol", "haha", "hehe", "lol", "xD", "hah", "rofl", "lmao", "haha", "kkkk", "jajaja", "mdr", "www", "555", "hehe" }
#define LAUGHS_ANYONE 12
new const WORDS[][] = { "", "", "", "", "", "", "", "", "man", "dude", "mate", "guys", "m8", "lads", "bro", "" }
new const EMOTES[][] = { "", "", "", "", "", ":)", ":D", "^^", ":P", ";)", ":/", ":(", "=)" }
new g_Laugh[33], g_Word[33], g_Emote[33], bool:g_TextSpeak[33], g_Typos[33], g_Shouty[33], Float:g_Chatty[33]

new g_pLevel, g_pHumans, g_pDeadChat, g_pStop, g_pObey, g_pGlance
new Float:g_GlanceAt[33]                    // a bot last glanced at someone talking then
#define TASK_GLANCE 9500
#define TASK_EVENTS 9540                    // reading the brain's events                    // a glance a moment after the line starts (+ bot)
new bool:g_BotFun                   // gm_botfun is running (bf_danger)
new bool:g_Fork                     // Loner-Strike's game DLL (ls_bot)
// Jailbreak (the end of this file): a line's orders, and the bot it's said to (g_JailTo: that one answers)
#define JAIL_MAX 4
new g_JO[JAIL_MAX], g_JPlace[JAIL_MAX], g_JFlags[JAIL_MAX], g_JWho[JAIL_MAX], g_JNot[JAIL_MAX], g_JSecs
new bool:g_JailMode, g_JailTo
new bool:g_MatchMode, bool:g_ClassicMode, bool:g_SteeredMode   // from the mode's id
new g_pPersonality                  // gm_personality (gm_humanbots), 0 if it isn't there
new g_CfgDir[128]
new Trie:g_Sections                 // section name -> Array of "letters|text"
// other languages' lines (configs/gamemodes/botchat/<dir>/*.ini), loaded the first time a bot
// of that language talks; a section a language doesn't have is said in English
new Trie:g_LangSec[LS_LANGS], bool:g_LangLoaded[LS_LANGS], Array:g_LangLists = Invalid_Array
#define LANG_LINE 256
new g_Lang[33]                      // the language each bot types in (ls_botlang.inc), 0 English
new bool:g_KnowsEn[33]              // a bot of another language that also gets by in English
new g_SaidLang[33]                  // the language each player last wrote in (people: detected)
new Float:g_SaidLangAt[33]
new g_PickLang                      // the language of the line pick_line just chose
new bool:g_SpeakX                   // picking English for someone it isn't the first language of
new g_FillLang                      // the language of the line being filled in and typed
new g_pBotLangMix, g_pBotLangOther, g_pAiLangs
new g_AiPromptLang                  // the language the model's prompt asks for (0 English)
new Array:g_Lists[MAX_SECTIONS], g_ListCount
new bool:g_Career

new g_Persona[33]                   // index into PERSONAS
new Float:g_NextBot[33]             // when this bot may talk again
new Float:g_NextAny                 // when any bot may start a new line
new Float:g_LastRound               // when the last round started (none in Gun Game or Deathmatch)
new g_RoundKills[33], bool:g_Streaked[33]
new g_DeathRow[33]                  // deaths since this player's last kill
new bool:g_Raged[33]
new Float:g_NextHeard
new g_KilledBy[33][33]
new g_WinRun[3], g_LoseRun[3]        // rounds won / lost in a row, per side               // this map: how often [killer][victim]
new g_Vault = INVALID_HANDLE
new Trie:g_Left                      // bots that left mid-map: name (without its clan tag) -> when
new Trie:g_LastMap                   // who was here at the end of the last map (bots by name, people by SteamID)
new bool:g_GunGame                   // the Gun Game mode
new g_FF[33][33], Float:g_FFAt[33][33]   // a person's hits on a teammate bot lately, and when
new g_GGKnifeSaid[33]                // the life (spawn count) we last called out that this one's on the knife
new Float:g_TypeHoldUntil[33], Float:g_TypeBlocked[33]
new bool:g_MapEnding

// lines said lately (hashes), so the same one doesn't come round again soon
#define RECENT 160
new g_Recent[RECENT], g_RecentPos

// themes rest for a while once someone brings them up: a word in the line -> theme
new const THEME_WORD[][] = { "noscope", "no scope", "scope", "lag", "laggy", "hitreg", "reg", "choke", "ping",
	"hack", "hacks", "hacking", "aimbot", "sus", "demo", "sleep", "tired", "bed", "3am", "zzz",
	"this map", "map again", "{map}", "mouse", "fps", "camp", "camper", "camping", "awp", "1.5", "beta", "old" }
new const THEME_ID[] = { 0, 0, 0, 1, 1, 1, 1, 1, 1,
	2, 2, 2, 2, 2, 2, 3, 3, 3, 3, 3,
	4, 4, 4, 5, 5, 6, 6, 6, 7, 8, 8, 8 }
// seconds each theme rests: noscope, lag, hackers, sleep, the map, gear, camping, awp, the old days
new const Float:THEME_REST[] = { 900.0, 150.0, 240.0, 600.0, 300.0, 600.0, 180.0, 90.0, 900.0 }
new Float:g_ThemeAt[sizeof THEME_REST]

// who's involved, for answering people: the last bot to get a kill, who killed each
// person last and whom they killed last
new g_LastBotKiller, Float:g_LastBotKillAt
new g_KillerOf[33], Float:g_KillerOfAt[33], g_VictimOf[33], Float:g_VictimOfAt[33]
// answers lately: the more bots have answered, the less they answer the next thing
new g_HeardRun, Float:g_HeardRunAt

// Game state, for answers that use it (empty when the game doesn't say)
new g_pGhost                              // gm_botchat_ghost: hot-headed dead bots ghost (off by default)
new Float:g_GhostNext[33]
new bool:g_HurtCalled[33]                // "he's lit" said about them this life
new g_Place[33][32]                  // where each player last was: the map's place names (CZ navs)
new g_KillerPlace[33][32]            // how each person last died: where the killer was,
new g_KillWeapon[33][16], bool:g_KillHs[33], Float:g_DiedAt[33]   // with what, a headshot, when
new g_SeenPlace[3][32], Float:g_SeenAt[3]  // where each team last saw an enemy (a teammate's killer)
new g_SeenBy[3], g_SeenN[3]                // ...who saw it (0: nobody to name) and how many (for the model's [events])
new g_BombPlace[32], bool:g_BombPlanted, bool:g_BombDropped
new g_Score[3]                       // team scores: 1 T, 2 CT
new Float:g_FightAt[33]              // last time a player hurt someone or got hurt
new Float:g_JoinedAt[33]
new Float:g_FillerAt                 // last "?", "idk", "ya": they read as robotic when they come often
// What pick_line may put in a line ({place} {weapon} {carrier} {hs}); a line asking for one
// that's empty isn't picked
new g_CtxPlace[32], g_CtxWeapon[48], g_CtxCarrier[32], bool:g_CtxHs, g_CtxOther
// ... and for answers to questions: the bot's money, gun, health, enemies left, how long ago
// something was seen, where it's going
new g_CtxMoney[16], g_CtxGun[24], g_CtxHp[8], g_CtxLeft[8], g_CtxAgo[16], g_CtxSite[16]
new g_CtxKills[8]

// ---- questions and requests (state) ----
#define TASK_WATCH    8490                // who sees whom, who stands still (once a second)
#define TASK_DEADTALK 8491                // the dead chatting now and then
#define TASK_REQ      8500                // a request tried again after "1 sec" (+ bot)
#define TASK_SPRAYGO  8540                // walking over to spray where someone pointed (+ bot)
#define TASK_KYS      8580                // "kys": typed, then done (+ bot)
new g_Shots[33], Float:g_ShotAt[33], Float:g_WhiffAt[33]   // shots since its last hit; a whiffed spray
// what each bot first saw this round (two or more together, or one at a site), for a callout
new g_SpotSeenRound[33], g_SpotRound[33], Float:g_SpotSawAt[33], g_SpotN[33], g_SpotPlace[33][32]
new g_ModeId[32], bool:g_BuyMode, bool:g_DmMode, bool:g_PeopleLib            // the mode's id; buying is normal here
new g_BotSawPlace[33][32], Float:g_BotSawAt[33]   // where this bot last had an enemy in view, when
new g_LastSpoke, Float:g_LastSpokeAt        // the last bot to say something
// (fmt 9) the whole map, for the model's [map] line: who killed whom how often, the last teamkill and knife kill
new g_MapKills[33][33], g_MapTk[33], g_MapKnife[33]
new Float:g_SpokeAt[33]                      // when each bot last said something (group joins wait for the one before)
// (fmt 9) a reply in parts ("setup || twist || punchline"): the parts after the first, said a typing delay apart
new g_AiParts[33][2][104], g_AiNParts[33]
new g_BanterDepth[33]                        // how many lines a bot-to-bot exchange has gone (the model's threads)
new g_AiMapWho[33]                           // (bits) whose [map] facts were in a bot's prompt
new Float:g_MapUsedAt[33]                    // when a bot last brought up someone's [map] fact ("died to X 3x"): not again for a while
new Float:g_ModelBanterAt                    // the last bot-to-bot exchange the model started (one every few seconds)
new bool:g_SecondModel                       // answer(): a bot joining in may have the model write it too
new g_AskBot[33], g_AskIntent[33], Float:g_AskAt[33]  // per person: the bot they last asked, what, when
// what a bot was asked to do: the request, by whom, tries left after "1 sec", where to
new Float:g_ReqSetAt[33]             // when it took the order it has
new Float:g_ReqHoldEnd[33]           // when a person's "wait" it took runs out
new g_CrazyKind[33], g_CrazyStep[33], g_CrazyEnt[33]
new g_CongaLead, g_CongaBy, g_CongaRound, Float:g_CongaUntil, g_CongaGoal, Float:g_CongaGoalAt, Float:g_CongaTo[3], Float:g_CongaWas[3], Float:g_CongaMoved, Float:g_CongaWait
new g_CongaPos[33], Float:g_CongaNudge[33], g_CongaAhead[33]
#include <gm_botchat_casual_defs>
// (small talk with the model, gm_botchat_banter.inc)
#define BANTER_TALK 1           // small talk: the short prompt, and the check
#define BANTER_CHECK 2          // talk that may be about the game: the usual prompt, and the check
new Float:g_MateDiedAt[33]      // when anyone last died (what "is pickle alive" says)
new g_AiBanter[33]              // what the bot's ask out now is (BANTER_*, 0 the game)
enum { CR_NONE, CR_COMING, CR_STARTED, CR_SEEN }
new g_CrazyState[33], Float:g_CrazyAt[33], g_CrazyTry[33], g_CrazyArg[33], bool:g_CrazyTurned[33], Float:g_CrazyYaw[33], g_CrazyNades[33], Float:g_CrazyFrom[33][3]
new g_CrazyFor[33], Float:g_CrazyUntil[33]   // who a stunt is for, and how long it can go on
// seeing an order through (task_order_watch): watching, tried again already, the closest it's been and
// when, where it last got to and when
new g_PlantNoFor[33], Float:g_PlantNoAt[33]   // a CT said "bombs down" to them
new g_HopLeft[33], bool:g_HopSeen[33]
new bool:g_ReqShort[33]                  // a few seconds' order, not one to keep up (rotating on a callout)
new bool:g_FtThere[33], Float:g_FtNudge[33]
new bool:g_FtOn[33], bool:g_FtAgain[33], Float:g_FtBest[33], Float:g_FtBestAt[33], Float:g_FtPos[33][3], Float:g_FtMovedAt[33], Float:g_FtSaid
new g_ReqAct[33], g_ReqFor[33], g_ReqForUser[33], g_ReqArg[33], g_ReqTries[33], g_ReqPlace[33][32], bool:g_ReqTeam[33]
#define TASK_FLASHGO 9760                  // after their flash (+ person)
#define TASK_DISCO 9800
#define TASK_FRIENDS 2650000             // friends' banter (one)
#define TASK_WELCOME 2650300             // a hello for one who just joined (+ them)
#define TASK_CLAN_HELLO 2650400          // a clanmate's hi to a bot that just joined (+ it)
new g_HelloUid[33]                       // who those two were set for (their userid)
#define TASK_FRIEND_HI 2650100           // a friend's hi as it joins (+ bot)
#define TASK_FRIEND_SHADOW 2650200       // a friend sticking with you this round (+ bot)
#define TASK_RED 9801
#define TASK_GUNOUT 9720                   // its gun kept in its hands (+ bot)
#define TASK_GIFT 9680                     // the bomb on its way to someone (+ bot)
#define TASK_CONGA 9670                    // the conga line (one)
#define TASK_HOP 9630                      // jumps (+ bot)
#define TASK_ORDERWATCH 9590               // seeing orders through (one for everyone)
#define TASK_REQCHECK 8620                 // did it take? (+ bot)
#define TASK_REQLIVE  8660                 // asked in freeze time: once the round starts (+ bot)
// what a bot was asked: say the "ok" line when it takes, say "1 sec" / "cant rn" when it doesn't;
// the first try or a later one; asked in freeze time, waiting for the round
#define ITEM_KIT 99                         // a defuse kit (not a weapon: cs_get_user_defuse)
// a custom weapon (Weapon Studio) in a request's arg: CUSTOM_W + its number in gm_customweapons
// ("drop me a plasma", "buy me a plasma"); CUSTOM_SELF + it: "buy plasma" (for themselves)
#define CUSTOM_W 100
#define CUSTOM_SELF 200
#define TASK_BRING 9461300                  // + bot: bringing a custom weapon bought for a teammate
new g_BringTo[33], g_BringUser[33], g_BringW[33], Float:g_BringBest[33], Float:g_BringMoved[33], Float:g_BringUntil[33], Float:g_BringGoto[33][3]

// gm_botchat_test 2: how each line was understood, printed on one line (the simulation reads it)
// the banned-word filter (filter_init)
#define RX_COUNT 9
#define RX_SELF_HARM 1
#define RX_SEXUAL    2
new Regex:g_Rx[RX_COUNT], Regex:g_RxNoSpace, Regex:g_RxNoSpaceHarm, Regex:g_RxMasked, Regex:g_RxInsult, Regex:g_RxSelf, Regex:g_RxCrude, Regex:g_RxHarshTalk
// self_harm ("kys", "kill urself") is gamer trash talk with "Bots can be rude" on (banned(harsh)),
// never at someone who sounds really down (distressed()); everything else is banned in every setting.
// seek: a bot asking a person for their real details (address, real name, school, photos) or to
// meet up or move to another app. The bots' own made-up details ("26, seattle") are fine
new const RX_CAT[RX_COUNT][] = { "slur", "self_harm", "sexual", "threat", "real_life", "politics", "ai_talk", "ai_talk", "seek" }
new g_TestAsker                             // the bot standing in as a person (gm_botchat_ask)
new bool:g_NoNames                          // (the selftest: no bot's name changes how a line reads)
new bool:g_Tracing, g_TrIntents[64], g_TrTarget[64], g_TrSection[64], g_TrDecision[64], g_TrReply[192]
new bool:g_Direct                          // the line asked straight out ("?", "how many", "where")
new g_ReqPrevFor[33], g_ReqPrevUser[33], g_ReqSite[33][16]   // whose order this one replaced; where it's going
new g_AckHash[4], Float:g_AckAt[4], g_AckNext       // the answers to orders picked lately (several bots: not all "ok")
new bool:g_WasBusy[33]                      // typing (or waiting on the model) when the line came in
new bool:g_ReqSayYes[33], bool:g_ReqSayFail[33], bool:g_ReqFirst[33], bool:g_ReqWaitLive[33], g_ReqRound[33]
new Float:g_CheckStart[33], Float:g_CheckDist[33]
new g_SiteLetter[3]                         // each bomb site's letter ('a', 'b', 'c')
new bool:g_SiteFixed[2]                     // a and b placed by the nav's names
new Float:g_SprayAt[33][3], Float:g_SprayNormal[33][3], Float:g_SprayUntil[33]
new Float:g_Sites[3][3], g_SiteCount        // the bomb sites' middles, A first
new Float:g_SiteHalf[3][3]                   // ...and half their size (a point target: a site's usual size)
new Float:g_SpawnT[3], Float:g_SpawnCT[3], bool:g_HaveT, bool:g_HaveCT
new Trie:g_PlaceAt                          // a place as people say it -> where someone stood in it
new Trie:g_PlaceWord                        // a place's telling word -> the place ("long" -> "long a"; "" two share it)
new bool:g_NavPlaces                        // the nav names its places (Location messages come)
new bool:g_NoReleaseNative, bool:g_NoPeopleName, bool:g_NoVoicePlan
new g_Bare[33][32]                          // each player's name without its tag (bare_of)
#define TASK_FORGET 8700                    // a slot emptied: its name forgotten (+ slot)
new Float:g_GreetAt, g_GreetCount, g_GreetCap   // hellos lately (a lobby filling up all at once)
new bool:g_NoDropComing
new bool:g_NoDropNative, bool:g_NoSprayNative, bool:g_NoDangerNative, bool:g_NoTargetNative, bool:g_NoAfkNative
new bool:g_NoVoiceBlocked                   // gm_community is older: no gm_voice_blocked
new Float:g_KysAt                           // the last "kys" a bot went along with
new bool:g_KysDone[33]
new g_AiAction[33][12]                      // what the model said the bot should do
new g_AiCan[33][96]                         // the trained model's [can] list when it was asked (" follow hold ...")
new g_AiAsked[33][128]                      // the line it answers, as that person typed it
new g_AiFact[33][FACTS_N]                   // its facts when it was asked (model_check_facts)
// how people play, for the bots to notice: awp kills this map, standing still since,
// bunnyhops seen, kills this round, the last thing said about them (a bit per kind)
new g_AwpKills[33], Float:g_StillSince[33], Float:g_StillAt[33][3], g_Bhops[33], g_SaidAbout[33]
new Float:g_SpamAt[33][8], g_SpamN[33], Float:g_SpamUntil[33]   // someone typing a lot
new Float:g_NamedNext[33]                   // a bot answered by name just now: not again at once
new g_FlashBy[3], Float:g_FlashAt[3]        // the last flash thrown, per team, and when
new g_RoundNo, g_LastTeam[33]               // rounds this map; each one's side last round
new bool:g_Overtime
// the last few kills and deaths, for the model: who, whom, with what
#define EVENTS 6
new g_EvKiller[EVENTS], g_EvVictim[EVENTS], g_EvText[EVENTS][48], Float:g_EvAt[EVENTS], g_EvPos
// (for the trained model: the names without clan tags, the gun as the killfeed line says it,
// a headshot, where the victim was, the victim's team)
new g_EvKName[EVENTS][32], g_EvVName[EVENTS][32], g_EvGun[EVENTS][12], bool:g_EvHs[EVENTS], g_EvPlace[EVENTS][32], g_EvVTeam[EVENTS]
// A short thread with a person (per person): the bot talking to them, what about, how many
// lines it has said in it, when it last spoke and what it said
new g_ThreadBot[33], g_ThreadTopic[33][24], g_ThreadTurns[33], Float:g_ThreadAt[33], g_ThreadLine[33][128]

// lines waiting to be "typed"
new g_PendBot[MAX_PENDING], g_PendUser[MAX_PENDING], g_PendOther[MAX_PENDING], g_PendChain[MAX_PENDING], bool:g_PendTeam[MAX_PENDING]
new g_PendText[MAX_PENDING][LANG_LINE], g_PendLang[MAX_PENDING], g_PendSec[MAX_PENDING][24], bool:g_PendQuiet[MAX_PENDING]   // quiet: starts no thread
new g_PendSerial[MAX_PENDING]                // the person's line it answers (g_LineSerial when it was queued)
new bool:g_SameLine, g_LineSerial, g_AnsSerial = -1, g_AnsHuman, g_AnsN, bool:g_AnsBy[33], Float:g_AnsTime[33]   // the person's lines and the answers to the newest (ack_turn)
new g_PendTurn[MAX_PENDING], g_NextTurn = -1  // an answer to an order: 0 the first to its line, 1 a later one (-1: not one, or the model's)
new bool:g_PendRaw[MAX_PENDING]     // the model's text: said as it is
new g_PendVoice[MAX_PENDING]        // gm_botvoice settled it when it was queued: 1 said (its words filled in then, no typos), 2 typed
new bool:g_PendAlive[MAX_PENDING]   // alive when it started typing (dying cuts it off)
new g_PendWaited[MAX_PENDING]       // times put off already (it was in a fight)
new bool:g_HumanBots                // gm_humanbots is running
new bool:g_NoHackerNative           // ...but an older one, without hb_bot_hacker
new g_HackerKills[33], bool:g_HackerVoted[33]   // the occasional hacker: kills this map, voted on yet
#define TASK_VOTEKICK 7300000                    // a vote kick's result (+ userid)

// smarter chat (gm_ai_url): one request per bot
#define TASK_AI    2000000
#define AI_TIMEOUT 4.5
#define HIST       24
new g_pAiUrl, bool:g_Sockets
new g_pOrders, g_pOrdersWait, g_pOrdersVeto
new g_AiSock[33], g_AiState[33]     // state: 0 none, 1 connecting, 2 waiting for the answer
new Float:g_AiStart[33], g_AiUser[33], g_AiHuman[33], g_AiHumanUser[33], bool:g_AiTeam[33], Float:g_AiExtra[33], g_AiRound[33]
new g_AiFallback[33][128], g_AiSection[33][32], g_AiReq[33][4096], g_AiSent[33], g_AiResp[33][4096], g_AiGot[33]
new g_Round                         // counts rounds, so an answer from last round is dropped
new g_Hist[HIST][100], g_HistTeam[HIST], g_HistPos, g_HistCount   // recent chat
// ...and the same lines as the trained model's prompt shows them: who said it (no clan tag),
// to whom ("all", "team" or a name), typed dead, by a bot, by voice, in which round
new g_HistWho[HIST][32], g_HistTo[HIST][32], g_HistText[HIST][100], bool:g_HistDead[HIST], bool:g_HistBot[HIST]
new bool:g_HistVoice[HIST], g_HistRound[HIST], g_HistId[HIST]
// the trained model (gm_ai_model): which kind of request each bot has out (0 the app's, 1
// the model's), tries (a repeat is asked again once), where the seed sits in the request,
// the prompt (for the logs), when it was asked (ms), the first answer
new g_pAiModel, g_pAiModelWait, g_pAiModelWaitMax, g_pAiModelLog, bool:g_Regex
new g_pAiOrderP                             // how sure the model must be of an order (its first tokens' probability)
new g_pAiSlots                              // gm_ai_model_slots
new g_pAiWarmGap                            // gm_ai_model_warm_gap
new g_pAiPostP                              // (fmt 8) gm_ai_model_post_p: cheaper order probabilities
new g_pAiOrderChat                          // (fmt 8) chat lines on the order path (gm_ai_model_order_chat)
new g_pAiChatOrders                         // the chat model may pick orders itself (gm_ai_model_orders; off: only the order model and the matcher)
new g_pAiModelSad                           // sad news / bad days reach the model, a mocking answer gives way to the written line (gm_ai_model_sad; 0: written lines only)
new g_pAiModelFmt                            // the prompt layout the model was trained on (7: run 7 facts + orders, 6: run 6)
// the adaptive wait: the last WAIT_SAMPLES answer times (seconds; a timeout counts as the wait it
// had + 0.5, so a slow machine's waits grow), g_WaitN of them filled
#define WAIT_SAMPLES 24
new Float:g_WaitT[WAIT_SAMPLES], g_WaitN, g_WaitPos
new g_AiKind[33], g_AiTries[33], g_AiSeedAt[33], g_AiPrompt[33][1700], Float:g_AiT0[33], g_AiFirst[33][128]
new g_LastGun[33][12]               // the gun each bot last had (the dead still "have" theirs)
// the [game] line stays the same for a whole phase (freeze, live, after a plant, round over),
// so llama-server can keep it cached: g_GameStamp moves on at each, the line is made once per
// stamp (minutes left as at the phase's start), and warmed into both slots (model_warm)
new g_GameStamp, g_GameLineStamp = -1, g_GameLine[400], g_WarmedLine[400], g_WarmSlot, g_WarmSock, g_WarmState, Float:g_WarmAt
new g_WarmReq[2048], g_WarmSent
new g_AiPromptN[33], g_AiCacheN[33]
// (fmt 8) each bot's static start ([game] [card] [people]) as last warmed into its slot; "" = warm it
new g_WarmedFor[33][400], g_WarmNext
// llama-server's slots (its -np): gm_ai_model_slots. One per bot (fmt 8, e.g. -np 12 -ctxcp 2)
// keeps each bot's warmed start in its own slot; 2 leans on llama-server's RAM cache (--cache-ram)
#define MODEL_SLOTS clamp(get_pcvar_num(g_pAiSlots), 1, 32)
#define TASK_WARM 2100000
new g_HumanMsg[128]                 // what the person typed, as they typed it
new g_LineLang                      // the language the line was said in (understand): 0 English
new g_LastOrder[33][128], Float:g_LastOrderAt[33]
// (... and whether it's sure: the matching read the whole line itself. An order the model gave, or one read in a line the
// model was asked about and didn't take, may be one read into talk: "come on" after it isn't that order again)
new bool:g_LastOrderSure[33]
// Whether a line is read strictly: the order model is there for what's said oddly, so anything doubtful is
// left to it. Loose (the default) is for when nobody else will: a line the model isn't asked about, or that
// it gave no answer to. gm_orders_strict 0 or 1 keeps it one way, for tests
new bool:g_OrdersStrict, g_pStrict
new g_ParseId                           // whose line is being read
new g_HeardMsg[192]                 // the same as the rest reads it: lowercase, in English (understand, normalize)
// (round 3) a line to a bot that was still answering someone: it waits for that bot (one per person)
#define TASK_DEFER 8830
#define DEFER_MAX  10.0
new g_DeferText[33][128], bool:g_DeferTeam[33], bool:g_DeferTyped[33], bool:g_DeferTest[33], g_DeferUser[33], g_DeferTo[33]
new Float:g_DeferAt[33], bool:g_Replaying, bool:g_LineTeam, bool:g_LineTyped, g_LineIntents

// The rules over lines (docs/bot-people.md): a line's conditions say who would say it and
// when; the most specific one that fits wins. Per-line cooldowns, once-a-map lines, and
// flags lines set for a while
new Trie:g_LineAt, Trie:g_LineOnce, Trie:g_Flags
new bool:g_Freeze, bool:g_RoundOver
new g_PickCond[96], g_PickBase[LANG_LINE], g_PickScore     // the line pick_line chose last
#define MAX_CANDIDATES 256
#define BOT_RECENT     24                     // a bot doesn't say the same longer line twice in a while
new g_BotRecent[33][BOT_RECENT], g_BotRecentPos[33]

// The director: bots that would say something about the same moment make an offer; one
// of them speaks, now and then a second, almost never a third (silence is the default)
#define MAX_OFFERS    16
#define TASK_DIRECTOR 8290
#define TASK_BLOCK   8295                 // who's in whose way (once a second)
#define TASK_TBAG    8400                 // watching a killer over a bot's body (+ the victim)
#define TASK_TYPEHOLD 8440                // a bot stopped to type: still not in a teammate's way (+ the bot)
#define TASK_GGLEAD  8480                 // Gun Game: someone on the last level
#define TASK_NAV     8481                 // no nav for this map yet: a hint
new g_OfferBot[MAX_OFFERS], g_OfferOther[MAX_OFFERS], g_OfferText[MAX_OFFERS][LANG_LINE], g_OfferBase[MAX_OFFERS][LANG_LINE], g_OfferLang[MAX_OFFERS]
new g_OfferCond[MAX_OFFERS][96], g_OfferSec[MAX_OFFERS][24], bool:g_OfferTeam[MAX_OFFERS], Float:g_OfferDelay[MAX_OFFERS]
new Float:g_OfferBid[MAX_OFFERS], g_OfferCount

// How much this person talks at all (gm_people's talk trait): the silent hardly ever, a
// spammer all the time
Float:talk_factor(id)
{
	if (!g_PeopleLib)
		return 1.0
	static const Float:TALK[] = { 0.12, 0.5, 1.0, 1.6, 2.4 }
	new t = people_get(id, "talk")
	return (t >= 0 && t < sizeof TALK) ? TALK[t] : 1.0
}

// When people talk: dead, in freeze time and at round end (the dead commentate). Alive in
// the middle of a round only for something that matters
Float:phase_factor(id, const section[])
{
	if (!is_user_alive(id) || g_Freeze || g_RoundOver)
		return 1.4
	// deathmatch has no quiet phase: kill and death reactions are the chat; a callout is what
	// one says mid-round
	if (dm_like() || equal(section, "callout", 7))
		return 1.0
	static const BIG[][] = { "clutch", "ace", "teamkilled", "teamkill", "nemesis", "nemesis_won", "rage", "last_alive", "low_hp", "bomb_planted", "defuse_ninja" }
	for (new i = 0; i < sizeof BIG; i++)
		if (equal(section, BIG[i]))
			return 1.0
	return 0.45
}

// No more than 2 / 5 / 12 new bot lines and follow-ups in any 30 seconds (gm_botchat 1 / 2 / 3;
// personality only shortens the gaps, it never lifts this). Answers to a person who spoke to
// a bot still go through
#define CAP_LINES  12
#define CAP_WINDOW 30.0
new Float:g_CapAt[CAP_LINES], g_CapPos

bool:rate_capped(Float:now)
{
	static const CAP[] = { 2, 2, 5, 12 }
	new cap = CAP[clamp(get_pcvar_num(g_pLevel), 0, 3)], n
	for (new i = 0; i < CAP_LINES; i++)
		if (g_CapAt[i] > 0.0 && now - g_CapAt[i] < CAP_WINDOW)
			n++
	return n >= cap
}

// At most three lines a minute from any one bot (five at gm_botchat 3)
#define BOT_LINES 5
new Float:g_BotLineAt[33][BOT_LINES], g_BotLinePos[33]

bool:bot_capped(id, Float:now)
{
	new most = get_pcvar_num(g_pLevel) >= 3 ? BOT_LINES : 3
	for (new i = 0; i < most; i++)
		if (g_BotLineAt[id][i] <= 0.0 || now - g_BotLineAt[id][i] >= 60.0)
			return false
	return true
}

bot_line(id, Float:now)
{
	new most = get_pcvar_num(g_pLevel) >= 3 ? BOT_LINES : 3
	if (g_BotLinePos[id] >= most)
		g_BotLinePos[id] = 0
	g_BotLineAt[id][g_BotLinePos[id]] = now
	g_BotLinePos[id] = (g_BotLinePos[id] + 1) % most
}

cap_count(Float:now)
{
	g_CapAt[g_CapPos] = now
	g_CapPos = (g_CapPos + 1) % CAP_LINES
}

// After a line, who might answer it and from where: the one it's about (a bot), a teammate,
// or anyone. Most lines get no answer; a reply comes quickly or not at all
bool:follow_up(id, other, const section[], bool:team)
{
	static const FROM[][] = { "kill", "kill_headshot", "kill_knife", "kill_nade", "kill_awp", "noscope",
		"death", "death_headshot", "death_knife", "death_nade", "nice_shot", "round_win", "round_lose",
		"greet", "idle", "late_night", "map_end", "teamkilled" }
	static const TO[][] = { "r_kill", "r_kill", "r_kill", "r_kill", "r_kill", "r_kill",
		"r_death", "r_death", "r_death", "r_death", "r_ns_thanks", "r_round", "r_round",
		"r_hi", "r_idle", "r_idle", "r_gg", "r_sorry_tk" }
	// 1 the one it's about, 2 a teammate, 3 anyone
	static const WHO[] = { 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 3, 3, 3, 3, 1 }
	static const Float:ODDS[] = { 0.45, 0.45, 0.6, 0.45, 0.45, 0.45, 0.45, 0.45, 0.55, 0.45, 0.65, 0.5, 0.5, 0.55, 0.5, 0.5, 0.65, 0.75 }
	for (new i = 0; i < sizeof FROM; i++)
	{
		if (!equal(section, FROM[i]))
			continue
		// (gm_botchat 3: a busy pub, most lines get something back; 1: fewer)
		new lv = get_pcvar_num(g_pLevel)
		if (random_float(0.0, 1.0) >= floatmin(ODDS[i] * (lv >= 3 ? 1.5 : lv == 1 ? 0.6 : 1.0), 0.9))
			return false
		new who
		switch (WHO[i])
		{
			case 1: who = (other && is_user_connected(other) && is_user_bot(other) && other != id) ? other : 0
			case 2: who = any_bot_on(get_user_team(id), id)
			default: who = team ? any_bot_on(get_user_team(id), id) : any_bot(id)
		}
		// team chat stays in the team
		if (who && team && get_user_team(who) != get_user_team(id))
			who = 0
		if (who)
			set_task(random_float(0.3, 1.2), "task_follow_up", who, fmt("%d %d %s", id, team, TO[i]), 40)
		return who != 0
	}
	return false
}

public task_follow_up(const data[], who)
{
	new a[8], b[4], sec[24]
	parse(data, a, charsmax(a), b, charsmax(b), sec, charsmax(sec))
	new id = str_to_num(a)
	if (!is_user_connected(who) || !is_user_connected(id))
		return
	// a reply counts toward the cap too (a chain of them could otherwise flood the chat)
	new Float:now = get_gametime()
	if (rate_capped(now))
		return
	cap_count(now)
	// (fmt 9) at gm_botchat 3 the model reacts to the very thing said (run 9's banter), one new exchange
	// every few seconds and not while it's busy; else the written lines ("lol", "true")
	if (equal(sec, "r_banter") && model_on() && model_fmt() >= 9 && get_pcvar_num(g_pLevel) >= 3 && is_user_bot(who) && !g_AiState[who]
		&& now - g_ModelBanterAt > 8.0 && model_busy() == 0)
	{
		g_ModelBanterAt = now
		g_BanterDepth[who] = 1
		g_SecondModel = true
		new bool:ok = answer(who, "r_banter", id, str_to_num(b) == 1, 0.0, true)
		g_SecondModel = false
		if (ok)
			return
	}
	want(who, sec, id, 1.0, -1.0, 1, str_to_num(b) == 1)
}

// ---- voice: people talking on the mic (Loner-Strike's engine tells us; dedicated servers) ----

new g_VoiceCount[33], Float:g_VoiceTotal[33], bool:g_VoiceLongSaid[33], bool:g_VoiceSpamSaid[33]

// gm_voice <index> start|still|stop <seconds> <bytes>
public cmd_voice()
{
	new arg[16]
	read_argv(1, arg, charsmax(arg))
	new id = str_to_num(arg)
	if (id < 1 || id > MaxClients || !is_user_connected(id) || is_user_bot(id) || g_Career || !get_pcvar_num(g_pLevel))
		return PLUGIN_HANDLED
	new what[8]
	read_argv(2, what, charsmax(what))
	read_argv(3, arg, charsmax(arg))
	new Float:secs = str_to_float(arg)
	if (equal(what, "start"))
	{
		g_VoiceLongSaid[id] = false
		// (voice on but not running: gm_extras tells them, once)
		if (callfunc_begin("voice_talked", "gm_extras.amxx") == 1)
		{
			callfunc_push_int(id)
			callfunc_end()
		}
		// (heads turn while they're still talking)
		glance(id, 0, false)
		return PLUGIN_HANDLED
	}
	if (equal(what, "still"))
	{
		// a long one: mic spam, once per go
		if (secs >= 20.0 && !g_VoiceLongSaid[id])
		{
			g_VoiceLongSaid[id] = true
			want(voice_listener(id), "voice_long", id, 0.45)
		}
		return PLUGIN_HANDLED
	}
	// stopped
	g_VoiceCount[id]++
	g_VoiceTotal[id] += secs
	new listener = voice_listener(id)
	if (!listener)
		return PLUGIN_HANDLED
	new Float:died = get_gametime() - g_DiedAt[id]
	if (g_VoiceTotal[id] >= 90.0 && g_VoiceCount[id] >= 6 && !g_VoiceSpamSaid[id])
	{
		g_VoiceSpamSaid[id] = true
		want(listener, "voice_spam", id, 0.5)
	}
	else if (!is_user_alive(id) && died < secs + 4.0 && secs >= 3.0)
		want(listener, "voice_rage", id, 0.3)
	else if (g_VoiceCount[id] == 1 && secs >= 1.5)
		want(listener, "voice_first", id, 0.3)
	else if (secs < 1.5)
		want(listener, "voice_short", id, 0.06)
	else if (!g_VoiceLongSaid[id])
		want(listener, "voice", id, 0.12)
	return PLUGIN_HANDLED
}

// A bot who could hear them: a teammate, unless everyone hears everyone (sv_alltalk)
voice_listener(id)
{
	if (get_cvar_num("sv_alltalk"))
		return any_bot(id)
	return any_bot_on(get_user_team(id), id)
}

// What a person said, for how the bot it's about (or every bot) feels about them
note_feeling(human, bot, const section[])
{
	if (!LibraryExists("gm_people", LibType_Library))
		return
	new kind[12]
	if (equal(section, "r_nice_from_human") || equal(section, "r_ns_thanks"))
		copy(kind, charsmax(kind), "praise")
	else if (equal(section, "r_sorry") || equal(section, "r_np"))
		copy(kind, charsmax(kind), "thanks")
	else if (equal(section, "r_hi") || equal(section, "r_wb") || equal(section, "r_gg") || equal(section, "r_gl"))
		copy(kind, charsmax(kind), "greet")
	else if (equal(section, "r_lol"))
		copy(kind, charsmax(kind), "joke")
	else if (equal(section, "r_noob") || equal(section, "r_ez") || equal(section, "r_trash"))
		copy(kind, charsmax(kind), "insult")
	else if (equal(section, "r_hack") || equal(section, "r_bot") || equal(section, "r_camping"))
		copy(kind, charsmax(kind), "accuse")
	else
		return
	if (bot)
	{
		people_note(bot, human, kind)
		return
	}
	if (equal(kind, "greet"))
		for (new b = 1; b <= MaxClients; b++)
			if (b != human && is_user_connected(b) && is_user_bot(b))
				people_note(b, human, kind)
}

// Inline choices: "{nice|ns|good one} man" says one of them
choose(text[], len)
{
	for (new guard = 0; guard < 8; guard++)
	{
		new open = -1, bar = -1, close = -1
		for (new i = 0; text[i]; i++)
		{
			if (text[i] == '{')
			{
				open = i
				bar = -1
			}
			else if (text[i] == '|' && open >= 0 && bar < 0)
				bar = i
			else if (text[i] == '}' && open >= 0)
			{
				if (bar > 0)
				{
					close = i
					break
				}
				open = -1
			}
		}
		if (close < 0)
			return
		// count the options and pick one
		new n = 1
		for (new i = open + 1; i < close; i++)
			if (text[i] == '|')
				n++
		new want = random(n), k, start = open + 1
		for (new i = open + 1; i <= close; i++)
		{
			if (text[i] == '|' || i == close)
			{
				if (k == want)
				{
					new pick[64], rest[128]
					copy(pick, min(i - start, charsmax(pick)), text[start])
					copy(rest, charsmax(rest), text[close + 1])
					text[open] = 0
					add(text, len, pick)
					add(text, len, rest)
					break
				}
				k++
				start = i + 1
			}
		}
	}
}

// gm_people (optional): traits, archetypes and memory. 1 the condition holds, 0 it doesn't,
// -1 it doesn't know the key
// (gm_people natives: declared at the top)

public plugin_init()
{
	ls_register_dictionaries()
	register_plugin(PLUGIN, VERSION, AUTHOR)
	g_pLevel  = register_cvar("gm_botchat", "3")
	g_pHumans = register_cvar("gm_botchat_humans", "1")
	g_pDeadChat = register_cvar("gm_botchat_deadchat", "-1")
	g_pStop = register_cvar("gm_botchat_stop", "1")
	g_pObey = register_cvar("gm_botchat_obey", "2")
	// bots near someone talking glance at them now and then (0 off)
	g_pGlance = register_cvar("gm_botchat_glance", "1")
	// the bots' language (ls_botlang.inc): auto is the host's; a share of bots from elsewhere and
	// what they speak (any, or a code)
	register_cvar("gm_botlang", "auto")
	g_pBotLangMix = register_cvar("gm_botlang_mix", "0")
	g_pBotLangOther = register_cvar("gm_botlang_other", "en")
	// the languages the trained chat model writes (codes, space separated); a bot answering in
	// another one says its written line instead
	g_pAiLangs = register_cvar("gm_ai_model_langs", "en")
	register_srvcmd("gm_botchat_reload", "cmd_reload")
	// a Career night's Locker room talk (gm_botchat_locker.inc)
	register_srvcmd("gm_locker_show", "cmd_locker_show")
	RegisterHam(Ham_Touch, "weaponbox", "fw_lk_box_touch", 1)
	// Loner-Strike's engine (ReHLDS fork) runs this when a person starts and stops talking
	register_srvcmd("gm_voice", "cmd_voice")
	register_srvcmd("gm_botchat_ask", "cmd_ask")
	register_srvcmd("gm_botchat_filter", "cmd_filter")
	register_srvcmd("gm_botchat_selftest", "cmd_selftest")
	register_srvcmd("gm_botchat_parse", "cmd_parse")
	register_srvcmd("gm_botchat_jail", "cmd_jail")
	register_srvcmd("gm_botchat_names", "cmd_names")
	register_srvcmd("gm_botchat_langs", "cmd_langs")
	register_srvcmd("gm_botchat_lang", "cmd_lang")
	// (testing only, the bot simulation: with 1, a bot can stand in for the person asking)
	g_pAskTest = register_cvar("gm_botchat_test", "0")
	g_pStrict = register_cvar("gm_orders_strict", "-1")
	// the app sets it to "127.0.0.1:port" while its model is ready, "" when not
	g_pAiUrl = get_cvar_pointer("gm_ai_url")
	if (!g_pAiUrl)
		g_pAiUrl = register_cvar("gm_ai_url", "")
	// the trained chat model's llama-server, "127.0.0.1:port" ("" off, the default); how long
	// to wait for a line before the written one is said (the shortest wait: the plugin times the
	// model's answers and waits their p90 + 0.5 s, up to gm_ai_model_wait_max; a max at or below
	// gm_ai_model_wait waits that exactly); 1 logs every exchange (botchat_ai.log)
	g_pAiModel = register_cvar("gm_ai_model", "")
	// the order model (ls-intent): where it is ("127.0.0.1:port", set by the app; "" is off), and how
	// long a line waits for it
	g_pOrders = register_cvar("gm_orders_model", "")
	g_pOrdersWait = register_cvar("gm_orders_wait", "1.0")
	g_pOrdersVeto = register_cvar("gm_orders_veto", "0.95")
	g_pAiModelWait = register_cvar("gm_ai_model_wait", "3.5")
	g_pAiModelWaitMax = register_cvar("gm_ai_model_wait_max", "6.0")
	g_pAiModelLog = register_cvar("gm_ai_model_log", "0")
	// the prompt layout: 10 (run 12b: fmt 9 with " · lang en" on English cards too), 9 (run 9-11: the
	// bot's made-up life and quirk on its card, [map] facts), 8 (run 8: the same facts, the static part first so it stays cached and
	// only the short rest is read per ask; the score from the bot's own side), 7 (run 7: hp, armor,
	// what it's doing, the [team] and [can] lines, and the model may pick an order) or 6 (the run
	// 6 model's layout, no orders)
	g_pAiModelFmt = register_cvar("gm_ai_model_fmt", "8")
	// an order the model writes counts only when it was that sure of it (the chance of "<" times
	// the chance of the order's name; run 7b eval: 0.7 keeps 24 of 32 odd-worded orders and 4 of
	// 190 false ones); 0 takes every listed order
	g_pAiOrderP = register_cvar("gm_ai_model_order_p", "0.7")
	// (fmt 8) chat lines shown when the bot is named and could take an order: 1 = only that line
	// (what run 7b needed), up to 4 (run 8 was taught orders inside a busy chat)
	g_pAiOrderChat = register_cvar("gm_ai_model_order_chat", "4")
	g_pAiChatOrders = register_cvar("gm_ai_model_orders", "0")
	g_pAiModelSad = register_cvar("gm_ai_model_sad", "1")
	g_pAiPostP = register_cvar("gm_ai_model_post_p", "0")
	g_pAiSlots = register_cvar("gm_ai_model_slots", "2")
	// seconds from one prompt warm-up to the next; a small Linux box sharing its cores with game
	// servers gets 4 (chatty.cfg, smartchat/linux.rs)
	g_pAiWarmGap = register_cvar("gm_ai_model_warm_gap", "1.0")
	set_task(2.0, "task_last_gun", 0, "", 0, "b")
	set_task(1.0, "task_model_warm", 0, "", 0, "b")

	g_pGhost = register_cvar("gm_botchat_ghost", "0")
	set_task(3.0, "task_ghost", 0, "", 0, "b")
	register_event("DeathMsg", "ev_death", "a")
	register_event("SendAudio", "ev_twin", "a", "2&%!MRAD_terwin")
	register_event("SendAudio", "ev_ctwin", "a", "2&%!MRAD_ctwin")
	register_event("SendAudio", "ev_draw", "a", "2&%!MRAD_rounddraw")
	// a teammate's flash: who threw it (the grenade gets its model), who it blinded
	register_forward(FM_SetModel, "fw_setmodel", 1)
	register_event("ScreenFade", "ev_fade", "be", "4=255", "5=255", "6=255", "7>199")
	// who sees whom, who stands still, who bunnyhops (once a second)
	set_task(1.0, "task_watch", TASK_WATCH, _, _, "b")
	set_task(30.0, "task_dead_talk", TASK_DEADTALK, _, _, "b")
	register_event("HLTV", "ev_newround", "a", "1=0", "2=0")
	set_task(40.0, "task_idle_chatter")
	set_task(1.0, "task_blocked", TASK_BLOCK, _, _, "b")
	set_task(1.0, "task_order_watch", TASK_ORDERWATCH, _, _, "b")
	register_event("30", "ev_intermission", "a")
	register_logevent("ev_planted", 3, "2=Planted_The_Bomb")
	register_logevent("ev_defused", 3, "2=Defused_The_Bomb")
	// who is defusing or planting right now (a death in the middle of it says so)
	register_logevent("ev_defuse_begin", 3, "2=Begin_Bomb_Defuse_Without_Kit")
	register_logevent("ev_defuse_begin", 3, "2=Begin_Bomb_Defuse_With_Kit")
	RegisterHam(Ham_Weapon_PrimaryAttack, "weapon_c4", "fw_c4_attack", 1)
	// (the bomb handed to a person: no bot takes it back off the floor)
	RegisterHam(Ham_Touch, "weaponbox", "fw_box_touch")
	// a bot's shots, for a spray that hit nothing ("wtf my aim")
	static const GUNS[][] = { "weapon_ak47", "weapon_m4a1", "weapon_famas", "weapon_galil", "weapon_aug", "weapon_sg552",
		"weapon_mp5navy", "weapon_p90", "weapon_ump45", "weapon_mac10", "weapon_tmp", "weapon_m249", "weapon_glock18",
		"weapon_usp", "weapon_p228", "weapon_fiveseven", "weapon_elite", "weapon_deagle", "weapon_m3", "weapon_xm1014" }
	for (new i = 0; i < sizeof GUNS; i++)
		RegisterHam(Ham_Weapon_PrimaryAttack, GUNS[i], "fw_shot", 1)
	RegisterHamPlayer(Ham_TakeDamage, "fw_ff_post", 1)
	register_logevent("ev_bomb_dropped", 3, "2=Dropped_The_Bomb")
	register_logevent("ev_bomb_got", 3, "2=Got_The_Bomb")
	register_logevent("ev_bomb_got", 3, "2=Spawned_With_The_Bomb")
	// where people are (the place names on the radar, from the map's nav file), the score,
	// who's fighting
	if (get_user_msgid("Location"))
		register_event("Location", "ev_location", "ab")
	register_event("TeamScore", "ev_teamscore", "a")
	register_event("Damage", "ev_damage", "b", "2!0")
	register_clcmd("say", "cmd_say")
	register_message(get_user_msgid("TextMsg"), "msg_radio")
	register_clcmd("say_team", "cmd_say_team")

	register_logevent("ev_round_live", 2, "1=Round_Start")
	// bot friends: now and then one says something to you, or to another friend
	set_task(20.0, "task_friend_banter", TASK_FRIENDS, _, _, "b")

	get_configsdir(g_CfgDir, charsmax(g_CfgDir))
	g_Sections = TrieCreate()
	g_LineAt = TrieCreate()
	g_LineOnce = TrieCreate()
	g_Flags = TrieCreate()
	g_PlaceAt = TrieCreate()
	g_PlaceWord = TrieCreate()
	places_load()
	set_task(3.0, "task_places_sites")
	register_srvcmd("gm_botchat_places", "cmd_places")
	register_srvcmd("gm_memory_hi", "cmd_memory_hi")
	load_lines()
}

new Float:g_RoundLiveAt      // freeze time ended then (everyone's still in spawn just after)

public task_rules_round()
{
	rules_round()
}

public ev_round_live()
{
	g_Freeze = false
	g_GameStamp++
	g_RoundLiveAt = get_gametime()
	start_waiting_requests()
	rules_round()
	favors_round()
	friend_shadow_round()
	locker_round_live()
}

new Float:g_DefuseAt[33], Float:g_PlantAt[33]

public ev_defuse_begin()
{
	new id = get_loguser_index()
	if (id)
		g_DefuseAt[id] = get_gametime()
}

// the C4's trigger held: planting (the game calls this every frame while it's held)
public fw_c4_attack(ent)
{
	new id = get_ent_data_entity(ent, "CBasePlayerItem", "m_pPlayer")
	if (1 <= id <= MaxClients)
		g_PlantAt[id] = get_gametime()
}

// How a kill happened, for what's said about it: through a wall (the killer couldn't see the
// one it killed: something solid in the way of both the middle of the body and a little
// above it; glass and other things that break don't count, a kill through a window isn't a
// wallbang), the victim in the middle of defusing (most of the way through, or not) or
// planting, or reloading
enum { HOW_PLAIN, HOW_WALL, HOW_DEFUSE, HOW_DEFUSE_CLOSE, HOW_PLANT, HOW_RELOAD }

// What a trace stopped at counts as a wall: the world, or a solid entity (a door) that isn't
// glass or something breakable
bool:wall_hit(tr)
{
	new Float:fr
	get_tr2(tr, TR_flFraction, fr)
	if (fr >= 1.0)
		return false
	new hit = get_tr2(tr, TR_pHit)
	if (hit <= 0 || !pev_valid(hit))
		return true
	new cls[32]
	pev(hit, pev_classname, cls, charsmax(cls))
	return contain(cls, "breakable") == -1 && pev(hit, pev_rendermode) == kRenderNormal
}

how_killed(killer, victim, const weapon[])
{
	new Float:now = get_gametime()
	if (now - g_DefuseAt[victim] < 10.5 && (pev(victim, pev_button) & IN_USE) && g_BombPlanted)
	{
		// how far along: 5 s with a kit, 10 without
		new Float:takes = cs_get_user_defuse(victim) ? 5.0 : 10.0
		return (now - g_DefuseAt[victim]) / takes >= 0.6 ? HOW_DEFUSE_CLOSE : HOW_DEFUSE
	}
	if (now - g_PlantAt[victim] < 0.4)
		return HOW_PLANT
	if (!equal(weapon, "knife") && !equal(weapon, "grenade") && is_user_alive(killer))
	{
		new Float:from[3], Float:ofs[3], Float:to[3]
		pev(killer, pev_origin, from)
		pev(killer, pev_view_ofs, ofs)
		from[2] += ofs[2]
		pev(victim, pev_origin, to)
		new tr = create_tr2()
		engfunc(EngFunc_TraceLine, from, to, IGNORE_MONSTERS, killer, tr)
		new bool:w1 = wall_hit(tr)
		to[2] += 20.0
		engfunc(EngFunc_TraceLine, from, to, IGNORE_MONSTERS, killer, tr)
		new bool:w2 = wall_hit(tr)
		free_tr2(tr)
		if (w1 && w2)
			return HOW_WALL
	}
	new gun = get_ent_data_entity(victim, "CBasePlayer", "m_pActiveItem")
	if (gun > 0 && pev_valid(gun) && get_ent_data(gun, "CBasePlayerWeapon", "m_fInReload"))
		return HOW_RELOAD
	return HOW_PLAIN
}

public plugin_natives()
{
	register_library("gm_botchat")
	register_native("botchat_persona", "n_persona")
	register_native("botchat_say", "n_say")
	register_native("botchat_say_now", "n_say_now")
	register_native("botchat_say_about", "n_say_about")
	register_native("botchat_left", "n_left")
	// still loads without gm_community, and without the sockets module
	set_native_filter("native_filter")
	set_module_filter("module_filter")
}

public module_filter(const library[], LibType:type)
{
	return (equal(library, "sockets") || equal(library, "regex")) ? PLUGIN_HANDLED : PLUGIN_CONTINUE
}

public native_filter(const name[], index, trap)
{
	// (an older gm_botfun or gm_humanbots: those two aren't there, so they're never called)
	if (!trap && equal(name, "bf_ask_drop"))
		g_NoDropNative = true
	if (!trap && equal(name, "bf_drop_coming"))
		g_NoDropComing = true
	if (!trap && equal(name, "hb_spray"))
		g_NoSprayNative = true
	if (!trap && equal(name, "people_name"))
		g_NoPeopleName = true
	if (!trap && (equal(name, "people_is_friend") || equal(name, "people_you") || equal(name, "people_friends_you")))
		g_NoFriends = true
	if (!trap && (equal(name, "people_moment", 13) || equal(name, "people_nickname") || equal(name, "people_memory_text")))
		g_NoMoments = true
	if (!trap && equal(name, "hb_release"))
		g_NoReleaseNative = true
	if (!trap && equal(name, "botvoice_plan"))
		g_NoVoicePlan = true
	if (!trap && equal(name, "bf_danger"))
		g_NoDangerNative = true
	if (!trap && equal(name, "hb_bot_target"))
		g_NoTargetNative = true
	if (!trap && equal(name, "hb_bot_afk"))
		g_NoAfkNative = true
	if (!trap && equal(name, "hb_bot_hacker"))
		g_NoHackerNative = true
	if (!trap && (equal(name, "people_", 7) || equal(name, "botvoice_", 9) || equal(name, "hb_", 3) || equal(name, "bf_", 3) || equal(name, "pb_", 3)))
		return PLUGIN_HANDLED
	// (an older gm_community without the voice filter: voice goes unfiltered there)
	if (!trap && equal(name, "gm_voice_blocked"))
	{
		g_NoVoiceBlocked = true
		return PLUGIN_HANDLED
	}
	return (!trap && (equal(name, "gm_chat_blocked") || equal(name, "socket_", 7) || equal(name, "regex_", 6))) ? PLUGIN_HANDLED : PLUGIN_CONTINUE
}

// botchat_persona(id): the bot's personality letter (0 for people)
public n_persona(plugin, params)
{
	new id = get_param(1)
	return (id >= 1 && id <= MaxClients && is_user_bot(id)) ? PERSONAS[g_Persona[id]] : 0
}

// botchat_say(id, const section[], other, Float:chance): a line from `section`, maybe
public n_say(plugin, params)
{
	new id = get_param(1), section[32]
	if (id < 1 || id > MaxClients || !is_user_connected(id) || !is_user_bot(id))
		return 0
	get_string(2, section, charsmax(section))
	strtolower(section)
	new Float:chance = get_param_f(4)
	if (equal(section, "leave"))
	{
		// remembered, so it can come back later
		new name[32]
		bare_of(id, name, charsmax(name))
		TrieSetCell(g_Left, name, floatround(get_gametime()))
		// about half say bye (fewer at a low gm_personality); the rest just go
		new text[LANG_LINE]
		if (get_pcvar_num(g_pLevel) && !g_Career && random_float(0.0, 100.0) <= 15.0 + 30.0 * floatmin(personality(), 1.5)
			&& pick_line(id, "leave", text, charsmax(text), true))
			queue(id, 0, text, MAX_CHAIN, false, random_float(0.3, 1.2))
		return 1
	}
	want(id, section, get_param(3), chance)
	return 1
}

// botchat_left(id): this bot is leaving (gm_pubserver making room: it says its own bye),
// remembered so it can come back later ("wb")
public n_left(plugin, params)
{
	new id = get_param(1)
	if (id < 1 || id > MaxClients || !is_user_connected(id) || !is_user_bot(id))
		return 0
	new name[32]
	bare_of(id, name, charsmax(name))
	TrieSetCell(g_Left, name, floatround(get_gametime()))
	return 1
}

// botchat_say_now(id, const section[], other, bool:team): a line from `section`, typed now
// (no waiting its turn, no chattiness roll); true if it's on its way. For things that
// happen because it was said (gm_botfun: "drop pls")
public n_say_now(plugin, params)
{
	new id = get_param(1), section[32]
	if (id < 1 || id > MaxClients || !is_user_connected(id) || !is_user_bot(id) || g_Career || !get_pcvar_num(g_pLevel) || bot_afk(id))
		return 0
	get_string(2, section, charsmax(section))
	strtolower(section)
	new other = get_param(3), text[LANG_LINE]
	g_CtxOther = other
	new bool:ok = pick_line(id, section, text, charsmax(text))
	g_CtxOther = 0
	if (!ok)
		return 0
	queue(id, other, text, MAX_CHAIN - 1, get_param(4) != 0, -1.0, section, true)
	return 1
}

// botchat_say_about(id, const section[], other, const thing[], Float:delay): a line from
// `section` about `thing` (its {site}: a map, a mode), `delay` seconds from now plus typing;
// true if it's on its way (gm_pubserver: "ok dust2" when someone asks for dust2 in a vote)
public n_say_about(plugin, params)
{
	new id = get_param(1), section[32]
	if (id < 1 || id > MaxClients || !is_user_connected(id) || !is_user_bot(id) || g_Career || !get_pcvar_num(g_pLevel) || bot_afk(id)
		|| g_AiState[id])
		return 0
	get_string(2, section, charsmax(section))
	strtolower(section)
	new other = get_param(3), text[LANG_LINE]
	get_string(4, g_CtxSite, charsmax(g_CtxSite))
	g_CtxOther = other
	new bool:ok = pick_line(id, section, text, charsmax(text), true)
	g_CtxOther = 0
	g_CtxSite[0] = 0
	if (!ok)
		return 0
	queue(id, other, text, 1, false, get_param_f(5) + typing_time(text, 1.2, 3.0), section, true)
	return 1
}

public plugin_cfg()
{
	// the brain's events (a find in hide and seek, a race's finish, a duel's hits, a stunt's end)
	if (cvar_exists("ls_bot_ev"))
		set_task(0.2, "task_events", TASK_EVENTS, _, _, "b")
	personality_cvar()
	ai_init()
	// (a Linux server with the trained model: the app writes where its llama-server is and how many
	// slots it has to data/gamemodes/chatty.cfg; gm_ai_model "" there when it's turned off)
	new ccfg[128], ocfg[128]
	get_datadir(ccfg, charsmax(ccfg))
	copy(ocfg, charsmax(ocfg), ccfg)
	add(ccfg, charsmax(ccfg), "/gamemodes/chatty.cfg")
	if (file_exists(ccfg))
		server_cmd("exec ^"%s^"", ccfg)
	// (the order model's, the same way)
	add(ocfg, charsmax(ocfg), "/gamemodes/orders-model.cfg")
	if (file_exists(ocfg))
		server_cmd("exec ^"%s^"", ocfg)
	for (new i = 0; i < sizeof g_ThemeAt; i++)
		g_ThemeAt[i] = -10000.0
	g_Vault = nvault_open("gm_botmemory")
	g_Left = TrieCreate()
	g_LastMap = TrieCreate()
	load_lastmap()
	g_HumanBots = bool:LibraryExists("gm_humanbots", LibType_Library)
	g_BotFun = bool:LibraryExists("gm_botfun", LibType_Library)
	g_Fork = get_cvar_pointer("bot_ls_routes") != 0
	// the mode: matches talk less; nobody stops to type where a plugin steers the bots
	new mode[32], path[128]
	get_datadir(path, charsmax(path))
	new f = fopen(fmt("%s/gamemodes/current.txt", path), "rt")
	if (f)
	{
		fgets(f, mode, charsmax(mode))
		trim(mode)
		fclose(f)
	}
	copy(g_ModeId, charsmax(g_ModeId), mode)
	g_DmMode = equal(mode, "csdm", 4) || equal(mode, "gungame", 7)
	g_PeopleLib = bool:LibraryExists("gm_people", LibType_Library)
	g_BuyMode = !mode[0] || equal(mode, "classic") || equal(mode, "match") || equal(mode, "war3") || equal(mode, "shero")
	find_spots()
	// (a Career night: what was said in the Locker room, gm_botchat_locker.inc)
	locker_load()
	g_MatchMode = bool:equal(mode, "match")
	g_GunGame = bool:equal(mode, "gungame", 7)
	if (g_GunGame)
		set_task(4.0, "task_gg_lead", TASK_GGLEAD, _, _, "b")
	// a map the bots haven't learned yet: they wander while they do; say so once
	new map[32]
	get_mapname(map, charsmax(map))
	if (!file_exists(fmt("maps/%s.nav", map), true))
		set_task(20.0, "task_nav_hint", TASK_NAV)
	g_ClassicMode = bool:equal(mode, "classic")
	static const STEERED[][] = { "hns", "deathrun", "kreedz", "surf", "soccerjam", "zombie", "zp5", "ze", "basebuilder", "race", "deathrace", "jailbreak" }
	for (new i = 0; i < sizeof STEERED; i++)
		if (equal(mode, STEERED[i]))
			g_SteeredMode = true
	g_JailMode = bool:equal(mode, "jailbreak")
	// Tour of Duty missions keep their designed bots
	new pass[64], team[8]
	get_cvar_string("sv_password", pass, charsmax(pass))
	get_cvar_string("humans_join_team", team, charsmax(team))
	g_Career = pass[0] && (equali(team, "CT") || equali(team, "T"))
}

// ---- what people write in other languages (configs/gamemodes/orders/<lang>.ini) ----------
// Each file maps what players type in that language to the English the rest of this plugin reads:
//   folg mir = follow me
//   去b = go b
//   на # минут = for # minutes      (# is a number: 2, 30, 1:30)
// and a [words] section lists words typical of the language (they only tell languages apart).
// A line is lowercased (UTF-8: Latin with accents, Polish, Latvian, Turkish, Cyrillic); for the
// Latin-script languages the marks come off too (on both sides: "nāc līdzi" is "nac lidzi"). Then
// the language it's in is worked out (detect_lang: its letters, the phrases and words each table
// finds, else what the person wrote lately or their game's language) and that language's
// phrases are put in English, the longest first; English already put in isn't read again.
// Phrases are whole words (a Latin or Cyrillic phrase isn't matched inside a longer word); Chinese
// has no spaces, so a Chinese phrase matches anywhere. Bytes of one character are never split.
// Add a language by adding a file (its name is the language's code, ls_botlang.inc);
// gm_botchat_reload re-reads them.

#define ORDER_LEN 112
#define ORD_SHORT 20
#define ORD_LONG  72
#define ORD_ENG   48
// a phrase while the tables load: the phrase, then its byte length and its English (g_OrdEng)
#define OE_LEN  ORD_LONG
#define OE_ENG  (ORD_LONG + 1)
#define OE_SIZE (ORD_LONG + 2)
new Array:g_Ord[LS_LANGS], Array:g_OrdWords[LS_LANGS]
// (at most this many phrases in one language's table)
#define ORDER_MAX 16384
// a language whose distress lines are really caught (lang_guard): only those may go to the model
new bool:g_LangGuard[LS_LANGS], g_LangGuardN[LS_LANGS], bool:g_LangGuardDone[LS_LANGS]
#define LANG_GUARD_MIN 8
// the same phrases, sorted, kept small (38 tables, some of thousands of phrases): a phrase of up to
// ORD_SHORT bytes in g_OrdShort, a longer one in g_OrdLong, and its English once in g_OrdEng (the
// tables share a few thousand English phrases); g_OrdKey has, for each phrase in order, its first
// two bytes as a key into a line's byte pairs (PAIR_KEYS: always looked at, so the 38 tables
// aren't all searched for every line), which array it's in and where, and g_OrdTo its English's index
new Array:g_OrdShort[LS_LANGS], Array:g_OrdLong[LS_LANGS], Array:g_OrdTo[LS_LANGS], Array:g_OrdKey[LS_LANGS]
new Array:g_OrdEng, Trie:g_OrdEngAt
#define PAIR_KEYS 4096
// (an entry of g_OrdKey: key in bits 0-12, long in bit 13, the index from bit 14)
ord_count(l)
{
	return g_OrdKey[l] == Invalid_Array ? 0 : ArraySize(g_OrdKey[l])
}
ord_key(l, i)
{
	new k = ArrayGetCell(g_OrdKey[l], i) & 0x1FFF
	return k == PAIR_KEYS ? -1 : k
}
ord_from(l, i, from[], len)
{
	new e = ArrayGetCell(g_OrdKey[l], i)
	ArrayGetString((e & 0x2000) ? g_OrdLong[l] : g_OrdShort[l], e >>> 14, from, len)
}
ord_to(l, i, to[], len)
{
	ArrayGetString(g_OrdEng, ArrayGetCell(g_OrdTo[l], i), to, len)
}
pair_key(a, b)
{
	return ((a & 0xFF) * 131 + (b & 0xFF)) & (PAIR_KEYS - 1)
}

// The byte pairs in a line, for pair_key
line_pairs(const msg[], bool:pairs[PAIR_KEYS])
{
	for (new i = 0; i < PAIR_KEYS; i++)
		pairs[i] = false
	for (new i = 0; msg[i] && msg[i + 1]; i++)
		pairs[pair_key(msg[i], msg[i + 1])] = true
}

// The languages read without their marks (Latin letters, and Greek's accents): all but English,
// the Cyrillic ones (ru uk bg kk mn be), Chinese, Japanese and Korean
bool:lang_latin(l)
{
	return l > 0 && l != 6 && l != 8 && l != 9 && l != 11 && l != 21 && l != 26 && l != 32 && l < 35
}

orders_load()
{
	for (new l = 0; l < LS_LANGS; l++)
	{
		if (g_Ord[l] == Invalid_Array)
		{
			g_Ord[l] = ArrayCreate(OE_SIZE)
			g_OrdWords[l] = ArrayCreate(32)
		}
		ArrayClear(g_Ord[l])
		ArrayClear(g_OrdWords[l])
	}
	if (g_OrdEng == Invalid_Array)
	{
		g_OrdEng = ArrayCreate(ORD_ENG)
		g_OrdEngAt = TrieCreate()
	}
	ArrayClear(g_OrdEng)
	TrieClear(g_OrdEngAt)
	new dir[160], file[64]
	formatex(dir, charsmax(dir), "%s/gamemodes/orders", g_CfgDir)
	new h = open_dir(dir, file, charsmax(file))
	if (!h)
		return
	do
	{
		new n = strlen(file)
		if (n > 4 && equali(file[n - 4], ".ini"))
		{
			new code[16]
			copy(code, min(n - 4, charsmax(code)), file)
			new l = ls_lang_index(code)
			if (l >= 0)
				orders_load_from(fmt("%s/%s", dir, file), l)
		}
	}
	while (next_file(h, file, charsmax(file)))
	close_dir(h)
	// longest first, so "go b slow" wins over "go b" (counted out by length: a sort with a
	// callback is slow on tables of thousands)
	new from[ORDER_LEN]
	static order[ORDER_MAX], at_len[ORD_LONG + 1]
	for (new l = 0; l < LS_LANGS; l++)
	{
		new n = min(ArraySize(g_Ord[l]), ORDER_MAX)
		for (new k = 0; k <= ORD_LONG; k++)
			at_len[k] = 0
		for (new i = 0; i < n; i++)
			at_len[ArrayGetCell(g_Ord[l], i, OE_LEN)]++
		for (new k = ORD_LONG, pos = 0; k >= 0; k--)
		{
			new c = at_len[k]
			at_len[k] = pos
			pos += c
		}
		for (new i = 0; i < n; i++)
			order[at_len[ArrayGetCell(g_Ord[l], i, OE_LEN)]++] = i
		if (g_OrdKey[l] == Invalid_Array)
		{
			g_OrdShort[l] = ArrayCreate(ORD_SHORT + 1)
			g_OrdLong[l] = ArrayCreate(ORD_LONG)
			g_OrdTo[l] = ArrayCreate()
			g_OrdKey[l] = ArrayCreate()
		}
		ArrayClear(g_OrdShort[l])
		ArrayClear(g_OrdLong[l])
		ArrayClear(g_OrdTo[l])
		ArrayClear(g_OrdKey[l])
		for (new k = 0; k < n; k++)
		{
			new i = order[k]
			ArrayGetString(g_Ord[l], i, from, ORD_LONG - 1)
			ArrayPushCell(g_OrdTo[l], ArrayGetCell(g_Ord[l], i, OE_ENG))
			new bool:long = strlen(from) > ORD_SHORT
			new idx = ArrayPushString(long ? g_OrdLong[l] : g_OrdShort[l], from)
			new key = (from[0] == '#' || !from[1] || from[1] == '#') ? PAIR_KEYS : pair_key(from[0], from[1])
			ArrayPushCell(g_OrdKey[l], key | (long ? 0x2000 : 0) | (idx << 14))
		}
		ArrayClear(g_Ord[l])
	}
	lang_guard()
}

// The safety checks (distress, self-harm, banned words) read English. A line in another language
// reaches them through its order table, so the model may answer in that language only when the
// table really does that: each of its own distress phrases ("me quiero morir = want to die") is
// read the way a heard line is (language, translation, normalize) and must come out as distress.
// LANG_GUARD_MIN or more that work, or the language keeps its written lines (ai_lang_ok).
lang_guard()
{
	// (worked out when a language is first asked about, lang_guard_ok: reading a table's distress
	// phrases means a language check against all the tables for each, too slow for every map start)
	for (new l = 0; l < LS_LANGS; l++)
	{
		g_LangGuardDone[l] = l == 0
		g_LangGuard[l] = l == 0
		g_LangGuardN[l] = 0
	}
}

bool:lang_guard_ok(l)
{
	if (l < 0 || l >= LS_LANGS)
		return false
	if (g_LangGuardDone[l])
		return g_LangGuard[l]
	g_LangGuardDone[l] = true
	if (g_OrdKey[l] == Invalid_Array)
		return false
	new from[ORDER_LEN], to[ORDER_LEN], m[192], tried
	for (new i = 0; i < ord_count(l) && g_LangGuardN[l] < LANG_GUARD_MIN; i++)
	{
		ord_to(l, i, to, charsmax(to))
		if (!distress_line(to))
			continue
		ord_from(l, i, from, charsmax(from))
		copy(m, charsmax(m), from)
		tried++
		if (understand(0, m, charsmax(m)) != l)
			continue
		normalize(m)
		if (distress_line(m))
			g_LangGuardN[l]++
	}
	g_LangGuard[l] = g_LangGuardN[l] >= LANG_GUARD_MIN
	if (!g_LangGuard[l] && tried)
		log_amx("[botchat] %s: only %d of %d distress phrases are caught, so the model isn't used in it", LS_LANG_DIR[l], g_LangGuardN[l], tried)
	return g_LangGuard[l]
}


orders_load_from(const path[], l)
{
	new f = fopen(path, "rt")
	if (!f)
		return
	new line[256], from[ORDER_LEN], to[ORDER_LEN], bool:words
	while (!feof(f))
	{
		fgets(f, line, charsmax(line))
		trim(line)
		// (a UTF-8 BOM at the start of the file)
		if ((line[0] & 0xFF) == 0xEF && (line[1] & 0xFF) == 0xBB && (line[2] & 0xFF) == 0xBF)
			copy(line, charsmax(line), line[3])
		if (!line[0] || line[0] == ';' || (line[0] == '#' && contain(line, " = ") < 0))
			continue
		if (line[0] == '[')
		{
			words = bool:equali(line, "[words]")
			continue
		}
		if (words)
		{
			utf8_lower(line, charsmax(line))
			if (lang_latin(l))
				utf8_fold(line, charsmax(line))
			if (line[0] && strlen(line) < 32)
				ArrayPushString(g_OrdWords[l], line)
			continue
		}
		new eq = contain(line, " = ")
		if (eq <= 0)
			continue
		line[eq] = 0
		copy(from, charsmax(from), line)
		copy(to, charsmax(to), line[eq + 3])
		trim(from)
		trim(to)
		utf8_lower(from, charsmax(from))
		if (lang_latin(l))
			utf8_fold(from, charsmax(from))
		if (!from[0] || !to[0])
			continue
		from[ORD_LONG - 1] = 0
		to[ORD_ENG - 1] = 0
		new at
		if (!TrieGetCell(g_OrdEngAt, to, at))
		{
			at = ArrayPushString(g_OrdEng, to)
			TrieSetCell(g_OrdEngAt, to, at)
		}
		new idx = ArrayPushString(g_Ord[l], from)
		ArraySetCell(g_Ord[l], idx, strlen(from), OE_LEN)
		ArraySetCell(g_Ord[l], idx, at, OE_ENG)
	}
	fclose(f)
}

// `from` (a phrase, # a number) at msg[at]: its length there and the number, or 0
order_match_at(const msg[], at, const from[], num[], nlen)
{
	new i = at, j = 0
	num[0] = 0
	while (from[j])
	{
		if (from[j] == '#')
		{
			new k, start = i
			while (isdigit(msg[i]) || (msg[i] == ':' && i > start && isdigit(msg[i + 1])))
			{
				if (k < nlen)
					num[k++] = msg[i]
				i++
			}
			num[k] = 0
			if (i == start)
				return 0
			j++
			continue
		}
		if (msg[i] != from[j])
			return 0
		i++
		j++
	}
	return i - at
}

// Where `from` next is in msg from `pos` as a whole word (Chinese: anywhere), not in English put
// in already; -1 none. mlen: how long it is there, num: the # it read
order_find(const msg[], pos, const from[], const bool:prot[], &mlen, num[], nlen)
{
	new fl = strlen(from)
	new bool:cjk_start = (from[0] & 0xFF) >= 0xE0
	new lastlead = fl - 1
	while (lastlead > 0 && (from[lastlead] & 0xC0) == 0x80)
		lastlead--
	new bool:cjk_end = (from[lastlead] & 0xFF) >= 0xE0
	new hash = contain(from, "#")
	new ml = strlen(msg)
	for (new s = pos; s < ml; s++)
	{
		if (hash < 0)
		{
			new at = contain(msg[s], from)
			if (at < 0)
				return -1
			s += at
			mlen = fl
			num[0] = 0
		}
		else
		{
			mlen = order_match_at(msg, s, from, num, nlen)
			if (!mlen)
				continue
		}
		new eend = s + mlen
		if ((msg[s] & 0xC0) == 0x80 || (!cjk_start && order_wordy(msg, s - 1)) || (!cjk_end && order_wordy(msg, eend)))
			continue
		new bool:taken
		for (new k = s; k < eend; k++)
			if (prot[k])
				taken = true
		if (!taken)
			return s
	}
	return -1
}

// How much of a line looks like language l: its phrases and words found (by length)
lang_hits(const msg[], l, const bool:pairs[PAIR_KEYS])
{
	new score, from[ORDER_LEN], num[8], mlen
	static bool:none[256]
	if (g_OrdKey[l] == Invalid_Array)
		return 0
	// (Chinese, Japanese and Korean phrases can't be in a line without a three-byte letter)
	if (l == 9 || l >= 35)
	{
		new bool:wide
		for (new i = 0; msg[i] && !wide; i++)
			if ((msg[i] & 0xFF) >= 0xE0)
				wide = true
		if (!wide)
			return 0
	}
	new n = ord_count(l), to[ORDER_LEN]
	for (new i = 0; i < n; i++)
	{
		new key = ord_key(l, i)
		if (key >= 0 && !pairs[key])
			continue
		ord_from(l, i, from, charsmax(from))
		// (the quick test first; a phrase with a number only translates, it doesn't tell)
		if (contain(msg, from) < 0)
			continue
		// (a word of one or two letters says little: "a", "б", "to", "da"; nor does English kept as
		// it is)
		if (utf8_chars(from) < 3 && (from[0] & 0xFF) < 0xE0)
			continue
		ord_to(l, i, to, charsmax(to))
		if (equal(from, to) || word_in(to, from))
			continue
		if (order_find(msg, 0, from, none, mlen, num, charsmax(num)) >= 0)
			score += utf8_chars(from)
	}
	new w[32]
	n = ArraySize(g_OrdWords[l])
	for (new i = 0; i < n; i++)
	{
		ArrayGetString(g_OrdWords[l], i, w, charsmax(w))
		if (order_find(msg, 0, w, none, mlen, num, charsmax(num)) >= 0)
			score += 3 + utf8_chars(w)
	}
	return score
}

// (common English, less the words another language's table or [words] has on their own, and the ones
// every language's players type: ok, lol, gg, awp, bomb...)
new const EN_WORDS[][] = {
	"the", "it", "will", "love", "live", "laugh", "wild", "blind", "you", "your", "youre", "its", "and", "what", "whats",
	"where", "wheres", "which", "this", "that", "thats",
	"with", "have", "has", "had", "they", "them", "there", "their", "theyre", "would", "could", "should", "been", "ever",
	"about", "from", "because", "when", "who", "whos", "how", "why", "our", "of", "did", "does", "just", "really",
	"think", "know", "want", "dont", "cant", "wont", "didnt", "doesnt", "isnt", "gonna", "wanna", "gotta", "night", "am",
	"are", "were", "being", "get", "got", "getting", "going", "went", "gone", "came", "make", "made", "take",
	"took", "give", "gave", "see", "saw", "seen", "look", "looking", "said", "say", "says", "tell", "told", "feel",
	"felt", "need", "needs", "keep", "kept", "let", "lets", "put", "try", "trying", "use", "used", "find", "found",
	"all", "any", "some", "every", "each", "other", "another", "more", "most", "much", "many", "few", "lot", "lots",
	"very", "too", "also", "only", "even", "again", "already", "always", "never", "maybe", "sure", "yeah", "yes", "yep",
	"nope", "well", "like", "right", "left", "back", "up", "down", "out", "off", "into", "onto", "through", "after",
	"before", "while", "until", "since", "than", "then", "now", "today", "tonight", "tomorrow", "yesterday", "here",
	"something", "nothing", "anything", "everything", "someone", "anyone", "everyone", "nobody", "somebody", "anybody",
	"everybody", "thing", "things", "stuff", "time", "times", "day", "days", "week", "year", "way", "guy", "guys",
	"dude", "boys", "team", "round", "rounds", "game", "games", "map", "maps", "good", "nice", "great", "better",
	"worse", "worst", "cool", "fine", "pretty", "little", "big", "small", "long", "short", "new", "old", "first", "last",
	"next", "same", "different", "true", "whole", "kill", "killed", "kills", "killing", "died", "dead", "shot", "shoot",
	"shooting", "spray", "sprayed", "wall", "walls", "door", "doors", "head", "heads", "walk", "walking", "run",
	"running", "sleep", "sleeping", "wake", "drink", "food", "eat", "eating", "grab", "cold", "hot", "easy", "slow",
	"quiet", "loud", "lost", "lose", "win", "won", "winning", "play", "playing", "played", "wait", "waiting", "stay",
	"hold", "follow", "push", "rush", "watch", "cover", "throw", "makes", "sense", "mean", "means", "talking", "talk",
	"work", "works", "working", "home", "house", "phone", "mom", "dad", "brother", "sister", "friend", "friends",
	"daddy", "family", "money", "buy", "bought", "sell", "btw", "idk", "imo", "tbh", "thanks", "thank", "sorry",
	"please" }

// English words in a line of plain letters only (5 each, about what one word in a table scores)
// (a line with any other letter in it is left to the letters and the tables)
english_hits(const low[])
{
	for (new i = 0; low[i]; i++)
		if ((low[i] & 0xFF) >= 0x80)
			return 0
	new w[32], score
	for (new p = 0; low[p]; )
	{
		new k = 0
		while (low[p] && !isalpha(low[p]) && low[p] != 39)
			p++
		while (low[p] && (isalpha(low[p]) || low[p] == 39))
		{
			if (low[p] != 39 && k < charsmax(w))
				w[k++] = low[p]
			p++
		}
		w[k] = 0
		if (!k)
			continue
		for (new i = 0; i < sizeof EN_WORDS; i++)
			if (equal(w, EN_WORDS[i]))
			{
				score += 5
				break
			}
	}
	return score
}

// The language a line is in (lowercase `low`, and `folded` without the marks): its letters,
// then the phrase tables; nothing to go by, what the person wrote lately or their game's language
detect_lang(id, const low[], const folded[])
{
	new score[LS_LANGS]
	new cyr, cjk, kana, hangul, greek
	for (new i = 0; low[i]; )
	{
		new c = low[i] & 0xFF
		if (c < 0x80)
		{
			i++
			continue
		}
		if (c >= 0xE0)
		{
			// ぁ-ヿ: Japanese kana; ㄱ-ㆎ (ㅋㅋ) and 가-힣: Korean; CJK marks and 一-鿿: Chinese or Japanese
			new c2 = low[i + 1] & 0xFF
			if (c == 0xE3 && c2 >= 0x81 && c2 <= 0x83)
				kana++
			else if (c == 0xE3 && (c2 == 0x85 || c2 == 0x86 || (c2 == 0x84 && (low[i + 2] & 0xFF) >= 0xB1)))
				hangul++
			else if (c >= 0xEA && c <= 0xED)
				hangul++
			else if (c >= 0xE3 && c <= 0xE9)
				cjk++
			// Vietnamese letters (ạ ả ấ ầ ẩ ẫ ậ ắ... ỳ ỷ): U+1EA0-1EF9
			else if (c == 0xE1 && (low[i + 1] & 0xFF) == 0xBA || c == 0xE1 && (low[i + 1] & 0xFF) == 0xBB)
				score[24] += 4
			i += c >= 0xF0 ? 4 : 3
			continue
		}
		new cp = ((c & 0x1F) << 6) | (low[i + 1] & 0x3F)
		i += 2
		if ((cp >= 0x430 && cp <= 0x45F) || (cp >= 0x490 && cp <= 0x4FF))
		{
			cyr++
			switch (cp)
			{
				// ї є ґ: Ukrainian; і: Ukrainian, Belarusian or Kazakh
				case 0x457, 0x454, 0x491: score[8] += 6
				case 0x456: { score[8] += 2; score[32] += 2; score[21] += 2; }
				// ў: Belarusian
				case 0x45E: score[32] += 6
				// ә ғ қ ң ұ һ: Kazakh; ө ү: Kazakh or Mongolian
				case 0x4D9, 0x493, 0x49B, 0x4A3, 0x4B1, 0x4BB: score[21] += 6
				case 0x4E9, 0x4AF: { score[21] += 3; score[26] += 3; }
				// ы: Russian, Belarusian, Kazakh (Mongolian); э ё: Russian, Belarusian (Mongolian); ъ: Russian or Bulgarian; щ: not Belarusian
				case 0x44B: { score[6] += 3; score[32] += 2; score[21] += 2; score[26] += 1; }
				case 0x44D, 0x451: { score[6] += 3; score[32] += 2; score[26] += 1; }
				case 0x44A: { score[6] += 2; score[11] += 3; }
				case 0x449: { score[6] += 1; score[11] += 1; score[8] += 1; }
				// и: not Belarusian (they write і)
				case 0x438: { score[6] += 1; score[11] += 1; score[8] += 1; score[21] += 1; score[26] += 1; }
			}
			continue
		}
		// Greek
		if (cp >= 0x386 && cp <= 0x3CE)
		{
			greek++
			continue
		}
		switch (cp)
		{
			// ā ē ī ū ģ ķ ļ ņ: Latvian; č š ž: Latvian, Lithuanian, Czech, Slovak, Croatian, Serbian
			case 0x101, 0x113, 0x12B, 0x123, 0x137, 0x13C, 0x146: score[3] += 4
			case 0x16B: { score[3] += 2; score[17] += 2; }
			case 0x10D, 0x161, 0x17E: { score[3] += 1; score[17] += 1; score[14] += 1; score[15] += 1; score[13] += 1; score[12] += 1; }
			// ą ę: Polish or Lithuanian; ć ł ń ś ź ż: Polish (ć Croatian, Serbian too)
			case 0x105, 0x119: { score[4] += 2; score[17] += 2; }
			case 0x142, 0x144, 0x15B, 0x17A, 0x17C: score[4] += 4
			case 0x107: { score[4] += 2; score[13] += 2; score[12] += 2; }
			// ė į ų: Lithuanian; đ: Croatian, Serbian, Vietnamese
			case 0x117, 0x12F, 0x173: score[17] += 4
			case 0x111: { score[13] += 2; score[12] += 2; score[24] += 2; }
			// ř ů ě: Czech; ľ ĺ ŕ: Slovak; ő ű: Hungarian
			case 0x159, 0x16F, 0x11B: score[14] += 4
			case 0x13E, 0x13A, 0x155: score[15] += 4
			case 0x151, 0x171: score[16] += 4
			// ș ț: Romanian; ă: Romanian or Vietnamese; î â: Romanian, French, Portuguese
			case 0x219, 0x21B: score[10] += 4
			case 0x103: { score[10] += 3; score[24] += 2; }
			case 0xEE: { score[10] += 2; score[18] += 1; }
			case 0xE2: { score[10] += 1; score[5] += 1; score[20] += 1; score[18] += 1; score[24] += 1; }
			// ğ ı ş: Turkish or Azerbaijani; ə: Azerbaijani
			case 0x11F, 0x131, 0x15F: { score[7] += 3; score[22] += 3; }
			case 0x259: score[22] += 6
			// ä ö ü õ å ß: German, Finnish, Estonian, Swedish, Hungarian, Turkish, Azerbaijani
			case 0xDF: score[1] += 4
			case 0xE4: { score[1] += 2; score[30] += 2; score[31] += 2; score[29] += 2; score[15] += 1; }
			case 0xF6, 0xFC: { score[1] += 1; score[7] += 1; score[30] += 1; score[31] += 1; score[29] += 1; score[16] += 1; score[22] += 1; }
			case 0xE5: score[29] += 4
			case 0xF5: { score[31] += 3; score[5] += 1; score[20] += 1; score[24] += 1; }
			// ñ ¿ ¡: Spanish (ñ Filipino too)
			case 0xF1: { score[2] += 3; score[33] += 1; }
			case 0xBF, 0xA1: score[2] += 4
			// ã: Portuguese; ç: Portuguese, French, Turkish, Azerbaijani
			case 0xE3: { score[5] += 3; score[20] += 3; score[24] += 1; }
			case 0xE7: { score[5] += 1; score[20] += 1; score[18] += 2; score[7] += 1; score[22] += 1; }
			// è ê ë ù û œ: French; ì ò: Italian; à: French, Italian, Portuguese
			case 0xE8, 0xEB, 0xF9, 0xFB, 0x153: { score[18] += 3; score[19] += 1; }
			case 0xEA: { score[18] += 2; score[5] += 1; score[20] += 1; score[24] += 1; }
			case 0xEC, 0xF2: score[19] += 4
			case 0xE0: { score[18] += 1; score[19] += 2; score[5] += 1; score[20] += 1; score[24] += 1; }
			// á é í ó ú: Spanish, Portuguese, Czech, Slovak, Hungarian, Vietnamese...
			case 0xE1, 0xE9, 0xED, 0xFA, 0xF3, 0xFD: { score[2] += 1; score[5] += 1; score[20] += 1; score[14] += 1; score[15] += 1; score[16] += 1; }
			// ơ ư: Vietnamese
			case 0x1A1, 0x1B0: score[24] += 6
		}
	}
	if (cyr)
	{
		static const CYR[] = { 6, 8, 11, 21, 26, 32 }
		for (new k = 0; k < sizeof CYR; k++)
			score[CYR[k]] += min(cyr, 6)
	}
	if (greek)
		score[27] += 3 * greek
	// (Han letters: Chinese either way, Japanese a bit less, the kana settle it)
	if (cjk)
	{
		score[9] += 3 * cjk
		score[35] += 3 * cjk
		score[36] += 2 * cjk
	}
	if (kana)
		score[36] += 6 * kana
	if (hangul)
		score[37] += 6 * hangul
	static bool:plow[PAIR_KEYS], bool:pfold[PAIR_KEYS]
	line_pairs(low, plow)
	line_pairs(folded, pfold)
	for (new l = 0; l < LS_LANGS; l++)
		score[l] += lang_latin(l) ? lang_hits(folded, l, pfold) : lang_hits(low, l, plow)
	// English's common words ("will it blend", "live, laugh, love", "a night at the lan"): one word
	// another language's table knows doesn't make an English line that language
	score[0] += english_hits(low)
	// the person's usual language wins a tie
	new usual = id > 0 ? person_lang(id) : 0
	new best = -1, top = 0
	for (new l = 0; l < LS_LANGS; l++)
	{
		if (score[l] > top || (score[l] == top && top > 0 && l == usual))
		{
			top = score[l]
			best = l
		}
	}
	return best >= 0 ? best : usual
}

// What someone wrote, as the rest of this plugin reads it: lowercase, and put in English when it's
// in another language; the language it was in
understand(id, msg[], len)
{
	g_LineLang = understand_read(id, msg, len)
	return g_LineLang
}

understand_read(id, msg[], len)
{
	utf8_lower(msg, len)
	new folded[192]
	copy(folded, charsmax(folded), msg)
	utf8_fold(folded, charsmax(folded))
	// ("simon" is Spanish for yes)
	new l = contain(folded, "simon say") != -1 ? 0 : detect_lang(id, msg, folded)
	if (lang_latin(l))
		copy(msg, len, folded)
	// (Greek asks with ";" - and the Greek question mark, U+037E)
	if (l == 27)
	{
		replace_all(msg, len, "^xCD;^xBE;", "?")
		replace_all(msg, len, ";", "?")
	}
	if (l > 0)
		orders_translate(msg, len, l)
	return l
}

// Lowercase in place, UTF-8 aware: ASCII, Latin-1 (À-Þ), Latin Extended-A (Polish, Latvian,
// Turkish İ -> i), Cyrillic (А-Я, Ё, Ukrainian Є І Ї Ґ). Anything else is copied as it is, whole
utf8_lower(s[], len)
{
	new out[256], k, i
	while (s[i] && k < charsmax(out) - 4 && k < len)
	{
		new c = s[i] & 0xFF
		if (c < 0x80)
		{
			out[k++] = (c >= 'A' && c <= 'Z') ? c + 32 : c
			i++
			continue
		}
		new n = c >= 0xF0 ? 4 : c >= 0xE0 ? 3 : c >= 0xC0 ? 2 : 1
		// (a broken sequence: copy the byte and go on)
		new bool:ok = true
		for (new j = 1; j < n; j++)
			if ((s[i + j] & 0xC0) != 0x80)
				ok = false
		if (!ok || n == 1)
		{
			out[k++] = c
			i++
			continue
		}
		if (n == 2)
		{
			new cp = ((c & 0x1F) << 6) | (s[i + 1] & 0x3F)
			if ((cp >= 0xC0 && cp <= 0xDE && cp != 0xD7) || (cp >= 0x410 && cp <= 0x42F))
				cp += 32
			else if (cp >= 0x400 && cp <= 0x40F)
				cp += 80
			else if (cp == 0x130)
			{
				// Turkish İ: plain i
				out[k++] = 'i'
				i += 2
				continue
			}
			else if (cp >= 0x100 && cp <= 0x17F && cp != 0x131 && cp != 0x138 && cp != 0x149)
			{
				// Latin Extended-A: pairs, the capital even, except 0139-0148 and 0179-017E (capital odd)
				new bool:oddcap = (cp >= 0x139 && cp <= 0x148) || (cp >= 0x179 && cp <= 0x17E)
				if (oddcap ? (cp & 1) == 1 : (cp & 1) == 0)
					cp++
			}
			else if (cp == 0x490)
				cp = 0x491
			// Cyrillic Supplement (Kazakh, Mongolian, Belarusian letters): pairs, the capital even
			else if (((cp >= 0x460 && cp <= 0x481) || (cp >= 0x48A && cp <= 0x4BF) || (cp >= 0x4D0 && cp <= 0x4FF)) && (cp & 1) == 0)
				cp++
			// Greek capitals, and the ones with an accent
			else if (cp >= 0x391 && cp <= 0x3AB && cp != 0x3A2)
				cp += 32
			else if (cp == 0x386)
				cp = 0x3AC
			else if (cp >= 0x388 && cp <= 0x38A)
				cp += 37
			else if (cp == 0x38C)
				cp = 0x3CC
			else if (cp == 0x38E || cp == 0x38F)
				cp += 63
			// Romanian Ș Ț, Vietnamese Ơ Ư, Azerbaijani Ə
			else if ((cp >= 0x218 && cp <= 0x21B && (cp & 1) == 0) || cp == 0x1A0 || cp == 0x1AF)
				cp++
			else if (cp == 0x18F)
				cp = 0x259
			out[k++] = 0xC0 | (cp >> 6)
			out[k++] = 0x80 | (cp & 0x3F)
			i += 2
			continue
		}
		// Latin Extended Additional (Vietnamese): pairs, the capital even
		if (n == 3)
		{
			new cp = ((c & 0x0F) << 12) | ((s[i + 1] & 0x3F) << 6) | (s[i + 2] & 0x3F)
			// fullwidth letters, digits and marks (ＡＢ２ｗ typed with a Chinese, Japanese or Korean
			// input method) and the wide space: plain ASCII
			if ((cp >= 0xFF01 && cp <= 0xFF5E) || cp == 0x3000)
			{
				new a = cp == 0x3000 ? ' ' : cp - 0xFEE0
				out[k++] = (a >= 'A' && a <= 'Z') ? a + 32 : a
				i += 3
				continue
			}
			if (cp >= 0x1E00 && cp <= 0x1EFF && (cp & 1) == 0)
			{
				cp++
				out[k++] = 0xE0 | (cp >> 12)
				out[k++] = 0x80 | ((cp >> 6) & 0x3F)
				out[k++] = 0x80 | (cp & 0x3F)
				i += 3
				continue
			}
		}
		for (new j = 0; j < n; j++)
			out[k++] = s[i + j] & 0xFF
		i += n
	}
	out[k] = 0
	copy(s, len, out)
}

// Letters in a UTF-8 string (not bytes)
utf8_chars(const s[])
{
	new n
	for (new i = 0; s[i]; i++)
		if ((s[i] & 0xC0) != 0x80)
			n++
	return n
}

// Ends the string at `at`, or before it if that's inside a letter
utf8_cut(s[], at)
{
	if (at < 0)
		at = 0
	while (at > 0 && (s[at] & 0xC0) == 0x80)
		at--
	s[at] = 0
}

// Capitals in place: ASCII, Latin-1, Latin Extended-A (pairs), Cyrillic; anything else as it is
utf8_upper(s[])
{
	for (new i = 0; s[i]; )
	{
		new c = s[i] & 0xFF
		if (c < 0x80)
		{
			if (c >= 'a' && c <= 'z')
				s[i] = c - 32
			i++
			continue
		}
		if (c >= 0xC0 && c < 0xE0 && (s[i + 1] & 0xC0) == 0x80)
		{
			new cp = ((c & 0x1F) << 6) | (s[i + 1] & 0x3F)
			if ((cp >= 0xE0 && cp <= 0xFE && cp != 0xF7) || (cp >= 0x430 && cp <= 0x44F))
				cp -= 32
			else if (cp >= 0x450 && cp <= 0x45F)
				cp -= 80
			else if (cp == 0x491)
				cp = 0x490
			else if (cp >= 0x100 && cp <= 0x17F && cp != 0x131 && cp != 0x138 && cp != 0x149)
			{
				new bool:oddcap = (cp >= 0x139 && cp <= 0x148) || (cp >= 0x179 && cp <= 0x17E)
				if (oddcap ? (cp & 1) == 0 : (cp & 1) == 1)
					cp--
			}
			s[i] = 0xC0 | (cp >> 6)
			s[i + 1] = 0x80 | (cp & 0x3F)
			i += 2
			continue
		}
		i++
	}
}

// Latin letters without their marks, in place (lowercase already): ā -> a, ł -> l, ş -> s, ß -> ss,
// so "nāc līdzi" and "nac lidzi" read the same. Cyrillic and Chinese are left as they are
utf8_fold(s[], len)
{
	// 0xE0-0xFF, then 0x100-0x17F: the plain letter ('.' for the ones handled apart or kept)
	static const L1[] = "aaaaaa.ceeeeiiiidnooooo.ouuuuyty"
	static const VI[] = "aabbbbbbccddddddddddeeeeeeeeeeffgghhhhhhhhhhiiiikkkkkkllllllllmmmmmmnnnnnnnnoooooooopppprrrrrrrrssssssssssttttttttuuuuuuuuuuvvvvwwwwwwwwwwxxxxyyzzzzzzhtwy......aaaaaaaaaaaaaaaaaaaaaaaaeeeeeeeeeeeeeeeeiiiioooooooooooooooooooooooouuuuuuuuuuuuuuyyyyyyyy......"
	static const LA[] = "aaaaaaccccccccddddeeeeeeeeeegggggggghhhhiiiiiiiii...jjkkkllllllllllnnnnnnnnnoooooo..rrrrrrssssssssttttttuuuuuuuuuuuuwwyyyzzzzzzs"
	new out[256], k, i
	while (s[i] && k < charsmax(out) - 2 && k < len)
	{
		new c = s[i] & 0xFF
		if (c >= 0xC0 && c < 0xE0 && (s[i + 1] & 0xC0) == 0x80)
		{
			new cp = ((c & 0x1F) << 6) | (s[i + 1] & 0x3F)
			new r = 0
			if (cp == 0xDF)
			{
				out[k++] = 's'
				r = 's'
			}
			else if (cp == 0xE6)
			{
				out[k++] = 'a'
				r = 'e'
			}
			else if (cp == 0x153)
			{
				out[k++] = 'o'
				r = 'e'
			}
			else if (cp == 0x131)
				r = 'i'
			else if (cp >= 0xE0 && cp <= 0xFF && L1[cp - 0xE0] != '.')
				r = L1[cp - 0xE0]
			else if (cp >= 0x100 && cp <= 0x17F && LA[cp - 0x100] != '.')
				r = LA[cp - 0x100]
			// ơ ư, ș ț, ə, uzbek ʻ (o'zbek)
			else if (cp == 0x1A1)
				r = 'o'
			else if (cp == 0x1B0)
				r = 'u'
			else if (cp == 0x219)
				r = 's'
			else if (cp == 0x21B)
				r = 't'
			else if (cp == 0x259)
				r = 'e'
			else if (cp == 0x2BB || cp == 0x2BC)
				r = 39
			// Greek with an accent: the plain letter (two bytes still)
			else if (cp == 0x3AC || cp == 0x3AD || cp == 0x3AE || cp == 0x3AF || cp == 0x3CC || cp == 0x3CD || cp == 0x3CE || cp == 0x390 || cp == 0x3B0 || cp == 0x3CA || cp == 0x3CB)
			{
				new g = cp == 0x3AC ? 0x3B1 : cp == 0x3AD ? 0x3B5 : cp == 0x3AE ? 0x3B7 : (cp == 0x3AF || cp == 0x390 || cp == 0x3CA) ? 0x3B9
					: cp == 0x3CC ? 0x3BF : (cp == 0x3CD || cp == 0x3B0 || cp == 0x3CB) ? 0x3C5 : 0x3C9
				out[k++] = 0xC0 | (g >> 6)
				out[k++] = 0x80 | (g & 0x3F)
				i += 2
				continue
			}
			if (r)
			{
				out[k++] = r
				i += 2
				continue
			}
		}
		// Vietnamese letters (Latin Extended Additional), and ’ for an apostrophe
		if (c >= 0xE0 && c < 0xF0 && (s[i + 1] & 0xC0) == 0x80 && (s[i + 2] & 0xC0) == 0x80)
		{
			new cp = ((c & 0x0F) << 12) | ((s[i + 1] & 0x3F) << 6) | (s[i + 2] & 0x3F)
			new r = 0
			if (cp >= 0x1E00 && cp <= 0x1EFF && VI[cp - 0x1E00] != '.')
				r = VI[cp - 0x1E00]
			else if (cp == 0x2019 || cp == 0x2018)
				r = 39
			if (r)
			{
				out[k++] = r
				i += 3
				continue
			}
		}
		out[k++] = s[i++]
	}
	out[k] = 0
	copy(s, len, out)
}

// A byte that's part of a word for phrase edges: ASCII letters and digits, and the bytes of
// non-ASCII letters (Cyrillic, accented Latin), but not of Chinese (no spaces there) or CJK punctuation
bool:order_wordy(const s[], at)
{
	if (at < 0 || !s[at])
		return false
	new c = s[at] & 0xFF
	if (c < 0x80)
		return bool:isalnum(c)
	// find the lead byte of this character
	new p = at
	while (p > 0 && (s[p] & 0xC0) == 0x80)
		p--
	return (s[p] & 0xFF) < 0xE0
}

// msg (lowercase already, without marks for the Latin-script languages) with language l's
// phrases put in English
orders_translate(msg[], len, l)
{
	if (l < 0 || l >= LS_LANGS || g_OrdKey[l] == Invalid_Array)
		return
	new n = ord_count(l)
	if (!n)
		return
	static bool:prot[256], bool:np[256]
	for (new k = 0; k < sizeof prot; k++)
		prot[k] = false
	new from[ORDER_LEN], to[ORDER_LEN], out[256], num[8], mlen
	for (new i = 0; i < n; i++)
	{
		ord_from(l, i, from, charsmax(from))
		if (contain(from, "#") < 0 && contain(msg, from) < 0)
			continue
		ord_to(l, i, to, charsmax(to))
		new pos = 0, s
		while ((s = order_find(msg, pos, from, prot, mlen, num, charsmax(num))) >= 0)
		{
			new eend = s + mlen
			new eng[ORDER_LEN + 8]
			copy(eng, charsmax(eng), to)
			if (num[0])
				replace_string(eng, charsmax(eng), "#", num)
			// " eng " in place of the phrase (spaces keep it apart from Chinese around it)
			new head[256], pre = (s > 0 && msg[s - 1] != ' ') ? 1 : 0, post = (msg[eend] && msg[eend] != ' ') ? 1 : 0
			copy(head, min(s, charsmax(head)), msg)
			formatex(out, charsmax(out), "%s%s%s%s%s", head, pre ? " " : "", eng, post ? " " : "", msg[eend])
			// what's protected moves with the text: the head as it was, the English, the rest
			new el = strlen(eng), k = 0
			for (; k < s && k < sizeof np; k++)
				np[k] = prot[k]
			for (new q = 0; q < pre + el && k < sizeof np; q++)
				np[k++] = true
			for (new q = 0; q < post && k < sizeof np; q++)
				np[k++] = false
			for (new q = eend; msg[q] && k < sizeof np; q++)
				np[k++] = prot[q]
			for (; k < sizeof np; k++)
				np[k] = false
			for (new q = 0; q < sizeof np; q++)
				prot[q] = np[q]
			copy(msg, len, out)
			pos = s + pre + el
		}
	}
}

public cmd_reload()
{
	TrieClear(g_Sections)
	for (new i = 0; i < g_ListCount; i++)
		ArrayDestroy(g_Lists[i])
	g_ListCount = 0
	lang_unload()
	load_lines()
	server_print("[botchat] %d sections", g_ListCount)
	return PLUGIN_HANDLED
}

// botchat.ini, then every botchat-*.ini beside it (sections in them add to the same ones)
load_lines()
{
	load_lines_from(fmt("%s/gamemodes/botchat.ini", g_CfgDir), g_Sections, true)
	orders_load()
	new dir[160], file[64]
	formatex(dir, charsmax(dir), "%s/gamemodes", g_CfgDir)
	new h = open_dir(dir, file, charsmax(file))
	if (h)
	{
		do
		{
			if (equali(file, "botchat-", 8) && strlen(file) > 12 && equali(file[strlen(file) - 4], ".ini"))
				load_lines_from(fmt("%s/%s", dir, file), g_Sections, true)
		}
		while (next_file(h, file, charsmax(file)))
		close_dir(h)
	}
	// the languages the bots speak now are read up front (others the first time they're needed)
	lang_need(ls_main_lang())
	new code[8]
	get_pcvar_string(g_pBotLangOther, code, charsmax(code))
	if (get_pcvar_num(g_pBotLangMix) > 0)
	{
		new o = ls_lang_index(code)
		if (o >= 0)
			lang_need(o)
	}
}

// A file's sections into `into` (English: the fixed table of lists; a language: lists of its own)
load_lines_from(const path[], Trie:into, bool:eng)
{
	new f = fopen(path, "rt")
	if (!f)
		return
	new line[320], Array:cur = Invalid_Array
	while (!feof(f))
	{
		fgets(f, line, charsmax(line))
		trim(line)
		// (a UTF-8 BOM at the start of the file)
		if ((line[0] & 0xFF) == 0xEF && (line[1] & 0xFF) == 0xBB && (line[2] & 0xFF) == 0xBF)
			copy(line, charsmax(line), line[3])
		if (!line[0] || line[0] == ';')
			continue
		if (line[0] == '[')
		{
			new name[48]
			copyc(name, charsmax(name), line[1], ']')
			strtolower(name)
			if (!TrieGetCell(into, name, cur))
			{
				if (eng)
				{
					if (g_ListCount >= MAX_SECTIONS)
					{
						log_amx("gm_botchat: more than %d sections, [%s] and later ones in %s not read", MAX_SECTIONS, name, path)
						cur = Invalid_Array
						continue
					}
					cur = g_Lists[g_ListCount++] = ArrayCreate(128)
				}
				else
				{
					cur = ArrayCreate(LANG_LINE)
					ArrayPushCell(g_LangLists, cur)
				}
				TrieSetCell(into, name, cur)
			}
			continue
		}
		if (cur != Invalid_Array && contain(line, "|") > 0)
			ArrayPushString(cur, line)
	}
	fclose(f)
}

// ---- other languages: the lines, and how bots of each one type --------------------------

// A language's lines, read the first time they're needed (every .ini in its folder)
bool:lang_need(l)
{
	if (l <= 0 || l >= LS_LANGS)
		return false
	if (g_LangLoaded[l])
		return g_LangSec[l] != Invalid_Trie
	g_LangLoaded[l] = true
	if (g_LangLists == Invalid_Array)
		g_LangLists = ArrayCreate()
	new dir[160], file[64]
	formatex(dir, charsmax(dir), "%s/gamemodes/botchat/%s", g_CfgDir, LS_LANG_DIR[l])
	new h = open_dir(dir, file, charsmax(file))
	if (!h)
		return false
	g_LangSec[l] = TrieCreate()
	do
	{
		new n = strlen(file)
		if (n > 4 && equali(file[n - 4], ".ini"))
			load_lines_from(fmt("%s/%s", dir, file), g_LangSec[l], false)
	}
	while (next_file(h, file, charsmax(file)))
	close_dir(h)
	server_print("[botchat] %s: %d sections", LS_LANG_DIR[l], TrieGetSize(g_LangSec[l]))
	return true
}

lang_unload()
{
	if (g_LangLists != Invalid_Array)
	{
		for (new i = 0; i < ArraySize(g_LangLists); i++)
		{
			new Array:a = ArrayGetCell(g_LangLists, i)
			ArrayDestroy(a)
		}
		ArrayClear(g_LangLists)
	}
	for (new l = 0; l < LS_LANGS; l++)
	{
		if (g_LangSec[l] != Invalid_Trie)
			TrieDestroy(g_LangSec[l])
		g_LangSec[l] = Invalid_Trie
		g_LangLoaded[l] = false
	}
}

// A section's lines in a language (Invalid_Array: it has none)
Array:lang_list(l, const section[])
{
	new Array:list = Invalid_Array
	if (l == 0)
		TrieGetCell(g_Sections, section, list)
	else if (lang_need(l))
		TrieGetCell(g_LangSec[l], section, list)
	return list
}

// One of a language's style lines ([_laugh], [_word], [_city]...): the `n`th (wrapping), "" none
bool:lang_style(l, const section[], n, out[], len)
{
	out[0] = 0
	new Array:list = lang_list(l, section)
	if (list == Invalid_Array || !ArraySize(list))
		return false
	new raw[LANG_LINE]
	ArrayGetString(list, (n & 0x7FFFFFFF) % ArraySize(list), raw, charsmax(raw))
	new bar = contain(raw, "|")
	copy(out, len, raw[bar + 1])
	trim(out)
	return out[0] != 0
}

// lang_style for a man or a woman: entries marked "m|" are a man's only, "f|" a woman's only ("*|" anyone's);
// from the n-th entry on, the first that fits
bool:lang_style_sex(l, const section[], n, bool:woman, out[], len)
{
	out[0] = 0
	new Array:list = lang_list(l, section)
	if (list == Invalid_Array || !ArraySize(list))
		return false
	new raw[LANG_LINE], size = ArraySize(list)
	for (new k = 0; k < size; k++)
	{
		ArrayGetString(list, ((n & 0x7FFFFFFF) + k) % size, raw, charsmax(raw))
		new bar = contain(raw, "|")
		if (bar == 1 && ((raw[0] == 'm' && woman) || (raw[0] == 'f' && !woman)))
			continue
		copy(out, len, raw[bar + 1])
		trim(out)
		if (out[0])
			return true
	}
	return false
}

// A key=value style line of a language ([_fmt], [_hobby]): the value, or `def`
lang_fmt(l, const section[], const key[], out[], len, const def[])
{
	copy(out, len, def)
	if (l <= 0)
		return
	new Array:list = lang_list(l, section)
	if (list == Invalid_Array)
		return
	new raw[LANG_LINE], kl = strlen(key)
	for (new i = 0; i < ArraySize(list); i++)
	{
		ArrayGetString(list, i, raw, charsmax(raw))
		new bar = contain(raw, "|")
		if (equali(raw[bar + 1], key, kl) && raw[bar + 1 + kl] == '=')
		{
			copy(out, len, raw[bar + 2 + kl])
			trim(out)
			return
		}
	}
}

// A [_fmt] line with # for a number ("# sec ago")
lang_fmt_num(l, const key[], n, out[], len, const def[])
{
	new f[64]
	lang_fmt(l, "_fmt", key, f, charsmax(f), def)
	replace_string(f, charsmax(f), "#", fmt("%d", n))
	copy(out, len, f)
}

// Each bot's language, from its name and the server's settings (again each round: the
// settings can change in the game)
lang_assign(id)
{
	if (!is_user_connected(id))
		return
	new name[32]
	get_user_name(id, name, charsmax(name))
	if (is_user_bot(id))
	{
		g_Lang[id] = ls_bot_lang(name)
		g_KnowsEn[id] = ls_bot_knows_en(name, g_Lang[id])
	}
	else
	{
		g_Lang[id] = 0
		g_KnowsEn[id] = true
	}
}

// What a person usually writes in: what they wrote lately, else their game's language
person_lang(id)
{
	if (g_SaidLangAt[id] > 0.0 && get_gametime() - g_SaidLangAt[id] < 600.0)
		return g_SaidLang[id]
	new code[8]
	get_user_info(id, "lang", code, charsmax(code))
	new l = ls_lang_index(code)
	return l >= 0 ? l : 0
}

bool:bot_speaks(id, l)
{
	return l == g_Lang[id] || (l == 0 && g_KnowsEn[id])
}

// The language `id` says its next line in: its own, or the one the person it answers wrote in
// when it speaks that (a bot answers a bot the same way); someone it can't follow gets its own
// language, or now and then its broken English
speak_lang(id, other)
{
	g_SpeakX = false
	if (id < 1 || id > MaxClients)
		return 0
	new own = g_Lang[id]
	if (!other || other == id || other > MaxClients || !is_user_connected(other))
		return own
	new Float:now = get_gametime()
	new heard = (g_SaidLangAt[other] > 0.0 && now - g_SaidLangAt[other] < 90.0) ? g_SaidLang[other] : (is_user_bot(other) ? g_Lang[other] : person_lang(other))
	if (heard == own)
		return own
	if (bot_speaks(id, heard))
	{
		g_SpeakX = heard == 0 && own != 0
		return heard
	}
	// (the same pair, the same choice for a few minutes, so it doesn't flip line to line)
	if (own != 0 && g_KnowsEn[id] && ((id * 7 + other * 13 + floatround(now / 240.0, floatround_floor)) % 5) < 2)
	{
		g_SpeakX = true
		return 0
	}
	return own
}

// ---- who the bots are ----------------------------------------------------------------

public client_putinserver(id)
{
	g_Bare[id][0] = 0
	for (new i = 0; i <= MaxClients && i < 33; i++)
		g_MapKills[id][i] = g_MapKills[i][id] = 0
	g_MapTk[id] = g_MapKnife[id] = 0
	// (and nobody else's facts point at whoever had this slot before)
	for (new i = 1; i <= MaxClients && i < 33; i++)
	{
		if (g_MapTk[i] == id)
			g_MapTk[i] = 0
		if (g_MapKnife[i] == id)
			g_MapKnife[i] = 0
	}
	g_SpokeAt[id] = 0.0
	g_BanterDepth[id] = 0
	g_MapUsedAt[id] = 0.0
	g_VoiceCount[id] = 0
	g_VoiceTotal[id] = 0.0
	g_VoiceLongSaid[id] = g_VoiceSpamSaid[id] = false
	g_NextBot[id] = get_gametime() + random_float(5.0, 20.0)
	g_RoundKills[id] = 0
	g_DeathRow[id] = 0
	g_KillerOf[id] = g_VictimOf[id] = 0
	g_Raged[id] = false
	g_Place[id][0] = g_KillerPlace[id][0] = 0
	g_DiedAt[id] = g_FightAt[id] = -100.0
	g_JoinedAt[id] = get_gametime()
	g_ThreadBot[id] = 0
	g_AskBot[id] = g_ReqAct[id] = g_ReqFor[id] = 0
	g_BotSawAt[id] = g_StillSince[id] = -100.0
	g_BotSawPlace[id][0] = 0
	g_AwpKills[id] = g_Bhops[id] = 0
	g_SaidAbout[id] = 0
	g_SpamN[id] = 0
	for (new k = 1; k <= MaxClients; k++)
		g_KilledBy[id][k] = g_KilledBy[k][id] = 0
	g_SaidLangAt[id] = 0.0
	lang_assign(id)
	if (is_user_bot(id))
	{
		g_Persona[id] = persona_of(id)
		habits_of(id)
		new name[32], when
		bare_of(id, name, charsmax(name))
		if (TrieGetCell(g_Left, name, when))
		{
			TrieDeleteKey(g_Left, name)
			want(id, "rejoin", 0, 0.8, random_float(3.0, 8.0), 1)
			return
		}
		// (on the last map too: just a map change, no hello again, and not "new" either)
		if (TrieKeyExists(g_LastMap, name))
		{
			g_JoinedAt[id] = get_gametime() - 1000.0
			return
		}
		// a friend of yours, and you're here: hi to you, by name
		if (!task_exists(TASK_FRIEND_HI + id))
			set_task(random_float(4.0, 9.0), "task_friend_hi", TASK_FRIEND_HI + id)
		if (random_num(1, 100) <= 30 && greet_slot())
			want(id, "greet", 0, 0.5, random_float(2.0, 8.0) + 2.0 * float(g_GreetCount))
		// a clanmate already here says hi to them
		g_HelloUid[id] = get_user_userid(id)
		set_task(random_float(6.0, 15.0), "task_clan_hello", TASK_CLAN_HELLO + id)
	}
	else if (!is_user_hltv(id))
	{
		new auth[40]
		person_key(id, auth, charsmax(auth))
		if (!TrieKeyExists(g_LastMap, auth))
		{
			g_HelloUid[id] = get_user_userid(id)
			set_task(random_float(5.0, 12.0), "task_welcome", TASK_WELCOME + id)
		}
	}
}

// A hello may be said: two or three at most when a lobby fills up all at once (the first person
// joining, "Game Commencing"), then quiet for a bit
bool:greet_slot()
{
	new Float:now = get_gametime()
	if (now - g_GreetAt > 12.0)
	{
		g_GreetAt = now
		g_GreetCount = 0
		g_GreetCap = random_num(2, 3)
	}
	if (g_GreetCount >= g_GreetCap)
		return false
	g_GreetCount++
	return true
}

// (the one it was set for still in the slot: someone who took a departed player's slot isn't
// welcomed as them)
bool:hello_still(id)
{
	return is_user_connected(id) && get_user_userid(id) == g_HelloUid[id]
}

public task_clan_hello(tid)
{
	new id = tid - TASK_CLAN_HELLO
	new mate = hello_still(id) ? clanmate_bot(id, false) : 0
	if (mate && greet_slot())
		want(mate, "clan_join", id, 0.6)
}

public task_welcome(tid)
{
	new id = tid - TASK_WELCOME
	if (!hello_still(id) || is_user_bot(id))
		return
	// you, with friends here: they say hi by name (the first one always tries)
	if (friend_welcome(id))
		return
	// back within half an hour of leaving: "wb"
	if (g_Vault != INVALID_HANDLE)
	{
		new auth[40], val[16], ts
		person_key(id, auth, charsmax(auth))
		if (nvault_lookup(g_Vault, fmt("left|%s", auth), val, charsmax(val), ts) && get_systime() - str_to_num(val) < 1800)
		{
			want(any_bot(id), "welcome_back", id, 0.6)
			return
		}
	}
	// a bot that remembers something with them from another day brings it up now and then
	// ("you again. inferno 1v3 guy"); a few a map at most
	if (memory_hi(id, 0.6))
		return
	// an old face? the bot that knows them best says hi like it. gm_people's memory (how
	// many days they've played together, when last) is the one the lines' conditions read,
	// so it decides when it's there; gm_botmemory is the fallback without gm_people
	new best, bestGames, bool:rival
	if (LibraryExists("gm_people", LibType_Library))
	{
		static const FAM[][] = { "20", "10", "5", "3" }
		for (new f = 0; f < sizeof FAM && !best; f++)
		{
			for (new b = 1; b <= MaxClients && !best; b++)
			{
				if (!is_user_connected(b) || !is_user_bot(b))
					continue
				// played together before, and not already today
				if (people_match(b, id, "fam", ">=", FAM[f]) == 1 && people_match(b, id, "days", ">=", "1") == 1)
				{
					best = b
					rival = people_match(b, id, "rival", "=", "1") == 1
				}
			}
		}
		if (best)
			want(best, rival ? "remember_rival" : "remember", id, 0.7, -1.0, 1)
		else if (greet_slot())
			want(any_bot(id), "welcome", id, 0.4)
		return
	}
	for (new b = 1; b <= MaxClients; b++)
	{
		if (!is_user_connected(b) || !is_user_bot(b))
			continue
		new k, d, day
		if (recall(b, id, k, d, day) && day < today() && k + d > bestGames)
		{
			best = b
			bestGames = k + d
			rival = k + d >= 12
		}
	}
	if (best)
		want(best, rival ? "remember_rival" : "remember", id, 0.7, -1.0, 1)
	else if (greet_slot())
		want(any_bot(id), "welcome", id, 0.4)
}

// ---- memory between days --------------------------------------------------------------

today()
{
	return get_systime() / 86400
}

memory_key(bot, human, key[], len)
{
	new a[32], b[32]
	bare_of(bot, a, charsmax(a))
	bare_of(human, b, charsmax(b))
	formatex(key, len, "%s|%s", a, b)
}

// How a person is remembered (gm_people's memory_name): their Steam ID (or VALVE_ ID), or on a LAN (no real
// Steam ID) "h:" and their name without its tag
person_key(id, out[], len)
{
	get_user_authid(id, out, len)
	if ((equal(out, "STEAM_", 6) && !equal(out, "STEAM_ID_", 9)) || (equal(out, "VALVE_", 6) && !equal(out, "VALVE_ID_", 9)))
		return
	new bare[32]
	bare_of(id, bare, charsmax(bare))
	formatex(out, len, "h:%s", bare)
}

public task_forget_name(tid)
{
	new id = tid - TASK_FORGET
	if (!is_user_connected(id))
		g_Bare[id][0] = 0
}

// A name without its clan tag, the rule every plugin and the bot brain share (ls_bare_name)
bare_of(id, out[], len)
{
	// (worked out once per player in the slot)
	if (g_Bare[id][0])
	{
		copy(out, len, g_Bare[id])
		return
	}
	bare_lookup(id, g_Bare[id], charsmax(g_Bare[]))
	copy(out, len, g_Bare[id])
}

bare_lookup(id, out[], len)
{
	// a bot as gm_people knows it (a "Dave_" the game renamed is still Dave)
	if (is_user_bot(id) && !g_NoPeopleName && LibraryExists("gm_people", LibType_Library))
	{
		people_name(id, out, len)
		if (out[0])
			return
	}
	new name[32]
	get_user_name(id, name, charsmax(name))
	trim(name)
	ls_bare_name(name, out, len)
}

// What `bot` remembers of `human`: kills each way and the day they last played
bool:recall(bot, human, &kills, &deaths, &day)
{
	if (g_Vault == INVALID_HANDLE)
		return false
	new key[72], val[32], ts
	memory_key(bot, human, key, charsmax(key))
	if (!nvault_lookup(g_Vault, key, val, charsmax(val), ts))
		return false
	new a[12], b[12], c[12]
	parse(val, a, charsmax(a), b, charsmax(b), c, charsmax(c))
	kills = str_to_num(a)
	deaths = str_to_num(b)
	day = str_to_num(c)
	return true
}

// Adds this map's kills between `human` and every bot to what they remember
remember_all(human)
{
	if (g_Vault == INVALID_HANDLE || !is_user_connected(human) || is_user_bot(human))
		return
	for (new b = 1; b <= MaxClients; b++)
	{
		if (!is_user_connected(b) || !is_user_bot(b))
			continue
		new k, d, day
		recall(b, human, k, d, day)
		k += g_KilledBy[b][human]
		d += g_KilledBy[human][b]
		new key[72]
		memory_key(b, human, key, charsmax(key))
		// only people who actually played each other
		if (g_KilledBy[b][human] || g_KilledBy[human][b])
			nvault_set(g_Vault, key, fmt("%d %d %d", k, d, today()))
		g_KilledBy[b][human] = g_KilledBy[human][b] = 0
	}
}

public client_disconnected(id)
{
	promise_death(id)
	orders_close(id)
	// (a custom weapon on its way: stops, either end)
	remove_task(TASK_BRING + id)
	g_BringTo[id] = 0
	g_HackerKills[id] = 0
	g_HackerVoted[id] = false
	// (the name is needed once more below; the next one in the slot works it out again)
	set_task(0.1, "task_forget_name", TASK_FORGET + id)
	// nothing this slot was asked to do (or about to do) carries over to whoever gets it next
	req_clear(id)
	remove_task(TASK_KYS + id)
	g_KysDone[id] = false
	for (new b = 1; b <= MaxClients; b++)
		if (g_ReqFor[b] == id)
			req_clear(b)
	remove_task(TASK_TBAG + id)
	remove_task(TASK_TYPEHOLD + id)
	remove_task(TASK_WELCOME + id)
	remove_task(TASK_CLAN_HELLO + id)
	g_HelloUid[id] = 0
	if (!is_user_bot(id))
	{
		remember_all(id)
		// when they left (a "wb" if they're back soon)
		if (g_Vault != INVALID_HANDLE && !g_MapEnding)
		{
			new auth[40]
			person_key(id, auth, charsmax(auth))
			nvault_set(g_Vault, fmt("left|%s", auth), fmt("%d", get_systime()))
		}
	}
	if (g_AiState[id])
		ai_close(id)
	g_LastGun[id][0] = 0
	// threads with this bot end (the slot may go to someone else)
	for (new h = 1; h <= MaxClients; h++)
		if (g_ThreadBot[h] == id)
			g_ThreadBot[h] = 0
	g_ThreadBot[id] = 0
	// nothing left waiting to be said by whoever had this slot
	for (new i = 0; i < MAX_PENDING; i++)
		if (g_PendBot[i] == id)
		{
			g_PendBot[i] = 0
			remove_task(TASK_SAY + i)
		}
}

// Dead bots' chat for the living (gm_botchat_deadchat): -1 automatic is settled to what fits -
// a dedicated server only the dead, as standard CS; a game of your own everyone - and written
// back, so the app shows it as the one picked (a choice made there replaces it)
bool:dead_chat_on()
{
	new v = get_pcvar_num(g_pDeadChat)
	if (v < 0)
	{
		v = is_dedicated_server() ? 0 : 1
		set_pcvar_num(g_pDeadChat, v)
	}
	return v != 0
}

// gm_botvoice gave a line back (the channel stayed busy, the live line didn't come): typed after all, as
// it would have been (callfunc)
public botvoice_typed(id, const text[], team)
{
	if (id < 1 || id > MaxClients || !is_user_connected(id) || !is_user_bot(id))
		return
	engclient_cmd(id, team ? "say_team" : "say", text)
	if (!is_user_alive(id) && dead_chat_on())
		dead_chat(id, text, team != 0)
}

// A dead bot's line, shown to the living too (with the game's own *DEAD* tag)
dead_chat(id, const text[], bool:team)
{
	static msg
	if (!msg)
		msg = get_user_msgid("SayText")
	new t = get_user_team(id)
	new fmt_[32]
	copy(fmt_, charsmax(fmt_), team ? (t == 1 ? "#Cstrike_Chat_T_Dead" : "#Cstrike_Chat_CT_Dead") : "#Cstrike_Chat_AllDead")
	for (new r = 1; r <= MaxClients; r++)
	{
		if (!is_user_connected(r) || is_user_bot(r) || !is_user_alive(r) || (team && get_user_team(r) != t))
			continue
		message_begin(MSG_ONE, msg, _, r)
		write_byte(id)
		write_string(fmt_)
		write_string("")
		write_string(text)
		message_end()
	}
}

// Who's here as the map ends, for the next map (bots by name without the tag, people by
// SteamID): a map change isn't anyone joining, so no hellos and welcomes again
lastmap_path(path[], len)
{
	get_datadir(path, len)
	add(path, len, "/gamemodes/lastmap_people.txt")
}

save_lastmap()
{
	new path[128]
	lastmap_path(path, charsmax(path))
	new f = fopen(path, "wt")
	if (!f)
		return
	fprintf(f, "%d^n", get_systime())
	for (new i = 1; i <= MaxClients; i++)
	{
		if (!is_user_connected(i) || is_user_hltv(i))
			continue
		new key[40]
		if (is_user_bot(i))
			bare_of(i, key, charsmax(key))
		else
			person_key(i, key, charsmax(key))
		fprintf(f, "%s^n", key)
	}
	fclose(f)
}

load_lastmap()
{
	new path[128], line[40]
	lastmap_path(path, charsmax(path))
	new f = fopen(path, "rt")
	if (!f)
		return
	fgets(f, line, charsmax(line))
	// (only a map change: from minutes ago, not last night)
	if (get_systime() - str_to_num(line) > 180)
	{
		fclose(f)
		return
	}
	while (!feof(f))
	{
		fgets(f, line, charsmax(line))
		trim(line)
		if (line[0])
			TrieSetCell(g_LastMap, line, 1)
	}
	fclose(f)
}

// Gun Game: someone on the knife (the last level) gets called out now and then
public task_gg_lead()
{
	if (!get_pcvar_num(g_pLevel) || g_Career)
		return
	// the knife warmup at the start of the map: everyone's on the knife, nobody's leading
	if (get_gametime() < get_cvar_float("gg_warmup_timer_setting") + 10.0)
		return
	new knives
	for (new id = 1; id <= MaxClients; id++)
	{
		new weapons[32], num
		if (!is_user_alive(id))
			continue
		get_user_weapons(id, weapons, num)
		if (num == 1 && weapons[0] == CSW_KNIFE)
			knives++
	}
	if (knives >= 2)
		return
	for (new id = 1; id <= MaxClients; id++)
	{
		if (!is_user_alive(id))
			continue
		new weapons[32], num
		get_user_weapons(id, weapons, num)
		if (num != 1 || weapons[0] != CSW_KNIFE)
			continue
		new deaths = get_user_deaths(id)
		if (g_GGKnifeSaid[id] == deaths + 1)
			continue
		g_GGKnifeSaid[id] = deaths + 1
		new b = any_bot(id)
		if (b)
			want(b, "gg_leader", id, 0.5)
		return
	}
}

// No nav for this map yet: the bots are learning it, and wander meanwhile
public task_nav_hint()
{
	new map[32]
	get_mapname(map, charsmax(map))
	if (!file_exists(fmt("maps/%s.nav", map), true))
		client_print(0, print_chat, "%L", LANG_PLAYER, "BC_LEARNING")
}

// A person shooting a teammate bot (friendly fire on): it says something, more each time
// ("?", then "stop", then "wtf stop shooting me"), and after the third steps out of the way.
// The tilted and the cold say it sooner. It never shoots back
public fw_ff_post(victim, inflictor, attacker, Float:damage, bits)
{
	// a bot that hit an enemy who's still up and hurt: "he's lit" to its team (now and then,
	// the chattier and team-minded more; once a life for each enemy)
	if (1 <= attacker <= MaxClients && attacker != victim && is_user_connected(attacker) && is_user_bot(attacker) && is_user_alive(attacker)
		&& is_user_alive(victim) && !teams_off() && get_user_team(attacker) != get_user_team(victim) && damage > 0.0)
	{
		new hp = get_user_health(victim)
		if (hp < 50 && !g_HurtCalled[victim])
		{
			g_HurtCalled[victim] = true
			copy(g_CtxPlace, charsmax(g_CtxPlace), g_Place[victim])
			formatex(g_CtxHp, charsmax(g_CtxHp), "%d", hp < 10 ? 1 : (hp / 10) * 10)
			want(attacker, "callout_hurt", victim, 0.3, random_float(0.4, 1.2), 0, true)
			g_CtxPlace[0] = g_CtxHp[0] = 0
		}
		return
	}
	if (!(1 <= attacker <= MaxClients) || attacker == victim || !is_user_connected(attacker) || is_user_bot(attacker)
		|| !is_user_connected(victim) || !is_user_bot(victim) || teams_off() || get_user_team(attacker) != get_user_team(victim) || damage <= 0.0)
		return
	new Float:now = get_gametime()
	if (now - g_FFAt[victim][attacker] > 20.0)
		g_FF[victim][attacker] = 0
	g_FFAt[victim][attacker] = now
	new n = ++g_FF[victim][attacker]
	new bool:short = has_persona(victim, "rtsHOo") || (LibraryExists("gm_people", LibType_Library) && people_get(victim, "temper") == 2)
	if (n == (short ? 1 : 2))
		want(victim, "ff_1", attacker, 0.7, random_float(0.3, 0.8))
	else if (n == (short ? 2 : 3))
		want(victim, "ff_2", attacker, 0.8, random_float(0.3, 0.8))
	else if (n == (short ? 3 : 5))
	{
		want(victim, "ff_3", attacker, 0.9, random_float(0.2, 0.6))
		// a step out of their way
		if (is_user_alive(victim) && cvar_exists("bot_ls_routes") && !g_SteeredMode)
		{
			new Float:me[3], Float:them[3], Float:to[3]
			pev(victim, pev_origin, me)
			pev(attacker, pev_origin, them)
			new Float:dx = me[0] - them[0], Float:dy = me[1] - them[1], Float:len = floatmax(floatsqroot(dx * dx + dy * dy), 1.0)
			to[0] = me[0] + dx / len * 140.0 + random_float(-40.0, 40.0)
			to[1] = me[1] + dy / len * 140.0 + random_float(-40.0, 40.0)
			to[2] = me[2]
			server_cmd("ls_bot %d goto %.0f %.0f %.0f", victim, to[0], to[1], to[2])
		}
	}
}

public plugin_end()
{
	g_MapEnding = true
	save_lastmap()
	for (new i = 1; i <= MaxClients; i++)
		if (g_AiState[i])
			ai_close(i)
	for (new i = 1; i <= MaxClients; i++)
		if (is_user_connected(i) && !is_user_bot(i))
			remember_all(i)
	if (g_Vault != INVALID_HANDLE)
	{
		// faces not seen for two months are forgotten
		nvault_prune(g_Vault, 0, get_systime() - 60 * 86400)
		nvault_close(g_Vault)
	}
}

// The clan tag in a name, as the clan's letters ("WoW" for "~WoW~ Squishy"): a first
// word wrapped in symbols ("[XyZ] Name", "~WoW~ Name", "|LoL| Name", "=DD= yuki",
// "<<OGs>> Munch"), or a short word before a bar ("GG | Phantom", "XyZ|Name")
clan_of(id, tag[], len)
{
	tag[0] = 0
	new name[32], bare[32]
	get_user_name(id, name, charsmax(name))
	trim(name)
	// the clan is the tag the shared rules take off ("-=[CoC]=- Bob": CoC); "(1)" and
	// other numbers aren't a clan, and neither is a name that's only decorated
	ls_bare_name(name, bare, charsmax(bare))
	if (equal(bare, name))
		return
	new at = contain(name, bare), k, bool:letters
	for (new i = 0; name[i] && k < len; i++)
	{
		if (at >= 0 && i >= at && i < at + strlen(bare))
			continue
		if (isalnum(name[i]))
		{
			tag[k++] = name[i]
			if (isalpha(name[i]))
				letters = true
		}
	}
	tag[k] = 0
	if (strlen(tag) < 2 || !letters)
		tag[0] = 0
}

// A name without its clan tag, by the bot brain's rules (LsBareName in cs_bot_ls.cpp; every
// plugin uses this same copy, so a regular is the same person to all of them): a bracketed
// tag at the start or the end ([TAG], (TAG), {TAG}, <TAG>, |TAG|, -=TAG=-) goes, twice over,
// so "-=[CoC]=- Bob", "[FX]Dave", "(1)Dave" and "Dave |AX|" are Bob and Dave. A bar inside
// a name ("GG | Glacier") is left alone. A name that's all tag stays as it is
ls_bare_name(const name[], out[], len)
{
	new const opens[] = "[({<|", closes[] = "])}>|"
	new n = strlen(name), a = 0, b = n
	for (new pass = 0; pass < 2; pass++)
	{
		// leading
		while (a < b && name[a] == ' ')
			a++
		new o = a < b ? ls_char_in(opens, name[a]) : -1
		if (o >= 0)
		{
			for (new k = a + 1; k < b; k++)
				if (name[k] == closes[o])
				{
					a = k + 1
					break
				}
		}
		else if (b - a > 4 && name[a] == '-' && name[a + 1] == '=')
		{
			for (new k = a + 2; k + 1 < b; k++)
				if (name[k] == '=' && name[k + 1] == '-')
				{
					a = k + 2
					break
				}
		}
		// trailing
		while (b > a && name[b - 1] == ' ')
			b--
		new c = b > a ? ls_char_in(closes, name[b - 1]) : -1
		if (c >= 0)
		{
			for (new k = b - 2; k >= a; k--)
				if (name[k] == opens[c])
				{
					b = k
					break
				}
		}
	}
	if (b <= a)
	{
		a = 0
		b = n
	}
	new m = min(b - a, len)
	for (new i = 0; i < m; i++)
		out[i] = name[a + i]
	out[m] = 0
	trim(out)
	return m
}

ls_char_in(const set[], ch)
{
	for (new i = 0; set[i]; i++)
		if (set[i] == ch)
			return i
	return -1
}

bool:clanmates(a, b)
{
	if (a == b || !is_user_connected(a) || !is_user_connected(b))
		return false
	new ta[16], tb[16]
	clan_of(a, ta, charsmax(ta))
	clan_of(b, tb, charsmax(tb))
	return ta[0] && equali(ta, tb)
}

// A bot clanmate of `id` (on its team if `team` is set), or 0
clanmate_bot(id, bool:sameteam)
{
	new list[32], n
	for (new i = 1; i <= MaxClients; i++)
		if (i != id && is_user_connected(i) && is_user_bot(i) && clanmates(i, id) && (!sameteam || get_user_team(i) == get_user_team(id)))
			list[n++] = i
	return n ? list[random(n)] : 0
}

// The playstyle personalities (an AWPer, a rusher, a camper...), picked on a roll of their
// own (NEW_SHARE per 1000 bots) so adding them left every other regular's personality as it
// was. Letters and weights; Z is the clutch hero, K wants the admin (the rule enforcer)
new const NEW_KINDS[] = "aeg4567l89vyZK"
new const NEW_WEIGHT[] = { 25, 30, 10, 25, 10, 8, 6, 15, 15, 6, 10, 8, 8, 10 }
#define NEW_SHARE 170

// From the name, so the same regular always has the same personality. New players
// in the Newbie lobby style are more often new to the game too.
persona_of(id)
{
	// gm_people: the archetype says which of the old personalities this person acts as
	if (LibraryExists("gm_people", LibType_Library))
	{
		new l = people_letter(id)
		new at = l ? contain(PERSONAS, fmt("%c", l)) : -1
		if (at >= 0)
			return at
	}
	new name[32], h = 7
	get_user_name(id, name, charsmax(name))
	for (new i = 0; name[i]; i++)
		h = (h * 31 + name[i]) & 0xFFFFFF
	// the playstyle roll, from another mix of the name
	new h2 = 2166136261
	for (new i = 0; name[i]; i++)
		h2 = ((h2 ^ name[i]) * 16777619) & 0x7FFFFFFF
	if ((h2 / 13) % 1000 < NEW_SHARE && get_cvar_num("gm_botstyle") != 4)
	{
		new total
		for (new i = 0; i < sizeof NEW_WEIGHT; i++)
			total += NEW_WEIGHT[i]
		new r = (h2 / 13001) % total
		for (new i = 0; i < sizeof NEW_WEIGHT; i++)
		{
			if (r < NEW_WEIGHT[i])
				return contain(PERSONAS, fmt("%c", NEW_KINDS[i]))
			r -= NEW_WEIGHT[i]
		}
	}
	if (get_cvar_num("gm_botstyle") == 4 && h % 3 == 0)
		return 5
	// weighted: plain players are common, gimmicks rare
	new total
	for (new i = 0; i < sizeof WEIGHT; i++)
		total += WEIGHT[i]
	new r = h % total
	for (new i = 0; i < sizeof WEIGHT; i++)
	{
		if (r < WEIGHT[i])
			return i
		r -= WEIGHT[i]
	}
	return 0
}

// A bot's own habits, from its name (a different mix of the name than its personality)
habits_of(id)
{
	new name[32], h = 2166136261
	get_user_name(id, name, charsmax(name))
	for (new i = 0; name[i]; i++)
		h = (h ^ name[i]) * 16777619
	h &= 0x7FFFFFFF
	g_Laugh[id] = h % LAUGHS_ANYONE
	g_Word[id] = (h / 7) % sizeof WORDS
	g_Emote[id] = (h / 31) % sizeof EMOTES
	g_TextSpeak[id] = (h / 101) % 3 == 0
	g_Typos[id] = (h / 211) % 15             // percent
	g_Shouty[id] = (h / 401) % 4 == 0 ? 8 : 1
	// a few people do most of the talking: most say little, some a lot
	new tier = (h / 977) % 100
	g_Chatty[id] = tier < 45 ? 0.15 : tier < 75 ? 0.6 : tier < 93 ? 1.5 : 3.0
	// with gm_people the talk trait does most of the spreading: gentler steps here
	if (LibraryExists("gm_people", LibType_Library))
		g_Chatty[id] = tier < 45 ? 0.5 : tier < 75 ? 0.8 : tier < 93 ? 1.2 : 1.7
	new p = PERSONAS[g_Persona[id]]
	if (p == 'x' && g_Laugh[id] < 6)
		g_Laugh[id] = LAUGHS_ANYONE + (h % 6)   // kkkk, jajaja, mdr, www, 555, kek
	// gm_people: where they're from shows in the laugh; kids type like kids
	if (LibraryExists("gm_people", LibType_Library))
	{
		switch (people_get(id, "region"))
		{
			case 6: g_Laugh[id] = LAUGHS_ANYONE      // br: kkkk
			case 9: g_Laugh[id] = LAUGHS_ANYONE + 1  // es: jajaja
			case 7: if (h % 2) g_Laugh[id] = LAUGHS_ANYONE + 2   // fr: mdr, half of them
		}
		new age = people_get(id, "age")
		if (age == 0)
		{
			g_TextSpeak[id] = true
			g_Typos[id] += 5
		}
		else if (age == 3)
		{
			g_TextSpeak[id] = false
			g_Typos[id] = g_Typos[id] / 2
		}
	}
	if (p == 'k')
		g_TextSpeak[id] = true
}

bool:has_persona(id, const letters[])
{
	if (letters[0] == '*')
		return true
	// (English that isn't its first language: the x lines fit it)
	if (g_SpeakX && contain(letters, "x") != -1)
		return true
	return contain(letters, fmt("%c", PERSONAS[g_Persona[id]])) != -1
}

// How a bot is doing, as the mood marks lines can carry: - tilted or losing (short, salty),
// + on a streak or winning (cocky, relaxed), ^ just joined (polite), = knows the person it's
// talking to (casual; `other`, a person)
mood_of(id, other, out[], len)
{
	out[0] = 0
	new team = get_user_team(id)
	new diff = get_user_frags(id) - get_user_deaths(id)
	new bool:losing = team >= 1 && team <= 2 && g_LoseRun[team] >= 3
	new bool:winning = team >= 1 && team <= 2 && g_WinRun[team] >= 3
	if (g_DeathRow[id] >= 3 || losing || diff <= -6)
		add(out, len, "-")
	else if (g_RoundKills[id] >= 2 || winning || diff >= 8)
		add(out, len, "+")
	if (get_gametime() - g_JoinedAt[id] < 150.0)
		add(out, len, "^^")
	if (other && is_user_connected(other) && !is_user_bot(other))
	{
		new k, d, day
		if ((recall(id, other, k, d, day) && day < today()) || g_KilledBy[id][other] + g_KilledBy[other][id] >= 6)
			add(out, len, "=")
	}
}

// Fights in the last few seconds: no time to type
bool:in_combat(id)
{
	return get_gametime() - g_FightAt[id] < 5.0
}

// ... or an enemy in view right now (gm_humanbots knows), or danger around it: gunfire,
// someone hurt close by, an enemy seen a moment ago (gm_botfun knows)
bool:fighting(id)
{
	return in_combat(id) || bot_target(id) != 0 || bot_danger(id)
}

// Deathmatch-type play: no teams underneath, bots respawning (bot_deathmatch), the deathmatch
// and Gun Game modes
bool:dm_like()
{
	static pBotDm = -1
	if (pBotDm < 0)
		pBotDm = get_cvar_pointer("bot_deathmatch")
	return g_DmMode || teams_off() || (pBotDm && get_pcvar_num(pBotDm) != 0)
}

// No teams underneath (Gun Game, free for all: mp_freeforall): everyone is against everyone
bool:teams_off()
{
	static pFfa
	if (!pFfa)
		pFfa = get_cvar_pointer("mp_freeforall")
	return pFfa && get_pcvar_num(pFfa) != 0
}

// What only makes sense with teams: teamkills and friendly fire, teammates, the team's score,
// the last one alive for the team, callouts, someone in the way
// Teabagged: the killer crouching three times or more within 150 units of the body in the
// 5 s after the kill. The bot it was done to says something (it's dead: everyone sees it) and
// remembers it as an insult (gm_people)
new g_TbagKiller[33], g_TbagDucks[33], bool:g_TbagDown[33], Float:g_TbagAt[33], Float:g_TbagBody[33][3]

watch_tbag(victim, killer)
{
	g_TbagKiller[victim] = killer
	g_TbagDucks[victim] = 0
	g_TbagDown[victim] = (pev(killer, pev_flags) & FL_DUCKING) != 0
	g_TbagAt[victim] = get_gametime()
	pev(victim, pev_origin, g_TbagBody[victim])
	remove_task(TASK_TBAG + victim)
	set_task(0.1, "task_tbag", TASK_TBAG + victim, _, _, "b")
}

public task_tbag(tid)
{
	new victim = tid - TASK_TBAG
	new killer = g_TbagKiller[victim]
	if (!is_user_connected(victim) || !is_user_bot(victim) || !is_user_alive(killer) || get_gametime() - g_TbagAt[victim] > 5.0)
	{
		remove_task(tid)
		return
	}
	new Float:at[3]
	pev(killer, pev_origin, at)
	new bool:down = (pev(killer, pev_flags) & FL_DUCKING) != 0
	if (down && !g_TbagDown[victim] && get_distance_f(at, g_TbagBody[victim]) < 150.0)
		g_TbagDucks[victim]++
	g_TbagDown[victim] = down
	if (g_TbagDucks[victim] >= 3)
	{
		remove_task(tid)
		want(victim, "death_tbag", killer, 0.75)
		if (LibraryExists("gm_people", LibType_Library))
			people_note(victim, killer, "insult")
	}
}

// Where the enemy is only matters where a team plays for a place: bombs, hostages and the modes played
// like them (pistols, Warcraft 3). Not in deathmatch or with one room or nothing to hold (Grenade War, the
// arenas), everyone against everyone, or where a mode's plugin runs the bots
bool:callouts_ok()
{
	if (teams_off() || dm_like() || g_SteeredMode)
		return false
	static const NONE[][] = { "grenadewar", "knife", "awp", "scoutz", "paintball", "fun", "br", "br_duo", "br_squads", "laststand" }
	for (new i = 0; i < sizeof NONE; i++)
		if (equal(g_ModeId, NONE[i]))
			return false
	return true
}

// A line that says where the enemy is, or how many, or how hurt ("1 t at b", "2 long", "theyre
// mid"), which the other side mustn't read. The model's own lines; the written callouts are
// always team chat
bool:tells_place(const text[])
{
	if (!g_Regex)
		return false
	static Regex:rx = REGEX_PATTERN_FAIL, bool:made
	new ret, err[64]
	if (!made)
	{
		made = true
		rx = regex_compile("\b(\d|one|two|three|four|five|both|all|couple|few)\s+((of them|guys?|ts?|cts?|enem\w+)\s+)?((is|are|still|just|was|were|pushing|coming|going|camping|hiding|rushing)\s+)*((at|in|on|from|near|to|by)\s+)?(the\s+)?(a(?=\s*([.,!?]|$|site))|b|mid|middle|long|short|cat|cats|catwalk|tunnels?|tuns?|upper|lower|doors?|ramp|pit|lobby|palace|apps|apartments|banana|halls?|window|heaven|bridge|site|(ct|t) spawn|spawn)\b(?!\s+(lot|bit|few|sec|min|kill|time))|\b(saw|see|spotted|hes|he's|he is|theyre|they're|they are|enemy)\s+(\w+\s+){0,3}(at|in|on|near|by)\s+(the\s+)?(a(?=\s*([.,!?]|$|site))|b|mid|long|short|cat|tunnels?|ramp|pit|palace|banana|site|(ct|t) spawn|spawn)\b|^^(a|b|mid|long|short|cat|ramp|(ct|t) spawn)\s*,?\s+(\d|one|two|three|hurt|lit|low)\b", ret, err, charsmax(err), "i")
		if (rx < REGEX_OK)
			log_amx("gm_ai_model: the callout check doesn't compile (%s)", err)
	}
	return rx >= REGEX_OK && regex_match_c(text, rx, ret) > 0
}

// Said with a place and no "at": "hes long", "theyre b", "awp mid" ("hes a noob" isn't one)
bool:tells_spot(const text[])
{
	if (!g_Regex)
		return false
	static Regex:rx = REGEX_PATTERN_FAIL, bool:made
	new ret, err[64]
	if (!made)
	{
		made = true
		rx = regex_compile("\b(hes|he's|he is|shes|theyre|they're|they are|they|last one|last guy|awp|awper|sniper|enemy|enemies|ts|cts)\s+((is|are|still|all|now|just|going|pushing|rushing|coming|camping|hiding|planting|prob|probably)\s+)*(to\s+)?(b|mid|middle|long|cat|catwalk|tunnels?|tuns|ramp|pit|palace|apps|apartments|banana|[ab] site|(ct|t) spawn|a(?=\s*([.,!?]|$)))\b(?!\s+(time|way|lot))", ret, err, charsmax(err), "i")
		if (rx < REGEX_OK)
			log_amx("gm_botchat: the place check doesn't compile (%s)", err)
	}
	return rx >= REGEX_OK && regex_match_c(text, rx, ret) > 0
}

// ---- where a bot's line goes: the one gate ------------------------------------------------
// Every line a bot says - written, the model's, one another plugin asks for (botchat_say), a dead one's
// shown to the living - comes through task_say and this: all chat, team chat or not said. Where the enemy is never goes
// to all chat, and callouts are only made in the modes that have them (callouts_ok)
enum { GATE_ALL, GATE_TEAM, GATE_DROP }

// callout: one of the callout sections; asked: the answer to "where are they"; place: the words
// tell one; own: the model's words, not a written line; teams, modeok: teams_off(), callouts_ok()
gate_rule(bool:callout, bool:asked, bool:place, bool:own, bool:team, bool:teams, bool:modeok)
{
	if (callout)
		return (teams && modeok) ? GATE_TEAM : GATE_DROP
	if (!asked && !place)
		return team ? GATE_TEAM : GATE_ALL
	if (team && teams)
		return GATE_TEAM
	// (with no teams, or no callouts, a written line that only sounds like a place is still said)
	if (!teams)
		return (asked || own) ? GATE_DROP : team ? GATE_TEAM : GATE_ALL
	return (own && !modeok) ? GATE_DROP : GATE_TEAM
}

chat_gate(const section[], const text[], bool:own, bool:team)
{
	// (Game Mode Studio's Bot Say: the mode's author picked all or team chat)
	if (equal(section, "mode_say"))
		return team ? GATE_TEAM : GATE_ALL
	// (Jailbreak: the sides talk to each other, and where anyone is is no secret)
	if (g_JailMode && !equal(section, "callout", 7) && !equal(section, "ghost"))
		return team ? GATE_TEAM : GATE_ALL
	return gate_rule(equal(section, "callout", 7) || equal(section, "ghost"), bool:equal(section, "r_where"),
		tells_place(text) || tells_spot(text), own, team, !teams_off(), callouts_ok())
}

bool:team_section(const section[])
{
	static const TEAM[][] = { "teamkill", "teamkilled", "r_sorry_tk", "r_ok_tk", "teammate_clutch", "losing_streak_team", "winning_streak_team",
		"support", "nice_shot", "spectating", "last_alive", "callout", "callout_low", "callout_vague", "callout_hurt", "ghost", "mate_fell", "comeback", "blocked", "in_my_way",
		"clan", "clan_avenge" }
	for (new i = 0; i < sizeof TEAM; i++)
		if (equal(section, TEAM[i]))
			return true
	// a teammate's praise for a person's kill (human_kill, _hs, _knife, _nade)
	return equal(section, "human_kill", 10) != 0
}

// Someone in the way: a bot pushing forward into a teammate in front of it (a doorway, a
// corridor) for a couple of seconds, or with a teammate between it and where it's shooting.
// Team modes only; each bot says it now and then at most
new g_Blocked[33], Float:g_BlockSaid[33], Float:g_WasMoving[33]
new bool:g_Spotted[33], Float:g_VagueSaid[33]   // an enemy in sight at the last look; when it last shouted one

public task_blocked()
{
	if (teams_off() || g_SteeredMode || g_Freeze || g_Career || !get_pcvar_num(g_pLevel))
		return
	new Float:now = get_gametime()
	for (new id = 1; id <= MaxClients; id++)
	{
		if (is_user_alive(id) && is_user_bot(id))
			spot_check(id, now)
		if (!is_user_alive(id) || !is_user_bot(id) || now < g_BlockSaid[id])
		{
			g_Blocked[id] = 0
			continue
		}
		new buttons = pev(id, pev_button)
		new Float:v[3], Float:me[3], Float:ang[3], Float:fwd[3]
		pev(id, pev_velocity, v)
		pev(id, pev_origin, me)
		pev(id, pev_v_angle, ang)
		angle_vector(ang, ANGLEVECTOR_FORWARD, fwd)
		new team = get_user_team(id)
		// a teammate in the line of fire
		if (buttons & IN_ATTACK)
		{
			new Float:eye[3], Float:end[3], Float:ofs[3]
			pev(id, pev_view_ofs, ofs)
			for (new i = 0; i < 3; i++)
			{
				eye[i] = me[i] + ofs[i]
				end[i] = eye[i] + fwd[i] * 1500.0
			}
			new tr = create_tr2()
			engfunc(EngFunc_TraceLine, eye, end, DONT_IGNORE_MONSTERS, id, tr)
			new hit = get_tr2(tr, TR_pHit)
			free_tr2(tr)
			if (hit >= 1 && hit <= MaxClients && hit != id && is_user_alive(hit) && get_user_team(hit) == team)
			{
				g_BlockSaid[id] = now + random_float(25.0, 60.0)
				want(id, "in_my_way", hit, 0.5)
				continue
			}
		}
		// pushing forward and going nowhere, or just stopped (a bot waits behind a teammate in
		// a doorway for a moment before it pushes): a teammate right in front
		new mate
		new Float:speed = floatsqroot(v[0] * v[0] + v[1] * v[1])
		new bool:stopped = speed < 40.0 && now - g_WasMoving[id] < 1.6 && now - g_RoundLiveAt > 8.0
		if (speed > 120.0)
			g_WasMoving[id] = now
		if (((buttons & IN_FORWARD) && speed < 40.0) || stopped)
		{
			for (new m = 1; m <= MaxClients && !mate; m++)
			{
				if (m == id || !is_user_alive(m) || get_user_team(m) != team)
					continue
				new Float:o[3], Float:d[3]
				pev(m, pev_origin, o)
				for (new i = 0; i < 3; i++)
					d[i] = o[i] - me[i]
				new Float:len = floatsqroot(d[0] * d[0] + d[1] * d[1])
				if (len < 72.0 && floatabs(d[2]) < 48.0 && (d[0] * fwd[0] + d[1] * fwd[1]) > 0.6 * len)
					mate = m
			}
		}
		if (!mate)
		{
			g_Blocked[id] = 0
			continue
		}
		// (just stopped behind them: said straight away, as people do; pushing: after a moment)
		if (++g_Blocked[id] >= 2 || stopped)
		{
			g_Blocked[id] = 0
			g_BlockSaid[id] = now + random_float(30.0, 90.0)
			want(id, "blocked", mate, 0.45)
		}
	}
}

// Someone just came into sight: now and then, on a pub, a bot shouts it in team chat without
// saying where ("THERE!", "one there"), mostly newer players (the lines lean on that). Not in
// a match (callouts there name the place), nor in deathmatch
spot_check(id, Float:now)
{
	new bool:sees = sees_enemy_now(id)
	new bool:fresh = sees && !g_Spotted[id]
	g_Spotted[id] = sees
	if (!fresh || now < g_VagueSaid[id] || match_like() || get_cvar_num("bot_deathmatch"))
		return
	g_VagueSaid[id] = now + random_float(60.0, 150.0)
	want(id, "callout_vague", 0, 0.08, random_float(0.2, 0.8), 0, true)
}

// An enemy in front of it and in plain sight (eyes to eyes), within 2000 units
bool:sees_enemy_now(id)
{
	new Float:eye[3], Float:ofs[3], Float:ang[3], Float:fwd[3]
	pev(id, pev_origin, eye)
	pev(id, pev_view_ofs, ofs)
	pev(id, pev_v_angle, ang)
	angle_vector(ang, ANGLEVECTOR_FORWARD, fwd)
	for (new i = 0; i < 3; i++)
		eye[i] += ofs[i]
	new team = get_user_team(id)
	new tr = create_tr2()
	new bool:seen
	for (new e = 1; e <= MaxClients && !seen; e++)
	{
		if (e == id || !is_user_alive(e) || get_user_team(e) == team)
			continue
		new Float:at[3], Float:d[3]
		pev(e, pev_origin, at)
		pev(e, pev_view_ofs, ofs)
		for (new i = 0; i < 3; i++)
		{
			at[i] += ofs[i]
			d[i] = at[i] - eye[i]
		}
		new Float:len = vector_length(d)
		if (len > 2000.0 || len < 1.0 || (d[0] * fwd[0] + d[1] * fwd[1] + d[2] * fwd[2]) < 0.6 * len)
			continue
		engfunc(EngFunc_TraceLine, eye, at, IGNORE_MONSTERS, id, tr)
		new Float:frac
		get_tr2(tr, TR_flFraction, frac)
		seen = frac >= 1.0
	}
	free_tr2(tr)
	return seen
}

// The enemy a bot has in view (gm_humanbots knows; 0 none, or it isn't there)
bot_target(id)
{
	return (g_HumanBots && !g_NoTargetNative) ? hb_bot_target(id) : 0
}

// Danger around it: gunfire, someone hurt close by, an enemy seen lately (gm_botfun knows)
bool:bot_danger(id)
{
	return g_BotFun && !g_NoDangerNative && bf_danger(id)
}

// Played like a match: a match, match mode, the Matchmaking style on Classic. Chat is sparse
bool:match_like()
{
	new phase = get_cvar_num("gm_scrim_phase")
	return (phase > 0 && phase < 5) || g_MatchMode || (g_ClassicMode && get_cvar_num("gm_botstyle") == 2)
}

// Standing there afk (gm_humanbots): nobody at the keyboard to type
bool:bot_afk(id)
{
	return g_HumanBots && !g_NoAfkNative && is_user_alive(id) && hb_bot_afk(id)
}

// ---- deciding to say something ---------------------------------------------------------

personality_cvar()
{
	g_pPersonality = get_cvar_pointer("gm_personality")
}

// gm_personality as a factor: 0.0 (bots keep to themselves) to 2.0 (chatty), 1.0 without it
Float:personality()
{
	if (!g_pPersonality)
		personality_cvar()
	if (!g_pPersonality)
		return 1.0
	return float(clamp(get_pcvar_num(g_pPersonality), 0, 200)) / 100.0
}

Float:level_mult()
{
	switch (get_pcvar_num(g_pLevel))
	{
		case 1: return 0.3
		case 3: return 3.2
	}
	return 1.0
}

// gaps get longer as personality goes down (x1.5 at 0) and shorter as it goes up (x0.5 at 200)
Float:gap_mult()
{
	return 1.5 - 0.5 * personality()
}

Float:global_gap()
{
	new Float:g
	switch (get_pcvar_num(g_pLevel))
	{
		case 1: g = 30.0
		case 3: g = 2.0
		default: g = 7.0
	}
	// deathmatch: everyone dies all the time, so the gap between anyone's lines is longer
	return g * gap_mult() * (dm_like() ? 1.5 : 1.0)
}

Float:bot_gap()
{
	new Float:g
	switch (get_pcvar_num(g_pLevel))
	{
		case 1: g = 120.0
		case 3: g = 14.0
		default: g = 35.0
	}
	return g * gap_mult()
}

// A bot might say a line from `section` about `other`, with the chance `base`
// (before the chattiness setting, gm_personality and its own personality). chain > 0: a
// reply. Answers to people go through answer() instead.
// The lobby mood (gm_mood, from gm_people; the app's Lobby mood): in a toxic lobby the
// trash talk, rage, hack accusations and blaming come up far more and the nice things less;
// in a friendly one the other way round. Normal: as the people are
// The lobby mood: gm_people's (one rule for every plugin), else gm_mood's own
lobby_mood()
{
	if (LibraryExists("gm_people", LibType_Library))
		return people_mood()
	new p = get_cvar_pointer("gm_mood")
	new m = p ? clamp(get_pcvar_num(p), 0, 2) : 1
	// (a LAN party is friends: friendly unless the lobby's set to something else)
	return m == 1 && get_cvar_num("gm_botstyle") == 9 ? 0 : m
}

// Rage, tilt, trash talk and the like (the lobby's mood scales these)
bool:toxic_section(const section[])
{
	static const TOXIC[][] = { "rage", "ragequit", "tilt", "r_hack", "t_hack", "r_trash", "r_noob", "t_noob", "r_ez", "t_ez",
		"nemesis", "nemesis_won", "r_camping", "t_camping", "voice_rage", "voice_spam", "teamkilled", "death_wallbang",
		"r_wtf", "r_lucky_back", "losing_streak_team", "in_my_way", "blocked", "human_camping", "human_awp", "r_kys_no" }
	for (new i = 0; i < sizeof TOXIC; i++)
		if (equal(section, TOXIC[i]))
			return true
	return false
}

Float:mood_factor(const section[])
{
	// insults and gloating: "Bots can be rude" off (gm_hb_disrespect, the default) is a cap
	// whatever the mood (rare, never gone: people do say it); on, the mood scales them
	static const INSULT[][] = { "r_trash", "r_noob", "t_noob", "r_ez", "t_ez", "r_camping", "t_camping", "nemesis", "nemesis_won", "r_kys_no" }
	new bool:insult
	for (new i = 0; i < sizeof INSULT; i++)
		if (equal(section, INSULT[i]))
			insult = true
	if (insult && !rude_on())
		return 0.15
	// complaining, tilt, rage and hack accusations: the mood (no setting caps a sore loser)
	static const TOXIC[][] = { "rage", "ragequit", "tilt", "r_hack", "t_hack", "r_trash", "r_noob", "t_noob", "r_ez", "t_ez",
		"nemesis", "nemesis_won", "r_camping", "t_camping", "voice_rage", "voice_spam", "teamkilled", "death_wallbang",
		"r_wtf", "r_lucky_back", "losing_streak_team", "in_my_way", "blocked" }
	static const NICE[][] = { "nice_shot", "r_gg", "t_gg", "r_gl", "t_gl", "r_np", "r_ns_thanks", "support", "r_nice_from_human",
		"t_nice_from_human", "r_sorry", "t_sorry", "teammate_clutch", "greet", "welcome", "r_hi", "t_hi", "map_end", "drop_give", "gift_ty" }
	new mood = lobby_mood()
	if (mood == 1)
		return 1.0
	for (new i = 0; i < sizeof TOXIC; i++)
		if (equal(section, TOXIC[i]))
			return mood == 2 ? 2.2 : 0.3
	for (new i = 0; i < sizeof NICE; i++)
		if (equal(section, NICE[i]))
			return mood == 2 ? 0.6 : 1.6
	return 1.0
}

// The bot style's own chattiness: a LAN party never shuts up, the old-timers rarely talk
Float:style_chat()
{
	switch (get_cvar_num("gm_botstyle"))
	{
		case 9: return 1.6
		case 10: return 0.45
	}
	return 1.0
}

// "Bots can be rude" (gm_hb_disrespect, gm_humanbots' setting; off by default)
bool:rude_on()
{
	static p
	if (!p)
		p = get_cvar_pointer("gm_hb_disrespect")
	return p && get_pcvar_num(p) != 0
}

want(id, const section[], other, Float:base, Float:delay = -1.0, chain = 0, bool:team = false)
{
	if (!id || !is_user_connected(id) || !is_user_bot(id) || g_Career || !get_pcvar_num(g_pLevel) || bot_afk(id))
		return
	if (teams_off() && team_section(section))
		return
	if (equal(section, "callout", 7) && !callouts_ok())
		return
	new Float:now = get_gametime()
	if (!chain && (now < g_NextAny || now < g_NextBot[id] || rate_capped(now)))
		return
	if (bot_capped(id, now))
		return
	// at gm_personality 0 this is 0: bots only answer people and say gg. Who the bot is and the
	// lobby's mood boost rage, tilt and trash talk three times at most
	new Float:boost = personality() * CHATTY[g_Persona[id]] * g_Chatty[id] * talk_factor(id) * mood_factor(section)
	if (toxic_section(section))
		boost = floatmin(boost, 3.0)
	// a friend of yours says more of what's aimed at you (inside the caps above)
	if (friend_to_you(id, other))
		boost *= 1.8
	if (random_float(0.0, 1.0) > base * level_mult() * boost * phase_factor(id, section)
		* ((match_like() && !equal(section, "callout", 7)) ? 0.4 : 1.0) * style_chat())
		return
	new text[LANG_LINE]
	g_CtxOther = other
	new bool:ok = pick_line(id, section, text, charsmax(text), false, chain > 0)
	// deathmatch: quick reactions ("ns", "wtf", "again?"); up to three tries for a short one,
	// and a long one only now and then
	if (ok && dm_like())
	{
		for (new t = 0; t < 3 && ok && strlen(text) > 24; t++)
			ok = pick_line(id, section, text, charsmax(text), false, chain > 0)
		if (ok && strlen(text) > 24 && random_num(1, 100) <= 70)
			ok = false
	}
	g_CtxOther = 0
	if (!ok)
		return
	// a reply someone asked for: said, not bid for
	if (chain)
	{
		queue(id, other, text, chain, team, delay, section)
		return
	}
	offer(id, other, text, section, delay, team)
}

offer(id, other, const text[], const section[], Float:delay, bool:team)
{
	if (g_OfferCount >= MAX_OFFERS)
		return
	new o = g_OfferCount++
	g_OfferBot[o] = id
	g_OfferOther[o] = other
	copy(g_OfferText[o], charsmax(g_OfferText[]), text)
	g_OfferLang[o] = g_PickLang
	g_PickLang = 0
	copy(g_OfferBase[o], charsmax(g_OfferBase[]), g_PickBase)
	copy(g_OfferCond[o], charsmax(g_OfferCond[]), g_PickCond)
	copy(g_OfferSec[o], charsmax(g_OfferSec[]), section)
	g_OfferTeam[o] = team
	g_OfferDelay[o] = delay
	// a more specific line, and a chattier bot, bid higher; luck decides the rest
	g_OfferBid[o] = (1.0 + 0.5 * float(g_PickScore)) * CHATTY[g_Persona[id]] * floatsqroot(floatmax(g_Chatty[id], 0.15)) * random_float(0.5, 1.5)
	// (a friend's line to you wins the moment more often)
	if (friend_to_you(id, other))
		g_OfferBid[o] *= 1.5
	if (!task_exists(TASK_DIRECTOR))
		set_task(0.15, "task_director", TASK_DIRECTOR)
}

public task_director()
{
	new n = g_OfferCount
	g_OfferCount = 0
	if (!n)
		return
	new said[3], count
	// one speaks; a second now and then, a third almost never
	static const Float:MORE[] = { 1.0, 0.25, 0.05 }
	static const Float:MORE3[] = { 1.0, 0.5, 0.2 }
	new bool:busy = get_pcvar_num(g_pLevel) >= 3
	for (new turn = 0; turn < 3; turn++)
	{
		if (turn && (random_float(0.0, 1.0) >= (busy ? MORE3[turn] : MORE[turn]) || rate_capped(get_gametime())))
			break
		new best = -1
		for (new o = 0; o < n; o++)
		{
			if (g_OfferBid[o] <= 0.0 || !is_user_connected(g_OfferBot[o]))
				continue
			new bool:spoke
			for (new k = 0; k < count; k++)
				if (g_OfferBot[said[k]] == g_OfferBot[o])
					spoke = true
			if (!spoke && (best < 0 || g_OfferBid[o] > g_OfferBid[best]))
				best = o
		}
		if (best < 0)
			break
		commit_line(g_OfferBot[best], g_OfferBase[best], g_OfferCond[best])
		// the others type after the first, not over it
		new Float:delay = g_OfferDelay[best]
		if (turn)
			delay = (delay < 0.0 ? typing_time(g_OfferText[best]) : delay) + random_float(1.0, 3.0) * float(turn)
		g_PickLang = g_OfferLang[best]
		queue(g_OfferBot[best], g_OfferOther[best], g_OfferText[best], 0, g_OfferTeam[best], delay, g_OfferSec[best])
		cap_count(get_gametime())
		g_OfferBid[best] = 0.0
		said[count++] = best
	}
}

// A line's theme (THEME_REST), or -1
theme_of(const text[])
{
	new low[128]
	copy(low, charsmax(low), text)
	strtolower(low)
	for (new w = 0; w < sizeof THEME_WORD; w++)
		if (word_in(low, THEME_WORD[w]))
			return THEME_ID[w]
	return -1
}

line_hash(const text[])
{
	new h = 5381
	for (new i = 0; text[i]; i++)
	{
		new c = text[i]
		if (c >= 'A' && c <= 'Z')
			c += 32
		h = ((h << 5) + h + c) & 0x7FFFFFFF
	}
	return h ? h : 1
}

bool:said_lately(h)
{
	for (new i = 0; i < RECENT; i++)
		if (g_Recent[i] == h)
			return true
	return false
}

// "?", "idk", "ya" and the like: fine now and then, robotic when they keep coming
bool:is_filler(const text[])
{
	static const FILLER[][] = { "?", "??", "idk", "ya", "k", "hm", "hm?", "huh", "dunno", "wat", "what", "yep", "nope", "idk lol" }
	new t[16]
	copy(t, charsmax(t), text)
	trim(t)
	for (new i = 0; i < sizeof FILLER; i++)
		if (equali(t, FILLER[i]))
			return true
	return false
}

// A line asking for game state ({place}, {weapon}...) only when that's known now
bool:ctx_ok(const text[])
{
	if (contain(text, "{") == -1)
		return true
	if (contain(text, "{place}") != -1 && !g_CtxPlace[0])
		return false
	if (contain(text, "{weapon}") != -1 && !g_CtxWeapon[0])
		return false
	if (contain(text, "{carrier}") != -1 && !g_CtxCarrier[0])
		return false
	if (contain(text, "{hs}") != -1 && !g_CtxHs)
		return false
	if (contain(text, "{timeleft}") != -1 && get_timeleft() <= 0)
		return false
	if ((contain(text, "{money}") != -1 && !g_CtxMoney[0]) || (contain(text, "{gun}") != -1 && !g_CtxGun[0])
		|| (contain(text, "{hp}") != -1 && !g_CtxHp[0]) || (contain(text, "{left}") != -1 && !g_CtxLeft[0])
		|| (contain(text, "{ago}") != -1 && !g_CtxAgo[0]) || (contain(text, "{site}") != -1 && !g_CtxSite[0])
		|| (contain(text, "{kills}") != -1 && !g_CtxKills[0]))
		return false
	if (contain(text, "{nextmap}") != -1)
	{
		new next[32]
		next_map(next, charsmax(next))
		if (!next[0])
			return false
	}
	return true
}

bool:uses_state(const text[])
{
	return contain(text, "{place}") != -1 || contain(text, "{weapon}") != -1 || contain(text, "{carrier}") != -1
		|| contain(text, "{us}") != -1 || contain(text, "{diff}") != -1 || contain(text, "{timeleft}") != -1
		|| contain(text, "{nextmap}") != -1 || contain(text, "{hs}") != -1 || contain(text, "{money}") != -1
		|| contain(text, "{gun}") != -1 || contain(text, "{hp}") != -1 || contain(text, "{left}") != -1
		|| contain(text, "{ago}") != -1 || contain(text, "{site}") != -1 || contain(text, "{kills}") != -1
}

// The game state in a line, as people would put it ("b", "deag", "7 5", "3 min")
fill_state(id, text[], len)
{
	if (contain(text, "{") == -1)
		return
	replace_string(text, len, "{place}", g_CtxPlace)
	replace_string(text, len, "{weapon}", g_CtxWeapon)
	replace_string(text, len, "{carrier}", g_CtxCarrier)
	// (the bits in English words, in the line's language: [_fmt] in its style file)
	new lang = g_PickLang, bit[48]
	lang_fmt(lang, "_fmt", "hs", bit, charsmax(bit), "hs")
	replace_string(text, len, "{hs}", bit)
	replace_string(text, len, "{money}", g_CtxMoney)
	if (lang > 0 && contain(g_CtxGun, " and ") != -1)
	{
		new gun[48], and[24]
		copy(gun, charsmax(gun), g_CtxGun)
		lang_fmt(lang, "_fmt", "and", and, charsmax(and), "and")
		replace_string(gun, charsmax(gun), " and ", fmt(" %s ", and))
		replace_string(text, len, "{gun}", gun)
	}
	else
		replace_string(text, len, "{gun}", g_CtxGun)
	replace_string(text, len, "{hp}", g_CtxHp)
	replace_string(text, len, "{left}", g_CtxLeft)
	if (lang > 0 && contain(text, "{ago}") != -1)
	{
		// "just now", "15 sec ago", "a min ago", "3 min ago" (ago_text)
		new n = str_to_num(g_CtxAgo)
		if (equal(g_CtxAgo, "just now"))
			lang_fmt(lang, "_fmt", "just_now", bit, charsmax(bit), g_CtxAgo)
		else if (equal(g_CtxAgo, "a min ago"))
			lang_fmt(lang, "_fmt", "a_min_ago", bit, charsmax(bit), g_CtxAgo)
		else if (contain(g_CtxAgo, "sec") != -1)
			lang_fmt_num(lang, "sec_ago", n, bit, charsmax(bit), "# sec ago")
		else if (contain(g_CtxAgo, "min") != -1)
			lang_fmt_num(lang, "min_ago", n, bit, charsmax(bit), "# min ago")
		else
			copy(bit, charsmax(bit), g_CtxAgo)
		replace_string(text, len, "{ago}", bit)
	}
	else
		replace_string(text, len, "{ago}", g_CtxAgo)
	replace_string(text, len, "{site}", g_CtxSite)
	replace_string(text, len, "{kills}", g_CtxKills)
	new team = get_user_team(id)
	if (team == 1 || team == 2)
	{
		new us = g_Score[team], them = g_Score[3 - team]
		replace_string(text, len, "{us}", fmt("%d", us))
		replace_string(text, len, "{them}", fmt("%d", them))
		replace_string(text, len, "{diff}", fmt("%d", abs(us - them)))
	}
	if (contain(text, "{timeleft}") != -1)
	{
		new left = get_timeleft(), when[32]
		if (left >= 90)
			lang_fmt_num(lang, "min", (left + 30) / 60, when, charsmax(when), "# min")
		else if (left >= 45)
			lang_fmt_num(lang, "min", 1, when, charsmax(when), "# min")
		else
			lang_fmt_num(lang, "sec", max(left, 5), when, charsmax(when), "# sec")
		replace_string(text, len, "{timeleft}", when)
	}
	if (contain(text, "{nextmap}") != -1)
	{
		new next[32]
		next_map(next, charsmax(next))
		replace_string(text, len, "{nextmap}", next)
	}
}

// A map's name as people say it: "dust2" for de_dust2
casual_map(const map[], out[], len)
{
	new at = 0
	if (strlen(map) > 3 && map[2] == '_')
		at = 3
	copy(out, len, map[at])
}

// The next map (nextmap.amxx / gm_extras put it in amx_nextmap), as people say it; "" if
// unknown or this one again
next_map(out[], len)
{
	out[0] = 0
	if (!get_cvar_pointer("amx_nextmap"))
		return
	new next[32], map[32]
	get_cvar_string("amx_nextmap", next, charsmax(next))
	get_mapname(map, charsmax(map))
	if (!next[0] || equali(next, map) || containi(next, "[") != -1)
		return
	casual_map(next, out, len)
}

// A line from `section` for this bot: the lines whose conditions it meets (anyone's (*),
// its personality's, its mood's, and the rules' key=value conditions: docs/bot-people.md),
// the most specific first, now and then one less specific so it isn't always the same line.
// Not one said lately, not a theme that's resting, and only lines whose game state is
// known; lines with game state in them come up more.
// answer: answering a person, so a fitting line beats a fresh one
// commit false: the director decides later whether it's said (commit_line)
bool:pick_line(id, const section[], text[], len, bool:answer = false, bool:commit = true)
{
	// in the language it speaks to this one (its own, or the other's when it speaks that); a
	// section that language doesn't have, or has nothing fitting in, is said in English
	new l = speak_lang(id, g_CtxOther)
	new bool:x = g_SpeakX
	if (l > 0)
	{
		new Array:ll = lang_list(l, section)
		g_PickLang = l
		if (ll != Invalid_Array && pick_from(id, ll, section, text, len, answer, commit))
			return true
		// (English for it now: lines for people it isn't the first language of come up more)
		x = true
	}
	new Array:list
	if (!TrieGetCell(g_Sections, section, list))
		return false
	g_PickLang = 0
	g_SpeakX = x && g_Lang[id] != 0
	new bool:ok = pick_from(id, list, section, text, len, answer, commit)
	g_SpeakX = false
	return ok
}

bool:pick_from(id, Array:list, const section[], text[], len, bool:answer, bool:commit)
{
	new n = ArraySize(list)
	if (!n)
		return false
	new Float:p = personality(), Float:now = get_gametime()
	new mood[8]
	mood_of(id, g_CtxOther, mood, charsmax(mood))
	static raw[LANG_LINE], cond[96], Float:cw[MAX_CANDIDATES], cs[MAX_CANDIDATES], ci[MAX_CANDIDATES]
	new cn, best = -1, fallback = -1, fseen
	for (new i = 0; i < n; i++)
	{
		ArrayGetString(list, i, raw, charsmax(raw))
		new bar = contain(raw, "|")
		copy(cond, min(bar, charsmax(cond)), raw)
		new body = bar + 1
		new h = line_hash(raw[body]), score
		new Float:w = line_weight(id, g_CtxOther, cond, mood, p, h, score)
		if (w <= 0.0 || !ctx_ok(raw[body]))
			continue
		// ("@" lines are team chat; with no teams the game sends say_team to everyone)
		if (raw[body] == '@' && teams_off())
			continue
		if (uses_state(raw[body]))
			w *= 2.0
		new bool:fresh = true
		// short lines ("gg", "lol", "ns") come up all the time on a real server
		if (strlen(raw[body]) > 6 && (said_lately(h) || bot_said(id, h)))
			fresh = false
		// (several bots answering one order: not all "ok"; "ok", "omw", "coming")
		if (answer && equal(section, "r_req_", 6) && ack_lately(h))
			fresh = false
		new t = theme_of(raw[body])
		if (t >= 0 && now - g_ThemeAt[t] < THEME_REST[t] && !answer)
			fresh = false
		if (is_filler(raw[body]) && now - g_FillerAt < 120.0)
			fresh = false
		if (!fresh)
		{
			if (random(++fseen) == 0)
				fallback = i
			continue
		}
		if (cn < MAX_CANDIDATES)
		{
			cw[cn] = w
			cs[cn] = score
			ci[cn] = i
			cn++
			if (score > best)
				best = score
		}
	}
	new pick = -1
	g_PickScore = 0
	if (cn)
	{
		// the most specific tier; one lower now and then, and always when the top one has
		// fewer than three lines (one line for a bot's region would be all it ever says)
		new top
		for (new k = 0; k < cn; k++)
			if (cs[k] == best)
				top++
		new tier = (best > 0 && (top < 3 || random_num(1, 5) == 1)) ? best - 1 : best
		// when the top tier is only joined because it's small, it still gets half the chance
		new Float:topw, Float:restw
		for (new k = 0; k < cn; k++)
		{
			if (cs[k] == best)
				topw += cw[k]
			else if (cs[k] >= tier)
				restw += cw[k]
		}
		new Float:boost = (tier < best && top < 3 && topw > 0.0) ? floatmax(1.0, restw / topw) : 1.0
		new Float:total
		for (new k = 0; k < cn; k++)
		{
			if (cs[k] < tier)
				continue
			new Float:w = cs[k] == best ? cw[k] * boost : cw[k]
			total += w
			if (random_float(0.0, total) < w)
			{
				pick = ci[k]
				g_PickScore = cs[k]
			}
		}
	}
	if (pick < 0)
	{
		// everything fitting was said lately: keep quiet, unless answering someone
		if (!answer || fallback < 0)
			return false
		pick = fallback
	}
	ArrayGetString(list, pick, raw, charsmax(raw))
	new bar = contain(raw, "|")
	copy(g_PickCond, min(bar, charsmax(g_PickCond)), raw)
	copy(text, len, raw[bar + 1])
	trim(text)
	copy(g_PickBase, charsmax(g_PickBase), text)
	if (commit)
		commit_line(id, text, g_PickCond)
	if (answer && equal(section, "r_req_", 6))
	{
		g_AckHash[g_AckNext] = line_hash(raw[bar + 1])
		g_AckAt[g_AckNext] = get_gametime()
		g_AckNext = (g_AckNext + 1) % sizeof g_AckHash
	}
	fill_state(id, text, len)
	return true
}

// The answers to orders picked in the last few seconds (by any bot)
bool:ack_lately(h)
{
	new Float:now = get_gametime()
	for (new k = 0; k < sizeof g_AckHash; k++)
		if (g_AckHash[k] == h && now - g_AckAt[k] < 10.0)
			return true
	return false
}

bool:bot_said(id, h)
{
	for (new i = 0; i < BOT_RECENT; i++)
		if (g_BotRecent[id][i] == h)
			return true
	return false
}

// A chosen line is said: it rests (the line, its theme, for this bot), and its options
// take effect
commit_line(id, const text[], const cond[])
{
	new Float:now = get_gametime()
	new h = line_hash(text)
	if (id >= 1 && id <= MaxClients)
	{
		g_BotRecent[id][g_BotRecentPos[id]] = h
		g_BotRecentPos[id] = (g_BotRecentPos[id] + 1) % BOT_RECENT
	}
	g_Recent[g_RecentPos] = h
	g_RecentPos = (g_RecentPos + 1) % RECENT
	new t = theme_of(text)
	if (t >= 0)
		g_ThemeAt[t] = now
	if (is_filler(text))
		g_FillerAt = now
	if (contain(cond, "!") == -1)
		return
	new key[16]
	num_to_str(h, key, charsmax(key))
	new tok[48], pos
	while (next_token(cond, pos, tok, charsmax(tok)))
	{
		if (equal(tok, "!cd=", 4))
			TrieSetCell(g_LineAt, key, now)
		else if (equal(tok, "!once=", 6))
			TrieSetCell(g_LineOnce, key, 1)
		else if (equal(tok, "!set=", 5))
		{
			// !set=name/seconds: a flag lines can check (flag=name) for that long
			new name[32], slash = contain(tok[5], "/")
			new Float:ttl = 120.0
			if (slash >= 0)
			{
				copy(name, min(slash, charsmax(name)), tok[5])
				ttl = str_to_float(tok[5 + slash + 1])
			}
			else
				copy(name, charsmax(name), tok[5])
			TrieSetCell(g_Flags, name, now + ttl)
		}
	}
}

// The next space-separated word of `src` from `pos`; false at the end
bool:next_token(const src[], &pos, out[], len)
{
	while (src[pos] == ' ')
		pos++
	if (!src[pos])
		return false
	new n
	while (src[pos] && src[pos] != ' ')
	{
		if (n < len)
			out[n++] = src[pos]
		pos++
	}
	out[n] = 0
	return true
}

// How much a bot would say a line with these conditions (0: it wouldn't), and how many
// specific conditions it meets (score). Old personality letters and mood marks work as
// they always did; key=value conditions and !options are the rules (docs/bot-people.md)
Float:line_weight(id, other, const cond[], const mood[], Float:p, h, &score)
{
	score = 0
	new Float:w = 1.0, bool:trait, bool:moodset
	new tok[48], pos, key[16]
	num_to_str(h, key, charsmax(key))
	new Float:now = get_gametime()
	while (next_token(cond, pos, tok, charsmax(tok)))
	{
		if (tok[0] == '!')
		{
			if (equal(tok, "!odds=", 6))
			{
				if (random_num(1, 100) > str_to_num(tok[6]))
					return 0.0
			}
			else if (equal(tok, "!cd=", 4))
			{
				new Float:at
				if (TrieGetCell(g_LineAt, key, at) && now - at < str_to_float(tok[4]))
					return 0.0
			}
			else if (equal(tok, "!once=", 6))
			{
				if (TrieKeyExists(g_LineOnce, key))
					return 0.0
			}
			continue
		}
		new op = op_at(tok)
		if (op > 0)
		{
			new k[24], o[3], v[24]
			split_condition(tok, op, k, charsmax(k), o, charsmax(o), v, charsmax(v))
			if (fact_match(id, other, k, o, v) != 1)
				return 0.0
			score++
			if (is_trait_key(k))
				trait = true
			continue
		}
		// the old way: personality letters, mood marks, * for anyone
		new bool:moody
		for (new m = 0; mood[m]; m++)
			if (contain(tok, fmt("%c", mood[m])) != -1)
				moody = true
		if (moody)
		{
			// how it's doing shows whatever the setting
			w = 1.5 + 0.5 * p
			moodset = true
		}
		else if (tok[0] == '*')
			continue
		else if (has_persona(id, tok))
		{
			if (!moodset)
				w *= p
			score++
		}
		else
			return 0.0
	}
	return trait ? w * p : w
}

// Where a condition's operator is (>= <= != = < >), or 0
op_at(const tok[])
{
	for (new i = 1; tok[i]; i++)
		if (tok[i] == '=' || tok[i] == '<' || tok[i] == '>' || (tok[i] == '!' && tok[i + 1] == '='))
			return i
	return 0
}

split_condition(const tok[], op, k[], klen, o[], olen, v[], vlen)
{
	copy(k, min(op, klen), tok)
	new width = (tok[op + 1] == '=') ? 2 : 1
	copy(o, min(width, olen), tok[op])
	copy(v, vlen, tok[op + width])
}

// Conditions on who the bot is (they show more or less with gm_personality), not on what's
// going on
bool:is_trait_key(const k[])
{
	static const TRAITS[][] = { "warmth", "ego", "temper", "talk", "humor", "age", "skill", "region", "role", "hobby", "arch", "style" }
	for (new i = 0; i < sizeof TRAITS; i++)
		if (equal(k, TRAITS[i]))
			return true
	return false
}

// 1 the condition holds, 0 it doesn't, -1 unknown. What's going on is known here; who the
// bot is and what it remembers comes from gm_people
fact_match(id, other, const k[], const o[], const v[])
{
	new Float:have, bool:num = true, str[24]
	if (equal(k, "kills"))
		have = float(g_RoundKills[id])
	else if (equal(k, "deaths"))
		have = float(g_DeathRow[id])
	else if (equal(k, "frags"))
		have = float(get_user_frags(id))
	else if (equal(k, "kd"))
		have = float(get_user_frags(id)) / float(max(get_user_deaths(id), 1))
	else if (equal(k, "alive"))
	{
		new team = get_user_team(id)
		for (new i = 1; i <= MaxClients; i++)
			if (is_user_alive(i) && get_user_team(i) == team)
				have += 1.0
	}
	else if (equal(k, "diff"))
	{
		new team = get_user_team(id)
		if (team != 1 && team != 2)
			return -1
		have = float(g_Score[team] - g_Score[3 - team])
	}
	else if (equal(k, "vs"))
		have = (other > 0 && other <= MaxClients) ? float(g_KilledBy[id][other]) : 0.0
	else if (equal(k, "vsby"))
		have = (other > 0 && other <= MaxClients) ? float(g_KilledBy[other][id]) : 0.0
	else if (equal(k, "joined"))
		have = get_gametime() - g_JoinedAt[id]
	else if (equal(k, "phase"))
	{
		num = false
		copy(str, charsmax(str), !is_user_alive(id) ? "dead" : g_RoundOver ? "end" : g_Freeze ? "freeze" : "live")
	}
	else if (equal(k, "lang"))
	{
		// lang=ru: the bot's language (ls_botlang.inc codes or folder names)
		new l = ls_lang_index(v)
		new bool:is = l >= 0 && g_Lang[id] == l
		return (o[0] == '!') ? !is : is
	}
	else if (equal(k, "minor"))
		have = persona_minor(id) ? 1.0 : 0.0
	else if (equal(k, "sex"))
	{
		// sex=man / sex=woman: lines only a man or a woman would say ("wife's asleep")
		num = false
		copy(str, charsmax(str), bot_is_woman(id) ? "woman" : "man")
	}
	else if (equal(k, "other"))
	{
		num = false
		copy(str, charsmax(str), (!other || !is_user_connected(other)) ? "none" : is_user_bot(other) ? "bot" : "human")
	}
	else if (equal(k, "team"))
	{
		num = false
		new team = get_user_team(id)
		copy(str, charsmax(str), team == 1 ? "t" : team == 2 ? "ct" : "spec")
	}
	else if (equal(k, "time"))
	{
		num = false
		new hr
		time(hr)
		copy(str, charsmax(str), hr < 5 ? "night" : hr < 12 ? "morning" : hr < 18 ? "day" : "evening")
	}
	else if (equal(k, "map"))
	{
		new map[32]
		get_mapname(map, charsmax(map))
		new bool:in = containi(map, v) != -1
		return (o[0] == '!') ? !in : in
	}
	else if (equal(k, "mode"))
	{
		// a prefix: mode=csdm is both deathmatches, mode=gungame both Gun Games
		new bool:in = g_ModeId[0] && equal(g_ModeId, v, strlen(v))
		return (o[0] == '!') ? !in : in
	}
	else if (equal(k, "round"))
	{
		num = false
		round_kind(id, str, charsmax(str))
		if (!str[0])
			return equal(v, "last") ? 0 : -1
		// "last" is on top of the buy (the last round can be an eco too)
		if (equal(v, "last"))
		{
			new left = get_timeleft()
			new bool:last = left > 0 && left < 150
			return (o[0] == '!') ? !last : last
		}
	}
	else if (equal(k, "enemies"))
	{
		new team = get_user_team(id)
		if (team != 1 && team != 2)
			return -1
		for (new i = 1; i <= MaxClients; i++)
			if (is_user_alive(i) && get_user_team(i) == 3 - team)
				have += 1.0
	}
	else if (equal(k, "rude"))
		have = rude_on() ? 1.0 : 0.0
	else if (equal(k, "clanmate"))
		have = (other > 0 && other <= MaxClients && is_user_connected(other) && clanmates(id, other)) ? 1.0 : 0.0
	else if (equal(k, "flag"))
	{
		new Float:until
		new bool:set = TrieGetCell(g_Flags, v, until) && get_gametime() < until
		return (o[0] == '!') ? !set : set
	}
	else
	{
		// traits, archetype, memory: gm_people
		if (!LibraryExists("gm_people", LibType_Library))
			return -1
		return people_match(id, other, k, o, v)
	}
	if (!num)
	{
		new bool:eq = bool:equali(str, v)
		return (o[0] == '!') ? !eq : eq
	}
	new Float:want = str_to_float(v)
	switch (o[0])
	{
		case '>': return o[1] == '=' ? have >= want : have > want
		case '<': return o[1] == '=' ? have <= want : have < want
		case '!': return have != want
	}
	return have == want
}

// Reading what happened, then typing it: people type about 6 to 10 characters a second
// in game, and take a moment before they start
Float:typing_time(const text[], Float:read_min = 0.8, Float:read_max = 2.2)
{
	// (letters, not bytes: Cyrillic is two bytes a letter, Chinese three and quick to type with an IME)
	return random_float(read_min, read_max) + float(utf8_chars(text)) * random_float(0.1, 0.17)
}

queue(id, other, const text[], chain, bool:team, Float:delay, const section[] = "", bool:quiet = false, bool:raw = false, voice = 0)
{
	new slot = -1
	for (new i = 0; i < MAX_PENDING; i++)
		if (!g_PendBot[i])
		{
			slot = i
			break
		}
	if (slot < 0)
		return
	g_PendBot[slot] = id
	g_PendUser[slot] = get_user_userid(id)
	bot_line(id, get_gametime())
	g_PendOther[slot] = other
	g_PendChain[slot] = chain
	g_PendTeam[slot] = team
	copy(g_PendText[slot], charsmax(g_PendText[]), text)
	// (the language of the line just picked; the model's own text: whatever the bot speaks now)
	g_PendLang[slot] = raw ? speak_lang(id, other) : g_PickLang
	g_PickLang = 0
	copy(g_PendSec[slot], charsmax(g_PendSec[]), section)
	g_PendQuiet[slot] = quiet
	g_PendAlive[slot] = bool:is_user_alive(id)
	g_PendRaw[slot] = raw
	g_PendVoice[slot] = voice
	g_PendWaited[slot] = 0
	g_PendSerial[slot] = g_LineSerial
	g_PendTurn[slot] = g_NextTurn
	g_NextTurn = -1
	if (delay < 0.0)
		delay = typing_time(text)
	new Float:now = get_gametime()
	g_NextBot[id] = now + delay + bot_gap() * random_float(0.6, 1.4) / floatsqroot(floatmax(g_Chatty[id], 0.15))
	if (!chain)
		g_NextAny = now + delay + global_gap() * random_float(0.6, 1.4)
	set_task(delay, "task_say", TASK_SAY + slot)
	remove_task(TASK_STOP + slot)
	// now and then it stands still for the last of the typing (a long line, nothing going on)
	if (g_Fork && get_pcvar_num(g_pStop) && strlen(text) >= 20 && random_num(1, 100) <= 20 && stop_ok(id))
	{
		new Float:hold = floatmin(delay, 3.0)
		set_task(delay - hold, "task_stop_type", TASK_STOP + slot, fmt("%.1f", hold), 8)
	}
}

// Standing still to type fits: alive in the round with nothing going on, in a mode where
// people stand about (not deathmatch, a match, or a mode a plugin steers the bots through)
bool:stop_ok(id)
{
	if (!is_user_alive(id) || g_Freeze || fighting(id) || g_SteeredMode || match_like())
		return false
	return !get_cvar_num("bot_deathmatch") && get_cvar_num("gm_botstyle") != 0
}

public task_stop_type(const secs[], tid)
{
	new slot = tid - TASK_STOP
	new id = g_PendBot[slot]
	if (!id || !is_user_connected(id) || get_user_userid(id) != g_PendUser[slot] || !stop_ok(id))
		return
	// (its own tag: a typing pause isn't a person's order, and gives way when something happens)
	server_cmd("ls_bot %d hold %s ty", id, secs)
	g_TypeHoldUntil[id] = get_gametime() + str_to_float(secs)
	g_TypeBlocked[id] = 0.0
	remove_task(TASK_TYPEHOLD + id)
	set_task(0.3, "task_type_hold", TASK_TYPEHOLD + id, _, _, "b")
}

// Still typing: a teammate stuck behind it (close, barely moving, facing it) for a moment
// gets let past
public task_type_hold(tid)
{
	new id = tid - TASK_TYPEHOLD
	new Float:now = get_gametime()
	if (!is_user_alive(id) || now >= g_TypeHoldUntil[id])
	{
		remove_task(tid)
		return
	}
	new Float:me[3], Float:other[3], Float:vel[3], Float:view[3], Float:fwd[3]
	pev(id, pev_origin, me)
	new team = get_user_team(id), bool:waiting
	for (new m = 1; m <= MaxClients && !waiting; m++)
	{
		if (m == id || !is_user_alive(m) || get_user_team(m) != team)
			continue
		pev(m, pev_origin, other)
		if (get_distance_f(me, other) > 120.0)
			continue
		pev(m, pev_velocity, vel)
		if (floatsqroot(vel[0] * vel[0] + vel[1] * vel[1]) > 40.0)
			continue
		pev(m, pev_v_angle, view)
		angle_vector(view, ANGLEVECTOR_FORWARD, fwd)
		new Float:dx = me[0] - other[0], Float:dy = me[1] - other[1], Float:len = floatsqroot(dx * dx + dy * dy)
		if (len > 1.0 && (dx * fwd[0] + dy * fwd[1]) / len > 0.7)
			waiting = true
	}
	if (!waiting)
	{
		g_TypeBlocked[id] = 0.0
		return
	}
	if (g_TypeBlocked[id] == 0.0)
		g_TypeBlocked[id] = now
	else if (now - g_TypeBlocked[id] >= 0.9)
	{
		server_cmd("ls_bot %d release ty", id)
		g_TypeHoldUntil[id] = 0.0
		remove_task(tid)
	}
}

public task_say(task)
{
	new slot = task - TASK_SAY
	new id = g_PendBot[slot], other = g_PendOther[slot], chain = g_PendChain[slot]
	// still the same bot (the slot may have gone to someone else meanwhile)
	if (!is_user_connected(id) || !is_user_bot(id) || get_user_userid(id) != g_PendUser[slot])
	{
		g_PendBot[slot] = 0
		return
	}
	// alive and busy: nobody types while afk; in a fight (or with danger around) it waits a
	// moment, and if it's still fighting it lets it go, a reply too (lines with chain
	// MAX_CHAIN, like leaving, always go)
	if (is_user_alive(id) && chain < MAX_CHAIN)
	{
		if (bot_afk(id))
		{
			g_PendBot[slot] = 0
			return
		}
		// (deathmatch is one long fight: a short reaction goes out between shots, a longer
		// line waits for a gap; elsewhere an enemy in view or being shot puts it off, not just
		// danger somewhere around)
		new bool:dm = dm_like()
		if (in_combat(id) || bot_target(id))
		{
			if (dm && strlen(g_PendText[slot]) <= 16 && !bot_target(id))
			{
				// said
			}
			// (a short answer to an order - "1 sec", "busy", "cant", "omw": said between shots, as people
			// answer in a fight; a longer one waits for a gap as before)
			else if (ack_section(g_PendSec[slot]) && strlen(g_PendText[slot]) <= 20)
			{
				// said
			}
			else if (g_PendWaited[slot] < (dm ? 3 : 2))
			{
				g_PendWaited[slot]++
				set_task(dm ? random_float(1.0, 2.0) : random_float(2.0, 4.0), "task_say", task)
				return
			}
			// (an answer to an order still goes out after the wait, short as it is: whoever gave the order
			// hears it was heard - user 2026-12-15 "always answer"; other chat in a long fight is let go)
			else if (!ack_section(g_PendSec[slot]))
			{
				g_PendBot[slot] = 0
				return
			}
		}
	}
	g_PendBot[slot] = 0
	if (other && !is_user_connected(other))
		other = 0
	// (an answer to an older order, still on its way, from a bot that has answered the person's newer one: the
	// newer answer stands - "im good here" to "everybody come", 9 s on, after its "na im good" to "stack b")
	// (and a later bot's answer to an older order once the person has given a newer one: it would read as an
	// answer to that; the older order had its first answer)
	if (ack_section(g_PendSec[slot]) && g_PendSerial[slot] != g_LineSerial && ((g_AnsSerial == g_LineSerial && g_AnsBy[id]) || g_PendTurn[slot] > 0))
	{
		if (get_pcvar_num(g_pAskTest) >= 2)
			server_print("[bc] stale bot=%d line=%d now=%d %s", id, g_PendSerial[slot], g_LineSerial, g_PendSec[slot])
		return
	}
	if (ack_section(g_PendSec[slot]) && get_pcvar_num(g_pAskTest) >= 2)
		server_print("[bc] say bot=%d line=%d now=%d %s", id, g_PendSerial[slot], g_LineSerial, g_PendSec[slot])

	new text[LANG_LINE], tag[24]
	copy(text, charsmax(text), g_PendText[slot])
	g_FillLang = g_PendLang[slot]
	// someone who sounds really down: no insults or "kys" at them, whatever the line was (checked
	// before the typos go in, so "shtu up" is still "shut up"); only people get marked as down
	if (other && distressed(other) && distress_unkind(text))
		return
	new bool:team = g_PendTeam[slot]
	// the model's text is said as it came (no tags, placeholders or added typos)
	if (!g_PendRaw[slot])
	{
		// a reply asked for: "...  >tag"
		new at = contain(text, ">")
		if (at > 0)
		{
			copy(tag, charsmax(tag), text[at + 1])
			trim(tag)
			text[at] = 0
			trim(text)
		}
		// "@..." is said to the team
		if (text[0] == '@')
		{
			team = true
			copy(text, charsmax(text), text[1])
			trim(text)
		}
		fill(id, other, text, charsmax(text), g_PendSec[slot])
		// (to be said on the mic: the words as they were filled in and planned, no typos or emoticons)
		if (g_PendVoice[slot] != 1)
			style_text(id, text)
		// (someone's really down or had real bad news: no emoticon, laugh or pet word tacked on)
		if (!solemn_section(g_PendSec[slot]) && g_PendVoice[slot] != 1)
			decorate(id, text, charsmax(text))
		g_FillLang = 0
		// killed while typing: it hits enter on what it had ("nice sh")
		new l = strlen(text)
		if (g_PendVoice[slot] == 1)
		{
			// said, not typed
		}
		else if (g_PendAlive[slot] && !is_user_alive(id) && l > 8 && random_num(1, 3) == 1 && !equal(g_PendSec[slot], "r_distress"))
			utf8_cut(text, random_num(l * 2 / 5, l * 3 / 4))
		// the chat key's letter in front, now and then ("ygo b", "uok"): typing as the key's pressed
		else if (g_Typos[id] >= 8 && random_num(1, 150) == 1)
		{
			new out[LANG_LINE]
			formatex(out, charsmax(out), "%c%s", team ? 'u' : 'y', text)
			copy(text, charsmax(text), out)
		}
	}
	if (!text[0])
		return
	// (told to shut up: only what it says to an order)
	if (g_ShutUntil[id] > get_gametime() && !equal(g_PendSec[slot], "r_req_", 6) && !equal(g_PendSec[slot], "r_play_", 7) && chain < MAX_CHAIN)
		return
	new gate = chat_gate(g_PendSec[slot], text, g_PendRaw[slot], team)
	if (get_pcvar_num(g_pAskTest) >= 2 && gate != (team ? GATE_TEAM : GATE_ALL))
		server_print("[bc] gate bot=%d %s ^"%s^"", id, gate == GATE_DROP ? "dropped" : "team", text)
	if (gate == GATE_DROP)
		return
	team = gate == GATE_TEAM
	// (what it's speaking now: a bot answering it answers in that, when it can)
	g_SaidLang[id] = g_PendLang[slot]
	g_SaidLangAt[id] = get_gametime()
	// (said on the mic instead, when gm_botvoice has its voice say it: then it isn't typed, nor shown as
	// dead chat; a line it can't say after all comes back through botvoice_typed)
	new bool:voiced = g_PendVoice[slot] != 2 && LibraryExists("gm_botvoice", LibType_Library) && botvoice_say(id, text, team, LS_LANG_DIR[clamp(g_PendLang[slot], 0, LS_LANGS - 1)])
	if (!voiced)
		engclient_cmd(id, team ? "say_team" : "say", text)
	// (to whom, for the model's prompt: the one it answers; else everyone or the team)
	hist_add(id, text, team ? get_user_team(id) : 0, chain > 0 ? other : 0)
	g_LastSpoke = id
	g_LastSpokeAt = get_gametime()
	g_SpokeAt[id] = g_LastSpokeAt
	// the living don't see the dead talk; like pub servers' dead-chat plugins, show it to them
	// (automatic: not on a dedicated server, where standard is only the dead; in a game of
	// your own, yes)
	if (!voiced && !is_user_alive(id) && dead_chat_on())
		dead_chat(id, text, team)
	// said to a person who can see it: they may answer, and this bot carries on (a thread)
	if (other && !is_user_bot(other) && !g_PendQuiet[slot] && (!team || get_user_team(other) == get_user_team(id)))
		thread_said(other, id, g_PendSec[slot], text)
	// trash talk at you: a friend of yours has your back
	if (!team && other)
		friend_defend(id, other, g_PendSec[slot])

	// no answer asked for: now and then someone answers anyway, like on a real server
	// (the victim to the killer's gloat, the killer to "wtf", a thanks for "nice shot")
	if (!tag[0] && !chain && !g_PendRaw[slot] && !follow_up(id, other, g_PendSec[slot], team))
		banter_back(id, other, g_PendSec[slot], team)

	// someone answers: the one it was about if that's a bot (and can see it), else
	// another bot (a teammate, for team chat)
	if (tag[0] && chain < MAX_CHAIN)
	{
		new who
		if (other && is_user_bot(other) && other != id && (!team || get_user_team(other) == get_user_team(id)))
			who = other
		else
			who = team ? any_bot_on(get_user_team(id), id) : any_bot(id)
		want(who, fmt("r_%s", tag), id, 0.5, -1.0, chain + 1, team)
	}
}

// Bots answering each other: after a bot's own line (not an answer to a person), now and then
// another bot reacts ([r_banter]: "lol", "true", "same", "{other} ur on drugs"), and that may get
// one more back (>banter in the line). Busy at gm_botchat 3, now and then at 2, never at 1
banter_back(id, other, const section[], bool:team)
{
	new lv = get_pcvar_num(g_pLevel)
	if (lv < 2 || g_Career || match_like() || equal(section, "r_", 2) || equal(section, "callout", 7) || equal(section, "leave"))
		return
	if (random_float(0.0, 1.0) >= (lv >= 3 ? 0.55 : 0.1) * floatmin(personality(), 1.5))
		return
	new who = (other && is_user_connected(other) && is_user_bot(other) && other != id && random_num(0, 1)) ? other
		: team ? any_bot_on(get_user_team(id), id) : any_bot(id)
	if (who && team && get_user_team(who) != get_user_team(id))
		who = 0
	// (a living bot's line isn't answered by a dead one the living can't see)
	if (who && !is_user_alive(who) && is_user_alive(id) && !dead_chat_on())
		who = 0
	if (who)
		set_task(random_float(0.8, 2.5), "task_follow_up", who, fmt("%d %d r_banter", id, team), 40)
}

// Sections where the name is the point: greetings, welcomes, someone coming back, a clan, a
// player remembered
bool:names_kept(const section[])
{
	static const KEEP[][] = { "greet", "welcome", "rejoin", "remember", "remember_rival", "clan", "clan_join", "clan_avenge", "r_hi" }
	for (new i = 0; i < sizeof KEEP; i++)
		if (equal(section, KEEP[i]))
			return true
	return false
}

// A name only there to say who the line's to: "{other}, nice" or "np {other}". Only then:
// "{other} is hacking" or "i hate {other}" are about them, and stay as they are
drop_address(text[], len)
{
	static const ADDRESS[][] = { "np", "ty", "gg", "gj", "nice", "sry", "sorry", "lol", "thx", "move", "hi", "hey", "yo" }
	// (team chat's leading @ stays where it is)
	new at = text[0] == '@' ? 1 : 0
	new l = strlen(text)
	if (l > at + 8 && equal(text[at], "{other}", 7) && (text[at + 7] == ',' || text[at + 7] == ':'))
	{
		new rest = at + 8
		while (text[rest] == ' ')
			rest++
		copy(text[at], len - at, text[rest])
		return
	}
	if (l > 8 && equal(text[l - 7], "{other}"))
	{
		// the word before the name
		new e = l - 7
		while (e > 0 && (text[e - 1] == ' ' || text[e - 1] == ','))
			e--
		new b = e
		while (b > 0 && text[b - 1] != ' ' && text[b - 1] != '@')
			b--
		new word[16]
		copy(word, min(e - b, charsmax(word)), text[b])
		for (new i = 0; i < sizeof ADDRESS; i++)
		{
			if (equali(word, ADDRESS[i]))
			{
				text[e] = 0
				return
			}
		}
	}
}

fill(id, other, text[], len, const section[] = "")
{
	choose(text, len)
	fill_persona(id, text, len)
	new name[32]
	if (contain(text, "{hobby}") != -1)
	{
		new hobby[16]
		if (LibraryExists("gm_people", LibType_Library))
			people_hobby(id, random_num(0, 1), hobby, charsmax(hobby))
		if (!hobby[0])
			copy(hobby, charsmax(hobby), "wc3")
		// (what players of its language call it: [_hobby] wc3=варик)
		new word[32]
		lang_fmt(g_FillLang, "_hobby", hobby, word, charsmax(word), hobby)
		replace_string(text, len, "{hobby}", word)
	}
	if (contain(text, "{name}") != -1)
	{
		short_name(id, name, charsmax(name))
		replace_string(text, len, "{name}", name)
	}
	// said to someone ("np {other}", "{other} learn to aim"): people mostly leave the name
	// off once they're talking, so only greetings and first mentions keep it every time
	if (contain(text, "{other}") != -1 && !names_kept(section) && random_num(1, 100) > 30)
		drop_address(text, len)
	if (contain(text, "{other}") != -1)
	{
		new nk[24]
		// (a nickname it gave them, now and then: "sup clutch god")
		if (other && is_user_connected(other) && moments_ok() && mem_person(other) && random_num(1, 100) <= 20
			&& people_nickname(id, other, nk, charsmax(nk)) == 1)
			copy(name, charsmax(name), nk)
		else if (other && is_user_connected(other))
			short_name(other, name, charsmax(name))
		else
			lang_fmt(g_FillLang, "_fmt", "man", name, charsmax(name), "man")
		replace_string(text, len, "{other}", name)
	}
	if (contain(text, "{tag}") != -1)
	{
		new tag[16]
		clan_of(id, tag, charsmax(tag))
		if (!tag[0])
			lang_fmt(g_FillLang, "_fmt", "the_clan", tag, charsmax(tag), "the clan")
		replace_string(text, len, "{tag}", tag)
	}
	if (contain(text, "{map}") != -1)
	{
		new map[32]
		get_mapname(map, charsmax(map))
		casual_map(map, name, charsmax(name))
		replace_string(text, len, "{map}", name)
	}
	fill_memory(id, other, text, len)
}

bool:moments_ok()
{
	return g_PeopleLib && !g_NoMoments
}

// A person for memories: not a bot, or the bot standing in for one on a test bench (gm_memory_bench)
bool:mem_person(id)
{
	if (!is_user_bot(id))
		return true
	new bench[32], name[32]
	get_cvar_string("gm_memory_bench", bench, charsmax(bench))
	get_user_name(id, name, charsmax(name))
	return bench[0] && equali(name, bench)
}

// gm_memory_hi [chance]: as if you just joined, a bot that remembers a moment with you may bring
// it up (test bench)
public cmd_memory_hi()
{
	new arg[8]
	read_argv(1, arg, charsmax(arg))
	new you = you_id()
	g_MemHiMap = 0
	server_print("gm_memory_hi: %s", you && memory_hi(you, arg[0] ? str_to_float(arg) : 1.0) ? "a bot brings it up" : "nobody")
	return PLUGIN_HANDLED
}

// {nickname} {moment_map} {moment_kind} {moment_detail} {moment_when} {days}: what this bot
// remembers of `other` (gm_people's moments; the one picked for the line, else the strongest).
// Lines with them have conditions (moment>=1, nick=1); without memory they fall back to the name,
// this map and plain words
fill_memory(id, other, text[], len)
{
	if (contain(text, "{nickname}") == -1 && contain(text, "{moment_") == -1 && contain(text, "{days}") == -1)
		return
	new nick[24], kind[16], map[32], days, detail, bool:has
	// (a nickname from the Locker room first, on a Career night)
	if (other >= 1 && other <= MaxClients && is_user_connected(other))
		locker_nick(id, other, nick, charsmax(nick))
	if (moments_ok() && other >= 1 && other <= MaxClients && is_user_connected(other))
	{
		if (!nick[0])
			people_nickname(id, other, nick, charsmax(nick))
		has = people_moment(id, other, kind, charsmax(kind), map, charsmax(map), days, detail) == 1
	}
	if (!nick[0])
	{
		if (other >= 1 && other <= MaxClients && is_user_connected(other))
			short_name(other, nick, charsmax(nick))
		else
			copy(nick, charsmax(nick), "man")
	}
	replace_string(text, len, "{nickname}", nick)
	new word[32]
	if (!has)
		get_mapname(map, charsmax(map))
	casual_map(map, word, charsmax(word))
	replace_string(text, len, "{moment_map}", word)
	static const KINDS[][] = { "clutch", "trade", "knife", "tk", "knifed", "rude", "kept", "broke" }
	static const WORDS[][] = { "that clutch", "that trade", "that knife", "that tk", "that knife", "what u said", "that drop", "that drop u never gave" }
	copy(word, charsmax(word), "that round")
	for (new i = 0; i < sizeof KINDS && has; i++)
		if (equal(kind, KINDS[i]))
			copy(word, charsmax(word), WORDS[i])
	replace_string(text, len, "{moment_kind}", word)
	word[0] = 0
	if (has && equal(kind, "clutch"))
		formatex(word, charsmax(word), "1v%d", max(detail, 2))
	replace_string(text, len, "{moment_detail}", word)
	copy(word, charsmax(word), !has || days <= 0 ? "earlier" : days == 1 ? "yesterday" : days < 7 ? "the other day" : days < 14 ? "last week" : "a while back")
	replace_string(text, len, "{moment_when}", word)
	replace_string(text, len, "{days}", fmt("%d", has ? days : 0))
	trim(text)
}

// A bot that remembers a moment with `other` from an earlier day, picked for its line: the
// strongest one (a friend first); 0 for none
memory_bot_for(other)
{
	if (!moments_ok() || !other || !is_user_connected(other) || !mem_person(other))
		return 0
	new best, bestFriend
	for (new b = 1; b <= MaxClients; b++)
	{
		if (!is_user_connected(b) || !is_user_bot(b) || bot_afk(b) || people_moments(b, other) <= 0
			|| people_match(b, other, "mdays", ">=", "1") != 1)
			continue
		new bool:fr = friend_to_you(b, other)
		if (!best || (fr && !bestFriend) || (fr == bool:bestFriend && random_num(0, 1)))
		{
			best = b
			bestFriend = fr ? 1 : 0
		}
	}
	return best
}

// What people call each other: the name without its clan tag, often just the start
short_name(id, out[], len)
{
	base_name(id, out, len)
	if (strlen(out) > 8 && random_num(1, 100) <= 40)
		out[random_num(4, 6)] = 0
}

// The name without its clan tag
base_name(id, out[], len)
{
	new name[32]
	get_user_name(id, name, charsmax(name))
	trim(name)
	ls_bare_name(name, out, len)
}

// Casual typers: lowercase, no full stop, the odd swapped letters
style_text(id, text[])
{
	new p = PERSONAS[g_Persona[id]]
	// a line already in capitals is shouted on purpose
	new bool:shout = true
	for (new i = 0; text[i]; i++)
		if (text[i] >= 'a' && text[i] <= 'z')
			shout = false
	new bool:old = LibraryExists("gm_people", LibType_Library) && people_get(id, "age") == 3
	if (!shout && !old && contain("njcstkxhzpbdumAHLOS", fmt("%c", p)) != -1)
	{
		if (random_num(1, 100) <= 80)
			utf8_lower(text, LANG_LINE - 1)
		new l = strlen(text)
		if (l > 1 && text[l - 1] == '.')
			text[l - 1] = 0
	}
	if (random_num(1, 100) <= g_Typos[id] + ((p == 'n' || p == 'k') ? 8 : 0))
	{
		new l = strlen(text)
		if (l > 4)
		{
			new i = random_num(1, l - 3)
			// (two plain letters only: a letter of another script is several bytes)
			if (text[i] != ' ' && text[i + 1] != ' ' && text[i] < 0x80 && text[i + 1] < 0x80 && text[i] > 0 && text[i + 1] > 0)
			{
				new c = text[i]
				text[i] = text[i + 1]
				text[i + 1] = c
			}
		}
	}
}

// The same line never comes out quite the same: a stretched word, an ending each
// personality likes, very rarely shouting. All of it scales with gm_personality.
decorate(id, text[], len)
{
	new p = PERSONAS[g_Persona[id]]
	new Float:pm = personality()
	new l = strlen(text)
	if (!l || text[0] == '/')
		return
	// stretch the last vowel of a short word: nice -> niiice, no -> nooo
	if (l <= 8 && (p == 'j' || p == 'f' || p == 'n' || p == 's') && random_float(0.0, 100.0) <= 5.0 * pm)
	{
		for (new i = l - 1; i >= 0; i--)
		{
			if (contain("aeiouAEIOU", fmt("%c", text[i])) != -1)
			{
				new out[LANG_LINE], k
				for (new j = 0; j < l && k < charsmax(out) - 3; j++)
				{
					out[k++] = text[j]
					if (j == i)
					{
						out[k++] = text[j]
						out[k++] = text[j]
					}
				}
				out[k] = 0
				copy(text, len, out)
				break
			}
		}
	}
	// its laugh, word and text-speak: English ones, or its language's ([_laugh], [_word], [_short])
	new lang = g_FillLang, laugh[24], word[24]
	copy(laugh, charsmax(laugh), LAUGHS[g_Laugh[id]])
	copy(word, charsmax(word), WORDS[g_Word[id]])
	if (lang > 0)
	{
		new h = model_hash(id)
		if (!lang_style(lang, "_laugh", h / 3, laugh, charsmax(laugh)))
			copy(laugh, charsmax(laugh), "lol")
		if (word[0])
			lang_style(lang, "_word", h / 11, word, charsmax(word))
		replace_word(text, len, "lol", laugh)
		replace_word(text, len, "haha", laugh)
		if (g_TextSpeak[id])
		{
			new Array:sl = lang_list(lang, "_short"), raw[LANG_LINE], from[64]
			for (new w = 0; sl != Invalid_Array && w < ArraySize(sl); w++)
			{
				ArrayGetString(sl, w, raw, charsmax(raw))
				new bar = contain(raw, "|"), eq = contain(raw[bar + 1], "=")
				if (eq <= 0)
					continue
				copy(from, min(eq, charsmax(from)), raw[bar + 1])
				replace_word(text, len, from, raw[bar + 2 + eq])
			}
		}
	}
	else
	{
		if (g_Laugh[id] > 2)
		{
			replace_word(text, len, "lol", laugh)
			replace_word(text, len, "haha", laugh)
		}
		// "c1" for ok: an old habit from the radio menu days
		if (LibraryExists("gm_people", LibType_Library) && people_get(id, "age") >= 2 && people_get(id, "skill") >= 2 && random_num(1, 4) == 1)
			replace_word(text, len, "ok", "c1")
		if (g_TextSpeak[id])
		{
			static const FROM[][] = { "you're", "your", "you", "thanks", "please", "though", "probably", "because", "okay", "really", "people", "tonight" }
			static const TO[][] = { "ur", "ur", "u", "thx", "pls", "tho", "prob", "cuz", "k", "rly", "ppl", "tn" }
			for (new w = 0; w < sizeof FROM; w++)
				replace_word(text, len, FROM[w], TO[w])
		}
	}
	// already ends in a laugh, an emoticon or a question: nothing more on the end
	l = strlen(text)
	new last = l ? text[l - 1] : 0
	new bool:ended = last == '?' || last == ')' || last == '(' || last == 'D' || last == 'P' || last == '3' || last == '>'
		|| (l >= 3 && (containi(text[l - 3], "lol") != -1 || containi(text[l - 3], "kek") != -1 || containi(text[l - 2], "xd") != -1 || containi(text[l - 3], "mao") != -1 || containi(text[l - 3], "aha") != -1 || containi(text[l - 3], "ehe") != -1))
	if (!ended)
	{
		// the word it keeps using
		if (word[0] && utf8_chars(text) < 30 && random_float(0.0, 100.0) <= 7.0 * pm)
			add(text, len, fmt(" %s", word))
		// its emoticon, or an ending its personality likes (with its own laugh)
		else if (EMOTES[g_Emote[id]][0] && random_float(0.0, 100.0) <= 6.0 * pm)
			add(text, len, fmt(" %s", EMOTES[g_Emote[id]]))
		else
		{
			new Float:r = random_float(0.0, 100.0) / floatmax(pm, 0.01)
			switch (p)
			{
				case 'f': if (r <= 8.0) add(text, len, random_num(0, 1) ? " :)" : " :D")
				case 'j': if (r <= 10.0) add(text, len, random_num(0, 1) ? fmt(" %s", laugh) : " :P")
				case 'n': if (r <= 8.0) add(text, len, "?")
				case 's': if (r <= 8.0) add(text, len, random_num(0, 1) ? "..." : " -_-")
				case 'c': if (r <= 6.0) add(text, len, fmt(" %s", laugh))
				case 'o': if (r <= 8.0) add(text, len, ".")
				case 'k': if (r <= 10.0) add(text, len, random_num(0, 1) ? "!" : fmt(" %s", laugh))
			}
		}
	}
	// shouting is rare: only the loud ones, now and then, and short lines
	if (g_Shouty[id] > 1 && (p == 'j' || p == 's' || p == 'k' || p == 'h') && random_float(0.0, 100.0) <= 1.5 * pm && utf8_chars(text) <= 20)
		utf8_upper(text)
}

// `from` as a whole word (any case) replaced by `to`
replace_word(text[], len, const from[], const to[])
{
	new fl = strlen(from), at, start = 0
	while ((at = containi(text[start], from)) != -1)
	{
		new s = start + at
		new before = s > 0 ? text[s - 1] : ' ', after = text[s + fl]
		// (a letter of another script is a word letter too: "лол" inside "лолка" stays)
		if (!isalnum(before) && !isalnum(after) && before != 39 && after != 39 && (before & 0xFF) < 0x80 && (after & 0xFF) < 0x80)
		{
			new rest[LANG_LINE]
			copy(rest, charsmax(rest), text[s + fl])
			text[s] = 0
			add(text, len, to)
			add(text, len, rest)
			start = s + strlen(to)
		}
		else
			start = s + 1
		if (start >= strlen(text))
			break
	}
}

// A random bot other than `not`, or 0
any_bot(not)
{
	new list[32], n
	for (new i = 1; i <= MaxClients; i++)
		if (i != not && is_user_connected(i) && is_user_bot(i))
			list[n++] = i
	return n ? list[random(n)] : 0
}

any_bot_on(team, not)
{
	new list[32], n
	for (new i = 1; i <= MaxClients; i++)
		if (i != not && is_user_connected(i) && is_user_bot(i) && get_user_team(i) == team)
			list[n++] = i
	return n ? list[random(n)] : 0
}

// ---- what happens ---------------------------------------------------------------------

any_dead_bot_on(team)
{
	new list[32], n
	for (new i = 1; i <= MaxClients; i++)
		if (is_user_connected(i) && is_user_bot(i) && !is_user_alive(i) && get_user_team(i) == team)
			list[n++] = i
	return n ? list[random(n)] : 0
}

// One bot left on its side against three or more
last_alive_check(team)
{
	new alive, last, enemies
	for (new i = 1; i <= MaxClients; i++)
	{
		if (!is_user_alive(i))
			continue
		new t = get_user_team(i)
		if (t == team)
		{
			alive++
			last = i
		}
		else if (t == 1 || t == 2)
			enemies++
	}
	if (alive == 1 && enemies >= 3 && is_user_bot(last))
		want(last, "last_alive", 0, 0.45, -1.0, 0, random_num(0, 1) == 1)
}

// Modes without rounds (Gun Game, Deathmatch) have no freeze time, when most chat happens:
// every so often someone says something anyway
public task_idle_chatter()
{
	set_task(random_float(25.0, 50.0), "task_idle_chatter")
	if (get_gametime() - g_LastRound < 150.0)
		return
	new h
	time(h)
	want(any_bot(0), (h >= 0 && h < 5 && random_num(0, 1)) ? "late_night" : "idle", 0, 0.35, random_float(1.0, 4.0))
}

public ev_newround()
{
	// (the language settings may have changed: each bot's is worked out again)
	for (new i = 1; i <= MaxClients; i++)
		if (is_user_connected(i) && is_user_bot(i))
			lang_assign(i)
	sites_from_brain()
	dead_chat_on()
	for (new i = 0; i <= MaxClients; i++)
		g_HurtCalled[i] = false
	g_Freeze = true
	locker_round()
	g_GameStamp++
	g_RoundOver = false
	g_LastRound = get_gametime()
	g_Round++
	arrayset(g_RoundKills, 0, sizeof g_RoundKills)
	// (the rules agreed for this round: "pistols only next round")
	set_task(0.5, "task_rules_round")
	arrayset(g_Streaked, false, sizeof g_Streaked)
	g_BombPlanted = g_BombDropped = false
	g_BombPlace[0] = g_SeenPlace[1][0] = g_SeenPlace[2][0] = 0
	// last round's lines still being typed are dropped, apart from answers to people (and
	// lines like leaving)
	for (new i = 0; i < MAX_PENDING; i++)
	{
		if (!g_PendBot[i] || g_PendChain[i] >= MAX_CHAIN)
			continue
		new o = g_PendOther[i]
		if (g_PendChain[i] > 0 && o && is_user_connected(o) && !is_user_bot(o))
			continue
		g_PendBot[i] = 0
		remove_task(TASK_SAY + i)
	}
	g_RoundNo++
	promise_new_round()
	for (new i = 1; i <= MaxClients; i++)
	{
		req_clear(i)
		casual_release(i)
	}
	strat_round()
	set_task(0.5, "task_start_money")
	// a match: half-time (everyone's on the other side now) or overtime (everyone has $10000)
	if (match_like() && !teams_off())
	{
		new swapped, stayed, rich, players
		for (new i = 1; i <= MaxClients; i++)
		{
			if (!is_user_connected(i))
				continue
			new t = get_user_team(i)
			if (t == 1 || t == 2)
			{
				players++
				if (g_LastTeam[i] == 3 - t)
					swapped++
				else if (g_LastTeam[i] == t)
					stayed++
				if (cs_get_user_money(i) >= 10000)
					rich++
			}
		}
		if (swapped >= 2 && swapped > stayed * 2)
			want(any_bot(0), "halftime", 0, 0.8, random_float(1.5, 5.0), 0, random_num(0, 1) == 1)
		else if (players >= 2 && rich == players && g_Score[1] + g_Score[2] == 0 && !g_Overtime && g_RoundNo > 3)
		{
			g_Overtime = true
			want(any_bot(0), "overtime", 0, 0.8, random_float(1.5, 5.0))
		}
	}
	for (new i = 1; i <= MaxClients; i++)
		g_LastTeam[i] = is_user_connected(i) ? get_user_team(i) : 0
	// freeze time is when people chat most: the round (a pistol round, an eco, the last
	// one), small talk, or the usual (gm_botchat 3: most rounds, often two topics)
	static const FREEZE_PCT[] = { 0, 10, 22, 75 }
	new lv = clamp(get_pcvar_num(g_pLevel), 0, 3)
	if (lv >= 3 && random_num(1, 100) <= 60)
		set_task(random_float(7.0, 15.0), "task_more_small")
	if (random_num(1, 100) <= FREEZE_PCT[lv])
	{
		new h, b = any_bot(0)
		time(h)
		new r = random_num(1, 100)
		if (h >= 0 && h < 5 && r <= 40)
			want(b, "late_night", 0, 0.6, random_float(2.0, 9.0))
		else if (r <= 35 && !teams_off() && !g_SteeredMode)
			want(b, "freeze_round", 0, 0.6, random_float(2.0, 8.0), 0, random_num(1, 100) <= 60)
		else if (r <= 55 && !match_like())
			want(b, "smalltalk", 0, 0.5, random_float(2.0, 9.0))
		else
			want(b, "idle", 0, 0.6, random_float(2.0, 9.0))
	}
}

// gm_botchat 3: another topic a little into the round (the dead and the bored talk most)
public task_more_small()
{
	if (g_Career || match_like() || g_SteeredMode)
		return
	new h
	time(h)
	want(any_bot(0), (h >= 0 && h < 5 && random_num(0, 1)) ? "late_night" : random_num(0, 1) ? "smalltalk" : "idle", 0, 0.7, random_float(1.0, 4.0))
}

public ev_death()
{
	casual_death()
	new killer = read_data(1), victim = read_data(2), hs = read_data(3)
	promise_death(victim)
	new weapon[24]
	read_data(4, weapon, charsmax(weapon))
	if (victim < 1 || victim > MaxClients)
		return
	// (no teams underneath, as in Gun Game or free for all: a kill on the same side is just a kill)
	new bool:tk = !teams_off() && killer >= 1 && killer <= MaxClients && killer != victim && get_user_team(killer) == get_user_team(victim)
	note_event(killer, victim, weapon, hs != 0)
	if (is_user_bot(victim))
		req_clear(victim)
	death_orders(killer, victim)

	if (killer < 1 || killer > MaxClients || killer == victim)
	{
		g_DeathRow[victim]++
		want(victim, "death_self", 0, 0.25)
		// (a fall - the world killed them: a teammate may laugh)
		if (equal(weapon, "worldspawn") && !teams_off())
		{
			new mates[32], nm, team = get_user_team(victim)
			for (new i = 1; i <= MaxClients; i++)
				if (i != victim && is_user_connected(i) && is_user_bot(i) && get_user_team(i) == team)
					mates[nm++] = i
			if (nm)
				want(mates[random(nm)], "mate_fell", victim, 0.35, random_float(1.0, 2.5), 0, true)
		}
		return
	}
	if (tk)
	{
		if (!is_user_bot(victim))
		{
			g_KillerOf[victim] = killer
			g_KillerOfAt[victim] = get_gametime()
		}
		want(victim, "teamkilled", killer, 0.8)
		want(killer, "teamkill", victim, 0.7)
		return
	}

	// a bot just killed: watched for a teabag over its body
	if (is_user_bot(victim) && is_user_connected(killer))
		watch_tbag(victim, killer)

	// who was involved, for when a person says something about it
	new Float:now = get_gametime()
	if (is_user_bot(killer))
	{
		g_LastBotKiller = killer
		g_LastBotKillAt = now
	}
	else
	{
		g_VictimOf[killer] = victim
		g_VictimOfAt[killer] = now
	}
	g_MateDiedAt[victim] = now
	if (!is_user_bot(victim))
	{
		g_KillerOf[victim] = killer
		g_KillerOfAt[victim] = now
		// how they died, for "how?" and "where is he"
		g_DiedAt[victim] = now
		g_KillHs[victim] = hs != 0
		copy(g_KillerPlace[victim], charsmax(g_KillerPlace[]), g_Place[killer])
		casual_weapon(weapon, g_KillWeapon[victim], charsmax(g_KillWeapon[]))
	}
	// the victim's team now knows where one of them is
	new vt = get_user_team(victim)
	if ((vt == 1 || vt == 2) && g_Place[killer][0])
	{
		copy(g_SeenPlace[vt], charsmax(g_SeenPlace[]), g_Place[killer])
		g_SeenAt[vt] = now
		g_SeenBy[vt] = victim
		g_SeenN[vt] = 1
	}
	// the dead tell their team where the killer was, with what, how hurt; one that saw a group
	// just before dying says that instead, more often than not ("3 b")
	if (is_user_bot(victim) && (vt == 1 || vt == 2) && !get_cvar_num("mp_freeforall") && !spot_last_words(victim))
		callout(victim, killer, weapon)

	g_RoundKills[killer]++
	// deathmatch: a streak is per life
	if (dm_like())
	{
		g_RoundKills[victim] = 0
		g_Streaked[victim] = false
	}
	// rivals: someone who keeps killing a bot this map, and the bot finally getting them
	new was = g_KilledBy[victim][killer]
	g_KilledBy[killer][victim]++
	if (is_user_bot(victim) && g_KilledBy[killer][victim] == 4)
		want(victim, "nemesis", killer, 0.6, -1.0, 1)
	else if (is_user_bot(killer) && was >= 4 && random_num(1, 100) <= 70)
		want(killer, "nemesis_won", victim, 0.8, -1.0, 1)
	g_DeathRow[killer] = 0
	g_Raged[killer] = false
	if (++g_DeathRow[victim] >= 3 && mood(victim))
		return
	if (g_RoundKills[killer] >= 3 && !g_Streaked[killer])
	{
		g_Streaked[killer] = true
		want(killer, "streak", victim, 0.35)
		want(any_bot_on(get_user_team(victim), victim), "enemy_streak", killer, 0.35)
	}

	if (g_RoundKills[killer] == 5 && !dm_like())
		want(killer, "ace", 0, 0.8, -1.0, 1)
	// scoped rifles without the scope (the line's theme keeps it to one now and then)
	if (is_user_bot(killer) && (equal(weapon, "awp") || equal(weapon, "scout")) && cs_get_user_zoom(killer) == CS_SET_NO_ZOOM)
		want(killer, "noscope", victim, 0.3)
	// someone dead and watching says something about a teammate's kill
	new watcher = any_dead_bot_on(get_user_team(killer))
	if (watcher && random_num(1, 100) <= 4)
		want(watcher, "spectating", killer, 0.6, -1.0, 0, true)
	last_alive_check(get_user_team(victim))

	new bool:knife = bool:equal(weapon, "knife"), bool:nade = bool:equal(weapon, "grenade")
	new how = how_killed(killer, victim, weapon)
	if (killer != victim && is_user_bot(killer) && g_HumanBots && !g_NoHackerNative)
		hacker_kill(killer, victim, hb_bot_hacker(killer))
	if (how == HOW_WALL)
	{
		want(victim, "death_wallbang", killer, 0.5)
		want(killer, "kill_wallbang", victim, 0.3)
		// a dead teammate of the victim's, watching, says something about it (never the
		// killer's own side: they'd be calling their teammate a hacker)
		new other = random_num(1, 100) <= 30 ? any_dead_bot_on(get_user_team(victim)) : 0
		if (other && other != victim && other != killer)
			want(other, "wallbang_seen", killer, 0.4)
	}
	else if (how == HOW_DEFUSE)
		want(victim, "death_defusing", killer, 0.6)
	else if (how == HOW_DEFUSE_CLOSE)
		want(victim, "death_defusing_close", killer, 0.65)
	else if (how == HOW_PLANT)
		want(victim, "death_planting", killer, 0.6)
	else if (how == HOW_RELOAD)
		want(victim, "death_reloading", killer, 0.25)
	else if (knife)
	{
		want(killer, "kill_knife", victim, 0.35)
		want(victim, "death_knife", killer, 0.45)
	}
	else if (nade)
	{
		want(killer, "kill_nade", victim, 0.2)
		want(victim, "death_nade", killer, 0.3)
	}
	else if (hs)
	{
		want(killer, "kill_headshot", victim, 0.15)
		want(victim, "death_headshot", killer, 0.18)
	}
	else
	{
		want(killer, equal(weapon, "awp") ? "kill_awp" : "kill", victim, 0.06)
		want(victim, "death", killer, 0.1)
	}
	// a clanmate on the killer's team cheers them on; one on the victim's side is out for revenge
	new mate = clanmate_bot(killer, true)
	if (mate)
		want(mate, "clan", killer, 0.18, -1.0, 0, true)
	new avenger = clanmate_bot(victim, true)
	if (avenger && random_num(1, 100) <= 50)
		want(avenger, "clan_avenge", killer, 0.25, -1.0, 0, true)
	// how a person plays: awping, camping, rushing (the bots notice)
	if (!is_user_bot(killer) && is_user_bot(victim))
		notice_play(killer, victim, weapon)
	// a teammate of the killer says something about it; about a person's kill, now and
	// then with the gun or the kind of kill in it ("deag ns", "clean hs")
	if (!is_user_bot(killer))
	{
		new mate = any_bot_on(get_user_team(killer), killer)
		ctx_weapon(killer, weapon, g_CtxWeapon, charsmax(g_CtxWeapon))
		g_CtxHs = hs != 0
		want(mate, knife ? "human_kill_knife" : nade ? "human_kill_nade" : hs ? "human_kill_hs" : "human_kill", killer,
			(hs || knife || nade) ? 0.2 : 0.07, -1.0, 0, random_num(1, 100) <= 40)
		g_CtxWeapon[0] = 0
		g_CtxHs = false
	}
	else if (hs || knife)
		want(any_bot_on(get_user_team(killer), killer), "nice_shot", killer, 0.1, -1.0, 0, true)
}

// A callout in team chat from someone just killed ("1 long", "awp mid", "hes low"): mostly
// the team-minded (callers, tryhards, would-be pros, backseaters, the military ones), the
// odd one from anyone. The place is the killer's on the radar (maps whose nav file names
// its places), else the gun, else something plain
callout(victim, killer, const weapon[])
{
	new p = PERSONAS[g_Persona[victim]]
	new Float:base = contain("itrEbN", fmt("%c", p)) != -1 ? 0.4 : contain("qLdu", fmt("%c", p)) != -1 ? 0.0 : 0.07
	if (base <= 0.0)
		return
	copy(g_CtxPlace, charsmax(g_CtxPlace), g_Place[killer])
	ctx_weapon(killer, weapon, g_CtxWeapon, charsmax(g_CtxWeapon))
	// (the knife and a grenade aren't worth naming)
	if (equal(g_CtxWeapon, "knife") || equal(g_CtxWeapon, "nade"))
		g_CtxWeapon[0] = 0
	new hp = is_user_alive(killer) ? get_user_health(killer) : 0
	want(victim, (hp > 0 && hp < 40) ? "callout_low" : "callout", killer, base, random_float(0.8, 2.0), 0, true)
	g_CtxPlace[0] = g_CtxWeapon[0] = 0
}

// A gun's name as people say it ("deag" for deagle); "" for ones nobody would name
// The killer's weapon as people would say it: a custom weapon (Weapon Studio) by its own name,
// else the stock one's casual name
ctx_weapon(killer, const weapon[], out[], len)
{
	out[0] = 0
	if (callfunc_begin("api_kill_weapon", "gm_customweapons.amxx") == 1)
	{
		callfunc_push_int(killer)
		callfunc_push_array(out, len, true)
		callfunc_push_int(len)
		if (callfunc_end() > 0 && out[0])
		{
			strtolower(out)
			return
		}
	}
	casual_weapon(weapon, out, len)
}

casual_weapon(const weapon[], out[], len)
{
	static const FROM[][] = { "deagle", "ak47", "m4a1", "awp", "scout", "usp", "glock18", "mp5navy", "famas", "galil",
		"p90", "m3", "xm1014", "aug", "sg552", "m249", "elite", "fiveseven", "ump45", "mac10", "tmp", "p228", "knife", "grenade", "sg550", "g3sg1" }
	static const TO[][] = { "deag", "ak", "m4", "awp", "scout", "usp", "glock", "mp5", "famas", "galil",
		"p90", "pump", "auto shotty", "aug", "krieg", "para", "dualies", "five seven", "ump", "mac10", "tmp", "p228", "knife", "nade", "auto", "auto" }
	out[0] = 0
	for (new i = 0; i < sizeof FROM; i++)
		if (equal(weapon, FROM[i]))
		{
			copy(out, len, TO[i])
			return
		}
}

// A place name from the game ("#BombsiteB", "LongHall", "CTSpawn") as people say it
// ("b", "long", "ct spawn")
casual_place(const raw[], out[], len)
{
	new name[32]
	copy(name, charsmax(name), raw[raw[0] == '#' ? 1 : 0])
	out[0] = 0
	if (!name[0])
		return
	// what people call a place on the well-known maps (the nav's name, as the map's regulars
	// say it)
	static const MAPS[][] = { "dust2", "dust2", "dust2", "dust2", "dust2", "dust2", "dust2", "dust2",
		"inferno", "inferno", "inferno", "inferno", "inferno", "inferno", "nuke", "nuke", "nuke", "nuke", "nuke",
		"train", "train", "train", "aztec", "aztec", "aztec", "office", "office", "office", "office",
		"assault", "assault", "assault", "italy", "italy", "italy", "italy" }
	static const MFROM[][] = { "Catwalk", "UpperTunnel", "LowerTunnel", "Tunnels", "LongDoors", "OutsideLong", "TopofMid", "ARamp",
		"Apartments", "Banana", "Library", "Balcony", "Boiler", "Arch", "Ramp", "Lobby", "Hut", "Secret", "Vents",
		"Ladder", "Tracks", "Bridge", "Bridge", "Water", "DoubleDoors", "Garage", "Kitchen", "ConferenceRoom", "SideHall",
		"Roof", "Vents", "Warehouse", "Market", "Apartments", "WineCellar", "LongHall" }
	static const MTO[][] = { "cat", "upper", "lower", "tunnels", "long doors", "outside long", "top mid", "a ramp",
		"apps", "banana", "library", "balcony", "boiler", "arch", "ramp", "lobby", "hut", "secret", "vent",
		"ladder", "tracks", "bridge", "bridge", "water", "double doors", "garage", "kitchen", "conference", "side hall",
		"roof", "vents", "warehouse", "market", "apartments", "wine cellar", "long hall" }
	new map[32]
	get_mapname(map, charsmax(map))
	for (new i = 0; i < sizeof MFROM; i++)
		if (equali(name, MFROM[i]) && contain(map, MAPS[i]) != -1)
		{
			copy(out, len, MTO[i])
			return
		}
	static const FROM[][] = { "BombsiteA", "BombsiteB", "BombsiteC", "Middle", "MiddleHall", "CTSpawn", "TSpawn", "LongHall", "ShortHall", "Hostages", "HostageRescueZone" }
	static const TO[][] = { "a", "b", "c", "mid", "mid", "ct spawn", "t spawn", "long", "short", "hostages", "rescue" }
	for (new i = 0; i < sizeof FROM; i++)
		if (equali(name, FROM[i]))
		{
			copy(out, len, TO[i])
			return
		}
	// "UpperTunnel" -> "upper tunnel"
	new k
	for (new i = 0; name[i] && k < len - 1; i++)
	{
		new c = name[i]
		if (i > 0 && c >= 'A' && c <= 'Z' && !(name[i - 1] >= 'A' && name[i - 1] <= 'Z') && k < len - 2)
			out[k++] = ' '
		else if (c == '_')
			c = ' '
		out[k++] = tolower(c)
	}
	out[k] = 0
}

// ---- game state -------------------------------------------------------------------------

// Where someone is: the place names on the radar (only maps whose nav file names its places)
public ev_location()
{
	new id = read_data(1), raw[32]
	read_data(2, raw, charsmax(raw))
	if (id >= 1 && id <= MaxClients && raw[0] && raw[1])
	{
		casual_place(raw, g_Place[id], charsmax(g_Place[]))
		g_NavPlaces = true
		// where that place is, for "go long"
		if (is_user_alive(id) && g_Place[id][0])
		{
			new Float:o[3]
			pev(id, pev_origin, o)
			// (the nav's own middle of it is better than its edge)
			if (!TrieKeyExists(g_PlaceAt, g_Place[id]))
			{
				TrieSetArray(g_PlaceAt, g_Place[id], o, 3)
				place_words(g_Place[id])
			}
			place_learned(g_Place[id], o)
		}
	}
}

public ev_teamscore()
{
	new team[16]
	read_data(1, team, charsmax(team))
	new score = read_data(2)
	if (equal(team, "TERRORIST"))
		g_Score[1] = score
	else if (equal(team, "CT"))
		g_Score[2] = score
}

public ev_damage(victim)
{
	new Float:now = get_gametime()
	if (victim >= 1 && victim <= MaxClients)
	{
		g_FightAt[victim] = now
		casual_hurt(victim)
		new attacker = get_user_attacker(victim)
		if (attacker >= 1 && attacker <= MaxClients)
		{
			g_FightAt[attacker] = now
			g_Shots[attacker] = 0
		}
	}
}

public ev_bomb_dropped()
{
	new id = get_loguser_index()
	g_BombDropped = true
	g_BombPlace[0] = 0
	if (id)
		copy(g_BombPlace, charsmax(g_BombPlace), g_Place[id])
}

public ev_bomb_got()
{
	g_BombDropped = false
}

// Dying again and again: a bot tilts, then crashes out; teammates may cheer them up.
// True when something was said about it (the usual death line is skipped then).
bool:mood(victim)
{
	new row = g_DeathRow[victim], team = get_user_team(victim)
	// someone on the team cheers them up (people too)
	if (row == 5 || row == 8)
	{
		new mate = clanmate_bot(victim, true)
		want(mate ? mate : any_bot_on(team, victim), "support", victim, mate ? 0.45 : 0.2, -1.0, 0, true)
	}
	if (!is_user_bot(victim))
		return false
	new p = PERSONAS[g_Persona[victim]]
	if (row >= 6 && !g_Raged[victim] && (p == 's' || p == 'j' || p == 't' || p == 'O' || p == 'H' || random_num(1, 100) <= 25))
	{
		g_Raged[victim] = true
		crash_out(victim)
		return true
	}
	if (row == 4)
	{
		want(victim, "tilt", 0, 0.35)
		return true
	}
	return false
}

// A few angry lines in quick succession; a salty one may leave for good
new Float:g_RageAt                          // the last rage burst (one a minute, server-wide)

crash_out(id)
{
	new Float:now = get_gametime()
	if (g_Career || !get_pcvar_num(g_pLevel) || now - g_RageAt < 60.0 || rate_capped(now)
		|| random_float(0.0, 1.0) > 0.8 * level_mult() * floatmin(personality() * mood_factor("rage"), 3.0))
		return
	g_RageAt = now
	new text[LANG_LINE], Float:at = random_float(1.0, 2.0)
	new n = random_num(1, 3)
	for (new i = 0; i < n; i++)
	{
		if (!pick_line(id, "rage", text, charsmax(text)))
			break
		queue(id, 0, text, MAX_CHAIN, false, at)
		cap_count(now)
		at += typing_time(text, 0.3, 1.0)
	}
	// the hot-headed quit a third of the time, anyone now and then
	new p = PERSONAS[g_Persona[id]]
	if (random_num(1, 100) <= (contain("stOH", fmt("%c", p)) != -1 ? 25 : 5) && pick_line(id, "ragequit", text, charsmax(text)))
	{
		queue(id, 0, text, MAX_CHAIN, false, at + 0.8)
		set_task(at + 2.5, "task_ragequit", TASK_RAGEQUIT + get_user_userid(id))
	}
	g_NextAny = get_gametime() + at + global_gap()
}

public task_ragequit(tid)
{
	new userid = tid - TASK_RAGEQUIT
	new id = find_player("k", userid)
	if (id && is_user_bot(id))
		server_cmd("kick #%d", userid)
}

public ev_twin()
{
	round_end(1)
}

public ev_ctwin()
{
	round_end(2)
}

// a draw (the time ran out on a map with no objective): the round's over all the same
public ev_draw()
{
	round_end(0)
}

round_end(winner)
{
	promise_round_end()
	g_RoundOver = true
	g_GameStamp++
	// the round's over: threads with people end here, and answers still being written
	arrayset(g_ThreadBot, 0, sizeof g_ThreadBot)
	g_Round++
	notice_topfrag()
	// deathmatch-type modes don't celebrate rounds (if one ends there at all)
	if (winner != 1 && winner != 2 || g_GunGame || equal(g_ModeId, "csdm", 4))
	{
		g_WinRun[1] = g_WinRun[2] = 0
		return
	}
	new loser = 3 - winner
	new bool:comeback = g_LoseRun[winner] >= 4
	g_WinRun[winner]++
	g_LoseRun[winner] = 0
	g_LoseRun[loser]++
	g_WinRun[loser] = 0
	if (comeback)
		want(any_bot_on(winner, 0), "comeback", 0, 0.6, -1.0, 0, random_num(0, 1) == 1)
	else if (g_WinRun[winner] == 4 || g_WinRun[winner] == 7 || g_WinRun[winner] == 10)
		want(any_bot_on(winner, 0), "winning_streak_team", 0, 0.6, -1.0, 0, true)
	if (g_LoseRun[loser] == 4 || g_LoseRun[loser] == 7 || g_LoseRun[loser] == 10)
		want(any_bot_on(loser, 0), "losing_streak_team", 0, 0.6, -1.0, 0, true)
	// survived with almost nothing left
	for (new i = 1; i <= MaxClients; i++)
		if (is_user_alive(i) && is_user_bot(i) && get_user_health(i) <= 15 && random_num(1, 100) <= 40)
		{
			want(i, "low_hp", 0, 0.6)
			break
		}
	// the last one standing on the winning side, if it did a lot of the work
	new alive, last
	for (new i = 1; i <= MaxClients; i++)
		if (is_user_alive(i) && get_user_team(i) == winner)
		{
			alive++
			last = i
		}
	if (alive == 1 && g_RoundKills[last] >= 2)
	{
		want(last, "clutch", 0, 0.5)
		want(any_bot_on(winner, last), "teammate_clutch", last, 0.5)
		return
	}
	want(any_bot_on(winner, 0), "round_win", 0, 0.12, -1.0, 0, random_num(0, 1) == 1)
	want(any_bot_on(3 - winner, 0), "round_lose", 0, 0.12, -1.0, 0, random_num(0, 1) == 1)
}

public ev_planted()
{
	new id = get_loguser_index()
	g_BombPlanted = true
	g_GameStamp++
	g_BombDropped = false
	if (id)
		copy(g_BombPlace, charsmax(g_BombPlace), g_Place[id])
	// the terrorists say so in team chat
	want(any_bot_on(1, 0), "bomb_planted", 0, 0.2, -1.0, 0, true)
}

public ev_defused()
{
	new id = get_loguser_index()
	// defused with terrorists still alive: a ninja defuse
	new ts
	for (new i = 1; i <= MaxClients; i++)
		if (is_user_alive(i) && get_user_team(i) == 1)
			ts++
	want(id, ts ? "defuse_ninja" : "defused", 0, ts ? 0.7 : 0.4)
	want(any_bot_on(1, 0), "they_defused", id, 0.3)
}

public ev_intermission()
{
	if (g_Career || !get_pcvar_num(g_pLevel))
		return
	// the end of the map: a few gg's, not every bot (some gg's even at personality 0)
	new said, most = 2 + floatround(personality()), Float:pct = 25.0 + 10.0 * personality()
	new order[32], n
	for (new i = 1; i <= MaxClients; i++)
		if (is_user_connected(i) && is_user_bot(i))
			order[n++] = i
	for (new k = 0; k < n && said < most; k++)
	{
		// in random order, so it isn't always the lowest slots
		new j = random_num(k, n - 1), i = order[j]
		order[j] = order[k]
		if (random_float(0.0, 100.0) > pct)
			continue
		new text[LANG_LINE]
		if (pick_line(i, "map_end", text, charsmax(text), true))
		{
			queue(i, 0, text, MAX_CHAIN, false, random_float(0.8, 3.0) + said * random_float(0.8, 2.0) + typing_time(text, 0.0, 0.0))
			said++
		}
	}
}

get_loguser_index()
{
	new user[80], name[32]
	read_logargv(0, user, charsmax(user))
	parse_loguser(user, name, charsmax(name))
	return get_user_index(name)
}

// ---- what people say ------------------------------------------------------------------

public cmd_say(id)
{
	heard(id, false)
	return PLUGIN_CONTINUE
}

public cmd_say_team(id)
{
	heard(id, true)
	return PLUGIN_CONTINUE
}

// Words people type, and the section the answer comes from (first match wins, so
// "gg ez" is an ez, "nice try" isn't a "nice", "my bad" isn't a "bad" and "how are you"
// isn't a "how")
new const HEARD[][][] =
{
	{ "how are you", "r_howru" }, { "how r u", "r_howru" }, { "how are u", "r_howru" }, { "how r you", "r_howru" },
	{ "hows it going", "r_howru" }, { "how is it going", "r_howru" }, { "how u doing", "r_howru" },
	{ "how you doing", "r_howru" }, { "hru", "r_howru" }, { "whats up with you", "r_howru" },
	{ "where", "r_where" }, { "wheres", "r_where" }, { "where r they", "r_where" }, { "where is he", "r_where" },
	{ "score", "r_score" }, { "whats the score", "r_score" },
	{ "timeleft", "r_timeleft" }, { "time left", "r_timeleft" }, { "how long left", "r_timeleft" },
	{ "how much time", "r_timeleft" }, { "how long is this map", "r_timeleft" },
	{ "nextmap", "r_nextmap" }, { "next map", "r_nextmap" }, { "whats next", "r_nextmap" }, { "what map is next", "r_nextmap" },
	{ "what map", "r_whatmap" }, { "which map", "r_whatmap" }, { "map name", "r_whatmap" }, { "what is this map", "r_whatmap" },
	{ "hack", "r_hack" }, { "hacks", "r_hack" }, { "hacker", "r_hack" }, { "hacking", "r_hack" }, { "haxor", "r_hack" },
	{ "aimbot", "r_hack" }, { "wallhack", "r_hack" }, { "wh", "r_hack" }, { "cheat", "r_hack" }, { "cheater", "r_hack" },
	{ "cheating", "r_hack" }, { "sus", "r_hack" },
	{ "bot", "r_bot" }, { "bots", "r_bot" }, { "botz", "r_bot" }, { "a bot", "r_bot" },
	{ "nt", "r_nt" }, { "nice try", "r_nt" },
	{ "not bad", "r_nice_from_human" }, { "not too bad", "r_nice_from_human" },
	{ "good job", "r_nice_from_human" }, { "well done", "r_nice_from_human" }, { "great shot", "r_nice_from_human" },
	{ "nice round", "r_nice_from_human" }, { "good round", "r_nice_from_human" },
	{ "danke", "r_np" }, { "merci", "r_np" }, { "gracias", "r_np" }, { "obrigado", "r_np" }, { "obrigada", "r_np" },
	{ "spasibo", "r_np" }, { "dzieki", "r_np" }, { "dziekuje", "r_np" }, { "grazie", "r_np" }, { "kiitos", "r_np" },
	{ "bonjour", "r_hi" }, { "salut", "r_hi" }, { "hallo", "r_hi" }, { "moin", "r_hi" }, { "privet", "r_hi" }, { "ola", "r_hi" },
	{ "ciao", "r_hi" }, { "hej", "r_hi" }, { "siema", "r_hi" }, { "hoi", "r_hi" },
	{ "ns", "r_nice_from_human" }, { "nice shot", "r_nice_from_human" }, { "nice", "r_nice_from_human" },
	{ "good shot", "r_nice_from_human" }, { "wp", "r_nice_from_human" }, { "gj", "r_nice_from_human" },
	{ "well played", "r_nice_from_human" }, { "nice one", "r_nice_from_human" },
	{ "ez", "r_ez" }, { "ezpz", "r_ez" }, { "easy", "r_ez" }, { "too easy", "r_ez" },
	{ "sorry", "r_sorry" }, { "sry", "r_sorry" }, { "my bad", "r_sorry" }, { "mb", "r_sorry" }, { "oops", "r_sorry" },
	{ "noob", "r_noob" }, { "nub", "r_noob" }, { "n00b", "r_noob" }, { "newb", "r_noob" }, { "noobs", "r_noob" },
	{ "trash", "r_trash" }, { "garbage", "r_trash" }, { "rubbish", "r_trash" }, { "suck", "r_noob" }, { "sucks", "r_noob" }, { "bad", "r_noob" }, { "idiot", "r_noob" },
	{ "loser", "r_noob" }, { "l2p", "r_noob" }, { "owned", "r_noob" }, { "pwned", "r_noob" }, { "stfu", "r_noob" },
	{ "shut up", "r_noob" }, { "dumb", "r_noob" }, { "lame", "r_noob" },
	{ "kys", "r_noob" }, { "kill yourself", "r_noob" }, { "go die", "r_noob" }, { "just die", "r_noob" },
	{ "camp", "r_camping" }, { "camper", "r_camping" }, { "camping", "r_camping" }, { "campers", "r_camping" },
	{ "gg", "r_gg" }, { "ggs", "r_gg" }, { "ggwp", "r_gg" }, { "good game", "r_gg" },
	{ "gl", "r_gl" }, { "hf", "r_gl" }, { "glhf", "r_gl" }, { "good luck", "r_gl" },
	{ "bye", "r_bye" }, { "bye all", "r_bye" }, { "cya", "r_bye" }, { "see ya", "r_bye" }, { "see you", "r_bye" },
	{ "gtg", "r_bye" }, { "g2g", "r_bye" }, { "got to go", "r_bye" }, { "gotta go", "r_bye" }, { "good night", "r_bye" },
	{ "night all", "r_bye" }, { "gn", "r_bye" }, { "gn all", "r_bye" }, { "im off", "r_bye" }, { "laters", "r_bye" },
	{ "cu", "r_bye" }, { "bb", "r_bye" }, { "byebye", "r_bye" },
	{ "hi", "r_hi" }, { "hey", "r_hi" }, { "yo", "r_hi" }, { "sup", "r_hi" }, { "hello", "r_hi" }, { "hiya", "r_hi" },
	{ "heya", "r_hi" }, { "hola", "r_hi" }, { "howdy", "r_hi" }, { "evening", "r_hi" }, { "whats up", "r_hi" },
	{ "wassup", "r_hi" }, { "hai", "r_hi" }, { "ello", "r_hi" },
	{ "lag", "r_lag" }, { "lags", "r_lag" }, { "laggy", "r_lag" }, { "lagging", "r_lag" }, { "ping", "r_lag" }, { "hitreg", "r_lag" },
	{ "reg", "r_lag" }, { "choke", "r_lag" }, { "loss", "r_lag" },
	{ "wait", "r_wait" }, { "hold", "r_wait" }, { "stay", "r_wait" }, { "dont push", "r_wait" }, { "slow", "r_wait" },
	{ "rush", "r_plan" }, { "rush b", "r_plan" }, { "go a", "r_plan" }, { "go b", "r_plan" }, { "come a", "r_plan" },
	{ "come b", "r_plan" }, { "follow me", "r_plan" }, { "follow", "r_plan" }, { "cover me", "r_plan" }, { "cover", "r_plan" },
	{ "push", "r_plan" }, { "stack", "r_plan" }, { "help", "r_plan" }, { "eco", "r_plan" }, { "save", "r_plan" },
	{ "lets go", "r_plan" }, { "go go", "r_plan" }, { "with me", "r_plan" },
	{ "ty", "r_np" }, { "thx", "r_np" }, { "thanks", "r_np" }, { "thank", "r_np" }, { "tyvm", "r_np" },
	{ "im back", "r_wb" },
	{ "how", "r_how" },
	{ "wtf", "r_wtf" }, { "omg", "r_wtf" },
	{ "lol", "r_lol" }, { "haha", "r_lol" }, { "lmao", "r_lol" }, { "rofl", "r_lol" }, { "xd", "r_lol" }, { "hehe", "r_lol" },
	{ "?", "r_question" }
}

// How bots take what people say, per answer section: the chance one answers, who it
// should be and whether a second one may chime in
enum
{
	WHO_ANY,        // anyone, nearby and alive first
	WHO_INVOLVED,   // the bot that killed them or that they killed, just now
	WHO_KILLER,     // the bot that got the kill they're talking about
	WHO_TEAM,       // a teammate, alive if possible
	WHO_WATCHER     // a teammate, dead (watching) if possible
}

reply_style(const section[], &Float:chance, &who, &Float:second)
{
	who = WHO_ANY
	second = 0.0
	if (equal(section, "r_where"))          { chance = 0.5;  who = WHO_TEAM; }
	else if (equal(section, "r_bomb"))      { chance = 0.5;  who = WHO_TEAM; }
	else if (equal(section, "r_score"))     { chance = 0.45; who = WHO_TEAM; }
	else if (equal(section, "r_timeleft"))  { chance = 0.45; }
	else if (equal(section, "r_nextmap"))   { chance = 0.45; }
	else if (equal(section, "r_whatmap"))   { chance = 0.35; }
	else if (equal(section, "r_how"))       { chance = 0.4;  who = WHO_WATCHER; }
	else if (equal(section, "r_howru"))     { chance = 0.5; }
	else if (equal(section, "r_hack"))      { chance = 0.4;  who = WHO_INVOLVED; }
	else if (equal(section, "r_bot"))       { chance = 0.45; second = 0.15; }
	else if (equal(section, "r_nt"))        { chance = 0.2;  who = WHO_TEAM; }
	else if (equal(section, "r_nice_from_human")) { chance = 0.55; who = WHO_KILLER; }
	else if (equal(section, "r_ez"))        { chance = 0.3;  who = WHO_INVOLVED; }
	else if (equal(section, "r_noob"))      { chance = 0.35; who = WHO_INVOLVED; }
	else if (equal(section, "r_trash"))     { chance = 0.35; who = WHO_INVOLVED; }
	else if (equal(section, "r_camping"))   { chance = 0.3;  who = WHO_INVOLVED; }
	else if (equal(section, "r_gg"))        { chance = 0.5;  second = 0.3; }
	else if (equal(section, "r_gl"))        { chance = 0.35; second = 0.15; }
	else if (equal(section, "r_hi"))        { chance = 0.45; second = 0.2; }
	else if (equal(section, "r_bye"))       { chance = 0.4;  second = 0.25; }
	else if (equal(section, "r_lag"))       { chance = 0.3; }
	else if (equal(section, "r_wait"))      { chance = 0.35; who = WHO_TEAM; }
	else if (equal(section, "r_plan"))      { chance = 0.45; who = WHO_TEAM; }
	else if (equal(section, "r_sorry"))     { chance = 0.35; who = WHO_INVOLVED; }
	else if (equal(section, "r_np"))        { chance = 0.25; }
	else if (equal(section, "r_sorry_tk"))  { chance = 0.7;  who = WHO_INVOLVED; }
	else if (equal(section, "r_map_good") || equal(section, "r_map_bad")) { chance = 0.35; second = 0.1; }
	else if (equal(section, "r_team_bad") || equal(section, "r_team_good")) { chance = 0.4; who = WHO_TEAM; }
	else if (equal(section, "r_here"))      { chance = 0.6;  second = 0.3; }
	else if (equal(section, "r_whokilled")) { chance = 0.65; who = WHO_WATCHER; }
	else if (equal(section, "r_where_go"))  { chance = 0.6;  who = WHO_TEAM; }
	else if (equal(section, "r_lost_round")) { chance = 0.45; who = WHO_TEAM; }
	else if (equal(section, "r_round_gj"))  { chance = 0.5;  who = WHO_TEAM; second = 0.2; }
	else if (equal(section, "r_wb"))        { chance = 0.35; }
	else if (equal(section, "r_wtf"))       { chance = 0.12; }
	else if (equal(section, "r_lol"))       { chance = 0.06; }
	else if (equal(section, "r_question"))  { chance = 0.08; }
	else if (equal(section, "r_named"))     { chance = 0.85; }
	else if (equal(section, "r_group"))     { chance = 0.2; }
	else if (equal(section, "r_group_here")) { chance = 0.45; second = 0.2; }
	else if (equal(section, "r_age") || equal(section, "r_from") || equal(section, "r_weather") || equal(section, "r_job")
		|| equal(section, "r_irl", 5))      { chance = 0.35; second = 0.15; }
	else if (equal(section, "r_tease"))     { chance = 0.35; second = 0.15; }
	else if (equal(section, "r_crude"))     { chance = 0.3; }
	else                                    { chance = 0.015; }
}

// ---- busy chat: lines to the whole lobby, bait and personal questions, someone who's down ----
// gm_botchat 3 is a busy pub: most lines said to everyone ("you guys awake", "anyone from cali",
// "hello?") get answers from two to four bots, a second or few apart, each its own (the model
// writes each one when it's on, from that bot's own card; else the written lines), and the later
// ones may answer the earlier ones ("lol cali gang"). gm_botchat 2 answers now and then, 1 rarely.
// Personal questions get in-character answers from the bot's made-up life (persona(): an age,
// a city, a job or school, from its name and traits, the same every time); teasing gets teasing
// back; nothing sexual from a bot whose persona is under 18. Someone who sounds really down
// ("i want to die", not a game joke) gets a plain "u good?" and no trash talk from anyone for a
// few minutes, whatever the settings.

new Float:g_DistressUntil[33]
new g_RespSkip                       // responder(): bots already answering this line (bits)
new bool:g_AiQuiet[33]               // the model's line starts no thread (a bot joining in)
new g_GroupLine                      // counts lines said to the group (a late joiner checks it's still the newest)
new g_LastJoinBot                    // the last bot that joined in (the next one may answer it)
new Float:g_GroupLineAt              // when the newest line to everyone came

// Someone sounding really down (self-harm talk, not "kys" at someone)
bool:distress_line(const msg[])
{
	static const D[][] = { "kill myself", "killing myself", "kms", "end my life", "end it all", "want to die", "want to die honestly",
		"suicide", "suicidal", "hang myself", "cut myself", "cutting myself", "hate my life", "dont want to live", "do not want to live",
		"nobody would miss me", "no reason to live", "im so depressed", "i am so depressed", "im depressed", "i am depressed",
		"want to end it", "better off dead", "i should just die" }
	return any_in(msg, D, sizeof D)
}

// Lines answering someone really down or with real bad news: plain words, no model, no decoration
bool:solemn_section(const section[])
{
	return equal(section, "r_distress") || equal(section, "r_irl_grave")
}

bool:distressed(id)
{
	return id > 0 && id <= MaxClients && g_DistressUntil[id] > get_gametime()
}

// The words that say a line is to everyone ("you guys", "anyone", "yall", "hello?")
bool:group_words(const msg[])
{
	static const G[][] = { "who", "whos", "chat" }
	return crowd_words(msg) || anyone_words(msg) || any_in(msg, G, sizeof G) || (phrase_is(msg, "hello") && contain(msg, "?") != -1)
}

// Words for several people at once ("guys", "everyone", "you all", "both of you", "who wants"):
// several bots answer
bool:crowd_words(const msg[])
{
	static const G[][] = { "you guys", "you all", "yall", "y all", "ya all", "everyone", "everybody", "everyones", "guys",
		"all of you", "people", "lads", "boys", "team", "fellas", "fellows", "gents", "you two", "you 2", "both of you", "you both",
		"any of you", "one of you", "either of you", "who wants", "who else", "yous", "youse", "ladies",
		"two of you", "2 of you", "three of you", "3 of you", "some of you", "few of you", "couple of you" }
	return any_in(msg, G, sizeof G) || all_said(msg)
}

// "anyone", "someone": whoever's first (one or two answer)
bool:anyone_words(const msg[])
{
	static const G[][] = { "anyone", "anybody", "someone", "somebody", "any1", "some1" }
	return any_in(msg, G, sizeof G)
}

// "all" meaning everyone: "hi all", "gg all", "how are you all", "thanks all" (the line's last
// word, or "all of", "all you"); not "all in", "thats all", "at all", "all good", "all day"
bool:all_said(const msg[])
{
	if (!word_in(msg, "all"))
		return false
	static const NOT[][] = { "thats all", "that is all", "is that all", "at all", "after all", "all in", "all good", "all day",
		"all night", "all the", "all over", "all right", "all set", "all yours", "all mine", "all i", "all im", "all he", "all they",
		"all we", "all u", "all it", "all its", "above all", "not all", "all gone", "all dead", "all out", "for all", "all for", "once and for all" }
	if (any_in(msg, NOT, sizeof NOT))
		return false
	// (the last word: "gg all", "night all", "how are you all")
	new l = strlen(msg)
	while (l > 0 && !isalnum(msg[l - 1]))
		l--
	if (l >= 3 && equal(msg[l - 3], "all", 3) && (l == 3 || !isalnum(msg[l - 4])))
		return true
	return word_in(msg, "all of you") || word_in(msg, "all you") || word_in(msg, "you all")
}

// "you two", "both of you": the two nearest
bool:two_said(const msg[])
{
	static const TWO[][] = { "you two", "you 2", "both of you", "you both", "both you" }
	return any_in(msg, TWO, sizeof TWO)
}

// Bait, personal questions and lobby-wide small talk, before the usual word lists ("how old are
// you" isn't "how did i die"); "" none. msg is normalized (u -> you, ur -> your)
social_section(const msg[], section[], len)
{
	section[0] = 0
	static const CRUDE[][] = { "nudes", "nude", "sex", "sexy", "horny", "boobs", "tits", "dick", "pussy", "naked", "porn",
		"virgin", "send pics", "send pic", "bra", "daddy", "thicc", "onlyfans", "kiss me", "marry me", "date me", "be my gf",
		"my gf", "your gf", "a gf", "girlfriend", "boyfriend", "any girls", "girls here", "a girl", "are you a girl", "boy or girl",
		"cock", "penis", "inches", "balls", "small dick", "tiny dick" }
	static const AGE[][] = { "how old", "your age", "what age", "age?", "asl", "born in", "what year were you", "are you 12",
		"you 12", "12 or what", "12 year old", "12 years old", "are you a kid", "are you kids", "you kids", "are you old", "in school still" }
	static const FROM[][] = { "anyone from", "anybody from", "anyone here from", "anybody here from", "where are you from",
		"where you from", "where are you guys from", "where you guys from", "where yall from", "where is everyone from", "wheres everyone from",
		"what country", "which country", "where do you live", "where do you guys live", "what state", "where in the world",
		"what timezone", "what time is it for you", "what time is it there", "what time is it where", "time is it where", "time there", "from europe", "from usa", "from america", "from cali",
		"from california", "from texas", "from uk", "from brazil", "from russia", "from germany", "from poland" }
	static const MOM[][] = { "your mom", "your mum", "yo mama", "yo momma", "your sister" }
	static const WEATHER[][] = { "weather", "raining", "snowing", "hot there", "cold there" }
	static const JOB[][] = { "for work", "for a living", "your job", "do you work", "you work", "what do you do", "what do you guys do",
		"in school", "what grade", "what school", "in college", "at uni", "go to school", "have school", "have work tomorrow" }
	static const IRL[][] = { "real name", "your name", "whats your name", "what is your name", "irl", "in real life", "your face",
		"your voice", "what music", "music you", "music do you", "eating", "for dinner", "drunk", "high rn", "single", "married", "your mom",
		"pizza", "pets", "a cat", "my cat", "a dog", "my dog", "wc3", "warcraft", "other games", "what games" }
	static const HOWRU[][] = { "how are you", "how are you guys", "how are yall", "how is everyone", "hows everyone", "hows everyones",
		"how is everyones", "hows it going", "how you doing", "how are you doing", "hows your night", "hows your day", "how was your day",
		"how is your night", "hows the night", "everyones night", "you guys good", "you good" }
	// (run 9) stories, life stories, fun asks, vibes: lines the model now plays along with
	static const STORY[][] = { "story", "stories", "tell me a joke", "tell us a joke", "a joke", "weirdest thing", "craziest thing",
		"funniest thing", "scariest thing", "fairy tale", "bedtime" }
	static const LIFE[][] = { "about your life", "about their life", "your life story", "life story", "about yourself", "about urself",
		"tell me about you", "your story", "about ur life", "describe yourself" }
	static const FUN[][] = { "dance", "be silly", "do a trick", "sing", "barrel roll", "like a pirate", "like a chicken", "say hi",
		"everybody wave", "hype man", "circle around", "run circles", "spin around", "do a flip", "make a noise" }
	static const VIBE[][] = { "feeling cool", "feeling good", "anyone feeling", "having fun", "whats up team", "what we doing",
		"whats going on", "good vibes", "whos tired", "anyone bored" }
	static const HERE[][] = { "you guys awake", "you awake", "anyone awake", "are you awake", "you guys there", "hear me", "anyone alive",
		"where everyone", "where is everyone", "wheres everyone", "where did everyone go",
		"so quiet", "server dead", "server is dead", "is this server dead", "dead in here", "anyone talking", "nobody talks", "talk to me" }
	if (banter_section(msg, section, len, true))
		return
	if (any_in(msg, CRUDE, sizeof CRUDE))
		copy(section, len, "r_crude")
	else if (contain(msg, "gay") != -1 || word_in(msg, "lesbian") || (word_in(msg, "straight") && (word_in(msg, "you") || word_in(msg, "are")))
		|| any_in(msg, MOM, sizeof MOM))
		copy(section, len, "r_tease")
	else if (any_in(msg, LIFE, sizeof LIFE))
		copy(section, len, "r_life")
	else if (any_in(msg, STORY, sizeof STORY))
		copy(section, len, "r_story")
	else if (any_in(msg, AGE, sizeof AGE))
		copy(section, len, "r_age")
	else if (any_in(msg, WEATHER, sizeof WEATHER))
		copy(section, len, "r_weather")
	else if (any_in(msg, FROM, sizeof FROM))
		copy(section, len, "r_from")
	else if (any_in(msg, JOB, sizeof JOB))
		copy(section, len, "r_job")
	else if (any_in(msg, HOWRU, sizeof HOWRU))
		copy(section, len, "r_howru")
	else if (any_in(msg, VIBE, sizeof VIBE))
		copy(section, len, "r_vibe")
	else if (any_in(msg, FUN, sizeof FUN))
		copy(section, len, "r_fun")
	else if (any_in(msg, HERE, sizeof HERE) || phrase_is(msg, "hello") || phrase_is(msg, "hello?") || phrase_is(msg, "helo"))
		copy(section, len, (contain(msg, "?") != -1 || phrase_is(msg, "hello")) && count_words(msg) <= 2 ? "r_here" : "r_group_here")
	else if (any_in(msg, IRL, sizeof IRL) && (group_words(msg) || contain(msg, "?") != -1 || word_in(msg, "you") || word_in(msg, "your")))
	{
		// the topic, so the written answer fits ("what music" isn't answered "pizza")
		static const NAMEW[][] = { "real name", "your name", "whats your name", "what is your name" }
		static const MUSICW[][] = { "music", "listen to", "listening to", "song", "songs", "band" }
		static const FOODW[][] = { "eating", "eat", "dinner", "food", "pizza", "lunch", "hungry" }
		static const DRINKW[][] = { "drunk", "drinking", "high rn", "beer", "drink" }
		static const PETW[][] = { "cat", "dog", "pets", "pet" }
		static const GAMEW[][] = { "wc3", "warcraft", "other games", "what games", "play other" }
		copy(section, len, any_in(msg, NAMEW, sizeof NAMEW) ? "r_irl_name" : any_in(msg, MUSICW, sizeof MUSICW) ? "r_irl_music"
			: any_in(msg, FOODW, sizeof FOODW) ? "r_irl_food" : any_in(msg, DRINKW, sizeof DRINKW) ? "r_irl_drink"
			: any_in(msg, PETW, sizeof PETW) ? "r_irl_pet" : any_in(msg, GAMEW, sizeof GAMEW) ? "r_irl_games" : "r_irl")
	}
	if (!section[0])
		banter_section(msg, section, len, false)
}

// Sections a whole lobby answers (several bots, at gm_botchat 3)
bool:group_section(const section[])
{
	if (equal(section, "r_irl_", 6))
		return true
	static const G[][] = { "r_group", "r_group_here", "r_here", "r_howru", "r_age", "r_from", "r_weather", "r_job", "r_irl", "r_tease",
		"r_crude", "r_question", "r_hi", "r_bye", "r_bot", "r_gg", "r_gl", "r_map_good", "r_map_bad", "r_wb", "r_story", "r_life", "r_fun", "r_vibe" }
	for (new i = 0; i < sizeof G; i++)
		if (equal(section, G[i]))
			return true
	return false
}

// Bait and personal questions: never answered with silence when the model says <silent> (a
// brush-off or a joke from the written lines instead)
bool:bait_section(const section[])
{
	if (equal(section, "r_irl_", 6))
		return true
	static const B[][] = { "r_age", "r_from", "r_weather", "r_job", "r_irl", "r_tease", "r_crude", "r_group", "r_group_here", "r_howru", "r_here",
		"r_story", "r_life", "r_fun", "r_vibe" }
	for (new i = 0; i < sizeof B; i++)
		if (equal(section, B[i]))
			return true
	return false
}

// How chatty the level makes answers to people: the chance at least, and a second voice
heard_level(const section[], bool:group, &Float:chance, &Float:second)
{
	new lv = get_pcvar_num(g_pLevel)
	new bool:light = equal(section, "r_ack") || equal(section, "r_lol") || equal(section, "r_wtf")
	switch (lv)
	{
		case 1:
		{
			chance *= 0.6
			second *= 0.5
		}
		case 3:
		{
			chance = floatmax(chance, group ? 0.92 : light ? 0.55 : chance * 1.6)
			second = floatmax(second, group ? 0.85 : 0.25)
		}
		default:
		{
			chance = floatmax(chance, group ? 0.45 : light ? 0.1 : chance)
			second = floatmax(second, group ? 0.25 : second)
		}
	}
}

// After the first answer to a line to everyone: how many more bots join in (gm_botchat 3: one to
// three, so two to four in all; 2: now and then one; 1: almost never)
group_more(Float:second)
{
	new lv = get_pcvar_num(g_pLevel)
	if (random_float(0.0, 1.0) > second * (0.6 + 0.4 * floatmin(personality(), 1.5)))
		return 0
	if (lv < 3)
		return 1
	new n = 1
	if (random_float(0.0, 1.0) < 0.55)
		n++
	if (random_float(0.0, 1.0) < 0.22)
		n++
	return n
}

// A bot joining in on a line to everyone, a moment after the others: "<human> <team> <section> <line no> <prev bot>"
public task_group_join(const data[])
{
	new a[6], b[4], sec[24], c[8], d[6], e[4]
	parse(data, a, charsmax(a), b, charsmax(b), sec, charsmax(sec), c, charsmax(c), d, charsmax(d), e, charsmax(e))
	new human = str_to_num(a), bool:team = str_to_num(b) == 1, prev = str_to_num(d)
	if (!prev)
		prev = g_LastJoinBot
	// (a newer line to everyone came meanwhile: that one's answered now)
	if (!is_user_connected(human) || g_GroupLine != str_to_num(c))
		return
	// (fmt 9) the bot before it still typing (or the model still writing): wait for its line, so this one
	// sees it and answers differently, or reacts to it (a second at a time, 6 s at most)
	new tries = str_to_num(e)
	if (model_on() && model_fmt() >= 9 && prev && is_user_connected(prev) && tries < 6
		&& (g_AiState[prev] || g_SpokeAt[prev] < g_GroupLineAt))
	{
		set_task(1.0, "task_group_join", 0, fmt("%s %s %s %s %d %d", a, b, sec, c, prev, tries + 1), 52)
		return
	}
	new bot = responder(human, 0, WHO_ANY, team)
	if (!bot || bot == prev || g_AiState[bot] || named_busy(bot, get_gametime()))
		return
	g_RespSkip |= 1 << (bot & 31)
	g_LastJoinBot = bot
	g_SecondModel = true
	// now and then it answers the bot before it instead ("same", "lol cali gang"), more so with
	// the written lines (the model sees the others' lines in the chat anyway)
	// (never after real bad news: "imagine" to the bot before it reads as mocking the person)
	if (!solemn_section(sec) && prev && is_user_connected(prev) && is_user_bot(prev) && random_float(0.0, 1.0) < (model_on() ? 0.2 : 0.35))
	{
		g_BanterDepth[bot] = 1
		answer(bot, "r_banter", prev, team, 0.0, true)
	}
	else
		answer(bot, sec, human, team, 0.0, true)
	g_SecondModel = false
	if (g_Tracing)
		trace_bot(bot)
	g_NamedNext[bot] = get_gametime() + random_float(3.0, 6.0)
}

// gm_botchat 3: two bots that just answered may go back and forth once ("lol same" - "cali gang")
public task_banter_back(const data[])
{
	new a[4], b[4], c[4], d[4]
	parse(data, a, charsmax(a), b, charsmax(b), c, charsmax(c), d, charsmax(d))
	new bot = str_to_num(a), other = str_to_num(b), bool:team = str_to_num(c) == 1
	if (!is_user_connected(bot) || !is_user_connected(other) || g_AiState[bot] || !can_answer(bot, other))
		return
	// (a thread going on: not when the model is swamped, and it counts toward the chat's rate cap)
	new Float:now = get_gametime()
	if ((str_to_num(d) > 1 && model_busy() >= 2) || rate_capped(now))
		return
	cap_count(now)
	g_BanterDepth[bot] = max(str_to_num(d), 1)
	g_SecondModel = true
	answer(bot, "r_banter", other, team, 0.0, true)
	g_SecondModel = false
}

// ---- the bot's made-up life (persona) ----
new const PERSONA_REG[][] = { "us", "uk", "de", "se", "pl", "ru", "br", "fr", "nl", "es", "au", "fi", "dk" }
new const PERSONA_CITY[][] = {
		"seattle,chicago,houston,ohio,jersey,cali,florida,denver,boston,phoenix,atlanta,michigan,vegas,portland",
		"london,manchester,leeds,glasgow,bristol,birmingham,liverpool,newcastle",
		"berlin,hamburg,munich,cologne,frankfurt,stuttgart,dresden",
		"stockholm,gothenburg,malmo,uppsala,umea",
		"warsaw,krakow,wroclaw,gdansk,poznan,lodz",
		"moscow,piter,kazan,novosibirsk,ekb,samara",
		"sao paulo,rio,bh,curitiba,porto alegre,recife",
		"paris,lyon,marseille,lille,toulouse,nantes",
		"amsterdam,rotterdam,utrecht,eindhoven,groningen",
		"madrid,barcelona,valencia,sevilla,bilbao",
		"sydney,melbourne,brisbane,perth,adelaide",
		"helsinki,tampere,oulu,turku",
		"copenhagen,aarhus,odense,aalborg" }
// From its name and traits, so a regular is always the same person: an age (mostly teens to
// 30s; gm_people's age trait: kid 13-15, teen 15-19, adult 19-34, old 35-48), a city in its
// region (gm_people's region, as its lang shows), a job or school for that age
persona(bot, &age, city[], clen, job[], jlen)
{
	new h = model_hash(bot), tr[12]
	model_trait(bot, "age", tr, charsmax(tr))
	new r1 = h % 1000, r2 = (h / 1000) % 1000, r3 = (h / 7) % 997
	if (equal(tr, "kid"))
		age = 13 + r1 % 3
	else if (equal(tr, "teen"))
		age = 15 + r1 % 5
	else if (equal(tr, "old"))
		age = 35 + r1 % 14
	else if (equal(tr, "adult"))
		age = r1 < 450 ? 19 + r1 % 6 : r1 < 850 ? 25 + r1 % 6 : 31 + r1 % 4
	else
		age = r1 < 250 ? 16 + r1 % 3 : 19 + r1 % 13
	model_trait(bot, "region", tr, charsmax(tr))
	new reg, bool:known
	for (new i = 0; i < sizeof PERSONA_REG; i++)
		if (equal(tr, PERSONA_REG[i]))
		{
			reg = i
			known = true
		}
	new list[128], parts[16][24]
	copy(list, charsmax(list), PERSONA_CITY[reg])
	new n = explode_string(list, ",", parts, sizeof parts, charsmax(parts[]))
	copy(city, clen, parts[r2 % max(n, 1)])
	// a bot of another language lives where that's spoken, and says so in the line's language
	// ([_city], [_job_*] in its style file); in English the English lists for its region
	new lang = g_FillLang
	if (bot >= 1 && bot <= MaxClients && g_Lang[bot] > 0 && (lang == g_Lang[bot] || !known))
		lang_style(g_Lang[bot], "_city", r2, city, clen)
	// (the same lists as chatty/gen/persona9.py: run 9 learned these lives)
	static const KID[][] = { "8th grade", "9th grade", "middle school", "school lol", "on break from school" }
	static const TEEN_Y[][] = { "high school", "10th grade", "school, sadly", "freshman year", "on break from school" }
	static const TEEN_O[][] = { "high school", "11th grade", "senior year", "school, sadly", "on break from school", "burger place on weekends" }
	static const YOUNG[][] = { "college", "uni", "pizza place", "warehouse job", "apprentice electrician", "call center", "uni, comp sci",
		"gas station nights", "barista", "between jobs" }
	static const MID[][] = { "IT support", "warehouse", "line cook", "electrician", "office job", "mechanic", "delivery driver", "night shift at a hotel",
		"sysadmin", "retail, kill me", "carpenter", "bartender", "night-shift nurse", "security guard", "new dad" }
	static const OLD[][] = { "accountant", "truck driver", "teacher", "sysadmin", "plumber", "dad of 2", "nurse", "engineer", "dad of 3, kids asleep",
		"night-shift nurse" }
	// (a style file's "m|" jobs are a man's - "papa von 2", "батя двоих": a woman gets one of the others)
	if (lang > 0 && lang == g_Lang[bot] && lang_style_sex(lang, age < 15 ? "_job_kid" : age < 19 ? "_job_teen" : age < 24 ? "_job_young" : age < 35 ? "_job_mid" : "_job_old", r3, bot_is_woman(bot), job, jlen))
		return
	if (age < 15)
		copy(job, jlen, KID[r3 % sizeof KID])
	else if (age < 17)
		copy(job, jlen, TEEN_Y[r3 % sizeof TEEN_Y])
	else if (age < 19)
		copy(job, jlen, TEEN_O[r3 % sizeof TEEN_O])
	else if (age < 24)
		copy(job, jlen, YOUNG[r3 % sizeof YOUNG])
	else if (age < 35)
		copy(job, jlen, MID[r3 % sizeof MID])
	else
		copy(job, jlen, OLD[r3 % sizeof OLD])
	// a woman: "new mom", "mom of 2" (the training data's womanize() does the same swap)
	if (bot_is_woman(bot))
		replace_word(job, jlen, "dad", "mom")
}

// (fmt 9) A habit that shows when it talks, from its archetype (else from its name), as persona9.py has it
persona_quirk(bot, out[], len)
{
	static const QA[][] = { "blames_lag", "lagger_56k", "hacker_accuser", "salty", "salty_vet", "rager", "whiner", "sore_loser", "rage_quitter",
		"blames_team", "self_blamer", "apologizer", "nice_guy", "polite_regular", "gg_every_map", "humble_newbie", "chill_regular", "tryhard",
		"esports_wannabe", "pug_player", "clan_member", "clan_recruiter", "ex_clan_vet", "joker", "meme_quoter", "leet_kid", "spray_artist",
		"dry_wit", "stats_nerd", "troll", "silent_regular", "lurker", "lurker_sniper", "ninja", "just_plays", "quiet_good_player", "dad_gamer",
		"dad_after_work", "old_timer", "beta_vet", "nostalgic_15", "night_owl", "half_asleep", "brb_food", "afk_er", "yapper", "overconfident",
		"deagle_cowboy", "headshot_guy", "awp_whore", "kid", "screaming_kid", "hype_kid", "confused_newbie", "newbie", "backseat_gamer", "caller",
		"knife_maniac", "nade_spammer", "weird_gun_guy", "shotgun_fan", "movement_nerd", "bhop_kid", "teen_rusher", "school_kid", "camper",
		"corner_camper" }
	static const QQ[][] = { "blames lag for every death", "on 56k, blames lag", "calls everyone a hacker", "tilts fast", "tilts fast",
		"rages, then laughs it off", "complains about everything", "hates losing", "threatens to quit", "blames the team", "blames himself",
		"says sorry a lot", "wholesome, hypes people up", "wholesome, hypes people up", "wholesome, hypes people up", "wholesome, hypes people up",
		"chill, goes with anything", "try-hard, takes pubs serious", "try-hard, takes pubs serious", "try-hard, takes pubs serious",
		"talks up his clan", "talks up his clan", "old cpl stories", "meme lord, jokes about everything", "meme lord, jokes about everything",
		"types in 1337 sometimes", "proud of his spray", "dry one-liners", "quotes his stats", "trolls for fun", "quiet, rare one-liners",
		"quiet, rare one-liners", "quiet, rare one-liners", "quiet, rare one-liners", "quiet, rare one-liners", "quiet, rare one-liners",
		"dad sneaking a game in", "dad sneaking a game in", "remembers beta 5", "remembers beta 5", "says 1.5 was better", "up way too late",
		"half asleep", "always eating", "always afk", "never stops typing", "brags about his aim", "brags about his aim", "brags about his aim",
		"awp or nothing", "hyper kid", "hyper kid", "hyper kid", "asks dumb questions", "asks dumb questions", "backseats everyone",
		"bossy caller", "knife crazy", "nade spammer", "loves weird guns", "loves weird guns", "bhop nerd", "bhop nerd", "rushes everything",
		"complains about school", "proud camper", "proud camper" }
	static const QX[][] = { "loves his cat", "always hungry", "sarcastic", "says 1.6 beats source", "talks about his car",
		"thinks hitboxes are rigged", "tells bad jokes", "chill, goes with anything", "overshares about work", "laughs at everything" }
	new arch[32]
	if (g_PeopleLib)
		people_arch(bot, arch, charsmax(arch))
	for (new i = 0; i < sizeof QA && arch[0]; i++)
		if (equal(arch, QA[i]))
		{
			copy(out, len, QQ[i])
			quirk_sex(bot, out, len)
			return
		}
	copy(out, len, QX[(model_hash(bot) / 13) % sizeof QX])
	quirk_sex(bot, out, len)
}

// A woman's habit reads as hers: "loves her cat", "blames herself", "mom sneaking a game in"
quirk_sex(bot, out[], len)
{
	if (!bot_is_woman(bot))
		return
	replace_word(out, len, "his", "her")
	replace_word(out, len, "himself", "herself")
	replace_word(out, len, "dad", "mom")
}

bool:persona_minor(bot)
{
	new age, city[24], job[32]
	persona(bot, age, city, charsmax(city), job, charsmax(job))
	return age < 18
}

// {age} {city} {job} in a line: the speaking bot's own
fill_persona(bot, text[], len)
{
	if (contain(text, "{age}") == -1 && contain(text, "{city}") == -1 && contain(text, "{job}") == -1)
		return
	// a friend made after a real player has no made-up life: an age, a city or a job would read as
	// facts about that person, so it shrugs the question off instead
	if (fictional_bot(bot))
	{
		static const DODGE[][] = { "lol not telling", "why u asking", "doesnt matter, just play", "secret", "here to frag not to chat",
			"nice try lol", "next question", "ask me after the map" }
		copy(text, len, DODGE[random(sizeof DODGE)])
		return
	}
	new age, city[24], job[32]
	persona(bot, age, city, charsmax(city), job, charsmax(job))
	replace_string(text, len, "{age}", fmt("%d", age))
	replace_string(text, len, "{city}", city)
	replace_string(text, len, "{job}", job)
}

// The section for what was said, or "" (msg in lowercase)
classify(const msg[], section[], len)
{
	section[0] = 0
	// bait, personal questions, small talk to the lobby: before the word lists below
	social_section(msg, section, len)
	if (section[0])
		return
	if (equal(msg, "o/") || equal(msg, "\o"))
	{
		copy(section, len, "r_hi")
		return
	}
	if (equal(msg, "re") || equal(msg, "back") || equal(msg, "back."))
	{
		copy(section, len, "r_wb")
		return
	}
	// "die" on its own: at whoever just killed them (or they killed)
	if (equal(msg, "die") || equal(msg, "die!"))
	{
		copy(section, len, "r_noob")
		return
	}
	// "who killed me", "what got me"
	static const WHOKILL[][] = { "who killed me", "who got me", "what killed me", "what got me", "who was that", "who shot me" }
	if (any_in(msg, WHOKILL, sizeof WHOKILL))
	{
		copy(section, len, "r_whokilled")
		return
	}
	// "where do i go", "what do i do"
	static const WHEREGO[][] = { "where do i go", "where should i go", "where to go", "what do i do", "what should i do",
		"where do we go", "where should we go", "what do we do", "whats the plan", "what is the plan" }
	if (any_in(msg, WHEREGO, sizeof WHEREGO))
	{
		copy(section, len, "r_where_go")
		return
	}
	// "why did we lose", "how did we lose that"
	if ((word_in(msg, "why") || word_in(msg, "how")) && (word_in(msg, "lose") || word_in(msg, "lost")) && (word_in(msg, "we") || word_in(msg, "did")))
	{
		copy(section, len, "r_lost_round")
		return
	}
	// "time?": the map's time left
	if (equal(msg, "time") || equal(msg, "time?") || equal(msg, "time??"))
	{
		copy(section, len, "r_timeleft")
		return
	}
	// "nice one bot", "gg bots", "not bad bot": praise, not a bot accusation
	if (word_in(msg, "bot") || word_in(msg, "bots"))
	{
		static const PRAISE[][] = { "nice", "ns", "gj", "wp", "good", "well played", "not bad", "great", "ty", "thanks" }
		for (new i = 0; i < sizeof PRAISE; i++)
			if (word_in(msg, PRAISE[i]))
			{
				copy(section, len, "r_nice_from_human")
				return
			}
		if (word_in(msg, "gg") || word_in(msg, "ggs"))
		{
			copy(section, len, "r_gg")
			return
		}
	}
	// "wheres the bomb", "bomb?", "who has c4"
	if ((word_in(msg, "bomb") || word_in(msg, "c4")) && (contain(msg, "?") != -1 || word_in(msg, "where") || word_in(msg, "wheres") || word_in(msg, "who")))
	{
		copy(section, len, "r_bomb")
		return
	}
	// "anyone here?", "anyone alive"
	static const HERE[][] = { "anyone here", "anybody here", "is anyone here", "anyone alive", "anyone on", "hello anyone", "anyone there" }
	if (any_in(msg, HERE, sizeof HERE) || phrase_is(msg, "anyone") || phrase_is(msg, "anybody"))
	{
		copy(section, len, "r_here")
		return
	}
	// what the usual words say comes first ("this server lags" is lag), the insults after a topic
	// (a map or team word with an opinion: the opinion wins, "this map is slow" isn't a "wait")
	new pol = polarity(msg)
	static const MAPW[][] = { "map", "this map", "server", "this server", "maps" }
	static const TEAMW[][] = { "our team", "this team", "my team", "we", "we are", "were", "team" }
	new bool:topic = pol != 0 && (any_in(msg, MAPW, sizeof MAPW) || any_in(msg, TEAMW, sizeof TEAMW))
	new first_hit[24]
	heard_word(msg, first_hit, charsmax(first_hit))
	// lag is lag, whatever else is said about the server
	if (equal(first_hit, "r_lag") || word_in(msg, "lags") || word_in(msg, "lagging") || word_in(msg, "laggy"))
	{
		copy(section, len, "r_lag")
		return
	}
	if (!topic && first_hit[0] && !insult_section(first_hit) && !equal(first_hit, "r_nice_from_human") && !equal(first_hit, "r_lol")
		&& !equal(first_hit, "r_question"))
	{
		copy(section, len, first_hit)
		return
	}
	// a topic before an insult: the map or the server ("this map sucks", "love this map"), the
	// team ("we suck", "good team", "we are not bad"), each said well or badly
	if (pol && any_in(msg, MAPW, sizeof MAPW) && !word_in(msg, "next") && !word_in(msg, "what"))
	{
		copy(section, len, pol > 0 ? "r_map_good" : "r_map_bad")
		return
	}
	static const TEAM_BAD[][] = { "we suck", "team sucks", "we are bad", "were bad", "we are trash", "were trash", "we lost again",
		"worst team", "team is bad", "team is trash" }
	static const TEAM_GOOD[][] = { "good team", "nice team", "great team", "best team", "we are good", "were good", "we are doing good",
		"we are winning", "love this team" }
	if (!word_in(msg, "join") && !word_in(msg, "switch"))
	{
		if (any_in(msg, TEAM_BAD, sizeof TEAM_BAD) || (pol < 0 && any_in(msg, TEAMW, sizeof TEAMW)))
		{
			copy(section, len, "r_team_bad")
			return
		}
		if (any_in(msg, TEAM_GOOD, sizeof TEAM_GOOD) || (pol > 0 && any_in(msg, TEAMW, sizeof TEAMW)))
		{
			copy(section, len, "r_team_good")
			return
		}
	}
	// "sick", "insane", "clutch", "beast": praise when it's about something just now ("that was
	// sick", "so clutch", a short line, a bot's kill a moment ago)
	static const WOW[][] = { "sick", "insane", "clutch", "beast" }
	static const SOWOW[][] = { "so sick", "so insane", "so clutch", "that was sick", "that was insane", "that was clutch" }
	static const ME[][] = { "i", "im", "of", "feel" }
	if (any_in(msg, WOW, sizeof WOW) && (count_words(msg) <= 3 || any_in(msg, SOWOW, sizeof SOWOW) || word_in(msg, "nice")
		|| (get_gametime() - g_LastBotKillAt < 10.0 && !any_in(msg, ME, sizeof ME))))
	{
		copy(section, len, "r_nice_from_human")
		return
	}
	heard_word(msg, section, len)
	// a question or a line to everyone ("who up playin", "anyone else drunk", "is this server dead"):
	// the lobby answers
	static const ALLW[][] = { "everyone", "everybody", "you guys", "yall", "you all" }
	if ((!section[0] || equal(section, "r_question") || equal(section, "r_lol") || equal(section, "r_how")
		|| (equal(section, "r_where") && any_in(msg, ALLW, sizeof ALLW))) && group_words(msg)
		&& (contain(msg, "?") != -1 || count_words(msg) >= 3))
	{
		copy(section, len, "r_group")
		return
	}
	if (section[0])
		return
	// a question without the "?" ("is this a pug", "anyone up for a scrim"): the model may know;
	// not "will do", "who cares", "why not"
	static const ASK[][] = { "is", "are", "do", "does", "should", "why", "who", "anyone", "can", "could", "would", "will" }
	static const ACK[][] = { "will do", "can do", "do it", "do that", "who cares", "why not", "is fine", "can you not", "could be",
		"would be", "should be", "does it matter", "are you sure" }
	new first[16]
	copyc(first, charsmax(first), msg, ' ')
	if (any_in(msg, ACK, sizeof ACK) || (count_words(msg) < 3 && !word_in(msg, "you")))
		return
	for (new i = 0; i < sizeof ASK; i++)
		if (equal(first, ASK[i]) && msg[strlen(first)])
		{
			copy(section, len, "r_question")
			return
		}
}

// The first HEARD word in msg, and its section ("" none); a foreign hello that's part of a
// bot's name here ("ola" with Olaf in) is the name
heard_word(const msg[], section[], len)
{
	static const HELLOS[][] = { "bonjour", "salut", "hallo", "moin", "privet", "ola", "ciao", "hej", "siema", "hoi" }
	section[0] = 0
	// the word that comes first in the line ("gg wp merci" is a gg); at the same place the
	// longer one ("nice try", not "nice"); "ez" anywhere is gloating ("gg ez")
	new best = -1, bestat = 9999, bestlen
	for (new w = 0; w < sizeof HEARD; w++)
	{
		new at = word_at(msg, HEARD[w][0])
		if (at < 0)
			continue
		new bool:hello
		for (new h = 0; h < sizeof HELLOS; h++)
			if (equal(HEARD[w][0], HELLOS[h]))
				hello = true
		if (hello && in_bot_name(HEARD[w][0]))
			continue
		if (equal(HEARD[w][1], "r_ez"))
			at = -1
		new l = strlen(HEARD[w][0])
		if (at < bestat || (at == bestat && l > bestlen))
		{
			best = w
			bestat = at
			bestlen = l
		}
	}
	if (best >= 0)
		copy(section, len, HEARD[best][1])
}

// Where `word` first stands as a whole word in msg (-1 not at all; "?" anywhere)
word_at(const msg[], const word[])
{
	if (word[0] == '?')
	{
		new q = contain(msg, "?")
		return q < 0 ? -1 : q
	}
	new len = strlen(word), from = 0, at
	while ((at = contain(msg[from], word)) != -1)
	{
		new s = from + at
		new before = s > 0 ? msg[s - 1] : ' ', after = msg[s + len]
		if (!isalnum(before) && !isalnum(after))
			return s
		from = s + 1
	}
	return -1
}

// `word` is part of a bot's name here
bool:in_bot_name(const word[])
{
	new parts[4][24]
	for (new i = 1; i <= MaxClients; i++)
	{
		if (!is_user_connected(i) || !is_user_bot(i))
			continue
		new n = name_parts(i, parts, 4)
		for (new p = 0; p < n; p++)
			if (equal(parts[p], word))
				return true
	}
	return false
}

bool:insult_section(const section[])
{
	return equal(section, "r_noob") || equal(section, "r_trash") || equal(section, "r_ez") || equal(section, "r_camping")
}

// What a line thinks of something: 1 good, -1 bad, 0 neither ("not fun" is bad, "not bad" good)
polarity(const msg[])
{
	static const BAD[][] = { "suck", "sucks", "sux", "suks", "sucky", "bad", "trash", "awful", "boring", "hate", "worst", "lame",
		"ugly", "garbage", "rubbish", "terrible", "horrible", "crap", "slow" }
	static const GOOD[][] = { "love", "best", "great", "good", "fun", "nice", "favourite", "favorite", "cool", "awesome", "amazing",
		"like", "enjoy" }
	static const NEG[][] = { "not", "isnt", "never", "dont", "doesnt", "didnt", "aint", "wasnt", "arent" }
	if (word_in(msg, "cant stand"))
		return -1
	// the words in order; the first opinion word decides, turned round by a "not" one or two
	// words before it ("not that bad" is good, "not fun" bad)
	new words[16][16], n
	for (new i = 0; msg[i] && n < 16; )
	{
		while (msg[i] && !isalnum(msg[i]))
			i++
		new k
		while (msg[i] && isalnum(msg[i]))
		{
			if (k < 15)
				words[n][k++] = msg[i]
			i++
		}
		words[n][k] = 0
		if (k)
			n++
	}
	for (new w = 0; w < n; w++)
	{
		new p
		for (new b = 0; b < sizeof BAD && !p; b++)
			if (equal(words[w], BAD[b]))
				p = -1
		for (new g = 0; g < sizeof GOOD && !p; g++)
			if (equal(words[w], GOOD[g]))
				p = 1
		if (!p)
			continue
		for (new back = 1; back <= 2 && w - back >= 0; back++)
			for (new x = 0; x < sizeof NEG; x++)
				if (equal(words[w - back], NEG[x]))
					return -p
		return p
	}
	return 0
}

// Lines that go nowhere on their own: in a thread they carry on what was being said
bool:weak_section(const section[])
{
	return !section[0] || equal(section, "r_lol") || equal(section, "r_ack") || equal(section, "r_question")
		|| equal(section, "r_named") || equal(section, "r_wtf")
}

// What people type, made easier to match: lowercase, "heyyy" -> "hey", "ggggg" -> "gg"
normalize(msg[])
{
	strtolower(msg)
	new out[128], k
	for (new i = 0; msg[i] && k < charsmax(out); i++)
	{
		new c = msg[i]
		new run = 1
		while (msg[i + run] == c)
			run++
		// a run of three or more: two of the letters English doubles ("goood" -> "good",
		// "ggg" -> "gg"), one of the rest ("heyyy" -> "hey")
		if (run >= 3)
		{
			out[k++] = c
			if (contain("oelstfpmg", fmt("%c", c)) != -1 && k < charsmax(out))
				out[k++] = c
			i += run - 1
			continue
		}
		out[k++] = c
	}
	out[k] = 0
	copy(msg, 127, out)
	slang(msg)
}

// Text-speak and common typos, as the words people mean ("u" -> "you", "plz" -> "please",
// "wehre" -> "where"); apostrophes go ("where's" -> "wheres")
slang(msg[])
{
	static const FROM[][] = { "u", "yu", "ur", "urself", "r", "plz", "pls", "plox", "wat", "wut", "wot", "wats", "wuts",
		"k", "kk", "okk", "okay", "thx", "thnx", "thanx", "bc", "cuz", "coz", "cos", "gimme", "lemme", "wanna", "gonna",
		"teh", "waht", "wehre", "whre", "wher", "hwere", "hw", "mony", "moeny", "helth", "folow", "follw", "flw", "cvr",
		"wiat", "w8", "hlod", "jmp", "spary", "sprya", "ppl", "smth", "every1", "some1", "any1", "no1", "whered",
		"n", "hes", "theyre", "wep", "weap", "wpn", "yea", "yeh", "yep" }
	static const TO[][] = { "you", "you", "your", "yourself", "are", "please", "please", "please", "what", "what", "what", "whats", "whats",
		"ok", "ok", "ok", "ok", "thanks", "thanks", "thanks", "because", "because", "because", "because", "give me", "let me", "want to", "going to",
		"the", "what", "where", "where", "where", "where", "how", "money", "money", "health", "follow", "follow", "follow", "cover",
		"wait", "wait", "hold", "jump", "spray", "spray", "people", "something", "everyone", "someone", "anyone", "no one", "where did",
		"and", "he is", "they are", "weapon", "weapon", "weapon", "yes", "yes", "yes" }
	new out[128], k, word[24]
	for (new i = 0; msg[i] && k < charsmax(out); )
	{
		if (msg[i] == 39)
		{
			i++
			continue
		}
		if (!isalnum(msg[i]))
		{
			out[k++] = msg[i++]
			continue
		}
		new w = 0
		while (msg[i] && (isalnum(msg[i]) || msg[i] == 39))
		{
			if (msg[i] != 39 && w < charsmax(word))
				word[w++] = msg[i]
			i++
		}
		word[w] = 0
		for (new f = 0; f < sizeof FROM; f++)
			if (equal(word, FROM[f]))
			{
				copy(word, charsmax(word), TO[f])
				break
			}
		k += copy(out[k], charsmax(out) - k, word)
	}
	out[k] = 0
	copy(msg, 127, out)
}

// The words in a player's name people would call them by, lowercase: "[XyZ] xX_eLiTe_Xx" ->
// "xx", "elite", "xx"; "dylan52" -> "dylan"; the game's "(1)" in front goes
name_parts(id, parts[][24], max)
{
	new name[32]
	base_name(id, name, charsmax(name))
	strtolower(name)
	return name_parts_of(name, parts, max)
}

// The words a name is called by (lowercase `name`): its letter runs, less a clan tag ("x.tag.x bob",
// ".:fox:. kit", "team8 | dime", "ivan @ esaints", "banana *vip*") and less everyday words when it has
// another ("the real hiro" is hiro: "the" in a line isn't them; "flash" alone stays Flash)
name_parts_of(const name[], parts[][24], max)
{
	new tok[8][32], nt, i
	while (name[i] && nt < sizeof tok)
	{
		while (name[i] == ' ')
			i++
		new k
		while (name[i] && name[i] != ' ' && k < 31)
			tok[nt][k++] = name[i++]
		while (name[i] && name[i] != ' ')
			i++
		tok[nt][k] = 0
		if (k)
			nt++
	}
	new bool:keep[8], kept
	for (new t = 0; t < nt; t++)
	{
		keep[t] = true
		// a separator: what's before "|" and what's after "@" is the clan or team
		if (equal(tok[t], "|"))
			for (new u = 0; u < t; u++)
				keep[u] = false
		if (equal(tok[t], "@"))
		{
			for (new u = t; u < nt; u++)
				keep[u] = false
			break
		}
		// a tag in marks: dots, colons, bars, stars, brackets inside the word
		new bool:letters, bool:marks
		for (new c = 0; tok[t][c]; c++)
		{
			if (isalpha(tok[t][c]))
				letters = true
			else if (contain(".:|=[]{}~*^^", fmt("%c", tok[t][c])) != -1)
				marks = true
		}
		if (!letters || (marks && nt > 1))
			keep[t] = false
	}
	for (new t = 0; t < nt; t++)
		if (keep[t])
			kept++
	// (nothing left: the name as it is)
	if (!kept)
		for (new t = 0; t < nt; t++)
			keep[t] = true
	new all[8][24], na
	for (new t = 0; t < nt && na < sizeof all; t++)
	{
		if (!keep[t])
			continue
		for (new c = 0; tok[t][c] && na < sizeof all; )
		{
			while (tok[t][c] && !isalpha(tok[t][c]))
				c++
			new k
			while (tok[t][c] && isalpha(tok[t][c]))
			{
				if (k < 23)
					all[na][k++] = tok[t][c]
				c++
			}
			all[na][k] = 0
			if (k)
				na++
		}
	}
	new bool:other
	for (new a = 0; a < na; a++)
		if (strlen(all[a]) >= 3 && !everyday_word(all[a]))
			other = true
	new n
	for (new p = 0; p < max; p++)
		parts[p][0] = 0
	for (new a = 0; a < na && n < max; a++)
	{
		if (other && (strlen(all[a]) < 3 || everyday_word(all[a])))
			continue
		copy(parts[n++], 23, all[a])
	}
	return n
}

// Called by that name for sure: "@flash", or "flash," / "flash:" leading the line
bool:called_by(const msg[], const part[])
{
	new at[26]
	formatex(at, charsmax(at), "@%s", part)
	if (contain(msg, at) != -1)
		return true
	new l = strlen(part)
	return equal(msg, part, l) && (msg[l] == ',' || msg[l] == ':')
}

// A word that starts an order ("pick up", "push", "hold")
bool:order_word(const w[])
{
	static const VERBS[][] = { "follow", "come", "go", "rush", "push", "flash", "smoke", "nade", "buy", "drop", "throw", "jump", "crouch",
		"hold", "wait", "stay", "stop", "plant", "defuse", "cover", "watch", "guard", "get", "give", "grab", "look", "shoot", "kill", "run",
		"dance", "spin", "do", "take", "pick", "move", "fall", "help", "copy", "lead", "knife", "reload", "save", "spray", "camp", "peek",
		"bait", "trade", "boost", "fake", "rotate", "hide", "circle", "line", "say", "switch", "use", "check", "clear", "hurry", "walk" }
	for (new i = 0; i < sizeof VERBS; i++)
		if (equal(w, VERBS[i]))
			return true
	return false
}

// A word that's an everyday word too: a name part like it is only theirs when it's clearly them
bool:everyday_word(const w[])
{
	if (common_word(w))
		return true
	for (new i = 0; i < sizeof EN_WORDS; i++)
		if (equal(w, EN_WORDS[i]))
			return true
	return false
}

// A word in msg of three letters or more that a name part starts with ("jord" for "jordan"): 2
prefix_score(const msg[], const part[])
{
	new pl = strlen(part), w[24], sec[24]
	for (new i = 0; msg[i]; )
	{
		while (msg[i] && !isalpha(msg[i]))
			i++
		new k
		while (msg[i] && isalpha(msg[i]))
		{
			if (k < charsmax(w))
				w[k++] = msg[i]
			i++
		}
		w[k] = 0
		// ("pick up that gun" isn't for Pickles, "push b" for Pushkin: everyday and order words aren't a name's start)
		if (k >= 3 && k < pl && equal(part, w, k) && !everyday_word(w) && !order_word(w))
		{
			classify(w, sec, charsmax(sec))
			if (!sec[0])
				return 2
		}
	}
	return 0
}

// `part` at the start of a word in msg ("tari" in "nice tariq")
bool:word_start_in(const msg[], const part[])
{
	new from = 0, at
	while ((at = contain(msg[from], part)) != -1)
	{
		new s = from + at
		if (s == 0 || !isalnum(msg[s - 1]))
			return true
		from = s + 1
	}
	return false
}

// Words people type all the time: a name part like these ("Good", "There", "Rush") only
// counts as the whole name, and a word like these isn't a misspelt name
bool:common_word(const w[])
{
	static const WORDS[][] = { "the", "you", "are", "and", "for", "not", "but", "get", "got", "how", "who", "why", "can",
		"all", "any", "one", "two", "out", "off", "way", "see", "saw", "now", "new", "old", "man", "its", "his", "her", "him",
		"she", "lol", "omg", "wtf", "yes", "yea", "nah", "gun", "awp", "bot", "mid", "good", "game", "there", "their", "where",
		"what", "when", "with", "this", "that", "then", "them", "they", "here", "have", "just", "like", "nice", "shot", "come",
		"cover", "follow", "money", "drop", "wait", "hold", "rush", "push", "jump", "spray", "crouch", "stop", "please",
		"thanks", "sorry", "great", "about", "again", "back", "dead", "kill", "killed", "camp", "camper", "noob", "lucky",
		"hack", "hacker", "admin", "server", "round", "team", "everyone", "anyone", "someone", "really", "right", "think",
		"would", "could", "should", "going", "gonna", "doing", "being", "after", "before", "still", "maybe", "never", "always",
		"other", "enemy", "enemies", "bomb", "site", "long", "short", "left", "alive", "health", "weapon", "where", "while",
		"knife", "pistol", "rifle", "sniper", "player", "people", "friend", "dude", "bro", "mate", "guys", "fast", "slow",
		// four letters, the ones a short name is one letter off from
		"have", "save", "gave", "wave", "made", "make", "take", "fake", "game", "came", "name", "same", "fine", "nine", "mine",
		"line", "time", "life", "love", "live", "give", "lose", "lost", "best", "rest", "last", "help", "well", "will",
		"wall", "ball", "call", "tell", "were", "more", "some", "sure", "much", "such", "pack", "kill", "fill", "late",
		"rate", "gate", "plan", "play", "okay", "face", "race", "case", "base", "boom", "room", "door", "show", "know",
		"want", "went", "need", "feel", "look", "took", "said", "says", "done", "gone", "dead", "deag", "nade", "nades",
		"lmao", "haha", "hehe", "yeah", "nope", "dont", "cant", "wont", "didnt", "isnt", "lets", "gogo", "rush", "camp",
		"lag", "ping", "hits", "shot", "spot", "stay", "hold", "wait", "move", "back", "next", "even", "only", "real",
		"also", "into", "from", "your", "yours", "both", "each", "away", "down", "mode", "maps", "nice", "cool", "true",
		"player", "mile", "date", "mild", "male", "mall", "mail", "tile", "pile", "mice", "rice", "dice", "nick", "rock",
		"lane", "jade", "bill", "mark", "pat", "rob", "sue", "will",
		// (orders: "dont peek" isn't for Leek, "you can talk" for Tank)
		"peek", "seek", "week", "talk", "walk", "thank", "guard", "leave", "light", "point", "space", "march", "chase", "watch", "clear", "check" }
	for (new i = 0; i < sizeof WORDS; i++)
		if (equal(w, WORDS[i]))
			return true
	return false
}

// "@name" anywhere, or the name as the line's first word
bool:at_name(const msg[], const part[])
{
	new l = strlen(part)
	if (equal(msg, part, l) && !isalnum(msg[l]))
		return true
	new at[26]
	formatex(at, charsmax(at), "@%s", part)
	return word_in(msg, at) || contain(msg, at) == 0
}

// a and b differ by one letter at most (one changed, added or left out, or two next to each
// other swapped): "tarik" and "tariq", "tairq" and "tariq"
bool:one_off(const a[], const b[])
{
	new la = strlen(a), lb = strlen(b)
	if (abs(la - lb) > 1)
		return false
	if (la == lb)
	{
		new first = -1, diffs
		for (new i = 0; i < la; i++)
			if (a[i] != b[i])
			{
				if (first < 0)
					first = i
				diffs++
			}
		if (diffs == 2 && first + 1 < la && a[first] == b[first + 1] && a[first + 1] == b[first])
			return true
	}
	new i, j, diff
	while (i < la && j < lb)
	{
		if (a[i] == b[j])
		{
			i++
			j++
			continue
		}
		if (++diff > 1)
			return false
		if (la > lb)
			i++
		else if (lb > la)
			j++
		else
		{
			i++
			j++
		}
	}
	return diff + (la - i) + (lb - j) <= 1
}

// A person in the game goes by this name part too: then it's them being talked about, not a bot
bool:human_named(const part[])
{
	new parts[4][24]
	for (new i = 1; i <= MaxClients; i++)
	{
		if (!is_user_connected(i) || is_user_bot(i))
			continue
		new n = name_parts(i, parts, 4)
		for (new p = 0; p < n; p++)
			if (equal(parts[p], part))
				return true
	}
	return false
}

// How sure it is that msg is talking to this bot: 4 its first name, 3 another word of its
// name, 2 the first five letters or more of a long one, 1 one letter off; 0 not at all
// `part` in msg as the start of a word followed by an ending of up to four bytes (letters, an
// apostrophe: "lamb'ı", "lambę", "lambam"), nothing after it but a space or the end
bool:name_stem_in(const msg[], const part[])
{
	new pl = strlen(part), from = 0, at
	while ((at = contain(msg[from], part)) != -1)
	{
		new s = from + at
		from = s + 1
		if (s > 0 && (isalnum(msg[s - 1]) || (msg[s - 1] & 0xFF) >= 0x80))
			continue
		new e = s + pl, k = 0
		while (msg[e + k] && (isalpha(msg[e + k]) || msg[e + k] == 39 || (msg[e + k] & 0xFF) >= 0x80) && k <= 4)
			k++
		if (k >= 1 && k <= 4 && (!msg[e + k] || !isalnum(msg[e + k])))
			return true
	}
	return false
}

name_score(const msg[], id)
{
	if (g_NoNames)
		return 0
	new parts[4][24], sec[24], best
	new n = name_parts(id, parts, 4)
	for (new p = 0; p < n; p++)
	{
		new l = strlen(parts[p])
		if (l < 3)
			continue
		// a bot called "Lag" or "Ghost": "lag" in chat is about lag, not about them
		classify(parts[p], sec, charsmax(sec))
		if (sec[0] || human_named(parts[p]))
			continue
		// a name that's an order's or an everyday word, "Flash" or "Rush": "flash for me", "buy flashes" are the
		// order, not him; only "@flash" or "flash," leading the line is (common words keep their own rule below)
		if (!common_word(parts[p]) && (order_word(parts[p]) || everyday_word(parts[p])) && !called_by(msg, parts[p]))
			continue
		if (word_in(msg, parts[p]))
		{
			// (a name that's an everyday word, "Player" or "Good": only "@player", or the first
			// word of the line, and only the first word of the name)
			if (common_word(parts[p]) && (p > 0 || !at_name(msg, parts[p])))
				continue
			best = max(best, p == 0 ? 4 : 3)
			continue
		}
		// the name with a case ending, as most of the other languages put it ("lamba", "lamb'i",
		// "lambam"): a few letters more, not a longer word
		if (l >= 4 && !common_word(parts[p]) && name_stem_in(msg, parts[p]))
		{
			best = max(best, 3)
			continue
		}
		// the start of the name as a word ("jor" for "jordan", "hunt" for "hunter"): counts when no
		// other bot's name starts the same (addressed() drops ties)
		best = max(best, prefix_score(msg, parts[p]))
		if (l < 6)
		{
			if (l >= 4)
				best = max(best, typo_score(msg, parts[p]))
			continue
		}
		// people shorten names: "dylan" for "dylanator", "tariq" for "tariqzz" (five letters,
		// and not an everyday word: "Goodman" isn't "good game")
		new hit[6], word[24]
		copy(hit, 5, parts[p])
		if (word_start_in(msg, hit))
		{
			// the word it starts must be part of the name too ("thermal" in "thermals", not "there")
			new at = contain(msg, hit), k
			while (msg[at] && isalnum(msg[at]) && k < 23)
				word[k++] = msg[at++]
			word[k] = 0
			if (!common_word(word) && equal(parts[p], word, strlen(word)))
				best = max(best, 2)
		}
		best = max(best, typo_score(msg, parts[p]))
		best = max(best, short_score(msg, parts[p]))
	}
	// a word of the name with digits in it, typed as it is ("br1ck", "p0k3r", "boris5"): the letter
	// parts alone ("br", "ck") are too short to count
	if (best < 3)
	{
		new name[32], w[24], k
		base_name(id, name, charsmax(name))
		strtolower(name)
		for (new i = 0; ; i++)
		{
			new c = name[i]
			if (c && isalnum(c))
			{
				if (k < charsmax(w))
					w[k++] = c
				continue
			}
			w[k] = 0
			new bool:digit
			for (new j = 0; j < k; j++)
				if (isdigit(w[j]))
					digit = true
			if (k >= 3 && digit && word_in(msg, w))
				best = max(best, 3)
			k = 0
			if (!c)
				break
		}
	}
	return best
}

// 2 when a word in msg is a short form of the name part: its start, three letters or more
// ("jon" for "jonny", "alex" for "alexander"), or the usual nickname ("john" for "jonny",
// "mike" for "michael"). addressed() drops it when two bots fit as well
short_score(const msg[], const part[])
{
	static const NICK[][2][] = { {"john", "jon"}, {"johnny", "jon"}, {"jonny", "john"}, {"jon", "john"}, {"mike", "mich"},
		{"mikey", "mich"}, {"dave", "david"}, {"davey", "david"}, {"bob", "rob"}, {"bobby", "rob"}, {"bill", "will"},
		{"billy", "will"}, {"tom", "thom"}, {"tommy", "tom"}, {"jim", "jam"}, {"jimmy", "jam"}, {"chris", "kris"},
		{"kris", "chris"}, {"nick", "nik"}, {"dan", "dann"}, {"danny", "dan"}, {"matt", "math"}, {"sam", "samu"},
		{"alex", "alek"}, {"steve", "stev"}, {"steve", "steph"}, {"joe", "jos"}, {"joey", "jos"}, {"tony", "anto"},
		{"ben", "benj"}, {"benny", "ben"}, {"kenny", "ken"}, {"rick", "rich"}, {"ricky", "rich"}, {"rich", "rick"} }
	new pl = strlen(part)
	if (pl < 4 || common_word(part))
		return 0
	// (only the first two words, where people put a name, and never a game word: "rush b" isn't
	// for a bot called Rusher)
	static const GAME[][] = { "rush", "push", "flash", "smoke", "nade", "mid", "long", "short", "drop", "buy", "eco", "force",
		"save", "plant", "bomb", "follow", "wait", "hold", "cover", "fake", "split", "awp", "come", "watch", "fall", "back",
		"stack", "rotate", "trade", "peek", "defuse", "money", "where", "what", "who", "how", "nice", "good", "lol", "sorry" }
	new word[24], seen
	for (new i = 0; msg[i] && seen < 2; )
	{
		while (msg[i] && !isalnum(msg[i]))
			i++
		new k
		while (msg[i] && isalnum(msg[i]))
		{
			if (k < 23)
				word[k++] = msg[i]
			i++
		}
		word[k] = 0
		if (!k)
			break
		seen++
		if (k < 3 || common_word(word))
			continue
		new bool:game
		for (new g = 0; g < sizeof GAME; g++)
			if (equal(word, GAME[g]))
				game = true
		if (game)
			continue
		if (k < pl && equal(part, word, k))
			return 2
		for (new n = 0; n < sizeof NICK; n++)
			if (equal(word, NICK[n][0]) && equal(part, NICK[n][1], strlen(NICK[n][1])))
				return 2
	}
	return 0
}

// 1 when a word in msg is the name part with one letter off ("tarik" for "tariq")
typo_score(const msg[], const part[])
{
	// (four letters: only a name that isn't a word itself, and only a word as long)
	new pl = strlen(part)
	if (pl < 4 || common_word(part))
		return 0
	new word[24]
	for (new i = 0; msg[i]; )
	{
		while (msg[i] && !isalnum(msg[i]))
			i++
		new k
		while (msg[i] && isalnum(msg[i]))
		{
			if (k < 23)
				word[k++] = msg[i]
			i++
		}
		word[k] = 0
		if (k >= 4 && (pl >= 5 || k == 4) && !common_word(word) && one_off(word, part))
			return 1
	}
	return 0
}

// The bot someone is talking to by name, or 0 (the surest match; two equally sure: neither)
addressed(const msg[])
{
	new best, score, tie
	for (new i = 1; i <= MaxClients; i++)
	{
		if (!is_user_connected(i) || !is_user_bot(i))
			continue
		new sc = name_score(msg, i)
		if (sc > score)
		{
			score = sc
			best = i
			tie = 0
		}
		else if (sc && sc == score)
			tie = i
	}
	return (tie && score < 4) ? 0 : best
}

// "you" in what someone said, to a bot that was just talking (to them, or in chat a moment
// ago): that bot
you_bot(id, const msg[], bool:team = false)
{
	if (!word_in(msg, "you") && !word_in(msg, "your") && !word_in(msg, "yourself"))
		return 0
	new Float:now = get_gametime()
	new b = g_ThreadBot[id]
	if (b && b != id && is_user_connected(b) && now - g_ThreadAt[id] < 20.0)
		return b
	b = g_AskBot[id]
	if (b && b != id && is_user_connected(b) && now - g_AskAt[id] < 20.0)
		return b
	// (whoever spoke last: a teammate, or someone on the other side only in all chat)
	b = g_LastSpoke
	if (b && b != id && is_user_connected(b) && is_user_bot(b) && now - g_LastSpokeAt < 8.0 && (get_user_team(b) == get_user_team(id) || !team))
		return b
	return 0
}

// Something the bot said, quoted back ("lol no" -> "lol no?", or a longer word from it)
bool:quoted(const msg[], const line[])
{
	new low[128]
	copy(low, charsmax(low), line)
	strtolower(low)
	if (strlen(low) >= 4 && contain(msg, low) != -1)
		return true
	new word[32], rest[128]
	copy(rest, charsmax(rest), low)
	while (rest[0])
	{
		strtok2(rest, word, charsmax(word), rest, charsmax(rest), ' ', TRIM_FULL)
		if (strlen(word) >= 5 && word_in(msg, word))
			return true
	}
	return false
}

// The bot that should answer: `prefer` if it can, else one of the rest, likelier when
// it's alive, nearby, on their team, and not in the middle of a fight
responder(human, prefer, who, bool:team)
{
	new t = get_user_team(human)
	new bool:teamonly = team || who == WHO_TEAM || who == WHO_WATCHER
	if (prefer && is_user_connected(prefer) && is_user_bot(prefer) && (!teamonly || get_user_team(prefer) == t) && can_answer(prefer, human))
		return prefer
	new list[32], Float:weight[32], n, Float:total
	new org[3], o2[3]
	new bool:alive = bool:is_user_alive(human)
	if (alive)
		get_user_origin(human, org)
	for (new i = 1; i <= MaxClients; i++)
	{
		if (i == human || !is_user_connected(i) || !is_user_bot(i) || !can_answer(i, human) || (g_RespSkip & (1 << (i & 31))))
			continue
		new bool:mate = get_user_team(i) == t
		if (teamonly && !mate)
			continue
		new Float:w = 1.0
		if (who == WHO_WATCHER)
			w += is_user_alive(i) ? 0.0 : 3.0
		else if (is_user_alive(i))
		{
			w += who == WHO_TEAM ? 3.0 : 1.5
			if (alive)
			{
				get_user_origin(i, o2)
				if (get_distance(org, o2) < 1000)
					w += 2.0
			}
		}
		if (mate)
			w += 1.0
		// (someone alive mostly hears the living: dead bots only answer through dead chat)
		if (alive && !is_user_alive(i) && who != WHO_WATCHER)
			w *= 0.3
		if (in_combat(i))
			w *= 0.15
		// your friends answer you more than the others do
		if (friend_to_you(i, human))
			w *= 3.0
		list[n] = i
		weight[n++] = w
		total += w
	}
	if (!n)
		return 0
	new Float:r = random_float(0.0, total)
	for (new k = 0; k < n; k++)
	{
		r -= weight[k]
		if (r <= 0.0)
			return list[k]
	}
	return list[n - 1]
}

// The game state an answer needs, put where pick_line finds it; the section may change
// to the one for what's known ("r_where" -> "r_where_unknown" when nobody saw anything)
resolve_state(section[], len, human, bot)
{
	new Float:now = get_gametime()
	new t = get_user_team(human)
	if (equal(section, "r_where"))
	{
		// what it saw itself, else how the person died, else what the team last saw
		new Float:at
		if (now - g_BotSawAt[bot] < 30.0 && g_BotSawPlace[bot][0])
		{
			copy(g_CtxPlace, charsmax(g_CtxPlace), g_BotSawPlace[bot])
			at = g_BotSawAt[bot]
		}
		else if (now - g_DiedAt[human] < 30.0 && g_KillerPlace[human][0])
		{
			copy(g_CtxPlace, charsmax(g_CtxPlace), g_KillerPlace[human])
			at = g_DiedAt[human]
		}
		else if ((t == 1 || t == 2) && now - g_SeenAt[t] < 25.0 && g_SeenPlace[t][0])
		{
			copy(g_CtxPlace, charsmax(g_CtxPlace), g_SeenPlace[t])
			at = g_SeenAt[t]
		}
		if (!g_CtxPlace[0])
			copy(section, len, "r_where_unknown")
		else
		{
			ago_text(now - at, g_CtxAgo, charsmax(g_CtxAgo))
			// the last one: where, and roughly how hurt ("b, hes low")
			new last, alive
			for (new i = 1; i <= MaxClients; i++)
				if (is_user_alive(i) && (t == 1 || t == 2) && get_user_team(i) == 3 - t)
				{
					alive++
					last = i
				}
			if (alive == 1 && last)
			{
				new hp = get_user_health(last)
				copy(g_CtxHp, charsmax(g_CtxHp), hp <= 35 ? "low" : hp < 85 ? "hurt" : "full")
				copy(section, len, "r_where_last")
			}
		}
	}
	else if (equal(section, "r_whokilled"))
	{
		// what a teammate saw: who it was, with what, from where
		new k = g_KillerOf[human]
		if (k && now - g_KillerOfAt[human] < 40.0 && is_user_connected(k))
		{
			short_name(k, g_CtxCarrier, charsmax(g_CtxCarrier))
			copy(g_CtxWeapon, charsmax(g_CtxWeapon), g_KillWeapon[human])
			copy(g_CtxPlace, charsmax(g_CtxPlace), g_KillerPlace[human])
			g_CtxHs = g_KillHs[human]
		}
		else
			copy(section, len, "r_whokilled_unknown")
	}
	else if (equal(section, "r_money"))
	{
		new m = cs_get_user_money(bot)
		if (!g_BuyMode)
			copy(section, len, "r_money_none")
		else
		{
			money_text(m, g_CtxMoney, charsmax(g_CtxMoney))
			copy(section, len, m >= 10000 ? "r_money_rich" : m < 2000 ? "r_money_broke" : "r_money")
		}
	}
	else if (equal(section, "r_gun"))
	{
		new kind = gun_text(bot, g_CtxGun, charsmax(g_CtxGun))
		copy(section, len, !is_user_alive(bot) ? "r_dead" : kind == 2 ? "r_gun" : kind == 1 ? "r_gun_pistol" : "r_gun_knife")
	}
	else if (equal(section, "r_hp"))
	{
		new hp = is_user_alive(bot) ? get_user_health(bot) : 0
		formatex(g_CtxHp, charsmax(g_CtxHp), "%d", hp)
		copy(section, len, !hp ? "r_dead" : hp >= 100 ? "r_hp_full" : hp < 35 ? "r_hp_low" : "r_hp")
	}
	else if (equal(section, "r_kills"))
	{
		new k = max(get_user_frags(bot), 0)
		formatex(g_CtxKills, charsmax(g_CtxKills), "%d", k)
		copy(section, len, !k ? "r_kills_none" : k >= 15 ? "r_kills_many" : "r_kills")
	}
	else if (equal(section, "r_armor"))
	{
		new CsArmorType:at, ar = is_user_alive(bot) ? cs_get_user_armor(bot, at) : 0
		copy(section, len, !is_user_alive(bot) ? "r_dead" : ar <= 0 ? "r_armor_none" : at == CS_ARMOR_VESTHELM ? "r_armor_helm" : "r_armor")
	}
	else if (equal(section, "r_left"))
	{
		new n
		for (new i = 1; i <= MaxClients; i++)
			if (is_user_alive(i) && (t == 1 || t == 2) && get_user_team(i) == 3 - t)
				n++
		formatex(g_CtxLeft, charsmax(g_CtxLeft), "%d", n)
		copy(section, len, n == 0 ? "r_left_none" : n == 1 ? "r_left_one" : "r_left")
	}
	else if (equal(section, "r_whereme"))
	{
		if (!is_user_alive(bot))
			copy(section, len, "r_dead")
		else
		{
			place_of(bot, g_CtxPlace, charsmax(g_CtxPlace))
			new Float:a[3], Float:b[3]
			pev(bot, pev_origin, a)
			pev(human, pev_origin, b)
			if (is_user_alive(human) && get_distance_f(a, b) < 350.0)
				copy(section, len, "r_whereme_near")
			else if (!g_CtxPlace[0])
				copy(section, len, "r_whereme_unknown")
		}
	}
	else if (equal(section, "r_bomb"))
	{
		new carrier
		if (!g_BombPlanted && t == 1)
			for (new i = 1; i <= MaxClients && !carrier; i++)
				if (is_user_alive(i) && get_user_team(i) == 1 && user_has_weapon(i, CSW_C4))
					carrier = i
		if (g_BombPlanted && g_BombPlace[0])
		{
			copy(g_CtxPlace, charsmax(g_CtxPlace), g_BombPlace)
			copy(section, len, "r_bomb_planted")
		}
		else if (carrier == human)
			copy(section, len, "r_bomb_you")
		else if (carrier)
		{
			if (carrier == bot)
				copy(section, len, "r_bomb_me")
			else
			{
				short_name(carrier, g_CtxCarrier, charsmax(g_CtxCarrier))
				copy(section, len, "r_bomb_carrier")
			}
			copy(g_CtxPlace, charsmax(g_CtxPlace), g_Place[carrier])
		}
		else if (t == 1 && g_BombDropped)
		{
			copy(g_CtxPlace, charsmax(g_CtxPlace), g_BombPlace)
			copy(section, len, "r_bomb_dropped")
		}
		else
			copy(section, len, "r_bomb_unknown")
	}
	else if (equal(section, "r_score"))
	{
		new bt = get_user_team(bot)
		new us = (bt == 1 || bt == 2) ? g_Score[bt] : 0, them = (bt == 1 || bt == 2) ? g_Score[3 - bt] : 0
		copy(section, len, us > them ? "r_score_ahead" : us < them ? "r_score_behind" : "r_score_tied")
	}
	else if (equal(section, "r_how"))
	{
		// "how" about their own death, just now; otherwise it's just a question
		if (now - g_DiedAt[human] < 15.0)
		{
			copy(g_CtxPlace, charsmax(g_CtxPlace), g_KillerPlace[human])
			copy(g_CtxWeapon, charsmax(g_CtxWeapon), g_KillWeapon[human])
			g_CtxHs = g_KillHs[human]
		}
		else
			copy(section, len, "r_question")
	}
	else if (equal(section, "r_timeleft") && get_timeleft() <= 0)
		copy(section, len, "r_timeleft_none")
	else if (equal(section, "r_nextmap"))
	{
		new next[32]
		next_map(next, charsmax(next))
		if (!next[0])
			copy(section, len, "r_nextmap_none")
	}
}

clear_state()
{
	g_CtxPlace[0] = g_CtxWeapon[0] = g_CtxCarrier[0] = 0
	g_CtxMoney[0] = g_CtxGun[0] = g_CtxHp[0] = g_CtxLeft[0] = g_CtxAgo[0] = g_CtxSite[0] = g_CtxKills[0] = 0
	g_CtxHs = false
}

// One bot's answer to a person, typed after reading it, with the game state it needs
bool:answer(bot, const what[], human, bool:team, Float:extra, bool:quiet = false, bool:thread = false)
{
	// still typing an answer from the model
	if (!bot || g_AiState[bot])
		return false
	new section[32], text[LANG_LINE]
	copy(section, charsmax(section), what)
	resolve_state(section, charsmax(section), human, bot)
	g_CtxOther = human
	new bool:ok = pick_line(bot, section, text, charsmax(text), true)
	// called by name with something heard_intents didn't take as a request: never a plain "yes"
	// or "ok" (it would be a yes to nothing, or to bait); "yes?" and "what" are fine
	for (new tries = 0; ok && tries < 6 && equal(section, "r_named") && bare_yes(text); tries++)
		ok = pick_line(bot, section, text, charsmax(text), true)
	if (ok && equal(section, "r_named") && bare_yes(text))
		copy(text, charsmax(text), "?")
	// an order nobody took ("stack up", "hold hands"): not "omw" with nothing coming of it, and on
	// Always not "go alone" either
	if (ok && (equal(section, "r_plan") || equal(section, "r_wait")) && order_to(bot, human, g_HeardMsg))
	{
		for (new tries = 0; ok && tries < 6 && order_words_bad(text); tries++)
			ok = pick_line(bot, section, text, charsmax(text), true)
		if (ok && order_words_bad(text))
		{
			copy(section, charsmax(section), "r_req_unknown")
			ok = pick_line(bot, section, text, charsmax(text), true)
		}
	}
	g_CtxOther = 0
	if (g_Tracing && ok)
	{
		trace_add(g_TrSection, charsmax(g_TrSection), section)
		if (g_TrReply[0])
			add(g_TrReply, charsmax(g_TrReply), " | ")
		// (as it'll read: the names in; the rest of the typing is done when it's said)
		new shown[128], nm[32]
		copy(shown, charsmax(shown), text)
		if (human && is_user_connected(human))
		{
			short_name(human, nm, charsmax(nm))
			replace_string(shown, charsmax(shown), "{other}", nm)
		}
		short_name(bot, nm, charsmax(nm))
		replace_string(shown, charsmax(shown), "{name}", nm)
		add(g_TrReply, charsmax(g_TrReply), shown)
	}
	// with gm_ai_url set the model writes it (the written line is the fallback); a second
	// bot chiming in ("gg") keeps to the written lines
	g_AiQuiet[bot] = quiet
	// (fmt 9: a bot joining in, a heckle or a bot-to-bot line keeps to the written lines while two asks
	// are already out: on 2 CPU threads every extra ask slows the answer the person is waiting for)
	new bool:extra_ok = !g_SecondModel || !model_on() || model_fmt() < 9 || model_busy() < 2
	// (an answer to an order, "here" for the bomb, "after this guy": typed right away, as people do when
	// they're asked for something; chat gets the usual moment to read it first)
	new bool:ack = ok && ack_section(section)
	// (an order a few take or turn down: the first answer is the one the person waits for - it may be the
	// model's and said live; every later one is still given, a written line, said with a pack phrase or
	// typed, so the voice and the model aren't kept busy while the first is on its way)
	new turn = ack ? ack_turn(bot, human, section) : 0
	// (the same bot answering the same line twice - "come here and hold": one answer, its first)
	if (turn == 2)
	{
		clear_state()
		if (g_Tracing)
			trace_add(g_TrDecision, charsmax(g_TrDecision), "answered already")
		return true
	}
	new bool:later = turn == 1
	if (ok && !later && (!quiet || g_SecondModel) && extra_ok && !factual(section) && model_may_answer(bot, section, human) && ai_ask(bot, human, text, section, team, extra, thread))
	{
		clear_state()
		return true
	}
	clear_state()
	if (!ok)
		return false
	// (one the bot will say on the mic goes after a short pause, as people answer out loud: gm_botvoice
	// settles talk or type now, the same odds as ever, and its words are filled in now so what's said is
	// what was planned; one it will type keeps its typing time)
	new voice = ack ? ack_voice(bot, human, text, charsmax(text), team, section, later) : 0
	g_NextTurn = ack ? turn : -1
	queue(bot, human, text, 1, team, extra + (voice == 1 ? speak_pause(bot) : ack ? typing_time(text, 0.3, 0.8) : typing_time(text, 1.2, 3.0)), section, quiet, false, voice)
	return true
}

// Where this answer to an order from `human` comes among the answers to the person's newest line
// (g_LineSerial, one a line heard): 0 the first, 1 a later bot's, 2 this bot has answered that line
// already - "come here and dance": "follow urself", then "1 sec" and "cant, busy" as the dance waited.
// News after it answered still goes out, as a later one: on its way after the fight, gave up, couldn't
// reach them
ack_turn(bot, human, const section[] = "")
{
	if (human != g_AnsHuman || g_AnsSerial != g_LineSerial)
	{
		g_AnsHuman = human
		g_AnsSerial = g_LineSerial
		g_AnsN = 0
		arrayset(g_AnsBy, false, sizeof g_AnsBy)
	}
	new turn
	// (news is news a moment on: the second part of the same line in the same breath - "no" to the come, "after
	// the fight" to the hold - is a second answer)
	if ((1 <= bot <= MaxClients) && g_AnsBy[bot])
		turn = ack_news(section) && get_gametime() - g_AnsTime[bot] > 1.0 ? 1 : 2
	else
	{
		if (1 <= bot <= MaxClients)
		{
			g_AnsBy[bot] = true
			g_AnsTime[bot] = get_gametime()
		}
		turn = g_AnsN++ > 0 ? 1 : 0
	}
	if (g_pAskTest && get_pcvar_num(g_pAskTest) >= 2)
		server_print("[bc] ans bot=%d line=%d turn=%d %s", bot, g_LineSerial, turn, section)
	return turn
}

// How long after the first answer the n-th one comes: the first few a moment apart each, the rest close behind
// (they type at the same time), so a whole team's answers are in within about 5 s, not trickling into the next order
Float:ans_gap(n)
{
	if (n <= 0)
		return 0.0
	return float(min(n, 4)) * random_float(0.6, 1.1) + float(max(n - 4, 0)) * random_float(0.2, 0.4)
}

// An answer that's news after the bot's first one to the line: going now after the fight, gave up on it,
// stuck, couldn't bring the gun, brought it
bool:ack_news(const section[])
{
	return equal(section, "r_req_after", 11) || equal(section, "r_req_cant") || equal(section, "r_req_stuck")
		|| equal(section, "drop_far") || equal(section, "drop_give")
}

// An answer to an order: "ok", "omw", "1 sec", "cant", and the buy and drop orders' and the utility asks'
// answers ("buying", "here", "im broke", "which way")
bool:ack_section(const section[])
{
	return equal(section, "r_req_", 6) || equal(section, "r_givebomb", 10) || equal(section, "r_bomb_", 7)
		|| equal(section, "r_buy", 5) || (equal(section, "drop_", 5) && !equal(section, "drop_ask")) || equal(section, "r_util_", 7)
		|| equal(section, "r_whohas_", 9) || equal(section, "r_nade_", 7) || equal(section, "r_money_", 8)
		|| equal(section, "r_favor_", 8)
}

// A moment before a bot answers out loud: 0.2 to 0.6 s, each bot its own (some answer quicker)
Float:speak_pause(bot)
{
	new Float:base = 0.2 + 0.3 * float((bot * 7) % 10) / 9.0
	return base + random_float(0.0, 0.1)
}

// An answer to an order, written: gm_botvoice settles now whether it's said (1) or typed (2); 0 when it
// can't be asked (no gm_botvoice, or an older one). Said: text becomes the words filled in ("@" and
// ">tag" kept), which task_say says as they are.
ack_voice(bot, human, text[], len, bool:team, const section[], bool:later = false)
{
	if (g_NoVoicePlan || !LibraryExists("gm_botvoice", LibType_Library))
		return 0
	// (read as task_say reads it: "... >tag", "@" to the team)
	new body[LANG_LINE], tag[24], bool:t = team, bool:at
	copy(body, charsmax(body), text)
	new p = contain(body, ">")
	if (p > 0)
	{
		copy(tag, charsmax(tag), body[p + 1])
		trim(tag)
		body[p] = 0
		trim(body)
	}
	if (body[0] == '@')
	{
		at = true
		t = true
		copy(body, charsmax(body), body[1])
		trim(body)
	}
	new lang = g_FillLang
	g_FillLang = g_PickLang
	fill(bot, human, body, charsmax(body), section)
	g_FillLang = lang
	if (!body[0])
		return 0
	if (!voice_plan(bot, body, t, g_PickLang, true, later))
		return 2
	formatex(text, len, "%s%s%s%s", at ? "@" : "", body, tag[0] ? " >" : "", tag)
	return 1
}

// A line that says yes to something ("ya", "yes {other}", "ok", "sure", "omw"), not a "yes?"
bool:bare_yes(const text[])
{
	if (contain(text, "?") != -1)
		return false
	new w[12], i, k
	while (text[i] == ' ')
		i++
	while (text[i] && text[i] != ' ' && text[i] != ',' && text[i] != '.' && text[i] != '!' && k < charsmax(w))
		w[k++] = tolower(text[i++])
	w[k] = 0
	static const YES[][] = { "ya", "yes", "yep", "yeah", "yea", "ye", "ok", "okay", "k", "kk", "sure", "np", "omw", "roger", "aight", "alright", "fine", "coming" }
	for (new j = 0; j < sizeof YES; j++)
		if (equal(w, YES[j]))
			return true
	return false
}

// A bot said something to a person: that's a thread they may carry on
thread_said(human, bot, const section[], const text[])
{
	if (g_ThreadBot[human] != bot)
	{
		g_ThreadBot[human] = bot
		g_ThreadTurns[human] = 1
		copy(g_ThreadTopic[human], charsmax(g_ThreadTopic[]), section)
	}
	else
	{
		g_ThreadTurns[human]++
		if (section[0] && !equal(section, "t_", 2))
			copy(g_ThreadTopic[human], charsmax(g_ThreadTopic[]), section)
	}
	g_ThreadAt[human] = get_gametime()
	copy(g_ThreadLine[human], charsmax(g_ThreadLine[]), text)
}

// The carry-on section for a thread about `topic`: t_bot for r_bot, t_score for
// r_score_ahead, t_human for human_kill_hs..., t_any when there's none
thread_section(const topic[], out[], len)
{
	new name[32]
	copy(name, charsmax(name), topic[equal(topic, "r_", 2) ? 2 : 0])
	new Array:list
	while (name[0])
	{
		formatex(out, len, "t_%s", name)
		if (TrieGetCell(g_Sections, out, list))
			return
		new cut = -1
		for (new i = 0; name[i]; i++)
			if (name[i] == '_')
				cut = i
		if (cut < 0)
			break
		name[cut] = 0
	}
	copy(out, len, "t_any")
}

// How many lines a bot keeps a thread going: 3, 4 for warm ones, 5 for chatty ones
thread_cap(bot)
{
	if (trait(bot, "talk", "chatty") || trait(bot, "talk", "spammer") || has_persona(bot, "Yhk"))
		return 5
	if (trait(bot, "warmth", "warm") || has_persona(bot, "fw"))
		return 4
	return 3
}

// The person answers the bot that was just talking to them: it carries on, a couple of
// lines at most, and only it (true: this was a thread, nobody else answers)
bool:continue_thread(id, const msg[], const said[], to, bool:team)
{
	new bot = g_ThreadBot[id]
	if (!bot)
		return false
	new Float:now = get_gametime()
	if (!is_user_connected(bot) || !is_user_bot(bot) || g_ThreadTurns[id] >= thread_cap(bot) + banter_lines(id, bot) || in_combat(bot) || !can_answer(bot, id)
		|| (to && to != bot) || (team && get_user_team(bot) != get_user_team(id))
		// said to everyone ("are you guys gay or straight"): the lobby's, not this bot's thread
		|| (!to && group_words(msg) && group_section(said))
		|| (now - g_ThreadAt[id] >= banter_gap(id, bot) && to != bot && !quoted(msg, g_ThreadLine[id])))
	{
		g_ThreadBot[id] = 0
		return false
	}
	// something new ("where is he", "gg") gets its own answer, from this bot; anything
	// else ("sure", "lol", the same thing again) carries on what it was saying
	new section[32], topic[24]
	copy(topic, charsmax(topic), g_ThreadTopic[id])
	new bool:same = said[0] && equal(topic, said, strlen(said))
	if (weak_section(said) || same)
		thread_section(topic, section, charsmax(section))
	else
	{
		// "where is he" is for teammates, not the enemy who was talking
		new Float:c, who, Float:sec
		reply_style(said, c, who, sec)
		if ((who == WHO_TEAM || who == WHO_WATCHER) && get_user_team(bot) != get_user_team(id))
		{
			g_ThreadBot[id] = 0
			return false
		}
		copy(section, charsmax(section), said)
	}
	new Float:chance = g_ThreadTurns[id] <= 1 ? 0.8 : 0.55
	if (equal(section, "t_any"))
		chance *= 0.6
	if (banter_lines(id, bot) || banter_is(said))
		chance = banter_calm(bot) ? 0.97 : 0.85
	chance *= 0.6 + 0.4 * personality()
	if (random_float(0.0, 1.0) > chance || !answer(bot, section, id, team, 0.0, false, true))
		g_ThreadBot[id] = 0
	return true
}

// ---- questions with real answers, and asking a bot to do something ------------------------
// "money?" gets what it has, "where'd he go" where it saw someone and how long ago, "cover
// me" has it tag along. A request goes to the bot named, the one that just spoke ("you"), or
// the nearest teammate; it does it or not as it is (warm and team-minded mostly yes, cold or
// tilted ones now and then no, one in a fight says it's busy) and says so. Loner-Strike's
// game DLL does the moving (ls_bot), which a bot that isn't calm turns down: then "1 sec",
// and it tries again in a moment.

enum
{
	I_NONE,
	I_MONEY, I_GUN, I_WHOHAS, I_HP, I_LEFT, I_SEEN, I_WHEREYOU, I_BOMB, I_SURE,
	// "how many kills u got", "do u have armor"
	I_KILLS, I_ARMOR,
	// "what do they have", "are they eco": what the team has seen them carry this round
	I_THEIRS,
	// what someone saw ("two long", "awp mid"): told to the team, not asked of anyone
	I_INFO,
	// (requests from here on)
	I_DROP, I_RELEASE, I_FOLLOW, I_HOLD, I_GOTO, I_COME, I_SPRAY, I_JUMP, I_CROUCH, I_KYS, I_PLANT, I_GIVEBOMB,
	// "eco", "force", "full buy" (arg: 1 save, 2 force, 0 buy); "flash for me", "smoke mid"
	// (arg: the spot, and the grenade times 16); "fake b" (arg: the site faked); "go defuse"
	I_BUYCALL, I_UTIL, I_FAKE, I_DEFUSE,
	// "someone buy me an awp" (arg: the gun): one teammate at most, now and then
	I_BUYFOR,
	// "circle around me": a silly one, it runs a lap or two round the person; "do a dance",
	// "look at me", "everybody line up", "say hi": the rest of the silly ones
	I_CIRCLE, I_DANCE, I_LOOK, I_LINEUP, I_SAYHI,
	// "shoot each other", "do something crazy", "conga line" (arg: who it follows), "shoot that"
	// (where the person aims, or someone named), "you two stick together" (arg: the one it sticks with)
	I_SHOOTEACH, I_CRAZY, I_CONGA, I_SHOOT, I_PAIR,
	// "trade me", "boost me", "cover me while i plant", "knife fight me", "pistols only next round"
	// (arg: the rule), "hide and seek", "bow to the mvp", "guns on the floor", "teach me a spot",
	// "race me to b" (arg: where), "roast lamb", "say something nice about lamb"
	I_TRADE, I_BOOST, I_GUARD, I_DUEL, I_RULE, I_HIDESEEK, I_BOW, I_GUNPILE, I_TEACH, I_RACE, I_ROAST, I_PRAISE,
	// "buy flashes", "get a grenade" (arg: NADE_ bits); "do you have any grenades"; the small ones done
	// on the spot (arg: DO_...): "shoot at the sky", "look up", "throw your gun", "spin", "knife out"
	I_BUYNADE, I_NADES, I_DOIT,
	// the everyday ones and the rest of the fun (arg: PL_..., gm_botchat_casual.inc)
	I_PLAY
}
#define DO_SKY 1
#define DO_UP 2
#define DO_DOWN 3
#define DO_TOSS 4
#define DO_SPIN 5
#define DO_KNIFE 6
#define DO_CEASE 7
#define DO_RELOAD 8
#define CRAZY_KNIFE 1                     // "do something crazy", as "rush in with your knife"
new g_ParseMsg[160]                       // the whole line being read (parse_intents)
new g_ParseLeft                           // the parts of it that read as nothing (three words or more)
new g_LineTogether[16]                    // "come with me, lets rush a": where to, if they don't go themselves
new bool:g_LineThrow, g_LineThrowArg, g_LineThrowPlace[32]   // bought, and thrown straight away
#define RULE_PISTOL 1
#define RULE_AWP 2
#define RULE_DEAGLE 3
#define RULE_KNIFE 4
#define RULE_SCOUT 5
#define RULE_SHOTGUN 6

// where a request is about: a bomb site, mid, where the person aims, the hostages, a place
// someone has stood in, the person
enum
{
	SPOT_NONE, SPOT_A, SPOT_B, SPOT_C, SPOT_MID, SPOT_THERE, SPOT_HOST, SPOT_PLACE, SPOT_HUMAN,
	// "fall back": its own side's spawn; "watch flank": a little behind the person, towards
	// their spawn; "go defuse": the planted bomb
	SPOT_BACK, SPOT_FLANK, SPOT_BOMB,
	// "the bomb site": the one nearest whoever says it
	SPOT_SITE
}
// (a goto said with "slow", "walk", "quiet": walking, not running; the arg's bit)
#define SPOT_WALK 0x100
// ("rush b": straight in, no gathering; "rest b", "everyone else a": the ones not just sent
// somewhere in the same line; a headcount, "one of you go long", "2 go a": bits 12-14)
#define SPOT_RUSH 0x200
#define SPOT_REST 0x400
#define SPOT_NSHIFT 12
new g_ReqPush[33]                           // a team call it took: 1 the push on a site, 2 rushed
new Float:g_MoanAt[33]                      // a tilted one last moaned about a silly ask (once in a while, not every time)
new g_LineNext                              // "everybody line up": the last spot in the line given out
new bool:g_ReqLead                          // deciding for the one an order went to first (not the rest of the team)
new bool:g_BombHand[33]                     // the carrier said yes to coming along: it hands the bomb over first
new g_BombNoFor[33], Float:g_BombNoAt[33]   // who the carrier last said "cant, i have the bomb" to, and when
new Float:g_ReqUntil[33], bool:g_ReqTillPlant[33], g_ReqKeep[33]   // a timed order: till when (0 none), "till the plant", kept up every 20 s
new Float:g_LineSecs                        // the time asked on the line being read ("for 2 minutes"), 0 none
#define TASK_BOOST 9220
#define TASK_GUARD 9260
#define TASK_DUEL 9300                    // the duel's tick (one at a time)
#define TASK_SEEK 9301                    // hide and seek's tick (one at a time)
#define TASK_RACE 9302                    // the race's tick (one at a time)
#define TASK_SWING 9310                   // "wait for me, dont peek": watching the person swing (+ person)
#define TASK_TEACH 9350
#define TASK_PILE 9390
#define TASK_FAKENADE 9430
#define TASK_CLAN 9470

new g_Grudge[33][33]                      // [bot][person]: the round its grudge lasts till ("not after what you said")
new bool:g_Owe[33][33]                    // [bot][person]: it did them a favor, they owe it one
new g_CockyRound[33]                      // the round it last went off (4+ kills): cocky into the next
new bool:g_Swing[33]                      // holding for someone till they swing ("dont peek, wait for me")
new Float:g_SwingFrom[33][3], Float:g_SwingUntil[33]
new g_DuelBot, g_DuelHuman, Float:g_DuelUntil, g_DuelFans[4], g_DuelNFans, g_DuelScore[2], Float:g_DuelHitAt[2]
new g_EvSerial = -1                       // the brain's last event read (ls_bot_ev)
new bool:g_SeekSent
new g_Seeker, g_SeekBy, Float:g_SeekUntil, Float:g_SeekGoAt, bool:g_SeekTeam
new g_RaceBot, g_RaceHuman, Float:g_RaceTo[3], Float:g_RaceUntil
new g_Rule[33], g_RuleRound[33]
new g_TeachLines[33][2][96]
#define ORDER_ROUND -1.0
#define ORDER_STOP -2.0
#define ORDER_PLANT -3.0
#define TASK_TIMER 9180                     // a timed order's clock (+ bot)
new bool:g_ReqForce[33]                     // asked a third time: done now, mid-fight too (the brain's bot_ls_force_orders)
new Float:g_ReqSayDelay[33]                 // its "ok" waits this long (several answering one order: one after another)
#define TASK_UTIL 8740
#define TASK_ACT 8980                     // a dance or a look: the next move (+ bot)
#define TASK_CIRCLE 8940                  // "circle around me": the next step round them (+ bot)
new g_CircleStep[33], g_CircleTicks[33], Float:g_CircleAng[33], Float:g_CircleTurn[33], Float:g_CircleRadius[33], g_CircleDir
#define TASK_FIRE 9060                    // "shoot that": the trigger, once it's looking there (+ bot)
#define TASK_FOLLOWON 9100                // a conga or a pair: the follow kept up (+ bot)
#define TASK_CRAZY 9140                   // "do something crazy": the second part of it (+ bot)
new g_ShootEnt, Float:g_ShootPt[3], g_ShootAtEnt[33], Float:g_ShootAtPt[33][3]
new Float:g_FFAskAt[33], g_FollowLeft[33], g_PairPend, Float:g_PairAt, bool:g_PairTeam
#define TASK_FAKE 8780
new bool:g_ReqWalk[33]                      // walking there ("go b slow")
new g_ReqFakeTo[33]                         // a fake: the site it goes to after (SPOT_A/B), 0 none
new bool:g_ReqBomb                          // the request being decided is a CT's "go defuse" (the bomb down is why)
new g_BuyForRound[33]                       // the round someone last had a gun bought for them (one a round)
new g_SawGuns[3], g_SawGunsRound[3]         // what a team has seen the other carry this round (1 awp, 2 a rifle or smg, 4 a pistol only)

enum
{
	REQ_YES,        // does it
	REQ_NO,         // won't
	REQ_BUSY,       // in a fight
	REQ_LATER,      // not calm yet: "1 sec", and again in a moment
	REQ_NOPE        // can't (dead, the mode, the bomb)
}

new Float:g_ReqTo[33][3]                    // where a bot was asked to go
new g_StartMoney[33]                        // money at the start of the round (before buying)

// ---- game state, as people say it ----

// "just now", "15 sec ago", "a min ago"
ago_text(Float:secs, out[], len)
{
	if (secs < 5.0)
		copy(out, len, "just now")
	else if (secs < 60.0)
		formatex(out, len, "%d sec ago", max(5, floatround(secs / 5.0) * 5))
	else if (secs < 120.0)
		copy(out, len, "a min ago")
	else
		formatex(out, len, "%d min ago", floatround(secs / 60.0, floatround_floor))
}

// "800", "$4350", "4k", "16k"
money_text(m, out[], len)
{
	if (m >= 10000)
		formatex(out, len, "%dk", m / 1000)
	else if (m >= 2000 && random_num(1, 100) <= 35)
		formatex(out, len, "%dk", m / 1000)
	else if (random_num(1, 100) <= 25)
		formatex(out, len, "$%d", m)
	else
		formatex(out, len, "%d", m)
}

#define PRIMARY_BITS ((1<<CSW_SCOUT)|(1<<CSW_XM1014)|(1<<CSW_MAC10)|(1<<CSW_AUG)|(1<<CSW_UMP45)|(1<<CSW_SG550)|(1<<CSW_GALIL)|(1<<CSW_FAMAS)|(1<<CSW_AWP)|(1<<CSW_MP5NAVY)|(1<<CSW_M249)|(1<<CSW_M3)|(1<<CSW_M4A1)|(1<<CSW_TMP)|(1<<CSW_G3SG1)|(1<<CSW_SG552)|(1<<CSW_AK47)|(1<<CSW_P90))
#define PISTOL_BITS ((1<<CSW_P228)|(1<<CSW_ELITE)|(1<<CSW_FIVESEVEN)|(1<<CSW_USP)|(1<<CSW_GLOCK18)|(1<<CSW_DEAGLE))

// What it's carrying, as people say it ("ak", "m4 and deag", "usp"): 2 a primary, 1 a pistol
// only, 0 the knife
gun_text(id, out[], len)
{
	out[0] = 0
	if (!is_user_alive(id))
		return 0
	new weapons[32], num, primary, pistol
	get_user_weapons(id, weapons, num)
	for (new i = 0; i < num; i++)
	{
		if ((1 << weapons[i]) & PRIMARY_BITS)
			primary = weapons[i]
		else if ((1 << weapons[i]) & PISTOL_BITS)
			pistol = weapons[i]
	}
	new a[16], b[16]
	if (primary)
		weapon_casual(primary, a, charsmax(a))
	if (pistol)
		weapon_casual(pistol, b, charsmax(b))
	if (a[0] && b[0] && (pistol == CSW_DEAGLE || pistol == CSW_ELITE) && random_num(1, 100) <= 60)
		formatex(out, len, "%s and %s", a, b)
	else if (a[0])
		copy(out, len, a)
	else if (b[0])
		copy(out, len, b)
	return a[0] ? 2 : b[0] ? 1 : 0
}

weapon_casual(csw, out[], len)
{
	new name[24]
	get_weaponname(csw, name, charsmax(name))
	casual_weapon(name[7], out, len)
	if (!out[0])
		copy(out, len, name[7])
}

// Where someone is: the radar's place name, or on maps whose nav doesn't name its places,
// near a bomb site, a spawn or the hostages ("" in between)
place_of(id, out[], len)
{
	if (g_Place[id][0])
	{
		copy(out, len, g_Place[id])
		return
	}
	new Float:o[3]
	pev(id, pev_origin, o)
	rough_place(o, out, len)
}

rough_place(const Float:o[3], out[], len)
{
	out[0] = 0
	// on a site (or right at its edge, on its level): "b"; on the way to one, closer to it than
	// to anything else: "b side" (a site's middle 800 units away is often the tunnels or a door
	// short of it, and "at b" there sent people to the wrong place)
	new nearest = -1, Float:nearD = 1100.0
	for (new i = 0; i < g_SiteCount; i++)
	{
		if (floatabs(o[0] - g_Sites[i][0]) <= g_SiteHalf[i][0] + 150.0 && floatabs(o[1] - g_Sites[i][1]) <= g_SiteHalf[i][1] + 150.0
			&& floatabs(o[2] - g_Sites[i][2]) <= g_SiteHalf[i][2] + 200.0)
		{
			formatex(out, len, "%c", g_SiteLetter[i])
			return
		}
		new Float:d = get_distance_f(o, g_Sites[i])
		if (d < nearD)
		{
			nearD = d
			nearest = i
		}
	}
	if (nearest >= 0 && !(g_HaveT && get_distance_f(o, g_SpawnT) < 700.0) && !(g_HaveCT && get_distance_f(o, g_SpawnCT) < 700.0))
	{
		formatex(out, len, "%c side", g_SiteLetter[nearest])
		return
	}
	if (g_HaveT && get_distance_f(o, g_SpawnT) < 700.0)
		copy(out, len, "t spawn")
	else if (g_HaveCT && get_distance_f(o, g_SpawnCT) < 700.0)
		copy(out, len, "ct spawn")
}

// The bomb sites' middles (the map's first is A, as the game's bots call them), the spawns
find_spots()
{
	g_SiteCount = 0
	new ent = -1
	while ((ent = engfunc(EngFunc_FindEntityByString, ent, "classname", "func_bomb_target")) > 0 && g_SiteCount < 3)
	{
		new Float:mins[3], Float:maxs[3]
		pev(ent, pev_absmin, mins)
		pev(ent, pev_absmax, maxs)
		for (new i = 0; i < 3; i++)
		{
			g_Sites[g_SiteCount][i] = (mins[i] + maxs[i]) * 0.5
			g_SiteHalf[g_SiteCount][i] = (maxs[i] - mins[i]) * 0.5
		}
		g_SiteCount++
	}
	ent = -1
	while ((ent = engfunc(EngFunc_FindEntityByString, ent, "classname", "info_bomb_target")) > 0 && g_SiteCount < 3)
	{
		pev(ent, pev_origin, g_Sites[g_SiteCount])
		g_SiteHalf[g_SiteCount][0] = g_SiteHalf[g_SiteCount][1] = 256.0
		g_SiteHalf[g_SiteCount][2] = 128.0
		g_SiteCount++
	}
	name_sites()
	sites_from_table()
	// (the brain publishes once its nav is in, a moment after the map starts: read it then too,
	// so the first round already has the nav's names)
	set_task(4.0, "task_sites_from_brain")
	g_HaveT = spawn_middle("info_player_deathmatch", g_SpawnT)
	g_HaveCT = spawn_middle("info_player_start", g_SpawnCT)
}

bool:spawn_middle(const cls[], Float:out[3])
{
	new ent = -1, n, Float:o[3]
	out[0] = out[1] = out[2] = 0.0
	while ((ent = engfunc(EngFunc_FindEntityByString, ent, "classname", cls)) > 0)
	{
		pev(ent, pev_origin, o)
		for (new i = 0; i < 3; i++)
			out[i] += o[i]
		n++
	}
	if (!n)
		return false
	for (new i = 0; i < 3; i++)
		out[i] /= float(n)
	return true
}

// The round, for this bot: "pistol", "eco", "force" or "full" ("" where nobody buys)
round_kind(id, out[], len)
{
	out[0] = 0
	if (!g_BuyMode || teams_off() || g_GunGame)
		return
	if (g_Score[1] + g_Score[2] == 0)
		copy(out, len, "pistol")
	else
	{
		new m = g_StartMoney[id]
		copy(out, len, m < 2500 ? "eco" : m < 4000 ? "force" : "full")
	}
}

// Answers that are facts: the written line says them (a model might get the number wrong)
bool:factual(const section[])
{
	// "where are they" with a place known: the written line has the place and how long ago; the
	// model only guessed from the kill feed or took it for bait ("not telling", real-app test)
	if (equal(section, "r_where"))
		return true
	static const FACTS[][] = { "r_money", "r_gun", "r_hp", "r_kills", "r_armor", "r_left", "r_whereme", "r_mate_", "r_whohas", "r_req_", "r_kys", "r_dead", "r_sure", "r_where_unknown", "drop_", "r_whokilled",
		// (what came of an order: the bot's doing it, so the model mustn't say it isn't - "no crazy. just play")
		"r_crazy_", "r_fake_go", "r_util_", "r_buy", "r_info_", "r_trade_go", "r_teach_", "r_pile_", "r_race_", "r_seek_", "r_duel_", "r_favor_", "r_play_", "r_doing_", "r_fol_", "r_rate", "r_nade_",
		"r_plant", "r_givebomb", "r_bomb_come", "r_bomb_almost", "r_bomb_notme", "r_bomb_none", "jbw_", "jb_" }
	for (new i = 0; i < sizeof FACTS; i++)
		if (equal(section, FACTS[i], strlen(FACTS[i])))
			return true
	return false
}

// ---- what happened, for the model ----

note_event(killer, victim, const weapon[], bool:hs)
{
	new k[32], v[32], w[16]
	if (victim < 1 || victim > MaxClients)
		return
	get_user_name(victim, v, charsmax(v))
	model_name(victim, g_EvVName[g_EvPos], charsmax(g_EvVName[]))
	g_EvKName[g_EvPos][0] = g_EvGun[g_EvPos][0] = 0
	copy(g_EvPlace[g_EvPos], charsmax(g_EvPlace[]), g_Place[victim])
	g_EvHs[g_EvPos] = hs
	g_EvVTeam[g_EvPos] = get_user_team(victim)
	if (killer < 1 || killer > MaxClients || killer == victim)
	{
		formatex(g_EvText[g_EvPos], charsmax(g_EvText[]), "%s died", v)
		killer = 0
	}
	else
	{
		get_user_name(killer, k, charsmax(k))
		casual_weapon(weapon, w, charsmax(w))
		formatex(g_EvText[g_EvPos], charsmax(g_EvText[]), "%s killed %s%s%s%s", k, v, w[0] ? " with " : "", w, hs ? ", headshot" : "")
		model_name(killer, g_EvKName[g_EvPos], charsmax(g_EvKName[]))
		model_gun_say(weapon, g_EvGun[g_EvPos], charsmax(g_EvGun[]))
		// (the [map] line: running facts for callbacks, "raj died to Vex 4x")
		g_MapKills[killer][victim]++
		if (get_user_team(killer) == get_user_team(victim))
			g_MapTk[killer] = victim
		if (contain(weapon, "knife") != -1)
			g_MapKnife[victim] = killer
	}
	g_EvKiller[g_EvPos] = killer
	g_EvVictim[g_EvPos] = victim
	g_EvAt[g_EvPos] = get_gametime()
	g_EvPos = (g_EvPos + 1) % EVENTS
}

// ---- noticing how a person plays ----

#define SAID_AWP3   1
#define SAID_AWP6   2
#define SAID_CAMP   4      // (this round)
#define SAID_RUSH   8      // (this round)
#define SAID_BHOP   16
#define SAID_TOP    32
#define SAID_LAG    64

// A person's kill on a bot: their third and sixth awp kill, a kill from where they've stood
// for a while, two kills in the first seconds of the round
notice_play(killer, victim, const weapon[])
{
	if (g_SteeredMode || g_Career)
		return
	new Float:now = get_gametime()
	// (where they are, for "@awp is long")
	place_of(killer, g_CtxPlace, charsmax(g_CtxPlace))
	notice_kill(killer, victim, weapon, now)
	g_CtxPlace[0] = 0
}

notice_kill(killer, victim, const weapon[], Float:now)
{
	if (equal(weapon, "awp"))
	{
		new n = ++g_AwpKills[killer]
		new bit = n == 3 ? SAID_AWP3 : n == 6 ? SAID_AWP6 : 0
		if (bit && !(g_SaidAbout[killer] & bit))
		{
			g_SaidAbout[killer] |= bit
			want(victim, "human_awp", killer, 0.5)
			return
		}
	}
	if (!g_Freeze && now - g_StillSince[killer] > 15.0 && now - g_RoundLiveAt > 25.0 && !(g_SaidAbout[killer] & SAID_CAMP))
	{
		g_SaidAbout[killer] |= SAID_CAMP
		want(victim, "human_camping", killer, 0.4)
		return
	}
	if (!dm_like() && now - g_RoundLiveAt < 22.0 && g_RoundKills[killer] >= 2 && !(g_SaidAbout[killer] & SAID_RUSH))
	{
		g_SaidAbout[killer] |= SAID_RUSH
		want(victim, "human_rush", killer, 0.35)
	}
}

// The round's over: a person well ahead of everyone on the scoreboard gets noticed (once)
notice_topfrag()
{
	if (g_SteeredMode || g_Career)
		return
	new top, best, second
	for (new i = 1; i <= MaxClients; i++)
	{
		if (!is_user_connected(i))
			continue
		new f = get_user_frags(i)
		if (f > best)
		{
			second = best
			best = f
			top = i
		}
		else if (f > second)
			second = f
	}
	if (top && !is_user_bot(top) && best >= 12 && best >= second + 6 && !(g_SaidAbout[top] & SAID_TOP))
	{
		g_SaidAbout[top] |= SAID_TOP
		new b = any_bot(0)
		if (b)
			want(b, "human_topfrag", top, 0.5, random_float(2.0, 5.0))
	}
}

// Once a second: where each bot last saw an enemy, who has stood still how long, who
// bunnyhops, whose ping is bad; on maps whose nav names no places, rough ones
public task_watch()
{
	new Float:now = get_gametime()
	for (new i = 1; i <= MaxClients; i++)
	{
		if (!is_user_alive(i))
			continue
		new Float:o[3]
		pev(i, pev_origin, o)
		if (!g_NavPlaces)
			rough_place(o, g_Place[i], charsmax(g_Place[]))
		if (is_user_bot(i))
		{
			whiff_check(i, now)
			new e = bot_target(i)
			if (e >= 1 && e <= MaxClients && is_user_alive(e))
			{
				new place[32]
				place_of(e, place, charsmax(place))
				if (place[0])
				{
					copy(g_BotSawPlace[i], charsmax(g_BotSawPlace[]), place)
					g_BotSawAt[i] = now
					new t = get_user_team(i)
					if (t == 1 || t == 2)
					{
						copy(g_SeenPlace[t], charsmax(g_SeenPlace[]), place)
						g_SeenAt[t] = now
						g_SeenBy[t] = i
						g_SeenN[t] = 1
						saw_guns(t, e)
					}
					spot_seen(i, e, place, now)
				}
			}
			continue
		}
		if (get_distance_f(o, g_StillAt[i]) > 120.0 || g_Freeze)
		{
			g_StillAt[i] = o
			g_StillSince[i] = now
		}
		// fast in the air again and again: bunnyhopping
		new Float:v[3]
		pev(i, pev_velocity, v)
		if (!(pev(i, pev_flags) & FL_ONGROUND) && floatsqroot(v[0] * v[0] + v[1] * v[1]) > 290.0)
		{
			if (++g_Bhops[i] == 12 && !(g_SaidAbout[i] & SAID_BHOP) && !g_SteeredMode)
			{
				g_SaidAbout[i] |= SAID_BHOP
				want(any_bot(0), "human_bhop", i, 0.5, random_float(1.0, 3.0))
			}
		}
		new ping, loss
		get_user_ping(i, ping, loss)
		if (ping > 170 && now - g_JoinedAt[i] > 60.0 && !(g_SaidAbout[i] & SAID_LAG) && random_num(1, 100) <= 3)
		{
			g_SaidAbout[i] |= SAID_LAG
			want(any_bot(0), "human_lag", i, 0.4, random_float(1.0, 3.0))
		}
	}
}

// A bot sees an enemy: the first time this round it's two or more together, or one at a bomb
// site, it may tell the team ("2 long", "rush b", "1 short"). Team-minded ones mostly; more,
// and shorter, in a match; never in deathmatch
spot_seen(bot, enemy, const place[], Float:now)
{
	if (g_SpotSeenRound[bot] == g_Round || dm_like() || g_SteeredMode || g_Freeze)
		return
	new et = get_user_team(enemy), n
	new Float:at[3], Float:o[3]
	pev(enemy, pev_origin, at)
	for (new i = 1; i <= MaxClients; i++)
		if (is_user_alive(i) && get_user_team(i) == et)
		{
			pev(i, pev_origin, o)
			if (get_distance_f(at, o) < 500.0)
				n++
		}
	new bool:site = !place[1] && (place[0] == 'a' || place[0] == 'b' || place[0] == 'c')
	if (n < 2 && !site)
		return
	g_SpotSeenRound[bot] = g_Round
	g_SpotSawAt[bot] = now
	g_SpotN[bot] = n
	copy(g_SpotPlace[bot], charsmax(g_SpotPlace[]), place)
	if (random_float(0.0, 1.0) < spot_rate(bot, false))
		spot_call(bot, random_float(0.3, 1.0))
}

Float:spot_rate(bot, bool:dying)
{
	new p = PERSONAS[g_Persona[bot]]
	new Float:r = contain("itrEbN", fmt("%c", p)) != -1 ? 0.35 : contain("qLdu", fmt("%c", p)) != -1 ? 0.03 : 0.1
	if (dying)
		r = floatmin(r * 2.0 + 0.15, 0.8)
	return match_like() ? floatmin(r * 1.8, 0.9) : r
}

spot_call(bot, Float:delay)
{
	g_SpotRound[bot] = g_Round
	copy(g_CtxPlace, charsmax(g_CtxPlace), g_SpotPlace[bot])
	formatex(g_CtxLeft, charsmax(g_CtxLeft), "%d", g_SpotN[bot])
	new n = g_SpotN[bot]
	want(bot, n >= 3 ? "callout_rush" : n == 2 ? "callout_spot" : "callout_spot_one", 0, 1.0, delay, 0, true)
	g_CtxPlace[0] = g_CtxLeft[0] = 0
}

// Killed within 3 s of seeing a group it hadn't called: its last words are that (true: said)
bool:spot_last_words(bot)
{
	if (g_SpotSeenRound[bot] != g_Round || g_SpotRound[bot] == g_Round || get_gametime() - g_SpotSawAt[bot] > 3.0 || dm_like())
		return false
	if (random_float(0.0, 1.0) >= spot_rate(bot, true))
		return false
	spot_call(bot, random_float(0.4, 1.2))
	return true
}

// A bot's shot: ten in a row (no more than 3 s apart) with no hit is a whiffed spray

public fw_shot(ent)
{
	new id = pev(ent, pev_owner)
	if (id < 1 || id > MaxClients || !is_user_bot(id))
		return HAM_IGNORED
	new Float:now = get_gametime()
	if (now - g_ShotAt[id] > 3.0)
		g_Shots[id] = 0
	g_ShotAt[id] = now
	if (++g_Shots[id] == 10)
		g_WhiffAt[id] = now
	return HAM_IGNORED
}

// Out of the fight after a whiffed spray: now and then it says so ("how did i miss that")
whiff_check(id, Float:now)
{
	if (g_WhiffAt[id] <= 0.0 || now - g_WhiffAt[id] > 15.0 || in_combat(id) || bot_target(id))
		return
	g_WhiffAt[id] = 0.0
	new p = PERSONAS[g_Persona[id]]
	// the hot-headed and the self-critical say it most, the quiet ones hardly
	new Float:base = contain("stHuOk", fmt("%c", p)) != -1 ? 0.25 : contain("qLd", fmt("%c", p)) != -1 ? 0.02 : 0.08
	want(id, "whiff", 0, base, random_float(0.5, 2.0))
}

// Every half minute: someone dead in the round chats about this and that now and then
public task_dead_talk()
{
	if (g_Freeze || g_RoundOver || match_like() || g_SteeredMode || teams_off() || !get_pcvar_num(g_pLevel))
		return
	new b = any_dead_bot_on(random_num(1, 2))
	if (b)
		want(b, "smalltalk", 0, 0.12, random_float(1.0, 4.0))
}

// A flashbang thrown (it gets its model): who threw it, for "nice flash" when it blinds a teammate
public fw_setmodel(ent, const model[])
{
	if (!pev_valid(ent) || contain(model, "w_flashbang") == -1)
		return FMRES_IGNORED
	new cls[16]
	pev(ent, pev_classname, cls, charsmax(cls))
	new owner = pev(ent, pev_owner)
	if (!equal(cls, "grenade") || owner < 1 || owner > MaxClients || !is_user_connected(owner))
		return FMRES_IGNORED
	new t = get_user_team(owner)
	if (t == 1 || t == 2)
	{
		g_FlashBy[t] = owner
		g_FlashAt[t] = get_gametime()
		casual_flash(owner)
	}
	return FMRES_IGNORED
}

// A bot gone white: a teammate's flash, just now
public ev_fade(id)
{
	if (!is_user_alive(id) || !is_user_bot(id) || teams_off())
		return
	new t = get_user_team(id)
	if (t != 1 && t != 2)
		return
	new by = g_FlashBy[t], Float:ago = get_gametime() - g_FlashAt[t]
	if (by && by != id && ago > 0.5 && ago < 4.0 && is_user_connected(by) && get_user_team(by) == t)
		want(id, "teamflash", by, 0.45, random_float(0.8, 2.0), 0, true)
}

// ---- reading what was said ----

// Without the ?, ! or . at the end, exactly this ("where?" is "where")
bool:phrase_is(const c[], const p[])
{
	new t[64]
	copy(t, charsmax(t), c)
	new l = strlen(t)
	while (l > 0 && (t[l - 1] == '?' || t[l - 1] == '!' || t[l - 1] == '.' || t[l - 1] == ' '))
		t[--l] = 0
	return bool:equal(t, p)
}

bool:any_in(const c[], const list[][], n)
{
	for (new i = 0; i < n; i++)
		if (word_in(c, list[i]))
			return true
	return false
}

count_words(const c[])
{
	new n, bool:in
	for (new i = 0; c[i]; i++)
	{
		if (isalnum(c[i]) || c[i] == '$')
		{
			if (!in)
				n++
			in = true
		}
		else
			in = false
	}
	return n
}

// Has the gun, grenade or kit someone asked about
bool:has_item(id, item)
{
	if (item == ITEM_KIT)
		return get_user_team(id) == 2 && cs_get_user_defuse(id) != 0
	return item > 0 && user_has_weapon(id, item) != 0
}

// The first or second word is `w` ("jump", "tariq jump", "pls jump"): said as a request,
// not in passing ("i cant jump")
bool:lead_word(const c[], const w[])
{
	new word[24]
	for (new i = 0, n = 0; c[i] && n < 2; n++)
	{
		while (c[i] && !isalnum(c[i]))
			i++
		new k
		while (c[i] && isalnum(c[i]))
		{
			if (k < 23)
				word[k++] = c[i]
			i++
		}
		word[k] = 0
		if (k && equal(word, w))
			return true
	}
	return false
}

// The gun someone asks for by name ("awp", "ak", "m4", "deag"), as a CSW id
gun_asked(const c[])
{
	new g = gun_named(c)
	if (g)
		return g
	if (word_in(c, "flash") || word_in(c, "flashbang") || word_in(c, "flashes"))
		return CSW_FLASHBANG
	if (word_in(c, "smoke") || word_in(c, "smokes"))
		return CSW_SMOKEGRENADE
	if (word_in(c, "kit") || word_in(c, "defuser") || word_in(c, "defuse kit") || word_in(c, "kits"))
		return ITEM_KIT
	// "he" is mostly a word: a grenade only as "a he", "he nade", or in a short line ("he?")
	static const HE[][] = { "a he", "an he", "the he", "1 he", "2 he", "he nade", "he grenade", "he nades" }
	if (word_in(c, "nade") || word_in(c, "nades") || word_in(c, "grenade") || word_in(c, "hegrenade") || any_in(c, HE, sizeof HE)
		|| (word_in(c, "he") && count_words(c) <= 3))
		return CSW_HEGRENADE
	return 0
}

gun_named(const c[])
{
	if (word_in(c, "awp"))
		return CSW_AWP
	if (word_in(c, "ak") || word_in(c, "ak47") || word_in(c, "ak 47"))
		return CSW_AK47
	if (word_in(c, "m4") || word_in(c, "m4a1") || word_in(c, "colt"))
		return CSW_M4A1
	if (word_in(c, "deag") || word_in(c, "deagle") || word_in(c, "deserteagle"))
		return CSW_DEAGLE
	if (word_in(c, "scout"))
		return CSW_SCOUT
	if (word_in(c, "famas"))
		return CSW_FAMAS
	if (word_in(c, "galil"))
		return CSW_GALIL
	if (word_in(c, "mp5"))
		return CSW_MP5NAVY
	if (word_in(c, "shotgun") || word_in(c, "pump") || word_in(c, "m3"))
		return CSW_M3
	if (word_in(c, "para") || word_in(c, "m249"))
		return CSW_M249
	return 0
}

// A bomb site named in a request ("go b", "b rush", "site a"): "a" only where it can't be the
// word ("go a bit")
bool:site_named(const c[], const letter[])
{
	if (!word_in(c, letter))
		return false
	if (!equal(letter, "a"))
		return true
	new l = strlen(c), k = l
	while (k > 0 && !isalnum(c[k - 1]))
		k--
	if (k >= 1 && c[k - 1] == 'a' && (k == 1 || !isalnum(c[k - 2])))
		return true
	static const AFTER[][] = { "a site", "site a", "bombsite a", "a rush", "a go", "a now", "a please", "a pls", "a long", "a short", "a ramp" }
	return any_in(c, AFTER, sizeof AFTER)
}

// Where "go ..." is about, if anywhere
bool:goto_target(const c[], &arg, place[], plen)
{
	static const VERBS[][] = { "attack", "try", "switch", "get", "hold", "watch", "storm", "hop", "swing", "crash", "flood", "swarm", "go", "rush", "push", "come", "hit", "take", "head", "move", "run", "all", "everyone",
		"everybody", "to", "cover", "check", "lets", "stack", "retake", "defend", "split", "execute", "exec", "walk", "sneak", "rest", "others" }
	// ("b b b", "bbb" said alone is a call too)
	new bool:alone = phrase_is(c, "b b") || phrase_is(c, "b b b") || phrase_is(c, "a a a")
	if (!alone && !any_in(c, VERBS, sizeof VERBS) && !(g_Freeze && order_count(c) && count_words(c) <= 3))
		return false
	if (site_named(c, "b"))
		arg = SPOT_B
	else if (site_named(c, "a"))
		arg = SPOT_A
	else if (word_in(c, "c") && (word_in(c, "site") || count_words(c) <= 3))
		arg = SPOT_C
	else if (word_in(c, "mid") || word_in(c, "middle"))
		arg = SPOT_MID
	else if (word_in(c, "bombsite") || word_in(c, "bomb site") || word_in(c, "the site") || word_in(c, "bomb spot"))
		arg = SPOT_SITE
	else if (word_in(c, "there") || word_in(c, "that way") || word_in(c, "where im looking") || word_in(c, "where im aiming") || word_in(c, "where i look") || word_in(c, "where i aim"))
		arg = SPOT_THERE
	else if (word_in(c, "hostages") || word_in(c, "hostage") || word_in(c, "hosties") || word_in(c, "hostys"))
		arg = SPOT_HOST
	if (arg)
		return true
	// a place on the radar someone has stood in ("go long", "push ct spawn")
	new word[24], prev[24], two[48]
	for (new i = 0; c[i]; )
	{
		while (c[i] && !isalnum(c[i]))
			i++
		new k
		while (c[i] && isalnum(c[i]))
		{
			if (k < 23)
				word[k++] = c[i]
			i++
		}
		word[k] = 0
		if (!k)
			break
		formatex(two, charsmax(two), "%s %s", prev, word)
		// ("the back", not "go back")
		new bool:plain = plain_word(word) && !equal(prev, "the") && !equal(prev, "to")
		if ((prev[0] && place_alias(g_ParseId, two, place, plen)) || (k >= 3 && !plain && !(k == 5 && equal(word, "short") && word_in(c, "short on")) && place_alias(g_ParseId, word, place, plen)))
		{
			arg = SPOT_PLACE
			return true
		}
		if (prev[0] && TrieKeyExists(g_PlaceAt, two))
		{
			copy(place, plen, two)
			arg = SPOT_PLACE
			return true
		}
		if (k >= 3 && !plain && TrieKeyExists(g_PlaceAt, word))
		{
			copy(place, plen, word)
			arg = SPOT_PLACE
			return true
		}
		// (a word only one place has: "long" for "long a", "tunnels" for "upper tunnels")
		new full[32]
		if (k >= 3 && !plain && TrieGetString(g_PlaceWord, word, full, charsmax(full)) && full[0])
		{
			copy(place, plen, full)
			arg = SPOT_PLACE
			return true
		}
		copy(prev, charsmax(prev), word)
	}
	return false
}

// ---- callouts from people ("two long", "awp mid", "they are b") ----

new Float:g_InfoAt[3], Float:g_InfoPos[3][3], g_InfoPlace[3][32], g_InfoN[3]   // a team's last one

// What someone saw, said to the team: enemies (a number, "they", "awp", "rushing", or a CT's
// "rush b", since CTs don't rush) and a place the map knows. Not a question. The arg has the
// spot, and how many were named times 16 (0: not said; 9: "all", "stacked")
bool:info_said(id, const c[], &arg, place[], plen)
{
	// (in freeze time nobody's seen anyone: "two a, three b" is who goes where)
	if (contain(c, "?") != -1 || g_Freeze)
		return false
	if (count_words(c) > 8 || word_in(c, "short one") || word_in(c, "not"))
		return false
	static const ASKS[][] = { "where", "wheres", "how", "who", "whos", "what", "whats", "is it", "are they", "did" }
	if (any_in(c, ASKS, sizeof ASKS))
		return false
	static const NUM[][] = { "one", "two", "three", "four", "five", "1", "2", "3", "4", "5" }
	static const MANY[][] = { "all", "all of them", "everyone", "full", "stack", "stacked", "stacking", "rush", "rushing", "lots", "a lot",
		"bunch", "many", "five", "whole team" }
	static const THEM[][] = { "they", "they are", "them", "enemy", "enemies", "awp", "awper", "sniper", "lurker", "lurking", "flank",
		"flanking", "stacked", "stacking", "coming", "pushing", "rushing", "ts", "cts", "terrorists", "spotted", "saw", "seen",
		"contact" }
	// (hurt: about them, "one b he is low"; not "im low at b", about themself)
	static const HURT[][] = { "low", "lit", "tagged", "hurt", "one shot" }
	new bool:self = word_in(c, "im") || word_in(c, "i am")
	// ("im at bomb site b": where they are)
	if (self && !any_in(c, NUM, sizeof NUM) && !word_in(c, "they"))
		return false
	new bool:themw = any_in(c, THEM, sizeof THEM) || (!self && any_in(c, HURT, sizeof HURT))
	// how many: the first number said, and whether a place or an enemy word comes right after
	// it ("two long", "one b", "2 awpers")
	new n, bool:placed, bool:after, word[24], probe[160], a, p[32]
	for (new i = 0; c[i]; )
	{
		while (c[i] && !isalnum(c[i]))
			i++
		new k
		while (c[i] && isalnum(c[i]))
		{
			if (k < 23)
				word[k++] = c[i]
			i++
		}
		word[k] = 0
		if (!k)
			break
		if (after)
		{
			formatex(probe, charsmax(probe), "go %s", word)
			placed = any_in(word, THEM, sizeof THEM) || (goto_target(probe, a, p, charsmax(p)) && a != SPOT_THERE && a != SPOT_HOST)
			break
		}
		for (new j = 0; j < sizeof NUM && !after; j++)
			if (equal(word, NUM[j]))
			{
				n = (j % 5) + 1
				after = true
			}
	}
	// a number in an order to teammates is how many of them go ("one of you go b", "2 rush a,
	// rest b", "one go long"), and "im one shot at b" is about themself: no enemies, unless
	// they're named too, or it's right before a place ("two long go")
	static const ORDER[][] = { "go", "push", "come", "hold", "of you", "you guys", "rest" }
	new bool:order = any_in(c, ORDER, sizeof ORDER) || (get_user_team(id) != 2 && word_in(c, "rush"))
	if (n && (order || self) && !themw && !placed)
		n = 0
	new bool:them = n > 0 || themw
	// (the bomb's down: "bomb b", "its a", "planted b" is where)
	if (!them && g_BombPlanted && (word_in(c, "bomb") || word_in(c, "planted") || word_in(c, "its") || word_in(c, "c4")))
		them = true
	// (a CT's "rush b": the Ts are rushing it; not "lets rush", "we rush")
	if (!them && get_user_team(id) == 2 && word_in(c, "rush") && !word_in(c, "lets") && !word_in(c, "we") && !word_in(c, "go") && !crowd_words(c) && !word_in(c, "you"))
		them = true
	if (!them)
		return false
	// ("follow them", "kill them": orders, no place)
	formatex(probe, charsmax(probe), "go %s", c)
	if (!goto_target(probe, arg, place, plen) || arg == SPOT_THERE || arg == SPOT_HOST)
		return false
	if (!n && any_in(c, MANY, sizeof MANY))
		n = 9
	arg |= n << 4
	return true
}

// How many an order to teammates is for ("one of you go long", "2 rush a", "someone go b",
// "two go mid"): the number leading the line or before "of you"; 0 when not said (all)
order_count(const c[])
{
	static const NUM[][] = { "one", "two", "three", "four", "1", "2", "3", "4" }
	if (word_in(c, "half of you") || word_in(c, "half of us") || word_in(c, "half the team") || lead_word(c, "half"))
	{
		new mates
		for (new i = 1; i <= MaxClients; i++)
			if (is_user_alive(i) && is_user_bot(i) && !teams_off())
				mates++
		return clamp((mates + 2) / 4, 1, 7)
	}
	static const ONE[][] = { "someone", "somebody", "anyone", "one guy", "1 guy", "one person" }
	if (any_in(c, ONE, sizeof ONE))
		return 1
	for (new j = 0; j < sizeof NUM; j++)
	{
		new probe[16]
		formatex(probe, charsmax(probe), "%s of you", NUM[j])
		if (word_in(c, probe) || lead_word(c, NUM[j]))
			return (j % 4) + 1
	}
	return 0
}

// Whether a bot could see a point from where it stands (to look there, not at a wall)
bool:sees_point(bot, const Float:at[3])
{
	new Float:eye[3], Float:ofs[3], Float:to[3], Float:f
	pev(bot, pev_origin, eye)
	pev(bot, pev_view_ofs, ofs)
	for (new i = 0; i < 3; i++)
		eye[i] += ofs[i]
	to = at
	to[2] += 36.0
	new tr = create_tr2()
	engfunc(EngFunc_TraceLine, eye, to, IGNORE_MONSTERS | IGNORE_GLASS, bot, tr)
	get_tr2(tr, TR_flFraction, f)
	free_tr2(tr)
	return f >= 0.97
}

// A teammate's callout: remembered for the team; bots that can see the place glance at it;
// on CT, a site being hit (two or more, or "they are b") pulls a few from elsewhere over,
// each by its own nature (req_decide); now and then one says ok, or that it's rotating. `count`:
// how many it named (0: not said, 9: "all")
Float:info_heard(id, spot, const place[], bool:team, Float:extra, count)
{
	new t = get_user_team(id)
	if (teams_off() || (t != 1 && t != 2) || g_SteeredMode)
	{
		trace_add(g_TrDecision, charsmax(g_TrDecision), "not here")
		return -1.0
	}
	new Float:at[3], label[32]
	if (!req_target(id, spot, place, at, label, charsmax(label)))
	{
		trace_add(g_TrDecision, charsmax(g_TrDecision), "no place")
		return -1.0
	}
	new Float:now = get_gametime()
	g_InfoAt[t] = now
	g_InfoPos[t] = at
	copy(g_InfoPlace[t], charsmax(g_InfoPlace[]), label)
	g_InfoN[t] = count
	// (the team's "where are they" answers go by it too)
	copy(g_SeenPlace[t], charsmax(g_SeenPlace[]), label)
	g_SeenAt[t] = now
	g_SeenBy[t] = id
	g_SeenN[t] = max(count, 1)
	trace_add(g_TrDecision, charsmax(g_TrDecision), "info")
	new bool:site = spot == SPOT_A || spot == SPOT_B || spot == SPOT_C
	new bool:many = count != 1
	new bool:moves = puppets_ok() && !g_Freeze && !g_RoundOver
	new rotated, maxrot = match_like() ? 4 : 2, first_rot, acker
	for (new b = 1; b <= MaxClients; b++)
	{
		if (b == id || !is_user_alive(b) || !is_user_bot(b) || get_user_team(b) != t || bot_afk(b) || fighting(b))
			continue
		new Float:o[3]
		pev(b, pev_origin, o)
		new Float:d = get_distance_f(o, at)
		if (t == 2 && site && many && moves && d > 1200.0 && rotated < maxrot && !req_live(b) && random_float(0.0, 1.0) < rotate_odds(b))
		{
			new sec[24]
			if (req_decide(b, id, I_GOTO, false, sec, charsmax(sec)) == REQ_YES)
			{
				spread_spot(at, g_ReqTo[b])
				copy(g_CtxSite, charsmax(g_CtxSite), label)
				req_set(b, id, I_GOTO, spot, place, team, false, false, 1)
				g_ReqShort[b] = true
				g_CtxSite[0] = 0
				req_attempt(b)
				rotated++
				if (!first_rot)
					first_rot = b
				trace_bot(b)
				continue
			}
		}
		if (moves && d < 2500.0 && sees_point(b, at) && random_float(0.0, 1.0) < glance_odds(b))
			server_cmd("ls_bot %d look %.0f %.0f %.0f %.1f", b, at[0], at[1], at[2] + 36.0, random_float(1.5, 3.0))
		// (the one who'd say "ok": a chatty one before a quiet one; a silent one never)
		if (!g_WasBusy[b] && can_answer(b, id) && !trait(b, "talk", "silent")
			&& (!acker || (talk_rate(b) > talk_rate(acker))))
			acker = b
	}
	if (rotated)
		trace_add(g_TrDecision, charsmax(g_TrDecision), fmt("rotate %d", rotated))
	// someone answers now and then: the one rotating says so, else an "ok"
	if (first_rot && !g_WasBusy[first_rot] && random_float(0.0, 1.0) < 0.6)
	{
		copy(g_CtxSite, charsmax(g_CtxSite), label)
		answer(first_rot, "r_info_rotate", id, true, extra + random_float(0.4, 1.2))
		g_CtxSite[0] = 0
	}
	else if (acker && random_float(0.0, 1.0) < 0.3 * talk_rate(acker) * (0.6 + 0.4 * personality()))
		answer(acker, "r_info_ok", id, true, extra + random_float(0.3, 1.0))
	return 1.5
}

// How often this bot does its own thing when the team's told to go somewhere, on a pub
Float:ignores_calls(bot)
{
	if (obey_always())
		return 0.0
	if (trait(bot, "style", "lurker") || trait(bot, "style", "roamer") || trait(bot, "style", "ninja"))
		return 0.55
	if (trait(bot, "style", "camper") || trait(bot, "style", "awper"))
		return 0.4
	if (trait(bot, "style", "rusher") || trait(bot, "style", "objective"))
		return 0.08
	return 0.25
}

// A callout: how likely it glances at the place (careful ones always look, a lurker on its
// own plan less) and, a CT elsewhere, rotates to a site being hit (objective and careful
// ones come, a lurker mostly stays)
Float:glance_odds(bot)
{
	if (trait(bot, "style", "careful") || trait(bot, "style", "awper") || trait(bot, "style", "camper"))
		return 0.9
	if (trait(bot, "style", "lurker") || trait(bot, "style", "ninja"))
		return 0.5
	if (trait(bot, "style", "rusher"))
		return 0.6
	return 0.75
}

Float:rotate_odds(bot)
{
	if (trait(bot, "style", "objective") || trait(bot, "style", "careful"))
		return 0.85
	if (trait(bot, "style", "lurker") || trait(bot, "style", "ninja") || trait(bot, "style", "camper"))
		return 0.35
	if (trait(bot, "style", "rusher"))
		return 0.75
	return 0.65
}

// How much this bot says: silent 0, quiet 0.4, normal 1, chatty 1.8, spammer 2.5
Float:talk_rate(bot)
{
	if (trait(bot, "talk", "silent"))
		return 0.0
	if (trait(bot, "talk", "quiet"))
		return 0.4
	if (trait(bot, "talk", "chatty"))
		return 1.8
	if (trait(bot, "talk", "spammer"))
		return 2.5
	return 1.0
}

// ---- buy calls, grenades, fakes, what they have ----

// "eco", "lets save", "force", "full buy": 1 save, 2 force, 0 buy; -1 not a buy call ("save
// the awp" is keeping a gun, not a save round)
buy_call(const c[])
{
	if (count_words(c) > 6 || word_in(c, "nice") || nade_word(c) || word_in(c, "awp") || word_in(c, "gun") || word_in(c, "weapon") || word_in(c, "your"))
		return -1
	// ("save me", "save him": a player asking for help, not a save round)
	if (word_in(c, "me") || word_in(c, "us") || word_in(c, "him") || word_in(c, "her") || word_in(c, "them"))
		return -1
	static const NOBUY[][] = { "no buy", "dont buy", "dont buy anything", "nobody buy", "no one buy", "were broke", "full save" }
	if (any_in(c, NOBUY, sizeof NOBUY) && count_words(c) <= 5)
		return 1
	static const SAVE[][] = { "eco", "lets eco", "full eco", "eco round", "we eco", "save", "lets save", "save round", "we save",
		"save this round", "full save", "everyone save", "eco this round" }
	static const FORCE[][] = { "force", "force buy", "lets force", "forcebuy", "we force", "everyone force", "force this round" }
	static const BUY[][] = { "full buy", "buy up", "everyone buy", "buy guns", "buy rifles", "lets buy", "we buy", "buy everything", "buy all", "lets buy up", "buy it all",
		"buy this round", "full buy this round" }
	for (new i = 0; i < sizeof FORCE; i++)
		if (phrase_is(c, FORCE[i]) || lead_word(c, "force"))
			return 2
	for (new i = 0; i < sizeof BUY; i++)
		if (phrase_is(c, BUY[i]) || (word_in(c, BUY[i]) && i < 3))
			return 0
	for (new i = 0; i < sizeof SAVE; i++)
		if (phrase_is(c, SAVE[i]) || (count_words(c) <= 4 && !word_in(c, "champion") && word_in(c, SAVE[i]) && (lead_word(c, "eco") || lead_word(c, "save") || lead_word(c, "lets"))))
			return 1
	return -1
}

// A gun's price, 0 for what this doesn't buy
gun_price(csw)
{
	switch (csw)
	{
		case CSW_AWP: return 4750
		case CSW_M4A1: return 3100
		case CSW_AK47: return 2500
		case CSW_AUG, CSW_SG552: return 3500
		case CSW_FAMAS: return 2250
		case CSW_GALIL: return 2000
		case CSW_SCOUT: return 2750
		case CSW_MP5NAVY: return 1500
		case CSW_P90: return 2350
		case CSW_M3: return 1700
		case CSW_XM1014: return 3000
		case CSW_M249: return 5750
		case CSW_DEAGLE: return 650
	}
	return 0
}

// "someone buy me an awp": in buy time, of the teammates in the buy zone with the money for
// it (and still enough for their own: a gun of their own already, or 1,500 left), each in
// turn may (who it is and how it feels about them: warm ones, friends, clanmates, the rich;
// not the cold or tilted); the first that does buys it and brings it, and that's it for the
// round. Mostly nobody: one says so now and then
Float:buyfor_heard(id, to, csw, Float:extra)
{
	if (csw >= CUSTOM_SELF)
		return buy_custom_self(id, to, csw - CUSTOM_SELF, extra)
	if (csw >= CUSTOM_W)
		return buyfor_custom(id, to, csw - CUSTOM_W, extra)
	new t = get_user_team(id)
	if (teams_off() || (t != 1 && t != 2) || g_SteeredMode || !puppets_ok() || !is_user_alive(id))
	{
		trace_add(g_TrDecision, charsmax(g_TrDecision), "not here")
		return -1.0
	}
	if (g_BuyForRound[id] == g_Round)
	{
		trace_add(g_TrDecision, charsmax(g_TrDecision), "already")
		return 0.5
	}
	// ("buy me this", "gift me a skin": the gun in their hands)
	if (!csw)
		csw = get_user_weapon(id)
	new price = gun_price(csw)
	new Float:bt = get_cvar_float("mp_buytime") * 60.0
	new bool:buytime = g_Freeze || get_gametime() - g_RoundLiveAt < bt
	if (!price || !buytime)
	{
		new b = to ? to : talker_mate(id)
		if (b && is_user_connected(b))
			answer_soon(b, "r_buyfor_late", id, true, extra)
		trace_add(g_TrDecision, charsmax(g_TrDecision), "not buy time")
		return 1.0
	}
	new list[32], n
	for (new b = 1; b <= MaxClients; b++)
	{
		if (b == id || !is_user_alive(b) || !is_user_bot(b) || get_user_team(b) != t || bot_afk(b) || (to && b != to)
			|| !cs_get_user_buyzone(b))
			continue
		// (enough left for its own gun too; asked with gm_botchat_obey 3, the money for it is enough)
		new spare = (user_has_primary(b) || obey_always()) ? 0 : 1500
		if (cs_get_user_money(b) >= price + spare)
			list[n++] = b
	}
	// (in a random order: not always the same one)
	for (new i = n - 1; i > 0; i--)
	{
		new j = random_num(0, i), x = list[i]
		list[i] = list[j]
		list[j] = x
	}
	for (new i = 0; i < n; i++)
	{
		new b = list[i]
		new Float:p = match_like() ? 0.45 : 0.22
		if (trait(b, "warmth", "warm") || clanmates(b, id))
			p *= 2.0
		if (LibraryExists("gm_people", LibType_Library) && people_match(b, id, "rel", ">=", "2") == 1)
			p *= 1.6
		if (trait(b, "warmth", "cold") || trait(b, "temper", "tilty"))
			p *= 0.4
		if (cs_get_user_money(b) >= 10000)
			p *= 1.5
		if (to)
			p *= 2.5
		p = floatmin(p, 0.9)
		// (gm_botchat_obey 3: the first one that can, does)
		if (obey_always())
			p = 1.0
		if (grudge(b, id))
			p = 0.0
		if (random_float(0.0, 1.0) < p)
		{
			g_BuyForRound[id] = g_Round
			g_Owe[b][id] = true
			server_cmd("ls_bot %d buyfor %d %d", b, id, csw)
			trace_bot(b)
			// (always answered: answer_soon waits while it's still typing something else)
			if (random_float(0.0, 1.0) < say_yes_odds(0.8 * floatmax(talk_rate(b), 0.5), to != 0))
				answer_soon(b, "r_buyfor_ok", id, true, extra + random_float(0.3, 1.0))
			trace_add(g_TrDecision, charsmax(g_TrDecision), "buying")
			return 2.0
		}
	}
	// nobody: one of them says no (the one asked, else a teammate), and why: broke, not at spawn
	// any more, or just won't (user 2026-12-15: always say no)
	new b = to ? to : talker_mate(id)
	if (b && is_user_connected(b))
	{
		new spare = (user_has_primary(b) || obey_always()) ? 0 : 1500
		new sec[24]
		if (!is_user_alive(b) || cs_get_user_money(b) < price + spare)
			copy(sec, charsmax(sec), "r_buyfor_broke")
		else if (!cs_get_user_buyzone(b))
			copy(sec, charsmax(sec), "r_buyfor_far")
		else
			copy(sec, charsmax(sec), obey_always() ? "r_req_cant" : "r_buyfor_no")
		answer_soon(b, sec, id, true, extra + random_float(0.5, 1.5))
	}
	trace_add(g_TrDecision, charsmax(g_TrDecision), "nobody")
	return 1.0
}

// ---- custom weapons (Weapon Studio) in orders: gm_customweapons knows them (callfunc) ----

// The custom weapon a line names (its name or shown name), -1 for none or without gm_customweapons
custom_named(const c[])
{
	if (callfunc_begin("api_named", "gm_customweapons.amxx") != 1)
		return -1
	callfunc_push_str(c)
	return callfunc_end()
}

bool:custom_call2(const fn[], a, b)
{
	if (callfunc_begin(fn, "gm_customweapons.amxx") != 1)
		return false
	callfunc_push_int(a)
	callfunc_push_int(b)
	return callfunc_end() == 1
}

// gm_customweapons buys custom weapon w for bot b: 1, else 0 and why ("money", "zone", "time",
// "mode", "team", "has", "no")
custom_buy(b, w, why[16])
{
	why[0] = 0
	if (callfunc_begin("api_buy_w", "gm_customweapons.amxx") != 1)
	{
		copy(why, 15, "mode")
		return 0
	}
	callfunc_push_int(b)
	callfunc_push_int(w)
	callfunc_push_array(why, 16, true)
	return callfunc_end()
}

// The answer for a custom weapon that couldn't be bought
custom_no_key(const why[], out[], len)
{
	if (equal(why, "money"))
		copy(out, len, "r_buyfor_broke")
	else if (equal(why, "zone"))
		copy(out, len, "r_buyfor_far")
	else if (equal(why, "time"))
		copy(out, len, "r_buyfor_late")
	else if (equal(why, "mode") || equal(why, "team"))
		copy(out, len, "r_req_mode")
	else
		copy(out, len, "r_buyfor_no")
}

// "drop me a plasma": the asked bot (or the nearest teammate bot carrying it) drops it if it's
// near enough and wants to; else one says why (no such gun, too far, asker has one, won't)
Float:drop_custom(id, to, w, Float:extra)
{
	new t = get_user_team(id)
	if (to && (!is_user_connected(to) || get_user_team(to) != t || !can_answer(to, id)))
		to = 0
	new b = to
	if (!b)
	{
		new Float:ho[3], Float:o[3], Float:best = 999999.0
		if (is_user_alive(id))
			pev(id, pev_origin, ho)
		for (new i = 1; i <= MaxClients; i++)
		{
			if (i == id || !is_user_alive(i) || !is_user_bot(i) || get_user_team(i) != t || bot_afk(i) || !custom_call2("api_has_w", i, w))
				continue
			pev(i, pev_origin, o)
			new Float:d = get_distance_f(ho, o)
			if (d < best)
			{
				best = d
				b = i
			}
		}
	}
	new sec[24]
	if (custom_call2("api_has_w", id, w))
		copy(sec, charsmax(sec), "drop_have")
	else if (!b || !custom_call2("api_has_w", b, w))
		copy(sec, charsmax(sec), "drop_nogun")
	else if (far_apart(b, id, 900.0))
		copy(sec, charsmax(sec), "drop_far")
	else
	{
		new Float:p = to ? 0.85 : 0.6
		if (trait(b, "warmth", "warm") || clanmates(b, id))
			p += 0.1
		if (obey_always())
			p = 1.0
		if (grudge(b, id))
			p = 0.0
		if (random_float(0.0, 1.0) < p && custom_call2("api_drop_w", b, w))
		{
			trace_bot(b)
			trace_add(g_TrDecision, charsmax(g_TrDecision), "dropped a custom weapon")
			if (random_float(0.0, 1.0) < say_yes_odds(0.7, to != 0))
				answer_soon(b, "drop_give", id, true, extra + random_float(0.2, 0.8))
			return 1.5
		}
		copy(sec, charsmax(sec), "drop_no")
	}
	new who = b ? b : talker_mate(id)
	trace_add(g_TrDecision, charsmax(g_TrDecision), sec)
	if (who && is_user_connected(who))
		answer_soon(who, sec, id, true, extra + random_float(0.4, 1.2))
	return 1.5
}

// "buy me a plasma": in buy time, a teammate bot in the buy zone with the money (the one asked
// first) buys it and drops it for them; else one says why
Float:buyfor_custom(id, to, w, Float:extra)
{
	new t = get_user_team(id)
	if (teams_off() || (t != 1 && t != 2) || !is_user_alive(id))
		return -1.0
	if (custom_call2("api_has_w", id, w))
	{
		new b = to ? to : talker_mate(id)
		if (b && is_user_connected(b))
			answer_soon(b, "drop_have", id, true, extra + random_float(0.4, 1.0))
		return 1.0
	}
	new list[33], n = 0
	if (to && is_user_alive(to) && is_user_bot(to) && get_user_team(to) == t)
		list[n++] = to
	for (new i = 1; i <= MaxClients && n < 32; i++)
		if (i != to && i != id && is_user_alive(i) && is_user_bot(i) && get_user_team(i) == t && !bot_afk(i))
			list[n++] = i
	new why[16], first[16]
	for (new i = 0; i < n; i++)
	{
		new b = list[i]
		new Float:p = (b == to ? 0.8 : 0.3)
		if (obey_always())
			p = 1.0
		if (grudge(b, id) || random_float(0.0, 1.0) >= p)
			continue
		if (custom_buy(b, w, why))
		{
			// bought: brought over and dropped at their feet (bring_custom), as a stock gun is
			bring_custom(b, id, w)
			g_BuyForRound[id] = g_Round
			trace_bot(b)
			trace_add(g_TrDecision, charsmax(g_TrDecision), "bought a custom weapon")
			answer_soon(b, "r_buyfor_ok", id, true, extra + random_float(0.3, 1.0))
			return 2.0
		}
		if (!first[0])
			copy(first, charsmax(first), why)
	}
	new b = to ? to : talker_mate(id)
	if (b && is_user_connected(b))
	{
		new sec[24]
		custom_no_key(first[0] ? first : "no", sec, charsmax(sec))
		answer_soon(b, sec, id, true, extra + random_float(0.5, 1.5))
	}
	trace_add(g_TrDecision, charsmax(g_TrDecision), "nobody bought it")
	return 1.0
}

// A custom weapon bought for a teammate goes over to them: the bot walks there (once freeze time
// is over), and at arm's length drops it their way. If it gets no nearer for 5 s of walking (or
// 20 s go by), it can't reach them: it drops it where it stands
bring_custom(b, to, w)
{
	g_BringTo[b] = to
	g_BringUser[b] = get_user_userid(to)
	g_BringW[b] = w
	g_BringBest[b] = 999999.0
	g_BringMoved[b] = 0.0
	g_BringUntil[b] = 0.0
	g_BringGoto[b] = Float:{0.0, 0.0, 0.0}
	remove_task(TASK_BRING + b)
	set_task(0.5, "task_bring", TASK_BRING + b, _, _, "b")
}

stock bring_stop(b)
{
	remove_task(TASK_BRING + b)
	if (g_BringTo[b] && is_user_alive(b))
		server_cmd("ls_bot %d release", b)
	g_BringTo[b] = 0
	return PLUGIN_CONTINUE
}

public task_bring(tid)
{
	new b = tid - TASK_BRING
	new to = g_BringTo[b], w = g_BringW[b]
	if (!is_user_alive(b) || !to || !is_user_connected(to) || get_user_userid(to) != g_BringUser[b] || !custom_call2("api_has_w", b, w))
		return bring_stop(b)
	// (they got one meanwhile, or died: it keeps it)
	if (!is_user_alive(to) || custom_call2("api_has_w", to, w))
		return bring_stop(b)
	new Float:now = get_gametime(), Float:me[3], Float:at[3]
	pev(b, pev_origin, me)
	pev(to, pev_origin, at)
	new Float:d = get_distance_f(me, at)
	if (d <= 150.0)
	{
		// arm's length: looks at them and drops it their way
		server_cmd("ls_bot %d lookat %.0f %.0f %.0f 1.0", b, at[0], at[1], at[2] + 40.0)
		if (callfunc_begin("api_drop_toward", "gm_customweapons.amxx") == 1)
		{
			callfunc_push_int(b)
			callfunc_push_int(w)
			callfunc_push_int(to)
			callfunc_end()
		}
		trace_add(g_TrDecision, charsmax(g_TrDecision), "brought a custom weapon")
		if (!g_WasBusy[b] && random_float(0.0, 1.0) < 0.5)
			answer_soon(b, "drop_give", to, true, 0.2)
		return bring_stop(b)
	}
	// freeze time: nobody walks yet (not counted)
	if (g_Freeze)
		return PLUGIN_CONTINUE
	if (g_BringUntil[b] == 0.0)
	{
		g_BringUntil[b] = now + 20.0
		g_BringMoved[b] = now
	}
	if (d < g_BringBest[b] - 24.0)
	{
		g_BringBest[b] = d
		g_BringMoved[b] = now
	}
	// can't reach them: dropped where it stands, and they're told
	if (now - g_BringMoved[b] > 5.0 || now > g_BringUntil[b])
	{
		custom_call2("api_drop_w", b, w)
		trace_add(g_TrDecision, charsmax(g_TrDecision), "couldn't reach: dropped where it stands")
		answer_soon(b, "drop_far", to, true, 0.3)
		return bring_stop(b)
	}
	// (where they are now: asked again when they've moved)
	if (get_distance_f(at, g_BringGoto[b]) > 96.0)
	{
		server_cmd("ls_bot %d goto %.0f %.0f %.0f", b, at[0], at[1], at[2])
		g_BringGoto[b] = at
	}
	return PLUGIN_CONTINUE
}

// "buy plasma", "everyone buy plasma", "Kevin buy plasma": the one asked, or up to 3 teammate
// bots, buy it for themselves (each as the menu would: the money, the zone, the time, the mode)
Float:buy_custom_self(id, to, w, Float:extra)
{
	new t = get_user_team(id)
	if (teams_off() || (t != 1 && t != 2))
		return -1.0
	new done = 0, asked = 0, why[16], first[16]
	for (new i = 1; i <= MaxClients && done < 3; i++)
	{
		new b = to ? to : i
		if (!is_user_alive(b) || !is_user_bot(b) || get_user_team(b) != t || bot_afk(b) || grudge(b, id))
		{
			if (to)
				break
			continue
		}
		asked++
		if (to || obey_always() || random_float(0.0, 1.0) < 0.7)
		{
			if (custom_buy(b, w, why))
			{
				done++
				trace_bot(b)
				if (done == 1)
					answer_soon(b, "r_req_ok", id, true, extra + random_float(0.3, 1.0))
			}
			else if (!first[0])
				copy(first, charsmax(first), why)
		}
		if (to)
			break
	}
	trace_add(g_TrDecision, charsmax(g_TrDecision), done ? "bought custom weapons" : "nobody bought it")
	if (!done && asked)
	{
		new b = to ? to : talker_mate(id)
		if (b && is_user_connected(b))
		{
			new sec[24]
			custom_no_key(first[0] ? first : "no", sec, charsmax(sec))
			answer_soon(b, sec, id, true, extra + random_float(0.5, 1.5))
		}
	}
	return done ? 2.0 : 1.0
}

// Has a primary gun (a rifle, smg, shotgun, sniper or the para)
bool:user_has_primary(id)
{
	static const PRIMARY[] = { CSW_AK47, CSW_M4A1, CSW_AUG, CSW_SG552, CSW_FAMAS, CSW_GALIL, CSW_MP5NAVY, CSW_P90, CSW_UMP45,
		CSW_MAC10, CSW_TMP, CSW_M3, CSW_XM1014, CSW_M249, CSW_SCOUT, CSW_G3SG1, CSW_SG550, CSW_AWP }
	for (new i = 0; i < sizeof PRIMARY; i++)
		if (user_has_weapon(id, PRIMARY[i]))
			return true
	return false
}

// "flash for me", "smoke mid", "nade them": 1 flash, 2 smoke, 3 an HE; 0 none ("nice flash",
// "got flashed" and "dont flash me" aren't asking)
util_kind(const c[])
{
	if (word_in(c, "nice") || word_in(c, "flashed") || word_in(c, "smoked") || word_in(c, "naded"))
		return 0
	static const FLASH[][] = { "flash for", "flash me in", "pop a flash", "pop flash", "popflash", "throw a flash", "throw flash",
		"need a flash", "can you flash", "someone flash", "flash over", "flash it", "flash them", "flash pls", "flash please", "flash in" }
	if (lead_word(c, "flash") || any_in(c, FLASH, sizeof FLASH))
		return 1
	static const SMOKE[][] = { "throw a smoke", "smoke it", "smoke for", "need a smoke", "someone smoke", "can you smoke", "smoke off",
		"smoke pls", "smoke please", "smoke that", "smoke there" }
	if (lead_word(c, "smoke") || any_in(c, SMOKE, sizeof SMOKE))
		return 2
	static const NADE[][] = { "throw a nade", "nade them", "nade it", "nade him", "throw he", "throw an he", "he grenade", "throw nade",
		"nade pls", "nade there", "frag them", "throw a frag", "nade that", "nade please" }
	if (lead_word(c, "nade") || lead_word(c, "frag") || any_in(c, NADE, sizeof NADE))
		return 3
	return 0
}

// The extras an order was given with: walking there; a fake's second site (then over there
// after a few seconds)
req_extras(bot, bool:walk, fakeTo)
{
	g_ReqWalk[bot] = walk
	g_ReqFakeTo[bot] = fakeTo
	remove_task(TASK_FAKE + bot)
	if (fakeTo)
	{
		new data[2]
		data[0] = g_Round
		data[1] = get_user_userid(bot)
		set_task(random_float(8.0, 14.0), "task_fake_rotate", TASK_FAKE + bot, data, 2)
	}
}

public task_fake_rotate(const data[], tid)
{
	new bot = tid - TASK_FAKE
	if (data[0] != g_Round || !is_user_alive(bot) || get_user_userid(bot) != data[1] || g_ReqAct[bot] != I_GOTO || !g_ReqFakeTo[bot])
		return
	new human = g_ReqFor[bot], label[32]
	if (human < 1 || human > MaxClients || !is_user_connected(human))
		return
	new spot = g_ReqFakeTo[bot]
	g_ReqFakeTo[bot] = 0
	if (fighting(bot) || !req_target(human, spot, "", g_ReqTo[bot], label, charsmax(label)))
		return
	new Float:to[3]
	to = g_ReqTo[bot]
	spread_spot(to, g_ReqTo[bot])
	g_ReqArg[bot] = spot
	server_cmd("ls_bot %d goto %.0f %.0f %.0f %d %d bc", bot, g_ReqTo[bot][0], g_ReqTo[bot][1], g_ReqTo[bot][2], 0,
		match_like() ? random_num(20, 30) : random_num(8, 15))
	if (random_float(0.0, 1.0) < 0.35 * talk_rate(bot))
	{
		copy(g_CtxSite, charsmax(g_CtxSite), label)
		answer(bot, "r_fake_go", human, !teams_off(), random_float(0.2, 0.8))
		g_CtxSite[0] = 0
	}
}

// "drop me an ak", "drop pls": gm_botfun's bots do the dropping (typed: it read the line too;
// said another way, voice, it's asked here). When nobody's dropping, one says why: broke, no
// such gun, too far, already has one, buy time's over, or just won't (at Chatty nearly always)
Float:drop_heard(id, to, want, bool:typed, Float:extra)
{
	if (want >= CUSTOM_W)
		return drop_custom(id, to, want - CUSTOM_W, extra)
	new t = get_user_team(id)
	if (to && (!is_user_connected(to) || get_user_team(to) != t || !can_answer(to, id)))
		to = 0
	// asked by name of one that's broke itself: says so
	if (to && is_user_alive(to) && g_BuyMode && cs_get_user_money(to) < 2000)
	{
		trace_bot(to)
		trace_add(g_TrDecision, charsmax(g_TrDecision), "broke")
		answer_soon(to, random_num(0, 2) ? "drop_broke" : "r_money_broke", id, true, extra)
		return 1.5
	}
	// asked by name a third time: it drops the gun right here, mid-fight or not ("ok ok")
	if (to && is_user_alive(to) && alive_asker(id) && asked_count(to, id, I_DROP) >= 3)
	{
		new gun = want ? (user_has_weapon(to, want) ? want : 0) : primary_csw(to)
		if (gun && (!is_user_alive(id) || !user_has_weapon(id, gun)))
		{
			new name[24]
			get_weaponname(gun, name, charsmax(name))
			engclient_cmd(to, name)
			engclient_cmd(to, "drop", name)
			trace_bot(to)
			trace_add(g_TrDecision, charsmax(g_TrDecision), "dropped (third ask)")
			answer_soon(to, "r_req_okok", id, true, extra)
			return 1.5
		}
	}
	if (!g_NoDropNative && g_BotFun)
	{
		// typed: whether one's coming is known once gm_botfun has read it too
		if (typed)
		{
			if (g_NoDropComing)
				return 0.0
			new data[5]
			data[0] = id
			data[1] = get_user_userid(id)
			data[2] = to
			data[3] = want
			data[4] = g_Direct ? 1 : 0
			set_task(0.3 + extra, "task_drop_check", 0, data, 5)
			trace_add(g_TrDecision, charsmax(g_TrDecision), "botfun")
			return 1.0
		}
		if (bf_ask_drop(id, want, to))
		{
			trace_add(g_TrDecision, charsmax(g_TrDecision), "dropping")
			return 1.5
		}
	}
	drop_why_not(id, to, want, g_Direct, extra)
	return 1.5
}

public task_drop_check(const data[])
{
	new id = data[0]
	if (!is_user_connected(id) || get_user_userid(id) != data[1] || bf_drop_coming(id))
		return
	new to = data[2]
	if (to && !is_user_connected(to))
		to = 0
	drop_why_not(id, to, data[3], data[4] != 0, 0.0)
}

// The primary gun it has (CSW_), 0 none
primary_csw(id)
{
	static const PRIMARY[] = { CSW_AWP, CSW_M4A1, CSW_AK47, CSW_AUG, CSW_SG552, CSW_FAMAS, CSW_GALIL, CSW_MP5NAVY, CSW_P90, CSW_UMP45,
		CSW_MAC10, CSW_TMP, CSW_M3, CSW_XM1014, CSW_M249, CSW_SCOUT, CSW_G3SG1, CSW_SG550 }
	for (new i = 0; i < sizeof PRIMARY; i++)
		if (user_has_weapon(id, PRIMARY[i]))
			return PRIMARY[i]
	return 0
}

// Both alive and further apart than that
bool:far_apart(a, b, Float:most)
{
	if (!is_user_alive(a) || !is_user_alive(b))
		return false
	new Float:x[3], Float:y[3]
	pev(a, pev_origin, x)
	pev(b, pev_origin, y)
	return get_distance_f(x, y) > most
}

// Nobody's dropping: the one asked, else the nearest with that gun, else anyone says why
drop_why_not(id, to, want, bool:direct, Float:extra)
{
	#pragma unused direct
	new t = get_user_team(id)
	new b = to
	if (!b)
	{
		new Float:ho[3], Float:o[3], Float:best = 999999.0
		if (is_user_alive(id))
			pev(id, pev_origin, ho)
		for (new i = 1; i <= MaxClients; i++)
		{
			if (i == id || !is_user_alive(i) || !is_user_bot(i) || get_user_team(i) != t || bot_afk(i) || g_WasBusy[i] || talk_rate(i) <= 0.0
				|| (want ? !user_has_weapon(i, want) : !primary_csw(i)))
				continue
			pev(i, pev_origin, o)
			new Float:d = get_distance_f(ho, o)
			if (d < best)
			{
				best = d
				b = i
			}
		}
	}
	if (!b)
		b = talker_mate(id)
	if (!b)
	{
		trace_add(g_TrDecision, charsmax(g_TrDecision), "nobody to say")
		return
	}
	trace_bot(b)
	new gun = want ? (user_has_weapon(b, want) ? want : 0) : primary_csw(b)
	new price = gun ? gun_price(gun) : 0
	if (gun && !price)
		price = 2000
	new Float:bt = get_cvar_float("mp_buytime") * 60.0
	new sec[24]
	if (!g_BuyMode)
		copy(sec, charsmax(sec), "r_req_mode")
	else if (!g_Freeze && get_gametime() - g_RoundLiveAt >= bt)
		copy(sec, charsmax(sec), "r_buyfor_late")
	else if (is_user_alive(id) && (want ? user_has_weapon(id, want) != 0 : user_has_primary(id)))
		copy(sec, charsmax(sec), "drop_have")
	else if (!to && team_broke(t))
		copy(sec, charsmax(sec), "drop_broke_team")
	else if (!is_user_alive(b))
		copy(sec, charsmax(sec), "r_req_dead")
	else if (!gun)
		copy(sec, charsmax(sec), "drop_nogun")
	else if (cs_get_user_money(b) < price + (obey_always() ? 0 : 1500))
		copy(sec, charsmax(sec), "drop_broke")
	else if (!cs_get_user_buyzone(b) || far_apart(b, id, 1200.0))
		copy(sec, charsmax(sec), "drop_far")
	else
		copy(sec, charsmax(sec), obey_always() ? "r_req_cant" : "drop_no")
	trace_add(g_TrDecision, charsmax(g_TrDecision), sec)
	answer_soon(b, sec, id, true, extra + random_float(0.4, 1.2))
}

// "eco" / "force" / "full buy" to the team (or one): each teammate bot goes along or not (in a
// match nearly all do; on a pub most; one with plenty of money ignores an eco, a careful one
// a force), and its next buy (this one, in freeze time) follows. One or two say so
Float:buy_heard(id, to, plan, Float:extra)
{
	new t = get_user_team(id)
	if (teams_off() || (t != 1 && t != 2) || g_SteeredMode || !puppets_ok())
	{
		trace_add(g_TrDecision, charsmax(g_TrDecision), "not here")
		return -1.0
	}
	new took, said, refused, nos
	for (new b = 1; b <= MaxClients; b++)
	{
		if (!is_user_connected(b) || !is_user_bot(b) || get_user_team(b) != t || bot_afk(b) || (to && b != to))
			continue
		new money = cs_get_user_money(b)
		new Float:p = match_like() ? 0.95 : 0.75
		if (plan == 1 && money >= 6000)
			p *= 0.4
		if (plan == 2 && trait(b, "style", "careful"))
			p *= 0.7
		if (trait(b, "temper", "tilty") || trait(b, "role", "drifter"))
			p *= 0.8
		if (to)
			p = floatmin(1.0, p + 0.15)
		p = obey_odds(p)
		if (random_float(0.0, 1.0) < p)
		{
			server_cmd("ls_bot %d buyplan %d", b, plan)
			took++
			// (every one that takes it says so, each a moment after the one before)
			if (can_answer(b, id) && random_float(0.0, 1.0) < say_yes_odds((to ? 0.85 : 0.45) * talk_rate(b), to != 0))
			{
				answer_soon(b, plan == 1 ? "r_buy_save" : plan == 2 ? "r_buy_force" : "r_buy_full", id, true, extra + random_float(0.3, 1.2) + ans_gap(took - 1))
				said = b
			}
		}
		// (and every one that won't says so too: user 2026-12-15: always say no)
		else if (can_answer(b, id))
		{
			answer_soon(b, "r_buy_no", id, true, extra + random_float(0.8, 2.0) + ans_gap(took + nos))
			refused = b
			nos++
		}
	}
	trace_add(g_TrDecision, charsmax(g_TrDecision), fmt("buy %d took %d", plan, took))
	return (said || refused) ? 1.5 : 0.5
}

// A grenade asked for: the one named if it has one, else the nearest teammate that does. It gets to
// where it can throw it at the place (going there, or with whoever it follows), throws, and goes back
// to what it was on. Nobody near has one: one of them says so (on Always they buy next time)
new g_UtKind[33], Float:g_UtAt[33][3], g_UtFor[33], Float:g_UtUntil[33], Float:g_UtThrow[33], Float:g_UtMove[33], g_UtHad[33], bool:g_UtMoved[33], bool:g_UtReady[33], g_UtTries[33], g_UtRound[33]
new Float:g_UtNoneAt[33]
new g_NadeWant[33], g_NadeRound[33], g_NadeFor[33], g_NadeKind[33], Float:g_NadeAt[33][3], bool:g_NadeHere[33], Float:g_NadeTry[33]
new const UTIL_CSW[] = { 0, CSW_FLASHBANG, CSW_SMOKEGRENADE, CSW_HEGRENADE }

bool:nade_give(bot, const cls[])
{
	new e = engfunc(EngFunc_CreateNamedEntity, engfunc(EngFunc_AllocString, cls))
	if (!pev_valid(e))
		return false
	new Float:o[3]
	pev(bot, pev_origin, o)
	set_pev(e, pev_origin, o)
	set_pev(e, pev_spawnflags, pev(e, pev_spawnflags) | (1 << 30))
	dllfunc(DLLFunc_Spawn, e)
	dllfunc(DLLFunc_Touch, e, bot)
	// (not taken: gone again)
	if (pev_valid(e) && pev(e, pev_owner) != bot)
		engfunc(EngFunc_RemoveEntity, e)
	return bool:user_has_weapon(bot, get_weaponid(cls))
}

// The teammate that throws it: the nearest to `from` with one, not throwing already (0 none)
util_thrower(id, kind, const Float:from[3], not = 0)
{
	new t = get_user_team(id), best, Float:bd = 999999.0, Float:now = get_gametime()
	for (new b = 1; b <= MaxClients; b++)
	{
		if (b == id || b == not || !is_user_alive(b) || !is_user_bot(b) || get_user_team(b) != t || !user_has_weapon(b, UTIL_CSW[kind]) || (bot_afk(b) && !obey_always()) || g_UtUntil[b] > now)
			continue
		new Float:o[3]
		pev(b, pev_origin, o)
		new Float:d = get_distance_f(o, from) + (fighting(b) ? 2000.0 : 0.0) + (order_owner(b, id) ? 4000.0 : 0.0)
		if (d < bd)
		{
			bd = d
			best = b
		}
	}
	return best
}

Float:util_heard(id, to, packed, const place[], Float:extra)
{
	new t = get_user_team(id)
	if (teams_off() || (t != 1 && t != 2) || g_SteeredMode || !puppets_ok())
	{
		trace_add(g_TrDecision, charsmax(g_TrDecision), "not here")
		return -1.0
	}
	new kind = clamp(packed >> 4, 1, 3), spot = packed & 15
	new csw = UTIL_CSW[kind]
	new Float:at[3], Float:normal[3], label[32]
	new bool:found = spot == SPOT_THERE ? (bool:is_user_alive(id) && aim_point(id, at, normal)) : req_target(id, spot, place, at, label, charsmax(label))
	if (spot == SPOT_THERE && found)
		for (new i = 0; i < 3; i++)
			at[i] += normal[i] * 16.0
	new Float:ho[3], bot
	if (is_user_alive(id))
		pev(id, pev_origin, ho)
	else
		ho = at
	// (one already throwing something else has its hands full: another's)
	new Float:now = get_gametime()
	if (to && is_user_alive(to) && get_user_team(to) == t && user_has_weapon(to, csw) && (g_UtUntil[to] <= now || g_UtKind[to] == kind))
		bot = to
	else
		bot = util_thrower(id, kind, ho)
	// (on Always the ones near them carry one from now on)
	if (obey_always() && g_BuyMode)
	{
		new done[33], nd
		for (new k = 0; k < 3; k++)
		{
			new b = nearest_mate(id, done, nd)
			if (!b)
				break
			done[nd++] = b
			nade_want(b, 1 << (kind - 1))
			if ((g_UtUntil[b] > now && g_UtKind[b] != kind) || (g_NadeFor[b] && g_NadeKind[b] != kind))
				continue
			// nobody has one, and this one can buy it now: it does, and throws it
			// (too late to shop, on Always and not in a match: paid for all the same, and in its hands)
			if (!bot && found && !nade_can_buy(b) && !match_like() && !g_Freeze && cs_get_user_money(b) >= 300)
			{
				static const CLS[][] = { "", "weapon_flashbang", "weapon_smokegrenade", "weapon_hegrenade" }
				if (nade_give(b, CLS[kind]))
				{
					cs_set_user_money(b, cs_get_user_money(b) - (kind == 1 ? 200 : 300))
					bot = b
					trace_add(g_TrDecision, charsmax(g_TrDecision), "pays for one")
				}
			}
			if (!bot && found && nade_can_buy(b) && cs_get_user_money(b) >= 300)
			{
				g_NadeFor[b] = id
				g_NadeKind[b] = kind
				g_NadeAt[b] = at
				g_NadeHere[b] = false
				answer_soon(b, "r_nade_buy", id, true, extra)
				trace_bot(b)
				trace_add(g_TrDecision, charsmax(g_TrDecision), "buys one")
				return 1.5
			}
		}
	}
	if (!bot)
	{
		trace_add(g_TrDecision, charsmax(g_TrDecision), "no grenade")
		// (someone's already throwing one)
		for (new b = 1; b <= MaxClients; b++)
			if (is_user_alive(b) && is_user_bot(b) && get_user_team(b) == t && g_UtUntil[b] > get_gametime())
				return 1.0
		new b = to && get_user_team(to) == t ? to : talker_mate(id)
		// (once per line: the same ask heard twice in a breath isn't answered twice)
		if (b && is_user_connected(b) && get_gametime() - g_UtNoneAt[id] > 1.5)
		{
			g_UtNoneAt[id] = get_gametime()
			answer_soon(b, "r_util_none", id, true, extra)
		}
		return 1.0
	}
	trace_bot(bot)
	if (!found)
	{
		answer(bot, "r_req_where", id, true, extra)
		ask_wait(id, ASK_WHERE)
		return 1.5
	}
	new sec[24]
	new res = req_decide(bot, id, I_UTIL, to != 0, sec, charsmax(sec))
	if (res != REQ_YES && !(res == REQ_BUSY && obey_always()))
	{
		if (sec[0])
			answer_soon(bot, sec, id, true, extra)
		trace_add(g_TrDecision, charsmax(g_TrDecision), "no")
		return 1.5
	}
	copy(g_CtxSite, charsmax(g_CtxSite), label)
	answer_soon(bot, g_Freeze ? "r_req_after" : kind == 1 ? "r_util_flash" : kind == 2 ? "r_util_smoke" : "r_util_he", id, true, extra)
	g_CtxSite[0] = 0
	util_start(bot, id, kind, at)
	g_Owe[bot][id] = true
	trace_add(g_TrDecision, charsmax(g_TrDecision), "throw")
	return 2.0
}

util_start(bot, human, kind, const Float:at[3])
{
	new Float:now = get_gametime()
	g_UtKind[bot] = kind
	g_UtFor[bot] = human
	g_UtAt[bot] = at
	g_UtUntil[bot] = now + 40.0
	g_UtThrow[bot] = now + (kind == 1 ? 0.9 : 0.4)
	g_UtMove[bot] = now + (g_ReqAct[bot] == I_FOLLOW ? 10.0 : 0.0)
	g_UtHad[bot] = cs_get_user_bpammo(bot, UTIL_CSW[kind])
	g_UtMoved[bot] = false
	g_UtReady[bot] = false
	g_UtTries[bot] = 0
	g_UtRound[bot] = g_Round
	remove_task(TASK_UTIL + bot)
	set_task(0.3, "task_util", TASK_UTIL + bot, _, _, "b")
}

// How far from a point a grenade it throws now would go off, the best pitch for it in `pitch` (the
// game's own throw: the arc flies at half gravity, 1.5 s to the bang)
Float:util_plan(bot, kind, const Float:at[3], &Float:pitch)
{
	new Float:o[3], Float:ofs[3], Float:best = 99999.0
	pev(bot, pev_origin, o)
	pev(bot, pev_view_ofs, ofs)
	o[2] += ofs[2]
	new Float:yaw = floatatan2(at[1] - o[1], at[0] - o[0], degrees)
	new tr = create_tr2(), Float:f
	for (new Float:a = -70.0; a <= 45.0; a += 5.0)
	{
		new Float:thr = a < 0.0 ? -10.0 + a * (80.0 / 90.0) : -10.0 + a * (100.0 / 90.0)
		new Float:vel = floatmin((90.0 - thr) * 6.0, 750.0)
		new Float:p[3], Float:q[3], Float:v[3]
		v[0] = floatcos(thr, degrees) * floatcos(yaw, degrees) * vel
		v[1] = floatcos(thr, degrees) * floatsin(yaw, degrees) * vel
		v[2] = -floatsin(thr, degrees) * vel
		p = o
		for (new Float:s = 0.0; s < (kind == 2 ? 2.5 : 1.5); s += 0.1)
		{
			v[2] -= 40.0
			for (new i = 0; i < 3; i++)
				q[i] = p[i] + v[i] * 0.1
			engfunc(EngFunc_TraceLine, p, q, IGNORE_MONSTERS, bot, tr)
			get_tr2(tr, TR_flFraction, f)
			if (f < 1.0)
			{
				// (off a wall it drops about there; on the floor it stays)
				get_tr2(tr, TR_vecEndPos, p)
				break
			}
			p = q
		}
		new Float:d = get_distance_f(p, at)
		// (where it goes off can be seen from: not the other side of a wall)
		if (d < best && d < 600.0)
		{
			new Float:e[3]
			e = at
			e[2] += 40.0
			p[2] += 8.0
			engfunc(EngFunc_TraceLine, p, e, IGNORE_MONSTERS, bot, tr)
			get_tr2(tr, TR_flFraction, f)
			if (f < 0.95)
				d += 250.0
		}
		if (d < best)
		{
			best = d
			pitch = a
		}
	}
	free_tr2(tr)
	return best
}

// The grenade thrown, the game's own way (the weapon's release, from where it looks); the brain's own
// throw swaps to another weapon before it leaves the hand, most times
bool:util_throw(bot, kind, Float:pitch, Float:yaw)
{
	static const CLS[][] = { "", "weapon_flashbang", "weapon_smokegrenade", "weapon_hegrenade" }
	if (!is_user_alive(bot) || !user_has_weapon(bot, UTIL_CSW[kind]))
		return false
	engclient_cmd(bot, CLS[kind])
	new e = -1
	while ((e = engfunc(EngFunc_FindEntityByString, e, "classname", CLS[kind])) > 0)
		if (pev(e, pev_owner) == bot)
			break
	// (in its hands: get_user_weapon only knows a frame later)
	if (e <= 0 || get_ent_data_entity(bot, "CBasePlayer", "m_pActiveItem") != e)
		return false
	new had = cs_get_user_bpammo(bot, UTIL_CSW[kind])
	new Float:ang[3], Float:now = get_gametime()
	ang[0] = pitch
	ang[1] = yaw
	set_pev(bot, pev_v_angle, ang)
	set_pev(bot, pev_punchangle, Float:{ 0.0, 0.0, 0.0 })
	set_ent_data_float(e, "CBaseEntity", "m_flStartThrow", now - 1.0)
	set_ent_data_float(e, "CBaseEntity", "m_flReleaseThrow", now)
	set_ent_data_float(e, "CBasePlayerWeapon", "m_flTimeWeaponIdle", 0.0)
	ExecuteHamB(Ham_Weapon_WeaponIdle, e)
	return cs_get_user_bpammo(bot, UTIL_CSW[kind]) < had || !user_has_weapon(bot, UTIL_CSW[kind])
}

// Good enough: it lands by the place; after a while, about there has to do
bool:util_in_range(Float:miss, Float:left)
{
	return miss < 250.0 || (miss < 450.0 && left < 15.0)
}

public task_util(tid)
{
	new bot = tid - TASK_UTIL
	new Float:now = get_gametime()
	new kind = g_UtKind[bot]
	new bool:done = !is_user_alive(bot) || now > g_UtUntil[bot] || g_UtRound[bot] != g_Round || g_RoundOver || !kind
	if (!done && g_Freeze)
	{
		g_UtUntil[bot] = now + 40.0
		return
	}
	if (!done && (!user_has_weapon(bot, UTIL_CSW[kind]) || cs_get_user_bpammo(bot, UTIL_CSW[kind]) < g_UtHad[bot] || g_UtTries[bot] > 5))
		done = true
	if (done)
	{
		remove_task(tid)
		new Float:until = g_UtUntil[bot]
		g_UtUntil[bot] = 0.0
		// dead on the way: the next one does it
		new asker = g_UtFor[bot]
		// (or its grenade went some other way: the brain threw it on its own)
		if (kind && !g_UtTries[bot] && now <= until && g_UtRound[bot] == g_Round && !g_RoundOver && is_user_connected(asker))
		{
			new next = util_thrower(asker, kind, g_UtAt[bot], bot)
			if (get_pcvar_num(g_pAskTest) >= 2)
				server_print("[bc] util bot=%d %s, next=%d", bot, is_user_alive(bot) ? "has none now" : "dead", next)
			if (next)
				util_start(next, asker, kind, g_UtAt[bot])
			return
		}
		if (get_pcvar_num(g_pAskTest) >= 2)
			server_print("[bc] util bot=%d kind=%d %s (alive %d, has %d, tries %d, %.0f s left)", bot, kind, g_UtTries[bot] && cs_get_user_bpammo(bot, UTIL_CSW[kind]) < g_UtHad[bot] ? "thrown" : "not thrown",
				is_user_alive(bot), user_has_weapon(bot, UTIL_CSW[kind]), g_UtTries[bot], until - now)
		// back to what it was on
		if (g_UtMoved[bot] && is_user_alive(bot) && g_Fork)
		{
			new it = g_ReqAct[bot], human = g_ReqFor[bot]
			if ((it == I_FOLLOW || it == I_GOTO || it == I_HOLD) && order_lasts(bot) && human >= 1 && human <= MaxClients && is_user_connected(human))
				req_do(bot, human, it, g_ReqArg[bot])
			else
				server_cmd("ls_bot %d release bc", bot)
		}
		return
	}
	new Float:o[3]
	pev(bot, pev_origin, o)
	new Float:pitch, Float:miss = get_distance_f(o, g_UtAt[bot]) < 1300.0 ? util_plan(bot, kind, g_UtAt[bot], pitch) : 99999.0
	if (util_in_range(miss, g_UtUntil[bot] - now))
	{
		if (now < g_UtThrow[bot])
			return
		// (turned to it first, stood still)
		new Float:yaw = floatatan2(g_UtAt[bot][1] - o[1], g_UtAt[bot][0] - o[0], degrees)
		if (!g_UtReady[bot])
		{
			g_UtReady[bot] = true
			g_UtThrow[bot] = now + 0.6
			look_hold(bot, g_UtAt[bot][0], g_UtAt[bot][1], o[2] + 17.0 - floattan(pitch, degrees) * get_distance_f(o, g_UtAt[bot]), 1.0)
			return
		}
		g_UtReady[bot] = false
		g_UtThrow[bot] = now + 0.6
		g_UtTries[bot]++
		new bool:went = util_throw(bot, kind, pitch, yaw)
		if (get_pcvar_num(g_pAskTest) >= 2)
			server_print("[bc] util bot=%d %s, %.0f away, lands %.0f off, pitch %.0f, try %d", bot, went ? "throws" : "didn't", get_distance_f(o, g_UtAt[bot]), miss, pitch, g_UtTries[bot])
	}
	else if (now >= g_UtMove[bot] && !bot_target(bot))
	{
		g_UtMove[bot] = now + 5.0
		g_UtMoved[bot] = true
		server_cmd("ls_bot %d goto %.0f %.0f %.0f 0 0 bc", bot, g_UtAt[bot][0], g_UtAt[bot][1], g_UtAt[bot][2])
	}
}

// "buy flashes", "everybody get a grenade", "buy a flash next time": now if it can, else the next time it
// can (three rounds); the dead remember it too

nade_want(bot, bits)
{
	g_NadeWant[bot] |= bits
	g_NadeRound[bot] = g_Round + 3
	g_NadeFor[bot] = 0
}

bool:nade_can_buy(bot)
{
	return is_user_alive(bot) && cs_get_user_buyzone(bot) && g_BuyMode && (g_Freeze || get_gametime() - g_RoundLiveAt < get_cvar_float("mp_buytime") * 60.0)
}

Float:buynade_heard(id, to, bits, Float:extra)
{
	new t = get_user_team(id)
	if (teams_off() || (t != 1 && t != 2) || g_SteeredMode || !puppets_ok() || !g_BuyMode)
		return -1.0
	new said, took, Float:at[3], label[32], kind
	for (kind = 1; kind < 3 && !(bits & (1 << (kind - 1))); kind++) {}
	// (with no place said: straight ahead of it)
	new spot = g_LineThrowArg & 15
	new bool:here = !g_LineThrow || spot == SPOT_THERE || !req_target(id, spot, g_LineThrowPlace, at, label, charsmax(label))
	for (new b = 1; b <= MaxClients; b++)
	{
		if (b == id || !is_user_connected(b) || !is_user_bot(b) || get_user_team(b) != t || (to && b != to))
			continue
		if (random_float(0.0, 1.0) >= obey_odds(to ? 0.9 : 0.7))
			continue
		took++
		nade_want(b, bits)
		if (g_LineThrow)
		{
			g_NadeFor[b] = id
			g_NadeKind[b] = kind
			g_NadeAt[b] = at
			g_NadeHere[b] = here
		}
		if (!said && can_answer(b, id))
		{
			said = b
			answer_soon(b, nade_can_buy(b) ? "r_nade_buy" : "r_nade_next", id, true, extra)
		}
	}
	trace_add(g_TrDecision, charsmax(g_TrDecision), fmt("nades %d took %d", bits, took))
	return 1.0
}

// (once a second, task_order_watch)
nade_tick(bot, Float:now)
{
	if (g_Round > g_NadeRound[bot])
	{
		g_NadeWant[bot] = 0
		return
	}
	if (!is_user_alive(bot))
		return
	static const ALIAS[][] = { "flash", "sgren", "hegren" }
	static const PRICE[] = { 200, 300, 300 }
	new bool:can = nade_can_buy(bot) && now >= g_NadeTry[bot]
	for (new k = 0; k < 3; k++)
	{
		if (!(g_NadeWant[bot] & (1 << k)))
			continue
		if (user_has_weapon(bot, UTIL_CSW[k + 1]))
			g_NadeWant[bot] &= ~(1 << k)
		else if (can && cs_get_user_money(bot) >= PRICE[k])
			server_cmd("ls_bot %d buy %s", bot, ALIAS[k])
	}
	if (can)
		g_NadeTry[bot] = now + 1.5
	new kind = g_NadeKind[bot]
	if (g_NadeFor[bot] && kind && !g_Freeze && user_has_weapon(bot, UTIL_CSW[kind]))
	{
		new Float:at[3]
		if (g_NadeHere[bot])
			ahead(bot, 700.0, 40.0, at)
		else
			at = g_NadeAt[bot]
		util_start(bot, g_NadeFor[bot], kind, at)
		g_NadeFor[bot] = 0
	}
}

// "got any grenades?": what it has
Float:nades_heard(id, to, Float:extra)
{
	new b = to ? to : talker_mate(id)
	if (!b || teams_off() || get_user_team(b) != get_user_team(id) || !can_answer(b, id))
		return to ? 1.0 : -1.0
	trace_bot(b)
	new text[64]
	if (is_user_alive(b))
	{
		new n = cs_get_user_bpammo(b, CSW_FLASHBANG)
		if (user_has_weapon(b, CSW_FLASHBANG) && n > 0)
			copy(text, charsmax(text), n > 1 ? "2 flashes" : "a flash")
		if (user_has_weapon(b, CSW_SMOKEGRENADE))
			add(text, charsmax(text), text[0] ? ", smoke" : "a smoke")
		if (user_has_weapon(b, CSW_HEGRENADE))
			add(text, charsmax(text), text[0] ? " and a nade" : "a nade")
	}
	if (text[0] && speak_lang(b, id) == 0)
		{
		queue(b, id, text, 1, true, extra + typing_time(text, 0.8, 1.6), "r_util_have", true)
		trace_add(g_TrReply, charsmax(g_TrReply), text)
	}
	else
		answer_soon(b, text[0] ? "r_whohas_me" : "r_util_none", id, true, extra)
	g_AskBot[id] = b
	g_AskAt[id] = get_gametime()
	return 1.5
}

// The small ones, done on the spot
// Stands still, eyes on a point
look_hold(bot, Float:x, Float:y, Float:z, Float:secs)
{
	server_cmd("ls_bot %d freeze %.1f", bot, secs)
	server_cmd("ls_bot %d lookat %.0f %.0f %.0f %.1f", bot, x, y, z, secs)
	if (brain_cvar("bot_ls_exact_aim"))
		server_cmd("ls_bot %d aimat %.0f %.0f %.0f %.1f", bot, x, y, z, secs)
}

// Its gun in its hands (running about with the knife out, as bots do)
gun_out(bot)
{
	new gun = primary_csw(bot), name[24]
	if (!gun)
		gun = pistol_csw(bot)
	if (!gun || get_user_weapon(bot) == gun)
		return
	get_weaponname(gun, name, charsmax(name))
	engclient_cmd(bot, name)
}

new g_GunOut[33]

public task_gun_out(tid)
{
	new bot = tid - TASK_GUNOUT
	if (!is_user_alive(bot) || --g_GunOut[bot] < 0)
	{
		remove_task(tid)
		return
	}
	gun_out(bot)
	// (a moment for the gun and the turn; then a pistol a press at a time, the rest held down)
	if (g_GunOut[bot] <= 8)
		server_cmd("ls_bot %d fire %s", bot, get_user_weapon(bot) == pistol_csw(bot) ? "0.12" : "0.4")
}

pistol_csw(bot)
{
	static const PISTOLS[] = { CSW_GLOCK18, CSW_USP, CSW_P228, CSW_DEAGLE, CSW_FIVESEVEN, CSW_ELITE }
	for (new i = 0; i < sizeof PISTOLS; i++)
		if (user_has_weapon(bot, PISTOLS[i]))
			return PISTOLS[i]
	return 0
}

new g_TossTry[33], g_TossGun[33]

do_it(bot, human, what)
{
	new Float:me[3], Float:p[3]
	pev(bot, pev_origin, me)
	ahead(bot, 120.0, 0.0, p)
	switch (what)
	{
		// (stood still, the aim set outright - bot_ls_exact_aim: the brain levels any other look up at nothing)
		case DO_SKY:
		{
			look_hold(bot, p[0], p[1], me[2] + 900.0, 4.5)
			gun_out(bot)
			// (kept in its hands - the brain goes back to its knife when nothing's going on - and fired)
			g_GunOut[bot] = 10
			remove_task(TASK_GUNOUT + bot)
			set_task(0.35, "task_gun_out", TASK_GUNOUT + bot, _, _, "b")
		}
		case DO_UP: look_hold(bot, p[0], p[1], me[2] + 900.0, 4.0)
		case DO_DOWN: look_hold(bot, p[0], p[1], me[2] - 300.0, 4.0)
		case DO_TOSS:
		{
			// at whoever asked, a little up, so they see it fly
			if (human >= 1 && human <= MaxClients && is_user_alive(human))
			{
				pev(human, pev_origin, p)
				look_hold(bot, p[0], p[1], p[2] + 17.0 + 0.5 * entity_dist(bot, human), 2.0)
			}
			else
				look_hold(bot, p[0], p[1], me[2] + 80.0, 2.0)
			server_cmd("ls_bot %d nopickup 6", bot)
			g_TossTry[bot] = 0
			g_TossGun[bot] = primary_csw(bot)
			remove_task(TASK_ACT + bot)
			set_task(0.8, "task_toss", TASK_ACT + bot)
		}
		case DO_SPIN:
		{
			g_CrazyKind[bot] = 31
			crazy_steps(bot)
		}
		case DO_KNIFE: server_cmd("ls_bot %d knifeonly 12", bot)
		case DO_CEASE: server_cmd("ls_bot %d fire 0", bot)
		case DO_RELOAD:
		{
			new gun = get_pdata_cbase(bot, 373, 5)
			if (gun > 0)
				ExecuteHamB(Ham_Weapon_Reload, gun)
		}
	}
}

// The gun in its hands dropped (a pistol when that's all it has), and again if it didn't go
public task_toss(tid)
{
	new bot = tid - TASK_ACT
	if (!is_user_alive(bot))
		return
	new gun = g_TossGun[bot], name[24]
	if (gun && !user_has_weapon(bot, gun))
		return
	if (!gun)
		g_TossGun[bot] = gun = pistol_csw(bot)
	if (!gun)
		return
	get_weaponname(gun, name, charsmax(name))
	engclient_cmd(bot, name)
	engclient_cmd(bot, "drop", name)
	if (++g_TossTry[bot] < 4)
		set_task(0.4, "task_toss", tid)
}

// What one of the other side was seen carrying (by a bot of team t): an awp, a rifle or smg,
// or a pistol only
saw_guns(t, e)
{
	if (g_SawGunsRound[t] != g_Round)
	{
		g_SawGunsRound[t] = g_Round
		g_SawGuns[t] = 0
	}
	if (user_has_weapon(e, CSW_AWP))
	{
		g_SawGuns[t] |= 1
		return
	}
	static const PRIMARY[] = { CSW_AK47, CSW_M4A1, CSW_AUG, CSW_SG552, CSW_FAMAS, CSW_GALIL, CSW_MP5NAVY, CSW_P90, CSW_UMP45,
		CSW_MAC10, CSW_TMP, CSW_M3, CSW_XM1014, CSW_M249, CSW_SCOUT, CSW_G3SG1, CSW_SG550 }
	for (new i = 0; i < sizeof PRIMARY; i++)
		if (user_has_weapon(e, PRIMARY[i]))
		{
			g_SawGuns[t] |= 2
			return
		}
	g_SawGuns[t] |= 4
}

// "what do they have", "are they eco": what the team saw them with this round (an awp, rifles,
// pistols only), or that nobody's seen them yet
Float:theirs_heard(id, to, Float:extra)
{
	new t = get_user_team(id)
	if (teams_off() || (t != 1 && t != 2))
		return -1.0
	new g = g_SawGunsRound[t] == g_Round ? g_SawGuns[t] : 0
	new bot = to && is_user_connected(to) && get_user_team(to) == t && can_answer(to, id) && !g_WasBusy[to] ? to : pick_mate(id, I_SEEN, 0)
	if (!bot)
		return 0.0
	trace_bot(bot)
	if (random_float(0.0, 1.0) > (to ? 0.92 : 0.8))
		return 0.0
	answer(bot, (g & 1) ? "r_theirs_awp" : (g & 2) ? "r_theirs_rifles" : (g & 4) ? "r_theirs_eco" : "r_theirs_unknown", id, true, extra)
	trace_add(g_TrDecision, charsmax(g_TrDecision), "theirs")
	return 2.0
}

// What one part of a line asks ("money?", "cover me", "go b"), I_NONE if nothing this handles
// Something seen or asked about, not asked for ("i saw something crazy", "why do you do stupid stuff")
bool:about_past(const c[])
{
	static const PAST[][] = { "saw", "seen", "was", "were", "did", "happened", "thats", "that is", "what", "why", "who", "how", "when", "i do", "i just", "they", "he" }
	return any_in(c, PAST, sizeof PAST)
}

// "Do something crazy", however it's put: "do some crazy shit", "be a bit silly", "pull off a cool
// trick", "go nuts", "surprise me"
bool:crazy_asked(const c[])
{
	if (about_past(c))
		return false
	static const SAID[][] = { "go nuts", "go wild", "go ham", "go mental", "go bananas", "go berserk", "go insane", "go apeshit", "go off the rails",
		"get crazy", "get wild", "get silly", "lose your mind", "lose it", "freak out", "wild out", "surprise me", "surprise us", "impress me", "impress us",
		"amaze me", "entertain me", "entertain us", "make me laugh", "make us laugh", "do a trick", "do a stunt", "do a flip", "do a backflip",
		"do a barrel roll", "do tricks", "do stunts", "show me a trick", "show us a trick", "show me what you got", "show us what you got",
		"mess around", "goof around", "goof off", "act a fool", "do your thing crazy", "yolo it" }
	if (any_in(c, SAID, sizeof SAID))
		return true
	static const VERB[][] = { "do", "try", "pull", "pull off", "be", "act", "show me", "show us", "make" }
	static const ADJ[][] = { "crazy", "stupid", "cool", "funny", "dumb", "insane", "wild", "silly", "weird", "random", "epic", "nuts", "goofy", "sick",
		"awesome", "hilarious", "ridiculous", "fun", "interesting", "entertaining", "unexpected", "mental", "bonkers", "reckless", "badass", "wacky", "idiotic" }
	if (!any_in(c, VERB, sizeof VERB) || !any_in(c, ADJ, sizeof ADJ))
		return false
	// ("be crazy", "act stupid": no more to it)
	if ((lead_word(c, "act") || lead_word(c, "be")) && count_words(c) <= 4 && !word_in(c, "cool") && !word_in(c, "fun") && !word_in(c, "dumb") && !word_in(c, "stupid"))
		return true
	static const WHAT[][] = { "something", "somethin", "anything", "stuff", "shit", "thing", "things", "stunt", "stunts", "trick", "tricks", "move", "moves" }
	return any_in(c, WHAT, sizeof WHAT)
}

bool:has_digit(const c[])
{
	for (new i = 0; c[i]; i++)
		if (isdigit(c[i]))
			return true
	return false
}

// Which grenade a clause is about: 1 flash, 2 smoke, 3 HE (0 none)
nade_word(const c[])
{
	static const F[][] = { "blind", "flash", "flashes", "flashbang", "flashbangs", "flash bang", "flash bangs", "flashing" }
	static const SM[][] = { "smoke", "smokes", "smoke grenade", "smoke grenades" }
	static const H[][] = { "nade", "nades", "grenade", "grenades", "frag", "he nade", "hegrenade" }
	return any_in(c, F, sizeof F) ? 1 : any_in(c, SM, sizeof SM) ? 2 : any_in(c, H, sizeof H) ? 3 : 0
}

// Talk, not an order: their own plans ("im heading to b", "id rather not"), a thing or a story ("that
// spray made me...", "what a hero", "rushing b worked so well"), something that isn't so ("they are not all b")
bool:only_talk(const c[])
{
	static const MINE[][] = { "im heading", "im going", "im rotating", "im gonna", "im coming", "im pushing", "im a", "im an", "im the", "im just", "im not", "ill plant", "ill take that", "ill do", "ill be", "ill hold", "ill go", "id rather", "i would rather", "id love", "i almost",
		"i just", "i was", "i used", "i had", "i once", "i think i", "i might", "i love", "i hate", "i like", "i guess", "i always", "i never", "i dont", "ive been", "i saw", "my spray", "my flash was", "my smoke was", "made me" }
	if (any_in(c, MINE, sizeof MINE) && !word_in(c, "i dont care") && !word_in(c, "go alone") && !word_in(c, "with me") && !word_in(c, "i just need") && !word_in(c, "i just want"))
		return true
	static const STORY[][] = { "there we go", "here we go", "doesnt help", "want to talk", "no hit", "because", "worked", "been", "hilarious", "dirty", "was clean", "without me", "irl", "in real life", "what a", "used to", "would have", "should have been", "could have", "last time", "reminds me", "so funny", "conclusions",
		"on the call", "illegal", "lmao remember", "back in", "champion", "guy irl", "rather not", "not all", "are not", "is not", "your spray on", "the spray on", "this spray", "that spray", "nice one", "that plant", "nice plant", "nice spray" }
	if (any_in(c, STORY, sizeof STORY))
		return true
	// ("was that your smoke", "did you guys do a conga")
	// about somebody else, or what somebody said: told, not ordered ("he told me to go b", "my brother keeps
	// saying come home", "why did you follow me"). What's about an enemy here is a callout or who to go for
	static const SAID[][] = { "told me", "told you", "told him", "told her", "told them", "tells me", "telling me", "asked me", "said to", "he said", "she said", "they said", "says to", "i said to", "keeps saying", "tried to", "wanted to", "had to", "going to be", "kept" }
	if (any_in(c, SAID, sizeof SAID) && !word_in(c, "simon says"))
		return true
	static const WHOSE[][] = { "my brother", "my sister", "my mom", "my dad", "my wife", "my girlfriend", "my boyfriend", "my friend", "my buddy", "my boss", "my dog", "my cat", "my kid", "my son", "my daughter", "my roommate", "she", "shes" }
	if (any_in(c, WHOSE, sizeof WHOSE) || (lead_word(c, "why") && !word_in(c, "why dont")))
		return true
	static const ASKED[][] = { "was", "were", "did", "does", "had", "has", "isnt", "wasnt", "didnt" }
	new first[16]
	copyc(first, charsmax(first), c, ' ')
	for (new i = 0; i < sizeof ASKED; i++)
		if (equal(first, ASKED[i]))
			return !word_in(c, "they") && !word_in(c, "bomb")
	return false
}

// Fillers and politeness off the front and back, articles out: "alright guys i need you to throw your
// gun please" is "throw gun". How an order is wrapped never decides whether it counts
order_plain(const c[], out[], len)
{
	static const LEAD[][] = { "alright", "all right", "ok", "now", "so", "yeah", "yes", "yo", "hey", "hi", "well", "oh", "and", "but", "then", "fine", "right",
		"guys", "you guys", "everybody", "everyone", "all of you", "you all", "team", "boys", "someone", "somebody", "anyone", "anybody", "one of you",
		"come on", "cmon", "common", "please", "can", "could", "will", "would", "can you", "could you", "i need", "i want", "i need you", "i want you", "i need you to",
		"we need to", "we need", "we should", "we have to", "lets", "let us", "you", "you need to", "you have to", "you should", "you got to", "you gotta", "you better", "you can",
		"to", "go ahead", "try", "try to", "just", "maybe", "how about", "dude", "bro", "man", "immediately", "quickly", "quick", "hurry",
		"somebody better", "someone better", "you probably", "probably", "can we", "could we", "why dont we", "why dont you", "how about we", "how about you", "i think we should", "i think you should",
		"want to", "do you want to", "would you", "would you mind", "mind", "id like you to", "i would like you to", "go ahead and", "make sure you", "make sure to", "make sure", "remember to", "dont forget to",
		"try and", "lets see you", "lets see some", "i want to see you", "i want to see some", "i want to see", "let me see you", "let me see", "start", "keep", "give me a", "give us a", "show me a", "show us a",
		"do a", "do some", "should", "nah", "no", "actually", "instead", "whoever is closest", "hello", "anyone want to", "real quick" }
	static const TAIL[][] = { "please", "now", "right now", "immediately", "already", "for me", "guys", "man", "bro", "dude", "ok", "everybody", "everyone", "quick", "quickly", "then", "will you", "would you", "or something", "real quick", "a bit", "a little", "for a sec", "for a second", "again", "instead", "this time", "this round", "people", "boys", "you guys", "will ya", "or what", "right here", "already man" }
	static const MID[][] = { "the", "an", "some", "your", "that", "this", "these", "those", "my", "our", "really", "just", "any" }
	copy(out, len, c)
	for (new i = 0; out[i]; i++)
		if (out[i] == '?' || out[i] == '!' || out[i] == '.' || out[i] == ':' || out[i] == '-')
			out[i] = ' '
	for (new guard = 0, bool:cut = true; cut && guard < 12; guard++)
	{
		cut = false
		trim(out)
		new l = strlen(out)
		for (new i = 0; i < sizeof LEAD && !cut; i++)
		{
			new k = strlen(LEAD[i])
			if (k < l && equal(out, LEAD[i], k) && out[k] == ' ')
			{
				copy(out, len, out[k + 1])
				cut = true
			}
		}
		for (new i = 0; i < sizeof TAIL && !cut; i++)
		{
			new k = strlen(TAIL[i])
			if (k + 1 < l && out[l - k - 1] == ' ' && equal(out[l - k], TAIL[i]))
			{
				out[l - k - 1] = 0
				cut = true
			}
		}
	}
	for (new i = 0; i < sizeof MID; i++)
		replace_word(out, len, MID[i], "")
	while (replace_string(out, len, "  ", " ")) {}
	// ("a" as an article, not the site: something comes after it)
	replace_string(out, len, " a ", " ")
	trim(out)
}

// A word is this one, in any form: gun, guns; shoot, shooting
bool:word_like(const w[], const key[])
{
	new k = strlen(key)
	if (!equal(w, key, k))
		return false
	return !w[k] || equal(w[k], "s") || equal(w[k], "es") || equal(w[k], "ing") || (w[k] == key[k - 1] && equal(w[k + 1], "ing"))
}

// One of a comma list's words is in the first `first` words of a clause (0: anywhere)
bool:list_in(const c[], const list[], first)
{
	new keys[16][16]
	new n = explode_string(list, ",", keys, sizeof keys, charsmax(keys[]))
	new word[24]
	for (new i = 0, w = 0; c[i] && (!first || w < first); w++)
	{
		while (c[i] && !isalnum(c[i]))
			i++
		new k
		while (c[i] && isalnum(c[i]))
		{
			if (k < 23)
				word[k++] = c[i]
			i++
		}
		word[k] = 0
		if (!k)
			break
		for (new j = 0; j < n; j++)
			if (word_like(word, keys[j]))
				return true
	}
	return false
}

// What it does | to what (empty: nothing more needed) | not with these; and the order it is. The verb
// leads; the object is anywhere after it. Read after the phrases, on what order_plain leaves
new const LOOSE[][][] =
{
	{ "shoot,fire,spray,blast", "sky,air,ceiling,up,upward,heaven", "each" },
	{ "look,aim,stare", "up,sky,ceiling,upward", "at me" },
	{ "look,aim,stare", "down,ground,floor,feet", "" },
	{ "throw,toss,drop,chuck,yeet,launch,ditch,dump,hurl,lose", "gun,weapon,rifle,pistol,awp,ak,m4", "me" },
	{ "spin,twirl,pirouette", "", "" },
	{ "turn", "around", "" },
	{ "rush,run,charge,go,attack,push,sprint,storm", "knife,knive,knifes", "me" },
	{ "take,pull,get,use,switch,bring,hold,equip,knife,whip", "knife,knive", "fight" },
	{ "stop,cease,quit,hold", "shoot,fire,firing,spraying", "" },
	{ "reload", "", "" },
	{ "knive,knife", "out", "" },
	{ "follow,trail,tail,shadow,accompany,escort,join", "me,us,behind,", "" },
	{ "cover,guard,protect,support", "me,us,back", "while" },
	{ "stay,stick,come,walk,move,roll,run,hang,go,tag", "with,behind,along,close", "" },
	{ "come,get,run,walk,move,return,back,bring,meet,rally,gather,hurry", "here,me,closer", "away" },
	{ "stay,wait,stand,hold,stop,freeze,remain,hang,chill,camp,post,sit,park,keep,lock", "here,there,still,put,position,spot,place,down", "with" },
	{ "freeze,halt", "", "" },
	{ "form,make,start,do,get", "conga,single", "" },
	{ "form,make,get,stand,line,queue", "line,up,row", "down" },
	{ "circle,orbit,surround", "me,around,us", "" },
	{ "dance,boogie,twerk,groove", "", "" },
	{ "jump,hop,leap,bounce", "", "out" },
	{ "crouch,duck,squat,teabag", "", "" },
	{ "bow,kneel,worship,salute", "", "" },
	{ "look,face,stare,watch", "me", "" },
	{ "wave,greet", "", "" },
	{ "boost,lift", "me", "" },
	{ "duel,fight,knife", "me", "" },
	{ "race", "me", "" },
	{ "give,hand,pass,drop,throw,toss", "bomb,c4", "" },
	{ "plant,arm", "bomb,c4,it", "" },
	{ "spray,paint,draw", "logo,wall,here,there,tag", "down" },
	{ "hide", "seek", "" }
}
new const LOOSE_IT[] = { I_DOIT, I_DOIT, I_DOIT, I_DOIT, I_DOIT, I_DOIT, I_CRAZY, I_DOIT, I_DOIT, I_DOIT, I_DOIT, I_FOLLOW, I_FOLLOW, I_FOLLOW, I_COME, I_HOLD, I_HOLD,
	I_CONGA, I_LINEUP, I_CIRCLE, I_DANCE, I_JUMP, I_CROUCH, I_BOW, I_LOOK, I_SAYHI, I_BOOST, I_DUEL, I_RACE, I_GIVEBOMB, I_PLANT, I_SPRAY, I_HIDESEEK }
new const LOOSE_ARG[] = { DO_SKY, DO_UP, DO_DOWN, DO_TOSS, DO_SPIN, DO_SPIN, CRAZY_KNIFE, DO_KNIFE, DO_CEASE, DO_RELOAD, DO_KNIFE, 0, 0, 0, 0, 0, 0,
	0, 0, 0, 0, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0 }
// (the first ten: read before the phrases, which would take "shoot at the sky" for where they aim)
#define LOOSE_FIRST 11

bool:ing_first(const c[])
{
	new l
	while (isalpha(c[l]))
		l++
	return l > 5 && equal(c[l - 3], "ing", 3)
}

loose_intent(const plain[], &arg, bool:early)
{
	if (count_words(plain) > 9 || about_past(plain) || word_in(plain, "i") || word_in(plain, "im") || word_in(plain, "dont") || word_in(plain, "ill"))
		return I_NONE
	for (new r = early ? 0 : LOOSE_FIRST; r < (early ? LOOSE_FIRST : sizeof LOOSE); r++)
	{
		// ("dropping the bomb in mid" is what someone did)
		if (LOOSE[r][1][0] && ing_first(plain))
			continue
		if (!list_in(plain, LOOSE[r][0], 1) || (LOOSE[r][1][0] && !list_in(plain, LOOSE[r][1], 0)))
			continue
		if (LOOSE[r][2][0] && word_in(plain, LOOSE[r][2]))
			continue
		// (nothing more needed: then not much more said)
		if (!LOOSE[r][1][0] && count_words(plain) > 4)
			continue
		// ("knife out" needs its knife, "hold here" isn't it)
		if (LOOSE_IT[r] == I_DOIT && LOOSE_ARG[r] == DO_KNIFE && !word_in(plain, "knife") && !word_in(plain, "knives"))
			continue
		// ("drop your gun" while people buy: to them)
		if (LOOSE_IT[r] == I_DOIT && LOOSE_ARG[r] == DO_TOSS && word_in(plain, "drop") && !word_in(plain, "air") && (g_Freeze || get_gametime() - g_RoundLiveAt < 20.0))
			continue
		// ("drop your guns on the floor": the pile)
		if (LOOSE_IT[r] == I_DOIT && LOOSE_ARG[r] == DO_TOSS && (word_in(plain, "floor") || word_in(plain, "ground") || word_in(plain, "pile") || word_in(plain, "bomb")))
			continue
		arg = LOOSE_ARG[r]
		return LOOSE_IT[r]
	}
	return I_NONE
}

// ---- how much of a line an order explains ------------------------------------------------------
// The words orders are made of, and the ones that say nothing either way. A clause read as an order when
// most of what it says isn't in the order ("hold the remote", "nobody's gonna believe i hit that") isn't one

new const LEX_ORDER[][] = {
	"1 2 3 4 5 after again ahead aim air ak alive all alone along anchor angle armor around attack attention awp awps b back backup backwards bail bait barrel before behind bhop blind",
	"blocking bodyguard bodyguards bomb bombsite boogie boost bot bots bow box bring broke buy buying by c4 call camp camping carry carrying cash cat catwalk celebrate chat check chill",
	"chuck circle circles clear climb close clutch come coming conga contact control cool copy corner count cover covering craziness crazy crossfire crouch crouching dance dancing",
	"deagle default defuse defusing die dies disco do dont door doors down draw drop duck duel dumb eco enemies enemy enough entertain equip escort everybody everyone execute exit extra",
	"eye eyes face fake fall far fast faster fight file fire first five flank flanks flash flashbang flashes flashlight flashlights flip floor follow following force forget fork four",
	"frag frags free freeze front full funny gather get gimme give go goes going grab green grenade grenades ground group guard gun guns guys half hand hang head health hello helmet",
	"help here hi hide him hit hold holding hook hop hostage hostages hp hurry hurt imitate insane join jump jumping keep kevlar kill kills kit knife knives ladies last lead leader",
	"leave left lend let lift light lights line listen lit lob lock logo long look looking loud low lower lurk m4 many march mark meet mid middle mimic mind mine minute minutes mirror",
	"money moonwalk move moves moving mp5 mvp nade nades near need never next nobody noise now nuts nvm once one other out over pace paint park party pass past peek pick picks pile",
	"pistol pistols pit plan plant planted planting plants play playing point pop position post president protect pull push pushing put pyramid quick quickly quiet quietly race rally",
	"ramp rate ready red refrag regroup relax reload rest retake retreat rich rifle right ring roast room rotate roulette round row run running rush rushing safe salute save saving say",
	"scout seconds see seek seen shoot shooting short shot shotgun shut side signal silencer silent silly simon single sit site sites six sky slow slowly smg smoke smokes sneak solo",
	"something space spare spawn spin split spot spotted spray spread sprint squat stack stairs stand statue statues stay stick stop storm strat stunt stupid support surprise survive",
	"swap swarm swing switch tag take talk talking tbag teabag teach that them then there this three through throw throwing till time together toss tower trade trick try tunnel tunnels",
	"turn twerk two until up upper use vest vip wait waiting walk walking wall walls want watch watching wave way weapon weird what when where while wild window with word yet",
	"each other done spam human form spin circle orbit takes kongatime konga congaline armour defuser kits teammate base house market halt freeze cease" }
new const LEX_FILL[][] = {
	"a about alley already alright alrighty also am an and any anybody anyone apartments apps aps arch are as ass asses asshole assholes at back bad badly balcony banana barrels bastard",
	"bastards be better bit bitch bitches boss both boxes boys bridge bro buddy butt can car cave cmon coming common conn connector could courtyard cross crowding ct cunt dammit damn",
	"dawg die dies does dude dumbass else em even fam fellas for forget from fuck fucked fucking garage gift gonna goose got graveyard had haha hall hallway has have he heaven hell her",
	"hey hideandseek his homie how hut i idiot idiots if ill im in into is it its just kinda kitchen ladder lads lets library like little lobby location lol loser losers made make makes",
	"man market mate maybe me might more moron morons much my needs nevermind noob noobs of off oh ok okay on only onto or our own pal palace people pillar plat platform please pls plz",
	"poor position probably quad quickly quit radio real really retard retards right roll roof sec second secret sewers she shit shop should silo sir skin skins so some somebody someone",
	"soon sort spot squeaky stairwell still street sweetheart t team than thank thanks the their theres these they thing things think those to today too truck u uh um updown wheres whats whos guy us van",
	"vents very wanna wants was we well were which who why will would xbox y ya yall yard yeah yes yo you your youre yours yourself",
	"away along across against somewhere anywhere everywhere everything anything whatever whenever wherever anymore enough us straight round make sure show each beside under inside outside",
	"top bottom big whole entire actually basically instead almost ever myself possible immediately asap super job favor chance mind able good fine gotta lemme em till gonna wont yourselves",
	"ourselves themselves same another extra best most least many few lot lots bunch every once twice last first second third start starting begin keep keeps try trying remember noise scoot" }

new Trie:g_Lex
new bool:g_ExplThing                      // ... and whether it's to do with something that isn't an order's ("drop the act")
new g_ExplUsed, g_ExplAll                 // the last line read: meaningful words its orders explain, and all of them

lex_load()
{
	if (g_Lex)
		return
	g_Lex = TrieCreate()
	new word[24], rest[200]
	for (new i = 0; i < sizeof LEX_FILL; i++)
	{
		copy(rest, charsmax(rest), LEX_FILL[i])
		while (rest[0])
		{
			strtok2(rest, word, charsmax(word), rest, charsmax(rest), ' ', TRIM_FULL)
			TrieSetCell(g_Lex, word, 2)
		}
	}
	for (new i = 0; i < sizeof LEX_ORDER; i++)
	{
		copy(rest, charsmax(rest), LEX_ORDER[i])
		while (rest[0])
		{
			strtok2(rest, word, charsmax(word), rest, charsmax(rest), ' ', TRIM_FULL)
			TrieSetCell(g_Lex, word, 1)
		}
	}
}

// The meaningful words in a clause, and how many are an order's: its verbs and things, places, names
words_explained(const c[], &used, &total)
{
	lex_load()
	used = total = 0
	g_ExplThing = false
	new last[24], prev[24]
	new word[24], kind, parts[4][24], full[4]
	for (new i = 0; c[i]; )
	{
		while (c[i] && !isalnum(c[i]) && (c[i] & 0xFF) < 0x80)
			i++
		new k
		while (c[i] && (isalnum(c[i]) || c[i] == 39 || (c[i] & 0xFF) >= 0x80))
		{
			if (k < 23 && c[i] != 39)
				word[k++] = c[i]
			i++
		}
		word[k] = 0
		if (!k)
			break
		copy(prev, charsmax(prev), last)
		copy(last, charsmax(last), word)
		if (!TrieGetCell(g_Lex, word, kind))
			kind = 0
		// (shoots, jumped)
		if (!kind && k > 4 && word[k - 1] == 's')
		{
			word[k - 1] = 0
			if (!TrieGetCell(g_Lex, word, kind))
				kind = 0
			word[k - 1] = 's'
		}
		if (kind == 2)
			continue
		total++
		if (kind == 1 || isdigit(word[0]) || TrieKeyExists(g_PlaceAt, word) || TrieGetString(g_PlaceWord, word, full, charsmax(full)))
		{
			used++
			continue
		}
		new had = used
		for (new b = 1; b <= MaxClients && !g_NoNames; b++)
		{
			if (!is_user_connected(b))
				continue
			new n = name_parts(b, parts, 4), p
			for (p = 0; p < n; p++)
				if (strlen(parts[p]) >= 3 && !everyday_word(parts[p]) && (equal(parts[p], word) || (k >= 4 && one_off(word, parts[p]))))
					break
			if (p < n)
			{
				used++
				break
			}
		}
		static const OF[][] = { "the", "a", "an", "your", "my", "his", "some" }
		for (new o = 0; o < sizeof OF && had == used; o++)
			if (equal(prev, OF[o]))
				g_ExplThing = true
	}
}

// Said to do it to something no order's about
bool:strange_thing(const c[])
{
	new used, total
	words_explained(c, used, total)
	return g_ExplThing
}

// Every word of it
bool:all_order(const c[])
{
	new used, total
	words_explained(c, used, total)
	return used == total
}

// All of it, but one word in five or more
bool:all_but(const c[])
{
	new used, total
	words_explained(c, used, total)
	return total - used <= total / 5
}

// Enough of it: two thirds (half of a very short one)
bool:mostly_order(const c[], loose = 2)
{
	new used, total
	words_explained(c, used, total)
	if (!read_strict())
		return total < 2 || used * loose >= total
	return total < 2 || (total == 2 ? used >= 1 : used * 3 >= total * 2)
}

// For the order model (and anyone else): of the last line read, how many meaningful words its orders
// explain, of how many. All of them: nothing left to ask about
public api_explained(&used, &total)
{
	used = g_ExplUsed
	total = g_ExplAll
}

// Whether a clause is told rather than asked for, from how it starts (past the fillers): about somebody
// ("he rushes", "that guy holds"), about themself ("ill flash", "i was holding"), about what was or would
// be, a question that isn't asking for it ("should we go b?"), sarcasm. An order starts with its verb, who
// it's for, or what they need
bool:told_not_asked(const c[])
{
	if (phrase_is(c, "as you were") || word_in(c, "in trouble") || word_in(c, "past you") || word_in(c, "would be nice") || word_in(c, "would be great") || word_in(c, "would be good") || word_in(c, "ill take the bomb") || word_in(c, "ill carry the bomb") || word_in(c, "let me carry") || word_in(c, "can i have your"))
		return false
	// anywhere in it
	static const ANY[][] = { "should have been", "should have gone", "should have come", "should have held", "should have done", "could have", "would have", "shouldve", "couldve", "wouldve", "should of", "could of", "would of", "used to", "supposed to", "would be", "always", "usually", "every round",
		"every time", "he goes", "she goes", "they say", "says", "yelled", "types", "typed", "im like", "was like", "keeps", "refuse", "wont", "not going", "not gonna", "no way", "cant even", "want me to", "kidding", "the gun much", "that by", "on point", "come again", "rather", "i were", "twitter", "youtube",
		"genius", "some more", "one by one", "good girl", "good boy", "the phone", "brb", "dinner", "lol jk", "just kidding", "remember when", "last round", "last game", "last time", "yesterday" }
	if (any_in(c, ANY, sizeof ANY))
		return true
	// in the line it's part of
	static const LINE[][] = { "no way", "wait for it", "good girl", "good boy", "good dog", "genius", "brb", "dinner", "the phone", "he said", "she said", "they said", "yelled", "he goes", "he says", "she says", "like they say", "my mom", "my dad", "my wife", "my girlfriend", "my kid", "my kids" }
	if (any_in(g_ParseMsg, LINE, sizeof LINE))
		return true
	new lead[16]
	copyc(lead, charsmax(lead), g_ParseMsg, ' ')
	replace(lead, charsmax(lead), ",", "")
	if ((equal(lead, "sure") || equal(lead, "yeah") || equal(lead, "yep") || equal(lead, "wow") || equal(lead, "great") || equal(lead, "brilliant") || equal(lead, "oh")) && (word_in(g_ParseMsg, "again") || word_in(g_ParseMsg, "oh sure") || word_in(g_ParseMsg, "oh great") || word_in(g_ParseMsg, "oh yeah") || word_in(g_ParseMsg, "oh wow")))
		return true
	// "was", "were" and the like: how something is or was
	static const IS[][] = { "was", "were", "wasnt", "werent", "is so", "is the", "is a", "are so", "are the", "is always", "makes", "helps", "would" }
	new w[8][16], n, i
	while (c[i] && n < 8)
	{
		while (c[i] && !isalnum(c[i]))
			i++
		new k
		while (c[i] && (isalnum(c[i]) || c[i] == 39))
		{
			if (k < 15 && c[i] != 39)
				w[n][k++] = c[i]
			i++
		}
		w[n][k] = 0
		if (k)
			n++
	}
	static const SKIP[][] = { "ok", "okay", "oh", "so", "well", "alright", "yeah", "yes", "yo", "hey", "man", "dude", "bro", "like", "and", "then", "but", "now", "wait", "lol", "haha", "guys", "honestly", "seriously", "literally", "god", "damn", "um", "uh", "no", "nah", "because", "cause", "cuz" }
	new s
	for (new bool:go = true; go && s < n - 1; )
	{
		go = false
		for (new k = 0; k < sizeof SKIP; k++)
			if (equal(w[s], SKIP[k]))
			{
				go = true
				s++
				break
			}
	}
	if (s >= n)
		return false
	new second[16], third[16]
	if (s + 1 < n)
		copy(second, charsmax(second), w[s + 1])
	if (s + 2 < n)
		copy(third, charsmax(third), w[s + 2])
	// sarcasm ("oh great, ...", "yeah just rush mid again", "sure lets all die mid again")
	new bool:again = word_in(c, "again")
	if (equal(w[0], "oh") && (equal(w[1], "great") || equal(w[1], "sure") || equal(w[1], "nice") || equal(w[1], "wow") || equal(w[1], "good") || equal(w[1], "wonderful")))
		return true
	if (again && (equal(w[0], "yeah") || equal(w[0], "sure") || equal(w[0], "wow") || equal(w[0], "great")))
		return true
	// what somebody else does or is
	static const THEM[][] = { "he", "hes", "hed", "she", "they", "theyre", "theyll", "it", "its", "thats", "that", "this", "theres", "there", "his", "her", "their", "my", "some", "which", "whoever", "people", "every", "in", "at", "back", "when", "if", "since", "first", "im", "id", "ive", "ill", "youre", "youve", "youd",
		"should", "did", "didnt", "does", "doesnt", "do", "are", "arent", "is", "isnt", "was", "were", "has", "had", "am", "who", "whos", "what", "whats", "where", "wheres", "why", "how", "hows", "which", "love", "thanks", "thank", "gonna", "going", "trying", "lost", "whose", "let", "nobody", "noone", "none", "such", "an", "good", "bad", "insane", "sick", "great", "awesome", "terrible", "nice", "holds", "rushes", "goes", "comes", "sits", "waits", "camps", "jumps", "pushes", "best", "worst", "cool", "another", "amazing", "pretty", "clean", "sounds" }
	new bool:them
	for (new k = 0; k < sizeof THEM && !them; k++)
		them = bool:equal(w[s], THEM[k])
	if (them)
	{
		// (what asks for it all the same: "do you want to come", "how about b", "first go b", "do a dance", "at b hold", "good, go b")
		if (equal(w[s], "do") && !equal(second, "you") && !equal(second, "they") && !equal(second, "we") && !equal(second, "i"))
			return false
		if (equal(w[s], "do") && equal(second, "you") && (equal(third, "want") || equal(third, "wanna") || equal(third, "mind")))
			return false
		if ((equal(w[s], "how") || equal(w[s], "what")) && (equal(second, "about") || equal(second, "if")) && !equal(third, "they") && !equal(third, "he"))
			return false
		if (equal(w[s], "why") && equal(second, "dont"))
			return false
		if ((equal(w[s], "when") || equal(w[s], "if") || equal(w[s], "first") || equal(w[s], "back") || equal(w[s], "at") || equal(w[s], "in") || equal(w[s], "there")) && !word_in(c, "i would"))
			return any_in(c, IS, sizeof IS) || word_in(c, "he") || word_in(c, "goes") || (equal(w[s], "there") && equal(second, "is"))
		if (equal(w[s], "it") && equal(second, "can"))
			return false
		if (equal(w[s], "let") && (equal(third, "get") || equal(third, "have") || equal(third, "see") || equal(third, "borrow")))
			return false
		if (equal(w[s], "nobody") && (equal(second, "move") || equal(second, "shoot") || equal(second, "push") || equal(second, "peek") || equal(second, "plant")))
			return false
		if (equal(w[s], "youre") && (word_in(c, "with me") || word_in(c, "on me") || word_in(c, "way") || word_in(c, "blocking") || word_in(c, "free to go")))
			return false
		if (equal(w[s], "let") && equal(second, "us"))
			return false
		// ("im planting cover me", "ill go in, you flash": theirs, then an order; "im stuck come help")
		static const ASKS[][] = { "somebody", "someone", "cover me", "follow me", "come with me", "help me", "come help", "back me up", "you flash", "you smoke", "flash for me", "you go", "you hold", "need you", "you plant", "come here" }
		if ((equal(w[s], "im") || equal(w[s], "ill") || equal(w[s], "theyre") || equal(w[s], "theres") || equal(w[s], "hes")) && any_in(c, ASKS, sizeof ASKS) && !word_in(c, "to"))
			return false
		return true
	}
	if (word_in(c, "never") && !word_in(c, "never mind"))
		return true
	// what's being done ("throwing a flash", "anyone holding b")
	for (new v = s; v < n && v <= s + 1; v++)
	{
		new l = strlen(w[v])
		if (v > s && !equal(w[s], "anyone") && !equal(w[s], "anybody") && !equal(w[s], "someone") && !equal(w[s], "somebody") && !equal(w[s], "everyone") && !equal(w[s], "you") && !equal(w[s], "we") && !equal(w[s], "guys") && !equal(w[s], "still") && !equal(w[s], "just"))
			break
		if (l > 5 && equal(w[v][l - 3], "ing") && !equal(w[v], "nothing") && !equal(w[v], "something") && !equal(w[v], "anything") && !equal(w[v], "everything") && !equal(w[v], "spring") && !equal(w[v], "string"))
			return true
	}
	// themself: "i need", "i want you to", "i could use" ask; the rest tell
	if (equal(w[s], "i"))
		return !((equal(second, "think") && (equal(third, "we") || equal(third, "you"))) || equal(second, "say") || equal(second, "need") || (equal(second, "want") && (!equal(third, "to") || word_in(c, "want to see"))) || equal(second, "could") && equal(third, "use") || equal(second, "said") || equal(second, "wanna") && equal(third, "see"))
			|| (equal(second, "need") && equal(third, "to"))
	if (equal(w[s], "will") && (equal(second, "it") || equal(second, "he") || equal(second, "they") || equal(second, "i")))
		return true
	if (equal(w[s], "can") && ((equal(second, "i") && !equal(third, "get") && !equal(third, "have") && !equal(third, "borrow")) || equal(second, "he") || equal(second, "they")))
		return true
	if (equal(w[s], "would") && !equal(second, "you") && !equal(second, "someone") && !equal(second, "somebody") && !equal(second, "anyone"))
		return true
	// you, we, everyone and what they did
	static const ONES[][] = { "you", "u", "we", "everyone", "everybody", "someone", "somebody", "that", "the", "a", "one", "guy" }
	new bool:ones
	for (new k = 0; k < sizeof ONES && !ones; k++)
		ones = bool:equal(w[s], ONES[k])
	if (ones)
	{
		if (any_in(c, IS, sizeof IS))
			return true
		static const DID[][] = { "did", "didnt", "went", "came", "held", "had", "never", "cant", "couldnt", "got", "left", "ran", "threw", "lost", "won", "are", "arent", "were", "have", "missed", "always", "just", "shot", "died", "took", "gave", "saw", "knew" }
		for (new v = s + 1; v < n && v <= s + 2; v++)
		{
			new l = strlen(w[v])
			if (l > 4 && equal(w[v][l - 2], "ed") && !equal(w[v], "need") && !equal(w[v], "speed"))
				return true
			for (new k = 0; k < sizeof DID; k++)
				// ("you just hold here", "you have to go b" ask)
				if (equal(w[v], DID[k]) && !equal(w[v], "just") && !(equal(w[v], "have") && (equal(w[v - 1], "better") || equal(w[v - 1], "should") || (v + 1 < n && equal(w[v + 1], "to")))) && !(equal(w[v], "left") && v > s + 1) && !(equal(w[v], "got") && v + 1 < n && equal(w[v + 1], "to")))
					return true
		}
		// "a flash drive", "the awp is loud"
		if ((equal(w[s], "the") && !equal(second, "rest") && !equal(second, "other") && !equal(second, "others") && !equal(second, "bomb") && !equal(second, "bombs")) && (word_in(c, "is") || word_in(c, "are")))
			return true
	}
	// "mid is so dark", "jumping makes you", "bomb was right there"
	return any_in(c, IS, sizeof IS) && !equal(w[s], "can") && !equal(w[s], "could") && !equal(w[s], "would") && !equal(w[s], "will")
}

// An order to do something, which something told could be taken for (not a callout, a question, or what's
// about an enemy or the bomb)
bool:could_be_told(it, arg, const c[])
{
	if (it == I_ROAST || it == I_PRAISE || it == I_NADES)
		return lead_word(c, "im") || lead_word(c, "ill") || lead_word(c, "i") || lead_word(c, "whose")
	if (it < I_DROP || it == I_KYS || it == I_WHOHAS || it == I_INFO)
		return false
	if (it != I_PLAY)
		return true
	switch (arg)
	{
		case PL_KILL, PL_KNIFEHIM, PL_GETBOMB, PL_GUARDBOMB, PL_LEAVEBOMB: return lead_word(c, "im") || lead_word(c, "ill") || lead_word(c, "i")
		case PL_LEAVEHIM, PL_HURT, PL_STOPDEF, PL_CLUTCH, PL_TURN, PL_RATE, PL_SAY, PL_WAITFLASH, PL_WAITGO, PL_STRAT, PL_HOLDFIRE: return false
	}
	return true
}

// The words most often in talk: all of the clause has to be the order
bool:needs_all(it)
{
	return it == I_UTIL || it == I_COME || it == I_HOLD || it == I_DROP || it == I_FOLLOW || it == I_JUMP || it == I_SPRAY || it == I_RELEASE || it == I_SHOOT || it == I_PLAY || it == I_GOTO || it == I_DOIT || it == I_GIVEBOMB || it == I_PLANT
}

// Whether a word on its own is for the bots: nobody else is on their team, or they were just talking to one
bool:talking_to_bots(id)
{
	new Float:now = get_gametime()
	if ((g_ThreadBot[id] && now - g_ThreadAt[id] < 20.0) || (g_AskBot[id] && now - g_AskAt[id] < 20.0))
		return true
	for (new i = 1; i <= MaxClients; i++)
		if (i != id && is_user_connected(i) && !is_user_bot(i) && !is_user_hltv(i) && get_user_team(i) == get_user_team(id))
			return false
	return true
}

bool:read_strict()
{
	new f = get_pcvar_num(g_pStrict)
	return f >= 0 ? f > 0 : g_OrdersStrict
}

// Where the order starts in "im low cover me", "i got the bomb follow me", "theyre b go a": the verb, not
// one that's part of what they say ("im about to push"), and all of it from there an order (0: none)
order_after(const c[])
{
	static const LEADS[][] = { "i", "im", "ill", "ive", "theyre", "theres", "hes", "were", "its" }
	static const VERB[][] = { "follow", "come", "go", "rush", "flash", "smoke", "buy", "drop", "throw", "hold", "wait", "plant", "cover", "watch", "stay", "push", "help", "give", "stop", "get" }
	static const NOT[][] = { "to", "i", "ill", "im", "he", "she", "they", "we", "and", "gonna", "going", "have", "a", "the", "my", "your", "dont", "not", "cant", "will", "would", "could", "should", "always", "never", "just", "like", "goes", "said", "says", "first", "go", "was", "be", "that", "this", "his", "their", "no", "some", "of", "with", "wanna", "will", "did", "didnt", "lets", "let", "then", "ever", "gotta" }
	new lead[16], bool:ok
	copyc(lead, charsmax(lead), c, ' ')
	replace(lead, charsmax(lead), "'", "")
	for (new i = 0; i < sizeof LEADS; i++)
		if (equal(lead, LEADS[i]))
			ok = true
	if (!ok)
		return 0
	for (new i = 3; c[i]; i++)
	{
		if (c[i - 1] != ' ')
			continue
		new v
		for (v = 0; v < sizeof VERB; v++)
			if (equal(c[i], VERB[v], strlen(VERB[v])) && c[i + strlen(VERB[v])] == ' ')
				break
		if (v == sizeof VERB)
			continue
		new prev[24], s = i - 1
		while (s > 0 && c[s - 1] != ' ')
			s--
		copy(prev, min(i - 1 - s, charsmax(prev)), c[s])
		replace(prev, charsmax(prev), "'", "")
		for (new k = 0; k < sizeof NOT; k++)
			if (equal(prev, NOT[k]))
				return 0
		return all_order(c[i]) && count_words(c[i]) >= 2 ? i : 0
	}
	return 0
}

// A plan or a split, as the order it is
bool:plan_said(const c[], out[], len)
{
	static const WE[][] = { "we're ", "we re ", "we are " , "were " }
	static const GO[][] = { "going ", "hitting ", "taking ", "rushing ", "pushing ", "doing ", "heading to ", "attacking " }
	if (contain(c, "?") == -1 && !word_in(c, "not") && !word_in(c, "when") && !word_in(c, "to"))
		for (new i = 0; i < sizeof WE; i++)
			if (equal(c, WE[i], strlen(WE[i])))
				for (new k = 0; k < sizeof GO; k++)
					if (equal(c[strlen(WE[i])], GO[k], strlen(GO[k])))
					{
						formatex(out, len, "lets go %s", c[strlen(WE[i]) + strlen(GO[k])])
						return true
					}
	// ("take them b", "all five b", "you two take mid", "can we get one guy b", "gimme two on a")
	static const LEAD[][] = { "all five ", "all 5 ", "all four ", "take em ", "take them ", "you two take ", "you 2 take ", "can we get one guy on ", "can we get one guy ", "can we get one ", "can we get two on ", "can we get two ", "gimme two on ", "gimme one on ", "give me two on ", "give me one on ", "i need two on ", "i need one on ", "lets get two on " }
	static const AS[][] = { "everyone go ", "everyone go ", "everyone go ", "lets go ", "lets go ", "two of you go ", "two of you go ", "one of you go ", "one of you go ", "one of you go ", "two of you go ", "two of you go ", "two of you go ", "one of you go ", "two of you go ", "one of you go ", "two of you go ", "one of you go ", "two of you go " }
	for (new i = 0; i < sizeof LEAD; i++)
		if (equal(c, LEAD[i], strlen(LEAD[i])) && (equal(c[strlen(LEAD[i])], "a", 1) || equal(c[strlen(LEAD[i])], "b", 1) || equal(c[strlen(LEAD[i])], "mid", 3) || equal(c[strlen(LEAD[i])], "long", 4) || equal(c[strlen(LEAD[i])], "short", 5)) && count_words(c[strlen(LEAD[i])]) <= 2)
		{
			formatex(out, len, "%s%s", AS[i], c[strlen(LEAD[i])])
			return true
		}
	static const NUM[][] = { "one", "two", "three", "four", "1", "2", "3", "4" }
	new from = equal(c, "send ", 5) ? 5 : 0, to = contain(c, " to ")
	if (to < 0 || word_in(c, "they") || word_in(c, "down to"))
		return false
	for (new i = 0; i < sizeof NUM; i++)
	{
		new l = strlen(NUM[i])
		if (!equal(c[from], NUM[i], l) || c[from + l] != ' ')
			continue
		new mid[32]
		copy(mid, min(max(to - from - l, 0), charsmax(mid)), c[from + l])
		trim(mid)
		if (mid[0] && !equal(mid, "guys") && !equal(mid, "men") && !equal(mid, "man") && !equal(mid, "of you") && !equal(mid, "people") && !equal(mid, "bots"))
			return false
		formatex(out, len, "%s of you go %s", NUM[i], c[to + 4])
		return true
	}
	return false
}

// A clause as an order or a question, when it's mostly that. What's said in another language is put in
// English only where it's known, so it isn't measured
clause_intent(id, const c[], &arg, place[], plen)
{
	// ("why dont you follow me", "why dont we rush b")
	static const WHY[][] = { "why dont you ", "why dont we ", "why dont u ", "why don't you ", "why don't we " }
	if (!g_LineLang)
		for (new i = 0; i < sizeof WHY; i++)
			if (equal(c, WHY[i], strlen(WHY[i])))
			{
				new asked[128]
				formatex(asked, charsmax(asked), "%s%s", contain(WHY[i], " we ") != -1 ? "lets " : "", c[strlen(WHY[i])])
				return clause_intent(id, asked, arg, place, plen)
			}
	// ("were going b", "we are hitting a": all of them; "send two to a", "two guys to b": so many)
	new again[128]
	if (!g_LineLang && plan_said(c, again, charsmax(again)))
		return clause_intent(id, again, arg, place, plen)
	new it = clause_read(id, c, arg, place, plen)
	if (it && !g_LineLang && could_be_told(it, arg, c) && !read_strict() && told_not_asked(c))
	{
		new tail = order_after(c)
		if (tail > 0)
			return clause_intent(id, c[tail], arg, place, plen)
	}
	if (it && !g_LineLang && could_be_told(it, arg, c) && (told_not_asked(c) || (read_strict() ? needs_all(it) && !all_but(c) : strange_thing(c))))
	{
		arg = 0
		place[0] = 0
		return I_NONE
	}
	if (!it && !g_LineLang)
	{
		// a place, and nothing else that isn't an order's: there ("somebody needs to be mid")
		new probe[160], used, total
		formatex(probe, charsmax(probe), "go %s", c)
		words_explained(c, used, total)
		if (total && used == total && count_words(c) >= 3 && contain(c, "?") == -1 && !only_talk(c) && !told_not_asked(c) && !word_in(c, "they") && !word_in(c, "he") && !word_in(c, "dont") && !word_in(c, "not") && !word_in(c, "im")
			&& !word_in(c, "i") && !word_in(c, "me") && !word_in(c, "enemy") && !has_digit(c) && goto_target(probe, arg, place, plen) && arg != SPOT_THERE && (arg != SPOT_A || word_in(c, "site")))
			return I_GOTO
		arg = 0
		place[0] = 0
		return I_NONE
	}
	if (!it || g_LineLang || it == I_ROAST || it == I_PRAISE || it == I_KYS || (it == I_PLAY && arg == PL_SAY) || (it == I_HOLD && word_in(c, "hold the") ? all_order(c) : mostly_order(c, needs_all(it) ? 2 : 3)))
		return it
	arg = 0
	place[0] = 0
	return I_NONE
}

clause_read(id, const c[], &arg, place[], plen)
{
	new plain[128], it, q = contain(c, "?") != -1
	arg = 0
	place[0] = 0
	if (only_talk(c))
		return I_NONE
	order_plain(c, plain, charsmax(plain))
	new bool:no = word_in(c, "dont") || word_in(c, "never")
	it = casual_intent(id, c, plain, arg)
	if (it)
		return it
	arg = 0
	// team talk, in the words the rest knows ("anchor": hold here)
	new said[96]
	if (casual_synonym(c, plain, said, charsmax(said)))
	{
		new p2[96]
		copy(p2, charsmax(p2), said)
		it = casual_intent(id, said, p2, arg)
		if (!it)
		{
			arg = 0
			it = phrase_intent(id, said, arg, place, plen)
		}
		if (it)
			return it
		arg = 0
		place[0] = 0
	}
	if (!no)
	{
		it = nade_intent(c, arg, place, plen)
		if (!it)
			it = loose_intent(plain, arg, true)
		if (it)
			return it
	}
	it = phrase_intent(id, c, arg, place, plen)
	if (it || no)
		return it
	// (without its wrapping; a question stays one)
	if (plain[0] && !equal(plain, c))
	{
		if (q)
			add(plain, charsmax(plain), "?")
		it = phrase_intent(id, plain, arg, place, plen)
		if (it && (it >= I_DROP || q))
			return it
		if (q)
			plain[strlen(plain) - 1] = 0
	}
	arg = 0
	place[0] = 0
	new said2[96]
	if (indirect(c, plain, said2, charsmax(said2)))
	{
		it = phrase_intent(id, said2, arg, place, plen)
		if (!it)
			it = casual_intent(id, said2, said2, arg)
		if (it)
			return it
		arg = 0
		place[0] = 0
	}
	return loose_intent(plain, arg, false)
}

// Asked sideways: "i need somebody on b", "could use some backup", "b it is", "can i get a gun", "get that
// bomb down". What it comes to, in `out`
bool:indirect(const c[], const plain[], out[], len)
{
	new w = count_words(c)
	if (w > 11)
		return false
	static const NEED[][] = { "need", "needs", "want", "could use", "can use", "give me", "get", "got", "wish we had", "send", "put", "lets have", "gonna need", "take" }
	static const WHO[][] = { "somebody", "someone", "people", "guys", "you", "more", "anyone", "anybody", "bodies", "one", "two", "three", "2", "3", "a guy", "players", "everyone", "everybody", "help" }
	static const HELP[][] = { "backup", "back up", "support", "assistance", "swarmed", "trouble", "overrun", "outnumbered", "surrounded", "help" }
	static const GUNS[][] = { "gun", "rifle", "weapon", "ak", "awp", "m4", "deagle", "something", "mp5" }
	static const ASKG[][] = { "can i get", "can i have", "let me get", "let me have", "give me", "i need", "need", "spare", "extra", "hook me up", "throw me", "toss me", "pass me", "lend me", "im poor", "im broke", "someone got", "got a", "awp me", "bless me" }
	new spot, place[32], probe[160]
	formatex(probe, charsmax(probe), "go %s", plain)
	new bool:placed = goto_target(probe, spot, place, charsmax(place)) && spot != SPOT_THERE
	new bool:bomb = word_in(c, "bomb") || word_in(c, "c4")
	if (bomb)
	{
		if ((lead_word(plain, "put") || lead_word(plain, "get") || lead_word(plain, "set")) && word_in(c, "down"))
			return copy(out, len, "plant the bomb") > 0
		if (word_in(c, "ground") || word_in(c, "floor") || word_in(c, "loose") || (word_in(c, "pick") && word_in(c, "up")))
			return copy(out, len, "pick up the bomb") > 0
		if (lead_word(plain, "stay") || lead_word(plain, "sit") || lead_word(plain, "stick") || lead_word(plain, "camp") || lead_word(plain, "protect"))
			return copy(out, len, "guard the bomb") > 0
		if (lead_word(c, "is") && w <= 5)
			return copy(out, len, "wheres the bomb?") > 0
		return false
	}
	// (a gun for them)
	if (any_in(c, GUNS, sizeof GUNS) && any_in(c, ASKG, sizeof ASKG) && !word_in(c, "buy") && !word_in(c, "they") && !word_in(c, "nice") && !word_in(c, "got an awp") && !word_in(c, "i got") && !word_in(c, "pick up"))
	{
		new g = gun_named(c), name[24]
		if (g)
			get_weaponname(g, name, charsmax(name))
		formatex(out, len, "drop me %s", !g ? "a gun" : g == CSW_AWP ? "an awp" : g == CSW_M4A1 ? "an m4" : g == CSW_AK47 ? "an ak" : g == CSW_DEAGLE ? "a deagle" : "a gun")
		return true
	}
	if (placed)
	{
		// "need more people on b", "i need you on a"
		if (any_in(c, NEED, sizeof NEED) && any_in(c, WHO, sizeof WHO) && (word_in(c, "on") || word_in(c, "at") || word_in(c, "in") || word_in(c, "to") || word_in(c, "over")) && !word_in(c, "they"))
		{
			formatex(out, len, "go %s", plain)
			return true
		}
		// the place and hardly anything else: "b it is", "change of plans a", "b now"
		static const ONLY[][] = { "it", "is", "now", "then", "time", "of", "plans", "change", "new", "plan", "fast", "quick", "all", "five", "everyone", "everybody", "us", "we", "do", "try", "for", "site", "the", "a", "b", "mid", "long", "short" }
		new rest[96], word[24], bool:more
		copy(rest, charsmax(rest), plain)
		while (rest[0] && !more)
		{
			strtok2(rest, word, charsmax(word), rest, charsmax(rest), ' ', TRIM_FULL)
			new bool:ok = !word[0] || bool:equal(word, place)
			for (new i = 0; i < sizeof ONLY && !ok; i++)
				ok = bool:equal(word, ONLY[i])
			more = !ok
		}
		if (!more && w <= 5 && !any_in(c, NEED, sizeof NEED) && (spot != SPOT_A || word_in(c, "site") || word_in(c, "it is") || word_in(c, "plans") || word_in(c, "lets") || (contain(g_ParseMsg, ",") != -1 && w <= 2)) && (w >= 2 || contain(g_ParseMsg, ",") != -1))
		{
			formatex(out, len, "go %s", plain)
			return true
		}
		return false
	}
	// "i could use some backup", "guys im in trouble"
	if (any_in(c, HELP, sizeof HELP) && !word_in(c, "they") && !word_in(c, "he") && !word_in(c, "you need"))
		return copy(out, len, "help me") > 0
	if (any_in(c, NEED, sizeof NEED) && any_in(c, WHO, sizeof WHO) && w <= 7)
	{
		if (word_in(c, "with me") || word_in(c, "my back") || word_in(c, "behind me"))
			return copy(out, len, "follow me") > 0
		if (word_in(c, "here") || word_in(c, "over here"))
			return copy(out, len, "come here") > 0
	}
	// "throw something in there"
	if ((lead_word(plain, "throw") || lead_word(plain, "toss") || lead_word(plain, "chuck")) && word_in(c, "something"))
		return copy(out, len, "throw a nade there") > 0
	// the kit, the armor
	if (lead_word(plain, "buy") || lead_word(plain, "get") || lead_word(plain, "grab"))
	{
		if (word_in(c, "kit") || word_in(c, "defuser") || word_in(c, "kits"))
			return copy(out, len, "buy a kit") > 0
		if (word_in(c, "armor") || word_in(c, "kevlar") || word_in(c, "vest") || word_in(c, "helmet"))
			return copy(out, len, "buy armor") > 0
	}
	if (word_in(c, "planting") || word_in(c, "plant"))
	{
		if (word_in(c, "hold off") || word_in(c, "wait") || word_in(c, "not yet") || word_in(c, "later"))
			return copy(out, len, "dont plant") > 0
	}
	return false
}

// Grenades, however they're asked for: bought ("buy flashes", "get a nade", "we need to flash next time"),
// thrown ("can you guys flash the bomb site", "throw it" after one's been said), counted ("got any nades?")
// What a grenade did to someone, not one asked for: "lost 60 hp to a nade at spawn", "died to a flash",
// "took 80 from that nade" (the whole line, as read in English: the same said in any language)
bool:nade_hurt(const line[])
{
	static const HURT[][] = { "died to", "killed by", "hit by", "got hit", "to a nade", "by a nade", "to the nade", "by the nade",
		"from a nade", "from the nade", "to a flash", "to my own", "damage", "dmg" }
	if (!nade_word(line))
		return false
	if (any_in(line, HURT, sizeof HURT))
		return true
	// ("lost 60 hp", "took 80": the number right after it, or the hp; "we lost a, smoke it" is still an order)
	if (!word_in(line, "lost") && !word_in(line, "took"))
		return false
	if (word_in(line, "hp") || word_in(line, "health"))
		return true
	static const W[][] = { "lost ", "took " }
	for (new k = 0; k < sizeof W; k++)
	{
		new at = contain(line, W[k])
		if (at >= 0 && isdigit(line[at + 5]))
			return true
	}
	return false
}

nade_intent(const c[], &arg, place[], plen)
{
	new kind = nade_word(c), line = nade_word(g_ParseMsg)
	if (!kind && !(line && word_in(c, "throw")))
		return I_NONE
	static const NOT[][] = { "drop", "give me", "fake", "teach", "show me", "nice flash", "nice nade", "nice smoke", "nice grenade", "where", "spot", "lineup", "fire in the hole", "my flash", "flashed", "that flash", "who",
		"was", "were", "i have", "i got", "ive got", "ill", "i will", "im gonna", "im going to", "buy me", "get me", "only" }
	if (any_in(c, NOT, sizeof NOT) || nade_hurt(g_ParseMsg))
		return I_NONE
	static const HAVE[][] = { "you have", "you got", "you guys have", "you guys got", "have you got", "how many", "got any", "have any" }
	if (kind && any_in(c, HAVE, sizeof HAVE) && !word_in(c, "have to") && !word_in(c, "got to"))
		return I_NADES
	static const ANY[][] = { "anybody got", "anyone got", "anybody have", "anyone have", "anyone has", "somebody got", "someone got", "anybody has" }
	if (any_in(c, ANY, sizeof ANY))
		return I_NONE
	static const BUY[][] = { "buy", "get", "grab", "bring", "pick up", "purchase", "stock up" }
	new psp, ppl[32], pprobe[160]
	formatex(pprobe, charsmax(pprobe), "go %s", c)
	new bool:atplace = !word_in(c, "buy") && !word_in(c, "next") && goto_target(pprobe, psp, ppl, charsmax(ppl))
	if (kind && !atplace && (any_in(c, BUY, sizeof BUY) || word_in(c, "next round") || word_in(c, "next time") || word_in(c, "should have") || word_in(c, "should carry")))
	{
		arg = (word_in(c, "nades") || word_in(c, "grenades")) ? 7 : 1 << (kind - 1)
		return I_BUYNADE
	}
	if (!kind && !word_in(c, "it") && !word_in(c, "them") && !word_in(c, "that") && !word_in(c, "now") && !word_in(c, "immediately"))
		return I_NONE
	new probe[160], spot
	formatex(probe, charsmax(probe), "go %s", c)
	new bool:placed = goto_target(probe, spot, place, plen) && spot != SPOT_THERE && spot != SPOT_HOST
	if (kind && !placed && !util_kind(c))
	{
		static const ASK[][] = { "can", "could", "please", "need", "want", "come on", "go", "lets", "throw", "pop", "toss", "lob", "use", "you", "guys", "someone", "somebody", "for me", "for us", "it", "them", "now", "would", "chance", "please", "em", "lay", "give", "chuck", "into", "there", "room", "corner", "out", "off", "up", "down", "hit", "quick" }
		if (!any_in(c, ASK, sizeof ASK))
			return I_NONE
	}
	// (the place said somewhere else in the line: "im at bomb site b, flash it for me")
	if (!placed)
	{
		formatex(probe, charsmax(probe), "go %s", g_ParseMsg)
		if (!goto_target(probe, spot, place, plen) || spot == SPOT_HOST || spot == SPOT_THERE)
		{
			spot = SPOT_THERE
			place[0] = 0
		}
	}
	arg = spot | ((kind ? kind : line) << 4)
	return I_UTIL
}

phrase_intent(id, const c[], &arg, place[], plen)
{
	arg = 0
	place[0] = 0
	new bool:q = contain(c, "?") != -1
	new words = count_words(c)
	new Float:now = get_gametime()
	// follow-ups to the bot just asked ("where?", "u sure?", "ok go")
	if (g_AskBot[id] && now - g_AskAt[id] < 20.0 && words <= 3)
	{
		if (phrase_is(c, "where") || phrase_is(c, "where at") || phrase_is(c, "where exactly") || phrase_is(c, "where tho"))
			return g_AskIntent[id] == I_WHEREYOU ? I_WHEREYOU : I_SEEN
		static const SURE[][] = { "you sure", "are you sure", "sure", "really", "rly", "for real", "srsly", "seriously", "u sure" }
		for (new i = 0; i < sizeof SURE; i++)
			if (phrase_is(c, SURE[i]))
				return I_SURE
		if ((g_AskIntent[id] == I_HOLD || g_AskIntent[id] == I_FOLLOW) && (phrase_is(c, "go") || phrase_is(c, "ok go")
			|| phrase_is(c, "go go") || phrase_is(c, "go now") || phrase_is(c, "move") || phrase_is(c, "ok move") || phrase_is(c, "lets go")))
			return I_RELEASE
	}
	// letting it go again
	static const FREE[][] = { "stop following", "dont follow", "go ahead", "you can go", "carry on", "nvm", "never mind",
		"nevermind", "forget it", "dont wait", "stop waiting", "no need to wait", "do your thing", "do your own thing", "go do your thing",
		"do your own thing", "your own thing", "do whatever you want", "do what you want", "play your own game", "you are free", "your free",
		"ok done", "were done", "thats enough", "ok enough", "good enough", "do whatever", "what i said", "thats good enough", "youre free", "go do you", "as you were", "stop now", "you can stop", "leave me alone", "dont need to follow", "dont have to follow", "quit following", "free to go", "stop the conga", "break it up" }
	if (any_in(c, FREE, sizeof FREE))
		return I_RELEASE
	// "stop" while bots are doing something silly or in a conga for them: that's over
	if ((phrase_is(c, "stop") || phrase_is(c, "ok stop") || phrase_is(c, "stop it")) && fun_active(id))
		return I_RELEASE
	static const STAYPUT[][] = { "nobody move", "no one move", "dont go anywhere", "dont leave this", "dont move", "dont push", "dont go", "dont peek", "stop moving", "stand still", "everybody stop", "everyone stop" }
	if (any_in(c, STAYPUT, sizeof STAYPUT))
		return I_HOLD
	if (word_in(c, "dont") || word_in(c, "do not") || word_in(c, "no need") || word_in(c, "never") || word_in(c, "stop following"))
		return I_NONE
	new bool:bomb = word_in(c, "bomb") || word_in(c, "c4")
	// "give me the bomb", "drop c4", "pass the bomb"
	static const GIVE[][] = { "hand over", "hand me", "hand it", "let me hold", "let me carry", "ill take", "ill carry", "pass me", "fork over", "give it up", "give me", "drop", "pass", "toss", "throw me", "can i have", "i want", "i need", "let me have", "i take" }
	if (bomb && any_in(c, GIVE, sizeof GIVE) && !word_in(c, "who") && !word_in(c, "dropped"))
		return I_GIVEBOMB
	// "give it to me", "drop it" right after asking for the bomb or a gun: the same again
	static const GIVEIT[][] = { "give it", "give me it", "drop it", "pass it", "toss it", "hand it", "throw it", "give that", "drop that" }
	if (!bomb && g_AskAt[id] > 0.0 && now - g_AskAt[id] < 30.0 && (g_AskIntent[id] == I_GIVEBOMB || g_AskIntent[id] == I_DROP)
		&& any_in(c, GIVEIT, sizeof GIVEIT))
		return g_AskIntent[id]
	// "plant", "plant it", "plant at a", "plant near me"
	static const PLANTS[][] = { "go plant", "plant it", "plant the bomb", "plant bomb", "plant c4", "can you plant", "please plant",
		"gonna plant", "going to plant", "get it planted", "plant while", "plant for", "plant already", "plant somewhere", "just plant", "better plant", "you plant", "need to plant", "you to plant", "have to plant", "gotta plant", "plant at", "plant near", "plant here", "plant now", "plant already" }
	if (lead_word(c, "plant") || any_in(c, PLANTS, sizeof PLANTS))
	{
		arg = site_named(c, "b") ? SPOT_B : site_named(c, "a") ? SPOT_A : (word_in(c, "near me") || word_in(c, "here")
			|| word_in(c, "near them") || word_in(c, "near us")) ? SPOT_HUMAN : SPOT_NONE
		return I_PLANT
	}
	// "throw your guns on the floor, party": a gun pile
	static const PILE[][] = { "guns on the floor", "throw your guns", "drop your guns", "weapon pile", "gun pile", "drop all your guns",
		"guns on the ground", "throw your weapons" }
	if (any_in(c, PILE, sizeof PILE))
		return I_GUNPILE
	// "gift me a skin", "buy me this": the gun they hold, bought for them
	static const GIFT[][] = { "buy me this", "gift me", "get me this", "buy me one of these", "buy me a skin", "buy me that" }
	if (any_in(c, GIFT, sizeof GIFT))
	{
		arg = 0
		return I_BUYFOR
	}
	// "drop pls", "drop me an ak", "can u drop" (not "did they drop the awp?")
	static const DROPS[][] = { "drop me", "somebody drop", "can you drop", "could you drop", "someone drop", "anyone drop", "pls drop", "please drop",
		"drop please", "drop pls", "need a drop", "drop plz" }
	if (word_in(c, "drop") && !phrase_is(c, "drop it") && !bomb && !word_in(c, "dropped") && !word_in(c, "drop down") && !word_in(c, "drop to")
		&& !word_in(c, "drop off") && (lead_word(c, "drop") || any_in(c, DROPS, sizeof DROPS)))
	{
		// (a custom weapon by its name first: "drop me a plasma shotgun" isn't the shotgun)
		new cw = custom_named(c)
		arg = cw >= 0 ? CUSTOM_W + cw : gun_asked(c)
		return I_DROP
	}
	static const KYS[][] = { "kys", "kill yourself", "kill your self", "suicide", "go die", "just die" }
	if (any_in(c, KYS, sizeof KYS) || phrase_is(c, "die"))
		return I_KYS
	// (asking where to take it isn't asking where it is: "where do you want the bomb?", "should i plant it?")
	static const BOMBPLAN[][] = { "you want", "want me", "should i", "should we", "do we", "shall i", "shall we" }
	if (bomb && any_in(c, BOMBPLAN, sizeof BOMBPLAN))
		return I_NONE
	// (someone named having it is said, not asked: "gill has the bomb")
	// (not by "has" leading: the line's read again with a name taken off, "gill has the bomb" as "has the bomb"; asked
	// without a "?" it's "who has", "has anyone", "you got")
	new bool:hasask = word_in(c, "who") || word_in(c, "you got") || word_in(c, "you have")
		|| word_in(c, "anyone has") || word_in(c, "anybody has") || word_in(c, "someone has") || word_in(c, "anyone got") || word_in(c, "anybody got")
		|| word_in(c, "has anyone") || word_in(c, "has anybody") || word_in(c, "has someone") || word_in(c, "has somebody")
	// (and once it's said who has it, a "where" is about them: "gill has the bomb and hes... where is he going")
	new bool:told = !hasask && (word_in(c, "has the bomb") || word_in(c, "got the bomb") || word_in(c, "has bomb") || word_in(c, "has the c4"))
	if (bomb && !told && (q || word_in(c, "where") || word_in(c, "wheres") || word_in(c, "who") || ((word_in(c, "has") || word_in(c, "got")) && hasask)))
		return I_BOMB
	// "someone buy me an awp", "can u buy me an ak"
	static const BUYME[][] = { "buy me", "buy for me", "someone buy", "anyone buy", "can you buy", "could you buy", "please buy",
		"pls buy", "buy one for me", "get me an", "get me a" }
	// a custom weapon: "buy me a plasma" (for them), "buy plasma", "everyone buy plasma" (for themselves)
	{
		new cw = custom_named(c)
		if (cw >= 0 && any_in(c, BUYME, sizeof BUYME))
		{
			arg = CUSTOM_W + cw
			return I_BUYFOR
		}
		static const BUYSELF[][] = { "buy a", "buy an", "buy the", "everyone buy", "all buy", "you buy", "go buy", "lets buy", "buy some" }
		if (cw >= 0 && !q && (lead_word(c, "buy") || any_in(c, BUYSELF, sizeof BUYSELF)))
		{
			arg = CUSTOM_SELF + cw
			return I_BUYFOR
		}
	}
	// (grenades aren't bought for others: "buy me a flash" falls through to asking for a flash)
	if (any_in(c, BUYME, sizeof BUYME) && (arg = gun_asked(c)) != 0 && arg != ITEM_KIT
		&& arg != CSW_FLASHBANG && arg != CSW_SMOKEGRENADE && arg != CSW_HEGRENADE)
		return I_BUYFOR
	// ("someone buy me a gun": a rifle)
	if (any_in(c, BUYME, sizeof BUYME) && word_in(c, "me") && (word_in(c, "gun") || word_in(c, "weapon") || word_in(c, "rifle") || word_in(c, "something") || word_in(c, "again")))
	{
		arg = get_user_team(id) == 2 ? CSW_M4A1 : CSW_AK47
		return I_BUYFOR
	}
	arg = 0
	// a buy call ("eco", "lets force", "full buy"); asked ("eco?") it's about the money
	if (!q)
	{
		new b = buy_call(c)
		if (b >= 0)
		{
			arg = b
			return I_BUYCALL
		}
	}
	if (q && (phrase_is(c, "eco") || phrase_is(c, "save") || phrase_is(c, "force") || phrase_is(c, "buy")))
		return I_MONEY
	// money
	if ((word_in(c, "money") || word_in(c, "cash") || word_in(c, "$") || word_in(c, "how rich")) && !word_in(c, "save")
		&& !word_in(c, "eco") && !word_in(c, "need") && !word_in(c, "i have") && !word_in(c, "im") && !word_in(c, "no money")
		&& !word_in(c, "out of money") && !word_in(c, "broke")
		&& (q || word_in(c, "how much") || word_in(c, "your") || word_in(c, "everyone") || word_in(c, "check") || words <= 2))
		return I_MONEY
	// who has an awp
	static const WHO[][] = { "who has", "who got", "who else has", "anyone got", "anyone have", "anyone has", "someone got", "anybody got", "who has got" }
	if (any_in(c, WHO, sizeof WHO) && (arg = gun_asked(c)) != 0)
		return I_WHOHAS
	arg = 0
	// what gun
	static const GUN[][] = { "what are you holding", "whatre you holding", "what you holding", "what you carrying", "what are you carrying", "what gun", "which gun", "what weapon", "which weapon", "what you got", "what do you have",
		"whatcha got", "what are you using", "what you using", "your gun", "your weapon", "what you have", "what did you buy",
		"what you buy", "what did you get", "what you rocking" }
	if ((any_in(c, GUN, sizeof GUN) && !word_in(c, "save") && !word_in(c, "keep") && !word_in(c, "throw") && !word_in(c, "drop")) || ((phrase_is(c, "weapon") || phrase_is(c, "gun") || phrase_is(c, "guns")) && q))
		return I_GUN
	// health
	if ((word_in(c, "hp") || word_in(c, "health") || word_in(c, "hurt") || word_in(c, "you low") || word_in(c, "how low")
		|| phrase_is(c, "you ok")) && !has_digit(c) && !word_in(c, "im") && !word_in(c, "i am") && !word_in(c, "i have")
		&& (q || word_in(c, "how") || word_in(c, "your") || word_in(c, "you") || words <= 2))
		return I_HP
	// kills ("how many kills u got", "whats ur k/d"), armor ("do u have armor", "u got a vest?")
	if ((word_in(c, "kills") || word_in(c, "frags") || word_in(c, "kd") || word_in(c, "k/d")) && !word_in(c, "they") && !word_in(c, "he") && !word_in(c, "nice")
		&& !word_in(c, "im") && !word_in(c, "i have") && !word_in(c, "i got") && (q || word_in(c, "how many") || word_in(c, "your") || word_in(c, "you")))
		return I_KILLS
	if ((word_in(c, "armor") || word_in(c, "armour") || word_in(c, "kevlar") || word_in(c, "vest") || word_in(c, "helmet")) && !word_in(c, "they")
		&& !word_in(c, "im") && !word_in(c, "i have") && !word_in(c, "i got") && !word_in(c, "buy") && !word_in(c, "need")
		&& (q || word_in(c, "you") || word_in(c, "your")))
		return I_ARMOR
	// enemies left
	static const LEFT[][] = { "guys alive", "are still alive", "how many guys", "whos alive", "who is alive", "whos still alive", "how many left", "how many alive", "how many are left", "how many enemies", "how many of them",
		"how many remain", "whos left", "who is left", "anyone left", "how many t", "how many ct", "how many ts", "how many cts",
		"how many terrorists", "how many still", "how many more" }
	if (any_in(c, LEFT, sizeof LEFT) || (q && (phrase_is(c, "how many") || phrase_is(c, "left"))))
		return I_LEFT
	// what the other side has
	static const THEIRS[][] = { "what do they have", "what guns do they", "what are they buying", "what did they buy", "what they got",
		"what have they got", "they eco", "are they eco", "is it eco", "they saving", "are they saving", "they have an awp",
		"do they have", "they got an awp", "their guns", "they buy", "are they rich", "they broke", "they poor" }
	if (any_in(c, THEIRS, sizeof THEIRS))
		return I_THEIRS
	// where
	if ((word_in(c, "where") || word_in(c, "wheres")) && !word_in(c, "where im") && !word_in(c, "where i am") && !word_in(c, "where i look") && !word_in(c, "where i aim"))
	{
		// ("whered you put it": the bomb)
		if (word_in(c, "put it") || word_in(c, "drop it") || word_in(c, "leave it") || word_in(c, "put the") || word_in(c, "dropped it"))
			return I_BOMB
		static const THEM[][] = { "he", "him", "they", "them", "enemy", "enemies", "awper", "camper", "guy", "last one",
			"the t", "the ct", "ts", "cts", "see", "saw", "come from", "he is", "they are", "rest", "everyone", "anyone" }
		new bool:them = any_in(c, THEM, sizeof THEM)
		if (!them && (word_in(c, "you") || word_in(c, "your")) && !word_in(c, "live") && !word_in(c, "from") && words <= 7)
			return I_WHEREYOU
		if (them || phrase_is(c, "where"))
			return I_SEEN
		return I_NONE
	}
	static const SEES[][] = { "see anyone", "see anybody", "see anything", "see them", "seen anyone", "seen them", "seen anybody", "idea where they", "spot anyone", "any sign of them" }
	if (any_in(c, SEES, sizeof SEES) && !word_in(c, "i see") && !word_in(c, "i cant") && !word_in(c, "i dont") && words <= 6)
		return I_SEEN
	if (phrase_is(c, "you rich") || phrase_is(c, "you broke") || phrase_is(c, "are you rich") || phrase_is(c, "are you broke") || word_in(c, "afford"))
		return I_MONEY
	if (word_in(c, "whats your position") || phrase_is(c, "your position") || phrase_is(c, "your pos") || phrase_is(c, "position"))
		return I_WHEREYOU
	// teamwork and the rest of the social ones
	static const TRADES[][] = { "trade me", "trade frag me", "trade for me", "refrag me", "trade kill me", "trade my death" }
	if (any_in(c, TRADES, sizeof TRADES))
		return I_TRADE
	static const BOOSTS[][] = { "need a lift", "give me a lift", "lift me up", "a leg up", "boost me", "give me a boost", "can you boost", "need a boost", "be my boost", "boost me up" }
	if (any_in(c, BOOSTS, sizeof BOOSTS))
		return I_BOOST
	static const GUARDS[][] = { "cover me while", "cover me i plant", "cover me im planting", "cover me im defusing", "cover the plant",
		"cover the defuse", "guard me while", "watch me plant", "cover me i defuse", "protect me while", "cover me when i" }
	if (any_in(c, GUARDS, sizeof GUARDS))
		return I_GUARD
	static const DUELS[][] = { "1v1 me knives", "1v1 me with knives", "fight me with", "fight me knives", "knife fight", "knife me", "knife duel", "knife 1v1", "duel me", "1v1 me knife", "1v1 knife" }
	if (any_in(c, DUELS, sizeof DUELS))
		return I_DUEL
	static const RULES[][] = { "pistols only", "pistol only", "awp only", "on the awp", "deagle only", "deags only", "knives only",
		"knife only", "scouts only", "scout only", "shotguns only", "shotgun only" }
	static const RULEV[] = { RULE_PISTOL, RULE_PISTOL, RULE_AWP, RULE_AWP, RULE_DEAGLE, RULE_DEAGLE, RULE_KNIFE, RULE_KNIFE, RULE_SCOUT,
		RULE_SCOUT, RULE_SHOTGUN, RULE_SHOTGUN }
	for (new i = 0; i < sizeof RULES; i++)
		if (word_in(c, RULES[i]))
		{
			arg = RULEV[i]
			return I_RULE
		}
	static const SEEK[][] = { "hide and seek", "hide n seek", "hide seek", "hide an seek", "hideandseek" }
	if (any_in(c, SEEK, sizeof SEEK))
		return I_HIDESEEK
	static const BOWS[][] = { "bow to", "bow down", "worship the", "praise the mvp", "salute the", "bow for" }
	if (any_in(c, BOWS, sizeof BOWS))
		return I_BOW
	static const TEACH[][] = { "teach me a spot", "show me a spot", "show me a nade", "teach me a nade", "show me a smoke", "teach me a smoke",
		"show me a boost", "teach me something", "show me a lineup", "teach me a lineup", "any good spots", "teach me a trick" }
	if (any_in(c, TEACH, sizeof TEACH))
		return I_TEACH
	static const RACES[][] = { "race me", "race to", "lets race", "race you" }
	if (any_in(c, RACES, sizeof RACES))
	{
		new probe[160], spot
		formatex(probe, charsmax(probe), "go %s", c)
		arg = goto_target(probe, spot, place, plen) ? spot : 0
		return I_RACE
	}
	static const ROASTS[][] = { "roast", "say something mean", "make fun of", "diss", "trash talk" }
	if (any_in(c, ROASTS, sizeof ROASTS))
		return I_ROAST
	static const NICE[][] = { "say something nice", "compliment", "hype up", "say something good", "be nice to" }
	if (any_in(c, NICE, sizeof NICE))
		return I_PRAISE
	// "shoot each other", "do something crazy", "conga line", "get in a line behind me", "shoot
	// that", "you two stick together"
	static const EACH[][] = { "shoot each other", "shoot eachother", "kill each other", "shoot one another", "shoot at each other" }
	if (any_in(c, EACH, sizeof EACH))
		return I_SHOOTEACH
	static const CRAZY[][] = { "something crazy", "something stupid", "something cool", "something funny", "something dumb", "go crazy",
		"show off", "something insane", "something wild", "craziness", "some crazy" }
	if ((any_in(c, CRAZY, sizeof CRAZY) && !about_past(c)) || crazy_asked(c))
		return I_CRAZY
	static const CONGA[][] = { "conga", "line behind me", "single file", "follow the leader", "in a line behind", "line up behind",
		"follow each other" }
	if (any_in(c, CONGA, sizeof CONGA) || contain(c, "conga") != -1)
		return I_CONGA
	// ("celery, you take the lead": the conga's, while there's one or it's in the same line)
	static const LEADS[][] = { "take the lead", "takes the lead", "you lead", "lead the line", "go first", "be the leader", "take lead", "takes lead", "in front", "at the front" }
	if (any_in(c, LEADS, sizeof LEADS) && (contain(g_ParseMsg, "conga") != -1 || conga_on(id)))
		return I_CONGA
	static const SHOOTS[][] = { "shoot that", "shoot the", "shoot this", "shoot there", "shoot it", "shoot at that", "shoot at the",
		"shoot here", "shoot where", "blow up the", "blow up that", "break the", "break that", "shoot up that", "light up that" }
	// (languages that put the verb last: "lamb'i vur" reads "lambi shoot")
	new cl = strlen(c)
	if (any_in(c, SHOOTS, sizeof SHOOTS) || phrase_is(c, "shoot") || (cl > 6 && equal(c[cl - 6], " shoot")))
		return I_SHOOT
	static const PAIRS[][] = { "stick together", "stay together", "pair up", "buddy up", "team up", "go together", "stay with each other" }
	if (any_in(c, PAIRS, sizeof PAIRS))
		return I_PAIR
	// the silly ones: a dance, a look, a line, a hello
	static const DANCES[][] = { "dance", "do a dance", "celebrate", "show me your moves", "show your moves", "bust a move", "party time", "twerk", "boogie" }
	if (any_in(c, DANCES, sizeof DANCES) && !word_in(c, "nice") && !word_in(c, "dancing"))
		return I_DANCE
	static const LOOKS[][] = { "eyes over here", "over here look", "look at me", "look here", "face me", "look this way", "look my way", "look over here", "eyes on me" }
	if (any_in(c, LOOKS, sizeof LOOKS))
		return I_LOOK
	static const LINES[][] = { "straight line", "against the wall", "in a row", "line up", "get in line", "form a line", "make a line", "lineup", "get in a line" }
	if (any_in(c, LINES, sizeof LINES))
		return I_LINEUP
	static const HIS[][] = { "say hi", "say hello", "say hey", "wave at", "wave to", "greet" }
	if (any_in(c, HIS, sizeof HIS))
		return I_SAYHI
	// come here
	static const COME[][] = { "bring it in", "meet me", "come to my", "where i am", "my position", "my location", "on my position", "gather round", "gather around", "rally on me", "back here", "come here", "come to me", "get over here", "back to me" }
	// ("help", "need backup": over to them)
	static const HELP[][] = { "help me", "come help", "need help", "need some help", "need backup", "need back up", "send help", "help over here", "help here" }
	if (!q && (phrase_is(c, "help") || phrase_is(c, "backup") || phrase_is(c, "help please") || any_in(c, HELP, sizeof HELP))
		&& !word_in(c, "he") && !word_in(c, "they") && !word_in(c, "you need help"))
		return I_COME
	static const COME_SHORT[][] = { "over here", "come back", "regroup", "come over", "get here", "to me" }
	if (any_in(c, COME, sizeof COME) || phrase_is(c, "come") || (words <= 3 && any_in(c, COME_SHORT, sizeof COME_SHORT)))
		return I_COME
	// spray
	static const SPRAYS[][] = { "please spray", "can you spray", "go spray", "spray that", "spray here", "spray there",
		"spray your", "spray something", "spray logo" }
	if ((lead_word(c, "spray") || any_in(c, SPRAYS, sizeof SPRAYS)) && !word_in(c, "nice") && !word_in(c, "pray") && !word_in(c, "down"))
	{
		static const SPOT[][] = { "there", "here", "that", "this", "wall", "it" }
		if (any_in(c, SPOT, sizeof SPOT))
			arg = SPOT_THERE
		return I_SPRAY
	}
	// circle round the person ("circle around me", "run circles around me")
	static const CIRCLES[][] = { "circle around", "circle round", "circle me", "run around me", "run circles", "circles around me",
		"spin around me", "go around me", "walk around me", "run in circles" }
	if (any_in(c, CIRCLES, sizeof CIRCLES) && !word_in(c, "nice") && !word_in(c, "site") && !word_in(c, "them") && !word_in(c, "him"))
		return I_CIRCLE
	// jump
	static const JUMPS[][] = { "can you jump", "please jump", "go jump", "you jump", "jump for", "jump if", "jump around", "jump updown", "jump jump" }
	if (!word_in(c, "jump to") && !word_in(c, "jump out") && !word_in(c, "jump on the") && !word_in(c, "jump in") && (lead_word(c, "jump") || lead_word(c, "hop") || lead_word(c, "bhop") || any_in(c, JUMPS, sizeof JUMPS)) && !word_in(c, "nice"))
	{
		arg = (word_in(c, "updown") || word_in(c, "around") || word_in(c, "jump jump")) ? random_num(6, 10) : random_num(2, 5)
		return I_JUMP
	}
	// crouch
	static const DUCKS[][] = { "get low", "duck down", "crouch down", "start crouching", "can you crouch", "please crouch", "get down", "crouch spam", "spam crouch", "you crouch", "can you duck" }
	if (lead_word(c, "crouch") || lead_word(c, "duck") || lead_word(c, "teabag") || lead_word(c, "tbag") || any_in(c, DUCKS, sizeof DUCKS))
	{
		arg = (word_in(c, "spam") || word_in(c, "teabag") || word_in(c, "tbag") || word_in(c, "updown")) ? 1 : 0
		return I_CROUCH
	}
	// a grenade asked for ("flash for me", "smoke mid", "nade them")
	new kind = nade_hurt(g_ParseMsg) ? 0 : util_kind(c)
	if (kind)
	{
		new probe[160], spot
		formatex(probe, charsmax(probe), "go %s", c)
		if (!goto_target(probe, spot, place, plen) || spot == SPOT_HOST)
		{
			spot = SPOT_THERE
			place[0] = 0
		}
		arg = spot | (kind << 4)
		return I_UTIL
	}
	// a fake ("fake b", "fake a then b")
	if ((lead_word(c, "fake") || word_in(c, "fake it") || word_in(c, "lets fake")) && (site_named(c, "a") || site_named(c, "b")))
	{
		new ia = contain(c, " a"), ib = contain(c, " b")
		// (the site named first is the one faked)
		arg = (ia != -1 && (ib == -1 || ia < ib)) ? SPOT_A : SPOT_B
		if (!site_named(c, "a"))
			arg = SPOT_B
		else if (!site_named(c, "b"))
			arg = SPOT_A
		return I_FAKE
	}
	// "go defuse" (a CT, the bomb down)
	static const DEFUSES[][] = { "defuse", "go defuse", "defuse it", "def it", "tap it", "stick it", "get the defuse", "go for the defuse",
		"defuse pls", "defuse please", "ill cover you", "i cover you", "go def" }
	if (g_BombPlanted && get_user_team(id) == 2 && !q && any_in(c, DEFUSES, sizeof DEFUSES) && !word_in(c, "kit") && !word_in(c, "defuser"))
		return I_DEFUSE
	// "fall back", "watch flank"
	static const BACK[][] = { "pull out", "run back", "get out of here", "get out of there", "everybody out", "everyone out", "bail out", "abort", "fall back", "back up", "pull back", "retreat", "go back", "get back", "back off", "everyone back" }
	if (any_in(c, BACK, sizeof BACK) && !word_in(c, "back me") && !word_in(c, "my back"))
	{
		arg = SPOT_BACK
		return I_GOTO
	}
	static const FLANK[][] = { "eye on our back", "watch behind us", "check our flank", "check our back", "cover our back", "cover our flank", "eyes behind", "watch our rear", "watch flank", "cover flank", "watch the flank", "watch our back", "watch behind", "watch our flank",
		"hold flank", "someone flank", "check flank", "watch our six", "watch the back" }
	if (any_in(c, FLANK, sizeof FLANK) || phrase_is(c, "flank"))
	{
		arg = SPOT_FLANK
		return I_GOTO
	}
	// what they saw ("two long", "they are b"), before "go" ("they are rushing b" isn't an order)
	if (info_said(id, c, arg, place, plen))
		return I_INFO
	arg = 0
	place[0] = 0
	// go somewhere (slowly, said so: walking); not "ill go b", about themself
	if (!lead_word(c, "ill") && !word_in(c, "im going") && !word_in(c, "i will go") && !word_in(c, "i go") && goto_target(c, arg, place, plen))
	{
		static const SLOW[][] = { "slow", "slowly", "walk", "walking", "quiet", "quietly", "sneak", "shift", "silent" }
		if (any_in(c, SLOW, sizeof SLOW))
			arg |= SPOT_WALK
		if (word_in(c, "rush"))
			arg |= SPOT_RUSH
		static const REST[][] = { "rest", "the rest", "everyone else", "others", "the others", "rest of you", "all else" }
		if (any_in(c, REST, sizeof REST))
			arg |= SPOT_REST
		new n = order_count(c)
		if (n)
			arg |= n << SPOT_NSHIFT
		return I_GOTO
	}
	arg = 0
	// ("push", "rush" with no place: in with whoever said it)
	static const CHARGE[][] = { "go rush", "go push", "rush in", "go in", "push", "rush", "push now", "rush now", "push push", "rush rush", "lets push", "lets rush", "charge", "attack", "push them", "rush them", "push it" }
	for (new i = 0; i < sizeof CHARGE; i++)
		if (phrase_is(c, CHARGE[i]))
			return I_FOLLOW
	// tag along
	static const FOLLOW[][] = { "youre with me", "you are with me", "with me now", "cover my ass", "right behind me", "go in with me", "come along", "you and me", "by my side", "at my side", "have my back", "got my back", "watch my six", "cover my six", "my six", "hang with me", "close to me", "keep up with me", "walk with me", "roll with me", "dont leave me", "go alone", "be alone",
		"follow me", "cover me", "come with me", "stick with me", "go with me", "back me up",
		"escort me", "stay with me", "guard me", "watch my back", "cover my back", "stick together", "bodyguard me", "tag along",
		"trade me", "trade frag me", "peek with me", "push with me", "entry with me", "swing with me", "on me", "group up", "with me" }
	// ("follow", "cover", "with me" on their own; not "thanks for the cover")
	if (any_in(c, FOLLOW, sizeof FOLLOW) || (words <= 3 && (lead_word(c, "follow") || lead_word(c, "cover") || phrase_is(c, "with me"))
		&& !word_in(c, "nice") && !word_in(c, "thanks")))
		return I_FOLLOW
	// wait, hold
	static const NOTHOLD[][] = { "wait what", "wait why", "wait how", "wait wtf", "wait lol", "stay alive", "hold fire", "hold your fire", "wait who" }
	if (any_in(c, NOTHOLD, sizeof NOTHOLD))
		return I_NONE
	static const HOLD[][] = { "hang tight", "hold up", "wait up", "where you are", "right there", "lock it down", "locked down", "dont push yet", "wait for me", "wait here", "hold here", "stay here", "hang back", "sit tight", "camp here",
		"stay back", "slow down", "hold this", "hold that", "guard this" }
	if (any_in(c, HOLD, sizeof HOLD) || (words <= 3 && (lead_word(c, "wait") || lead_word(c, "hold") || lead_word(c, "stay")))
		|| phrase_is(c, "stop") || phrase_is(c, "stop there") || phrase_is(c, "stop moving") || phrase_is(c, "stop please") || phrase_is(c, "stop here"))
		return I_HOLD
	return I_NONE
}

// The bots a part of a line names ("mike and dave follow me": mike, dave), at most `max`
named_bots(const c[], out[], max, speaker)
{
	new n
	for (new i = 1; i <= MaxClients && n < max; i++)
		if (i != speaker && is_user_connected(i) && is_user_bot(i) && name_score(c, i) >= 1)
			out[n++] = i
	return n
}

// A clause without the bot names it starts or ends with ("chen_se crouch", "@Mikko flank", "a chair
// flank", "go b dodox"): the words at either end that are a named bot's name (or its parts), while
// something is left
strip_names(id, const c[], out[], len)
{
	copy(out, len, c)
	new names[4], nn = named_bots(c, names, 4, id)
	for (new guard = 0; guard < 8; guard++)
	{
		trim(out)
		new l = strlen(out), sp = -1, last = -1
		for (new i = 0; i < l; i++)
			if (out[i] == ' ')
			{
				if (sp < 0)
					sp = i
				last = i
			}
		if (sp < 0)
			return
		new w[32]
		copy(w, min(sp, charsmax(w)), out)
		if (name_word(w, names, nn))
		{
			copy(out, len, out[sp + 1])
			continue
		}
		copy(w, charsmax(w), out[last + 1])
		if (name_word(w, names, nn))
		{
			out[last] = 0
			continue
		}
		return
	}
}

// One word of a bot's name, as typed ("chen_se", "mikko,", "@dodo:", "[nl]", "mikk"): every
// letter run in it is a part of one of these bots' names, or it's a short form of the name
bool:name_word(const word[], const bots[], nb)
{
	for (new b = 0; b < nb; b++)
	{
		new parts[4][24], np = name_parts(bots[b], parts, 4)
		new bool:all = true, runs, i
		while (word[i])
		{
			while (word[i] && !isalpha(word[i]))
				i++
			new run[24], k
			while (word[i] && isalpha(word[i]))
			{
				if (k < charsmax(run))
					run[k++] = tolower(word[i])
				i++
			}
			run[k] = 0
			if (!k)
				break
			runs++
			new bool:part
			for (new p = 0; p < np; p++)
				if (equal(run, parts[p]))
					part = true
			if (!part)
				all = false
		}
		if (runs && all)
			return true
		if (name_score(word, bots[b]) >= 2)
			return true
		// (a word of the name as it is: a clan tag, "<<OGs>>", "{KoS}")
		new full[64], tok[32]
		get_user_name(bots[b], full, charsmax(full))
		strtolower(full)
		while (full[0])
		{
			strtok2(full, tok, charsmax(tok), full, charsmax(full), ' ', TRIM_FULL)
			if (tok[0] && equal(tok, word))
				return true
		}
	}
	return false
}

// The things one line asks for, in order, three at most ("money? and cover me"), and who each
// is for: the bots named in that part, or named just before it ("mike and dave follow me")
// Where a second order starts in a clause (0: it's one)
run_on(id, const c[])
{
	if (count_words(c) < 4 || g_LineLang)
		return 0
	static const VERB[][] = { "follow", "come", "go", "rush", "flash", "smoke", "buy", "drop", "throw", "jump", "hold", "wait", "plant", "cover", "watch", "get", "stay", "push", "look", "shoot", "give", "grab", "run", "kill", "defuse" }
	new arg, place[32], left[128], a, b, probe[128]
	copy(probe, charsmax(probe), c)
	for (new i = 4; c[i]; i++)
	{
		if (c[i - 1] != ' ')
			continue
		for (new v = 0; v < sizeof VERB; v++)
		{
			new l = strlen(VERB[v])
			if (!equal(c[i], VERB[v], l) || isalnum(c[i + l]))
				continue
			copy(left, min(i - 1, charsmax(left)), c)
			// (not "you go", "and go", "to get": the same order going on)
			static const ON[][] = { "you", "to", "can", "please", "guys", "everyone", "someone", "lets", "we", "should", "dont", "i", "will", "just", "go", "come", "then", "and", "the", "a", "them", "somebody", "all", "now", "my", "your", "our", "his", "for", "that", "this", "of", "until", "till", "before", "after", "when", "while", "one", "not", "never" }
			new w[24], e = strlen(left), s = e
			while (s > 0 && left[s - 1] != ' ')
				s--
			copy(w, charsmax(w), left[s])
			new bool:same
			for (new k = 0; k < sizeof ON; k++)
				if (equal(w, ON[k]))
					same = true
			if (same)
				break
			a = clause_intent(id, left, arg, place, charsmax(place))
			if (a < I_DROP)
				break
			b = clause_intent(id, c[i], arg, place, charsmax(place))
			if (b >= I_DROP && b != a)
				return i
			break
		}
	}
	return 0
}

parse_intents(id, const msg[], list[3], args[3], places[3][32], targets[3][4], ntargets[3])
{
	new rest[160], clause[128], n, pending[4], npending, bool:crowd[3], words[3], clauses, bool:inter
	copy(rest, charsmax(rest), msg)
	g_ParseId = id
	copy(g_ParseMsg, charsmax(g_ParseMsg), msg)
	{
		new u
		words_explained(msg, u, g_ExplAll)
		g_ExplUsed = 0
	}
	g_LineThrow = false
	g_ParseLeft = 0
	g_LineTogether[0] = 0
	// "split up, 2 a 2 b", "split up": some here, the rest there
	if (word_in(rest, "split") && !g_LineLang && !word_in(rest, "dont") && !word_in(rest, "they") && !only_talk(rest) && g_SiteCount > 1)
	{
		new n2
		for (new i = 0; rest[i]; i++)
			if ('1' <= rest[i] <= '4' && equal(rest[i + 1], " a", 2) && !isalnum(rest[i + 3]))
			{
				n2 = rest[i] - '0'
				break
			}
		if (n2)
			formatex(rest, charsmax(rest), "%d of you go a, rest go b", n2)
		else if (phrase_is(rest, "split up") || phrase_is(rest, "split") || phrase_is(rest, "lets split") || phrase_is(rest, "lets split up") || phrase_is(rest, "everyone split up") || phrase_is(rest, "guys split up"))
			copy(rest, charsmax(rest), "half go a, rest go b")
	}
	strip_duration(rest, charsmax(rest))
	replace_string(rest, charsmax(rest), " up and down", " updown")
	replace_string(rest, charsmax(rest), "hide and seek", "hideandseek")
	replace_string(rest, charsmax(rest), "hide & seek", "hideandseek")
	// ("you go, b", as voice writes it: "you go b")
	static const GOTO[][] = { "go, a", "go, b", "go, mid", "go, long", "go, short" }
	for (new k = 0; k < sizeof GOTO; k++)
	{
		new at = contain(rest, GOTO[k]), l = strlen(GOTO[k])
		if (at >= 0 && (at == 0 || rest[at - 1] == ' ') && !isalnum(rest[at + l]) && rest[at + l] != 39)
		{
			rest[at + 2] = ' '
			replace_string(rest, charsmax(rest), "go  ", "go ")
		}
	}
	// ("do something. crazy.", as voice writes a pause)
	replace_string(rest, charsmax(rest), "something. ", "something ")
	replace_string(rest, charsmax(rest), "something, ", "something ")
	replace_string(rest, charsmax(rest), " and ", ",")
	replace_string(rest, charsmax(rest), " then ", ",")
	replace_string(rest, charsmax(rest), " but ", ",")
	replace_string(rest, charsmax(rest), " also ", ",")
	replace_string(rest, charsmax(rest), " plus ", ",")
	replace_string(rest, charsmax(rest), " after that ", ",")
	replace_string(rest, charsmax(rest), "&", ",")
	replace_string(rest, charsmax(rest), "+", ",")
	replace_string(rest, charsmax(rest), ". ", ",")
	replace_string(rest, charsmax(rest), "? ", "?,")
	replace_string(rest, charsmax(rest), "! ", ",")
	replace_string(rest, charsmax(rest), ";", ",")
	// ("2 go a rest b": two orders)
	replace_string(rest, charsmax(rest), " the rest ", ",the rest ")
	replace_string(rest, charsmax(rest), " rest ", ",rest ")
	replace_string(rest, charsmax(rest), " everyone else ", ",everyone else ")
	for (new guard = 0; rest[0] && n < 3 && guard < 8; guard++)
	{
		strtok2(rest, clause, charsmax(clause), rest, charsmax(rest), ',', TRIM_FULL)
		if (!clause[0])
			continue
		// (two orders run together: cut where the second one's verb is, when both sides are one)
		{
			new cut = run_on(id, clause)
			if (cut > 0)
			{
				format(rest, charsmax(rest), "%s%s%s", clause[cut], rest[0] ? "," : "", rest)
				clause[cut] = 0
				trim(clause)
			}
		}
		clauses++
		new names[4], nn = named_bots(clause, names, 4, id)
		new arg, place[32], body[128]
		// (read without the names it starts or ends with: "chen_se crouch" is "crouch", "Mikko flank" is "flank")
		if (nn)
			strip_names(id, clause, body, charsmax(body))
		else
			copy(body, charsmax(body), clause)
		new it = clause_intent(id, body, arg, place, charsmax(place))
		if (it == I_NONE)
		{
			// (a part that's only names or fillers leaves nothing unexplained)
			new u0, t0
			words_explained(clause, u0, t0)
			if (nn && u0 == t0)
				g_ExplUsed += u0
			// just names: they're who the next part is for
			for (new k = 0; k < nn && npending < 4; k++)
				pending[npending++] = names[k]
			if (count_words(body) >= 3)
				g_ParseLeft++
			continue
		}
		new bool:dup
		for (new k = 0; k < n; k++)
			// (two go orders to different places in one line - "2 go a, rest b" - are both kept)
			// (and a flash and a smoke: "someone flash and someone smoke mid")
			if (list[k] == it && (it != I_GOTO || args[k] == arg) && (it != I_UTIL || (args[k] >> 4) == (arg >> 4)))
			{
				dup = true
				inter = false
				// ("conga time, celery takes the lead": said twice, the name's who it's for)
				if (!ntargets[k])
					for (new j = 0; j < nn; j++)
						targets[k][ntargets[k]++] = names[j]
			}
		if (dup)
			continue
		static const OTHERS[][] = { "rest", "else", "others", "someone", "somebody", "anyone", "anybody" }
		{
			new u1, t1
			words_explained(clause, u1, t1)
			g_ExplUsed += u1
		}
		words[n] = count_words(body)
		if (!n)
		{
			inter = equal(body, "hold on", 7) || equal(body, "hang on", 7) || phrase_is(body, "wait") || phrase_is(body, "hold up") || phrase_is(body, "hold on") || phrase_is(body, "hang on") || phrase_is(body, "wait wait") || phrase_is(body, "stop") || phrase_is(body, "hold") || phrase_is(body, "shoot")
		}
		crowd[n] = crowd_words(clause) || any_in(clause, OTHERS, sizeof OTHERS)
		list[n] = it
		args[n] = arg
		copy(places[n], 31, place)
		ntargets[n] = 0
		for (new k = 0; k < npending && ntargets[n] < 4; k++)
			targets[n][ntargets[n]++] = pending[k]
		for (new k = 0; k < nn && ntargets[n] < 4; k++)
		{
			new bool:have
			for (new j = 0; j < ntargets[n]; j++)
				if (targets[n][j] == names[k])
					have = true
			if (!have)
				targets[n][ntargets[n]++] = names[k]
		}
		npending = 0
		n++
	}
	// ("give it to me, steve": names at the end are who the last thing was for)
	if (npending && n && !ntargets[n - 1])
		for (new k = 0; k < npending && ntargets[n - 1] < 4; k++)
			targets[n - 1][ntargets[n - 1]++] = pending[k]
	// ("ethan, follow me. get a flash": both for ethan)
	for (new k = 1; k < n; k++)
		if (!ntargets[k] && !crowd[k] && list[k] >= I_DROP && list[k - 1] >= I_DROP)
			for (new j = 0; j < ntargets[k - 1]; j++)
				targets[k][ntargets[k]++] = targets[k - 1][j]
	// what goes together is one order
	// ("wait, what?", "hold up, thats illegal": not told to wait)
	// (and on its own "hold up", "flash!", "come" is only an order to a bot they're talking to)
	if (n == 1 && clauses == 1 && !ntargets[0] && !crowd[0] && !g_LineLang && !weak_follows(id) && (read_strict() || !talking_to_bots(id)))
	{
		static const WEAK[][] = { "hold on", "hold up", "hang on", "wait a minute", "wait a sec", "wait a second", "hold up a minute", "hold on a minute", "hold on a second", "hold on a sec", "wait", "wait wait", "hold", "come", "flash", "smoke", "nade" }
		for (new k = 0; k < sizeof WEAK; k++)
			if (phrase_is(g_ParseMsg, WEAK[k]))
				return 0
	}
	if (n == 1 && (list[0] == I_HOLD || list[0] == I_SHOOT) && inter && !ntargets[0] && clauses > 1)
		n = 0
	// ("leek stop, look at me", "hold up, go b": the stop is only what comes first; stopping to look at
	// someone is standing there till the next thing)
	for (new k = 0; k + 1 < n; k++)
	{
		if ((list[k] != I_HOLD && list[k] != I_RELEASE) || words[k] > 2 || list[k + 1] < I_FOLLOW || list[k + 1] == I_UTIL || list[k + 1] == I_BUYNADE || list[k + 1] == I_BUYCALL)
			continue
		if (list[k + 1] == I_LOOK)
		{
			list[k + 1] = I_PLAY
			args[k + 1] = PL_ATTEND
		}
		if (!ntargets[k + 1])
			for (new j = 0; j < ntargets[k]; j++)
				targets[k + 1][ntargets[k + 1]++] = targets[k][j]
		for (new m = k; m + 1 < n; m++)
		{
			list[m] = list[m + 1]
			args[m] = args[m + 1]
			words[m] = words[m + 1]
			copy(places[m], 31, places[m + 1])
			ntargets[m] = ntargets[m + 1]
			for (new j = 0; j < 4; j++)
				targets[m][j] = targets[m + 1][j]
		}
		n--
		k--
	}
	for (new again = 0; again < 2; again++)
	{
	new conga = -1, follow = -1, util = -1, buy = -1, who = -1, go = -1
	for (new k = 0; k < n; k++)
		switch (list[k])
		{
			case I_CONGA: conga = k
			case I_FOLLOW, I_COME: follow = k
			case I_UTIL: util = k
			case I_BUYNADE: buy = k
			case I_WHOHAS: who = k
			case I_GOTO: go = k
		}
	new drop = -1
	// (a conga's "follow me" and "line up" are the conga)
	if (conga >= 0 && (follow >= 0 || go >= 0))
	{
		drop = follow >= 0 ? follow : go
		if (!ntargets[conga] && ntargets[drop] && drop == go)
			for (new j = 0; j < ntargets[drop]; j++)
				targets[conga][ntargets[conga]++] = targets[drop][j]
	}
	// ("come with me, lets rush a": with them)
	else if (follow >= 0 && go >= 0 && !ntargets[go] && !ntargets[follow] && list[follow] == I_FOLLOW && !crowd[go])
	{
		drop = go
		// (with them; if they don't set off, on ahead)
		new spot = args[go] & 0xFF
		if (spot == SPOT_A || spot == SPOT_B || spot == SPOT_MID)
			formatex(g_LineTogether, charsmax(g_LineTogether), "%s %s", (args[go] & SPOT_RUSH) ? "rush" : "go", spot == SPOT_A ? "a" : spot == SPOT_B ? "b" : "mid")
	}
	// ("anyone got a flash? flash b": the flash; "flash it, the b site": there)
	else if (util >= 0 && go >= 0 && (args[util] & 15) == (args[go] & 15))
		drop = go
	else if (who >= 0 && util >= 0)
		drop = who
	// ("buy a grenade and throw it")
	else if (buy >= 0 && util >= 0)
	{
		g_LineThrow = true
		g_LineThrowArg = args[util]
		copy(g_LineThrowPlace, charsmax(g_LineThrowPlace), places[util])
		drop = util
	}
	if (drop < 0)
		break
	{
		for (new k = drop; k < n - 1; k++)
		{
			list[k] = list[k + 1]
			args[k] = args[k + 1]
			copy(places[k], 31, places[k + 1])
			ntargets[k] = ntargets[k + 1]
			for (new j = 0; j < 4; j++)
				targets[k][j] = targets[k + 1][j]
		}
		n--
	}
	}
	return n
}

// The time on an order taken out before it's read ("circle around me for 2 minutes" is
// "circle around me"): from "for", "till" or "until" to the next part of the line
strip_duration(msg[], len)
{
	static const KEYS[][] = { " for ", " till ", " until ", " til " }
	for (new k = 0; k < sizeof KEYS; k++)
	{
		new at = contain(msg, KEYS[k])
		if (at < 0)
			continue
		new end = at + 1, rest[160]
		while (msg[end] && msg[end] != ',' && !equal(msg[end], " and ", 5) && !equal(msg[end], " then ", 6))
			end++
		new part[96]
		copy(part, min(end - at, charsmax(part)), msg[at])
		if (order_secs(part) == 0.0)
			continue
		// ("everyone for 2 minutes follow me", from a language that says the time first: just
		// "for 2 minutes" goes, the order after it stays)
		if (k == 0)
		{
			new e = at + 5, bool:num
			while (msg[e] == ' ' || msg[e] == ':' || isdigit(msg[e]))
				if (isdigit(msg[e++]))
					num = true
			if (num)
			{
				while (msg[e] && msg[e] != ' ' && msg[e] != ',')
					e++
				if (e < end)
				{
					copy(part, min(e - at, charsmax(part)), msg[at])
					if (order_secs(part) != 0.0)
						end = e
				}
			}
		}
		copy(rest, charsmax(rest), msg[end])
		msg[at] = 0
		add(msg, len, rest)
	}
}

// ---- orders for later: "... when we get to the tunnel", "... when i say", "... next round" -----
enum { LATER_NONE, LATER_PLACE, LATER_WORD, LATER_ROUND, LATER_STILL }
new g_Later[33], g_LaterText[33][128], bool:g_LaterTeam[33], Float:g_LaterAt[33][3], g_LaterRound[33], g_LaterUser[33], Float:g_LaterSet[33]
// (g_LastOrder: by g_HeardMsg)

// Where the part of a line around `at` starts and ends (commas, stops, " and ", " then ")
clause_bounds(const msg[], at, &from, &to)
{
	from = 0
	for (new i = 0; i < at; i++)
	{
		if (msg[i] == ',' || msg[i] == '.' || msg[i] == '?' || msg[i] == '!')
			from = i + 1
		else if (equal(msg[i], " and ", 5) && i + 5 <= at)
			from = i + 5
		else if (equal(msg[i], " then ", 6) && i + 6 <= at)
			from = i + 6
	}
	to = at
	while (msg[to] && msg[to] != ',' && msg[to] != '.' && msg[to] != '?' && msg[to] != '!' && !equal(msg[to], " and ", 5) && !equal(msg[to], " then ", 6))
		to++
}

// Takes the part for later out of a line and keeps it; what's left is done now. `piece`: that part,
// `where`: the place it waits for. LATER_NONE: nothing for later in it
later_split(msg[], len, piece[], plen, where[], wlen)
{
	static const PL[][] = { "when we get to", "when we reach", "when we are at", "when were at", "when we arrive at", "when i get to", "when you get to", "once we get to",
		"once we are at", "once were at", "as soon as we get to", "when we hit", "when im at", "when i am at", "when i reach", "when you reach", "when we get in", "when were in" }
	static const WO[][] = { "when i say so", "when i say go", "when i say now", "when i say", "when i tell you", "on my mark", "on my go", "on my signal", "on my word", "on my call", "on three", "on 3", "on the count of three" }
	piece[0] = where[0] = 0
	new at = -1, l, kind
	for (new i = 0; i < sizeof PL && at < 0; i++)
		if ((at = word_at(msg, PL[i])) >= 0)
		{
			l = strlen(PL[i])
			kind = LATER_PLACE
		}
	for (new i = 0; i < sizeof WO && at < 0; i++)
		if ((at = word_at(msg, WO[i])) >= 0)
		{
			l = strlen(WO[i])
			kind = LATER_WORD
		}
	if (at < 0)
		return LATER_NONE
	new from, to
	clause_bounds(msg, at, from, to)
	if (kind == LATER_PLACE)
		copy(where, min(wlen, to - at - l), msg[at + l])
	copy(piece, min(plen, at - from), msg[from])
	trim(piece)
	trim(where)
	// ("when we get to the tunnel, flash the site": the part after it)
	if (!piece[0])
	{
		new f2, t2
		while (msg[to] == ',' || msg[to] == '.' || msg[to] == ' ')
			to++
		if (msg[to])
		{
			clause_bounds(msg, to, f2, t2)
			copy(piece, min(plen, t2 - to), msg[to])
			trim(piece)
			to = t2
		}
	}
	new rest[160]
	copy(rest, charsmax(rest), msg[to])
	msg[from] = 0
	add(msg, len, rest)
	trim(msg)
	// (a "," or an " and" left at the end)
	new n = strlen(msg)
	while (n > 0 && (msg[n - 1] == ',' || msg[n - 1] == ' ' || msg[n - 1] == '.'))
		msg[--n] = 0
	if (n > 4 && equal(msg[n - 4], " and"))
		msg[n - 4] = 0
	return piece[0] ? kind : LATER_NONE
}

// True when all of the line is for later
bool:later_take(id, msg[], len, bool:team)
{
	new piece[128], where[48], copyof[160]
	copy(copyof, charsmax(copyof), msg)
	new kind = later_split(msg, len, piece, charsmax(piece), where, charsmax(where))
	if (kind)
	{
		new list[3], args[3], places[3][32], targets[3][4], nt[3]
		new bool:ok = parse_intents(id, piece, list, args, places, targets, nt) > 0 && list[0] >= I_DROP
		if (ok && kind == LATER_PLACE)
		{
			new probe[64], spot, place[32], label[32]
			formatex(probe, charsmax(probe), "go %s", where)
			ok = goto_target(probe, spot, place, charsmax(place))
			if (!ok)
			{
				// (tunnel, tunnels)
				new l = strlen(probe)
				if (probe[l - 1] == 's')
					probe[l - 1] = 0
				else
					add(probe, charsmax(probe), "s")
				ok = goto_target(probe, spot, place, charsmax(place))
			}
			ok = ok && req_target(id, spot, place, g_LaterAt[id], label, charsmax(label))
		}
		if (!ok)
		{
			// (no such place: now, then - without the "when")
			if (kind == LATER_PLACE && piece[0])
				formatex(msg, len, "%s%s%s", msg, msg[0] ? "," : "", piece)
			else
				copy(msg, len, copyof)
			return false
		}
		later_keep(id, kind, piece, team)
		return !msg[0]
	}
	// next round: buying, rules and eco calls know about it themselves
	if ((word_in(msg, "next round") || word_in(msg, "next time")) && !word_in(msg, "only") && !word_in(msg, "eco") && !word_in(msg, "save") && !word_in(msg, "force"))
	{
		new at = word_at(msg, "next round")
		if (at < 0)
			at = word_at(msg, "next time")
		new from, to
		clause_bounds(msg, at, from, to)
		if (nade_word(msg))
		{
			// (the dead: what they say besides the grenades is for next round too)
			if (is_user_alive(id))
				return false
			copy(piece, charsmax(piece), msg[to])
			while (piece[0] == ',' || piece[0] == ' ' || piece[0] == '.')
				copy(piece, charsmax(piece), piece[1])
			msg[to] = 0
		}
		else
		{
			copy(piece, charsmax(piece), msg)
			replace_word(piece, charsmax(piece), "next round", "")
			replace_word(piece, charsmax(piece), "next time", "")
			trim(piece)
		}
		new list[3], args[3], places[3][32], targets[3][4], nt[3]
		if (!piece[0] || parse_intents(id, piece, list, args, places, targets, nt) < 1 || list[0] < I_DROP)
		{
			copy(msg, len, copyof)
			return false
		}
		later_keep(id, LATER_ROUND, piece, team)
		if (!nade_word(msg))
			msg[0] = 0
		return !msg[0]
	}
	return false
}

later_keep(id, kind, const piece[], bool:team)
{
	g_Later[id] = kind
	copy(g_LaterText[id], charsmax(g_LaterText[]), piece)
	g_LaterTeam[id] = team
	g_LaterRound[id] = g_Round
	g_LaterUser[id] = get_user_userid(id)
	g_LaterSet[id] = get_gametime()
	trace_add(g_TrDecision, charsmax(g_TrDecision), kind == LATER_PLACE ? "when there" : kind == LATER_WORD ? "when told" : "next round")
	new b = talker_mate(id)
	if (b && can_answer(b, id))
		answer_soon(b, "r_req_ok", id, !teams_off(), 0.5)
}

later_run(id)
{
	new text[128]
	copy(text, charsmax(text), g_LaterText[id])
	new kind = g_Later[id]
	g_Later[id] = LATER_NONE
	copy(g_HeardMsg, charsmax(g_HeardMsg), text)
	if (get_pcvar_num(g_pAskTest) >= 2)
		server_print("[bc] later %d ^"%s^"", id, text)
	// (the rest of a line heard before - "lets all stack b" then, standing still, "together"; "hold b, rush a
	// when there": still that line, so a bot that answered it doesn't answer again. "now", said for a later
	// one, is a line of its own)
	g_SameLine = kind != LATER_WORD
	heard_intents(id, text, addressed(text), g_LaterTeam[id], false)
	g_SameLine = false
}

later_tick(id, Float:now)
{
	if (!g_Later[id])
		return
	if (!is_user_connected(id) || get_user_userid(id) != g_LaterUser[id] || now - g_LaterSet[id] > 240.0)
	{
		g_Later[id] = LATER_NONE
		return
	}
	if (g_Later[id] == LATER_ROUND)
	{
		if (g_Round > g_LaterRound[id] && !g_Freeze && now - g_RoundLiveAt > 1.5)
			later_run(id)
		return
	}
	if (g_LaterRound[id] != g_Round)
	{
		g_Later[id] = LATER_NONE
		return
	}
	if (g_Later[id] == LATER_STILL)
	{
		new Float:o[3]
		pev(id, pev_origin, o)
		if (g_Freeze)
			g_LaterSet[id] = now
		else if (!is_user_alive(id) || get_distance_f(o, g_LaterAt[id]) > 350.0)
			g_Later[id] = LATER_NONE
		else if (now - g_LaterSet[id] > 8.0)
			later_run(id)
		return
	}
	if (g_Later[id] == LATER_PLACE && is_user_alive(id))
	{
		new Float:o[3]
		pev(id, pev_origin, o)
		if (get_distance_f(o, g_LaterAt[id]) < 450.0)
			later_run(id)
	}
}

// "now", "go": what they said to do when they say. "come on", "again": the last order once more
bool:again_said(id, const msg[], bool:team)
{
	new plain[64]
	copy(plain, charsmax(plain), msg)
	new l = strlen(plain)
	while (l > 0 && !isalnum(plain[l - 1]))
		plain[--l] = 0
	static const NOW[][] = { "now", "go", "go now", "ok now", "ok go", "do it", "three", "3", "one two three", "1 2 3", "three go", "do it now", "now now", "go go", "go go go", "throw it", "flash now" }
	if (g_Later[id] == LATER_WORD)
		for (new i = 0; i < sizeof NOW; i++)
			if (equal(plain, NOW[i]))
			{
				later_run(id)
				return true
			}
	if (g_LastOrder[id][0] && get_gametime() - g_LastOrderAt[id] < 20.0 && again_repeats(plain, g_LastOrderSure[id]))
	{
		new text[128]
		copy(text, charsmax(text), g_LastOrder[id])
		copy(g_HeardMsg, charsmax(g_HeardMsg), text)
		g_LastOrderAt[id] = get_gametime()
		return heard_intents(id, text, addressed(text), team, false)
	}
	return false
}

// Whether a line on its own says the last order again. "again", "do it": always. "come on", "cmon": only after an
// order the matching read whole itself; after the model's (it may have read an order into talk: "you guys stand
// around like statues" -> statues, then "come on guys" isn't statues again) the line goes on and is read for itself
bool:again_repeats(const plain[], bool:sure)
{
	static const MORE[][] = { "again", "do it again", "one more time", "i said do it", "do it" }
	static const LOOSE[][] = { "come on", "cmon", "come on guys", "come on man", "well" }
	for (new i = 0; i < sizeof MORE; i++)
		if (equal(plain, MORE[i]))
			return true
	if (sure)
		for (new i = 0; i < sizeof LOOSE; i++)
			if (equal(plain, LOOSE[i]))
				return true
	return false
}

// Whether a bare "hold on", "come", "flash" can be an order: only just after a sure order of theirs (see g_LastOrderSure)
bool:weak_follows(id)
{
	return g_LastOrderAt[id] > 0.0 && get_gametime() - g_LastOrderAt[id] <= 8.0 && g_LastOrderSure[id]
}

// Questions and requests in what someone said; true when there were some (then nothing else
// answers the line). An unaddressed "kys" isn't a request: it's an insult, answered as one
bool:heard_intents(id, const msg[], to, bool:team, bool:typed)
{
	new list[3], args[3], places[3][32], targets[3][4], ntargets[3]
	new n = parse_intents(id, msg, list, args, places, targets, ntargets)
	g_LineIntents = n
	if (!g_SameLine)
		g_LineSerial++
	if (!n)
		return false
	// ("circle around me for 2 minutes", "hold b till the bomb is planted": a time on it)
	g_LineSecs = order_secs(msg)
	new you = to ? 0 : you_bot(id, msg, team)
	if (you && ((team && get_user_team(you) != get_user_team(id)) || you == id))
		you = 0
	// ("can you guys follow me", "you two come here": the "you" is several, not the last one talking)
	if (you && crowd_words(msg))
		you = 0
	// (a "you" read as the last one talking, who can't hear it now - dead, to someone alive: the line is the
	// team's, not lost on them; "two of you go mid" went unanswered that way)
	if (you && !can_answer(you, id))
		you = 0
	// asked straight out: someone who knows nearly always answers
	static const QW[][] = { "how", "where", "wheres", "who", "whos", "what", "whats", "anyone", "any", "which", "hows" }
	new first[16]
	copyc(first, charsmax(first), msg, ' ')
	g_Direct = contain(msg, "?") != -1
	for (new i = 0; i < sizeof QW && !g_Direct; i++)
		if (equal(first, QW[i]))
			g_Direct = true
	// who's busy typing now (before this line's own answers are queued)
	new Float:now = get_gametime()
	for (new b = 1; b <= MaxClients; b++)
		g_WasBusy[b] = is_user_connected(b) && is_user_bot(b) && named_busy(b, now)
	static const INAME[][] = { "none", "money", "gun", "whohas", "hp", "left", "seen", "whereyou", "bomb", "sure", "kills", "armor", "theirs", "info",
		"drop", "release", "follow", "hold", "goto", "come", "spray", "jump", "crouch", "kys", "plant", "givebomb",
		"buycall", "util", "fake", "defuse", "buyfor", "circle", "dance", "look", "lineup", "sayhi", "shooteach", "crazy", "conga", "shoot", "pair",
		"trade", "boost", "guard", "duel", "rule", "hideseek", "bow", "gunpile", "teach", "race", "roast", "praise", "buynade", "nades", "doit", "play" }
	new Float:extra = 0.0, handled
	for (new k = 0; k < n; k++)
	{
		new it = list[k]
		// "you" for a team question is a teammate ("u got money?" to the enemy who just talked: no)
		new def = to ? to : (you && (it >= I_DROP || get_user_team(you) == get_user_team(id))) ? you : 0
		// an unaddressed "kys" is an insult (answered as one), not a request
		if (it == I_KYS && !ntargets[k] && !def)
			continue
		trace_add(g_TrIntents, charsmax(g_TrIntents), INAME[it])
		new Float:most = -1.0
		// a callout is for the whole team, whoever's named
		if (it == I_INFO)
		{
			most = info_heard(id, args[k] & 15, places[k], team, extra, args[k] >> 4)
			if (most >= 0.0)
			{
				handled++
				extra += most
			}
			continue
		}
		// ("kill napoleon", "protect nap": who it's about, not who's told)
		if (it == I_PLAY && (args[k] == PL_KILL || args[k] == PL_KNIFEHIM || args[k] == PL_LEAVEHIM || args[k] == PL_SURROUND || args[k] == PL_PROTECT || args[k] == PL_COPYBOT))
		{
			new mate = (args[k] == PL_PROTECT || args[k] == PL_COPYBOT) ? casual_friend(id) : 0, keep
			for (new t = 0; t < ntargets[k]; t++)
				if (get_user_team(targets[k][t]) == get_user_team(id) && targets[k][t] != mate)
					targets[k][keep++] = targets[k][t]
			ntargets[k] = keep
			if (def == mate)
				def = 0
		}
		// (by voice a name on the other side is mostly one heard wrong, and nobody there hears it: the team's)
		if (!typed && team && it >= I_DROP)
		{
			new mates
			for (new t = 0; t < ntargets[k]; t++)
				if (get_user_team(targets[k][t]) == get_user_team(id))
					mates++
			if (!mates)
				ntargets[k] = 0
		}
		if (!ntargets[k])
			most = it >= I_DROP ? request(id, def, it, args[k], places[k], team, typed, extra) : question(id, def, it, args[k], extra)
		new bool:theirs
		for (new t = 0; t < ntargets[k]; t++)
		{
			new b = targets[k][t]
			if (b == id || (team && get_user_team(b) != get_user_team(id)))
			{
				// (the other side doesn't see team chat)
				if (b != id)
				{
					theirs = true
					trace_add(g_TrDecision, charsmax(g_TrDecision), "named enemy in team chat")
				}
				continue
			}
			new Float:e = it >= I_DROP ? request(id, b, it, args[k], places[k], team, typed, extra + float(t) * 0.8) : question(id, b, it, args[k], extra + float(t) * 0.8)
			most = floatmax(most, e)
		}
		// (an order for someone on the other side: a teammate says so, nobody says ok to it for them)
		if (most < 0.0 && theirs && it >= I_DROP && !teams_off())
		{
			new mate = talker_mate(id)
			if (mate)
				answer_soon(mate, "r_req_theirs", id, true, extra)
			most = 1.5
		}
		// (a question that doesn't apply here, as in free for all: not taken, so a named bot
		// still answers the usual way)
		if (most < 0.0)
			continue
		handled++
		extra += most
	}
	g_LineSecs = 0.0
	return handled > 0
}

bool:trait(bot, const key[], const value[])
{
	return LibraryExists("gm_people", LibType_Library) && people_match(bot, 0, key, "=", value) == 1
}

// Whether this bot can answer what this person said where they'd see it: with sv_alltalk 0 the
// living don't see what the dead (and spectators) type, so only the dead answer them; a dead
// bot answers someone alive only if the dead are heard (alltalk, or gm_botchat_deadchat)
bool:can_answer(bot, human)
{
	if (bot == human)
		return false
	if (test_asker(human))
		return true
	new bool:alltalk = get_cvar_num("sv_alltalk") != 0
	if (!is_user_alive(human) && !alltalk)
		return !is_user_alive(bot)
	if (!is_user_alive(bot))
		return !is_user_alive(human) || alltalk || get_pcvar_num(g_pDeadChat) != 0
	return true
}

// ---- answers ----

// A teammate bot to answer: alive (the dead know the money, the count and what they watched,
// when they can be heard), close by, the one that saw something; not one in a fight if
// there's another
pick_mate(human, it, arg, not = 0)
{
	new t = get_user_team(human), list[32], Float:w[32], n, Float:total
	new Float:ho[3], Float:o[3], bool:halive = bool:is_user_alive(human)
	if (halive)
		pev(human, pev_origin, ho)
	new Float:now = get_gametime()
	for (new i = 1; i <= MaxClients; i++)
	{
		if (i == not || i == human || !is_user_connected(i) || !is_user_bot(i) || get_user_team(i) != t || bot_afk(i) || g_AiState[i] || !can_answer(i, human))
			continue
		new bool:alive = bool:is_user_alive(i)
		if (!alive && it != I_MONEY && it != I_LEFT && it != I_SEEN && it != I_BOMB && it != I_KILLS)
			continue
		if (it == I_WHOHAS && !(alive && has_item(i, arg)))
			continue
		new Float:wt = alive ? 3.0 : 1.0
		if (it == I_SEEN)
		{
			if (now - g_BotSawAt[i] < 30.0)
				wt += 5.0
			if (!alive)
				wt += 1.0
		}
		if (alive && halive)
		{
			pev(i, pev_origin, o)
			if (get_distance_f(ho, o) < 1000.0)
				wt += 2.0
		}
		if (in_combat(i))
			wt *= 0.15
		list[n] = i
		w[n++] = wt
		total += wt
	}
	if (!n)
		return 0
	new Float:r = random_float(0.0, total)
	for (new k = 0; k < n; k++)
	{
		r -= w[k]
		if (r <= 0.0)
			return list[k]
	}
	return list[n - 1]
}

// A question with a real answer, in team chat (in free for all nobody tells anyone what they
// have or where they are). How much later the next thing said on the same line comes
Float:question(id, to, it, arg, Float:extra)
{
	new t = get_user_team(id)
	if (teams_off() || (t != 1 && t != 2) || (g_SteeredMode && it != I_LEFT && it != I_SEEN))
	{
		// free for all: everyone's an enemy, so the one named laughs it off
		if (teams_off() && to && can_answer(to, id) && !g_WasBusy[to])
		{
			trace_bot(to)
			trace_add(g_TrDecision, charsmax(g_TrDecision), "ffa")
			if (random_float(0.0, 1.0) < 0.7)
				answer(to, "r_ask_enemy", id, false, extra)
			return 1.5
		}
		trace_add(g_TrDecision, charsmax(g_TrDecision), "not here")
		return -1.0
	}
	new Float:now = get_gametime()
	if (it == I_SURE)
	{
		new b = g_AskBot[id]
		if (b && is_user_connected(b) && can_answer(b, id) && random_float(0.0, 1.0) < 0.7 && answer(b, "r_sure", id, true, extra))
			return 1.5
		return 0.0
	}
	if (it == I_THEIRS)
		return theirs_heard(id, to, extra)
	static const SEC[][] = { "", "r_money", "r_gun", "r_whohas_me", "r_hp", "r_left", "r_where", "r_whereme", "r_bomb", "", "r_kills", "r_armor" }
	static const Float:CHANCE[] = { 0.0, 0.75, 0.7, 0.85, 0.75, 0.6, 0.7, 0.75, 0.65, 0.0, 0.7, 0.7 }
	new Float:chance = CHANCE[it]
	new bot = to
	// (round 3) asked by name while it's still answering someone else: the question waits for it
	if (bot && g_WasBusy[bot] && can_answer(bot, id) && g_LineIntents == 1 && get_user_team(bot) == t && defer_line(id, bot, g_LineTeam, g_LineTyped))
	{
		trace_bot(bot)
		trace_add(g_TrDecision, charsmax(g_TrDecision), "waits")
		return 1.0
	}
	// one who can't be heard (dead, to someone alive), or still typing, leaves it to the others
	if (bot && (!can_answer(bot, id) || g_WasBusy[bot]))
		bot = 0
	// asked someone on the other side: a joke now and then
	if (bot && get_user_team(bot) != t)
	{
		if (random_float(0.0, 1.0) < 0.4 * (0.6 + 0.4 * personality()) && !named_busy(bot, now))
			answer(bot, "r_ask_enemy", id, false, extra)
		return 1.5
	}
	if (it == I_WHOHAS)
	{
		if (!bot || !is_user_alive(bot) || !has_item(bot, arg))
			bot = pick_mate(id, it, arg)
		if (!bot)
		{
			// nobody has one: someone says so, more often when asked straight out
			new b = pick_mate(id, I_MONEY, 0)
			trace_bot(b)
			if (b && answer(b, "r_whohas_none", id, true, extra))
				trace_add(g_TrDecision, charsmax(g_TrDecision), "nobody")
			else
				trace_add(g_TrDecision, charsmax(g_TrDecision), b ? "couldn't say" : "no one to answer")
			return 1.0
		}
	}
	else if (!bot)
		bot = pick_mate(id, it, arg)
	if (!bot)
	{
		// everyone who could answer is still typing (a busy pub at Chatty): asked straight out,
		// the question waits for one of them (the bomb's carrier, for "wheres the bomb")
		new wait = 0
		if ((to || g_Direct || get_pcvar_num(g_pLevel) >= 3) && g_LineIntents == 1)
		{
			wait = to && is_user_connected(to) && get_user_team(to) == t ? to : 0
			if (!wait && it == I_BOMB)
				wait = bomb_carrier(t)
			for (new i = 1; i <= MaxClients && (!wait || !is_user_bot(wait)); i++)
				if (i != id && is_user_alive(i) && is_user_bot(i) && get_user_team(i) == t && !bot_afk(i) && can_answer(i, id))
					wait = i
		}
		if (wait && is_user_bot(wait) && defer_line(id, wait, g_LineTeam, g_LineTyped))
		{
			trace_bot(wait)
			trace_add(g_TrDecision, charsmax(g_TrDecision), "all typing, waits")
			return 1.0
		}
		trace_add(g_TrDecision, charsmax(g_TrDecision), "no one to answer")
		return 0.0
	}
	if (to)
		chance = 0.92
	else if (g_Direct)
		chance = floatmax(chance, 0.85)
	chance *= 0.75 + 0.25 * personality()
	// (Chatty: a question asked of someone, or straight out, always gets its answer; to the
	// team in passing nearly always)
	if (get_pcvar_num(g_pLevel) >= 3)
		chance = (to || g_Direct) ? 1.0 : floatmax(chance, 0.9)
	trace_bot(bot)
	if (random_float(0.0, 1.0) > chance)
	{
		trace_add(g_TrDecision, charsmax(g_TrDecision), "chance")
		return 0.0
	}
	if (!answer(bot, SEC[it], id, true, extra + random_float(0.0, 0.8)))
	{
		trace_add(g_TrDecision, charsmax(g_TrDecision), "no line")
		return 0.0
	}
	trace_add(g_TrDecision, charsmax(g_TrDecision), "answer")
	g_AskBot[id] = bot
	g_AskIntent[id] = it
	g_AskAt[id] = now
	g_NamedNext[bot] = now + 3.0
	g_HeardRun++
	g_HeardRunAt = now
	g_NextHeard = now + random_float(2.0, 4.0)
	// asked to the team ("money?"): a couple of them answer
	if (!to && (it == I_MONEY || it == I_GUN || it == I_HP || it == I_WHEREYOU || it == I_KILLS || it == I_ARMOR) && random_float(0.0, 1.0) < 0.45 * (0.5 + 0.5 * personality()))
	{
		new other = pick_mate(id, it, arg, bot)
		if (other)
			answer(other, SEC[it], id, true, extra + random_float(1.5, 3.5), true)
	}
	return 2.0
}

// ---- requests ----

// Loner-Strike's game DLL can be told what to do: there, with the bots playing the way it
// makes them (not the original style: bot_ls_fight 0 or gm_botstyle 0)
bool:puppets_ok()
{
	if (!g_Fork)
		return false
	new p = get_cvar_pointer("bot_ls_fight")
	return (!p || get_pcvar_num(p) != 0) && get_cvar_num("gm_botstyle") != 0
}

// The nearest living teammate bot to someone (any one if they're dead), not one of `skip`;
// one that can see what they typed
new bool:g_NoShare                       // the order being given doesn't take another person's bots

// Whose order this bot is on, when it's another person's on the team (0: free, or `human`'s own)
order_owner(bot, human)
{
	new o = g_ReqFor[bot]
	if (!o || o == human || o > MaxClients || !is_user_connected(o) || (is_user_bot(o) && !get_pcvar_num(g_pAskTest)) || get_user_team(o) != get_user_team(bot)
		|| get_user_userid(o) != g_ReqForUser[bot] || !req_live(bot))
		return 0
	return o
}

// How many bots are on someone's order
order_mine(human)
{
	new n
	for (new b = 1; b <= MaxClients; b++)
		if (is_user_alive(b) && is_user_bot(b) && g_ReqFor[b] == human && req_live(b))
			n++
	return n
}

// Several people, one rule: a bot named does as whoever asked last says; "everyone" is the newest; with
// nobody named, the free ones go first, and bots are shared out evenly. May `human` have this one?
// 2 it's free (or theirs), 1 it's someone's who has more, 0 no
order_may(bot, human)
{
	new o = order_owner(bot, human)
	if (!o)
		return 2
	// (said to everyone: all of them, but one that's only just heard someone else out)
	if (team_asked(g_HeardMsg))
		return get_gametime() - g_ReqSetAt[bot] < 5.0 ? 0 : 2
	// ("stop", "wait" are for their own)
	if (g_NoShare)
		return 0
	return order_share(order_mine(o), order_mine(human))
}

// One more from someone with that many, to someone with this many
order_share(theirs, mine)
{
	return theirs - mine >= 2 ? 1 : 0
}

nearest_mate(human, const skip[], nskip)
{
	new t = get_user_team(human), best, Float:bestd = 999999.0
	new Float:ho[3], Float:o[3], bool:halive = bool:is_user_alive(human)
	if (halive)
		pev(human, pev_origin, ho)
	for (new i = 1; i <= MaxClients; i++)
	{
		if (i == human || !is_user_alive(i) || !is_user_bot(i) || get_user_team(i) != t || !can_answer(i, human))
			continue
		// (gm_botchat_obey 3: one writing an answer, or afk, still gets the order)
		if (!obey_always() && (bot_afk(i) || g_AiState[i]))
			continue
		new bool:skipped
		for (new k = 0; k < nskip; k++)
			if (skip[k] == i)
				skipped = true
		if (skipped)
			continue
		pev(i, pev_origin, o)
		new may = order_may(i, human)
		if (!may)
			continue
		new Float:d = (halive ? get_distance_f(ho, o) : random_float(0.0, 1000.0)) + (may == 1 ? 50000.0 : 0.0)
		if (d < bestd)
		{
			bestd = d
			best = i
		}
	}
	return best
}

// Where someone is aiming: the wall (or floor) it hits, and which way that faces
bool:aim_point(id, Float:end[3], Float:normal[3])
{
	if (!is_user_alive(id))
		return false
	new Float:eye[3], Float:ofs[3], Float:ang[3], Float:fwd[3], Float:to[3]
	pev(id, pev_origin, eye)
	pev(id, pev_view_ofs, ofs)
	pev(id, pev_v_angle, ang)
	angle_vector(ang, ANGLEVECTOR_FORWARD, fwd)
	for (new i = 0; i < 3; i++)
	{
		eye[i] += ofs[i]
		to[i] = eye[i] + fwd[i] * 3000.0
	}
	new tr = create_tr2()
	engfunc(EngFunc_TraceLine, eye, to, IGNORE_MONSTERS, id, tr)
	new Float:f
	get_tr2(tr, TR_flFraction, f)
	get_tr2(tr, TR_vecEndPos, end)
	get_tr2(tr, TR_vecPlaneNormal, normal)
	free_tr2(tr)
	return f < 1.0
}

// Somewhere a player can stand near `at`: floor under it within reach, room for a player, not
// too steep; stepping back towards `from` (up to about 300 units) until there is
bool:walkable_near(const Float:at[3], const Float:from[3], Float:out[3])
{
	new Float:dir[3], Float:len
	for (new i = 0; i < 3; i++)
		dir[i] = from[i] - at[i]
	dir[2] = 0.0
	len = floatmax(floatsqroot(dir[0] * dir[0] + dir[1] * dir[1]), 1.0)
	new tr = create_tr2()
	new bool:ok
	for (new step = 0; step <= 6 && !ok; step++)
	{
		new Float:p[3], Float:down[3], Float:f, Float:n[3]
		p[0] = at[0] + dir[0] / len * 50.0 * float(step)
		p[1] = at[1] + dir[1] / len * 50.0 * float(step)
		p[2] = at[2] + 16.0
		down = p
		down[2] -= 300.0
		engfunc(EngFunc_TraceLine, p, down, IGNORE_MONSTERS, 0, tr)
		get_tr2(tr, TR_flFraction, f)
		get_tr2(tr, TR_vecPlaneNormal, n)
		if (f >= 1.0 || n[2] < 0.7)
			continue
		get_tr2(tr, TR_vecEndPos, out)
		// room to stand (the player's box, its middle 37 units up)
		new Float:mid[3]
		mid = out
		mid[2] += 37.0
		engfunc(EngFunc_TraceHull, mid, mid, IGNORE_MONSTERS, HULL_HUMAN, 0, tr)
		if (!get_tr2(tr, TR_StartSolid) && !get_tr2(tr, TR_AllSolid))
			ok = true
	}
	free_tr2(tr)
	return ok
}

// The bomb sites' letters: a target named for its site ("bombsite_b"), else the map's order
name_sites()
{
	for (new i = 0; i < 3; i++)
		g_SiteLetter[i] = 'a' + i
	g_SiteFixed[0] = g_SiteFixed[1] = false
	new ent = -1, k, bool:named[3]
	while ((ent = engfunc(EngFunc_FindEntityByString, ent, "classname", "func_bomb_target")) > 0 && k < 3)
	{
		named[k] = site_from_name(ent, k)
		k++
	}
	ent = -1
	while ((ent = engfunc(EngFunc_FindEntityByString, ent, "classname", "info_bomb_target")) > 0 && k < 3)
	{
		named[k] = site_from_name(ent, k)
		k++
	}
	// two sites with the same letter: the one named keeps it
	if (g_SiteCount >= 2 && g_SiteLetter[0] == g_SiteLetter[1])
	{
		new other = g_SiteLetter[0] == 'a' ? 'b' : 'a'
		if (named[1] && !named[0])
			g_SiteLetter[0] = other
		else
			g_SiteLetter[1] = other
	}
}

bool:site_from_name(ent, k)
{
	new name[32]
	pev(ent, pev_targetname, name, charsmax(name))
	strtolower(name)
	new l = strlen(name), c = l ? name[l - 1] : 0
	if (l >= 2 && (c == 'a' || c == 'b') && (!isalpha(name[l - 2]) || (l >= 5 && (equal(name[l - 5], "site", 4) || equal(name[l - 5], "bomb", 4)))))
	{
		g_SiteLetter[k] = c
		return true
	}
	return false
}

// A place of more than one word: each telling word of it is that place, as long as no other
// place has the word too ("long a": "long"; "upper tunnel" and "lower tunnel": not "tunnel")
place_words(const place[])
{
	// other words people use for a place (dust2's Catwalk is "cat", "catwalk" or "short";
	// inferno's Apartments "apps")
	static const ALIAS_OF[][] = { "cat", "cat", "apartments", "apartments" }
	static const ALIAS[][] = { "catwalk", "short", "apps", "apartment" }
	for (new i = 0; i < sizeof ALIAS; i++)
		if (equal(place, ALIAS_OF[i]))
			TrieSetString(g_PlaceWord, ALIAS[i], place)
	if (contain(place, " ") == -1)
		return
	static const PLAIN[][] = { "upper", "lower", "spawn", "side", "the", "back", "front", "top", "bottom", "middle", "inner",
		"outer", "near", "far", "left", "right", "small", "big" }
	new word[24], i, k
	while (place[i])
	{
		while (place[i] == ' ')
			i++
		k = 0
		while (place[i] && place[i] != ' ')
		{
			if (k < 23)
				word[k++] = place[i]
			i++
		}
		word[k] = 0
		if (k < 3)
			continue
		new bool:plain
		for (new p = 0; p < sizeof PLAIN; p++)
			if (equal(word, PLAIN[p]))
				plain = true
		if (plain)
			continue
		new had[32]
		if (TrieGetString(g_PlaceWord, word, had, charsmax(had)))
		{
			if (had[0] && !equal(had, place))
				TrieSetString(g_PlaceWord, word, "")
		}
		else
			TrieSetString(g_PlaceWord, word, place)
	}
}

// The nav names a place a site ("BombsiteA" -> "a"): the site nearest where someone stood in it
// is that letter (and on a two-site map, the other one the other letter)
place_learned(const place[], const Float:at[3])
{
	if (g_SiteCount < 2 || place[1] || (place[0] != 'a' && place[0] != 'b'))
		return
	new which = place[0] - 'a'
	if (g_SiteFixed[which])
		return
	new best = -1, Float:bestd = 1500.0
	for (new i = 0; i < g_SiteCount; i++)
	{
		new Float:d = get_distance_f(at, g_Sites[i])
		if (d < bestd)
		{
			bestd = d
			best = i
		}
	}
	if (best < 0)
		return
	g_SiteFixed[which] = true
	g_SiteLetter[best] = place[0]
	if (g_SiteCount == 2)
		g_SiteLetter[1 - best] = place[0] == 'a' ? 'b' : 'a'
}

// The bot brain's site letters (cvar ls_sites, "a x y b x y", from the nav's BombsiteA /
// BombsiteB places, set once a nav loads): the real names, not the map's entity order (on 1.6
// there's no radar place message to learn them from - dust2's came out backwards)
// Stock 1.6 maps whose sites a learned nav can't name (no place names): which bomb site is
// which, worked out from Condition Zero's hand-made navs and checked against each 1.6 map's
// own bomb site positions (CZ changed some maps, so only clear matches are here): the map,
// then a site's middle and its letter, twice. Nuke's sites sit one above the other and aren't
// listed
static const SITE_MAPS[][] = { "de_airstrip", "de_aztec", "de_cbble", "de_chateau", "de_dust", "de_dust2", "de_inferno",
	"de_piranesi", "de_storm", "de_survivor", "de_train", "de_vertigo" }
static const SITE_AT[][6] = {
	{ 256, -288, 'a', -2400, -2720, 'b' }, { -536, -1512, 'a', -2048, 1056, 'b' }, { -2800, -1744, 'a', 1072, -1040, 'b' },
	{ 2232, 1220, 'b', 128, 152, 'a' }, { 1952, 608, 'a', 352, -1656, 'b' }, { -1536, 2688, 'b', 1152, 2464, 'a' },
	{ 1984, 456, 'b', 288, 2784, 'a' }, { -240, -640, 'a', -1728, 2400, 'b' }, { -1759, 2150, 'a', 1339, 1403, 'b' },
	{ -380, -136, 'b', 2576, -408, 'a' }, { 1296, -160, 'b', 264, -1280, 'a' }, { -2280, 752, 'b', -312, 208, 'a' } }

bool:sites_from_table()
{
	new map[32]
	get_mapname(map, charsmax(map))
	strtolower(map)
	for (new m = 0; m < sizeof SITE_MAPS; m++)
	{
		if (!equal(map, SITE_MAPS[m]))
			continue
		new bool:any, placed = -1
		for (new k = 0; k < 2; k++)
		{
			new Float:x = float(SITE_AT[m][k * 3]), Float:y = float(SITE_AT[m][k * 3 + 1])
			new best = -1, Float:bestd = 600.0
			for (new i = 0; i < g_SiteCount; i++)
			{
				new Float:d = floatsqroot((g_Sites[i][0] - x) * (g_Sites[i][0] - x) + (g_Sites[i][1] - y) * (g_Sites[i][1] - y))
				if (d < bestd)
				{
					bestd = d
					best = i
				}
			}
			if (best >= 0)
			{
				g_SiteLetter[best] = SITE_AT[m][k * 3 + 2]
				g_SiteFixed[SITE_AT[m][k * 3 + 2] - 'a'] = true
				placed = best
				any = true
			}
		}
		// (only one of the two matched: the other site takes the other letter)
		if (any && g_SiteCount == 2 && g_SiteLetter[0] == g_SiteLetter[1])
			g_SiteLetter[1 - placed] = g_SiteLetter[placed] == 'a' ? 'b' : 'a'
		return any
	}
	return false
}

sites_from_brain()
{
	if (g_SiteCount < 2)
		return
	// (the stock-map table first; a nav with real place names, below, has the last word)
	sites_from_table()
	if (!cvar_exists("ls_sites"))
		return
	new raw[128]
	get_cvar_string("ls_sites", raw, charsmax(raw))
	new rest[128], bool:any, named = -1
	copy(rest, charsmax(rest), raw)
	while (rest[0])
	{
		new letter[4], xs[12], ys[12]
		strtok2(rest, letter, charsmax(letter), rest, charsmax(rest), ' ', TRIM_FULL)
		strtok2(rest, xs, charsmax(xs), rest, charsmax(rest), ' ', TRIM_FULL)
		strtok2(rest, ys, charsmax(ys), rest, charsmax(rest), ' ', TRIM_FULL)
		if (!letter[0] || !xs[0] || !ys[0])
			break
		new Float:at[3]
		at[0] = str_to_float(xs)
		at[1] = str_to_float(ys)
		new best = -1, Float:bestd = 600.0
		for (new i = 0; i < g_SiteCount; i++)
		{
			new Float:d = floatsqroot((g_Sites[i][0] - at[0]) * (g_Sites[i][0] - at[0]) + (g_Sites[i][1] - at[1]) * (g_Sites[i][1] - at[1]))
			if (d < bestd)
			{
				bestd = d
				best = i
			}
		}
		if (best >= 0)
		{
			g_SiteLetter[best] = tolower(letter[0])
			if (g_SiteLetter[best] == 'a' || g_SiteLetter[best] == 'b')
				g_SiteFixed[g_SiteLetter[best] - 'a'] = true
			named = best
			any = true
		}
	}
	// (two sites with one letter: the one the nav didn't name takes the other)
	if (any && g_SiteCount == 2 && g_SiteLetter[0] == g_SiteLetter[1] && named >= 0)
		g_SiteLetter[1 - named] = g_SiteLetter[named] == 'a' ? 'b' : 'a'
}

public task_sites_from_brain()
	sites_from_brain()

site_with(letter)
{
	for (new i = 0; i < g_SiteCount; i++)
		if (g_SiteLetter[i] == letter)
			return i
	return -1
}

// Where a request is about, and how people say it ("b", "mid", "there"); false if it's
// nowhere (no b on this map, they aim at the sky, nowhere to stand there)
// The bomb site nearest someone (-1: none)
near_site(id)
{
	new best = -1, Float:bd = 999999.0, Float:o[3]
	if (is_user_connected(id))
		pev(id, pev_origin, o)
	for (new k = 0; k < g_SiteCount; k++)
	{
		new Float:d = get_distance_f(o, g_Sites[k])
		if (d < bd)
		{
			bd = d
			best = k
		}
	}
	return best
}

bool:req_target(human, spot, const place[], Float:out[3], label[], len)
{
	label[0] = 0
	static const SITE[][] = { "a", "b", "c" }
	switch (spot)
	{
		case SPOT_A, SPOT_B, SPOT_C:
		{
			new s = spot - SPOT_A
			copy(label, len, SITE[s])
			new k = site_with('a' + s)
			if (k >= 0)
			{
				out = g_Sites[k]
				return true
			}
			return bool:TrieGetArray(g_PlaceAt, SITE[s], out, 3)
		}
		case SPOT_SITE:
		{
			new k = near_site(human)
			if (k < 0)
				return false
			formatex(label, len, "%c", g_SiteLetter[k])
			out = g_Sites[k]
			return true
		}
		case SPOT_MID:
		{
			copy(label, len, "mid")
			if (TrieGetArray(g_PlaceAt, "mid", out, 3) || TrieGetArray(g_PlaceAt, "middle", out, 3))
				return true
			if (g_HaveT && g_HaveCT)
			{
				for (new i = 0; i < 3; i++)
					out[i] = (g_SpawnT[i] + g_SpawnCT[i]) * 0.5
				return true
			}
			return false
		}
		case SPOT_THERE:
		{
			new Float:normal[3], Float:hit[3], Float:from[3]
			copy(label, len, "there")
			if (!aim_point(human, hit, normal))
				return false
			// (in front of the wall, not in it), on floor someone can stand on
			for (new i = 0; i < 3; i++)
				hit[i] += normal[i] * 24.0
			pev(human, pev_origin, from)
			return walkable_near(hit, from, out)
		}
		case SPOT_HOST:
		{
			copy(label, len, "hostages")
			new ent = engfunc(EngFunc_FindEntityByString, -1, "classname", "hostage_entity")
			if (ent <= 0)
				return false
			pev(ent, pev_origin, out)
			return true
		}
		case SPOT_PLACE:
		{
			copy(label, len, place)
			return bool:TrieGetArray(g_PlaceAt, place, out, 3)
		}
		case SPOT_HUMAN:
		{
			if (!is_user_alive(human))
				return false
			pev(human, pev_origin, out)
			return true
		}
		case SPOT_BACK:
		{
			copy(label, len, "back")
			new t = get_user_team(human)
			if (t == 1 && g_HaveT)
				out = g_SpawnT
			else if (t == 2 && g_HaveCT)
				out = g_SpawnCT
			else
				return false
			return true
		}
		case SPOT_FLANK:
		{
			copy(label, len, "flank")
			new t = get_user_team(human)
			if (!is_user_alive(human) || (t == 1 && !g_HaveT) || (t == 2 && !g_HaveCT) || (t != 1 && t != 2))
				return false
			new Float:ho[3], Float:dir[3], Float:p[3]
			pev(human, pev_origin, ho)
			for (new i = 0; i < 2; i++)
				dir[i] = (t == 1 ? g_SpawnT[i] : g_SpawnCT[i]) - ho[i]
			new Float:l = floatmax(floatsqroot(dir[0] * dir[0] + dir[1] * dir[1]), 1.0)
			// (a few distances back the way they came, a little to either side; none free: by them)
			static const Float:DIST[] = { 350.0, 250.0, 450.0, 180.0 }
			static const Float:SIDE[] = { 0.0, 0.35, -0.35 }
			for (new d = 0; d < sizeof DIST; d++)
				for (new e = 0; e < sizeof SIDE; e++)
				{
					p[0] = ho[0] + (dir[0] / l - dir[1] / l * SIDE[e]) * DIST[d]
					p[1] = ho[1] + (dir[1] / l + dir[0] / l * SIDE[e]) * DIST[d]
					p[2] = ho[2] + 32.0
					if (walkable_near(p, ho, out))
						return true
				}
			out = ho
			return true
		}
		case SPOT_BOMB:
		{
			copy(label, len, "bomb")
			new ent = -1
			while ((ent = engfunc(EngFunc_FindEntityByString, ent, "classname", "grenade")) > 0)
			{
				new model[32]
				pev(ent, pev_model, model, charsmax(model))
				if (contain(model, "c4") != -1)
				{
					pev(ent, pev_origin, out)
					return true
				}
			}
			return false
		}
	}
	return false
}

bool:fun_request(it)
{
	return it == I_SPRAY || it == I_JUMP || it == I_CROUCH || it == I_KYS || it == I_CIRCLE || it == I_DANCE || it == I_LOOK
		|| it == I_LINEUP || it == I_SAYHI || it == I_SHOOTEACH || it == I_CRAZY || it == I_CONGA || it == I_DUEL || it == I_RULE
		|| it == I_DOIT || it == I_HIDESEEK || it == I_BOW || it == I_GUNPILE || it == I_RACE
}

// How a bot does a silly thing it was asked: a goofy one, a kid or a troll overdoes it (1.6),
// a dry or humourless one, an old one or a pro does a lazy half of it (0.5)
Float:fun_effort(bot)
{
	if (trait(bot, "humor", "goofy") || trait(bot, "age", "kid") || trait(bot, "humor", "troll") || has_persona(bot, "jmk"))
		return 1.6
	if (trait(bot, "humor", "none") || trait(bot, "humor", "dry") || trait(bot, "age", "old") || trait(bot, "skill", "pro"))
		return 0.5
	return 1.0
}

// The try-hard: does it, but stops the moment an enemy's been seen
bool:fun_tryhard(bot)
{
	return trait(bot, "skill", "pro") || trait(bot, "style", "objective") || has_persona(bot, "tE")
}

// How likely a bot is to do what it's asked: who it is (gm_people), how it feels about the
// person, how it's doing, the lobby
Float:req_odds(bot, human, it, bool:named)
{
	new bool:fun = fun_request(it)
	new Float:p = fun ? 0.5 : 0.72
	if (match_like() && !fun)
		p = 0.9
	if (named)
		p += 0.08
	// a friend of yours goes along with you more (still its own call: the busy and the cold below)
	if (friend_to_you(bot, human))
		p += 0.25
	if (trait(bot, "warmth", "warm"))
		p += 0.15
	else if (trait(bot, "warmth", "cold"))
		p -= 0.25
	if (trait(bot, "temper", "tilty"))
		p -= 0.12
	new mood[8]
	mood_of(bot, human, mood, charsmax(mood))
	if (contain(mood, "-") != -1)
		p -= 0.15
	if (fun)
	{
		if (trait(bot, "humor", "goofy"))
			p += 0.3
		else if (trait(bot, "humor", "troll"))
			p += 0.2
		else if (trait(bot, "humor", "none"))
			p -= 0.15
		if (trait(bot, "age", "kid"))
			p += 0.15
		else if (trait(bot, "age", "old"))
			p -= 0.15
		if (trait(bot, "skill", "pro") || has_persona(bot, "tE"))
			p -= 0.2
		if (has_persona(bot, "jmk"))
			p += 0.15
	}
	else
	{
		if (trait(bot, "humor", "troll"))
			p -= 0.1
		if (it == I_HOLD)
			p += trait(bot, "style", "rusher") ? -0.25 : trait(bot, "style", "camper") ? 0.15 : 0.0
		if (it == I_GOTO)
			p += trait(bot, "style", "rusher") ? 0.1 : trait(bot, "style", "camper") ? -0.1 : 0.0
		if (it == I_FOLLOW || it == I_COME)
			p -= (trait(bot, "style", "lurker") || trait(bot, "style", "camper")) ? 0.18 : trait(bot, "style", "awper") ? 0.08 : 0.0
		if (trait(bot, "skill", "newbie"))
			p += 0.1
		if (has_persona(bot, "i") && it == I_FOLLOW)
			p -= 0.15
	}
	if (has_persona(bot, "fw"))
		p += 0.1
	else if (has_persona(bot, "sO"))
		p -= 0.12
	if (LibraryExists("gm_people", LibType_Library))
	{
		if (people_match(bot, human, "rel", ">=", "2") == 1)
			p += 0.15
		else if (people_match(bot, human, "rel", "<=", "-2") == 1)
			p -= 0.3
		if (people_match(bot, human, "rival", "=", "1") == 1)
			p -= 0.25
	}
	if (clanmates(bot, human))
		p += 0.2
	new m = lobby_mood()
	p += m == 2 ? -0.1 : m == 0 ? 0.05 : 0.0
	// moods carried over: a team on a losing streak listens less; one that just went off is cocky
	// (up for the silly stuff, a bit less for orders)
	new bt = get_user_team(bot)
	if ((bt == 1 || bt == 2) && g_LoseRun[bt] >= 3)
		p -= 0.08
	if (g_CockyRound[bot] && g_Round - g_CockyRound[bot] <= 1)
		p += fun ? 0.15 : -0.05
	// its job in the round right now: the AWPer holding an angle, the lurker off on its own, the
	// one in the team's push won't drop it for a dance or a "come here"; in freeze time or with
	// the round over, anyone's up for it
	if (fun || it == I_FOLLOW || it == I_COME)
	{
		new why = role_busy(bot, human)
		p -= why ? (fun ? 0.4 : 0.25) : 0.0
		if (fun && (g_Freeze || g_RoundOver))
			p += 0.3
	}
	return obey_odds(floatclamp(p, 0.05, 0.97))
}

// What its round role has it doing that a silly ask or a "come here" would pull it off: 1
// holding with the AWP, 2 lurking away from the team, 3 in the team's push (or a rusher early
// in the round); 0 nothing (freeze time, the round over)
role_busy(bot, human)
{
	if (g_Freeze || g_RoundOver || !is_user_alive(bot))
		return 0
	if (user_has_weapon(bot, CSW_AWP) || (trait(bot, "style", "awper") && user_has_weapon(bot, CSW_SCOUT)))
		return 1
	if ((trait(bot, "style", "lurker") || trait(bot, "style", "ninja")) && far_apart(bot, human, 1500.0))
		return 2
	if (g_ReqPush[bot] || (trait(bot, "style", "rusher") && get_gametime() - g_RoundLiveAt < 25.0))
		return 3
	return 0
}

// gm_botchat_obey: how much the lobby goes along with what people ask, over each bot's own
// mind. 0 rarely (most do their own thing), 1 their own way (each bot's personality, as
// above), 2 mostly (even a cold one usually does it), 3 always (whenever it can: not dead,
// not in a fight, nothing the round rules out)
Float:obey_odds(Float:p)
{
	switch (get_pcvar_num(g_pObey))
	{
		case 0: return floatclamp(p * 0.45, 0.02, 0.6)
		case 2: return floatmin(0.98, 0.35 + 0.65 * p)
		case 3: return 1.0
	}
	return p
}

// gm_botchat_obey 3 ("always"): every bot does what it's asked whenever it physically can
bool:obey_always()
{
	return get_pcvar_num(g_pObey) >= 3
}

// How often a "no" or a "can't" (and why) is said out loud: always, at every chat level, asked
// by name or not (user 2026-12-15: always say no). A refusal is still a refusal: it's said, with
// the reason, never done
Float:say_no_odds(Float:base, bool:direct)
{
	#pragma unused base, direct
	return 1.0
}

// How often an "ok" / "omw" is said to an order a bot takes: always, at every chat level, asked by
// name or not (user 2026-12-15: "always answer" - nobody who gives an order is left wondering
// whether it was heard; who types and who talks is still gm_botvoice's). A "no" keeps its own odds.
Float:say_yes_odds(Float:base, bool:direct)
{
	#pragma unused base, direct
	return 1.0
}

// A teammate to say why not: one that talks if there is (pick_mate, a silent one passed over)
talker_mate(human, not = 0)
{
	new b
	for (new tries = 0; tries < 4; tries++)
	{
		b = pick_mate(human, I_MONEY, 0, not)
		if (!b || talk_rate(b) > 0.0)
			return b
	}
	return b
}

// answer(), or, while the bot is still typing a model answer, the same a moment later (a "no"
// or an "omw" isn't lost because it was busy typing something else)
new g_SoonSec[33][24], g_SoonHuman[33], g_SoonUser[33], bool:g_SoonTeam[33], Float:g_SoonUntil[33], g_SoonSite[33][16], g_SoonCarrier[33][32]
#define TASK_SOON 8900

bool:answer_soon(bot, const what[], human, bool:team, Float:extra)
{
	if (!bot || !is_user_connected(bot))
		return false
	if (!g_AiState[bot])
		return answer(bot, what, human, team, extra)
	copy(g_SoonSec[bot], charsmax(g_SoonSec[]), what)
	copy(g_SoonSite[bot], charsmax(g_SoonSite[]), g_CtxSite)
	copy(g_SoonCarrier[bot], charsmax(g_SoonCarrier[]), g_CtxCarrier)
	g_SoonHuman[bot] = human
	g_SoonUser[bot] = human ? get_user_userid(human) : 0
	g_SoonTeam[bot] = team
	g_SoonUntil[bot] = get_gametime() + 6.0
	remove_task(TASK_SOON + bot)
	set_task(0.5, "task_answer_soon", TASK_SOON + bot, _, _, "b")
	if (g_Tracing)
		trace_add(g_TrSection, charsmax(g_TrSection), fmt("%s (after typing)", what))
	return true
}

// How many times in a row this person has asked this bot for the same thing (within 25 s)
new bool:g_FollowTold[33]                // its last order had it follow someone
new g_RepFor[33], g_RepIt[33], g_RepN[33], Float:g_RepAt[33]

asked_count(bot, human, it)
{
	new Float:now = get_gametime()
	if (g_RepFor[bot] == human && g_RepIt[bot] == it && now - g_RepAt[bot] < 25.0)
		g_RepN[bot]++
	else
		g_RepN[bot] = 1
	g_RepFor[bot] = human
	g_RepIt[bot] = it
	g_RepAt[bot] = now
	return g_RepN[bot]
}

// A brain setting that's there and on (an older brain without it: off)
bool:brain_cvar(const name[])
{
	return cvar_exists(name) && get_cvar_num(name) > 0
}

// The brain lets the bomb carrier take a person's follow / come, the bomb kept (bot_ls_carrier_follow;
// under 35 s left it turns it down, and "cant rn" says so)
bool:carrier_follows(it)
{
	return (it == I_FOLLOW || it == I_COME || (it == I_GOTO && obey_always())) && (!g_Freeze || obey_always()) && brain_cvar("bot_ls_carrier_follow")
}

// With the bomb down the brain drops every order; a newer one (bot_ls_planted_orders) lets a T keep
// a person's: their bomb's ticking, the rest is up to them
bool:planted_ok(bot)
{
	return get_user_team(bot) == 1 && brain_cvar("bot_ls_planted_orders")
}

// How long an order with no time on it lasts: on Always till the round's over (or the bot, or the one
// it follows, is dead, or it's told something else), on Mostly a minute or so; 0: a few seconds
order_len(bot)
{
	new it = g_ReqAct[bot], ob = get_pcvar_num(g_pObey)
	if (g_ReqShort[bot] || ob < 2 || (it != I_FOLLOW && it != I_HOLD && it != I_GOTO) || (it == I_GOTO && (g_ReqArg[bot] == SPOT_BOMB || g_ReqArg[bot] == SPOT_HOST)))
		return 0
	return ob >= 3 ? 300 : it == I_FOLLOW ? 90 : 45
}

// Still inside that time
bool:order_lasts(bot)
{
	new len = order_len(bot)
	return len > 0 && g_ReqUntil[bot] <= 0.0 && get_gametime() - g_ReqSetAt[bot] < float(len)
}

// " for <secs>" on an order the brain keeps that long itself (bot_ls_long_orders); "" else
long_arg(bot)
{
	new out[16]
	if (g_ReqUntil[bot] <= 0.0)
	{
		if (order_len(bot) && brain_cvar("bot_ls_long_orders"))
			formatex(out, charsmax(out), " for %d", max(10, order_len(bot) - floatround(get_gametime() - g_ReqSetAt[bot])))
		return out
	}
	if (brain_cvar("bot_ls_long_orders"))
		formatex(out, charsmax(out), " for %d", clamp(floatround(g_ReqUntil[bot] - get_gametime()), 1, 300))
	return out
}

// " force" on an order asked a third time (bot_ls_force_orders): done now, mid-fight too
force_arg(bot)
{
	new out[8]
	if (g_ReqForce[bot] && brain_cvar("bot_ls_force_orders"))
		copy(out, charsmax(out), " force")
	return out
}

// Asked a third time (and the brain can): kept and done right away, the fight broken off
bool:req_force_now(bot, rep)
{
	if (rep < 3 || !brain_cvar("bot_ls_force_orders"))
		return false
	g_ReqForce[bot] = true
	req_attempt(bot)
	return true
}

// Asked while in a fight, and it will do it: kept, and tried again every few seconds until the
// fight's over (about 20 s at most); "1 sec" / "after this guy" now ("ok ok" when it's been
// asked again), "ok now" once it's on it
req_after_fight(bot, human, it, arg, const place[], bool:team, bool:speak, bool:again, Float:extra)
{
	req_set(bot, human, it, arg, place, team, speak, true, 7)
	g_ReqFirst[bot] = false
	remove_task(TASK_REQ + bot)
	set_task(random_float(2.0, 3.0), "task_req_retry", TASK_REQ + bot)
	if (speak)
		answer_soon(bot, again ? "r_req_okok" : random_num(0, 1) ? "r_req_after_fight" : "r_req_later", human, team, extra)
}

public task_answer_soon(tid)
{
	new bot = tid - TASK_SOON, human = g_SoonHuman[bot]
	if (!is_user_connected(bot) || get_gametime() > g_SoonUntil[bot] || (human && (!is_user_connected(human) || get_user_userid(human) != g_SoonUser[bot])))
	{
		remove_task(tid)
		return
	}
	if (g_AiState[bot])
		return
	remove_task(tid)
	copy(g_CtxSite, charsmax(g_CtxSite), g_SoonSite[bot])
	copy(g_CtxCarrier, charsmax(g_CtxCarrier), g_SoonCarrier[bot])
	answer(bot, g_SoonSec[bot], human, g_SoonTeam[bot], 0.0)
	g_CtxSite[0] = g_CtxCarrier[0] = 0
}

// Done where it stands in a moment (a look, a jump, a stunt, a grenade): on Always the bomb, down or
// carried, is no reason not to; a CT with it down is asked twice
bool:on_the_spot(bot, human, it)
{
	if (it == I_UTIL)
		return true
	if (!obey_always() || (it != I_HOLD && it != I_JUMP && it != I_LOOK && it != I_SAYHI && it != I_DANCE && it != I_CRAZY && it != I_SHOOT && it != I_DOIT))
		return false
	if (!g_BombPlanted || get_user_team(bot) == 1)
		return true
	if (g_PlantNoFor[bot] == human && get_gametime() - g_PlantNoAt[bot] < 30.0)
		return true
	g_PlantNoFor[bot] = human
	g_PlantNoAt[bot] = get_gametime()
	return false
}

// Jumps, whatever the brain thinks of it (it won't with the bomb on its mind)
hops(bot, n)
{
	g_HopLeft[bot] = n
	g_HopSeen[bot] = false
	remove_task(TASK_HOP + bot)
	set_task(0.25, "task_hop", TASK_HOP + bot, _, _, "b")
}

public task_hop(tid)
{
	new bot = tid - TASK_HOP
	if (!is_user_alive(bot) || g_HopLeft[bot] <= 0 || g_Freeze)
	{
		remove_task(tid)
		return
	}
	if (!(pev(bot, pev_flags) & FL_ONGROUND))
	{
		g_HopSeen[bot] = true
		return
	}
	g_HopLeft[bot]--
	new Float:v[3]
	pev(bot, pev_velocity, v)
	v[2] = 268.0
	set_pev(bot, pev_velocity, v)
}

// Yes or no, and the section for what it says (YES: "" for the action's own). Whether the
// game's bot then takes it is checked when it's done (req_attempt)
req_decide(bot, human, it, bool:named, section[], len)
{
	section[0] = 0
	new bool:fun = fun_request(it)
	if (!is_user_alive(bot))
	{
		copy(section, len, "r_req_dead")
		return REQ_NOPE
	}
	if (g_SteeredMode)
	{
		copy(section, len, "r_req_mode")
		return REQ_NOPE
	}
	if (match_like() && fun && !obey_always())
	{
		copy(section, len, "r_req_match")
		return REQ_NO
	}
	if ((it == I_FOLLOW || it == I_COME) && !alive_asker(human))
	{
		copy(section, len, "r_req_you_dead")
		return REQ_NOPE
	}
	// the game's own bots (no Loner-Strike game DLL, or its original style) can't be told
	// where to go or what to do: says it can't, never an "omw" it doesn't mean
	if (!puppets_ok())
	{
		copy(section, len, "r_req_cant")
		return REQ_NOPE
	}
	if (it == I_SPRAY && (g_NoSprayNative || !g_HumanBots))
	{
		copy(section, len, "r_req_nospray")
		return REQ_NOPE
	}
	// (gm_botchat_obey 3: it's back at the keyboard for an order - req_do ends the afk)
	if (bot_afk(bot) && !(obey_always() && !g_NoReleaseNative))
		return REQ_NOPE
	// still sore at them ("not after what you said")
	if (grudge(bot, human) && it != I_RELEASE)
	{
		copy(section, len, "r_req_grudge")
		return REQ_NO
	}
	if (in_combat(bot) || bot_target(bot))
	{
		copy(section, len, "r_req_busy")
		return REQ_BUSY
	}
	// nothing with the bomb down (but going to defuse it), or in its hands (a hold in freeze
	// time too: it'd stand there with the bomb once the round starts)
	// (a rule for next round isn't about now)
	if (g_BombPlanted && !planted_ok(bot) && it != I_SPRAY && it != I_RULE && !on_the_spot(bot, human, it) && !(it == I_GOTO && g_ReqBomb && get_user_team(bot) == 2))
	{
		copy(section, len, "r_req_planted")
		return REQ_NOPE
	}
	if (user_has_weapon(bot, CSW_C4) && it != I_SPRAY && !on_the_spot(bot, human, it) && (!g_Freeze || it == I_HOLD || it == I_GOTO || it == I_FOLLOW || it == I_COME)
		&& !carrier_follows(it))
	{
		// "follow me" again after "cant, i have the bomb" (or by name, with gm_botchat_obey 3):
		// it hands the bomb over and comes (the game's bot won't leave the bomb job carrying it)
		if (g_ReqLead && !g_Freeze && (it == I_FOLLOW || it == I_COME) && alive_asker(human) && get_pcvar_num(g_pObey) >= 1 && !brain_cvar("bot_ls_carrier_follow")
			&& get_user_team(human) == 1 && ((named && obey_always())
			|| (g_BombNoFor[bot] == human && get_gametime() - g_BombNoAt[bot] < 60.0)))
		{
			g_BombHand[bot] = true
			g_BombNoFor[bot] = 0
			return REQ_YES
		}
		copy(section, len, "r_req_bomb")
		return REQ_NOPE
	}
	// someone else's order taken a moment ago (go, follow, wait): most stick with the first
	// call for a bit, as people do, and say so - not flip to whoever spoke last
	if (!obey_always() && !named && it != I_SPRAY && !fun && g_ReqFor[bot] && g_ReqFor[bot] != human && get_gametime() - g_ReqSetAt[bot] < 10.0 && req_live(bot)
		&& (g_ReqAct[bot] == I_GOTO || g_ReqAct[bot] == I_FOLLOW || g_ReqAct[bot] == I_COME || g_ReqAct[bot] == I_HOLD)
		&& random_float(0.0, 1.0) < 0.7)
	{
		copy(section, len, "r_req_other")
		return REQ_NO
	}
	if (!obey_always() && random_float(0.0, 1.0) >= req_odds(bot, human, it, named))
	{
		copy(section, len, it == I_HOLD ? "r_req_no_hold" : (it == I_FOLLOW || it == I_COME) ? "r_req_no_follow" : fun ? "r_req_no_fun" : "r_req_no")
		// (in character: "im awping, no", "lurking rn", "pushing, after")
		new why = (fun || it == I_FOLLOW || it == I_COME) ? role_busy(bot, human) : 0
		if (why)
			copy(section, len, why == 1 ? "r_req_no_awp" : why == 2 ? "r_req_no_lurk" : "r_req_no_push")
		if (it == I_SHOOTEACH)
			copy(section, len, "r_req_no_shoot")
		return REQ_NO
	}
	return REQ_YES
}

// What it says when it does it ("omw", "k holding")
req_section(it, out[], len)
{
	switch (it)
	{
		case I_FOLLOW: copy(out, len, "r_req_follow")
		case I_HOLD: copy(out, len, "r_req_hold")
		case I_GOTO: copy(out, len, "r_req_goto")
		case I_COME: copy(out, len, "r_req_come")
		case I_SPRAY: copy(out, len, "r_req_spray")
		case I_JUMP: copy(out, len, "r_req_jump")
		case I_CROUCH: copy(out, len, "r_req_crouch")
		case I_CIRCLE: copy(out, len, "r_req_circle")
		case I_DANCE: copy(out, len, "r_req_dance")
		case I_LOOK: copy(out, len, "r_req_look")
		case I_LINEUP: copy(out, len, "r_req_lineup")
		case I_SAYHI: copy(out, len, "r_req_hi")
		case I_SHOOTEACH: copy(out, len, "r_req_shooteach")
		case I_CRAZY: copy(out, len, "r_req_crazy")
		case I_CONGA: copy(out, len, "r_req_conga")
		case I_SHOOT: copy(out, len, "r_req_shoot")
		case I_PAIR: copy(out, len, "r_req_pair")
		case I_TRADE: copy(out, len, "r_req_trade")
		case I_BOOST: copy(out, len, "r_req_boost")
		case I_GUARD: copy(out, len, "r_req_guard")
		case I_DUEL: copy(out, len, "r_req_duel")
		case I_RULE: copy(out, len, "r_req_rule")
		case I_HIDESEEK: copy(out, len, "r_req_hideseek")
		case I_BOW: copy(out, len, "r_req_bow")
		case I_GUNPILE: copy(out, len, "r_req_gunpile")
		case I_TEACH: copy(out, len, "r_req_teach")
		case I_RACE: copy(out, len, "r_req_race")
		case I_PLANT: copy(out, len, "r_plant_ok")
		case I_GIVEBOMB: copy(out, len, "r_givebomb_ok")
		default: copy(out, len, "r_req_ok")
	}
}

// Would the game's bot take it right now? What it turns down: an enemy in view, attacking or
// just hit, the bomb (down, unless it's going to defuse it, or in its hands), a ladder; a jump
// or crouch also wants it calm (no enemy just seen, no danger around)
bool:req_ready(bot, it)
{
	if (!is_user_alive(bot) || (!g_ReqForce[bot] && (bot_target(bot) || in_combat(bot))) || (g_BombPlanted && !planted_ok(bot) && !on_the_spot(bot, g_ReqFor[bot], it) && !(it == I_GOTO && g_ReqArg[bot] == SPOT_BOMB)))
		return false
	if (user_has_weapon(bot, CSW_C4) && !g_Freeze && !on_the_spot(bot, g_ReqFor[bot], it) && it != I_PLANT && it != I_GIVEBOMB && !carrier_follows(it))
		return false
	if ((it == I_PLANT || it == I_GIVEBOMB) && !user_has_weapon(bot, CSW_C4))
		return false
	if (pev(bot, pev_movetype) == MOVETYPE_FLY)
		return false
	if (((it == I_JUMP && !obey_always()) || it == I_CROUCH || it == I_CIRCLE || it == I_DANCE || it == I_LOOK || it == I_SAYHI)
		&& (bot_danger(bot) || get_gametime() - g_BotSawAt[bot] < 4.0))
		return false
	return true
}

// Remembers what it was asked (for doing it later, saying how it went, letting it go)
req_set(bot, human, it, arg, const place[], bool:team, bool:sayyes, bool:sayfail, tries)
{
	// someone else's order replaced: remembered, so their "nvm" can be answered
	if (g_ReqAct[bot] && g_ReqFor[bot] && g_ReqFor[bot] != human)
	{
		g_ReqPrevFor[bot] = g_ReqFor[bot]
		g_ReqPrevUser[bot] = g_ReqForUser[bot]
	}
	// the order before it is over, and what it still had coming (the second half of a stunt, the
	// next step of a conga, a fake's other site) with it
	if (!order_stays(it))
		order_end_fun(bot)
	req_stop_tasks(bot)
	copy(g_ReqSite[bot], charsmax(g_ReqSite[]), it == I_GOTO ? g_CtxSite : "")
	g_ReqAct[bot] = it
	g_ReqArg[bot] = arg
	g_ReqFor[bot] = human
	g_ReqForUser[bot] = get_user_userid(human)
	g_ReqTeam[bot] = team
	g_ReqTries[bot] = tries
	g_ReqSayYes[bot] = sayyes
	g_ReqSayFail[bot] = sayfail
	g_ReqFirst[bot] = true
	g_ReqWaitLive[bot] = false
	g_ReqSayDelay[bot] = 0.0
	g_ReqForce[bot] = false
	g_ReqShort[bot] = false
	g_ReqRound[bot] = g_Round
	// (a time on it: the clock starts, and it's kept up till then)
	g_ReqUntil[bot] = order_until(g_LineSecs, get_gametime())
	g_ReqTillPlant[bot] = g_LineSecs == ORDER_PLANT
	g_ReqKeep[bot] = 0
	remove_task(TASK_TIMER + bot)
	if (g_ReqUntil[bot] > 0.0)
		set_task(1.0, "task_req_timer", TASK_TIMER + bot, _, _, "b")
	g_ReqSetAt[bot] = get_gametime()
	copy(g_ReqPlace[bot], charsmax(g_ReqPlace[]), place)
}

// Forgets it: the bot died, the round's over, it gave up, they left
// A person's order this bot took that's still on: a "wait" until its time runs out; a "go" or a
// "follow" while the brain still says so (pev_vuser1 x: until when, 0 once it's over - done, the
// leader dead, given up). One that's over is cleared here
bool:req_live(bot)
{
	if (!g_ReqAct[bot])
		return false
	new Float:now = get_gametime()
	if (g_ReqAct[bot] == I_HOLD && g_ReqHoldEnd[bot] > 0.0 && now > g_ReqHoldEnd[bot])
	{
		req_clear(bot)
		return false
	}
	// (being seen through: task_order_watch puts it back on it)
	if (g_FtOn[bot] && order_lasts(bot))
		return true
	if (g_Fork && (g_ReqAct[bot] == I_GOTO || g_ReqAct[bot] == I_FOLLOW || g_ReqAct[bot] == I_COME) && !g_ReqWaitLive[bot])
	{
		new Float:took, Float:v[3]
		pev(bot, pev_fuser4, took)
		pev(bot, pev_vuser1, v)
		if (took > 0.0 && now - took > 2.0 && v[0] <= now)
		{
			req_clear(bot)
			return false
		}
	}
	return true
}

req_clear(bot)
{
	g_ReqHoldEnd[bot] = 0.0
	g_ReqAct[bot] = g_ReqFor[bot] = g_ReqPrevFor[bot] = 0
	g_FollowTold[bot] = false
	g_CrazyFor[bot] = 0
	g_ReqWaitLive[bot] = false
	g_ReqForce[bot] = false
	g_ReqUntil[bot] = 0.0
	remove_task(TASK_TIMER + bot)
	req_stop_tasks(bot)
}

// Done on the spot, whatever else it's on (it follows on after a jump)
bool:order_stays(it)
{
	return it == I_DOIT || it == I_JUMP || it == I_CROUCH || it == I_SPRAY || it == I_SAYHI || it == I_SHOOT || it == I_LOOK
}

// A stunt or a game from an earlier order, ended in the brain too (the knife put away, the hiding
// or racing over). A go, a follow or a hold needs none of it: the brain's newest one wins
order_end_fun(bot)
{
	new bool:crazy = g_CrazyFor[bot] && get_gametime() < g_CrazyUntil[bot]
	g_CrazyFor[bot] = 0
	g_CrazyState[bot] = 0
	remove_task(TASK_HOP + bot)
	new it = g_ReqAct[bot]
	if (!g_Fork || !is_user_connected(bot) || !is_user_alive(bot))
		return
	if (crazy || it == I_DUEL)
		server_cmd("ls_bot %d knifeonly 0", bot)
	if (crazy || it == I_DUEL || it == I_HIDESEEK || it == I_RACE || it == I_TRADE || it == I_BOOST || it == I_CONGA || it == I_PAIR)
		server_cmd("ls_bot %d stunt_stop", bot)
}

// What an order has still to do, called off
req_stop_tasks(bot)
{
	g_FtOn[bot] = false
	g_ReqHoldEnd[bot] = 0.0
	g_ReqWalk[bot] = false
	g_ReqFakeTo[bot] = 0
	g_ReqPush[bot] = 0
	remove_task(TASK_FAKE + bot)
	remove_task(TASK_REQ + bot)
	remove_task(TASK_REQCHECK + bot)
	remove_task(TASK_REQLIVE + bot)
	remove_task(TASK_SPRAYGO + bot)
	remove_task(TASK_CIRCLE + bot)
	remove_task(TASK_ACT + bot)
	remove_task(TASK_FIRE + bot)
	remove_task(TASK_FOLLOWON + bot)
	remove_task(TASK_CRAZY + bot)
	remove_task(TASK_BOOST + bot)
	remove_task(TASK_GUARD + bot)
	remove_task(TASK_TEACH + bot)
	remove_task(TASK_PILE + bot)
	remove_task(TASK_GIFT + bot)
	g_Swing[bot] = false
}

// Does it (the target, if any, is in g_ReqTo[bot] already)
req_do(bot, human, it, arg)
{
	// gm_humanbots' own habits (a hold, a crouch, afk) give way to a person's order
	if (g_HumanBots && !g_NoReleaseNative && it != I_SPRAY)
		hb_release(bot)
	// told to follow someone before, and this takes it elsewhere: the follow ends first (the brain
	// goes back to a follow whenever the "go" pauses - a fight, a hold - or never leaves it, on a push)
	new bool:follows = it == I_FOLLOW || it == I_PAIR || it == I_TRADE || (it == I_CONGA && arg)
	new bool:stays = order_stays(it)
	if (g_FollowTold[bot] && !stays)
	{
		g_FollowTold[bot] = false
		if (g_Fork && !follows)
			server_cmd("ls_bot %d release bc", bot)
	}
	if (follows)
		g_FollowTold[bot] = true
	switch (it)
	{
		case I_FOLLOW: server_cmd("ls_bot %d follow %d %d%s%s", bot, human, g_ReqUntil[bot] > 0.0 ? 30 : match_like() ? 45 : random_num(20, 40), force_arg(bot), long_arg(bot))
		// plant: at the site nearest a point (a site asked for, or the person), else the one
		// nearest the bot
		case I_PLANT:
		{
			if (arg)
				server_cmd("ls_bot %d plant -1 %.0f %.0f %.0f%s", bot, g_ReqTo[bot][0], g_ReqTo[bot][1], g_ReqTo[bot][2], force_arg(bot))
			else
				server_cmd("ls_bot %d plant -1%s", bot, force_arg(bot))
		}
		case I_GIVEBOMB: bomb_gift(bot, human)
		case I_HOLD:
		{
			new secs = match_like() ? 15 : random_num(7, 13)
			if (g_ReqUntil[bot] > 0.0)
				secs = clamp(floatround(g_ReqUntil[bot] - get_gametime()), 1, 30)
			// (the bomb in its hands, or down: the brain won't hold it, so it stays put this way - it still
			// turns and shoots - for as long as that's sane)
			if (user_has_weapon(bot, CSW_C4) || g_BombPlanted)
				server_cmd("ls_bot %d freeze 12", bot)
			else
				server_cmd("ls_bot %d hold %d bc%s", bot, secs, long_arg(bot))
			g_ReqHoldEnd[bot] = g_ReqUntil[bot] > 0.0 ? g_ReqUntil[bot] + 1.0 : get_gametime() + float(max(secs, order_len(bot))) + 1.0
		}
		// "go b": it holds the spot a while once there (longer in a match); "come here" just comes
		// (bc: a person's order, which the game's bot keeps through a fight; an unreachable spot it
		// turns down, and the check below says "cant rn")
		// (at the bomb it doesn't hold: its own brain defuses; walking when asked to)
		// (a team call for a site: the push, rushed or gathered)
		case I_GOTO: if (g_ReqPush[bot]) server_cmd("ls_bot %d push %.0f %.0f %.0f %d bc", bot, g_ReqTo[bot][0], g_ReqTo[bot][1], g_ReqTo[bot][2],
			g_ReqPush[bot] == 2 ? 1 : 0); else server_cmd("ls_bot %d goto %.0f %.0f %.0f %d %d bc%s%s", bot, g_ReqTo[bot][0], g_ReqTo[bot][1], g_ReqTo[bot][2],
			g_ReqWalk[bot] ? 1 : 0, g_ReqArg[bot] == SPOT_BOMB ? 0 : g_ReqUntil[bot] > 0.0 ? 30 : match_like() ? random_num(20, 30) : random_num(8, 15), force_arg(bot), long_arg(bot))
		case I_COME: server_cmd("ls_bot %d goto %.0f %.0f %.0f 0 %d bc%s%s", bot, g_ReqTo[bot][0], g_ReqTo[bot][1], g_ReqTo[bot][2], obey_always() ? 20 : 0, force_arg(bot), long_arg(bot))
		case I_JUMP: if (obey_always()) hops(bot, max(3, arg)); else server_cmd("ls_bot %d jump %d %.2f", bot, max(1, floatround(float(arg) * fun_effort(bot))), random_float(0.65, 0.95))
		case I_CROUCH:
		{
			if (arg)
				server_cmd("ls_bot %d crouch %d 0.3", bot, random_num(3, 5))
			else
				server_cmd("ls_bot %d crouch %d", bot, random_num(3, 6))
		}
		case I_SPRAY: spray_go(bot, arg)
		case I_CIRCLE: circle_start(bot)
		case I_DANCE, I_LOOK: act_start(bot, it)
		case I_SAYHI:
		{
			new Float:at[3]
			if (eye_of(human, at))
				server_cmd("ls_bot %d nod %.0f %.0f %.0f 1.5", bot, at[0], at[1], at[2])
		}
		case I_LINEUP: lineup_go(bot, human, arg)
		case I_SHOOT: shoot_fire(bot, g_ShootAtEnt[bot], g_ShootAtPt[bot], 0.6, false)
		case I_CRAZY: crazy_do(bot, human)
		case I_DOIT: do_it(bot, human, arg)
		case I_PAIR: follow_on(bot)
		case I_TRADE: trade_go(bot, human)
		case I_BOOST: boost_go(bot, human)
		case I_GUARD: guard_go(bot, human, arg)
		case I_BOW: bow_go(bot, human)
		case I_GUNPILE: pile_go(bot, human)
		case I_TEACH: teach_go(bot, human)
	}
}

// Someone's eyes (false when they're not alive)
bool:eye_of(id, Float:at[3])
{
	if (id < 1 || id > MaxClients || !is_user_alive(id))
		return false
	new Float:ofs[3]
	pev(id, pev_origin, at)
	pev(id, pev_view_ofs, ofs)
	at[2] += ofs[2]
	return true
}

// "do a dance", "look at me": a few moves, one every half second, its own way (fun_effort: how
// long; the try-hard stops when an enemy's been seen); a dance mixes jumps, crouches, a step to
// either side, a spin and the knife out
new g_ActLeft[33], Float:g_ActYaw[33], g_ActSide[33]

act_start(bot, it)
{
	new Float:e = fun_effort(bot)
	g_ActLeft[bot] = max(2, floatround((it == I_DANCE ? 12.0 : 7.0) * e * random_float(0.8, 1.2)))
	new Float:ang[3]
	pev(bot, pev_v_angle, ang)
	g_ActYaw[bot] = ang[1]
	g_ActSide[bot] = random_num(0, 1) ? 1 : -1
	remove_task(TASK_ACT + bot)
	set_task(0.45, "task_act", TASK_ACT + bot, _, _, "b")
	task_act(TASK_ACT + bot)
}

public task_act(tid)
{
	new bot = tid - TASK_ACT, it = g_ReqAct[bot], human = g_ReqFor[bot]
	if (g_ActLeft[bot] <= 0 && g_ReqUntil[bot] > get_gametime())
		g_ActLeft[bot] = 8
	if (!is_user_alive(bot) || (it != I_DANCE && it != I_LOOK) || fighting(bot) || (g_BombPlanted && !on_the_spot(bot, human, it)) || --g_ActLeft[bot] < 0
		|| (fun_tryhard(bot) && get_gametime() - g_BotSawAt[bot] < 3.0) || human < 1 || human > MaxClients || !is_user_connected(human))
	{
		remove_task(tid)
		if (it == I_DANCE || it == I_LOOK)
		{
			if (is_user_alive(bot) && g_Fork)
				server_cmd("ls_bot %d release bc", bot)
			req_clear(bot)
		}
		return
	}
	new Float:at[3]
	if (it == I_LOOK)
	{
		if (eye_of(human, at))
		{
			server_cmd("ls_bot %d %s %.0f %.0f %.0f 0.9", bot, trait(bot, "humor", "goofy") && random_num(0, 2) == 0 ? "nod" : "look", at[0], at[1], at[2])
			if (g_BombPlanted || user_has_weapon(bot, CSW_C4))
				server_cmd("ls_bot %d lookent %d 0.9", bot, human)
		}
		return
	}
	new Float:me[3]
	pev(bot, pev_origin, me)
	switch (random_num(0, 5))
	{
		case 0, 1: if (g_BombPlanted || user_has_weapon(bot, CSW_C4)) hops(bot, 1); else server_cmd("ls_bot %d jump 1 0.4", bot)
		case 2: server_cmd("ls_bot %d crouch 0.6 0.15", bot)
		case 3:
		{
			// a step to one side, then the other
			new Float:r = (g_ActYaw[bot] - 90.0) * 0.0174533, Float:p[3], Float:out[3]
			g_ActSide[bot] = -g_ActSide[bot]
			p[0] = me[0] + floatcos(r, radian) * 70.0 * float(g_ActSide[bot])
			p[1] = me[1] + floatsin(r, radian) * 70.0 * float(g_ActSide[bot])
			p[2] = me[2]
			if (walkable_near(p, me, out))
				server_cmd("ls_bot %d goto %.0f %.0f %.0f 1 0 bc", bot, out[0], out[1], out[2])
		}
		case 4:
		{
			// a spin: looking round a quarter turn and more at a time
			g_ActYaw[bot] += random_float(100.0, 140.0)
			new Float:r = g_ActYaw[bot] * 0.0174533
			at[0] = me[0] + floatcos(r, radian) * 200.0
			at[1] = me[1] + floatsin(r, radian) * 200.0
			at[2] = me[2] + 20.0
			server_cmd("ls_bot %d look %.0f %.0f %.0f 0.4", bot, at[0], at[1], at[2])
		}
		case 5: engclient_cmd(bot, "weapon_knife")
	}
}

// "everybody line up": each one to its spot in a line through the person, side to side (slot
// 1 on the right, 2 on the left, 3 further right...), and stands there a while facing them
lineup_go(bot, human, slot)
{
	new Float:them[3], Float:ang[3], Float:p[3], Float:out[3]
	if (!is_user_alive(human))
		return
	pev(human, pev_origin, them)
	pev(human, pev_v_angle, ang)
	new Float:r = (ang[1] - 90.0) * 0.0174533
	new Float:d = 80.0 * float((max(slot, 1) + 1) / 2) * ((slot % 2) ? 1.0 : -1.0)
	p[0] = them[0] + floatcos(r, radian) * d
	p[1] = them[1] + floatsin(r, radian) * d
	p[2] = them[2] + 16.0
	if (!walkable_near(p, them, out))
		out = them
	g_ReqTo[bot] = out
	server_cmd("ls_bot %d goto %.0f %.0f %.0f 0 %d bc", bot, out[0], out[1], out[2], max(4, floatround(10.0 * fun_effort(bot))))
}

// The carrier hands the bomb to a person (the game's bot walks over and drops it at their
// feet); for a while after, no bot picks it up off the floor (bots fetch a dropped bomb, so
// it'd be gone again before the person reaches it): until they have it, or 15 s after the drop
new g_GiftFor, g_GiftUser, Float:g_GiftUntil

new Float:g_GiftNear[33], Float:g_GiftAgain[33], Float:g_GiftStart[33]

bomb_gift(bot, human)
{
	g_GiftNear[bot] = 0.0
	g_GiftStart[bot] = get_gametime()
	g_GiftAgain[bot] = get_gametime() + 3.0
	server_cmd("ls_bot %d dropbomb %d%s", bot, human, force_arg(bot))
	g_GiftFor = human
	g_GiftUser = get_user_userid(human)
	// (the walk over is 25 s at most)
	g_GiftUntil = get_gametime() + 40.0
	remove_task(TASK_GIFT + bot)
	set_task(0.3, "task_gift", TASK_GIFT + bot, _, _, "b")
}

// On its way over with the bomb: within a few steps of them it drops it, whatever the brain waits for
// (lined up just so); not getting there, it's sent again
public task_gift(tid)
{
	new bot = tid - TASK_GIFT, human = g_GiftFor
	new Float:now = get_gametime()
	new bool:gone = !human || now > g_GiftUntil || !is_user_alive(bot) || !is_user_alive(human) || get_user_userid(human) != g_GiftUser || g_BombPlanted || g_RoundOver
	if (gone || !user_has_weapon(bot, CSW_C4))
	{
		remove_task(tid)
		if (!gone)
		{
			answer_soon(bot, "r_givebomb_ok", human, !teams_off(), 0.0)
			if (get_pcvar_num(g_pAskTest) >= 2)
				server_print("[bc] gift bot=%d dropped %.0f off, %.1f s", bot, entity_dist(bot, human), now - g_GiftStart[bot])
		}
		if (g_ReqAct[bot] == I_GIVEBOMB)
			req_clear(bot)
		return
	}
	// (someone who won't stand still: further off does, after a while - in their sight)
	new Float:near = now - g_GiftStart[bot] > 12.0 ? 600.0 : now - g_GiftStart[bot] > 6.0 ? 420.0 : 260.0
	if (entity_dist(bot, human) < near && can_see(bot, human))
	{
		server_cmd("ls_bot %d lookent %d 1", bot, human)
		server_cmd("ls_bot %d nopickup 12", bot)
		if (g_GiftNear[bot] == 0.0)
			g_GiftNear[bot] = now
		// (facing them, or a second of trying to)
		if (facing(bot, human) || now - g_GiftNear[bot] > 1.0)
			engclient_cmd(bot, "drop", "weapon_c4")
		return
	}
	g_GiftNear[bot] = 0.0
	if (now >= g_GiftAgain[bot])
	{
		// (over to where they are now)
		g_GiftAgain[bot] = now + 3.0
		server_cmd("ls_bot %d dropbomb %d%s", bot, human, force_arg(bot))
	}
}

public fw_box_touch(box, toucher)
{
	if (!g_GiftFor || toucher < 1 || toucher > MaxClients || !is_user_bot(toucher))
		return HAM_IGNORED
	new Float:now = get_gametime()
	if (now > g_GiftUntil || !is_user_alive(g_GiftFor) || get_user_userid(g_GiftFor) != g_GiftUser || user_has_weapon(g_GiftFor, CSW_C4))
	{
		g_GiftFor = 0
		return HAM_IGNORED
	}
	new model[32]
	pev(box, pev_model, model, charsmax(model))
	if (!equal(model, "models/w_backpack.mdl"))
		return HAM_IGNORED
	// (on the floor now: 15 s more at most)
	g_GiftUntil = floatmin(g_GiftUntil, now + 15.0)
	return HAM_SUPERCEDE
}

// ---- glances: someone talks, and bots near them look over for a second or two, the way people
// do (the one named nearly always; a few for a line to everyone; the rest now and then, the
// friendly and curious ones more, the quiet try-hard less), staggered, a little off-centre

// How likely one bot glances: named, a line to everyone, anyone else (its own way on top)
Float:glance_chance(bool:named, bool:group, Float:own)
{
	new Float:p = named ? 0.92 : group ? 0.5 : 0.22
	return floatclamp(p * own, 0.0, 0.97)
}

Float:glance_own(bot)
{
	new Float:f = 1.0
	if (trait(bot, "warmth", "warm") || trait(bot, "humor", "goofy") || trait(bot, "age", "kid") || trait(bot, "talk", "chatty"))
		f += 0.35
	if (fun_tryhard(bot) || trait(bot, "talk", "silent") || trait(bot, "talk", "quiet") || trait(bot, "warmth", "cold"))
		f -= 0.4
	return f
}

glance(id, named, bool:group)
{
	if (!g_pGlance || !get_pcvar_num(g_pGlance) || !puppets_ok() || !is_user_alive(id) || g_Career)
		return
	new Float:ho[3], Float:now = get_gametime(), n
	pev(id, pev_origin, ho)
	for (new b = 1; b <= MaxClients; b++)
	{
		if (b == id || !is_user_alive(b) || !is_user_bot(b) || now - g_GlanceAt[b] < 3.0 || fighting(b) || bot_afk(b))
			continue
		// (not mid-order, nor planting or defusing)
		if ((g_ReqAct[b] && req_live(b)) || g_ReqWaitLive[b])
			continue
		new Float:v[3]
		pev(b, pev_vuser1, v)
		if (floatround(v[1]) & 3)
			continue
		new Float:o[3]
		pev(b, pev_origin, o)
		if (get_distance_f(o, ho) > 600.0 || !can_see(b, id))
			continue
		new bool:isnamed = b == named
		if (!isnamed && group && n >= 3)
			continue
		if (random_float(0.0, 1.0) >= glance_chance(isnamed, group, glance_own(b)))
			continue
		g_GlanceAt[b] = now
		n++
		new data[2]
		data[0] = id
		data[1] = get_user_userid(id)
		remove_task(TASK_GLANCE + b)
		set_task(random_float(0.2, 0.8), "task_glance", TASK_GLANCE + b, data, 2)
	}
}

// One bot can see another (eyes to eyes, nothing in the way)
bool:can_see(a, b)
{
	new Float:x[3], Float:y[3]
	if (!eye_of(a, x) || !eye_of(b, y))
		return false
	new tr = create_tr2(), Float:f
	engfunc(EngFunc_TraceLine, x, y, IGNORE_MONSTERS, a, tr)
	get_tr2(tr, TR_flFraction, f)
	free_tr2(tr)
	return f >= 0.99
}

public task_glance(const data[], tid)
{
	new bot = tid - TASK_GLANCE, id = data[0]
	if (!is_user_alive(bot) || !is_user_alive(id) || get_user_userid(id) != data[1] || fighting(bot))
		return
	new Float:secs = random_float(1.0, 2.0)
	if (brain_cvar("bot_ls_face"))
	{
		server_cmd("ls_bot %d face %d %.1f", bot, id, secs)
		return
	}
	new Float:at[3]
	eye_of(id, at)
	for (new i = 0; i < 3; i++)
		at[i] += random_float(-12.0, 12.0)
	server_cmd("ls_bot %d look %.0f %.0f %.0f %.1f", bot, at[0], at[1], at[2], secs)
}

// ---- the newer silly and social ones: shoot each other, something crazy, conga, shoot
// that, stick together; and orders with a time on them ----------------------------------

// Bots doing something silly, a conga or a pair for this person right now
// A conga line of theirs is going on
bool:conga_on(id)
{
	for (new b = 1; b <= MaxClients; b++)
		if (is_user_connected(b) && is_user_alive(b) && g_ReqAct[b] == I_CONGA && g_ReqFor[b] == id)
			return true
	return false
}

bool:fun_active(id)
{
	if (id < 1 || id > MaxClients)
		return false
	for (new b = 1; b <= MaxClients; b++)
	{
		if (is_user_connected(b) && is_user_bot(b) && g_ReqFor[b] == id && g_ReqAct[b] && (fun_request(g_ReqAct[b]) || g_ReqAct[b] == I_PAIR))
			return true
		if (is_user_connected(b) && is_user_alive(b) && g_CrazyFor[b] == id && get_gametime() < g_CrazyUntil[b])
			return true
	}
	return false
}

// "raj shoot lamb": the player named after "shoot" (not `not`), 0 none
shoot_named(id, not)
{
	return named_player(id, "shoot", not, true)
}

// Friendly fire's off (harmless), or they asked again within 30 s after "ff is on, you sure?"
bool:ff_ok(id)
{
	if (!get_cvar_num("mp_friendlyfire"))
		return true
	return id >= 1 && id <= MaxClients && get_gametime() - g_FFAskAt[id] < 30.0 && g_FFAskAt[id] > 0.0
}

// Looks at someone (or a point), then holds the trigger a moment. With friendly fire on and a
// teammate: low on the body, a short burst
shoot_fire(bot, ent, const Float:pt[3], Float:secs, bool:body)
{
	if (!is_user_alive(bot))
		return
	// (the brain's exact aim: shootmate aims low on the body and fires itself; aimat a point)
	if (brain_cvar("bot_ls_exact_aim"))
	{
		if (ent >= 1 && ent <= MaxClients && is_user_alive(ent))
		{
			server_cmd("ls_bot %d shootmate %d %.1f", bot, ent, floatmax(secs, 0.3))
			return
		}
		new Float:p[3]
		p = pt
		if (ent > MaxClients && pev_valid(ent))
		{
			new Float:mins[3], Float:maxs[3]
			pev(ent, pev_absmin, mins)
			pev(ent, pev_absmax, maxs)
			for (new i = 0; i < 3; i++)
				p[i] = (mins[i] + maxs[i]) * 0.5
		}
		server_cmd("ls_bot %d aimat %.0f %.0f %.0f 2", bot, p[0], p[1], p[2])
	}
	else if (ent && is_user_alive(ent))
	{
		new Float:o[3]
		pev(ent, pev_origin, o)
		if (body)
		{
			o[2] -= 14.0
			server_cmd("ls_bot %d lookat %.0f %.0f %.0f 1.5", bot, o[0], o[1], o[2])
		}
		else
			server_cmd("ls_bot %d lookent %d 2", bot, ent)
	}
	else if (ent > MaxClients && pev_valid(ent))
		server_cmd("ls_bot %d lookent %d 2", bot, ent)
	else
		server_cmd("ls_bot %d lookat %.0f %.0f %.0f 2", bot, pt[0], pt[1], pt[2])
	if (brain_cvar("bot_ls_exact_aim") && ent >= 1 && ent <= MaxClients)
		return
	new data[2]
	data[0] = floatround(secs * 100.0)
	data[1] = get_user_userid(bot)
	remove_task(TASK_FIRE + bot)
	set_task(0.5, "task_fire", TASK_FIRE + bot, data, 2)
}

public task_fire(const data[], tid)
{
	new bot = tid - TASK_FIRE
	if (is_user_alive(bot) && get_user_userid(bot) == data[1])
		server_cmd("ls_bot %d fire %.2f", bot, float(data[0]) / 100.0)
}

// Asks the team (or the one named) for a silly thing: who says yes (in `out`), nearest first;
// every yes says ok, a no or two in character. group: all who will, else the first
team_poll(id, to, it, out[], max, bool:team, Float:extra, bool:group, skip = 0)
{
	new done[33], nd, n, acks, nos
	if (skip)
		done[nd++] = skip
	for (new k = 0; k < 31 && n < max; k++)
	{
		new b = to ? (k ? 0 : to) : nearest_mate(id, done, nd)
		if (!b)
			break
		done[nd++] = b
		new sec[24]
		new r = req_decide(b, id, it, to != 0, sec, charsmax(sec))
		trace_bot(b)
		if (r == REQ_YES)
		{
			out[n++] = b
			// (every one that says yes says so: the first at once, the rest a moment apart)
			if (random_float(0.0, 1.0) < say_yes_odds(0.65, to != 0))
			{
				new ack[24]
				req_section(it, ack, charsmax(ack))
				answer_soon(b, ack, id, team, extra + ans_gap(acks++))
			}
			if (!group)
				break
		}
		// (every one that won't says so, in its own words: user 2026-12-15: always say no)
		else if (sec[0])
		{
			answer_soon(b, sec, id, team, extra + 0.8 + ans_gap(nos + acks))
			nos++
		}
		if (to)
			break
	}
	trace_add(g_TrDecision, charsmax(g_TrDecision), fmt("%d took", n))
	return n
}

// "shoot each other": each one that will turns on the teammate nearest it for a moment; with
// friendly fire on, one asks first ("ff is on lol you sure?") and a second ask goes ahead
Float:shooteach_heard(id, to, bool:team, Float:extra)
{
	new t = get_user_team(id)
	if (teams_off() || (t != 1 && t != 2) || !puppets_ok())
		return -1.0
	if (!ff_ok(id))
	{
		new b = to ? to : nearest_mate(id, "", 0)
		if (b)
			answer_soon(b, "r_req_ff_sure", id, team, extra)
		g_FFAskAt[id] = get_gametime()
		trace_add(g_TrDecision, charsmax(g_TrDecision), "ff asked")
		return 1.5
	}
	new bool:ff = get_cvar_num("mp_friendlyfire") != 0
	new list[32]
	new n = team_poll(id, to, I_SHOOTEACH, list, 8, team, extra, true)
	for (new i = 0; i < n; i++)
	{
		new b = list[i], target, Float:best = 900.0, Float:o[3], Float:q[3]
		pev(b, pev_origin, o)
		for (new j = 1; j <= MaxClients; j++)
		{
			if (j == b || !is_user_alive(j) || get_user_team(j) != t)
				continue
			pev(j, pev_origin, q)
			new Float:d = get_distance_f(o, q)
			if (d < best)
			{
				best = d
				target = j
			}
		}
		if (target)
		{
			new Float:none[3]
			shoot_fire(b, target, none, ff ? random_float(0.15, 0.3) : random_float(0.8, 1.5), ff)
		}
	}
	return n ? 2.0 : 1.5
}

// "conga line" / "everyone get in a line behind me" (", raj leads"): the leader (the person, or
// the bot named) and everyone who will in single file, each following the one in front; a bot
// leading walks round the map slowly. On till "stop" / "ok done", the time asked, or the round
Float:conga_heard(id, to, bool:team, Float:extra)
{
	new t = get_user_team(id)
	if (teams_off() || (t != 1 && t != 2) || !puppets_ok())
		return -1.0
	new leader = to && is_user_alive(to) && get_user_team(to) == t ? to : id
	if (leader == id && !alive_asker(id))
		return 0.0
	// (on Always everyone alive; else the ones who will)
	new list[32], n
	if (obey_always())
	{
		new acks
		for (new b = 1; b <= MaxClients && n < 31; b++)
			if (b != id && b != leader && is_user_alive(b) && is_user_bot(b) && get_user_team(b) == t && (!user_has_weapon(b, CSW_C4) || brain_cvar("bot_ls_carrier_follow")) && order_may(b, id))
			{
				list[n++] = b
				trace_bot(b)
			}
		for (new i = 0; i < n && acks < 2; i++)
			if (!g_WasBusy[list[i]] && !g_AiState[list[i]] && random_num(0, 1) && answer_soon(list[i], "r_req_conga", id, team, extra + float(acks) * 1.5))
				acks++
		trace_add(g_TrDecision, charsmax(g_TrDecision), fmt("%d took", n))
	}
	else
		n = team_poll(id, 0, I_CONGA, list, 12, team, extra, true, leader)
	if (!n)
		return 1.5
	// (nearest the leader first)
	new Float:lo[3]
	pev(leader, pev_origin, lo)
	for (new i = 0; i < n; i++)
		for (new j = i + 1; j < n; j++)
		{
			new Float:a[3], Float:b[3]
			pev(list[i], pev_origin, a)
			pev(list[j], pev_origin, b)
			if (get_distance_f(b, lo) < get_distance_f(a, lo))
			{
				new x = list[i]
				list[i] = list[j]
				list[j] = x
			}
		}
	if (leader != id)
		req_set(leader, id, I_CONGA, 0, "", team, false, false, 1)
	for (new i = 0; i < n; i++)
	{
		req_set(list[i], id, I_CONGA, 0, "", team, false, false, 1)
		g_CongaPos[list[i]] = i + 1
		g_CongaNudge[list[i]] = 0.0
		g_CongaAhead[list[i]] = 0
	}
	g_CongaLead = leader
	g_CongaBy = id
	g_CongaRound = g_Round
	g_CongaUntil = order_until(g_LineSecs == 0.0 ? ORDER_ROUND : g_LineSecs, get_gametime())
	g_CongaGoal = -1
	g_CongaWait = get_gametime()
	remove_task(TASK_CONGA)
	set_task(1.0, "task_conga", TASK_CONGA, _, _, "b")
	return 2.0
}

// The line kept together: each follows the one ahead of it that's still in it and not fighting; a gap is
// closed, whoever was in a fight rejoins. A bot leading walks from place to place and waits for the
// tail. Till "stop", the time asked, the round's end

bool:in_conga(b)
{
	return is_user_connected(b) && is_user_alive(b) && is_user_bot(b) && g_ReqAct[b] == I_CONGA && g_ReqFor[b] == g_CongaBy
}

// Who's next ahead of this place in the line (0: the leader)
conga_ahead(pos)
{
	new best, at
	for (new b = 1; b <= MaxClients; b++)
		if (b != g_CongaLead && in_conga(b) && g_CongaPos[b] < pos && g_CongaPos[b] > at && !bot_target(b))
		{
			at = g_CongaPos[b]
			best = b
		}
	return best
}

public task_conga()
{
	new Float:now = get_gametime(), n, first
	for (new b = 1; b <= MaxClients; b++)
		if (b != g_CongaLead && in_conga(b))
		{
			n++
			if (!first || g_CongaPos[b] < g_CongaPos[first])
				first = b
		}
	// (a bot that led is dead or told something else: the next one leads; a person dead: over)
	if (g_CongaLead != g_CongaBy && !in_conga(g_CongaLead) && n > 1)
	{
		g_CongaLead = first
		g_CongaGoal = -1
		n--
	}
	new lead = g_CongaLead
	if (!n || g_CongaRound != g_Round || g_RoundOver || now > g_CongaUntil || !is_user_connected(g_CongaBy) || !is_user_alive(lead))
	{
		remove_task(TASK_CONGA)
		for (new b = 1; b <= MaxClients; b++)
			if (in_conga(b))
			{
				if (g_Fork)
					server_cmd("ls_bot %d release bc", b)
				req_clear(b)
			}
		g_CongaBy = g_CongaLead = 0
		return
	}
	if (g_Freeze)
		return
	new Float:far = 0.0, near
	for (new b = 1; b <= MaxClients; b++)
	{
		if (b == lead || !in_conga(b) || bot_target(b))
			continue
		new ahead_ = conga_ahead(g_CongaPos[b])
		if (!ahead_)
			ahead_ = lead
		new Float:d = entity_dist(b, ahead_)
		far = floatmax(far, entity_dist(b, lead))
		if (entity_dist(b, lead) < 700.0)
			near++
		// (someone new ahead, or it's fallen behind or let go)
		new Float:v[3]
		pev(b, pev_vuser1, v)
		if (now >= g_CongaNudge[b] && (ahead_ != g_CongaAhead[b] || d > 300.0 || v[0] <= now))
		{
			g_CongaAhead[b] = ahead_
			g_CongaNudge[b] = now + 5.0
			new secs = clamp(floatround(g_CongaUntil - now), 5, 300)
			if (brain_cvar("bot_ls_conga"))
				server_cmd("ls_bot %d follow %d 60 gap 70 for %d", b, ahead_, secs)
			else
				server_cmd("ls_bot %d follow %d 30", b, ahead_)
		}
	}
	if (lead == g_CongaBy || !is_user_bot(lead) || bot_target(lead))
		return
	// the bot in front: waits for a tail that's a long way back, else on to the next place
	// (most of them near is enough, and four seconds' wait at a time: one that's stuck or fighting
	// somewhere doesn't hold the line up)
	if (far > 900.0 && near * 2 < n && now < g_CongaWait + 4.0)
	{
		server_cmd("ls_bot %d freeze 1.2", lead)
		g_CongaMoved = now
		return
	}
	if (now > g_CongaWait + 12.0)
		g_CongaWait = now
	new Float:o[3]
	pev(lead, pev_origin, o)
	if (get_distance_f(o, g_CongaWas) > 60.0)
	{
		g_CongaWas = o
		g_CongaMoved = now
	}
	if (g_CongaGoal < 0 || get_distance_f(o, g_CongaTo) < 200.0 || now - g_CongaMoved > 5.0)
	{
		// (the sites, mid-way, the two spawns: real places it can walk to)
		new Float:places[5][3], k
		for (new s = 0; s < g_SiteCount && k < 3; s++)
			places[k++] = g_Sites[s]
		if (g_HaveT)
			places[k++] = g_SpawnT
		if (g_HaveCT)
			places[k++] = g_SpawnCT
		if (!k)
			return
		new pick = random(k)
		if (pick == g_CongaGoal)
			pick = (pick + 1) % k
		g_CongaGoal = pick
		g_CongaTo = places[pick]
		g_CongaMoved = now
		g_CongaGoalAt = 0.0
	}
	if (now >= g_CongaGoalAt)
	{
		g_CongaGoalAt = now + 8.0
		server_cmd("ls_bot %d goto %.0f %.0f %.0f 0 0 bc", lead, g_CongaTo[0], g_CongaTo[1], g_CongaTo[2])
	}
}

// "raj and lamb stick together", "you two stick together": the second follows the first (and
// covers it) for the round; one name: it sticks with the person; nobody named: "stick
// together" is everyone with the person
Float:pair_heard(id, to, bool:team, bool:typed, Float:extra)
{
	new t = get_user_team(id)
	if (teams_off() || (t != 1 && t != 2) || !puppets_ok())
		return -1.0
	new Float:now = get_gametime()
	if (to)
	{
		if (g_PairPend && g_PairPend != to && now - g_PairAt < 1.0 && is_user_connected(g_PairPend))
		{
			new a = g_PairPend
			g_PairPend = 0
			return pair_up(id, a, to, team, extra)
		}
		g_PairPend = to
		g_PairAt = now
		g_PairTeam = team
		new data[3]
		data[0] = id
		data[1] = to
		data[2] = typed ? 1 : 0
		set_task(0.3, "task_pair_single", 0, data, 3)
		return 0.5
	}
	new low[192]
	copy(low, charsmax(low), g_HeardMsg)
	if (two_said(low))
	{
		new done[33], nd
		new a = nearest_mate(id, done, nd)
		if (a)
		{
			done[nd++] = a
			new b = nearest_mate(id, done, nd)
			if (b)
				return pair_up(id, a, b, team, extra)
		}
		return 0.0
	}
	return request(id, 0, I_FOLLOW, 0, "", team, typed, extra)
}

public task_pair_single(const data[])
{
	new id = data[0], b = data[1]
	if (g_PairPend != b || !is_user_connected(id) || !is_user_connected(b))
		return
	g_PairPend = 0
	request(id, b, I_FOLLOW, 0, "", g_PairTeam, data[2] != 0, 0.0)
}

Float:pair_up(id, a, b, bool:team, Float:extra)
{
	new sec[24]
	trace_bot(a)
	trace_bot(b)
	if (req_decide(b, id, I_PAIR, true, sec, charsmax(sec)) != REQ_YES)
	{
		// (the other way round, then)
		new x = a
		a = b
		b = x
		if (req_decide(b, id, I_PAIR, true, sec, charsmax(sec)) != REQ_YES)
		{
			if (sec[0])
				answer_soon(b, sec, id, team, extra)
			trace_add(g_TrDecision, charsmax(g_TrDecision), "no pair")
			return 1.5
		}
	}
	req_set(b, id, I_PAIR, a, "", team, false, false, 1)
	if (g_Freeze)
		g_ReqWaitLive[b] = true
	else
		req_attempt(b)
	short_name(a, g_CtxCarrier, charsmax(g_CtxCarrier))
	answer(b, "r_req_pair", id, team, extra + 0.5)
	g_CtxCarrier[0] = 0
	trace_add(g_TrDecision, charsmax(g_TrDecision), "paired")
	return 2.0
}

// A conga or a pair: follows the one ahead (arg), kept up every 20 s (the game's bot lets a
// follow go after 30 s); the conga's bot leader (arg 0) walks somewhere new now and then
follow_on(bot)
{
	g_FollowLeft[bot] = g_ReqAct[bot] == I_PAIR ? 15 : 9
	follow_step(bot)
	remove_task(TASK_FOLLOWON + bot)
	set_task(g_ReqArg[bot] ? 20.0 : 8.0, "task_follow_on", TASK_FOLLOWON + bot, _, _, "b")
}

follow_step(bot)
{
	new lead = g_ReqArg[bot]
	if (lead)
	{
		if (!is_user_alive(lead))
			return
		// (the brain's conga: single file on the leader's own trail, a short gap; long orders: once, for
		// the whole time)
		new secs = brain_cvar("bot_ls_long_orders") ? clamp(g_ReqUntil[bot] > 0.0 ? floatround(g_ReqUntil[bot] - get_gametime()) : 180, 5, 300) : 30
		if (brain_cvar("bot_ls_conga") && g_ReqAct[bot] == I_CONGA)
			server_cmd("ls_bot %d follow %d %d gap 70 for %d", bot, lead, secs, secs)
		else
			server_cmd("ls_bot %d follow %d %d", bot, lead, min(secs, 30))
		return
	}
	// leading: a slow walk somewhere 400-900 units off
	new Float:me[3], Float:p[3], Float:out[3], Float:a = random_float(0.0, 6.283), Float:r = random_float(400.0, 900.0)
	pev(bot, pev_origin, me)
	p[0] = me[0] + floatcos(a, radian) * r
	p[1] = me[1] + floatsin(a, radian) * r
	p[2] = me[2] + 16.0
	if (walkable_near(p, me, out))
		server_cmd("ls_bot %d goto %.0f %.0f %.0f 1 0 bc", bot, out[0], out[1], out[2])
}

public task_follow_on(tid)
{
	new bot = tid - TASK_FOLLOWON, it = g_ReqAct[bot]
	new bool:timed = g_ReqUntil[bot] > get_gametime()
	if (!is_user_alive(bot) || (it != I_CONGA && it != I_PAIR) || g_ReqRound[bot] != g_Round || (--g_FollowLeft[bot] < 0 && !timed)
		|| (g_ReqArg[bot] && !is_user_alive(g_ReqArg[bot])) || g_BombPlanted)
	{
		remove_task(tid)
		if (it == I_CONGA || it == I_PAIR)
		{
			if (is_user_alive(bot) && g_Fork)
				server_cmd("ls_bot %d release bc", bot)
			req_clear(bot)
		}
		return
	}
	// (with long orders the follow lasts by itself: only the leading bot's walk is kept up)
	if (!fighting(bot) && (!g_ReqArg[bot] || !brain_cvar("bot_ls_long_orders")))
		follow_step(bot)
}

// ---- "do something crazy": each bot picks from a long list, the way it is (the goofy ones the
// wild stuff, the try-hard something flashy but useful, a warm one something for the team), and
// says something as it starts; some say how it went after. Not the same one twice in a while

#define CRAZY_COUNT 32
// what each is: 1 wild, 2 goofy, 3 flashy, 4 mild, 5 for the team
new const CRAZY_TAG[CRAZY_COUNT] = { 1, 4, 3, 3, 1, 1, 1, 3, 4, 1, 2, 1, 2, 2, 2, 2, 1, 1, 1, 2, 4, 2, 3, 4, 4, 1, 2, 2, 4, 5, 1, 2 }
new g_CrazyLast[8], g_CrazyLastN

// The ones someone can see, that last, and that the brain can't quietly drop: the knife run, the bunny
// hops, every grenade at once, spinning and shooting the sky, laps round whoever asked, moonwalking,
// standing on a head, flashing itself, the floor is lava, slashing about, circling, the knife spin.
// The rest (its logo, a noscope, dropping its gun, a lone rush, a hiding spot, a far corner, "deagle
// only"...) were over in a second, out of sight or never happened (a crouch under a go order)
bool:crazy_seen_kind(k)
{
	static const SEEN[] = { 0, 3, 7, 9, 10, 12, 14, 17, 20, 25, 26, 31 }
	for (new i = 0; i < sizeof SEEN; i++)
		if (SEEN[i] == k)
			return true
	return false
}

crazy_weight(bot, k)
{
	if (!crazy_seen_kind(k))
		return 0
	for (new i = 0; i < g_CrazyLastN; i++)
		if (g_CrazyLast[i] == k)
			return 0
	// (the bomb down or in its hands: where it stands)
	if ((g_BombPlanted || user_has_weapon(bot, CSW_C4)) && k != 3 && k != 9 && k != 20 && k != 25 && k != 31)
		return 0
	if (k == 7 && !user_has_weapon(bot, CSW_HEGRENADE) && !user_has_weapon(bot, CSW_FLASHBANG) && !user_has_weapon(bot, CSW_SMOKEGRENADE))
		return 0
	if (k == 17 && !user_has_weapon(bot, CSW_FLASHBANG))
		return 0
	if (k == 9 && !primary_csw(bot))
		return 0
	if ((k == 14 || k == 26 || k == 10) && !nearest_teammate(bot))
		return 0
	if ((k == 12 || k == 14) && !brain_cvar("bot_ls_stunts"))
		return 0
	new Float:there[3]
	if ((k == 0 || k == 12) && !enemy_spawn(bot, there))
		return 0
	// (its own taste: a wild one the wild ones, a try-hard the flashy ones; nothing's ruled out)
	new tag = CRAZY_TAG[k]
	new w = 2
	if ((tag == 1 || tag == 2) && (trait(bot, "humor", "goofy") || trait(bot, "humor", "troll") || trait(bot, "age", "kid")))
		w += 2
	if (tag == 3 && fun_tryhard(bot))
		w += 2
	return w
}

// The other side's spawn (or the far site): where a crazy run goes
bool:enemy_spawn(bot, Float:out[3])
{
	new t = get_user_team(bot)
	if (t == 1 && g_HaveCT)
		out = g_SpawnCT
	else if (t == 2 && g_HaveT)
		out = g_SpawnT
	else if (g_SiteCount)
		out = g_Sites[random(g_SiteCount)]
	else
		return false
	return true
}

// A spot `r` units off in some direction it can stand on
bool:spot_off(bot, Float:r, Float:out[3])
{
	new Float:me[3], Float:p[3], Float:a = random_float(0.0, 6.283)
	pev(bot, pev_origin, me)
	p[0] = me[0] + floatcos(a, radian) * r
	p[1] = me[1] + floatsin(a, radian) * r
	p[2] = me[2] + 16.0
	return walkable_near(p, me, out)
}

// A point in front of it (for throwing, shooting the air)
ahead(bot, Float:dist, Float:up, Float:out[3])
{
	new Float:me[3], Float:ang[3], Float:fwd[3]
	pev(bot, pev_origin, me)
	pev(bot, pev_v_angle, ang)
	ang[0] = 0.0
	angle_vector(ang, ANGLEVECTOR_FORWARD, fwd)
	for (new i = 0; i < 3; i++)
		out[i] = me[i] + fwd[i] * dist
	out[2] += up
}

// Over to whoever asked first, when they're alive and it's too far off to see; then the stunt
crazy_do(bot, human)
{
	g_CrazyTry[bot] = 0
	g_CrazyArg[bot] = g_ReqArg[bot]
	g_CrazyFor[bot] = human
	g_CrazyUntil[bot] = get_gametime() + 40.0
	g_CrazyState[bot] = 0
	if (g_CrazyArg[bot] != CRAZY_KNIFE && human >= 1 && human <= MaxClients && is_user_alive(human) && !g_BombPlanted && !user_has_weapon(bot, CSW_C4))
	{
		new Float:d = entity_dist(bot, human), Float:o[3]
		if (d > 500.0 && d < 2500.0)
		{
			pev(human, pev_origin, o)
			server_cmd("ls_bot %d goto %.0f %.0f %.0f 0 0 bc", bot, o[0], o[1], o[2])
			g_CrazyState[bot] = CR_COMING
			g_CrazyAt[bot] = get_gametime() + 9.0
		}
	}
	g_ReqAct[bot] = 0
	g_ReqFor[bot] = 0
	if (!g_CrazyState[bot])
		crazy_start(bot, human)
}

// Once a second: there yet, really doing it (else another one, twice at most), the line once it is
crazy_tick(bot, Float:now)
{
	new human = g_CrazyFor[bot]
	if (!human || !is_user_alive(bot) || g_RoundOver || now > g_CrazyUntil[bot])
	{
		g_CrazyState[bot] = 0
		return
	}
	// (a fight comes first; after it, from the start)
	if (bot_target(bot) || now - g_FightAt[bot] < 1.5)
	{
		if (g_CrazyState[bot] == CR_STARTED)
		{
			g_CrazyState[bot] = CR_COMING
			g_CrazyAt[bot] = now + 1.0
		}
		return
	}
	switch (g_CrazyState[bot])
	{
		case CR_COMING:
			if (now >= g_CrazyAt[bot] || (human <= MaxClients && is_user_alive(human) && entity_dist(bot, human) < 350.0))
				crazy_start(bot, human)
		case CR_STARTED:
		{
			new Float:o[3]
			pev(bot, pev_origin, o)
			new k = g_CrazyKind[bot]
			new bool:going
			switch (k)
			{
				case 3, 20: going = g_HopSeen[bot]
				case 9, 25, 31: going = g_CrazyTurned[bot]
				case 7, 17: going = crazy_nades(bot) < g_CrazyNades[bot]
				default: going = get_distance_f(o, g_CrazyFrom[bot]) > 80.0
			}
			if (going)
			{
				g_CrazyState[bot] = CR_SEEN
				g_CrazyAt[bot] = now + 3.0
				g_CrazyFrom[bot] = o
				g_CrazyTurned[bot] = g_HopSeen[bot] = false
				return_crazy_line(bot, human, k)
				// and now and then how it went ("worth it", "ok that was dumb")
				if (random_num(0, 2) == 0)
				{
					new data[2]
					data[0] = get_user_userid(bot)
					data[1] = human
					set_task(random_float(9.0, 13.0), "task_crazy_after", 0, data, 2)
				}
				if (get_pcvar_num(g_pAskTest) >= 2)
					server_print("[bc] crazy bot=%d kind=%d started", bot, k)
			}
			else if (now >= g_CrazyAt[bot])
			{
				if (get_pcvar_num(g_pAskTest) >= 2)
					server_print("[bc] crazy bot=%d kind=%d nothing", bot, k)
				if (++g_CrazyTry[bot] > 2)
					g_CrazyState[bot] = 0
				else
				{
					g_CrazyArg[bot] = 0
					crazy_start(bot, human)
				}
			}
		}
		case CR_SEEN:
			if (now >= g_CrazyAt[bot])
			{
				g_CrazyState[bot] = 0
				if (get_pcvar_num(g_pAskTest) >= 2)
				{
					new Float:o[3]
					pev(bot, pev_origin, o)
					server_print("[bc] crazy bot=%d kind=%d at5 %s", bot, g_CrazyKind[bot], g_HopSeen[bot] || g_CrazyTurned[bot] || get_distance_f(o, g_CrazyFrom[bot]) > 80.0 ? "on" : "off")
				}
			}
	}
}

crazy_nades(bot)
{
	return cs_get_user_bpammo(bot, CSW_FLASHBANG) + cs_get_user_bpammo(bot, CSW_HEGRENADE) + cs_get_user_bpammo(bot, CSW_SMOKEGRENADE)
}

crazy_start(bot, human)
{
	new w[CRAZY_COUNT], total
	for (new k = 0; k < CRAZY_COUNT; k++)
	{
		w[k] = crazy_weight(bot, k)
		total += w[k]
	}
	if (!total)
	{
		g_CrazyLastN = 0
		for (new k = 0; k < CRAZY_COUNT; k++)
			total += (w[k] = crazy_weight(bot, k))
	}
	new r = random(max(total, 1)), k
	for (k = 0; k < CRAZY_COUNT - 1 && r >= w[k]; k++)
		r -= w[k]
	if (!total)
		k = 20
	// ("rush in there with your knife")
	if (g_CrazyArg[bot] == CRAZY_KNIFE)
		k = 0
	g_CrazyState[bot] = CR_STARTED
	g_CrazyAt[bot] = get_gametime() + (k == 7 || k == 17 ? 5.0 : 2.0)
	g_CrazyTurned[bot] = false
	g_CrazyNades[bot] = crazy_nades(bot)
	pev(bot, pev_origin, g_CrazyFrom[bot])
	new who = human >= 1 && human <= MaxClients && is_user_alive(human) && get_user_team(human) == get_user_team(bot) ? human : nearest_teammate(bot)
	if (g_CrazyLastN < sizeof g_CrazyLast)
		g_CrazyLast[g_CrazyLastN++] = k
	else
	{
		for (new i = 1; i < sizeof g_CrazyLast; i++)
			g_CrazyLast[i - 1] = g_CrazyLast[i]
		g_CrazyLast[sizeof g_CrazyLast - 1] = k
	}
	g_CrazyKind[bot] = k
	g_CrazyFor[bot] = human
	g_CrazyStep[bot] = 0
	g_CrazyEnt[bot] = 0
	new Float:p[3], Float:me[3]
	pev(bot, pev_origin, me)
	new left = max(10, floatround(get_cvar_float("mp_roundtime") * 60.0 - (get_gametime() - g_RoundLiveAt)))
	switch (k)
	{
		// knife run at their spawn
		case 0: { server_cmd("ls_bot %d knifeonly 30", bot); if (crazy_there(bot, human, p) || enemy_spawn(bot, p)) server_cmd("ls_bot %d goto %.0f %.0f %.0f 0 0 bc", bot, p[0], p[1], p[2]); }
		// its logo on the nearest wall
		case 1: spray_go(bot, SPOT_NONE)
		// a noscope
		case 2: { ahead(bot, 800.0, 40.0, p); server_cmd("ls_bot %d lookat %.0f %.0f %.0f 1", bot, p[0], p[1], p[2]); crazy_later(bot, 0.6); }
		// a bunny-hop chain
		case 3: { hops(bot, 14); if (enemy_spawn(bot, p) && !g_BombPlanted && !user_has_weapon(bot, CSW_C4) && spot_off(bot, 500.0, p)) server_cmd("ls_bot %d goto %.0f %.0f %.0f 0 0 bc", bot, p[0], p[1], p[2]); }
		// drops its gun: pistol only
		case 4: engclient_cmd(bot, "drop")
		// rushes alone, yelling
		case 5: { if (enemy_spawn(bot, p)) server_cmd("ls_bot %d goto %.0f %.0f %.0f 0 0 bc", bot, p[0], p[1], p[2]); }
		// dances on the bomb site
		case 6: { if (g_SiteCount) { p = g_Sites[random(g_SiteCount)]; server_cmd("ls_bot %d goto %.0f %.0f %.0f 0 12 bc", bot, p[0], p[1], p[2]); crazy_later(bot, 9.0); } }
		// every grenade it has (bought first, with the brain's buy), all at once
		case 7:
		{
			if (brain_cvar("bot_ls_stunts"))
				server_cmd("ls_bot %d buy allnades", bot)
			crazy_steps(bot)
		}
		// hides in a weird spot
		case 8: { if (spot_off(bot, 500.0, p)) server_cmd("ls_bot %d goto %.0f %.0f %.0f 0 15 bc", bot, p[0], p[1], p[2]); crazy_later(bot, 6.0); }
		// spins, spraying at the sky
		case 9: { server_cmd("ls_bot %d fire 6", bot); crazy_steps(bot); }
		// laps round a site
		case 10, 26: { g_CrazyEnt[bot] = who; crazy_steps(bot); }
		// knife only for the rest of the round
		case 11: server_cmd("ls_bot %d knifeonly %d", bot, left)
		// walks "backwards": over to their side, looking back at its own spawn
		case 12:
		{
			if (enemy_spawn(bot, p))
				server_cmd("ls_bot %d goto %.0f %.0f %.0f 1 0 bc", bot, p[0], p[1], p[2])
			if (brain_cvar("bot_ls_stunts"))
				server_cmd("ls_bot %d backward 12", bot)
			new Float:back[3]
			ahead(bot, -600.0, 30.0, back)
			if (!brain_cvar("bot_ls_stunts"))
				server_cmd("ls_bot %d lookat %.0f %.0f %.0f 12", bot, back[0], back[1], back[2])
		}
		// crouch-walks the whole way to them
		case 13: { if (enemy_spawn(bot, p)) server_cmd("ls_bot %d goto %.0f %.0f %.0f 1 0 bc", bot, p[0], p[1], p[2]); server_cmd("ls_bot %d crouch 25", bot); }
		// tries to stand on a teammate's head
		case 14:
		{
			new m = who
			if (m && brain_cvar("bot_ls_stunts"))
				server_cmd("ls_bot %d headstand %d 12", bot, m)
			else if (m)
			{
				pev(m, pev_origin, p)
				server_cmd("ls_bot %d goto %.0f %.0f %.0f 0 0 bc", bot, p[0], p[1], p[2])
				crazy_later(bot, 3.0)
			}
		}
		// jumps on every box on the way
		case 15:
		{
			if (g_SiteCount)
			{
				p = g_Sites[random(g_SiteCount)]
				server_cmd("ls_bot %d goto %.0f %.0f %.0f 0 0 bc", bot, p[0], p[1], p[2])
			}
			server_cmd("ls_bot %d jump 12 1.1", bot)
		}
		// throws its gun as far as it can
		case 16: { ahead(bot, 300.0, 400.0, p); server_cmd("ls_bot %d lookat %.0f %.0f %.0f 1", bot, p[0], p[1], p[2]); crazy_later(bot, 0.5); }
		// a flash at its own feet
		case 17:
		{
			new Float:view[3]
			pev(bot, pev_v_angle, view)
			util_throw(bot, 1, 85.0, view[1])
		}
		// throws the bomb (or its gun) far
		case 18: { ahead(bot, 300.0, 400.0, p); server_cmd("ls_bot %d lookat %.0f %.0f %.0f 1", bot, p[0], p[1], p[2]); crazy_later(bot, 0.5); }
		// shotgun only, rushing
		case 19: { engclient_cmd(bot, user_has_weapon(bot, CSW_M3) ? "weapon_m3" : "weapon_xm1014"); if (enemy_spawn(bot, p)) server_cmd("ls_bot %d goto %.0f %.0f %.0f 0 0 bc", bot, p[0], p[1], p[2]); }
		// the floor is lava
		case 20: hops(bot, 14)
		// shoots the windows and lights (the breakables near it)
		case 21: { new e = breakable_near(bot); if (e) { new Float:none[3]; shoot_fire(bot, e, none, 1.0, false); } else { ahead(bot, 400.0, 200.0, p); shoot_fire(bot, 0, p, 0.8, false); } }
		// plays dead in a corner and pops up
		case 22: { if (spot_off(bot, 300.0, p)) server_cmd("ls_bot %d goto %.0f %.0f %.0f 0 10 bc", bot, p[0], p[1], p[2]); crazy_later(bot, 4.0); }
		// sprays the AWP like a rifle
		case 23: { ahead(bot, 700.0, 30.0, p); shoot_fire(bot, 0, p, 2.0, false); }
		// deagle only
		case 24: engclient_cmd(bot, "weapon_deagle")
		// knife emote: slashing left and right
		case 25: { server_cmd("ls_bot %d knifeonly 11", bot); server_cmd("ls_bot %d fire 10", bot); crazy_steps(bot); }
		// circles a teammate
		// runs to the far corner and guards it
		case 27: { far_spot(bot, p); server_cmd("ls_bot %d goto %.0f %.0f %.0f 0 30 bc", bot, p[0], p[1], p[2]); }
		// climbs the highest spot it knows and won't come down
		case 28:
		{
			if (brain_cvar("bot_ls_stunts"))
				server_cmd("ls_bot %d highspot 900 25", bot)
			else
			{
				high_spot(bot, p)
				server_cmd("ls_bot %d goto %.0f %.0f %.0f 0 30 bc", bot, p[0], p[1], p[2])
			}
		}
		// buys a teammate a gun and runs off
		case 29: { new m = nearest_teammate(bot); if (m) server_cmd("ls_bot %d buyfor %d %d", bot, m, get_user_team(bot) == 2 ? CSW_M4A1 : CSW_AK47); if (enemy_spawn(bot, p)) crazy_later(bot, 4.0); }
		// rushes mid alone with a pistol
		case 30: { engclient_cmd(bot, "drop"); if (enemy_spawn(bot, p)) server_cmd("ls_bot %d goto %.0f %.0f %.0f 0 0 bc", bot, p[0], p[1], p[2]); }
		// a knife spin
		case 31: { server_cmd("ls_bot %d knifeonly 11", bot); crazy_steps(bot); }
	}
}

// "in there": where they're aiming
bool:crazy_there(bot, human, Float:p[3])
{
	new label[16]
	return g_CrazyArg[bot] == CRAZY_KNIFE && human >= 1 && human <= MaxClients && is_user_alive(human) && req_target(human, SPOT_THERE, "", p, label, charsmax(label))
}

// Its own start line (the crazy ones' sections: r_crazy_0 ... r_crazy_31; else "watch this"),
// and now and then how it went
return_crazy_line(bot, human, k)
{
	if (!answer_soon(bot, fmt("r_crazy_%d", k), human, !teams_off(), 0.2))
		answer_soon(bot, "r_req_crazy", human, !teams_off(), 0.2)
}

public task_crazy_after(const data[])
{
	new bot = find_player("k", data[0])
	if (bot && is_user_connected(bot) && !g_RoundOver)
		answer_soon(bot, "r_crazy_after", data[1], !teams_off(), 0.0)
}

crazy_later(bot, Float:secs)
{
	g_CrazyStep[bot] = -1
	remove_task(TASK_CRAZY + bot)
	set_task(secs, "task_crazy", TASK_CRAZY + bot)
}

crazy_steps(bot)
{
	g_CrazyStep[bot] = 0
	new Float:view[3]
	pev(bot, pev_v_angle, view)
	g_CrazyYaw[bot] = view[1]
	remove_task(TASK_CRAZY + bot)
	set_task(0.5, "task_crazy", TASK_CRAZY + bot, _, _, "b")
}

// The second part of some ("pops up", "dances", the throw), or the steps of a spin, laps, a
// circle round a teammate, a knife emote
public task_crazy(tid)
{
	new bot = tid - TASK_CRAZY, k = g_CrazyKind[bot]
	if (!is_user_alive(bot) || bot_target(bot) || g_RoundOver)
	{
		remove_task(tid)
		return
	}
	new Float:me[3], Float:p[3], Float:out[3], Float:view[3]
	pev(bot, pev_origin, me)
	pev(bot, pev_v_angle, view)
	if (floatabs(view[1] - g_CrazyYaw[bot]) > 25.0)
		g_CrazyTurned[bot] = true
	g_CrazyYaw[bot] = view[1]
	if (g_CrazyStep[bot] < 0)
	{
		switch (k)
		{
			case 2: server_cmd("ls_bot %d fire 0.15", bot)
			case 6: { g_ReqAct[bot] = I_DANCE; act_start(bot, I_DANCE); }
			case 8: server_cmd("ls_bot %d crouch 8", bot)
			case 14: server_cmd("ls_bot %d jump 4 0.6", bot)
			case 16, 18:
			{
				if (k == 18 && user_has_weapon(bot, CSW_C4))
					engclient_cmd(bot, "weapon_c4")
				engclient_cmd(bot, "drop")
			}
			case 22: { server_cmd("ls_bot %d crouch 6", bot); server_cmd("ls_bot %d freeze 6", bot); set_task(6.5, "task_crazy_pop", bot); }
			case 29: { if (enemy_spawn(bot, p)) server_cmd("ls_bot %d goto %.0f %.0f %.0f 0 0 bc", bot, p[0], p[1], p[2]); }
		}
		return
	}
	if (++g_CrazyStep[bot] > 20)
	{
		remove_task(tid)
		return
	}
	new Float:a = float(g_CrazyStep[bot]) * 1.1
	switch (k)
	{
		// every grenade it has, one after another
		case 7:
		{
			if (g_CrazyStep[bot] == 2)
				g_CrazyNades[bot] = crazy_nades(bot)
			if (g_CrazyStep[bot] % 5 == 3)
			{
				util_throw(bot, user_has_weapon(bot, CSW_HEGRENADE) ? 3 : user_has_weapon(bot, CSW_FLASHBANG) ? 1 : 2, -15.0, view[1])
			}
		}
		case 9, 31: { p[0] = me[0] + floatcos(a, radian) * 200.0; p[1] = me[1] + floatsin(a, radian) * 200.0; p[2] = me[2] + (k == 9 ? 300.0 : 20.0); server_cmd("ls_bot %d lookat %.0f %.0f %.0f 0.5", bot, p[0], p[1], p[2]); }
		case 25: { a = (g_CrazyStep[bot] % 2) ? 0.6 : -0.6; ahead(bot, 100.0, 20.0, p); server_cmd("ls_bot %d lookat %.0f %.0f %.0f 0.5", bot, p[0] + floatcos(a, radian) * 60.0, p[1] + floatsin(a, radian) * 60.0, p[2]); }
		case 10, 26:
		{
			new Float:c[3]
			if (k == 26 || k == 10)
			{
				if (!g_CrazyEnt[bot] || !is_user_alive(g_CrazyEnt[bot]))
				{
					remove_task(tid)
					return
				}
				pev(g_CrazyEnt[bot], pev_origin, c)
			}
			new Float:rad = k == 10 ? 240.0 : 120.0
			p[0] = c[0] + floatcos(a * 0.55, radian) * rad
			p[1] = c[1] + floatsin(a * 0.55, radian) * rad
			p[2] = c[2] + 16.0
			if (!walkable_near(p, c, out))
				out = c
			server_cmd("ls_bot %d goto %.0f %.0f %.0f 0 0 bc", bot, out[0], out[1], out[2])
		}
	}
}

public task_crazy_pop(bot)
{
	if (is_user_alive(bot))
	{
		server_cmd("ls_bot %d jump 3 0.4", bot)
		answer_soon(bot, "r_crazy_boo", 0, !teams_off(), 0.0)
	}
}

// The teammate nearest it (a player, alive), 0 none
nearest_teammate(bot)
{
	new t = get_user_team(bot), best, Float:bd = 99999.0, Float:o[3], Float:q[3]
	pev(bot, pev_origin, o)
	for (new i = 1; i <= MaxClients; i++)
		if (i != bot && is_user_alive(i) && get_user_team(i) == t)
		{
			pev(i, pev_origin, q)
			new Float:d = get_distance_f(o, q)
			if (d < bd)
			{
				bd = d
				best = i
			}
		}
	return best
}

// A window, a crate, a light near it to shoot (func_breakable within 900), 0 none
breakable_near(bot)
{
	new Float:o[3], Float:q[3], Float:mins[3], Float:maxs[3], ent = -1, best, Float:bd = 900.0
	pev(bot, pev_origin, o)
	while ((ent = engfunc(EngFunc_FindEntityByString, ent, "classname", "func_breakable")) > 0)
	{
		if (pev(ent, pev_takedamage) == 0.0 || pev(ent, pev_health) <= 0.0)
			continue
		pev(ent, pev_absmin, mins)
		pev(ent, pev_absmax, maxs)
		for (new i = 0; i < 3; i++)
			q[i] = (mins[i] + maxs[i]) * 0.5
		new Float:d = get_distance_f(o, q)
		if (d < bd)
		{
			bd = d
			best = ent
		}
	}
	return best
}

// The spot it knows furthest from it (a spawn or a site)
far_spot(bot, Float:out[3])
{
	new Float:o[3], Float:bd = -1.0
	pev(bot, pev_origin, o)
	out = o
	for (new k = 0; k < g_SiteCount; k++)
		if (get_distance_f(o, g_Sites[k]) > bd)
		{
			bd = get_distance_f(o, g_Sites[k])
			out = g_Sites[k]
		}
	if (g_HaveT && get_distance_f(o, g_SpawnT) > bd)
	{
		bd = get_distance_f(o, g_SpawnT)
		out = g_SpawnT
	}
	if (g_HaveCT && get_distance_f(o, g_SpawnCT) > bd)
		out = g_SpawnCT
}

// The highest spot it knows (a spawn or a site)
high_spot(bot, Float:out[3])
{
	pev(bot, pev_origin, out)
	new Float:z = -99999.0
	for (new k = 0; k < g_SiteCount; k++)
		if (g_Sites[k][2] > z)
		{
			z = g_Sites[k][2]
			out = g_Sites[k]
		}
	if (g_HaveT && g_SpawnT[2] > z)
	{
		z = g_SpawnT[2]
		out = g_SpawnT
	}
	if (g_HaveCT && g_SpawnCT[2] > z)
		out = g_SpawnCT
}

// ---- orders with a time on them: "for 2 minutes", "for 30 seconds", "1m30", "half a minute",
// "till the bomb is planted", "for the rest of the round", "till i say stop" ----------------

// Seconds asked in what someone said: > 0 a time, ORDER_ROUND the rest of the round,
// ORDER_STOP till they say stop, ORDER_PLANT till the bomb's down; 0 none

Float:order_secs(const c[])
{
	static const ROUND[][] = { "rest of the round", "rest of round", "till the round ends", "until the round ends", "till round end",
		"until round end", "till the end of the round", "until the end of the round", "whole round", "all round" }
	if (any_in(c, ROUND, sizeof ROUND))
		return ORDER_ROUND
	static const STOPS[][] = { "till i say stop", "until i say stop", "till i say so", "until i say so", "until i tell you", "till i tell you" }
	if (any_in(c, STOPS, sizeof STOPS))
		return ORDER_STOP
	static const PLANT[][] = { "till the bomb is planted", "until the bomb is planted", "till its planted", "until its planted",
		"till we plant", "until we plant", "till the plant", "until the plant", "till bomb is planted", "until bomb is planted" }
	if (any_in(c, PLANT, sizeof PLANT))
		return ORDER_PLANT
	if (word_in(c, "half a minute") || word_in(c, "half a min"))
		return 30.0
	if (word_in(c, "a minute") || word_in(c, "a min") || word_in(c, "one minute") || word_in(c, "one min"))
		return 60.0
	if (word_in(c, "a few seconds") || word_in(c, "a sec") || word_in(c, "a second"))
		return word_in(c, "a few seconds") ? 10.0 : 0.0
	// numbers: "2 minutes", "30 seconds", "1 min", "90s", "1m30", "1:30", "2 mins 15 secs"
	new Float:total, bool:any
	for (new i = 0; c[i]; )
	{
		if (!isdigit(c[i]) || (i > 0 && isalnum(c[i - 1])))
		{
			i++
			continue
		}
		new n
		while (isdigit(c[i]))
			n = n * 10 + (c[i++] - '0')
		// "1:30"
		if (c[i] == ':' && isdigit(c[i + 1]))
		{
			new s
			i++
			while (isdigit(c[i]))
				s = s * 10 + (c[i++] - '0')
			total += float(n * 60 + s)
			any = true
			continue
		}
		new j = i
		while (c[j] == ' ')
			j++
		new unit[12], k
		while (isalpha(c[j]) && k < charsmax(unit))
			unit[k++] = c[j++]
		unit[k] = 0
		if (equal(unit, "m") || equal(unit, "min") || equal(unit, "mins") || equal(unit, "minute") || equal(unit, "minutes"))
		{
			total += float(n) * 60.0
			any = true
			// "1m30": the seconds right after
			if (isdigit(c[j]))
			{
				new s
				while (isdigit(c[j]))
					s = s * 10 + (c[j++] - '0')
				total += float(s)
			}
		}
		else if (equal(unit, "s") || equal(unit, "sec") || equal(unit, "secs") || equal(unit, "second") || equal(unit, "seconds"))
		{
			total += float(n)
			any = true
		}
		i = j
	}
	return any ? total : 0.0
}

// The time an order runs, from what was asked: 5 s to 5 min, never past the round's end
// (the rest of the round, till stop, till the plant: to the round's end); 0 none
Float:order_until(Float:asked, Float:now)
{
	if (asked == 0.0)
		return 0.0
	new Float:left = get_cvar_float("mp_roundtime") * 60.0 - (now - g_RoundLiveAt)
	if (g_Freeze || left <= 0.0)
		left = get_cvar_float("mp_roundtime") * 60.0
	new Float:secs = asked > 0.0 ? floatclamp(asked, 5.0, 300.0) : 300.0
	return now + floatmin(secs, floatmax(left, 5.0))
}

// Its time is up: past it, or the bomb's down for a "till the plant"
bool:order_over(Float:until, bool:tillplant, Float:now, bool:planted)
{
	return until > 0.0 && (now >= until || (tillplant && planted))
}

// A timed order: kept up (the game's bot drops an order after 30 s) and ended when its time is
// up ("ok times up"); at obey 0-2 now and then one gets bored and leaves early ("bored, im out")
public task_req_timer(tid)
{
	new bot = tid - TASK_TIMER, it = g_ReqAct[bot], human = g_ReqFor[bot]
	new Float:now = get_gametime()
	if (!it || !is_user_connected(bot) || g_ReqUntil[bot] <= 0.0)
	{
		remove_task(tid)
		return
	}
	new bool:over = order_over(g_ReqUntil[bot], g_ReqTillPlant[bot], now, g_BombPlanted) || !is_user_alive(bot) || g_ReqRound[bot] != g_Round
	new ob = get_pcvar_num(g_pObey)
	new bool:bored = !over && ob < 3 && random_float(0.0, 1.0) < (ob == 0 ? 0.02 : ob == 1 ? 0.008 : 0.003)
		* ((trait(bot, "temper", "tilty") || trait(bot, "role", "drifter")) ? 2.0 : 1.0)
	if (over || bored)
	{
		remove_task(tid)
		new bool:said = is_user_alive(bot) && human >= 1 && human <= MaxClients && is_user_connected(human)
		if (said && (bored || g_ReqRound[bot] == g_Round))
			answer_soon(bot, bored ? "r_req_bored" : "r_req_timesup", human, !teams_off(), 0.0)
		if (is_user_alive(bot) && g_Fork)
			server_cmd("ls_bot %d release bc", bot)
		req_clear(bot)
		return
	}
	// kept up every 20 s
	if (++g_ReqKeep[bot] >= 20 && is_user_alive(bot) && !g_ReqWaitLive[bot] && !fighting(bot) && !brain_cvar("bot_ls_long_orders"))
	{
		g_ReqKeep[bot] = 0
		if (it == I_HOLD || it == I_GOTO || it == I_FOLLOW || it == I_COME)
		{
			if (it == I_COME)
				req_target(human, SPOT_HUMAN, "", g_ReqTo[bot], g_CtxSite, charsmax(g_CtxSite))
			req_do(bot, human, it, g_ReqArg[bot])
			g_CtxSite[0] = 0
		}
	}
}

// ---- teamwork, social and fun asks (batch 3): trade me, boost me, cover me while i plant,
// knife fight, rules for a round, hide and seek, bow to the MVP, gun pile, teach me a spot,
// race me, roast / say something nice; grudges, favors owed, cocky and tilted moods, clans ----


// Holds a grudge against this person still (and it isn't "always" obey)
bool:grudge(bot, human)
{
	return human >= 1 && human <= MaxClients && g_Grudge[bot][human] >= g_Round && get_pcvar_num(g_pObey) < 3
}

// A person's line to a bot: an insult starts a grudge for a few rounds (and a clanmate sticks
// up for it); "sorry raj" ends it
note_grudge(id, to, const msg[], const section[])
{
	if (!to || !is_user_bot(to) || is_user_bot(id))
		return
	if (word_in(msg, "sorry") || word_in(msg, "my bad") || word_in(msg, "apologies") || word_in(msg, "sry"))
	{
		if (g_Grudge[to][id] >= g_Round)
		{
			g_Grudge[to][id] = 0
			answer_soon(to, "r_grudge_ok", id, false, 0.5)
		}
		return
	}
	if (!(toxic_section(section) || equal(section, "r_trash") || equal(section, "r_noob") || equal(section, "r_ez") || equal(section, "r_crude")
		|| equal(section, "r_tease")))
		return
	g_Grudge[to][id] = g_Round + random_num(2, 4)
	// a clanmate sticks up for it
	for (new b = 1; b <= MaxClients; b++)
		if (b != to && is_user_connected(b) && is_user_bot(b) && clanmates(b, to) && !g_AiState[b] && random_num(0, 1))
		{
			short_name(to, g_CtxCarrier, charsmax(g_CtxCarrier))
			answer(b, "r_clan_defend", id, false, random_float(1.5, 3.0))
			g_CtxCarrier[0] = 0
			break
		}
}

// Round start: one it did a favor asks for one back now and then ("u owe me one, drop?"); a
// clanmate pair sticks together some rounds
favors_round()
{
	for (new b = 1; b <= MaxClients; b++)
	{
		if (!is_user_alive(b) || !is_user_bot(b))
			continue
		for (new h = 1; h <= MaxClients; h++)
		{
			if (!g_Owe[b][h] || !is_user_alive(h) || is_user_bot(h) || get_user_team(h) != get_user_team(b))
				continue
			if (cs_get_user_money(b) < 2000 && cs_get_user_money(h) >= 4000 && random_num(0, 1))
			{
				g_Owe[b][h] = false
				answer_soon(b, "r_favor_drop", h, true, random_float(2.0, 5.0))
			}
			else if (random_num(1, 100) <= 12)
			{
				g_Owe[b][h] = false
				answer_soon(b, "r_favor_cover", h, true, random_float(8.0, 20.0))
			}
		}
	}
	if (puppets_ok() && !match_like() && !teams_off())
		set_task(4.0, "task_clan_pairs", TASK_CLAN)
}

public task_clan_pairs()
{
	for (new b = 1; b <= MaxClients; b++)
	{
		if (!is_user_alive(b) || !is_user_bot(b) || g_ReqAct[b] || random_num(1, 100) > 25)
			continue
		for (new m = 1; m <= MaxClients; m++)
			if (m != b && is_user_alive(m) && is_user_bot(m) && get_user_team(m) == get_user_team(b) && clanmates(b, m))
			{
				g_FollowTold[b] = true
				server_cmd("ls_bot %d follow %d 30", b, m)
				break
			}
	}
}

// The player named after a word ("roast lamb", "something nice about raj"), 0 none
named_after(id, const word[], not = 0)
{
	return named_player(id, word, not, false)
}

// The player named after `word` in what was said ("roast lamb"), else anywhere in it: languages that
// put the name first ("lamb'i giydir", "lamb 夸一下") and names with a case ending ("zjedź lamba").
// Read in English first (g_HeardMsg), then as typed. alive: only the living
named_player(id, const word[], not, bool:alive)
{
	new m[192]
	for (new pass = 0; pass < 4; pass++)
	{
		if (pass < 2)
			copy(m, charsmax(m), g_HeardMsg)
		else
		{
			copy(m, charsmax(m), g_HumanMsg)
			utf8_lower(m, charsmax(m))
		}
		new from = 0
		if (!(pass & 1))
		{
			new at = contain(m, word)
			if (at < 0)
				continue
			from = at + strlen(word)
		}
		new best, score
		for (new i = 1; i <= MaxClients; i++)
		{
			if (i == not || i == id || !is_user_connected(i) || (alive && !is_user_alive(i)))
				continue
			new sc = name_score(m[from], i)
			if (sc > score)
			{
				score = sc
				best = i
			}
		}
		if (score >= 2)
			return best
	}
	return 0
}

// "roast lamb", "raj say something nice about lamb": banter about someone, on demand (the
// written line; with the model on it writes it, as any other answer)
Float:roast_heard(id, to, it, bool:team, Float:extra)
{
	new target = named_after(id, it == I_ROAST ? "roast" : "about", to)
	if (!target)
		target = named_after(id, it == I_ROAST ? "of" : "nice", to)
	new low[192]
	copy(low, charsmax(low), g_HeardMsg)
	if (!target && (word_in(low, "me") || word_in(low, "myself")))
		target = id
	// the only name in it is the one it's about ("roast caleb", "calebi giydir"), not who's asked:
	// another bot says it
	if (!target && to)
	{
		target = to
		to = 0
	}
	new speaker = to && is_user_connected(to) && can_answer(to, id) ? to : 0
	if (!speaker)
		speaker = talker_mate(id)
	if (!speaker || speaker == target)
		return 0.0
	trace_bot(speaker)
	if (!target)
	{
		answer_soon(speaker, "r_req_where", id, team, extra)
		return 1.5
	}
	short_name(target, g_CtxCarrier, charsmax(g_CtxCarrier))
	// (one with a grudge against them, or a clanmate asked to roast its own: in character)
	new sec[24]
	if (it == I_ROAST && clanmates(speaker, target))
		copy(sec, charsmax(sec), "r_roast_clan")
	else if (it == I_PRAISE && grudge(speaker, target))
		copy(sec, charsmax(sec), "r_req_grudge")
	else
		copy(sec, charsmax(sec), it == I_ROAST ? "r_roast" : "r_praise")
	answer(speaker, sec, target == id ? id : target, team, extra + 0.4)
	g_CtxCarrier[0] = 0
	trace_add(g_TrDecision, charsmax(g_TrDecision), sec)
	return 2.0
}

// "trade me": shadows them (the brain's shadow, else a follow) and goes for whoever kills them
trade_go(bot, human)
{
	if (brain_cvar("bot_ls_shadow"))
		server_cmd("ls_bot %d shadow %d 60", bot, human)
	else
		server_cmd("ls_bot %d follow %d 30", bot, human)
}

// Someone died: the bots trading them go for the killer; a duel or a race may be over
death_orders(killer, victim)
{
	if (killer >= 1 && killer <= MaxClients && killer != victim)
		for (new b = 1; b <= MaxClients; b++)
			if (is_user_alive(b) && is_user_bot(b) && g_ReqAct[b] == I_TRADE && g_ReqFor[b] == victim && get_user_team(killer) != get_user_team(b))
			{
				server_cmd("ls_bot %d release bc", b)
				server_cmd("ls_bot %d enemy %d 8", b, killer)
				answer_soon(b, "r_trade_go", victim, true, 0.3)
				req_clear(b)
			}
	if (g_DuelBot && (victim == g_DuelBot || victim == g_DuelHuman))
		duel_end(victim == g_DuelBot ? g_DuelHuman : g_DuelBot)
	if (killer >= 1 && killer <= MaxClients && is_user_bot(killer) && g_RoundKills[killer] >= 4)
		g_CockyRound[killer] = g_Round
}

// "boost me": over to them, then crouched still so they can jump on its head (the brain's
// boost, else a crouch and a freeze once it's there); 25 s, or till "stop"
boost_go(bot, human)
{
	if (brain_cvar("bot_ls_boost"))
	{
		server_cmd("ls_bot %d boost %d 25", bot, human)
		return
	}
	new Float:o[3]
	pev(human, pev_origin, o)
	server_cmd("ls_bot %d goto %.0f %.0f %.0f 0 0 bc", bot, o[0], o[1], o[2])
	g_FollowLeft[bot] = 40
	remove_task(TASK_BOOST + bot)
	set_task(0.5, "task_boost", TASK_BOOST + bot, _, _, "b")
}

public task_boost(tid)
{
	new bot = tid - TASK_BOOST, human = g_ReqFor[bot]
	if (!is_user_alive(bot) || g_ReqAct[bot] != I_BOOST || human < 1 || human > MaxClients || !is_user_alive(human) || --g_FollowLeft[bot] < 0)
	{
		remove_task(tid)
		return
	}
	if (entity_dist(bot, human) < 80.0)
	{
		remove_task(tid)
		server_cmd("ls_bot %d crouch 25", bot)
		server_cmd("ls_bot %d freeze 25", bot)
	}
}

Float:entity_dist(a, b)
{
	new Float:x[3], Float:y[3]
	pev(a, pev_origin, x)
	pev(b, pev_origin, y)
	return get_distance_f(x, y)
}

// "cover me while i plant": round them, each facing out (slot: its spot on the ring)
guard_go(bot, human, slot)
{
	new Float:them[3], Float:p[3], Float:out[3]
	pev(human, pev_origin, them)
	new Float:a = float(max(slot, 1) - 1) * 1.5708 + random_float(-0.3, 0.3)
	p[0] = them[0] + floatcos(a, radian) * 140.0
	p[1] = them[1] + floatsin(a, radian) * 140.0
	p[2] = them[2] + 16.0
	if (!walkable_near(p, them, out))
		out = them
	g_ReqTo[bot] = out
	server_cmd("ls_bot %d goto %.0f %.0f %.0f 0 15 bc", bot, out[0], out[1], out[2])
	remove_task(TASK_GUARD + bot)
	set_task(2.5, "task_guard_face", TASK_GUARD + bot)
}

public task_guard_face(tid)
{
	new bot = tid - TASK_GUARD, human = g_ReqFor[bot]
	if (!is_user_alive(bot) || g_ReqAct[bot] != I_GUARD || human < 1 || human > MaxClients || !is_user_alive(human))
		return
	new Float:me[3], Float:them[3], Float:at[3]
	pev(bot, pev_origin, me)
	pev(human, pev_origin, them)
	for (new i = 0; i < 2; i++)
		at[i] = me[i] + (me[i] - them[i]) * 4.0
	at[2] = me[2] + 40.0
	server_cmd("ls_bot %d lookat %.0f %.0f %.0f 12", bot, at[0], at[1], at[2])
}

// "fake b with the nades": the ones faking throw what they have at the site on the way
public task_fake_nades(tid)
{
	new bot = tid - TASK_FAKENADE
	if (!is_user_alive(bot) || g_ReqAct[bot] != I_GOTO || fighting(bot))
		return
	new Float:p[3]
	p = g_ReqTo[bot]
	static const KIND[][] = { "smoke", "flash", "he" }
	static const CSW[] = { CSW_SMOKEGRENADE, CSW_FLASHBANG, CSW_HEGRENADE }
	for (new i = 0; i < 3; i++)
		if (user_has_weapon(bot, CSW[i]))
		{
			server_cmd("ls_bot %d throw %s %.0f %.0f %.0f", bot, KIND[i], p[0], p[1], p[2])
			break
		}
}

// "dont peek, wait for me": held till they swing (move off, or shoot), then it swings with them
swing_watch(human)
{
	pev(human, pev_origin, g_SwingFrom[human])
	g_SwingUntil[human] = get_gametime() + 40.0
	remove_task(TASK_SWING + human)
	set_task(0.3, "task_swing", TASK_SWING + human, _, _, "b")
}

public task_swing(tid)
{
	new human = tid - TASK_SWING
	if (!is_user_alive(human) || get_gametime() > g_SwingUntil[human])
	{
		remove_task(tid)
		return
	}
	new Float:o[3]
	pev(human, pev_origin, o)
	if (get_distance_f(o, g_SwingFrom[human]) < 180.0 && !(pev(human, pev_button) & IN_ATTACK))
		return
	remove_task(tid)
	new said
	for (new b = 1; b <= MaxClients; b++)
		if (g_Swing[b] && is_user_alive(b) && g_ReqFor[b] == human && g_ReqAct[b] == I_HOLD)
		{
			g_Swing[b] = false
			req_clear(b)
			server_cmd("ls_bot %d release bc", b)
			server_cmd("ls_bot %d goto %.0f %.0f %.0f 0 0 bc", b, o[0], o[1], o[2])
			if (!said++)
				answer_soon(b, "r_req_swing", human, true, 0.2)
		}
}

// "knife fight me": one bot, knife only, after them (the brain's duel, else a knife and its own
// chase); the rest gather round and cheer or heckle; over when one dies, at 60 s, or "stop"
Float:duel_heard(id, to, bool:team, Float:extra)
{
	if (g_DuelBot || !alive_asker(id) || !puppets_ok())
	{
		trace_add(g_TrDecision, charsmax(g_TrDecision), "duel on already")
		return g_DuelBot ? 1.0 : -1.0
	}
	new list[2]
	if (!team_poll(id, to, I_DUEL, list, 1, team, extra, false))
		return 1.5
	new bot = list[0]
	g_DuelBot = bot
	g_DuelHuman = id
	g_DuelUntil = get_gametime() + 60.0
	g_DuelScore[0] = g_DuelScore[1] = 0
	req_set(bot, id, I_DUEL, 0, "", team, false, false, 1)
	if (brain_cvar("bot_ls_duel"))
		server_cmd("ls_bot %d duel %d 60", bot, id)
	else
		server_cmd("ls_bot %d knifeonly 60", bot)
	// the crowd: up to four round them
	new done[33], nd
	done[nd++] = bot
	g_DuelNFans = 0
	new Float:c[3]
	pev(id, pev_origin, c)
	for (new k = 0; k < 4; k++)
	{
		new f = nearest_mate(id, done, nd)
		if (!f || entity_dist(f, id) > 1500.0 || fighting(f))
			break
		done[nd++] = f
		g_DuelFans[g_DuelNFans++] = f
		if (brain_cvar("bot_ls_duel"))
		{
			server_cmd("ls_bot %d spectate %d radius %d 60", f, id, 260 + k * 30)
			continue
		}
		new Float:p[3], Float:out[3], Float:a = float(k) * 1.57 + 0.8
		p[0] = c[0] + floatcos(a, radian) * 280.0
		p[1] = c[1] + floatsin(a, radian) * 280.0
		p[2] = c[2] + 16.0
		if (walkable_near(p, c, out))
			server_cmd("ls_bot %d goto %.0f %.0f %.0f 0 30 bc", f, out[0], out[1], out[2])
	}
	remove_task(TASK_DUEL)
	set_task(0.4, "task_duel", TASK_DUEL, _, _, "b")
	return 2.0
}

public task_duel()
{
	new bot = g_DuelBot, human = g_DuelHuman
	if (!bot || !is_user_alive(bot) || !is_user_alive(human) || g_ReqAct[bot] != I_DUEL || get_gametime() > g_DuelUntil || g_RoundOver)
	{
		duel_end(0)
		return
	}
	if (!brain_cvar("bot_ls_duel"))
	{
		new Float:o[3]
		pev(human, pev_origin, o)
		if (entity_dist(bot, human) < 75.0)
		{
			server_cmd("ls_bot %d lookent %d 0.6", bot, human)
			server_cmd("ls_bot %d fire 0.3", bot)
		}
		else
			server_cmd("ls_bot %d goto %.0f %.0f %.0f 0 0 bc", bot, o[0], o[1], o[2])
	}
	// (friendly fire off: the person's knife hits counted here - the knife out, close, facing it,
	// the attack pressed; first to 3)
	if (!get_cvar_num("mp_friendlyfire") && get_user_weapon(human) == CSW_KNIFE && (pev(human, pev_button) & (IN_ATTACK | IN_ATTACK2))
		&& entity_dist(bot, human) < 80.0 && get_gametime() - g_DuelHitAt[1] > 0.7 && facing(human, bot))
	{
		g_DuelHitAt[1] = get_gametime()
		duel_hit(human)
		if (!g_DuelBot)
			return
	}
	// the crowd now and then
	if (g_DuelNFans && random_num(1, 100) <= 4)
	{
		new f = g_DuelFans[random(g_DuelNFans)]
		if (is_user_alive(f))
			answer_soon(f, random_num(0, 1) ? "r_duel_cheer" : "r_duel_heckle", human, false, 0.0)
	}
}

// Facing someone (within 40 degrees)
bool:facing(a, b)
{
	new Float:ang[3], Float:fwd[3], Float:x[3], Float:y[3]
	pev(a, pev_v_angle, ang)
	angle_vector(ang, ANGLEVECTOR_FORWARD, fwd)
	pev(a, pev_origin, x)
	pev(b, pev_origin, y)
	new Float:d[3], Float:len
	for (new i = 0; i < 2; i++)
	{
		d[i] = y[i] - x[i]
		len += d[i] * d[i]
	}
	len = floatsqroot(len)
	if (len < 1.0)
		return true
	return (fwd[0] * d[0] + fwd[1] * d[1]) / len > 0.77
}

// A hit in a duel with friendly fire off (nobody's hurt): the score, said by a fan; first to 3
// wins, and the loser goes down - a crouch and "ded" - while the crowd reacts
duel_hit(who)
{
	new bot = g_DuelBot, human = g_DuelHuman
	if (!bot)
		return
	new k = who == bot ? 0 : 1
	g_DuelScore[k]++
	new f = g_DuelNFans ? g_DuelFans[random(g_DuelNFans)] : 0
	new nb[32]
	short_name(bot, nb, charsmax(nb))
	if (f && is_user_connected(f))
		queue(f, human, fmt("%s %d - %d %s", nb, g_DuelScore[0], g_DuelScore[1], g_DuelScore[1] > g_DuelScore[0] ? "u lead" : "lol"), 1, false,
			0.3, "", true, true)
	if (g_DuelScore[k] < 3)
		return
	new loser = who == bot ? human : bot
	if (is_user_alive(loser) && is_user_bot(loser))
	{
		server_cmd("ls_bot %d stunt_stop", loser)
		server_cmd("ls_bot %d crouch 3", loser)
		queue(loser, human, "ded", 1, false, 0.6, "", true, true)
	}
	else if (is_user_alive(bot))
		server_cmd("ls_bot %d crouch 3 0.25", bot)
	duel_end(who)
}

// The brain's events, each new one once: ls_bot_ev = "<serial> <what> ..."
public task_events()
{
	new ev[96], serial[12], what[16], rest[80]
	get_cvar_string("ls_bot_ev", ev, charsmax(ev))
	if (!ev[0])
		return
	strtok2(ev, serial, charsmax(serial), rest, charsmax(rest), ' ', TRIM_FULL)
	new n = str_to_num(serial)
	if (n == g_EvSerial)
		return
	// (the first one seen at map start is old news)
	new bool:first = g_EvSerial < 0
	g_EvSerial = n
	if (first)
		return
	strtok2(rest, what, charsmax(what), rest, charsmax(rest), ' ', TRIM_FULL)
	new a[8], b[8], c[16]
	strtok2(rest, a, charsmax(a), rest, charsmax(rest), ' ', TRIM_FULL)
	strtok2(rest, b, charsmax(b), c, charsmax(c), ' ', TRIM_FULL)
	new x = str_to_num(a), y = str_to_num(b)
	if (equal(what, "found"))
	{
		// (only the real hiders: it fires for anyone the seeker sees)
		if (x == g_Seeker && y >= 1 && y <= MaxClients && is_user_connected(y) && g_ReqAct[y] == I_HIDESEEK)
		{
			answer_soon(y, "r_seek_found", x, g_SeekTeam, 0.2)
			if (is_user_alive(y) && g_Fork)
				server_cmd("ls_bot %d stunt_stop", y)
			req_clear(y)
		}
	}
	else if (equal(what, "race"))
	{
		if (x == g_RaceBot && g_RaceBot)
		{
			remove_task(TASK_RACE)
			new human = g_RaceHuman
			g_RaceBot = g_RaceHuman = 0
			answer_soon(x, "r_race_won", human, true, 0.3)
			if (g_ReqAct[x] == I_RACE)
				req_clear(x)
		}
	}
	else if (equal(what, "duelhit"))
	{
		// (a real hit hurts: the fight ends with a death; a teammate's with ff off is scored here)
		if (x == g_DuelBot && y == g_DuelHuman && !str_to_num(c))
			duel_hit(x)
	}
	else if (equal(what, "end"))
	{
		new w[16]
		copy(w, charsmax(w), b)
		if (x >= 1 && x <= MaxClients)
		{
			if (equal(w, "duel") && x == g_DuelBot)
				duel_end(0)
			else if (equal(w, "boost") && g_ReqAct[x] == I_BOOST)
				req_clear(x)
		}
	}
}

// The duel's over: the winner (0: nobody) says so, or a fan does
duel_end(winner)
{
	remove_task(TASK_DUEL)
	new bot = g_DuelBot, human = g_DuelHuman
	g_DuelBot = g_DuelHuman = 0
	if (!bot)
		return
	if (is_user_connected(bot) && g_ReqAct[bot] == I_DUEL)
	{
		if (is_user_alive(bot) && g_Fork)
		{
			server_cmd("ls_bot %d knifeonly 0", bot)
			server_cmd("ls_bot %d stunt_stop", bot)
		}
		req_clear(bot)
	}
	for (new i = 0; i < g_DuelNFans; i++)
		if (is_user_alive(g_DuelFans[i]) && brain_cvar("bot_ls_duel"))
			server_cmd("ls_bot %d stunt_stop", g_DuelFans[i])
	if (winner == bot && is_user_connected(bot))
		answer_soon(bot, "r_duel_won", human, false, 0.6)
	else if (winner == human && g_DuelNFans)
	{
		new f = g_DuelFans[random(g_DuelNFans)]
		if (is_user_connected(f))
			answer_soon(f, "r_duel_human_won", human, false, 0.8)
	}
	g_DuelNFans = 0
}

// "pistols only next round", "1v1 me on the awp", "knives only": the ones that agree keep to
// it for that round (the brain's weaponlock, else what can be done: no rifles bought and the
// one it has dropped, the knife out, the gun picked if it has it)
Float:rule_heard(id, to, rule, bool:team, Float:extra)
{
	if (teams_off() && !to)
		return -1.0
	new low[192]
	copy(low, charsmax(low), g_HeardMsg)
	new bool:next = word_in(low, "next round") || word_in(low, "next")
	new bool:one = rule == RULE_AWP && (word_in(low, "1v1") || word_in(low, "me"))
	new list[32]
	new n = team_poll(id, to, I_RULE, list, one ? 1 : 16, team, extra, !one && !to)
	for (new i = 0; i < n; i++)
	{
		g_Rule[list[i]] = rule
		g_RuleRound[list[i]] = next ? g_Round + 1 : g_Round
		if (!next)
			rule_apply(list[i])
	}
	return n ? 2.0 : 1.5
}

// The rule it agreed to, now (and at the start of the round it was for)
rule_apply(bot)
{
	if (!is_user_alive(bot) || g_RuleRound[bot] != g_Round || !g_Rule[bot])
		return
	static const WEAPON[][] = { "", "weapon_usp", "weapon_awp", "weapon_deagle", "weapon_knife", "weapon_scout", "weapon_m3" }
	static const LOCK[][] = { "", "pistol", "awp", "deagle", "knife", "scout", "shotgun" }
	new rule = g_Rule[bot]
	new secs = max(10, floatround(get_cvar_float("mp_roundtime") * 60.0 + get_cvar_float("mp_freezetime")))
	if (brain_cvar("bot_ls_weaponlock"))
	{
		// (no time: the round)
		server_cmd("ls_bot %d weaponlock %s", bot, LOCK[rule])
		return
	}
	switch (rule)
	{
		case RULE_PISTOL:
		{
			server_cmd("ls_bot %d buyplan 1", bot)
			if (primary_csw(bot))
			{
				engclient_cmd(bot, "drop")
			}
		}
		case RULE_KNIFE: server_cmd("ls_bot %d knifeonly %d", bot, secs)
		default:
		{
			new name[16]
			copy(name, charsmax(name), WEAPON[rule])
			engclient_cmd(bot, name)
		}
	}
}

// Freeze time / the round going live: the rules agreed for this round
rules_round()
{
	for (new b = 1; b <= MaxClients; b++)
		if (is_user_alive(b) && is_user_bot(b) && g_Rule[b] && g_RuleRound[b] == g_Round)
			rule_apply(b)
}

// "lets play hide and seek" (", raj seeks"): the ones that play hide (the brain's hide spots,
// else somewhere off on their own, crouched); the seeker (the bot named, else the person) - a
// bot counts down in chat, then looks (the brain's search, else round the hiders' spots). One
// found says so; over when all are found, the time's up, or the round ends
Float:hideseek_heard(id, to, bool:team, Float:extra)
{
	if (g_Seeker || !puppets_ok() || teams_off())
		return g_Seeker ? 1.0 : -1.0
	new seeker = to && is_user_alive(to) ? to : id
	new list[32]
	new n = team_poll(id, 0, I_HIDESEEK, list, 10, team, extra, true, seeker)
	if (!n)
		return 1.5
	g_Seeker = seeker
	g_SeekBy = id
	g_SeekTeam = team
	new Float:now = get_gametime()
	g_SeekUntil = g_LineSecs != 0.0 ? order_until(g_LineSecs, now) : order_until(ORDER_ROUND, now)
	g_SeekGoAt = now + 12.0
	g_SeekSent = false
	for (new i = 0; i < n; i++)
	{
		new b = list[i]
		req_set(b, id, I_HIDESEEK, 0, "", team, false, false, 1)
		if (brain_cvar("bot_ls_hidespot"))
			server_cmd("ls_bot %d hide 120 1500", b)
		else
		{
			new Float:p[3]
			if (spot_off(b, random_float(700.0, 1200.0), p))
				server_cmd("ls_bot %d goto %.0f %.0f %.0f 0 30 bc", b, p[0], p[1], p[2])
		}
	}
	// a bot seeker counts ("10.. 9.."), frozen meanwhile
	if (is_user_bot(seeker))
	{
		req_set(seeker, id, I_HIDESEEK, 1, "", team, false, false, 1)
		server_cmd("ls_bot %d freeze 11", seeker)
		for (new c = 10; c >= 1; c -= (c > 4 ? 3 : 1))
			queue(seeker, id, fmt("%d..", c), 1, team, float(10 - c) + 0.5, "", true, true)
		queue(seeker, id, "ready or not here i come", 1, team, 11.0, "", true, true)
	}
	remove_task(TASK_SEEK)
	set_task(0.5, "task_seek", TASK_SEEK, _, _, "b")
	return 2.0
}

public task_seek()
{
	new seeker = g_Seeker
	new Float:now = get_gametime()
	new left
	for (new b = 1; b <= MaxClients; b++)
		if (is_user_alive(b) && g_ReqAct[b] == I_HIDESEEK && b != seeker)
			left++
	if (!seeker || !is_user_alive(seeker) || now > g_SeekUntil || g_RoundOver || !left)
	{
		remove_task(TASK_SEEK)
		if (seeker && is_user_connected(seeker) && is_user_bot(seeker))
		{
			answer_soon(seeker, left ? "r_seek_giveup" : "r_seek_done", g_SeekBy, g_SeekTeam, 0.3)
			if (is_user_alive(seeker) && g_Fork)
				server_cmd("ls_bot %d stunt_stop", seeker)
			req_clear(seeker)
		}
		for (new b = 1; b <= MaxClients; b++)
			if (is_user_connected(b) && g_ReqAct[b] == I_HIDESEEK)
			{
				if (is_user_alive(b) && g_Fork)
					server_cmd("ls_bot %d release bc", b)
				req_clear(b)
			}
		g_Seeker = 0
		return
	}
	if (now < g_SeekGoAt)
		return
	// found: the seeker close by
	new Float:so[3]
	pev(seeker, pev_origin, so)
	new nearest, Float:nd = 99999.0
	for (new b = 1; b <= MaxClients; b++)
	{
		if (b == seeker || !is_user_alive(b) || g_ReqAct[b] != I_HIDESEEK)
			continue
		new Float:d = entity_dist(b, seeker)
		if (d < 150.0)
		{
			answer_soon(b, "r_seek_found", seeker, g_SeekTeam, 0.2)
			if (g_Fork)
				server_cmd("ls_bot %d release bc", b)
			req_clear(b)
			continue
		}
		if (d < nd)
		{
			nd = d
			nearest = b
		}
	}
	// a bot seeker looks (the brain's search, else to the nearest one's spot, every few seconds)
	if (is_user_bot(seeker) && random_num(1, 100) <= 12)
	{
		if (brain_cvar("bot_ls_seek"))
		{
			if (!g_SeekSent)
			{
				g_SeekSent = true
				server_cmd("ls_bot %d seek %d 4000", seeker, clamp(floatround(g_SeekUntil - now), 10, 300))
			}
		}
		else if (nearest)
		{
			new Float:o[3]
			pev(nearest, pev_origin, o)
			server_cmd("ls_bot %d goto %.0f %.0f %.0f 0 0 bc", seeker, o[0] + random_float(-150.0, 150.0), o[1] + random_float(-150.0, 150.0), o[2])
		}
	}
}

// "bow to the mvp": the round's best (most kills), else whoever asked; a nod down and a crouch
bow_go(bot, human)
{
	new mvp = human, most
	for (new i = 1; i <= MaxClients; i++)
		if (i != bot && is_user_connected(i) && g_RoundKills[i] > most)
		{
			most = g_RoundKills[i]
			mvp = i
		}
	new Float:at[3]
	if (!eye_of(mvp, at))
		return
	if (brain_cvar("bot_ls_face"))
		server_cmd("ls_bot %d face %d 2.5", bot, mvp)
	server_cmd("ls_bot %d nod %.0f %.0f %.0f 2.5 0.6", bot, at[0], at[1], at[2])
	server_cmd("ls_bot %d crouch 2", bot)
}

// "throw your guns on the floor, party": over to them, the gun dropped on the pile, then a walk
// over it (whatever it touches it picks up)
pile_go(bot, human)
{
	new Float:c[3], Float:p[3], Float:out[3]
	pev(human, pev_origin, c)
	p[0] = c[0] + random_float(-50.0, 50.0)
	p[1] = c[1] + random_float(-50.0, 50.0)
	p[2] = c[2] + 16.0
	if (!walkable_near(p, c, out))
		out = c
	g_ReqTo[bot] = out
	server_cmd("ls_bot %d goto %.0f %.0f %.0f 0 6 bc", bot, out[0], out[1], out[2])
	g_FollowLeft[bot] = 30
	remove_task(TASK_PILE + bot)
	set_task(0.5, "task_pile", TASK_PILE + bot, _, _, "b")
}

public task_pile(tid)
{
	new bot = tid - TASK_PILE
	if (!is_user_alive(bot) || g_ReqAct[bot] != I_GUNPILE || --g_FollowLeft[bot] < 0)
	{
		remove_task(tid)
		return
	}
	new Float:me[3]
	pev(bot, pev_origin, me)
	if (get_distance_f(me, g_ReqTo[bot]) > 90.0)
		return
	remove_task(tid)
	if (primary_csw(bot))
		engclient_cmd(bot, "drop")
	set_task(random_float(3.5, 5.0), "task_pile_pick", TASK_PILE + bot)
}

public task_pile_pick(tid)
{
	new bot = tid - TASK_PILE
	if (!is_user_alive(bot) || g_ReqAct[bot] != I_GUNPILE)
		return
	new Float:p[3]
	p = g_ReqTo[bot]
	server_cmd("ls_bot %d goto %.0f %.0f %.0f 1 2 bc", bot, p[0] + random_float(-60.0, 60.0), p[1] + random_float(-60.0, 60.0), p[2])
	set_task(4.0, "task_pile_done", TASK_PILE + bot)
}

public task_pile_done(tid)
{
	new bot = tid - TASK_PILE
	if (is_user_connected(bot) && g_ReqAct[bot] == I_GUNPILE)
	{
		answer_soon(bot, "r_pile_got", g_ReqFor[bot], true, 0.3)
		req_clear(bot)
	}
}

// "teach me a spot": one from spots.ini for this map (a place and what to do there): it walks
// them over and says how; "dont know any here" when the map has none
teach_go(bot, human)
{
	new map[32], path[160], line[256], want[40], n, pick
	get_mapname(map, charsmax(map))
	strtolower(map)
	get_configsdir(path, charsmax(path))
	add(path, charsmax(path), "/gamemodes/spots.ini")
	formatex(want, charsmax(want), "[%s]", map)
	new f = fopen(path, "rt"), bool:in
	static places[12][32], texts[12][2][96]
	if (f)
	{
		while (!feof(f) && n < sizeof places)
		{
			fgets(f, line, charsmax(line))
			trim(line)
			if (!line[0] || line[0] == ';')
				continue
			if (line[0] == '[')
			{
				in = bool:equali(line, want)
				continue
			}
			if (!in)
				continue
			new a[32], b[96], c[96], rest[256]
			strtok2(line, a, charsmax(a), rest, charsmax(rest), '|', TRIM_FULL)
			strtok2(rest, b, charsmax(b), c, charsmax(c), '|', TRIM_FULL)
			copy(places[n], 31, a)
			copy(texts[n][0], 95, b)
			copy(texts[n][1], 95, c)
			n++
		}
		fclose(f)
	}
	new label[32]
	for (new tries = 0; tries < n; tries++)
	{
		pick = random(n)
		if (req_target(human, SPOT_PLACE, places[pick], g_ReqTo[bot], label, charsmax(label)))
		{
			copy(g_TeachLines[bot][0], 95, texts[pick][0])
			copy(g_TeachLines[bot][1], 95, texts[pick][1])
			server_cmd("ls_bot %d goto %.0f %.0f %.0f 1 25 bc", bot, g_ReqTo[bot][0], g_ReqTo[bot][1], g_ReqTo[bot][2])
			answer_soon(bot, "r_teach_go", human, true, 0.3)
			g_FollowLeft[bot] = 120
			remove_task(TASK_TEACH + bot)
			set_task(0.5, "task_teach", TASK_TEACH + bot, _, _, "b")
			return
		}
	}
	answer_soon(bot, "r_teach_none", human, true, 0.3)
	req_clear(bot)
}

public task_teach(tid)
{
	new bot = tid - TASK_TEACH, human = g_ReqFor[bot]
	if (!is_user_alive(bot) || g_ReqAct[bot] != I_TEACH || --g_FollowLeft[bot] < 0)
	{
		remove_task(tid)
		return
	}
	new Float:me[3]
	pev(bot, pev_origin, me)
	if (get_distance_f(me, g_ReqTo[bot]) > 130.0)
		return
	remove_task(tid)
	queue(bot, human, g_TeachLines[bot][0], 1, true, 0.5 + typing_time(g_TeachLines[bot][0], 1.0, 3.0), "", true, true)
	if (g_TeachLines[bot][1][0])
		queue(bot, human, g_TeachLines[bot][1], 1, true, 4.0 + typing_time(g_TeachLines[bot][1], 1.0, 3.0), "", true, true)
	req_clear(bot)
}

// "race me to b": the bot sprints there (the brain's sprint, else a run); first within reach
// wins, and the loser gets it in chat
Float:race_heard(id, to, arg, const place[], bool:team, Float:extra)
{
	if (g_RaceBot || !alive_asker(id) || !puppets_ok())
		return g_RaceBot ? 1.0 : -1.0
	new Float:at[3], label[32]
	if (!arg || !req_target(id, arg, place, at, label, charsmax(label)))
	{
		new b = to ? to : nearest_mate(id, "", 0)
		if (b)
			answer_soon(b, "r_req_where", id, team, extra)
		return 1.5
	}
	new list[2]
	if (!team_poll(id, to, I_RACE, list, 1, team, extra, false))
		return 1.5
	new bot = list[0]
	g_RaceBot = bot
	g_RaceHuman = id
	g_RaceTo = at
	g_RaceUntil = get_gametime() + 60.0
	req_set(bot, id, I_RACE, 0, "", team, false, false, 1)
	if (brain_cvar("bot_ls_sprint"))
		server_cmd("ls_bot %d sprint %.0f %.0f %.0f", bot, at[0], at[1], at[2])
	else
		server_cmd("ls_bot %d goto %.0f %.0f %.0f 0 5 bc", bot, at[0], at[1], at[2])
	remove_task(TASK_RACE)
	set_task(0.3, "task_race", TASK_RACE, _, _, "b")
	return 2.0
}

public task_race()
{
	new bot = g_RaceBot, human = g_RaceHuman
	new Float:b[3], Float:h[3]
	new bool:gone = !bot || !is_user_alive(bot) || !is_user_alive(human) || get_gametime() > g_RaceUntil || g_ReqAct[bot] != I_RACE
	if (!gone)
	{
		pev(bot, pev_origin, b)
		pev(human, pev_origin, h)
	}
	new winner = gone ? 0 : get_distance_f(b, g_RaceTo) < 150.0 ? bot : get_distance_f(h, g_RaceTo) < 150.0 ? human : -1
	if (winner < 0)
		return
	remove_task(TASK_RACE)
	g_RaceBot = g_RaceHuman = 0
	if (bot && is_user_connected(bot))
	{
		if (winner)
			answer_soon(bot, winner == bot ? "r_race_won" : "r_race_lost", human, true, 0.3)
		if (g_ReqAct[bot] == I_RACE)
			req_clear(bot)
		if (is_user_alive(bot) && g_Fork)
			server_cmd("ls_bot %d stunt_stop", bot)
	}
}

// "circle around me": over to the person, then a lap or two round them (a run of short gotos
// on a circle; it stops for a fight, or when they're gone)

circle_start(bot)
{
	new human = g_ReqFor[bot]
	if (!g_Fork || human < 1 || human > MaxClients || !is_user_alive(human))
		return
	new Float:me[3], Float:them[3]
	pev(bot, pev_origin, me)
	pev(human, pev_origin, them)
	g_CircleAng[bot] = floatatan2(me[1] - them[1], me[0] - them[0], radian)
	g_CircleTurn[bot] = random_num(0, 1) ? 0.6 : -0.6
	// (a group: spread round the person in a ring, all going the same way)
	new slot = g_ReqArg[bot]
	if (slot >= 1)
	{
		if (slot == 1)
			g_CircleDir = random_num(0, 1) ? 1 : -1
		new Float:ang[3]
		pev(human, pev_v_angle, ang)
		g_CircleAng[bot] = ang[1] * 0.0174533 + float(slot - 1) * 1.05
		g_CircleTurn[bot] = 0.6 * float(g_CircleDir)
		g_CircleRadius[bot] = slot > 6 ? 190.0 : 130.0
	}
	else
		g_CircleRadius[bot] = 130.0
	g_CircleStep[bot] = 0
	g_CircleTicks[bot] = 0
	remove_task(TASK_CIRCLE + bot)
	set_task(0.4, "task_circle", TASK_CIRCLE + bot, _, _, "b")
}

public task_circle(tid)
{
	new bot = tid - TASK_CIRCLE, human = g_ReqFor[bot]
	// (a lap is about ten steps: one and a half to two)
	if (!is_user_alive(bot) || g_ReqAct[bot] != I_CIRCLE || human < 1 || human > MaxClients || !is_user_alive(human)
		|| fighting(bot) || ++g_CircleTicks[bot] > 45 || g_CircleStep[bot] >= 18)
	{
		// (a time on it: round and round till then)
		if (g_ReqUntil[bot] > get_gametime() && is_user_alive(bot) && g_ReqAct[bot] == I_CIRCLE && human >= 1 && human <= MaxClients
			&& is_user_alive(human) && !fighting(bot))
		{
			g_CircleTicks[bot] = 0
			g_CircleStep[bot] = 1
			return
		}
		remove_task(tid)
		if (is_user_alive(bot) && g_Fork)
			server_cmd("ls_bot %d release bc", bot)
		if (g_ReqAct[bot] == I_CIRCLE)
			req_clear(bot)
		return
	}
	new Float:me[3], Float:them[3], Float:p[3], Float:out[3]
	pev(bot, pev_origin, me)
	pev(human, pev_origin, them)
	// still on its way over
	if (get_distance_f(me, them) > 300.0 && !g_CircleStep[bot])
	{
		server_cmd("ls_bot %d goto %.0f %.0f %.0f 0 0 bc", bot, them[0], them[1], them[2])
		g_CircleAng[bot] = floatatan2(me[1] - them[1], me[0] - them[0], radian)
		return
	}
	g_CircleStep[bot]++
	g_CircleAng[bot] += g_CircleTurn[bot]
	p[0] = them[0] + floatcos(g_CircleAng[bot], radian) * g_CircleRadius[bot]
	p[1] = them[1] + floatsin(g_CircleAng[bot], radian) * g_CircleRadius[bot]
	p[2] = them[2] + 16.0
	if (!walkable_near(p, them, out))
		out = them
	server_cmd("ls_bot %d goto %.0f %.0f %.0f 0 0 bc", bot, out[0], out[1], out[2])
}

// How far it still is from where it was asked to go (or from the person it's to follow)
Float:req_dist(bot)
{
	new Float:me[3], Float:to[3]
	pev(bot, pev_origin, me)
	if (g_ReqAct[bot] == I_FOLLOW)
	{
		new h = g_ReqFor[bot]
		if (h < 1 || h > MaxClients || !is_user_alive(h))
			return 0.0
		pev(h, pev_origin, to)
		return get_distance_f(me, to)
	}
	return get_distance_f(me, g_ReqTo[bot])
}

// One go at it: if the game's bot would take it now, it's told, and watched to see it did
req_attempt(bot)
{
	new it = g_ReqAct[bot], human = g_ReqFor[bot]
	if (!it || human < 1 || human > MaxClients || !is_user_connected(human) || get_user_userid(human) != g_ReqForUser[bot] || g_ReqRound[bot] != g_Round)
	{
		req_clear(bot)
		return
	}
	if (it == I_PLANT && g_ReqArg[bot] == SPOT_HUMAN && is_user_alive(human))
		pev(human, pev_origin, g_ReqTo[bot])
	// coming to them: where they are now
	if (it == I_COME && !req_target(human, SPOT_HUMAN, "", g_ReqTo[bot], g_CtxSite, charsmax(g_CtxSite)))
	{
		req_clear(bot)
		return
	}
	if (!req_ready(bot, it))
	{
		req_took(bot, false)
		return
	}
	req_do(bot, human, it, g_ReqArg[bot])
	// a spray says so itself; the rest are watched for a moment
	if (it == I_SPRAY)
	{
		req_took(bot, true)
		return
	}
	g_CheckStart[bot] = get_gametime()
	g_CheckDist[bot] = req_dist(bot)
	remove_task(TASK_REQCHECK + bot)
	set_task(0.2, "task_req_check", TASK_REQCHECK + bot, _, _, "b")
}

// Did it take? A jump leaves the ground, a crouch ducks, a hold stands still, going somewhere
// gets closer (or is there already)
public task_req_check(tid)
{
	new bot = tid - TASK_REQCHECK
	new it = g_ReqAct[bot]
	if (!it || !is_user_alive(bot))
	{
		remove_task(tid)
		return
	}
	new flags = pev(bot, pev_flags)
	new Float:v[3]
	pev(bot, pev_velocity, v)
	new bool:seen
	switch (it)
	{
		case I_JUMP: seen = !(flags & FL_ONGROUND)
		case I_CROUCH: seen = (flags & FL_DUCKING) != 0
		// the game's bot marks an order it took (fuser4: when)
		case I_HOLD, I_GOTO, I_COME, I_FOLLOW, I_PLANT, I_GIVEBOMB:
		{
			new Float:took
			pev(bot, pev_fuser4, took)
			seen = took >= g_CheckStart[bot] - 0.05 || (it == I_HOLD && (user_has_weapon(bot, CSW_C4) || g_BombPlanted))
		}
		default: seen = true
	}
	if (seen)
	{
		remove_task(tid)
		req_took(bot, true)
	}
	else if (get_gametime() - g_CheckStart[bot] >= 1.6)
	{
		remove_task(tid)
		req_took(bot, false)
	}
}

// Every living bot on the team has under $2000
bool:team_broke(t)
{
	new n
	for (new i = 1; i <= MaxClients; i++)
		if (is_user_alive(i) && is_user_bot(i) && get_user_team(i) == t)
		{
			if (cs_get_user_money(i) >= 2000)
				return false
			n++
		}
	return n > 0
}

// A spot 150 to 250 units off `at` that a player can stand on (else `at` itself)
spread_spot(const Float:at[3], Float:out[3])
{
	new Float:a = random_float(0.0, 6.283), Float:r = random_float(150.0, 250.0), Float:p[3]
	p[0] = at[0] + floatcos(a) * r
	p[1] = at[1] + floatsin(a) * r
	p[2] = at[2] + 32.0
	if (!walkable_near(p, at, out))
		out = at
}

// A quick look at whoever asked (close by, or in view), as it says ok
look_at_asker(bot, human)
{
	if (!is_user_alive(bot) || !is_user_alive(human) || !g_Fork)
		return
	new Float:me[3], Float:them[3], Float:ofs[3]
	pev(bot, pev_origin, me)
	pev(bot, pev_view_ofs, ofs)
	for (new i = 0; i < 3; i++)
		me[i] += ofs[i]
	pev(human, pev_origin, them)
	pev(human, pev_view_ofs, ofs)
	for (new i = 0; i < 3; i++)
		them[i] += ofs[i]
	new bool:near = get_distance_f(me, them) < 600.0
	if (!near)
	{
		new tr = create_tr2(), Float:f
		engfunc(EngFunc_TraceLine, me, them, IGNORE_MONSTERS, bot, tr)
		get_tr2(tr, TR_flFraction, f)
		free_tr2(tr)
		if (f < 1.0)
			return
	}
	server_cmd("ls_bot %d look %.0f %.0f %.0f %.1f", bot, them[0], them[1], them[2], random_float(0.4, 0.8))
}

// It took or it didn't: "omw" (the first time; "ok now" after a "1 sec"), or "1 sec" and
// another go in a moment, or after that "cant rn" and it's forgotten
req_took(bot, bool:ok)
{
	new human = g_ReqFor[bot], it = g_ReqAct[bot]
	new bool:team = !teams_off()
	if (ok)
	{
		if (g_ReqSayYes[bot] && is_user_connected(human))
		{
			look_at_asker(bot, human)
			new sec[24]
			if (!g_ReqFirst[bot])
				copy(sec, charsmax(sec), "r_req_ok")
			// "go hostages": a CT goes to get them, a T guards them
			else if (it == I_GOTO && g_ReqArg[bot] == SPOT_HOST)
				copy(sec, charsmax(sec), get_user_team(bot) == 2 ? "r_req_host_ct" : "r_req_host_t")
			else if (it == I_GOTO && g_ReqFakeTo[bot])
				copy(sec, charsmax(sec), "r_req_fake")
			else if (it == I_GOTO && g_ReqArg[bot] == SPOT_FLANK)
				copy(sec, charsmax(sec), "r_req_flank")
			else if (it == I_GOTO && g_ReqArg[bot] == SPOT_BACK)
				copy(sec, charsmax(sec), "r_req_back")
			else if (it == I_GOTO && g_ReqArg[bot] == SPOT_BOMB)
				copy(sec, charsmax(sec), "r_req_defuse")
			// (the bomb: on its way; "here" is for when it's dropped)
			else if (it == I_GIVEBOMB)
				copy(sec, charsmax(sec), "r_req_come")
			else
				req_section(it, sec, charsmax(sec))
			answer_soon(bot, sec, human, team, g_ReqSayDelay[bot])
		}
		g_ReqSayYes[bot] = g_ReqSayFail[bot] = false
		g_CtxSite[0] = 0
		g_FtAgain[bot] = false
		watch_start(bot)
		if (get_pcvar_num(g_pAskTest) >= 2)
			server_print("[bc] check bot=%d act=%d took=yes", bot, it)
		return
	}
	if (g_ReqTries[bot] > 0)
	{
		g_ReqTries[bot]--
		if (g_ReqFirst[bot] && g_ReqSayFail[bot] && is_user_connected(human))
			answer_soon(bot, "r_req_later", human, team, 0.0)
		g_ReqFirst[bot] = false
		remove_task(TASK_REQ + bot)
		set_task(random_float(2.5, 4.0), "task_req_retry", TASK_REQ + bot)
		return
	}
	if (g_ReqSayFail[bot] && is_user_connected(human))
		answer_soon(bot, user_has_weapon(bot, CSW_C4) && it != I_PLANT && it != I_GIVEBOMB && !carrier_follows(it) ? "r_req_bomb" : "r_req_cant", human, team, 0.0)
	// (and so it really doesn't: nothing half-taken stays)
	if (is_user_alive(bot) && g_Fork)
		server_cmd("ls_bot %d release bc", bot)
	if (get_pcvar_num(g_pAskTest) >= 2)
		server_print("[bc] check bot=%d act=%d took=no", bot, it)
	req_clear(bot)
}

// ---- seeing an order through: a bot that took a go, a come, a follow or a hold and isn't getting
// anywhere with it tries once more, then says so and lets it go. A fight or danger isn't being stuck

enum { FT_GOING, FT_THERE, FT_STUCK }

// dist: how far it has to go; idle: secs since it last got anywhere; nocloser: since it last got
// closer; over: the brain has let the order go
watch_verdict(Float:dist, Float:idle, Float:nocloser, bool:over)
{
	if (dist <= (over ? 600.0 : 350.0))
		return FT_THERE
	return (over || idle >= 8.0 || nocloser >= 25.0) ? FT_STUCK : FT_GOING
}

watch_start(bot)
{
	new it = g_ReqAct[bot]
	// (a team push is the brain's own; a fake turns round half way)
	g_FtOn[bot] = (it == I_GOTO || it == I_COME || it == I_FOLLOW || it == I_HOLD) && !g_ReqPush[bot] && !g_ReqFakeTo[bot]
	if (!g_FtOn[bot])
		return
	g_FtThere[bot] = false
	g_FtBest[bot] = req_dist(bot)
	g_FtBestAt[bot] = g_FtMovedAt[bot] = get_gametime()
	pev(bot, pev_origin, g_FtPos[bot])
}

// Kept up: a follower that stopped or got left behind, a hold or a held spot it drifted off. True:
// nothing more to look at (not there yet on a go: the usual stuck check)
bool:watch_keep(b, it, human, const Float:o[3], Float:now, bool:over)
{
	new bool:calm = !in_combat(b)
	if (it == I_FOLLOW)
	{
		if (human < 1 || human > MaxClients || !is_user_alive(human))
		{
			req_clear(b)
			return true
		}
		new Float:d = req_dist(b)
		if (get_distance_f(o, g_FtPos[b]) > 80.0)
		{
			g_FtPos[b] = o
			g_FtMovedAt[b] = now
		}
		if (now >= g_FtNudge[b] && (over || d > 1300.0 || (d > 500.0 && now - g_FtMovedAt[b] >= 3.0)))
		{
			g_FtNudge[b] = now + 4.0
			req_do(b, human, it, g_ReqArg[b])
		}
		return true
	}
	if (it == I_HOLD)
	{
		new Float:d = get_distance_f(o, g_FtPos[b]), Float:vel[3]
		pev(b, pev_velocity, vel)
		if (!calm || now < g_FtNudge[b] || (d < 450.0 && vel[0] * vel[0] + vel[1] * vel[1] < 900.0))
			return true
		g_FtNudge[b] = now + 5.0
		if (d >= 450.0)
			server_cmd("ls_bot %d goto %.0f %.0f %.0f 0 30 bc%s", b, g_FtPos[b][0], g_FtPos[b][1], g_FtPos[b][2], long_arg(b))
		else if (d < 150.0)
			server_cmd("ls_bot %d hold 30 bc%s", b, long_arg(b))
		return true
	}
	new Float:d = req_dist(b)
	if (d <= 350.0)
		g_FtThere[b] = true
	if (!g_FtThere[b])
		return false
	if (d > 700.0 && now >= g_FtNudge[b])
	{
		g_FtNudge[b] = now + 6.0
		req_do(b, human, it, g_ReqArg[b])
	}
	return true
}

public task_order_watch()
{
	new Float:now = get_gametime()
	for (new b = 1; b <= MaxClients; b++)
	{
		casual_tick(b, now)
		if (g_NadeWant[b] || g_NadeFor[b])
		{
			if (is_user_connected(b) && is_user_bot(b))
				nade_tick(b, now)
			else
				g_NadeWant[b] = g_NadeFor[b] = 0
		}
		later_tick(b, now)
		if (g_CrazyState[b])
			crazy_tick(b, now)
		if (!g_FtOn[b])
			continue
		new it = g_ReqAct[b], human = g_ReqFor[b]
		// (over some other way: it died, the round or the bomb moved on, another order)
		if (!it || !is_user_alive(b) || g_RoundOver || g_ReqRound[b] != g_Round || (g_BombPlanted && g_ReqArg[b] != SPOT_BOMB && !planted_ok(b))
			|| (user_has_weapon(b, CSW_C4) && !carrier_follows(it)) || (human < 1 || human > MaxClients || !is_user_connected(human) || get_user_userid(human) != g_ReqForUser[b]))
		{
			g_FtOn[b] = false
			continue
		}
		new Float:o[3]
		pev(b, pev_origin, o)
		new bool:fight = order_lasts(b) ? (bot_target(b) != 0 || now - g_FightAt[b] < 2.0) : fighting(b)
		if (fight || g_Freeze || pev(b, pev_movetype) == MOVETYPE_FLY)
		{
			g_FtBestAt[b] = g_FtMovedAt[b] = now
			if (it != I_HOLD)
				g_FtPos[b] = o
			continue
		}
		new Float:took, Float:v[3]
		pev(b, pev_fuser4, took)
		pev(b, pev_vuser1, v)
		new bool:over = took > 0.0 && now - took > 2.0 && v[0] <= now
		new verdict
		// an order that lasts (on Always the whole round): put back on it whenever it has let go
		if (order_lasts(b) && it != I_COME)
		{
			if (watch_keep(b, it, human, o, now, over))
				continue
		}
		if (it == I_HOLD)
		{
			if (g_ReqHoldEnd[b] > 0.0 && now > g_ReqHoldEnd[b])
			{
				g_FtOn[b] = false
				continue
			}
			// (wandered off: once more, then it's left at that)
			verdict = get_distance_f(o, g_FtPos[b]) > 350.0 ? FT_STUCK : FT_GOING
			if (verdict == FT_STUCK && g_FtAgain[b])
			{
				g_FtOn[b] = false
				continue
			}
		}
		else
		{
			if (it == I_FOLLOW && (over || human < 1 || human > MaxClients || !is_user_alive(human)))
			{
				// (a follow runs out, or they died: that's the end of it)
				req_clear(b)
				continue
			}
			new Float:d = req_dist(b)
			if (d < g_FtBest[b] - 100.0)
			{
				g_FtBest[b] = d
				g_FtBestAt[b] = now
			}
			if (get_distance_f(o, g_FtPos[b]) > 120.0)
			{
				g_FtPos[b] = o
				g_FtMovedAt[b] = now
			}
			// (following someone who's walking away gets no closer: only standing still counts)
			verdict = watch_verdict(d, now - g_FtMovedAt[b], it == I_FOLLOW ? 0.0 : now - g_FtBestAt[b], over)
			if (verdict == FT_THERE)
			{
				if (it == I_FOLLOW)
				{
					g_FtBestAt[b] = g_FtMovedAt[b] = now
					g_FtAgain[b] = false
				}
				else
					g_FtOn[b] = false
				continue
			}
		}
		if (verdict != FT_STUCK)
			continue
		new bool:there = human >= 1 && human <= MaxClients && is_user_connected(human) && get_user_userid(human) == g_ReqForUser[b]
		if (!g_FtAgain[b] && there)
		{
			g_FtAgain[b] = true
			if (get_pcvar_num(g_pAskTest) >= 2)
				server_print("[bc] watch bot=%d act=%d again", b, it)
			new site[16]
			if (it == I_COME)
				req_target(human, SPOT_HUMAN, "", g_ReqTo[b], site, charsmax(site))
			if (req_ready(b, it))
				req_do(b, human, it, g_ReqArg[b])
			watch_start(b)
			continue
		}
		if (get_pcvar_num(g_pAskTest) >= 2)
			server_print("[bc] watch bot=%d act=%d stuck", b, it)
		// (one says so, not five at once)
		if (there && get_pcvar_num(g_pLevel) && get_pcvar_num(g_pHumans) && now - g_FtSaid > 8.0)
		{
			g_FtSaid = now
			answer_soon(b, "r_req_stuck", human, !teams_off(), 0.0)
		}
		if (g_Fork)
			server_cmd("ls_bot %d release bc", b)
		req_clear(b)
	}
}

public task_req_retry(tid)
{
	req_attempt(tid - TASK_REQ)
}

// Asked in freeze time to go somewhere: once the round starts (it buys first)
public task_req_live(tid)
{
	new bot = tid - TASK_REQLIVE
	// a map with guns on the floor: it picks one up first
	if (armoury_wait(bot, g_ReqAct[bot]))
	{
		set_task(1.0, "task_req_live", tid)
		return
	}
	g_ReqWaitLive[bot] = false
	req_attempt(bot)
}

// On maps with guns lying around (armoury_entity), going somewhere waits until it has picked
// one up, or 8 seconds into the round
bool:armoury_wait(bot, it)
{
	static have = -1
	if (have < 0)
		have = engfunc(EngFunc_FindEntityByString, -1, "classname", "armoury_entity") > 0 ? 1 : 0
	if (!have || (it != I_GOTO && it != I_FOLLOW) || !is_user_alive(bot) || g_Freeze)
		return false
	new weapons[32], num
	get_user_weapons(bot, weapons, num)
	for (new i = 0; i < num; i++)
		if ((1 << weapons[i]) & PRIMARY_BITS)
			return false
	return get_gametime() - g_RoundLiveAt < 8.0
}

// The round's started: the ones asked in freeze time go now
start_waiting_requests()
{
	// going somewhere: a few seconds in, once it's done buying; the rest straight away
	for (new b = 1; b <= MaxClients; b++)
		if (g_ReqWaitLive[b] && is_user_connected(b))
		{
			new it = g_ReqAct[b]
			new bool:moving = it == I_GOTO || it == I_FOLLOW || it == I_COME || it == I_PLANT || it == I_GIVEBOMB
			set_task(moving ? random_float(3.0, 4.5) : random_float(0.3, 1.5), "task_req_live", TASK_REQLIVE + b)
		}
}

// The bot on the team with the bomb (0: none, or a person has it)
bomb_carrier(t)
{
	for (new i = 1; i <= MaxClients; i++)
		if (is_user_alive(i) && get_user_team(i) == t && user_has_weapon(i, CSW_C4))
			return i
	return 0
}

// "plant", "plant at b", "give me the bomb": the one with the bomb does it, or says why not
Float:bomb_request(id, to, it, arg, bool:team, Float:extra)
{
	new t = get_user_team(id)
	new bool:tt = !teams_off()
	new carrier = bomb_carrier(t)
	new speaker = to ? to : carrier
	// no bomb here, the wrong side, someone else has it, nobody has it
	if (!g_SiteCount || t != 1 || !carrier || !is_user_bot(carrier) || (to && to != carrier) || g_BombPlanted)
	{
		if (!speaker || !is_user_bot(speaker) || !can_answer(speaker, id))
			speaker = pick_mate(id, I_MONEY, 0)
		if (!speaker)
			return 0.0
		new sec[24]
		if (!g_SiteCount || t != 1)
			copy(sec, charsmax(sec), "r_bomb_none")
		else if (g_BombPlanted)
			copy(sec, charsmax(sec), "r_req_planted")
		else if (carrier == id)
			copy(sec, charsmax(sec), "r_bomb_you")
		else if (carrier)
		{
			short_name(carrier, g_CtxCarrier, charsmax(g_CtxCarrier))
			copy(sec, charsmax(sec), "r_bomb_notme")
		}
		else
			copy(sec, charsmax(sec), "r_bomb_none")
		trace_bot(speaker)
		trace_add(g_TrDecision, charsmax(g_TrDecision), "no carrier")
		answer(speaker, sec, id, tt, extra)
		g_CtxCarrier[0] = 0
		return 1.5
	}
	new bot = carrier
	trace_bot(bot)
	// (the carrier busy typing something else still hears it: the bomb isn't left to wait behind its chat,
	// its answer just comes after the line it's typing)
	if (!can_answer(bot, id))
		return 0.0
	new Float:me[3], Float:them[3]
	pev(bot, pev_origin, me)
	pev(id, pev_origin, them)
	new Float:apart = get_distance_f(me, them)
	// freeze time: dropped at its feet at once, as people do ("here"), picked up when the round starts
	if (g_Freeze && it == I_GIVEBOMB && alive_asker(id))
	{
		trace_add(g_TrDecision, charsmax(g_TrDecision), "dropped in freeze")
		server_cmd("ls_bot %d lookent %d 1.5", bot, id)
		server_cmd("ls_bot %d nopickup 15", bot)
		engclient_cmd(bot, "drop", "weapon_c4")
		answer_soon(bot, "r_givebomb_ok", id, tt, extra)
		return 2.0
	}
	// the site it's nearest, and how far
	new near = -1, Float:neard = 999999.0
	for (new k = 0; k < g_SiteCount; k++)
	{
		new Float:d = get_distance_f(me, g_Sites[k])
		if (d < neard)
		{
			neard = d
			near = k
		}
	}
	if (near >= 0)
		formatex(g_CtxSite, charsmax(g_CtxSite), "%c", g_SiteLetter[near])
	new Float:p = req_odds(bot, id, I_GOTO, to != 0)
	if (match_like())
		p = floatmax(p, 0.9)
	new sec[24]
	// (asked the same thing a third time, or gm_botchat_obey 3: it does it, a fight only delays it)
	new rep = asked_count(bot, id, it)
	new bool:insist = obey_always() || (rep >= 3 && get_pcvar_num(g_pObey) >= 1)
	if (in_combat(bot) || bot_target(bot))
		copy(sec, charsmax(sec), "r_req_busy")
	else if (it == I_GIVEBOMB && (!alive_asker(id) || (apart > 1200.0 && !insist)))
		copy(sec, charsmax(sec), "r_bomb_come")
	else if (it == I_GIVEBOMB && neard < apart && neard < 900.0 && !insist)
		copy(sec, charsmax(sec), "r_bomb_almost")
	else if (random_float(0.0, 1.0) >= p && !insist)
		copy(sec, charsmax(sec), it == I_PLANT ? "r_plant_no" : "r_givebomb_no")
	// busy in a fight: it keeps the order and does it once the fight's over ("1 sec", "after this guy")
	if (equal(sec, "r_req_busy") && insist && !g_Freeze)
	{
		new spot = SPOT_NONE
		if (it == I_PLANT && arg == SPOT_HUMAN && alive_asker(id))
		{
			g_ReqTo[bot] = them
			spot = SPOT_HUMAN
		}
		else if (it == I_PLANT && (arg == SPOT_A || arg == SPOT_B))
		{
			new k = site_with(arg == SPOT_A ? 'a' : 'b')
			if (k >= 0)
			{
				g_ReqTo[bot] = g_Sites[k]
				spot = arg
			}
		}
		trace_add(g_TrDecision, charsmax(g_TrDecision), "after the fight")
		// (always said: asked for the bomb, nobody waits through a fight in silence - "after this guy")
		req_after_fight(bot, id, it, spot, "", team, true, rep >= 2, extra)
		// (the third time: now, the fight broken off)
		if (req_force_now(bot, rep))
			trace_add(g_TrDecision, charsmax(g_TrDecision), "forced")
		g_CtxSite[0] = 0
		return 1.5
	}
	if (sec[0])
	{
		trace_add(g_TrDecision, charsmax(g_TrDecision), "no")
		answer_soon(bot, sec, id, tt, extra)
		g_CtxSite[0] = 0
		return 1.5
	}
	// where to plant: the site asked for, or the one nearest the person
	new spot = SPOT_NONE
	if (it == I_PLANT && arg)
	{
		if (arg == SPOT_HUMAN)
		{
			if (alive_asker(id))
			{
				g_ReqTo[bot] = them
				spot = SPOT_HUMAN
			}
		}
		else
		{
			new k = site_with(arg == SPOT_A ? 'a' : 'b')
			if (k >= 0)
			{
				g_ReqTo[bot] = g_Sites[k]
				formatex(g_CtxSite, charsmax(g_CtxSite), "%c", g_SiteLetter[k])
				spot = arg
			}
		}
	}
	trace_add(g_TrDecision, charsmax(g_TrDecision), "yes")
	// (the bomb: always said, so nobody waits wondering while it comes over)
	new bool:say = it == I_GIVEBOMB || random_float(0.0, 1.0) < say_yes_odds(to ? 0.9 : 0.75, to != 0)
	req_set(bot, id, it, spot, "", team, say, true, 1)
	// (in freeze time, by them: just dropped in front of them)
	if (g_Freeze && it == I_GIVEBOMB && obey_always() && apart < 500.0 && alive_asker(id))
	{
		server_cmd("ls_bot %d lookent %d 1.5", bot, id)
		server_cmd("ls_bot %d nopickup 15", bot)
		engclient_cmd(bot, "drop", "weapon_c4")
		answer_soon(bot, "r_givebomb_ok", id, tt, extra)
		req_clear(bot)
		g_CtxSite[0] = 0
		return 2.0
	}
	if (g_Freeze)
	{
		g_ReqWaitLive[bot] = true
		g_ReqSayYes[bot] = false
		// (the bomb asked for in freeze time: said at once, given when the round starts)
		if (say || it == I_GIVEBOMB || it == I_PLANT)
			answer(bot, "r_req_after", id, tt, extra)
	}
	else
		req_attempt(bot)
	return 2.0
}

// Said to the whole team ("can you guys follow me", "everyone come here", "all of you")
bool:team_asked(const said[])
{
	new m[128]
	copy(m, charsmax(m), said)
	normalize(m)
	static const ALL[][] = { "guys", "everyone", "everybody", "all of you", "you all", "yall", "team", "boys", "lads", "squad", "all come",
		"all follow", "come on all", "everyone else", "fellas", "people", "ladies", "gents", "yous" }
	return any_in(m, ALL, sizeof ALL) || all_said(m)
}

// Asked to do something; how much later the next thing on the same line comes
Float:request(id, to, it, arg, const place[], bool:team, bool:typed, Float:extra)
{
	new Float:now = get_gametime()
	new t = get_user_team(id)
	if (it == I_DROP)
	{
		g_AskIntent[id] = it
		g_AskAt[id] = now
		return drop_heard(id, to, arg, typed, extra)
	}
	if (it == I_RELEASE)
		return release_for(id, to, extra)
	if (it == I_BUYCALL)
		return buy_heard(id, to, arg, extra)
	if (it == I_BUYFOR)
		return buyfor_heard(id, to, arg, extra)
	if (it == I_UTIL)
		return util_heard(id, to, arg, place, extra)
	if (it == I_BUYNADE)
		return buynade_heard(id, to, arg, extra)
	if (it == I_NADES)
		return nades_heard(id, to, extra)
	if (it == I_PLAY)
		return play_heard(id, to, arg, team, extra)
	if (it == I_CONGA)
		return conga_heard(id, to, team, extra)
	if (it == I_SHOOTEACH)
		return shooteach_heard(id, to, team, extra)
	if (it == I_PAIR)
		return pair_heard(id, to, team, typed, extra)
	if (it == I_DUEL)
		return duel_heard(id, to, team, extra)
	if (it == I_RULE)
		return rule_heard(id, to, arg, team, extra)
	if (it == I_HIDESEEK)
		return hideseek_heard(id, to, team, extra)
	if (it == I_RACE)
		return race_heard(id, to, arg, place, team, extra)
	if (it == I_ROAST || it == I_PRAISE)
		return roast_heard(id, to, it, team, extra)
	// "raj shoot lamb": lamb is who's shot, not someone told to
	if (it == I_SHOOT && to && to == shoot_named(id, 0))
		return 0.0
	// a fake: going to the site faked, then over to the other one; "go defuse": to the bomb
	new fakeTo = 0
	if (it == I_FAKE)
	{
		fakeTo = arg == SPOT_A ? SPOT_B : SPOT_A
		it = I_GOTO
	}
	else if (it == I_DEFUSE)
	{
		it = I_GOTO
		arg = SPOT_BOMB
	}
	new bool:walk = it == I_GOTO && (arg & SPOT_WALK) != 0
	new bool:rush = it == I_GOTO && (arg & SPOT_RUSH) != 0
	new bool:rest = it == I_GOTO && (arg & SPOT_REST) != 0
	new count = it == I_GOTO ? (arg >> SPOT_NSHIFT) & 7 : 0
	arg &= 0xFF
	if (it == I_GOTO && arg == SPOT_SITE && near_site(id) >= 0)
	{
		new letter = g_SiteLetter[near_site(id)]
		if (letter == 'a' || letter == 'b')
			arg = letter == 'a' ? SPOT_A : SPOT_B
	}
	// a T's call to the whole team for a bomb site ("rush b", "go a", "rest b"): the team's push
	// there in the game DLL (roles, gathering or not), not five lone runs; a headcount ("two go
	// a") is a few breaking off: plain orders, the push stays the main body's
	new push = 0
	if (it == I_GOTO && !to && !count && !fakeTo && !walk && !word_in(g_HeardMsg, "rotate") && !word_in(g_HeardMsg, "other site") && g_Fork && g_SiteCount > 0 && !g_BombPlanted && !teams_off()
		&& t == 1 && (arg == SPOT_A || arg == SPOT_B))
		push = rush ? 2 : 1
	new bool:fun = fun_request(it)
	// free for all: no teammates to ask, only the silly things, of someone named
	if (teams_off() && !fun)
	{
		if (to && is_user_alive(to) && random_float(0.0, 1.0) < 0.6)
			answer(to, "r_req_mode", id, false, extra)
		return to ? 1.5 : 0.0
	}
	g_NoShare = it == I_HOLD
	new bot = to, done[33], nd
	// one who can't see it (alive, and they're dead with alltalk off) never heard it
	if (bot && !can_answer(bot, id))
		return 0.0
	// ("rest b": not the ones this line already sent somewhere)
	if (rest && !to)
		for (new i = 1; i <= MaxClients && nd < 32; i++)
			if (is_user_connected(i) && is_user_bot(i) && g_ReqFor[i] == id && g_ReqAct[i] && now - g_ReqSetAt[i] < 1.5)
				done[nd++] = i
	if (!bot && !teams_off() && (t == 1 || t == 2))
		bot = nearest_mate(id, done, nd)
	if (!bot)
	{
		// they're all with someone else: one says who
		if (!to && !rest)
			for (new b = 1; b <= MaxClients; b++)
			{
				new o = is_user_alive(b) && is_user_bot(b) && get_user_team(b) == t ? order_owner(b, id) : 0
				if (!o)
					continue
				short_name(o, g_CtxCarrier, charsmax(g_CtxCarrier))
				answer_soon(b, "r_req_with", id, true, extra)
				g_CtxCarrier[0] = 0
				trace_add(g_TrDecision, charsmax(g_TrDecision), "all taken")
				return 1.5
			}
		// (the ones there are still typing an answer: the order waits for one of them, as a question does)
		new afk, typing
		for (new b = 1; b <= MaxClients; b++)
		{
			if (b == id || !is_user_alive(b) || !is_user_bot(b) || get_user_team(b) != t || !can_answer(b, id))
				continue
			if (bot_afk(b))
				afk++
			else if (g_AiState[b])
			{
				typing++
				if (!to && !rest && defer_line(id, b, g_LineTeam, g_LineTyped))
				{
					trace_bot(b)
					trace_add(g_TrDecision, charsmax(g_TrDecision), "all typing, waits")
					return 1.5
				}
			}
		}
		trace_add(g_TrDecision, charsmax(g_TrDecision), fmt("nobody free (afk %d, typing %d)", afk, typing))
		return 0.0
	}
	if (!teams_off() && get_user_team(bot) != t)
	{
		// someone on the other side: a joke, mostly
		if (random_float(0.0, 1.0) < 0.4 && !named_busy(bot, now))
			answer(bot, "r_req_enemy", id, false, extra)
		return 1.5
	}
	if (it == I_KYS)
		return kys(id, bot, team, extra)
	g_AskBot[id] = bot
	if (it == I_PLANT || it == I_GIVEBOMB)
	{
		// ("give it to me, steve" right after: the same request)
		g_AskIntent[id] = it
		g_AskAt[id] = now
		return bomb_request(id, to, it, arg, team, extra)
	}
	g_AskIntent[id] = it
	g_AskAt[id] = now
	new section[24]
	// where to, first: nowhere ("go there" aiming at the sky, no c on this map) is a "where?"
	if (it == I_GOTO && !req_target(id, arg, place, g_ReqTo[bot], g_CtxSite, charsmax(g_CtxSite)))
	{
		g_CtxSite[0] = 0
		answer(bot, "r_req_where", id, !teams_off(), extra)
		ask_wait(id, ASK_WHERE)
		return 1.5
	}
	// "shoot that": where they aim (or someone named); a teammate with friendly fire on: asked first
	if (it == I_SHOOT)
	{
		new Float:normal[3]
		g_ShootEnt = shoot_named(id, bot)
		if (!g_ShootEnt && !aim_point(id, g_ShootPt, normal))
		{
			answer_soon(bot, "r_req_where", id, !teams_off(), extra)
			return 1.5
		}
		if (g_ShootEnt && is_user_alive(g_ShootEnt) && get_user_team(g_ShootEnt) == t && !ff_ok(id))
		{
			answer_soon(bot, "r_req_ff_sure", id, !teams_off(), extra)
			return 1.5
		}
	}
	// ("go defuse": the one thing asked with the bomb down)
	g_ReqBomb = it == I_GOTO && arg == SPOT_BOMB
	g_ReqLead = true
	new res = req_decide(bot, id, it, to != 0, section, charsmax(section))
	static const RES[][] = { "yes", "no", "busy", "later", "cant" }
	// nobody named: the nearest one in a fight (or with the bomb) doesn't drop the order, the
	// next nearest free one gets it; if nobody can, the first one says why
	if (!to && (res == REQ_BUSY || (res == REQ_NOPE && equal(section, "r_req_bomb"))))
	{
		new first = bot, firstRes = res, firstSec[24]
		copy(firstSec, charsmax(firstSec), section)
		if (push && user_has_weapon(bot, CSW_C4))
			server_cmd("ls_bot %d push %.0f %.0f %.0f 3 bc", bot, g_ReqTo[bot][0], g_ReqTo[bot][1], g_ReqTo[bot][2])
		for (new hop = 0; hop < 4 && nd < 31; hop++)
		{
			trace_bot(bot)
			trace_add(g_TrDecision, charsmax(g_TrDecision), fmt("%s, next", RES[res]))
			done[nd++] = bot
			new next = nearest_mate(id, done, nd)
			if (!next)
				break
			g_ReqTo[next] = g_ReqTo[bot]
			bot = next
			res = req_decide(bot, id, it, false, section, charsmax(section))
			if (res != REQ_BUSY && !(res == REQ_NOPE && equal(section, "r_req_bomb")))
				break
		}
		if (res != REQ_YES)
		{
			bot = first
			res = firstRes
			copy(section, charsmax(section), firstSec)
		}
		g_AskBot[id] = bot
	}
	// (the bomb carrier says it has the bomb, but the team's site still moves: it takes the bomb there)
	else if (push && res != REQ_YES && user_has_weapon(bot, CSW_C4))
		server_cmd("ls_bot %d push %.0f %.0f %.0f 3 bc", bot, g_ReqTo[bot][0], g_ReqTo[bot][1], g_ReqTo[bot][2])
	g_ReqLead = false
	new bool:wide = !to && !count && obey_always() && (it == I_GOTO || (it == I_FOLLOW || it == I_COME || (it == I_HOLD && team_asked(g_HeardMsg))))
	new bool:say = random_float(0.0, 1.0) < say_yes_odds(to ? 0.9 : 0.65 * (0.6 + 0.4 * personality()), to != 0)
	// (still typing something: it says it once it's done typing - req_took's answer_soon waits)
	trace_bot(bot)
	trace_add(g_TrDecision, charsmax(g_TrDecision), RES[res])
	// the bomb carrier asked again (or by name, with gm_botchat_obey 3) to come along: the game's
	// bot won't leave its bomb job carrying it, so it hands the bomb over and then comes
	if (res == REQ_YES && g_BombHand[bot])
	{
		g_BombHand[bot] = false
		req_set(bot, id, it, arg, place, team, false, true, 4)
		g_ReqFirst[bot] = false
		bomb_gift(bot, id)
		answer_soon(bot, "r_req_bomb_give", id, !teams_off(), extra)
		remove_task(TASK_REQ + bot)
		set_task(random_float(2.5, 3.5), "task_req_retry", TASK_REQ + bot)
		trace_add(g_TrDecision, charsmax(g_TrDecision), "hands the bomb")
	}
	else if (res == REQ_YES)
	{
		// ("say hi": the hello is the thing asked)
		if (it == I_SAYHI)
			say = true
		req_set(bot, id, it, arg, place, team, say, true, 1)
		req_extras(bot, walk, fakeTo)
		g_ReqPush[bot] = push
		if (it == I_LINEUP || it == I_CIRCLE || it == I_GUARD)
			g_ReqArg[bot] = g_LineNext = 1
		if (it == I_SHOOT)
		{
			g_ShootAtEnt[bot] = g_ShootEnt
			g_ShootAtPt[bot] = g_ShootPt
		}
		// a tilted one moans first, then does it anyway
		if (fun && trait(bot, "temper", "tilty") && !g_Freeze && random_num(0, 2) && now - g_MoanAt[bot] > 20.0)
		{
			g_MoanAt[bot] = now
			answer_soon(bot, "r_req_moan", id, !teams_off(), extra)
			g_ReqSayYes[bot] = false
			remove_task(TASK_REQ + bot)
			set_task(extra + random_float(1.8, 2.8), "task_req_retry", TASK_REQ + bot)
			push = -1
		}
		// in freeze time it all waits for the round (it buys first): "k" now; on a map with guns
		// on the floor, going somewhere waits until it has one
		if (push < 0)
			push = 0
		else if (push)
			req_attempt(bot)
		else if (armoury_wait(bot, it))
		{
			g_ReqWaitLive[bot] = true
			set_task(1.0, "task_req_live", TASK_REQLIVE + bot)
		}
		else if (g_Freeze)
		{
			g_ReqWaitLive[bot] = true
			g_ReqSayYes[bot] = false
			if (say)
				answer_soon(bot, "r_req_after", id, !teams_off(), extra)
		}
		else
			req_attempt(bot)
	}
	// in a fight, and the order's everyone's: on Always it goes too, once the fight's over
	else if (res == REQ_BUSY && wide && !g_Freeze)
	{
		trace_add(g_TrDecision, charsmax(g_TrDecision), "after the fight")
		req_after_fight(bot, id, it, arg, place, team, true, false, extra)
		req_extras(bot, walk, fakeTo)
		g_ReqPush[bot] = push
	}
	// in a fight: it says so ("1 sec", "busy"), or won't and says why; named with
	// gm_botchat_obey 3, it does it once the fight's over
	else if (section[0])
	{
		// (always said, busy or not: user 2026-12-15: always say no)
		new bool:speak = true
		// (asked by name: with gm_botchat_obey 3, or the third time running, a fight only delays it)
		new rep = to ? asked_count(bot, id, it) : 0
		if (res == REQ_BUSY && to && !g_Freeze && (obey_always() || (rep >= 3 && get_pcvar_num(g_pObey) >= 1)))
		{
			trace_add(g_TrDecision, charsmax(g_TrDecision), "after the fight")
			req_after_fight(bot, id, it, arg, place, team, speak || rep >= 2, rep >= 2, extra)
			req_extras(bot, walk, fakeTo)
			// (the third time: now, the fight broken off)
			if (req_force_now(bot, rep))
				trace_add(g_TrDecision, charsmax(g_TrDecision), "forced")
		}
		else if (speak)
		{
			answer_soon(bot, section, id, !teams_off(), extra)
			// (said it has the bomb: asked again, it hands it over and comes)
			if (equal(section, "r_req_bomb"))
			{
				g_BombNoFor[bot] = id
				g_BombNoAt[bot] = now
			}
		}
	}
	g_CtxSite[0] = 0
	// said to the team, not to one: "go b" is a call the whole team hears, and each decides for
	// itself (in a match nearly all go; on a pub some do, a lurker may not); "wait" is for the
	// ones close by; "follow me", "come here" maybe one more. The first one being busy doesn't
	// stop the rest, and if it didn't take it, the first that does may say so
	// (the silly ones to the whole team, "everybody dance", "everyone line up": every one may)
	new bool:teamfun = fun && it != I_KYS && it != I_SPRAY && (it == I_LINEUP || it == I_GUNPILE || team_asked(g_HeardMsg))
	if (!to && (it == I_GOTO || it == I_HOLD || it == I_FOLLOW || it == I_COME || it == I_GUARD || teamfun))
	{
		// (a call to the team: every teammate hears it and decides for itself)
		new more = (it == I_GOTO || it == I_HOLD || teamfun) ? 31 : it == I_GUARD ? 3 : (random_float(0.0, 1.0) < 0.35 ? 1 : 0)
		// ("can you guys follow me", "everyone come here": the whole team, not one or two)
		if ((it == I_FOLLOW || it == I_COME) && team_asked(g_HeardMsg))
			more = 31
		// (on Always "follow me" with no name is for everyone near, three at least)
		new bool:nearby = (it == I_FOLLOW || it == I_COME) && obey_always() && more < 31
		if (nearby)
			more = 31
		// ("you two follow me", "both of you hold here": the two nearest; "anyone come here": one or two)
		new low[192]
		copy(low, charsmax(low), g_HeardMsg)
		if (two_said(low) && !count)
			more = 1
		else if ((it == I_FOLLOW || it == I_COME) && !count && order_count(low))
			more = order_count(low) - 1
		new took = res == REQ_YES ? 1 : 0
		// ("one of you go long": that many, the closest; the one asked first counts)
		if (count)
			more = count - (res == REQ_YES ? 1 : 0)
		// (one watches the flank, one goes for the defuse; "fall back" is for the ones close by)
		if (it == I_GOTO && (arg == SPOT_FLANK || arg == SPOT_BOMB))
			more = 0
		new bool:near = (it == I_HOLD && !team_asked(g_HeardMsg)) || (it == I_GOTO && arg == SPOT_BACK)
		// (who says so: every one that takes it, each a moment after the one before)
		new acks = res == REQ_YES && say ? 1 : 0
		new nos = res != REQ_YES ? 1 : 0
		new Float:ho[3], bool:halive = bool:is_user_alive(id)
		if (halive)
			pev(id, pev_origin, ho)
		done[nd++] = bot
		for (new k = 0; k < more; k++)
		{
			new other = nearest_mate(id, done, nd)
			if (!other)
				break
			done[nd++] = other
			if (nearby && halive && took >= 3)
			{
				new Float:oo[3]
				pev(other, pev_origin, oo)
				if (get_distance_f(ho, oo) > 1500.0)
					break
			}
			if (near && halive)
			{
				new Float:oo[3]
				pev(other, pev_origin, oo)
				if (get_distance_f(ho, oo) > 1200.0)
					break
			}
			// (on a pub not everyone listens: a lurker or roamer often does its own thing, a
			// rusher or objective player is happy to go)
			// (a headcount is for whoever's asked: nobody ignores it, the next one's asked instead)
			if (it == I_GOTO && !count && !match_like() && random_float(0.0, 1.0) < ignores_calls(other))
			{
				// (heard the call and went its own way: it plays the other site or its own route,
				// somewhere useful, rather than wandering)
				// (a lurker, ninja or roamer plays the other site; a camper or AWPer that passes
				// just carries on as it was - it drifts in with the team; the carrier only hears
				// where the team's going)
				new bool:own = trait(other, "style", "lurker") || trait(other, "style", "ninja") || trait(other, "style", "roamer")
				if (push && is_user_alive(other) && (own || user_has_weapon(other, CSW_C4)))
					server_cmd("ls_bot %d push %.0f %.0f %.0f %d bc", other, g_ReqTo[bot][0], g_ReqTo[bot][1], g_ReqTo[bot][2],
						user_has_weapon(other, CSW_C4) ? 3 : 2)
				continue
			}
			new sec2[24]
			// (not all on the same spot: each a little to the side)
			if (it == I_GOTO)
				spread_spot(g_ReqTo[bot], g_ReqTo[other])
			new r2 = req_decide(other, id, it, false, sec2, charsmax(sec2))
			// (in a fight: on Always, or when it's on an order of theirs already, this one's next - it
			// doesn't carry on with the old one)
			if (r2 == REQ_BUSY && !count && !g_Freeze && (!fun || (it == I_CRAZY && obey_always())) && (wide || (it == I_CRAZY && obey_always()) || (g_ReqFor[other] == id && req_live(other))))
			{
				req_after_fight(other, id, it, arg, place, team, false, false, extra)
				g_ReqSayFail[other] = false
				req_extras(other, walk, fakeTo)
				g_ReqPush[other] = push
				continue
			}
			if (r2 != REQ_YES)
			{
				// (every one that won't says why not, so the mix shows: user 2026-12-15: always say no)
				if (sec2[0])
				{
					answer_soon(other, sec2, id, !teams_off(), extra + 0.8 + ans_gap(nos + acks))
					nos++
				}
				if (push && user_has_weapon(other, CSW_C4))
					server_cmd("ls_bot %d push %.0f %.0f %.0f 3 bc", other, g_ReqTo[bot][0], g_ReqTo[bot][1], g_ReqTo[bot][2])
				if (count)
					more++
				continue
			}
			took++
			// (every one that takes it says so, a moment after the one before: user 2026-12-15 "always answer")
			new bool:sayit = random_float(0.0, 1.0) < say_yes_odds(acks ? 0.8 : 0.6, false)
			req_set(other, id, it, arg, place, team, sayit, false, 1)
			if (it == I_LINEUP || it == I_CIRCLE || it == I_GUARD)
				g_ReqArg[other] = ++g_LineNext
			if (sayit)
				g_ReqSayDelay[other] = ans_gap(acks++)
			req_extras(other, walk, fakeTo)
			g_ReqPush[other] = push
			if (push)
				req_attempt(other)
			else if (armoury_wait(other, it))
			{
				g_ReqWaitLive[other] = true
				set_task(1.0, "task_req_live", TASK_REQLIVE + other)
			}
			else if (g_Freeze)
				g_ReqWaitLive[other] = true
			else
				req_attempt(other)
		}
	}
	// "fake b with the nades": the ones faking throw what they have at it on the way; "dont peek,
	// wait for me": held till they swing, then they swing with them
	new low[192]
	copy(low, charsmax(low), g_HeardMsg)
	new bool:nades = fakeTo && (word_in(low, "nade") || word_in(low, "nades") || word_in(low, "util") || word_in(low, "utility")
		|| word_in(low, "smokes") || word_in(low, "flashes"))
	new bool:swing = it == I_HOLD && (contain(low, "peek") != -1 || word_in(low, "wait for me") || word_in(low, "swing"))
	if (nades || swing)
	{
		for (new b = 1; b <= MaxClients; b++)
		{
			if (!is_user_connected(b) || !is_user_bot(b) || g_ReqFor[b] != id || now - g_ReqSetAt[b] > 1.0)
				continue
			if (nades && g_ReqFakeTo[b])
				set_task(random_float(4.0, 7.0), "task_fake_nades", TASK_FAKENADE + b)
			if (swing && g_ReqAct[b] == I_HOLD)
				g_Swing[b] = true
		}
		if (swing && alive_asker(id))
			swing_watch(id)
	}
	g_ReqBomb = false
	return 2.0
}

// "ok go", "nvm": the bots doing something for this person stop (only what this plugin asked:
// another plugin's hold on the same bot stays)
Float:release_for(id, to, Float:extra)
{
	new first
	for (new b = 1; b <= MaxClients; b++)
	{
		if (!is_user_connected(b) || !is_user_bot(b) || (to && b != to))
			continue
		// (a stunt of theirs still going on)
		new bool:crazy = g_CrazyFor[b] == id && is_user_alive(b) && get_gametime() < g_CrazyUntil[b]
		// (their own things only; by name, whoever's)
		if ((to || g_PlFor[b] == id) && get_user_team(b) == get_user_team(id) && casual_release(b))
			crazy = true
		if (!crazy && ((g_ReqFor[b] != id && !to) || !req_live(b)))
			continue
		if (crazy)
			order_end_fun(b)
		if (g_UtFor[b] == id)
		{
			remove_task(TASK_UTIL + b)
			g_UtUntil[b] = 0.0
		}
		if (is_user_alive(b) && !g_ReqWaitLive[b] && g_Fork)
			server_cmd("ls_bot %d release bc", b)
		req_clear(b)
		if (!first)
			first = b
	}
	if (first && random_float(0.0, 1.0) < say_yes_odds(0.6, to != 0))
	{
		answer_soon(first, "r_req_release", id, !teams_off(), extra)
		return 1.5
	}
	// their order was replaced by someone else's: say so ("bob told me to go b")
	if (!first)
		for (new b = 1; b <= MaxClients; b++)
		{
			if (!is_user_connected(b) || !is_user_bot(b) || (to && b != to) || g_ReqPrevFor[b] != id || !g_ReqAct[b])
				continue
			new other = g_ReqFor[b]
			g_ReqPrevFor[b] = 0
			if (other < 1 || other > MaxClients || !is_user_connected(other))
				continue
			short_name(other, g_CtxCarrier, charsmax(g_CtxCarrier))
			copy(g_CtxSite, charsmax(g_CtxSite), g_ReqSite[b])
			answer(b, "r_req_taken", id, !teams_off(), extra)
			g_CtxCarrier[0] = g_CtxSite[0] = 0
			return 1.5
		}
	return 0.0
}

// Spraying where the person aims: over to it if it's further than a step, then the logo
// (SPOT_THERE); anywhere else, the first wall by it
spray_go(bot, arg)
{
	new human = g_ReqFor[bot]
	new Float:at[3], Float:normal[3], Float:zero[3]
	if (arg == SPOT_THERE && human >= 1 && human <= MaxClients && aim_point(human, at, normal) && floatabs(normal[2]) < 0.7)
	{
		new Float:me[3], Float:stand[3], Float:in_front[3]
		pev(bot, pev_origin, me)
		g_SprayAt[bot] = at
		g_SprayNormal[bot] = normal
		if (get_distance_f(me, at) > 170.0)
		{
			for (new i = 0; i < 3; i++)
				in_front[i] = at[i] + normal[i] * 50.0
			if (!walkable_near(in_front, me, stand))
			{
				hb_spray(bot, zero, zero)
				return
			}
			server_cmd("ls_bot %d goto %.0f %.0f %.0f", bot, stand[0], stand[1], stand[2])
			g_SprayUntil[bot] = get_gametime() + 15.0
			remove_task(TASK_SPRAYGO + bot)
			set_task(0.5, "task_spray_go", TASK_SPRAYGO + bot, _, _, "b")
			return
		}
		hb_spray(bot, at, normal)
		return
	}
	hb_spray(bot, zero, zero)
}

public task_spray_go(tid)
{
	new bot = tid - TASK_SPRAYGO
	if (!is_user_alive(bot) || get_gametime() > g_SprayUntil[bot] || fighting(bot))
	{
		remove_task(tid)
		return
	}
	new Float:me[3]
	pev(bot, pev_origin, me)
	if (get_distance_f(me, g_SprayAt[bot]) <= 170.0)
	{
		remove_task(tid)
		hb_spray(bot, g_SprayAt[bot], g_SprayNormal[bot])
	}
}

// "kys" said to a bot: a toxic or goofy one, with rude bots on or a toxic lobby, out of a
// fight, on a pub round where it doesn't matter, not often: does it ("fine. bye"). Everyone
// else answers
Float:kys(id, bot, bool:team, Float:extra)
{
	new Float:now = get_gametime()
	new mates
	new t = get_user_team(bot)
	for (new i = 1; i <= MaxClients; i++)
		if (is_user_alive(i) && get_user_team(i) == t)
			mates++
	new bool:allowed = (rude_on() || lobby_mood() == 2) && !match_like() && !g_SteeredMode && is_user_alive(bot) && !g_Freeze
		&& !fighting(bot) && !g_KysDone[bot] && now - g_KysAt > 300.0 && !g_BombPlanted && !user_has_weapon(bot, CSW_C4)
		&& (teams_off() || g_LastRound <= 0.0 || mates >= 3)
	new bool:goofy = trait(bot, "humor", "goofy")
	new bool:kind = goofy || has_persona(bot, "sjmzk") || trait(bot, "humor", "troll") || trait(bot, "temper", "tilty")
	if (allowed && kind && random_float(0.0, 1.0) < (goofy ? 0.25 : 0.15))
	{
		g_KysDone[bot] = true
		g_KysAt = now
		answer(bot, "r_kys_yes", id, false, extra)
		// (the round and who it is go with it: a new round or someone else in the slot, no)
		new data[2]
		data[0] = g_Round
		data[1] = get_user_userid(bot)
		remove_task(TASK_KYS + bot)
		set_task(extra + random_float(3.5, 5.0), "task_kys", TASK_KYS + bot, data, 2)
		return 2.0
	}
	if (random_float(0.0, 1.0) < 0.6 * (0.6 + 0.4 * personality()))
		answer(bot, "r_kys_no", id, team, extra)
	return 1.5
}

public task_kys(const data[], tid)
{
	new bot = tid - TASK_KYS
	if (data[0] != g_Round || !is_user_connected(bot) || get_user_userid(bot) != data[1] || !is_user_alive(bot)
		|| fighting(bot) || g_Freeze || g_BombPlanted || user_has_weapon(bot, CSW_C4))
		return
	user_kill(bot)
}

// ---- what the model is told about the bot, and what it may have it do ----

// gm_people's traits, in a few words ("warm, short-tempered, goofy, a teen, good, a rusher,
// into wc3 and cars")
traits_text(bot, out[], len)
{
	out[0] = 0
	if (!LibraryExists("gm_people", LibType_Library))
		return
	static const KEYS[][] = { "warmth", "temper", "humor", "age", "skill", "style", "region" }
	static const VALUES[][] = { "cold neutral warm", "chill normal tilty", "none dry goofy troll", "kid teen adult old",
		"newbie average good pro", "rusher roamer lurker careful camper awper knifer nader ninja objective weirdgun",
		"us uk de se pl ru br fr nl es au fi dk" }
	new val[16], list[96]
	for (new k = 0; k < sizeof KEYS; k++)
	{
		copy(list, charsmax(list), VALUES[k])
		while (list[0])
		{
			strtok2(list, val, charsmax(val), list, charsmax(list), ' ', TRIM_FULL)
			if (val[0] && people_match(bot, 0, KEYS[k], "=", val) == 1)
			{
				add(out, len, out[0] ? ", " : "")
				add(out, len, fmt("%s %s", KEYS[k], val))
				break
			}
		}
	}
	new h1[16], h2[16]
	people_hobby(bot, 0, h1, charsmax(h1))
	people_hobby(bot, 1, h2, charsmax(h2))
	if (h1[0])
		add(out, len, fmt(", into %s%s%s", h1, h2[0] ? " and " : "", h2))
}

// How the bot knows the person: "clanmate", "rival", "friend", "regular", "dislikes them", "stranger"
relation_text(bot, human, out[], len)
{
	new bool:people = bool:LibraryExists("gm_people", LibType_Library)
	if (clanmates(bot, human))
		copy(out, len, "clanmate")
	else if (people && people_match(bot, human, "rival", "=", "1") == 1)
		copy(out, len, "rival")
	else if (people && people_match(bot, human, "rel", "<=", "-2") == 1)
		copy(out, len, "dislikes them")
	else if (people && people_match(bot, human, "rel", ">=", "2") == 1 && people_match(bot, human, "fam", ">=", "3") == 1)
		copy(out, len, "friend")
	else if (people && people_match(bot, human, "fam", ">=", "3") == 1)
		copy(out, len, "regular")
	else
		copy(out, len, "stranger")
}

// What the model may have the bot do here: none where requests don't fit
bool:ai_offers_actions(bot, human)
{
	return puppets_ok() && is_user_alive(bot) && !teams_off() && !g_SteeredMode && get_user_team(bot) == get_user_team(human)
}

// The model said to do something: the same yes or no as asking in chat. False with the
// section for what it says instead when it won't (or can't); true when it's done
bool:ai_action(bot, human, const act[], section[], len)
{
	section[0] = 0
	new it, arg
	// (run 7, the trained model's [can] names) "free": its order from this person let go of;
	// "plant", "bomb": the carrier's own yes or no (bomb_request answers for itself: "-" = say
	// nothing more); "a" "b" "flank" "back" "defuse": go there
	if (equal(act, "free"))
	{
		if (g_ReqFor[bot] != human || !req_live(bot))
		{
			copy(section, len, "-")
			return false
		}
		if (is_user_alive(bot) && !g_ReqWaitLive[bot] && g_Fork)
			server_cmd("ls_bot %d release bc", bot)
		req_clear(bot)
		return true
	}
	if (equal(act, "plant") || equal(act, "bomb"))
	{
		if (!ai_offers_actions(bot, human) || !user_has_weapon(bot, CSW_C4))
		{
			copy(section, len, "-")
			return false
		}
		bomb_request(human, bot, equal(act, "plant") ? I_PLANT : I_GIVEBOMB, SPOT_NONE, g_AiTeam[bot], 0.0)
		copy(section, len, "-")
		return false
	}
	if (equal(act, "a") || equal(act, "b") || equal(act, "flank") || equal(act, "back") || equal(act, "defuse"))
	{
		it = I_GOTO
		arg = act[0] == 'a' ? SPOT_A : act[0] == 'b' && act[1] == 0 ? SPOT_B : act[0] == 'f' ? SPOT_FLANK : act[0] == 'd' ? SPOT_BOMB : SPOT_BACK
	}
	else if (equal(act, "follow"))
		it = I_FOLLOW
	else if (equal(act, "hold"))
		it = I_HOLD
	else if (equal(act, "goto_a") || equal(act, "goto_b"))
	{
		it = I_GOTO
		arg = act[5] == 'a' ? SPOT_A : SPOT_B
	}
	else if (equal(act, "come"))
		it = I_COME
	else if (equal(act, "spray"))
		it = I_SPRAY
	else if (equal(act, "jump"))
	{
		it = I_JUMP
		arg = random_num(2, 5)
	}
	else if (equal(act, "crouch"))
		it = I_CROUCH
	else if (equal(act, "drop"))
	{
		// a drop on its way, or a "no" (never a "here u go" with nothing coming)
		if (!g_NoDropNative && g_BotFun && bf_ask_drop(human, 0, bot))
			return true
		copy(section, len, obey_always() ? "r_req_cant" : "drop_no")
		return false
	}
	if (!it)
		return true
	// (things changed since it was asked - it died, the round ended: never a yes with nothing coming)
	if (!ai_offers_actions(bot, human))
	{
		copy(section, len, is_user_alive(bot) ? "-" : "r_req_dead")
		return false
	}
	if (it == I_GOTO)
	{
		new label[16]
		if (!req_target(human, arg, "", g_ReqTo[bot], label, charsmax(label)))
		{
			copy(section, len, "r_req_where")
			return false
		}
	}
	// ("defuse": the one order taken with the bomb down)
	g_ReqBomb = it == I_GOTO && arg == SPOT_BOMB
	new res = req_decide(bot, human, it, true, section, len)
	g_ReqBomb = false
	if (res != REQ_YES)
		return false
	// the model's line says yes; "1 sec" or "cant rn" come after if the game's bot doesn't take it
	req_set(bot, human, it, arg, "", g_AiTeam[bot], false, true, 1)
	if (g_Freeze)
	{
		g_ReqWaitLive[bot] = true
		return true
	}
	if (!req_ready(bot, it))
	{
		// not now: "1 sec" instead of the model's yes, and another go in a moment
		copy(section, len, "r_req_later")
		g_ReqFirst[bot] = false
		set_task(random_float(2.5, 4.0), "task_req_retry", TASK_REQ + bot)
		return false
	}
	req_attempt(bot)
	return true
}

// The money each one starts the round with (a moment after it starts: the round's pay is in
// by then), for pistol / eco / force / full; the per-round things noticed about people
public task_start_money()
{
	for (new i = 1; i <= MaxClients; i++)
	{
		g_SaidAbout[i] &= ~(SAID_CAMP | SAID_RUSH)
		if (is_user_connected(i))
			g_StartMoney[i] = cs_get_user_money(i)
	}
}

heard(id, bool:team)
{
	new msg[128]
	read_args(msg, charsmax(msg))
	remove_quotes(msg)
	heard_text(id, msg, team, true)
}

// gm_botchat_ask <userid> "<text>" [team] [typed]: as if that person said it (in team chat
// with "team" or 1): voice, said and turned into text (typed in chat with "typed")
public cmd_ask()
{
	if (read_argc() < 3)
	{
		server_print("gm_botchat_ask <userid> ^"<text>^" [team]")
		return PLUGIN_HANDLED
	}
	new arg[16], text[128]
	read_argv(1, arg, charsmax(arg))
	new id = find_player("k", str_to_num(arg[arg[0] == '#' ? 1 : 0]))
	read_argv(2, text, charsmax(text))
	read_argv(3, arg, charsmax(arg))
	new how[8]
	read_argv(4, how, charsmax(how))
	if (id && (!is_user_bot(id) || get_pcvar_num(g_pAskTest)))
	{
		g_TestAsker = is_user_bot(id) ? id : 0
		heard_text(id, text, equali(arg, "team") || equal(arg, "1"), equali(how, "typed") != 0)
		g_TestAsker = 0
	}
	return PLUGIN_HANDLED
}

// Someone typing line after line (more than six in ten seconds): bots stop answering each
// one, and one of them may tell them to calm down
bool:spamming(id, Float:now)
{
	g_SpamAt[id][g_SpamN[id] % 8] = now
	g_SpamN[id]++
	new recent
	for (new i = 0; i < 8; i++)
		if (now - g_SpamAt[id][i] < 10.0)
			recent++
	if (recent > 6 && now >= g_SpamUntil[id])
	{
		g_SpamUntil[id] = now + 20.0
		new b = any_bot(0)
		if (b)
			want(b, "r_spam", id, 0.6, random_float(1.0, 2.5), 1)
	}
	return now < g_SpamUntil[id]
}

// A bot answering by name: not while it's still typing (or waiting on the model), and not
// again straight away
bool:named_busy(bot, Float:now)
{
	if (g_AiState[bot] || now < g_NamedNext[bot])
		return true
	for (new i = 0; i < MAX_PENDING; i++)
		if (g_PendBot[i] == bot)
			return true
	return false
}

// A line to a bot that's busy answering: kept for it (the person's newest line; one that's been
// waiting keeps its start, so nothing waits longer than DEFER_MAX)
bool:defer_line(id, to, bool:team, bool:typed)
{
	new Float:now = get_gametime()
	if (g_Replaying && g_DeferText[id][0])
		return false
	if (!g_Replaying || !g_DeferAt[id] || now - g_DeferAt[id] > DEFER_MAX)
		g_DeferAt[id] = now
	copy(g_DeferText[id], charsmax(g_DeferText[]), g_HumanMsg)
	g_DeferTeam[id] = team
	g_DeferTyped[id] = typed
	g_DeferTest[id] = test_asker(id)
	g_DeferUser[id] = get_user_userid(id)
	g_DeferTo[id] = to
	if (g_pAiModelLog && get_pcvar_num(g_pAiModelLog))
	{
		new n[32], b[32]
		model_name(id, n, charsmax(n))
		model_name(to, b, charsmax(b))
		log_to_file("botchat_ai.log", "DEFER %s>%s: %s", n, b, g_HumanMsg)
	}
	if (!task_exists(TASK_DEFER))
		set_task(0.25, "task_defer", TASK_DEFER, _, _, "b")
	return true
}

// The lines waiting for a bot: answered once it's free, dropped after DEFER_MAX
public task_defer()
{
	new Float:now = get_gametime(), left
	for (new id = 1; id <= MaxClients; id++)
	{
		if (!g_DeferText[id][0])
			continue
		new to = g_DeferTo[id]
		if (!is_user_connected(id) || get_user_userid(id) != g_DeferUser[id] || !is_user_connected(to) || now - g_DeferAt[id] > DEFER_MAX)
		{
			g_DeferText[id][0] = 0
			g_DeferAt[id] = 0.0
			continue
		}
		if (named_busy(to, now))
		{
			left++
			continue
		}
		new text[128]
		copy(text, charsmax(text), g_DeferText[id])
		g_DeferText[id][0] = 0
		g_Replaying = true
		g_TestAsker = g_DeferTest[id] ? id : 0
		heard_text(id, text, g_DeferTeam[id], g_DeferTyped[id])
		g_TestAsker = 0
		g_Replaying = false
		if (g_DeferText[id][0])
			left++
		else
			g_DeferAt[id] = 0.0
	}
	if (!left)
		remove_task(TASK_DEFER)
}

// The bot standing in for a person in the simulation (gm_botchat_test 2): alive, on its team
bool:test_asker(id)
{
	return id && id == g_TestAsker && get_pcvar_num(g_pAskTest) >= 2
}

bool:alive_asker(id)
{
	return test_asker(id) || bool:is_user_alive(id)
}

// Adds to one part of the trace line ("a,b")
trace_add(field[], len, const what[])
{
	if (!g_Tracing || !what[0])
		return
	if (field[0])
		add(field, len, ",")
	add(field, len, what)
}

trace_bot(bot)
{
	if (!g_Tracing || !bot)
		return
	new name[32]
	get_user_name(bot, name, charsmax(name))
	trace_add(g_TrTarget, charsmax(g_TrTarget), name)
}

// What a person said (typed: through say / say_team, so gm_botfun has heard it too); with
// gm_botchat_test 2, how it was taken goes to the console
heard_text(id, const said[], bool:team, bool:typed)
{
	g_Tracing = get_pcvar_num(g_pAskTest) >= 2
	g_TrIntents[0] = g_TrTarget[0] = g_TrSection[0] = g_TrDecision[0] = g_TrReply[0] = 0
	// (said by voice: the map vote hears it too, as it hears typed chat)
	if (!typed && !g_Replaying && LibraryExists("gm_pubserver", LibType_Library))
		pb_heard(id, said)
	heard_line(id, said, team, typed)
	promise_heard(id, said)
	g_OrdersStrict = false
	if (g_Tracing)
		server_print("[bc] ^"%s^" -> intents=%s target=%s section=%s decision=%s reply=^"%s^"", said,
			g_TrIntents[0] ? g_TrIntents : "none", g_TrTarget[0] ? g_TrTarget : "none", g_TrSection[0] ? g_TrSection : "none",
			g_TrDecision[0] ? g_TrDecision : "none", g_TrReply)
	g_Tracing = false
}

// A person on the server is named in it, and no bot
bool:said_to_person(id, const msg[])
{
	new parts[4][24]
	for (new i = 1; i <= MaxClients; i++)
	{
		if (i == id || !is_user_connected(i) || is_user_bot(i))
			continue
		new n = name_parts(i, parts, 4)
		for (new p = 0; p < n; p++)
			if (strlen(parts[p]) >= 3 && !common_word(parts[p]) && word_in(msg, parts[p]))
				return true
	}
	return false
}

// Other people on their team
other_people(id)
{
	new n
	for (new i = 1; i <= MaxClients; i++)
		if (i != id && is_user_connected(i) && !is_user_bot(i) && !is_user_hltv(i) && get_user_team(i) == get_user_team(id))
			n++
	return n
}

// A line that's plainly for the bots: one named, "guys", or - with no other person on the team - said by
// voice or shaped like an order. It's always answered
bool:for_bots(id, const msg[], to, bool:typed, bool:team)
{
	if (to)
		return true
	if (crowd_words(msg))
		return true
	if (other_people(id))
		return false
	return (!typed && count_words(msg) >= 2) || (team && order_said(msg))
}

// What a speech model writes for what players say: put right in one place, for voice only
voice_words(msg[])
{
	static const W[][] = {
		"a ok=ak", "come to be=come to b", "rushay=rush a", "former conga=form a conga", "kongaline=conga line", "congaline=conga line", "kongoline=conga line", "congoline=conga line", "konga line=conga line",
		"kongo line=conga line", "congo line=conga line", "conger line=conga line", "kanga line=conga line", "conga-line=conga line", "kongatime=conga time",
		"congatime=conga time", "konga=conga", "kongo=conga", "congas=conga", "single-file=single file", "signal file=single file", "an op=an awp",
		"a op=an awp", "the op=the awp", "a w p=awp", "a.w.p=awp", "awb=awp", "awps=awp", "awping=awp", "a k 47=ak", "a k=ak", "aks=ak", "ak-47=ak", "m 4=m4",
		"m four=m4", "em four=m4", "m-4=m4", "desert eagle=deagle", "dessert eagle=deagle", "d eagle=deagle", "deegle=deagle", "digle=deagle", "diggle=deagle",
		"the eagle=deagle", "echo round=eco", "lets echo=lets eco", "eco-round=eco", "echo this round=eco this round", "flash bang=flash", "flash bangs=flashes",
		"flash-bang=flash", "flesh bang=flash", "flesh b=flash b", "flesh a=flash a", "flash it out=flash it", "hand grenade=grenade", "hand grenades=grenades",
		"naid=nade", "naids=nades", "nayd=nade", "nate them=nade them", "c 4=c4", "c-4=c4", "see four=c4", "sea four=c4", "c four=c4", "bomb sight=bomb site",
		"bomb side=bomb site", "bombside=bomb site", "bombsight=bomb site", "bomb cite=bomb site", "bom site=bomb site", "b sight=b site", "b side=b site",
		"be site=b site", "bee site=b site", "beside b=b site", "a sight=a site", "a side=a site", "eh site=a site", "hey site=a site", "go be=go b",
		"go bee=go b", "go to bee=go b", "go to be=go b", "rush be=rush b", "rush bee=rush b", "russia b=rush b", "push bee=push b", "push be=push b",
		"flash be=flash b", "flash bee=flash b", "smoke bee=smoke b", "smoke be=smoke b", "plant bee=plant b", "hold bee=hold b", "to bee=to b", "go eh=go a",
		"go hey=go a", "rush eh=rush a", "rush hey=rush a", "push eh=push a", "flash eh=flash a", "cat walk=catwalk", "tea spawn=t spawn", "tee spawn=t spawn",
		"t-spawn=t spawn", "city spawn=ct spawn", "c t spawn=ct spawn", "c.t. spawn=ct spawn", "ct-spawn=ct spawn", "fallow me=follow me",
		"swallow me=follow me", "follow-me=follow me", "hollow me=follow me", "cover knee=cover me", "de-fuse=defuse", "diffuse=defuse", "the fuse it=defuse it",
		"plan the bomb=plant the bomb", "planet bomb=plant the bomb", "plant a bomb=plant the bomb", "knive=knife", "t-bag=teabag", "tea bag=teabag",
		"tea-bag=teabag" }
	new from[24], to[24]
	for (new i = 0; i < sizeof W; i++)
	{
		new eq = contain(W[i], "=")
		copy(from, min(eq, charsmax(from)), W[i])
		if (contain(msg, from) == -1)
			continue
		copy(to, charsmax(to), W[i][eq + 1])
		replace_word(msg, 127, from, to)
	}
}

// Letters to change, add or take away to make one word the other
edit_distance(const a[], const b[])
{
	new row[24], la = min(strlen(a), 22), lb = min(strlen(b), 22)
	for (new j = 0; j <= lb; j++)
		row[j] = j
	for (new i = 1; i <= la; i++)
	{
		new diag = row[0]
		row[0] = i
		for (new j = 1; j <= lb; j++)
		{
			new up = row[j]
			row[j] = min(min(up, row[j - 1]) + 1, diag + (a[i - 1] == b[j - 1] ? 0 : 1))
			diag = up
		}
	}
	return row[lb]
}

// How far off a name may be heard, for what's called out before a comma ("Nuk, where are you?": Nap)
bool:name_near(const heard[], const name[])
{
	new l = strlen(name)
	if (l < 3 || heard[0] != name[0] || abs(strlen(heard) - l) > 1)
		return false
	return edit_distance(heard, name) <= (l <= 5 ? 2 : 3)
}

// Said the same: the first letter, then the same consonants (c, k and q one letter, s and z, doubles once)
bool:name_sounds(const a[], const b[])
{
	if (strlen(b) < 3 || abs(strlen(a) - strlen(b)) > 2)
		return false
	new ka[24], kb[24]
	sound_key(a, ka, charsmax(ka))
	sound_key(b, kb, charsmax(kb))
	return bool:equal(ka, kb)
}

sound_key(const w[], out[], len)
{
	new k, last
	for (new i = 0; w[i] && k < len; i++)
	{
		new c = tolower(w[i])
		if (c == 'c' || c == 'q')
			c = 'k'
		else if (c == 'z')
			c = 's'
		else if (c == 'y')
			c = 'i'
		if (i && (c == 'a' || c == 'e' || c == 'i' || c == 'o' || c == 'u' || c == 'h'))
			continue
		if (c != last)
			out[k++] = c
		last = c
	}
	out[k] = 0
}

// A name heard a little wrong, when the line is otherwise something to say to a bot and only one
// teammate's is near it
voice_name(id, msg[])
{
	new at = 0, word[24], k, guard
	static const LEAD[][] = { "alright", "ok", "hey", "yeah", "yo", "and", "so", "now", "yes", "well", "hi" }
	do
	{
		while (msg[at] == ' ' || msg[at] == ',')
			at++
		k = 0
		while (isalnum(msg[at + k]) && k < 23)
		{
			word[k] = msg[at + k]
			k++
		}
		word[k] = 0
		new bool:lead
		for (new i = 0; i < sizeof LEAD; i++)
			if (equal(word, LEAD[i]))
				lead = true
		if (!lead)
			break
		at += k
	}
	while (msg[at] && ++guard < 4)
	// (a comma after it, or it sounds just like a teammate's name: "leak stop" - Leek)
	new bool:comma = msg[at + k] == ','
	if (k < 3 || (!comma && msg[at + k] != ' ') || common_word(word))
		return
	for (new b = 1; b <= MaxClients; b++)
		if (is_user_connected(b) && is_user_bot(b) && name_score(word, b) >= 3)
			return
	new list[3], args[3], places[3][32], targets[3][4], nt[3]
	if (parse_intents(id, word, list, args, places, targets, nt) || !parse_intents(id, msg[at + k + 1], list, args, places, targets, nt))
		return
	new hit, part[24], parts[4][24]
	for (new b = 1; b <= MaxClients; b++)
	{
		if (!is_user_connected(b) || !is_user_bot(b) || get_user_team(b) != get_user_team(id))
			continue
		new n = name_parts(b, parts, 4)
		for (new p = 0; p < n; p++)
			if ((comma ? name_near(word, parts[p]) : name_sounds(word, parts[p])) && !common_word(parts[p]))
			{
				if (hit && hit != b)
					return
				hit = b
				copy(part, charsmax(part), parts[p])
			}
	}
	if (!hit)
		return
	new rest[128]
	copy(rest, charsmax(rest), msg[at + k])
	msg[at] = 0
	add(msg, 127, part)
	add(msg, 127, rest)
}

// ---- the order model (ls-intent, gm_orders_model) ------------------------------------------
// A line the phrase matching reads nothing in, or that says more than its orders explain ("flash the
// site when we get there and bring a friend"), is asked of a small model next to the game: it answers
// with the orders in words the matching reads, or nothing. Only then does the line go on: as those
// orders, or as it was said. A plain order (every word of it explained) is done at once. The bots and
// the places the matching was sure of are never lost to the model: an answer without one of them, or
// with fewer orders, isn't used. No answer in gm_orders_wait: as it was said.
// Sure that it's no order at all (gm_orders_veto), it stops what the matching half read in it ("what a
// hero, dropping the bomb in mid"): just talk. Not when it starts with a bot's name and an order's
// verb, nor when they've just said the same: they mean it.

#define TASK_ORDERS 1970000                 // a line's wait (+ person; apart from TASK_GUNOUT, which 9710 + a person ran into)
#define ORDERS_REQ 900
new g_OrdSock[33], g_OrdSent[33], Float:g_OrdAt[33], g_OrdUser[33]
new g_OrdReq[33][ORDERS_REQ], g_OrdGot[33][320]
new g_OrdSaid[33][128], g_OrdMsg[33][192]   // as said, and as the matching read it
new bool:g_OrdPart[33], bool:g_OrdTeam[33], bool:g_OrdTyped[33], bool:g_OrdTest[33]
new bool:g_OrdDone                          // (a line that has been asked about, going on)
new bool:g_OrdTalk                          // (... as talk: the model's sure it's no order)
new bool:g_OrdMore                          // (there's more to the line than the matching explains)
new bool:g_OrdAnswered                      // (... and it did answer)
new g_OrdFails, Float:g_OrdOffUntil         // it didn't, twice in a row: not asked for a while
#define ORDERS_OFF 10.0                     // (how long at most: it's asked again sooner once a probe gets an answer)
#define TASK_ORDPROBE 1971000               // a short "are you there" while it's not asked
new g_ProbeSock, Float:g_ProbeAt, g_ProbeGot[64]
new g_VetoIt[33][3], Float:g_VetoAt[33]     // what it last stopped, and when
new g_VetoMsg[33][192]                     // (... and the line it was in)

orders_close(id)
{
	if (g_OrdSock[id] > 0)
		socket_close(g_OrdSock[id])
	g_OrdSock[id] = 0
	remove_task(TASK_ORDERS + id)
}

// While it's not asked: a tiny question each 2 s; an answer in time and it's asked again at once
public task_ordprobe()
{
	new Float:now = get_gametime()
	if (now >= g_OrdOffUntil)
	{
		probe_close()
		remove_task(TASK_ORDPROBE)
		return
	}
	if (g_ProbeSock > 0)
	{
		if (now - g_ProbeAt > get_pcvar_float(g_pOrdersWait))
		{
			probe_close()
			return
		}
		new chunk[64]
		while (socket_is_readable(g_ProbeSock, 0))
		{
			new got = socket_recv(g_ProbeSock, chunk, charsmax(chunk))
			if (got <= 0)
			{
				probe_close()
				return
			}
			chunk[min(got, charsmax(chunk))] = 0
			add(g_ProbeGot, charsmax(g_ProbeGot), chunk)
			if (contain(g_ProbeGot, "^n") >= 0)
			{
				// (it answers again: back to asking it)
				probe_close()
				g_OrdOffUntil = 0.0
				g_OrdFails = 0
				remove_task(TASK_ORDPROBE)
				return
			}
		}
		return
	}
	if (now - g_ProbeAt < 2.0)
		return
	new addr[48], err
	get_pcvar_string(g_pOrders, addr, charsmax(addr))
	new colon = contain(addr, ":")
	if (colon <= 0)
		return
	new port = str_to_num(addr[colon + 1])
	addr[colon] = 0
	g_ProbeAt = now
	g_ProbeGot[0] = 0
	g_ProbeSock = socket_open(addr, port, SOCKET_TCP, err, SOCK_NON_BLOCKING)
	if (g_ProbeSock <= 0)
	{
		g_ProbeSock = 0
		return
	}
	// (sent when the connection's up: the next tick if not now)
	static const ASK[] = "t^tbot^ta^thello^n"
	if (!socket_is_writable(g_ProbeSock, 0) || socket_send(g_ProbeSock, ASK, strlen(ASK)) < strlen(ASK))
	{
		// (once more on the next tick, on the same connection)
		set_task(0.2, "task_probesend")
	}
}

public task_probesend()
{
	static const ASK[] = "t^tbot^ta^thello^n"
	if (g_ProbeSock > 0 && socket_is_writable(g_ProbeSock, 0))
		socket_send(g_ProbeSock, ASK, strlen(ASK))
}

probe_close()
{
	if (g_ProbeSock > 0)
		socket_close(g_ProbeSock)
	g_ProbeSock = 0
}

// What's being asked, with no tabs or line ends in it
orders_add(id, const what[])
{
	new n = strlen(g_OrdReq[id])
	for (new i = 0; what[i] && n < ORDERS_REQ - 2; i++)
		g_OrdReq[id][n++] = (what[i] & 0xFF) < 32 ? ' ' : what[i]
	g_OrdReq[id][n] = 0
}

// The map's places, or the words for them, up to `most` of them
orders_places(id, Trie:from, k, most)
{
	new TrieIter:it = TrieIterCreate(from), place[32], full[32], size
	for (; k < most && !TrieIterEnded(it); TrieIterNext(it))
	{
		TrieIterGetKey(it, place, charsmax(place))
		if (strlen(place) < 3 || equal(place, "mid") || equal(place, "middle"))
			continue
		// (a word two places share is neither)
		if (from == g_PlaceWord && (!TrieIterGetString(it, full, charsmax(full), size) || !full[0]))
			continue
		if (k++)
			orders_add(id, "|")
		orders_add(id, place)
	}
	TrieIterDestroy(it)
	return k
}

// The model's there for this person's line. The matching is strict then, and leaves the model what
// it isn't sure of; with no model (or one that doesn't answer) it's looser, and does more by itself
bool:orders_there(id)
{
	// (English only: the model isn't good enough in the others yet)
	if (!g_Sockets || g_SaidLang[id] || get_gametime() < g_OrdOffUntil)
		return false
	new addr[48]
	get_pcvar_string(g_pOrders, addr, charsmax(addr))
	return contain(addr, ":") > 0
}

// True when the line waits for the model
bool:orders_ask(id, const msg[], bool:team, bool:typed)
{
	// (a line replayed once its bot is free went through the orders already: chat only now)
	if (g_OrdDone || g_Replaying || !orders_there(id) || count_words(msg) < 2)
		return false
	if (!orders_send(id, msg, team, typed))
	{
		// (nothing more to ask about it: read. It couldn't be asked: read loosely)
		if (g_OrdMore)
			g_OrdersStrict = false
		return false
	}
	return true
}

bool:orders_send(id, const msg[], bool:team, bool:typed)
{
	new addr[48], list[3], args[3], places[3][32], targets[3][4], nt[3]
	get_pcvar_string(g_pOrders, addr, charsmax(addr))
	new colon = contain(addr, ":")
	g_OrdMore = false
	new n = parse_intents(id, msg, list, args, places, targets, nt)
	if (n && !g_ParseLeft && g_ExplUsed >= g_ExplAll)
		return false
	g_OrdMore = true
	// (still on the last thing they said)
	if (g_OrdSock[id] > 0)
		return false
	// its side, the bots it could be about, the places known, the line
	new t = get_user_team(id), k
	g_OrdReq[id][0] = 0
	new side[16]
	copy(side, charsmax(side), t == 2 ? "ct" : "t")
#if defined _ls_jail_included
	if (g_JailMode && jail_state(JS_LIVE))
		copy(side, charsmax(side), id == jail_state(JS_WARDEN) ? "jail warden" : t == 2 ? "jail guard" : "jail prisoner")
#endif
	orders_add(id, side)
	add(g_OrdReq[id], charsmax(g_OrdReq[]), "^t")
	for (new b = 1; b <= MaxClients && k < 12; b++)
	{
		if (b == id || !is_user_connected(b) || !is_user_bot(b) || (!teams_off() && get_user_team(b) != t && side[0] != 'j'))
			continue
		new name[32]
		get_user_name(b, name, charsmax(name))
		replace_string(name, charsmax(name), "|", " ")
		if (k++)
			orders_add(id, "|")
		orders_add(id, name)
	}
	if (!k)
		return false
	add(g_OrdReq[id], charsmax(g_OrdReq[]), "^t")
	// (as people say them too: "long" for "long a", "short" for "cat")
	if (side[0] != 'j')
	{
		k = orders_places(id, g_PlaceWord, 0, 16)
		orders_places(id, g_PlaceAt, k, 24)
	}
	add(g_OrdReq[id], charsmax(g_OrdReq[]), "^t")
	orders_add(id, g_HumanMsg)
	add(g_OrdReq[id], charsmax(g_OrdReq[]), "^n")
	new port = str_to_num(addr[colon + 1]), err
	addr[colon] = 0
	new sock = socket_open(addr, port, SOCKET_TCP, err, SOCK_NON_BLOCKING)
	if (sock <= 0)
		return false
	g_OrdSock[id] = sock
	g_OrdSent[id] = 0
	g_OrdGot[id][0] = 0
	g_OrdAt[id] = get_gametime()
	g_OrdUser[id] = get_user_userid(id)
	copy(g_OrdSaid[id], charsmax(g_OrdSaid[]), g_HumanMsg)
	copy(g_OrdMsg[id], charsmax(g_OrdMsg[]), msg)
	g_OrdPart[id] = n > 0
	g_OrdTeam[id] = team
	g_OrdTyped[id] = typed
	g_OrdTest[id] = test_asker(id)
	set_task(0.05, "task_orders", TASK_ORDERS + id, _, _, "b")
	// (it's on this machine: mostly connected already, and asked right now)
	if (socket_is_writable(sock, 0))
		g_OrdSent[id] = max(socket_send(sock, g_OrdReq[id], strlen(g_OrdReq[id])), 0)
	trace_add(g_TrDecision, charsmax(g_TrDecision), "order model")
	return true
}

public task_orders(task)
{
	new id = task - TASK_ORDERS, sock = g_OrdSock[id]
	if (sock <= 0 || !is_user_connected(id) || get_user_userid(id) != g_OrdUser[id])
	{
		orders_close(id)
		return
	}
	g_OrdAnswered = false
	if (get_gametime() - g_OrdAt[id] > get_pcvar_float(g_pOrdersWait))
	{
		orders_heard(id, "")
		return
	}
	new total = strlen(g_OrdReq[id])
	if (g_OrdSent[id] < total)
	{
		if (!socket_is_writable(sock, 0))
			return
		new sent = socket_send(sock, g_OrdReq[id][g_OrdSent[id]], total - g_OrdSent[id])
		if (sent < 0)
		{
			orders_heard(id, "")
			return
		}
		g_OrdSent[id] += sent
		return
	}
	new chunk[128]
	while (socket_is_readable(sock, 0))
	{
		new got = socket_recv(sock, chunk, charsmax(chunk))
		if (got > 0)
		{
			chunk[min(got, charsmax(chunk))] = 0
			add(g_OrdGot[id], charsmax(g_OrdGot[]), chunk)
		}
		new end = contain(g_OrdGot[id], "^n")
		if (end >= 0 || got <= 0)
		{
			// (the orders, how sure it is, its own words: a tab between)
			new line[160], bool:no
			g_OrdAnswered = end >= 0
			if (end >= 0)
			{
				g_OrdGot[id][end] = 0
				new k = copyc(line, charsmax(line), g_OrdGot[id], '^t')
				new Float:sure = g_OrdGot[id][k] ? str_to_float(g_OrdGot[id][k + 1]) : 0.0
				no = !line[0] && contain(g_OrdGot[id][k], "^tnone") > 0 && sure >= get_pcvar_float(g_pOrdersVeto)
			}
			orders_heard(id, line, no)
			return
		}
	}
}

// The model's answer to a line ("" none): the line goes on
orders_heard(id, const line[], bool:no = false)
{
	orders_close(id)
	if (g_OrdAnswered)
		g_OrdFails = 0
	else if (++g_OrdFails >= 2)
	{
		g_OrdFails = 0
		g_OrdOffUntil = get_gametime() + ORDERS_OFF
		if (!task_exists(TASK_ORDPROBE))
			set_task(1.0, "task_ordprobe", TASK_ORDPROBE, _, _, "b")
	}
	g_TestAsker = g_OrdTest[id] ? id : 0
	if (get_pcvar_num(g_pAskTest) >= 2)
		server_print("[bc] order model %d ms ^"%s^" -> ^"%s^"", floatround((get_gametime() - g_OrdAt[id]) * 1000.0), g_OrdSaid[id], line)
	g_Tracing = get_pcvar_num(g_pAskTest) >= 2
	g_TrIntents[0] = g_TrTarget[0] = g_TrSection[0] = g_TrDecision[0] = g_TrReply[0] = 0
	new bool:took = line[0] && orders_take(id, line)
	// (the whole trace, as heard_text gives it for a line read without the model: who took it, what was decided and
	// said - "orders took drop" alone left an order with no answer untraceable)
	if (g_Tracing && took)
		server_print("[bc] orders took %s ^"%s^" target=%s section=%s decision=%s reply=^"%s^"", g_TrIntents[0] ? g_TrIntents : equal(line, "?") ? "unknown" : "later",
			g_OrdSaid[id], g_TrTarget[0] ? g_TrTarget : "none", g_TrSection[0] ? g_TrSection : "none", g_TrDecision[0] ? g_TrDecision : "none", g_TrReply)
	g_Tracing = false
	if (!took)
	{
		g_Replaying = true
		g_OrdDone = true
		g_OrdTalk = no && g_OrdPart[id] && orders_veto(id)
		if (g_OrdTalk && get_pcvar_num(g_pAskTest) >= 2)
			server_print("[bc] orders stopped")
		heard_text(id, g_OrdSaid[id], g_OrdTeam[id], g_OrdTyped[id])
		g_OrdDone = g_OrdTalk = false
		g_Replaying = false
	}
	g_TestAsker = 0
}

// Whether the model may stop what the matching read in a line
bool:orders_veto(id)
{
	static const VERB[][] = { "follow", "come", "go", "rush", "push", "flash", "smoke", "nade", "buy", "drop", "throw", "jump", "crouch", "hold", "wait", "stay", "stop", "plant", "defuse", "cover",
		"watch", "guard", "get", "give", "grab", "look", "shoot", "kill", "run", "dance", "spin", "do", "take", "pick", "move", "fall", "help", "copy", "lead", "knife", "reload" }
	// "leek, jump ...": told to do it
	new body[128], first[16], names[4]
	copyc(first, charsmax(first), g_OrdMsg[id], ' ')
	replace_string(first, charsmax(first), ",", "")
	if (named_bots(first, names, 4, id))
	{
		strip_names(id, g_OrdMsg[id], body, charsmax(body))
		while (body[0] && !isalnum(body[0]))
			copy(body, charsmax(body), body[1])
		copyc(first, charsmax(first), body, ' ')
		replace_string(first, charsmax(first), ",", "")
		for (new i = 0; i < sizeof VERB; i++)
			if (equal(first, VERB[i]))
				return false
	}
	// said again: they mean it (the same line, or near it: "go b" twice, "go b" then "GO B NOW";
	// not another line the matching happens to read the same way)
	new list[3], args[3], places[3][32], targets[3][4], nt[3], Float:now = get_gametime()
	new bool:again = now - g_VetoAt[id] < 20.0 && g_VetoMsg[id][0] && (contain(g_OrdMsg[id], g_VetoMsg[id]) != -1 || contain(g_VetoMsg[id], g_OrdMsg[id]) != -1)
	g_OrdersStrict = true
	new n = parse_intents(id, g_OrdMsg[id], list, args, places, targets, nt)
	g_OrdersStrict = false
	for (new k = 0; k < 3; k++)
	{
		if (k >= n)
			list[k] = I_NONE
		if (list[k] != g_VetoIt[id][k])
			again = false
		g_VetoIt[id][k] = list[k]
	}
	g_VetoAt[id] = again ? 0.0 : now
	copy(g_VetoMsg[id], charsmax(g_VetoMsg[]), again ? "" : g_OrdMsg[id])
	return !again
}

// The place an order names: a site, mid, one on the radar (0: none)
order_spot(it, arg)
{
	new spot = it == I_GOTO ? (arg & 0xFF) : it == I_UTIL ? (arg & 15) : (it == I_PLANT || it == I_FAKE || it == I_RACE) ? arg : 0
	return (spot >= SPOT_A && spot <= SPOT_MID) || spot == SPOT_PLACE ? spot : 0
}

// The model's order can't be carried out by anyone here (dead, nobody fit, not in this mode): one says so.
// False (the line goes on to chat) when the line as said is small talk: the model took it for an order and
// it can't be done anyway, so a chat answer fits better than "cant"
new const ORD_CANT[][] = { "r_req_cant", "r_req_you_dead", "r_req_mode" }

bool:orders_cant(id, to, bool:team, const msg[], const said[])
{
	new social[24]
	social_section(said, social, charsmax(social))
	if (social[0] && !word_in(said, "follow") && !word_in(said, "come") && !word_in(said, "drop") && !word_in(said, "go"))
		return false
	new b = to ? to : talker_mate(id)
	if (!b || !can_answer(b, id))
		return true
	// (dead: "follow who lol" is said to a follow or come only; anything else is just not now)
	new t = get_user_team(id), list[3], args[3], places[3][32], targets[3][4], nt[3], bool:near
	new n = parse_intents(id, msg, list, args, places, targets, nt)
	for (new k = 0; k < n; k++)
		if (list[k] == I_FOLLOW || list[k] == I_COME)
			near = true
	answer_soon(b, ORD_CANT[teams_off() || (t != 1 && t != 2) || g_SteeredMode ? 2 : !is_user_alive(id) && near ? 1 : 0], id, team, 0.3)
	trace_add(g_TrDecision, charsmax(g_TrDecision), "cant")
	return true
}

bool:orders_take(id, const line[])
{
	new bool:team = g_OrdTeam[id]
	// something bots can't do: one says so
	if (equal(line, "?"))
	{
		new b = addressed(g_OrdMsg[id])
		if (!b || get_user_team(b) != get_user_team(id))
			b = talker_mate(id)
		return !g_OrdPart[id] && b && can_answer(b, id) && answer_soon(b, "r_req_unknown", id, team, 0.3)
	}
#if defined _ls_jail_included
	if (g_JailMode && jail_line(id, line, team, g_OrdTyped[id]))
		return true
#endif
	g_LineLang = 0
	new msg[192], list[3], args[3], places[3][32], targets[3][4], nt[3]
	new wlist[3], wargs[3], wplaces[3][32], wtargets[3][4], wnt[3], had
	copy(msg, charsmax(msg), line)
	normalize(msg)
	g_OrdersStrict = true
	if (g_OrdPart[id])
		had = parse_intents(id, g_OrdMsg[id], wlist, wargs, wplaces, wtargets, wnt)
	g_OrdersStrict = false
	new n = parse_intents(id, msg, list, args, places, targets, nt)
	// "who's following me", "stop talking"
	if (!n)
		return !had && talk_orders(id, msg, addressed(msg), team)
	if (n < had)
		return false
	for (new i = 0; i < had; i++)
	{
		// (a bot named in a question or by a word that's also a name isn't one the order must keep: only
		// an order the line's own reading would carry out is the line's instead of the model's)
		if (wlist[i] < I_DROP)
			continue
		for (new t = 0; t < wnt[i]; t++)
		{
			new bool:kept
			for (new j = 0; j < n; j++)
				for (new k = 0; k < nt[j]; k++)
					if (targets[j][k] == wtargets[i][t])
						kept = true
			if (!kept)
				return false
		}
		new spot = order_spot(wlist[i], wargs[i]), bool:same = !spot
		for (new j = 0; j < n && !same; j++)
			same = order_spot(list[j], args[j]) == spot && equal(places[j], wplaces[i])
		if (!same)
			return false
	}
	copy(g_HumanMsg, charsmax(g_HumanMsg), g_OrdSaid[id])
	g_LineTeam = team
	g_LineTyped = g_OrdTyped[id]
	if (later_take(id, msg, charsmax(msg), team))
		return true
	copy(g_HeardMsg, charsmax(g_HeardMsg), msg)
	new to = addressed(msg)
	if (to && ((team && get_user_team(to) != get_user_team(id)) || to == id))
		to = 0
	if (!heard_intents(id, msg, to, team, g_OrdTyped[id]))
	{
		// (an order the model is sure of that nobody here can carry out: a bot says so, rather than
		// the line being read again as talk and answered as if someone was only named)
		return orders_cant(id, to, team, msg, g_OrdMsg[id])
	}
	copy(g_LastOrder[id], charsmax(g_LastOrder[]), msg)
	g_LastOrderAt[id] = get_gametime()
	g_LastOrderSure[id] = false
	return true
}

heard_line(id, const said[], bool:team, bool:typed)
{
	new bool:off = !get_pcvar_num(g_pHumans) || g_Career || !get_pcvar_num(g_pLevel)
	// (Jailbreak's spoken orders work with the bots' chat off too)
	if (!is_user_connected(id) || (is_user_bot(id) && id != g_TestAsker) || (off && !g_JailMode))
	{
		trace_add(g_TrDecision, charsmax(g_TrDecision), "off")
		return
	}
	new msg[192]
	copy(msg, charsmax(msg), said)
	trim(msg)
	if (!msg[0] || msg[0] == '/' || msg[0] == '!')
		return
	// nobody else saw it (muted or filtered), so no bot answers it
	if (!g_Replaying && LibraryExists("gm_community", LibType_Library) && (typed ? gm_chat_blocked(id, msg) != 0 : (!g_NoVoiceBlocked && gm_voice_blocked(id, msg) != 0)))
		return
	copy(g_HumanMsg, charsmax(g_HumanMsg), msg)
	g_LineTeam = team
	g_LineTyped = typed
	// (a line that waited for a busy bot is in the chat already)
	// (Jailbreak: what's said out loud, both sides hear)
	if (g_JailMode && !typed)
		team = false
	if (!g_Replaying)
		hist_add(id, msg, team ? get_user_team(id) : 0, -1, !typed)
	// other languages: lowercase (UTF-8) and the phrases the order files know, in English
	new said_lang = understand(id, msg, charsmax(msg))
	g_SaidLang[id] = said_lang
	g_SaidLangAt[id] = get_gametime()
	normalize(msg)
	g_OrdersStrict = g_OrdDone ? g_OrdAnswered : orders_there(id)
	if (!typed && !said_lang)
	{
		voice_words(msg)
		voice_name(id, msg)
	}
	copy(g_HeardMsg, charsmax(g_HeardMsg), msg)
	if (g_JailMode)
	{
		g_JailTo = 0
		if (!distress_line(msg) && jail_line(id, msg, team, typed))
			return
		if (off)
			return
		if (g_JailTo)
			team = false
	}
	// a plan for the map ("lets do long split", "forget the plan"): gm_tactics
	if (!g_Replaying && callfunc_begin("tactics_said", "gm_tactics.amxx") == 1)
	{
		callfunc_push_int(id)
		// (as it was said: a plan's name is a person's own words, not put right)
		callfunc_push_str(said, false)
		if (callfunc_end())
		{
			trace_add(g_TrDecision, charsmax(g_TrDecision), "plan")
			return
		}
	}
	// "timeleft", "nextmap": the server answers those itself
	new first[16]
	copyc(first, charsmax(first), msg, ' ')
	if (equal(first, "timeleft") || equal(first, "nextmap") || equal(first, "currentmap") || equal(first, "thetime"))
		return
	new Float:now = get_gametime()
	if (!g_Replaying && spamming(id, now))
	{
		trace_add(g_TrDecision, charsmax(g_TrDecision), "spam")
		return
	}

	// someone sounding really down: no act, no trash talk; one bot checks on them
	if (distress_line(msg))
	{
		distress_heard(id, team)
		return
	}
	new to = g_JailMode && g_JailTo ? g_JailTo : addressed(msg)
	// said to another person ("bob follow me"): theirs, not the bots'
	if (!to && said_to_person(id, msg))
	{
		trace_add(g_TrDecision, charsmax(g_TrDecision), "to a person")
		return
	}
	// a bot on the other side doesn't see team chat (and the stand-in isn't talking to itself)
	if (to && ((team && get_user_team(to) != get_user_team(id)) || to == id))
		to = 0
	glance(id, to, crowd_words(msg))
	// "what is pickle doing", "wheres pickle": a teammate says what that one's up to
	if (mate_heard(id, msg, team))
		return
	// questions with real answers and things to do ("money?", "cover me", "go b"); not small talk
	// that only sounds like one ("where are you guys from" isn't "where are you", "where
	// everyone at" isn't "where are they")
	new social[24]
	if (!to)
		social_section(msg, social, charsmax(social))
	// ("do a dance", "circle around me", "say hi": a fun ask that is also an order is done; r_fun
	// only answers the ones that aren't)
	if (asked_back(id, msg, team) || again_said(id, msg, team) || talk_orders(id, msg, to, team))
		return
	// ("single file, everybody" isn't about anyone being single)
	if (social[0] && (contain(msg, "?") == -1 || banter_new(social)) && (equal(social, "r_irl", 5) || equal(social, "r_vibe") || equal(social, "r_weather") || equal(social, "r_job")))
	{
		new list[3], args[3], places[3][32], targets[3][4], nt[3]
		if (parse_intents(id, msg, list, args, places, targets, nt) && list[0] >= I_DROP)
			social[0] = 0
	}
	if (!g_OrdTalk && (!social[0] || equal(social, "r_howru") || equal(social, "r_here") || equal(social, "r_fun")))
	{
		// (not all of it understood: the order model reads it, and the line goes on when it has)
		if (orders_ask(id, msg, team, typed))
			return
		new now_[192]
		copy(now_, charsmax(now_), msg)
		if (later_take(id, now_, charsmax(now_), team))
			return
		copy(g_HeardMsg, charsmax(g_HeardMsg), now_)
		new bool:took = heard_intents(id, now_, to, team, typed)
		if (took)
		{
			if (g_LineTogether[0] && is_user_alive(id))
			{
				g_Later[id] = LATER_STILL
				copy(g_LaterText[id], charsmax(g_LaterText[]), g_LineTogether)
				g_LaterTeam[id] = team
				g_LaterRound[id] = g_Round
				g_LaterUser[id] = get_user_userid(id)
				g_LaterSet[id] = get_gametime()
				pev(id, pev_origin, g_LaterAt[id])
			}
			copy(g_LastOrder[id], charsmax(g_LastOrder[]), now_)
			g_LastOrderAt[id] = get_gametime()
			g_LastOrderSure[id] = !g_OrdDone
			return
		}
		copy(g_HeardMsg, charsmax(g_HeardMsg), msg)
	}
	new section[24]
	// (what it's about, without the name: "[eZ] Zeus! b is open" isn't an "ez")
	if (to)
	{
		new body[128]
		strip_names(id, msg, body, charsmax(body))
		classify(body, section, charsmax(section))
	}
	else
		classify(msg, section, charsmax(section))
	// answering the bot that was just talking to them
	if (continue_thread(id, msg, section, to, team))
	{
		trace_add(g_TrSection, charsmax(g_TrSection), section)
		trace_add(g_TrDecision, charsmax(g_TrDecision), "thread")
		return
	}
	// someone typing a lot doesn't get an answer to every line; said to a bot by name, that
	// bot doesn't answer twice at once either
	// "great team" after three lost rounds in a row: mostly sarcasm
	new st = get_user_team(id)
	if (equal(section, "r_team_good") && (st == 1 || st == 2) && g_LoseRun[st] >= 3 && random_num(1, 100) <= 60)
		copy(section, charsmax(section), "r_team_bad")
	// "beast tariq", "insane dave": praise for the one named
	static const WOW[][] = { "sick", "insane", "clutch", "beast" }
	if (!section[0] && to && any_in(msg, WOW, sizeof WOW))
		copy(section, charsmax(section), "r_nice_from_human")
	// "nice" right after a teammate bot killed them: sarcasm, and that bot says sorry
	new tker = g_KillerOf[id]
	if (equal(section, "r_nice_from_human") && tker && now - g_KillerOfAt[id] < 10.0 && is_user_connected(tker) && is_user_bot(tker)
		&& get_user_team(tker) == get_user_team(id) && !teams_off())
	{
		copy(section, charsmax(section), "r_sorry_tk")
		if (!to)
			to = tker
	}
	// the one named is still typing: nobody answers for it; the line waits until it's free (a few
	// seconds at most, the newest line per person), so with two people talking neither is dropped
	if (to && named_busy(to, now))
	{
		trace_bot(to)
		trace_add(g_TrDecision, charsmax(g_TrDecision), defer_line(id, to, team, typed) ? "named busy, waits" : "named busy")
		return
	}
	new lv = get_pcvar_num(g_pLevel)
	// (gm_botchat 3: the bots' own chat doesn't crowd out answers to people; spamming() still holds)
	new bool:must = for_bots(id, msg, to, typed, team)
	if (!must && ((lv < 3 && rate_capped(now) && !(g_JailMode && g_JailTo)) || (!to && now < g_NextHeard)))
	{
		trace_add(g_TrDecision, charsmax(g_TrDecision), "rate")
		return
	}
	if (!section[0])
		copy(section, charsmax(section), to ? "r_named" : "r_ack")
	// someone who sounded really down a moment ago: no trash talk back at them at all, even if
	// they're throwing it (the act drops for a few minutes)
	if (distressed(id) && (toxic_section(section) || equal(section, "r_trash") || equal(section, "r_noob") || equal(section, "r_ez")
		|| equal(section, "r_tease") || equal(section, "r_crude")))
	{
		trace_add(g_TrSection, charsmax(g_TrSection), section)
		trace_add(g_TrDecision, charsmax(g_TrDecision), "distress, no trash talk")
		return
	}

	new Float:chance, who, Float:second
	reply_style(section, chance, who, second)
	// who it's about: the bot that killed them or that they just killed, the one that got the kill
	new prefer = to
	if (!prefer && who == WHO_INVOLVED)
	{
		if (g_KillerOf[id] && now - g_KillerOfAt[id] < 15.0 && is_user_bot(g_KillerOf[id]))
			prefer = g_KillerOf[id]
		else if (g_VictimOf[id] && now - g_VictimOfAt[id] < 15.0 && is_user_bot(g_VictimOf[id]))
			prefer = g_VictimOf[id]
	}
	else if (!prefer && who == WHO_KILLER)
	{
		if (g_KillerOf[id] && now - g_KillerOfAt[id] < 10.0 && is_user_bot(g_KillerOf[id]))
			prefer = g_KillerOf[id]
		else if (g_LastBotKiller && now - g_LastBotKillAt < 6.0)
			prefer = g_LastBotKiller
		// "nice round", "good round" with nobody's kill to thank: the team answers ("gj all")
		else if (word_in(msg, "round") || word_in(msg, "all") || word_in(msg, "guys") || word_in(msg, "team"))
		{
			copy(section, charsmax(section), "r_round_gj")
			reply_style(section, chance, who, second)
		}
		else
			chance *= 0.3          // "nice" about nothing in particular
	}
	// how it lands (gm_people remembers): praise, thanks, a greeting, a laugh, an insult, an
	// accusation; said to everyone, a greeting or a gg warms everyone a little
	note_feeling(id, prefer, section)
	note_grudge(id, to, msg, section)
	// busy fighting: someone else answers
	if (prefer && prefer != to && in_combat(prefer))
		prefer = 0
	if (to)
		chance = floatmax(chance, 0.85)
	// the chat level: a line to everyone at gm_botchat 3 nearly always gets answers, from several
	// (words for several people, "guys", "everyone", "you all", make it a line to the lobby too)
	new bool:group = !to && (group_section(section) || crowd_words(msg))
	heard_level(section, group, chance, second)
	// ("anyone", "someone": the first one or two)
	if (!to && !group && anyone_words(msg) && lv >= 3)
	{
		chance = floatmax(chance, 0.9)
		second = floatmax(second, 0.5)
	}
	if (to)
		second = 0.0

	// the more they've answered lately, the less they answer now
	if (now - g_HeardRunAt > 45.0)
		g_HeardRun = 0
	// (gm_botchat 3: a line to everyone isn't damped; spamming() above still stops a flood)
	chance /= 1.0 + (to ? 0.2 : lv >= 3 ? (group ? 0.0 : 0.08) : lv == 1 ? 0.8 : 0.6) * float(g_HeardRun)
	// at personality 0 they still answer when spoken to, at 200 a bit more
	chance *= 0.6 + 0.4 * personality()
	// trash talk back is capped like any other (rude bots off), and the lobby's mood counts
	chance *= floatmin(mood_factor(section), 1.3)
	// your friends in the game: what you type gets answered more
	if (friends_here_for(id))
		chance *= 1.4
	// (Chatty: a line to a bot by name gets that bot's answer, or a teammate's if it can't be seen;
	// a line to everyone gets answers)
	if ((to || group) && lv >= 3)
		chance = floatmax(chance, 0.97)
	// (said to the warden: he answers)
	new bool:sure = g_JailMode && g_JailTo && to == g_JailTo
	trace_add(g_TrSection, charsmax(g_TrSection), section)
	if (!must && !sure && random_float(0.0, 1.0) > floatmin(chance, lv >= 3 ? 0.97 : 0.95))
	{
		trace_add(g_TrDecision, charsmax(g_TrDecision), "chance")
		return
	}

	// (the bots answering an earlier line don't count here)
	g_RespSkip = 0
	new bot = responder(id, prefer, who, team)
	trace_bot(bot)
	if (!answer(bot, section, id, team, 0.0) && !(must && answer_soon(bot ? bot : talker_mate(id), to ? "r_named" : "r_ack", id, team, 0.0)))
	{
		trace_add(g_TrDecision, charsmax(g_TrDecision), "no line")
		return
	}
	trace_add(g_TrDecision, charsmax(g_TrDecision), "reply")
	g_HeardRun++
	g_HeardRunAt = now
	g_NextHeard = now + (lv >= 3 ? random_float(0.8, 1.6) : random_float(2.0, 4.0))
	g_NamedNext[bot] = now + random_float(3.0, 6.0)
	g_RespSkip = 1 << (bot & 31)
	g_GroupLine++
	g_GroupLineAt = now
	g_LastJoinBot = bot
	// others join in ("gg", "hi", and at gm_botchat 3 most lines to everyone): each a moment after
	// the one before (1.5-4 s), each its own line; none starts a thread
	new more = (second > 0.0) ? group_more(second) : 0
	if (!group && more > 1)
		more = 1
	new Float:at = 0.0
	for (new k = 0; k < more; k++)
	{
		at += random_float(1.5, 4.0)
		set_task(at, "task_group_join", 0, fmt("%d %d %s %d %d", id, team, section, g_GroupLine, k ? 0 : bot), 48)
	}
	if (more)
		trace_add(g_TrDecision, charsmax(g_TrDecision), fmt("+%d", more))
	// and now and then the first one answers back once the others are in
	// (not after real bad news: the banter back reads as laughing it off)
	if (more && lv >= 3 && !solemn_section(section) && random_float(0.0, 1.0) < 0.3)
		set_task(at + random_float(3.5, 6.0), "task_banter_join", 0, fmt("%d %d %d", bot, team, g_GroupLine), 24)
}

// The first bot answering the last one who joined in (gm_botchat 3), if the chat's still on that line
public task_banter_join(const data[])
{
	new a[4], b[4], c[8]
	parse(data, a, charsmax(a), b, charsmax(b), c, charsmax(c))
	new bot = str_to_num(a), bool:team = str_to_num(b) == 1
	if (g_GroupLine != str_to_num(c) || !is_user_connected(bot) || g_AiState[bot])
		return
	// the last bot that spoke, if it isn't this one
	new other = g_LastSpoke
	if (!other || other == bot || !is_user_connected(other) || !is_user_bot(other) || get_gametime() - g_LastSpokeAt > 8.0)
		return
	task_banter_back(fmt("%d %d %d", bot, other, team))
}

// Someone sounding really down: for five minutes no bot trash-talks them, the act drops; one
// bot (a warm one if there is) checks on them with a plain line ([r_distress]), never the model
distress_heard(id, bool:team)
{
	new Float:now = get_gametime()
	new bool:fresh = g_DistressUntil[id] < now
	g_DistressUntil[id] = now + 300.0
	trace_add(g_TrSection, charsmax(g_TrSection), "r_distress")
	if (!fresh || random_float(0.0, 1.0) > 0.8)
	{
		trace_add(g_TrDecision, charsmax(g_TrDecision), "distress quiet")
		return
	}
	g_RespSkip = 0
	g_GroupLine++
	new bot = responder(id, 0, WHO_ANY, team)
	trace_bot(bot)
	if (bot && answer(bot, "r_distress", id, team, random_float(1.0, 2.5), true))
		trace_add(g_TrDecision, charsmax(g_TrDecision), "distress")
	else
		trace_add(g_TrDecision, charsmax(g_TrDecision), "distress quiet")
}

// ---- smarter chat: a small local model writes answers to people -------------------------
// The app runs the model and sets gm_ai_url to "127.0.0.1:port" while it's ready ("" when
// not). Answers to people and thread lines go to it (POST /api/botchat/reply); a 200 with
// {"text": "..."} is what the bot types. Anything else, no answer within AI_TIMEOUT, or no
// sockets module: the written line picked as usual. Whether a bot answers at all is still
// decided here, so the model doesn't make bots chattier. Never blocks: a nonblocking socket
// polled every 0.1 s, one request per bot.

// What each personality is, for the model (same order as PERSONAS)
new const PERSONA_DESC[][] = { "friendly", "tryhard", "salty", "joker", "quiet", "new player", "chill", "old-timer",
	"kid", "english is not their first language", "hype", "zoomer", "streamer wannabe", "backseat gamer", "the team's caller",
	"half asleep", "blames themselves", "wholesome", "military roleplay", "meme lord", "anime fan", "brit",
	"conspiracy theorist", "parent who games after the kids are in bed", "esports wannabe", "foodie", "grammar nerd",
	"sees hackers everywhere", "lurker", "music fan", "stats nerd", "overconfident", "pacifist", "movement nerd", "map tourist",
	"yapper", "works in IT", "gym regular", "wants the admin", "trivia nerd", "patient coach", "pirate", "villain roleplay", "philosopher", "extreme 2000s gamer",
	"clutch hero, plays bold when last alive", "jokes about being a bot", "cowboy", "detective", "leetspeak",
	"awper, always wants the awp", "rusher, first out of spawn", "nade spammer", "lagger, blames the ping",
	"map voter, always wants rtv", "plays weird guns like shotguns and the tmp", "camper, holds one spot",
	"knifer, loves knife kills", "ninja, sneaky and quiet", "clan recruiter", "objective player, wants the bomb planted",
	"spray artist" }

ai_init()
{
	g_Sockets = bool:LibraryExists("sockets", LibType_Library)
	g_Regex = bool:LibraryExists("regex", LibType_Library)
	if (g_Regex)
		filter_init()
}

// Something said in chat, for the history the model sees (team: 0 everyone, 1 or 2 that team).
// to: who it was said to (0 everyone or the team, -1 whoever it names)
hist_add(id, const text[], team, to = 0, bool:voice = false)
{
	new name[32]
	get_user_name(id, name, charsmax(name))
	formatex(g_Hist[g_HistPos], charsmax(g_Hist[]), "%s: %s", name, text)
	g_HistTeam[g_HistPos] = team
	new h = g_HistPos
	model_name(id, g_HistWho[h], charsmax(g_HistWho[]))
	copy(g_HistText[h], charsmax(g_HistText[]), text)
	if (to < 0)
		to = named_in(id, text)
	if (to > 0 && to <= MaxClients && is_user_connected(to))
		model_name(to, g_HistTo[h], charsmax(g_HistTo[]))
	else
		copy(g_HistTo[h], charsmax(g_HistTo[]), team ? "team" : "all")
	g_HistDead[h] = !is_user_alive(id)
	g_HistBot[h] = is_user_bot(id) && id != g_TestAsker
	g_HistVoice[h] = voice
	g_HistRound[h] = g_RoundNo
	g_HistId[h] = id
	// (a person's small talk, kept past the ring for the model's [memory]: gm_botchat_banter.inc)
	if (!g_HistBot[h])
		banter_note(id, text)
	if (g_pAiModelLog && get_pcvar_num(g_pAiModelLog))
		log_to_file("botchat_ai.log", "CHAT %s%s>%s%s: %s", g_HistDead[h] ? "*DEAD* " : "", g_HistWho[h], g_HistTo[h], voice ? " (voice)" : "", text)
	g_HistPos = (g_HistPos + 1) % HIST
	if (g_HistCount < HIST)
		g_HistCount++
}

// gm_ai_url split into host and port; false when the model isn't there
bool:ai_target(host[], len, &port)
{
	if (!g_Sockets || !g_pAiUrl)
		return false
	new url[64]
	get_pcvar_string(g_pAiUrl, url, charsmax(url))
	trim(url)
	new colon = contain(url, ":")
	if (colon <= 0)
		return false
	port = str_to_num(url[colon + 1])
	url[colon] = 0
	copy(host, len, url)
	return port > 0 && port < 65536
}

// `src` as the inside of a JSON string: quotes, backslashes and control characters escaped;
// bytes past ascii as \u00XX, so the request is always valid JSON
json_add(out[], len, const src[])
{
	new k = strlen(out)
	for (new i = 0; src[i] && k < len - 7; i++)
	{
		new c = src[i] & 0xFF
		if (c == '"' || c == '\')
		{
			out[k++] = '\'
			out[k++] = c
		}
		else if (c == 10)
		{
			out[k++] = '\'
			out[k++] = 'n'
		}
		else if (c >= 0xC2 && c <= 0xF4 && utf8_run(src[i]) > 0)
		{
			// valid UTF-8 (a name with accents): as it is
			new n = utf8_run(src[i])
			// (never half a character at the end)
			if (k + n + 1 >= len - 1)
				break
			for (new j = 0; j <= n; j++)
				out[k++] = src[i + j] & 0xFF
			i += n
		}
		else if (c < 32 || c >= 127)
		{
			static const HEX[] = "0123456789abcdef"
			out[k++] = '\'
			out[k++] = 'u'
			out[k++] = '0'
			out[k++] = '0'
			out[k++] = HEX[c >> 4]
			out[k++] = HEX[c & 15]
		}
		else
			out[k++] = c
	}
	out[k] = 0
}

// A UTF-8 lead byte's continuation bytes, if they're all there (0: not valid UTF-8)
utf8_run(const s[])
{
	new c = s[0] & 0xFF
	new n = c >= 0xF0 ? 3 : c >= 0xE0 ? 2 : 1
	for (new j = 1; j <= n; j++)
		if ((s[j] & 0xC0) != 0x80)
			return 0
	return n
}

// "key": "value",
json_field(out[], len, const key[], const value[], bool:comma = true)
{
	// (no fmt here: callers may pass a fmt() result as the value)
	add(out, len, "^"")
	add(out, len, key)
	add(out, len, "^": ^"")
	json_add(out, len, value)
	add(out, len, comma ? "^", " : "^"")
}

// Ask the model for `bot`'s answer to `human`. `written` is the line it says otherwise.
// True when the request is on its way.
// The model writes the language this bot answers in (gm_ai_model_langs lists the ones it was
// taught; the rest get the written lines). A language whose distress lines aren't caught
// (lang_guard) never goes to the model, listed or not.
bool:ai_lang_ok(bot, human)
{
	new l = speak_lang(bot, human)
	new list[64]
	get_pcvar_string(g_pAiLangs, list, charsmax(list))
	if (!word_in(list, LS_LANG_CODE[l]) && !word_in(list, LS_LANG_DIR[l]))
		return false
	return lang_guard_ok(l)
}

// The language a model's reply is written in, read the way a player's line is (its letters, then
// the order tables' phrases and words); -1 when nothing in it tells ("ok", "gg", a name)
reply_lang(const text[])
{
	new low[192], folded[192]
	copy(low, charsmax(low), text)
	utf8_lower(low, charsmax(low))
	copy(folded, charsmax(folded), low)
	utf8_fold(folded, charsmax(folded))
	new l = detect_lang(0, low, folded)
	// (with nothing to go by, detect_lang says English: only English words make it English)
	static bool:pairs[PAIR_KEYS]
	line_pairs(low, pairs)
	if (l == 0 && lang_hits(low, 0, pairs) == 0)
		return -1
	return l
}

// The reply is in the language the bot answers in (`want`, speak_lang), or doesn't say which
bool:reply_lang_ok(want, const text[])
{
	new l = reply_lang(text)
	return l < 0 || l == want
}

// The model's line, for the banned-word filter: as it is, and (in another language) also as the
// order table puts it in English, so self-harm and the rest are seen there too
bool:banned_said(bot, const text[], cat[], len, bool:harsh)
{
	if (banned(text, cat, len, harsh))
		return true
	new l = speak_lang(bot, g_AiHuman[bot])
	if (l <= 0 || l >= LS_LANGS)
		return false
	new m[192]
	copy(m, charsmax(m), text)
	utf8_lower(m, charsmax(m))
	if (lang_latin(l))
		utf8_fold(m, charsmax(m))
	orders_translate(m, charsmax(m), l)
	normalize(m)
	return banned(m, cat, len, harsh)
}

bool:ai_ask(bot, human, const written[], const section[], bool:team, Float:extra, bool:thread)
{
	if (!ai_lang_ok(bot, human))
		return false
	// the trained model, when it's set up, in place of the app's
	if (model_on())
		return model_ask(bot, human, written, section, team, extra)
	new host[48], port
	if (!ai_target(host, charsmax(host), port) || g_AiState[bot] || !is_user_connected(human))
		return false
	new err
	new sock = socket_open(host, port, SOCKET_TCP, err, SOCK_NON_BLOCKING)
	if (sock <= 0)
		return false

	static body[2800]
	new name[32]
	body = "{"
	g_AiAction[bot][0] = 0
	get_user_name(bot, name, charsmax(name))
	json_field(body, charsmax(body), "bot", name)
	// the letter for the ones the app knows, else a few words
	new p = g_Persona[bot]
	// (a woman: said in words, which the app passes on as they are)
	if (bot_is_woman(bot))
		json_field(body, charsmax(body), "persona", fmt("a woman, %s", PERSONA_DESC[p]))
	else if (contain("ftsjqnockxbiduBDHLOS", fmt("%c", PERSONAS[p])) != -1)
		json_field(body, charsmax(body), "persona", fmt("%c", PERSONAS[p]))
	else
		json_field(body, charsmax(body), "persona", PERSONA_DESC[p])
	new mood[8]
	mood_of(bot, human, mood, charsmax(mood))
	json_field(body, charsmax(body), "mood", contain(mood, "-") != -1 ? "tilted" : contain(mood, "+") != -1 ? "cocky"
		: contain(mood, "^^") != -1 ? "polite" : "normal")
	json_field(body, charsmax(body), "kind", thread ? "thread" : "reply")
	json_field(body, charsmax(body), "message", g_HumanMsg)
	get_user_name(human, name, charsmax(name))
	json_field(body, charsmax(body), "human", name)
	// who the bot is, how it knows them, what just happened to either of them, and what it
	// may be asked to do
	new info[160]
	traits_text(bot, info, charsmax(info))
	if (info[0])
		json_field(body, charsmax(body), "traits", info)
	relation_text(bot, human, info, charsmax(info))
	json_field(body, charsmax(body), "relation", info)
	// a friend made after a real player: the app tells the model it's a fictional character
	if (fictional_bot(bot))
		add(body, charsmax(body), "^"fictional^": true, ")
	// what it remembers of them: on a Career night what was said in the Locker room first
	// (gm_botchat_locker.inc), then other days (memory on); 3 at most, and what it calls them
	{
		new lines[3][144], nl = locker_memory(bot, human, lines, sizeof lines, charsmax(lines[]))
		new mem[200], nk[24], parts[2][100], np
		if (moments_ok() && mem_person(human) && people_memory_text(bot, human, mem, charsmax(mem)) == 1)
			np = explode_string(mem, "; ", parts, sizeof parts, charsmax(parts[]))
		if (nl + np > 0)
		{
			add(body, charsmax(body), "^"memory^": [")
			for (new k = 0; k < nl + np && k < 3; k++)
			{
				add(body, charsmax(body), k ? ", ^"" : "^"")
				json_add(body, charsmax(body), k < nl ? lines[k] : parts[k - nl])
				add(body, charsmax(body), "^"")
			}
			add(body, charsmax(body), "], ")
			if (nl)
				log_amx("[botchat] locker: the model's memory for %s has %d line(s) from the Locker room: %s", name, nl, lines[0])
		}
		locker_nick(bot, human, nk, charsmax(nk))
		if (nk[0] || (moments_ok() && mem_person(human) && people_nickname(bot, human, nk, charsmax(nk)) == 1))
			json_field(body, charsmax(body), "nickname", nk)
	}
	// "Bots can be rude" and the lobby's mood: with rude off the model teases at most
	add(body, charsmax(body), fmt("^"rude^": %s, ", rude_on() ? "true" : "false"))
	new lm = lobby_mood()
	json_field(body, charsmax(body), "lobby", lm == 2 ? "toxic" : lm == 0 ? "friendly" : "normal")
	add(body, charsmax(body), "^"events^": [")
	new Float:now = get_gametime(), ev[3], shown_ev
	for (new back = 1; back <= EVENTS && shown_ev < 3; back++)
	{
		new e = (g_EvPos - back + EVENTS * 2) % EVENTS
		if (!g_EvText[e][0] || now - g_EvAt[e] > 90.0)
			continue
		if (g_EvKiller[e] != bot && g_EvVictim[e] != bot && g_EvKiller[e] != human && g_EvVictim[e] != human)
			continue
		ev[shown_ev++] = e
	}
	// (oldest first)
	for (new k = shown_ev - 1; k >= 0; k--)
	{
		add(body, charsmax(body), k == shown_ev - 1 ? "^"" : ", ^"")
		json_add(body, charsmax(body), g_EvText[ev[k]])
		add(body, charsmax(body), "^"")
	}
	add(body, charsmax(body), "], ")
	if (ai_offers_actions(bot, human))
	{
		add(body, charsmax(body), "^"actions^": [^"follow^", ^"hold^", ^"come^"")
		if (g_SiteCount >= 2 || TrieKeyExists(g_PlaceAt, "b"))
			add(body, charsmax(body), ", ^"goto_a^", ^"goto_b^"")
		if (!match_like())
		{
			add(body, charsmax(body), ", ^"jump^", ^"crouch^"")
			if (!g_NoSprayNative && g_HumanBots)
				add(body, charsmax(body), ", ^"spray^"")
		}
		if (g_BuyMode && !g_NoDropNative && g_BotFun)
			add(body, charsmax(body), ", ^"drop^"")
		add(body, charsmax(body), "], ")
	}
	// the last chat lines the person could see, oldest first
	add(body, charsmax(body), "^"history^": [")
	new t = get_user_team(human), first = 1, shown
	// count back up to 8 visible lines
	new idx[8]
	for (new back = 0; back < g_HistCount && shown < 8; back++)
	{
		new i = (g_HistPos - 1 - back + HIST * 2) % HIST
		if (!g_HistTeam[i] || g_HistTeam[i] == t)
			idx[shown++] = i
	}
	for (new k = shown - 1; k >= 0; k--)
	{
		add(body, charsmax(body), first ? "^"" : ", ^"")
		json_add(body, charsmax(body), g_Hist[idx[k]])
		add(body, charsmax(body), "^"")
		first = 0
	}
	add(body, charsmax(body), "], ^"context^": {")
	// map, score and alive, then only what this answer is about (the app shows a few
	// extra keys, so nothing that doesn't matter here)
	new map[32], cmap[32]
	get_mapname(map, charsmax(map))
	casual_map(map, cmap, charsmax(cmap))
	json_field(body, charsmax(body), "map", cmap)
	new bt = get_user_team(bot)
	if (bt == 1 || bt == 2)
	{
		new us = g_Score[bt], them = g_Score[3 - bt]
		json_field(body, charsmax(body), "score", us > them ? fmt("%d %d us", us, them) : us < them ? fmt("%d %d them", them, us) : fmt("%d %d tied", us, them))
	}
	if (g_CtxPlace[0])
		json_field(body, charsmax(body), equal(section, "r_how") ? "killer_place" : equal(section, "r_bomb", 6) ? "bomb_place" : "enemy_place", g_CtxPlace)
	if (g_CtxWeapon[0])
		json_field(body, charsmax(body), "killer_weapon", g_CtxWeapon)
	if (g_CtxHs)
		add(body, charsmax(body), "^"headshot^": true, ")
	if (g_CtxCarrier[0])
		json_field(body, charsmax(body), "bomb_carrier", g_CtxCarrier)
	if (equal(section, "r_bomb_you"))
		add(body, charsmax(body), "^"human_has_bomb^": true, ")
	else if (equal(section, "r_bomb_me"))
		add(body, charsmax(body), "^"bot_has_bomb^": true, ")
	if (equal(section, "r_timeleft", 10) && get_timeleft() > 0)
		add(body, charsmax(body), fmt("^"timeleft_min^": %d, ", (get_timeleft() + 30) / 60))
	if (equal(section, "r_nextmap", 9))
	{
		new next[32]
		next_map(next, charsmax(next))
		if (next[0])
			json_field(body, charsmax(body), "nextmap", next)
	}
	if (contain(mood, "=") != -1)
		add(body, charsmax(body), "^"knows_human^": true, ")
	if (team)
		add(body, charsmax(body), "^"team_chat^": true, ")
	if (thread)
		json_field(body, charsmax(body), "topic", g_ThreadTopic[human])
	// the mode, the round, how many are left each side, and the bot's own health, gun, money
	if (g_ModeId[0])
		json_field(body, charsmax(body), "mode", g_ModeId)
	if (g_JailMode)
	{
		new role[96]
		jail_role(bot, role, charsmax(role))
		if (role[0])
			json_field(body, charsmax(body), "role", role)
	}
	json_field(body, charsmax(body), "phase", !is_user_alive(bot) ? "dead" : g_RoundOver ? "round over" : g_Freeze ? "freeze time" : "live")
	if (!teams_off() && (bt == 1 || bt == 2))
	{
		new us, them
		for (new i = 1; i <= MaxClients; i++)
			if (is_user_alive(i))
			{
				if (get_user_team(i) == bt)
					us++
				else if (get_user_team(i) == 3 - bt)
					them++
			}
		add(body, charsmax(body), fmt("^"alive_us^": %d, ^"alive_them^": %d, ", us, them))
	}
	if (is_user_alive(bot))
	{
		new gun[24]
		gun_text(bot, gun, charsmax(gun))
		add(body, charsmax(body), fmt("^"hp^": %d, ", get_user_health(bot)))
		if (gun[0])
			json_field(body, charsmax(body), "gun", gun)
	}
	if (g_BuyMode)
		add(body, charsmax(body), fmt("^"money^": %d, ", cs_get_user_money(bot)))
	add(body, charsmax(body), fmt("^"alive^": %s", is_user_alive(bot) ? "true" : "false"))
	add(body, charsmax(body), "}}")

	formatex(g_AiReq[bot], charsmax(g_AiReq[]), "POST /api/botchat/reply HTTP/1.1^r^nHost: %s:%d^r^nContent-Type: application/json^r^nContent-Length: %d^r^nConnection: close^r^n^r^n%s",
		host, port, strlen(body), body)
	g_AiSock[bot] = sock
	g_AiKind[bot] = 0
	g_AiState[bot] = 1
	g_AiSent[bot] = 0
	g_AiGot[bot] = 0
	g_AiResp[bot][0] = 0
	g_AiStart[bot] = get_gametime()
	g_AiUser[bot] = get_user_userid(bot)
	g_AiHuman[bot] = human
	g_AiHumanUser[bot] = get_user_userid(human)
	g_AiTeam[bot] = team
	g_AiExtra[bot] = extra
	g_AiRound[bot] = g_Round
	copy(g_AiFallback[bot], charsmax(g_AiFallback[]), written)
	copy(g_AiSection[bot], charsmax(g_AiSection[]), section)
	copy(g_AiAsked[bot], charsmax(g_AiAsked[]), g_HumanMsg)
	set_task(0.1, "task_ai_poll", TASK_AI + bot, _, _, "b")
	return true
}

// The answer no longer fits: the bot or the person left, or the round moved on
bool:ai_stale(bot)
{
	new human = g_AiHuman[bot]
	return !is_user_connected(bot) || get_user_userid(bot) != g_AiUser[bot] || !is_user_connected(human)
		|| get_user_userid(human) != g_AiHumanUser[bot] || (g_Round != g_AiRound[bot] && g_AiBanter[bot] != BANTER_TALK)
}

ai_close(bot)
{
	remove_task(TASK_AI + bot)
	if (g_AiState[bot] && g_AiSock[bot] > 0)
		socket_close(g_AiSock[bot])
	g_AiSock[bot] = 0
	g_AiState[bot] = 0
}

// Done with a request: the model's text, or the written line, typed in the time that's left
ai_finish(bot, const said[])
{
	new bool:stale = ai_stale(bot)
	ai_close(bot)
	if (stale)
		return
	new text[LANG_LINE], bool:raw = said[0] != 0
	copy(text, charsmax(text), raw ? said : g_AiFallback[bot])
	// (it was given an order while the model wrote: the newer one stands, and this line's moot)
	if (raw && g_AiAction[bot][0] && g_ReqAct[bot] && g_ReqSetAt[bot] > g_AiStart[bot])
	{
		g_AiAction[bot][0] = 0
		g_AiNParts[bot] = 0
		return
	}
	// the model said to do something too: the same yes or no as asking in chat; if it won't
	// or can't after all, it says that instead of what the model wrote
	if (raw && g_AiAction[bot][0])
	{
		new sec[24]
		new bool:did = ai_action(bot, g_AiHuman[bot], g_AiAction[bot], sec, charsmax(sec))
		if (g_pAiModelLog && get_pcvar_num(g_pAiModelLog))
		{
			new bn[32]
			get_user_name(bot, bn, charsmax(bn))
			log_to_file("botchat_ai.log", "DO %s %s -> %s", bn, g_AiAction[bot], did ? "yes" : sec[0] ? sec : "no")
		}
		// (doing it, in words that say otherwise: the plain line for what it's doing)
		new bool:against = did && words_against(text, g_AiAction[bot])
		if (against)
		{
			req_section(g_ReqAct[bot], sec, charsmax(sec))
			g_AiNParts[bot] = 0
		}
		if (!did || against)
		{
			text[0] = 0
			raw = false
			g_CtxOther = g_AiHuman[bot]
			if (sec[0] && sec[0] != '-')
				pick_line(bot, sec, text, charsmax(text), true)
			g_CtxOther = 0
			copy(g_AiSection[bot], charsmax(g_AiSection[]), sec)
		}
	}
	g_AiAction[bot][0] = 0
	if (!text[0])
		return
	// the time already spent waiting counts as reading it. Said on the mic (gm_botvoice settles talk or type
	// now): a moment to answer, as people answer out loud, not the time typing it would take
	// (an answer to an order the model wrote: an ack as the written ones are - ahead in the voice queue, and
	// typed quickly when it's typed)
	new Float:spent = get_gametime() - g_AiStart[bot], Float:delay
	new bool:ack = ack_section(g_AiSection[bot])
	if (raw && voice_plan(bot, text, g_AiTeam[bot], speak_lang_quiet(bot, g_AiHuman[bot]), ack))
		delay = floatmax(g_AiExtra[bot] + speak_pause(bot) - spent, 0.1)
	else if (ack)
		delay = floatmax(g_AiExtra[bot] + typing_time(text, 0.3, 0.8) - spent, 0.1)
	else
		delay = floatmax(g_AiExtra[bot] + typing_time(text, 1.2, 3.0) - spent, 0.3)
	queue(bot, g_AiHuman[bot], text, 1, g_AiTeam[bot], delay, g_AiSection[bot], g_AiQuiet[bot], raw)
	if (!raw)
	{
		g_AiNParts[bot] = 0
		return
	}
	// (fmt 9) a story typed out: each later part after its own typing time
	new np = g_AiNParts[bot]
	g_AiNParts[bot] = 0
	for (new k = 0; k < np; k++)
	{
		delay += 0.5 + float(strlen(g_AiParts[bot][k])) * random_float(0.08, 0.13)
		queue(bot, g_AiHuman[bot], g_AiParts[bot][k], 1, g_AiTeam[bot], delay, g_AiSection[bot], true, true)
	}
	new lv = get_pcvar_num(g_pLevel)
	// someone heckles the story ("a goose? in ohio?"), the model writing it from the chat
	if (np && (equal(g_AiSection[bot], "r_story") || equal(g_AiSection[bot], "r_life")) && lv >= 2 && random_float(0.0, 1.0) < (lv >= 3 ? 0.55 : 0.25))
		set_task(delay + random_float(1.5, 3.0), "task_story_heckle", 0, fmt("%d %d %d", bot, g_AiTeam[bot] ? 1 : 0, g_AiHuman[bot]), 24)
	// a bot-to-bot exchange may go on: the other one answers back, less likely each time (gm_botchat 3)
	new other = g_AiHuman[bot]
	if (equal(g_AiSection[bot], "r_banter") && model_fmt() >= 9 && lv >= 3 && is_user_connected(other) && is_user_bot(other))
	{
		new d = max(g_BanterDepth[bot], 1)
		g_BanterDepth[bot] = 0
		static const Float:GO_ON[] = { 0.6, 0.45, 0.3 }
		if (d <= sizeof GO_ON && random_float(0.0, 1.0) < GO_ON[d - 1] * floatmin(personality(), 1.3))
			set_task(delay + random_float(1.2, 2.5), "task_banter_back", 0, fmt("%d %d %d %d", other, bot, g_AiTeam[bot] ? 1 : 0, d + 1), 24)
	}
}

// gm_botvoice will say this line on the mic (the choice made now and kept for it; an older gm_botvoice
// without botvoice_plan: no, it's timed as typed). lang: the line's language (LS_LANG_DIR's index).
// (ack: an answer to an order - gm_botvoice lets it go ahead of other waiting lines)
// (later: a later taker's answer to the same order - a pack phrase or typed, never a live line)
bool:voice_plan(bot, const text[], bool:team, lang, bool:ack = false, bool:later = false)
{
	if (g_NoVoicePlan || !LibraryExists("gm_botvoice", LibType_Library))
		return false
	new t[LANG_LINE]
	copy(t, charsmax(t), text)
	return botvoice_plan(bot, t, team ? 1 : 0, ack ? (later ? 2 : 1) : 0, LS_LANG_DIR[clamp(lang, 0, LS_LANGS - 1)]) != 0
}

// speak_lang() without touching what it notes for the line being styled (g_SpeakX)
speak_lang_quiet(id, other)
{
	new bool:x = g_SpeakX
	new l = speak_lang(id, other)
	g_SpeakX = x
	return l
}

// How many model asks are out right now (the bot-to-bot extras wait when it's busy)
model_busy()
{
	new n
	for (new i = 1; i <= MaxClients; i++)
		if (g_AiState[i])
			n++
	return n
}

// (fmt 9) After a story: another bot reacts to it ("did the goose at least frag"): "<teller> <team> <asker>"
public task_story_heckle(const data[])
{
	new a[4], b[4], c[4]
	parse(data, a, charsmax(a), b, charsmax(b), c, charsmax(c))
	new teller = str_to_num(a), bool:team = str_to_num(b) == 1, asker = str_to_num(c)
	new Float:now = get_gametime()
	if (!is_user_connected(teller) || !is_user_connected(asker) || !model_on() || model_busy() >= 2 || rate_capped(now))
		return
	cap_count(now)
	// (the bots already answering a line to everyone stay skipped)
	new oldskip = g_RespSkip
	g_RespSkip = oldskip | (1 << (teller & 31))
	new o = responder(asker, 0, WHO_ANY, team)
	g_RespSkip = oldskip
	if (!o || o == teller || g_AiState[o] || !can_answer(o, teller))
		return
	g_BanterDepth[o] = 1
	g_SecondModel = true
	answer(o, "r_banter", teller, team, 0.0, true)
	g_SecondModel = false
}

public task_ai_poll(task)
{
	new bot = task - TASK_AI
	if (!g_AiState[bot])
	{
		remove_task(task)
		return
	}
	if (ai_stale(bot))
	{
		ai_finish(bot, "")
		return
	}
	new sock = g_AiSock[bot]
	// (fmt 9: a story or a life story is longer to write, ~70 tokens: 1.5 s more for those)
	if (get_gametime() - g_AiStart[bot] > (g_AiKind[bot] ? model_wait() + ((model_fmt() >= 9 && (equal(g_AiSection[bot], "r_story")
		|| equal(g_AiSection[bot], "r_life"))) ? 1.5 : 0.0) : AI_TIMEOUT))
	{
		// (a second try that's too late: the first answer, repeat or not)
		if (g_AiKind[bot])
			model_done(bot, g_AiFirst[bot], g_AiFirst[bot][0] ? "model-late2" : "timeout")
		else
			ai_finish(bot, "")
		return
	}
	// connecting: send the request once the socket is ready
	if (g_AiState[bot] == 1)
	{
		if (!socket_is_writable(sock, 0))
			return
		new total = strlen(g_AiReq[bot])
		new n = socket_send(sock, g_AiReq[bot][g_AiSent[bot]], total - g_AiSent[bot])
		if (n < 0)
		{
			ai_finish(bot, "")
			return
		}
		g_AiSent[bot] += n
		if (g_AiSent[bot] >= total)
			g_AiState[bot] = 2
		return
	}
	// waiting: read what's there; the server closes the connection when it's done
	static chunk[512]
	while (socket_is_readable(sock, 0))
	{
		new n = socket_recv(sock, chunk, charsmax(chunk))
		if (n <= 0)
		{
			ai_parse(bot)
			return
		}
		chunk[min(n, charsmax(chunk))] = 0
		new room = charsmax(g_AiResp[]) - g_AiGot[bot]
		if (room <= 0)
		{
			ai_parse(bot)
			return
		}
		copy(g_AiResp[bot][g_AiGot[bot]], room, chunk)
		g_AiGot[bot] = strlen(g_AiResp[bot])
	}
	// everything the headers said is here (some servers keep the connection a moment)
	new body = contain(g_AiResp[bot], "^r^n^r^n")
	new cl = containi(g_AiResp[bot], "content-length:")
	if (body > 0 && cl > 0 && cl < body)
	{
		new want_len = str_to_num(g_AiResp[bot][cl + 15])
		if (g_AiGot[bot] - (body + 4) >= want_len)
			ai_parse(bot)
	}
}

// 200 with {"text": "..."}: the bot says it; anything else: the written line
ai_parse(bot)
{
	if (g_AiKind[bot])
	{
		model_parse(bot)
		return
	}
	static resp[1536]
	copy(resp, charsmax(resp), g_AiResp[bot])
	new said[128]
	if (equal(resp, "HTTP/1.", 7) && str_to_num(resp[9]) == 200)
	{
		new body = contain(resp, "^r^n^r^n")
		new at = body > 0 ? contain(resp[body], "^"text^"") : -1
		if (at >= 0)
		{
			new i = body + at + 6
			while (resp[i] && resp[i] != '"')
				i++
			if (resp[i] == '"')
				json_string(resp[i + 1], said, charsmax(said))
		}
		// what to do too, if anything (a name from the list it was given, nothing else)
		new act = body > 0 ? contain(resp[body], "^"action^"") : -1
		if (act >= 0)
		{
			new i = body + act + 8
			while (resp[i] && resp[i] != '"')
				i++
			if (resp[i] == '"')
				json_string(resp[i + 1], g_AiAction[bot], charsmax(g_AiAction[]))
			for (new k = 0; g_AiAction[bot][k]; k++)
				if (!isalpha(g_AiAction[bot][k]) && g_AiAction[bot][k] != '_')
					g_AiAction[bot][0] = 0
		}
	}
	clean_ai(said)
	// (the app's model too: nothing banned is ever said)
	new cat[12]
	if (said[0] && banned(said, cat, charsmax(cat), rude_on() && !distressed(g_AiHuman[bot])))
	{
		ai_hit(bot, cat, said)
		said[0] = 0
	}
	if (said[0] && (model_wrong(bot, said, 0) || model_wrong(bot, said, 1)))
	{
		model_unknown(bot, said)
		said[0] = 0
	}
	ai_finish(bot, said)
}

// A JSON string's text (after the opening quote), escapes undone; non-ascii dropped
json_string(const src[], out[], len)
{
	new k
	for (new i = 0; src[i] && src[i] != '"' && k < len; i++)
	{
		new c = src[i]
		if (c == '\' && src[i + 1])
		{
			new e = src[++i]
			switch (e)
			{
				case 'n', 'r', 't': c = ' '
				case 'u':
				{
					new v
					for (new h = 1; h <= 4 && src[i + h]; h++)
					{
						new d = src[i + h]
						v = v * 16 + (d >= '0' && d <= '9' ? d - '0' : d >= 'a' && d <= 'f' ? d - 'a' + 10 : d >= 'A' && d <= 'F' ? d - 'A' + 10 : 0)
					}
					i += 4
					c = v < 128 ? v : 0
				}
				default: c = e
			}
		}
		if (c >= 32 && c < 127)
			out[k++] = c
	}
	out[k] = 0
}

// What the model wrote, made safe to say: one line, no quotes or commands, not too long
clean_ai(text[])
{
	for (new i = 0; text[i]; i++)
		if (text[i] == '"')
			text[i] = 39
	trim(text)
	while (text[0] == '@' || text[0] == '/' || text[0] == '!' || text[0] == '.')
	{
		copy(text, 127, text[1])
		trim(text)
	}
	// (fmt 9: a life story or a one-message story may run to ~120)
	new cut = model_fmt() >= 9 ? 120 : 100
	if (strlen(text) > cut)
	{
		utf8_cut(text, cut)
		new sp = cut
		while (sp > 60 && text[sp] != ' ')
			sp--
		if (sp > 60)
			text[sp] = 0
	}
	trim(text)
}

// ---- the trained chat model (gm_ai_model) ---------------------------------------------
// Loner-Strike's own small model (Qwen3.5 0.8B, fine-tuned on pub chat), run by llama.cpp's
// llama-server next to the game. gm_ai_model "127.0.0.1:port" turns it on ("" is off, the
// default). It writes the same lines the app's model would (answers to people, threads);
// whether a bot answers at all is still decided above, so every chat setting holds as before.
// The prompt is built exactly as in training (chatty/gen/fmt.py build_prompt). gm_ai_model_fmt 7
// (run 7 and later): [game] [you] [team] [events] [memory] [chat] [card] [can], then "Name>To:"
// - [you] has its hp, armor and the order it's on ("doing: following ryan"), [team] the living
// each side, the round's time, teammates and the bomb, [can] the orders it can take from that
// person right now; gm_ai_model_fmt 6: the run 6b model's layout (no [team], [can] or hp).
// What comes back:
//  - "<do:hold> holding here" (run 7): the person asked for something heard_intents didn't catch,
//    and the model picked an order from [can]. It's checked against that list again, then asked
//    of the bot like any request (ai_action: the same yes or no, "1 sec" when it can't right now);
//    the model's words are said only when the bot does it. A tag not on the list: no order and
//    the written line, never the model's yes
//  - "<silent>": the bot says nothing (the model was taught to ignore bait that way)
//  - a line that reuses a word bots already said twice in the recent chat (or this bot in two of
//    its own last 3 lines): asked once more; if it still repeats, the written line
//  - rude off or a friendly lobby: a line insulting or gloating at someone gives way to the
//    written line (logged as rude_off)
//  - anything banned (filter_init): the written line instead, or nothing if that's banned
//    too; every hit is logged (logs/botchat_ai_hits.log) for the next round of training
//  - no answer in time (model_wait: gm_ai_model_wait at least, the model's own recent p90 +
//    0.5 s up to gm_ai_model_wait_max): the written line

// (the system line as trained: "cs 1.6 pub server, 2004. write the next chat line for the named
// player, in their voice, or <silent>.")
#define MODEL_PRE "<|im_start|>system^ncs 1.6 pub server, 2004. write the next chat line for the named player, in their voice, or <silent>.<|im_end|>^n<|im_start|>user^n"
// A bot friend made after a real player (botfriends.ini kind real): the model plays a fictional
// character with that personality only, and is told so, so it never claims anything about the
// real person (the user's rule, docs/notes/BotFriends.md)
#define MODEL_PRE_FICTION "<|im_start|>system^ncs 1.6 pub server, 2004. write the next chat line for the named player, in their voice, or <silent>. %s is a fictional character with this personality only: never claim anything about the real person the name comes from.<|im_end|>^n<|im_start|>user^n"

bool:fictional_bot(bot)
{
	return g_PeopleLib && bot >= 1 && bot <= MaxClients && is_user_connected(bot) && is_user_bot(bot) && people_friend_kind(bot) == 3
}

// The system line for `bot`'s prompt, added to body (the same for its warm and its asks, so the cache holds)
model_pre_add(body[], len, bot)
{
	if (!fictional_bot(bot))
	{
		json_add(body, len, MODEL_PRE)
		return
	}
	new me[32]
	model_name(bot, me, charsmax(me))
	json_add(body, len, fmt(MODEL_PRE_FICTION, me))
}
#define MODEL_POST "<|im_end|>^n<|im_start|>assistant^n<think>^n^n</think>^n^n"

// How long to wait for the model: the p90 of its recent answer times + 0.5 s, between
// gm_ai_model_wait (the floor; also the wait until 5 answers are in) and gm_ai_model_wait_max
// (a max at or below the floor turns this off: always gm_ai_model_wait)
Float:model_wait()
{
	new Float:lo = get_pcvar_float(g_pAiModelWait), Float:hi = get_pcvar_float(g_pAiModelWaitMax)
	if (hi <= lo || g_WaitN < 5)
		return lo
	new Float:s[WAIT_SAMPLES]
	for (new i = 0; i < g_WaitN; i++)
		s[i] = g_WaitT[i]
	// (insertion sort: 24 at most)
	for (new i = 1; i < g_WaitN; i++)
	{
		new Float:v = s[i], j = i - 1
		while (j >= 0 && s[j] > v)
		{
			s[j + 1] = s[j]
			j--
		}
		s[j + 1] = v
	}
	new Float:w = s[floatround(0.9 * float(g_WaitN - 1), floatround_ceil)] + 0.5
	return w < lo ? lo : w > hi ? hi : w
}

wait_sample(Float:t)
{
	g_WaitT[g_WaitPos] = t
	g_WaitPos = (g_WaitPos + 1) % WAIT_SAMPLES
	if (g_WaitN < WAIT_SAMPLES)
		g_WaitN++
}

bool:model_on()
{
	if (!g_Sockets || !g_Regex || !g_pAiModel)
		return false
	new url[64]
	get_pcvar_string(g_pAiModel, url, charsmax(url))
	return contain(url, ":") > 0
}

bool:model_target(host[], len, &port)
{
	new url[64]
	get_pcvar_string(g_pAiModel, url, charsmax(url))
	trim(url)
	new colon = contain(url, ":")
	if (colon <= 0)
		return false
	port = str_to_num(url[colon + 1])
	url[colon] = 0
	copy(host, len, url)
	return port > 0 && port < 65536
}

// The gun as the killfeed line in training says it ("ak", "m4", "deag", "shotty")
model_gun_say(const weapon[], out[], len)
{
	static const FROM[][] = { "ak47", "m4a1", "deagle", "awp", "mp5navy", "famas", "galil", "glock18", "usp", "m3", "xm1014",
		"scout", "p90", "mac10", "tmp", "aug", "sg552", "m249", "knife", "grenade", "elite", "fiveseven", "ump45", "p228", "sg550", "g3sg1" }
	static const TO[][] = { "ak", "m4", "deag", "awp", "mp5", "famas", "galil", "glock", "usp", "shotty", "shotty",
		"scout", "p90", "mac10", "tmp", "aug", "krieg", "para", "knife", "nade", "elites", "five seven", "ump", "p228", "auto", "auto" }
	out[0] = 0
	for (new i = 0; i < sizeof FROM; i++)
		if (equal(weapon, FROM[i]))
		{
			copy(out, len, TO[i])
			return
		}
	copy(out, len, weapon)
}

// The gun in the [you] line (and a teammate's in [team]), by its plain name ("ak47", "m4a1",
// "glock"), for the living; the dead keep the one they last had
public task_last_gun()
{
	if (!model_on())
		return
	for (new id = 1; id <= MaxClients; id++)
	{
		if (!is_user_alive(id))
			continue
		new weapons[32], num, primary, pistol
		get_user_weapons(id, weapons, num)
		for (new i = 0; i < num; i++)
		{
			if ((1 << weapons[i]) & PRIMARY_BITS)
				primary = weapons[i]
			else if ((1 << weapons[i]) & PISTOL_BITS)
				pistol = weapons[i]
		}
		new w = primary ? primary : pistol
		if (!w)
		{
			copy(g_LastGun[id], charsmax(g_LastGun[]), "knife")
			continue
		}
		new name[24]
		get_weaponname(w, name, charsmax(name))
		copy(g_LastGun[id], charsmax(g_LastGun[]), name[7])
		if (equal(g_LastGun[id], "glock18"))
			copy(g_LastGun[id], charsmax(g_LastGun[]), "glock")
		else if (equal(g_LastGun[id], "mp5navy"))
			copy(g_LastGun[id], charsmax(g_LastGun[]), "mp5")
		else if (equal(g_LastGun[id], "elite"))
			copy(g_LastGun[id], charsmax(g_LastGun[]), "elites")
	}
}

// The mode as training named it
model_mode(out[], len)
{
	new m[32]
	copy(m, charsmax(m), g_ModeId)
	if (!m[0] || equal(m, "classic") || equal(m, "match") || equal(m, "fun"))
		copy(out, len, "classic")
	else if (equal(m, "pistols") || equal(m, "deagle"))
		copy(out, len, "pistols")
	else if (equal(m, "csdm", 4))
		copy(out, len, "csdm")
	else if (equal(m, "gungame", 7))
		copy(out, len, "gungame")
	else if (equal(m, "kreedz"))
		copy(out, len, "kz")
	else if (equal(m, "scoutz"))
		copy(out, len, "awp")
	else
		copy(out, len, m)
}

bool:model_zombie()
{
	return equal(g_ModeId, "zombie") || equal(g_ModeId, "zp5") || equal(g_ModeId, "ze") || equal(g_ModeId, "basebuilder")
}

// a player's team as the prompt says it
model_team(id, out[], len)
{
	new t = get_user_team(id)
	if (model_zombie())
		copy(out, len, t == 2 ? "human" : t == 1 ? "zombie" : "spec")
	else
		copy(out, len, t == 2 ? "ct" : t == 1 ? "t" : "spec")
}

// The settings that aren't the default, as training wrote them ("lobby toxic, rude on")
model_settings(out[], len)
{
	out[0] = 0
	new m = lobby_mood()
	if (m != 1)
		add(out, len, m == 2 ? "lobby toxic, " : "lobby friendly, ")
	if (rude_on())
		add(out, len, "rude on, ")
	new st = get_cvar_num("gm_botstyle")
	if (st != 1)
	{
		static const SV[] = { 0, 4, 8, 9, 2, 3, 10, 5, 7, 6 }
		static const SN[][] = { "original", "newbie lobby", "mixed lobby", "lan party", "matchmaking", "veterans", "old-timers", "locked in", "gods", "hackers" }
		for (new i = 0; i < sizeof SV; i++)
			if (SV[i] == st)
				add(out, len, fmt("style %s, ", SN[i]))
	}
	new pers = g_pPersonality ? get_pcvar_num(g_pPersonality) : 100
	if (pers != 100)
		add(out, len, pers <= 25 ? "persona plain, " : pers <= 75 ? "persona mild, " : pers <= 175 ? "persona strong, " : "persona exaggerated, ")
	new ob = get_pcvar_num(g_pObey)
	if (ob != 1)
		add(out, len, ob == 0 ? "orders rarely, " : ob == 2 ? "orders mostly, " : "orders always, ")
	if (!dead_chat_on())
		add(out, len, "dead chat dead only, ")
	new l = strlen(out)
	if (l >= 2)
		out[l - 2] = 0
}

// [game] dust2 classic | ct 4 - t 7 | round 12 | live | 10 min left | lobby toxic
// The phase's [game] line (made once per phase: the same text for every bot until the next)
model_game_line(bot, out[], len)
{
	if (g_GameLineStamp != g_GameStamp)
	{
		model_game_line_now(g_GameLine, charsmax(g_GameLine))
		g_GameLineStamp = g_GameStamp
	}
	copy(out, len, g_GameLine)
	#pragma unused bot
}

model_game_line_now(out[], len)
{
	new map[32], m[24], mode[24]
	get_mapname(map, charsmax(map))
	new us = contain(map, "_")
	copy(m, charsmax(m), map[us > 0 ? us + 1 : 0])
	model_mode(mode, charsmax(mode))
	formatex(out, len, "[game] %s %s", m, mode)
	if (model_zombie())
		add(out, len, fmt(" ^xC2;^xB7; humans %d - zombies %d ^xC2;^xB7; round %d", g_Score[2], g_Score[1], max(g_RoundNo, 1)))
	else if (equal(mode, "classic") || equal(mode, "pistols") || equal(mode, "hns") || equal(mode, "deathrun"))
		add(out, len, fmt(" ^xC2;^xB7; ct %d - t %d ^xC2;^xB7; round %d", g_Score[2], g_Score[1], max(g_RoundNo, 1)))
	else if (equal(mode, "csdm") || equal(mode, "knife") || equal(mode, "awp"))
	{
		new top, best = -999
		for (new i = 1; i <= MaxClients; i++)
			if (is_user_connected(i) && get_user_frags(i) > best)
			{
				best = get_user_frags(i)
				top = i
			}
		if (top)
		{
			new tn[32]
			model_name(top, tn, charsmax(tn))
			add(out, len, fmt(" ^xC2;^xB7; top %s %d kills", tn, best))
		}
	}
	add(out, len, g_Freeze ? " ^xC2;^xB7; freeze" : g_RoundOver ? " ^xC2;^xB7; end" : " ^xC2;^xB7; live")
	new tl = get_timeleft()
	if (tl > 0)
		add(out, len, fmt(" ^xC2;^xB7; %d min left", (tl + 30) / 60))
	if (tl > 0 && tl < 180)
	{
		new next[32]
		next_map(next, charsmax(next))
		if (next[0])
			add(out, len, fmt(" ^xC2;^xB7; nextmap %s", next))
	}
	if (g_BombPlanted && !model_zombie())
		add(out, len, g_BombPlace[0] ? fmt(" ^xC2;^xB7; bomb planted %s", g_BombPlace) : " ^xC2;^xB7; bomb planted")
	new h
	time(h)
	if (h >= 0 && h < 5)
		add(out, len, " ^xC2;^xB7; late night")
	new st[128]
	model_settings(st, charsmax(st))
	if (st[0])
		add(out, len, fmt(" ^xC2;^xB7; %s", st))
}

// [you] ct, alive, m4a1, 3 kills 8 deaths, $1400, at long a
model_you_line(bot, out[], len)
{
	new team[8]
	model_team(bot, team, charsmax(team))
	new bool:alive = bool:is_user_alive(bot)
	formatex(out, len, "[you] %s, %s, %s", team, alive ? "alive" : "dead", g_LastGun[bot][0] ? g_LastGun[bot] : "knife")
	// (run 7: its health and armor)
	if (model_fmt() >= 7 && alive)
	{
		add(out, len, fmt(", %d hp", get_user_health(bot)))
		if (get_user_armor(bot) > 0)
			add(out, len, ", armor")
	}
	add(out, len, fmt(", %d kills %d deaths", max(get_user_frags(bot), 0), get_user_deaths(bot)))
	new mode[24]
	model_mode(mode, charsmax(mode))
	if (g_BuyMode && (equal(mode, "classic") || equal(mode, "pistols")))
		add(out, len, fmt(", $%d", cs_get_user_money(bot)))
	if (alive && !g_Freeze && !g_RoundOver && g_Place[bot][0])
		add(out, len, fmt(", at %s", g_Place[bot]))
	// (run 7: the order it took and is still on)
	new doing[96]
	if (model_fmt() >= 7 && alive && model_doing(bot, doing, charsmax(doing)))
		add(out, len, fmt(" ^xC2;^xB7; doing: %s", doing))
	else if (g_JailMode && alive)
	{
		jail_role(bot, doing, charsmax(doing))
		if (doing[0])
			add(out, len, fmt(" ^xC2;^xB7; doing: %s", doing))
	}
}

// The prompt layout (gm_ai_model_fmt)
model_fmt()
{
	return g_pAiModelFmt ? get_pcvar_num(g_pAiModelFmt) : 8
}

// What it's doing for someone, as training wrote it ("following ryan", "holding for ryan",
// "going b for ryan", "watching flank for ryan", "falling back for ryan", "coming to ryan");
// false when it's on its own
bool:model_doing(bot, out[], len)
{
	out[0] = 0
	new h = g_ReqFor[bot]
	if (!req_live(bot) || g_ReqWaitLive[bot] || h < 1 || h > MaxClients || !is_user_connected(h) || get_user_userid(h) != g_ReqForUser[bot])
		return false
	new hn[32]
	model_name(h, hn, charsmax(hn))
	switch (g_ReqAct[bot])
	{
		case I_FOLLOW: formatex(out, len, "following %s", hn)
		case I_HOLD: formatex(out, len, "holding for %s", hn)
		case I_COME: formatex(out, len, "coming to %s", hn)
		case I_GOTO:
		{
			switch (g_ReqArg[bot] & 0xFF)
			{
				case SPOT_A: formatex(out, len, "going a for %s", hn)
				case SPOT_B: formatex(out, len, "going b for %s", hn)
				case SPOT_FLANK: formatex(out, len, "watching flank for %s", hn)
				case SPOT_BACK: formatex(out, len, "falling back for %s", hn)
			}
		}
	}
	return out[0] != 0
}

// The modes where nobody is on a team, as training named them
bool:model_ffa()
{
	new mode[24]
	model_mode(mode, charsmax(mode))
	return teams_off() || equal(mode, "csdm") || equal(mode, "gungame") || equal(mode, "surf") || equal(mode, "kz")
		|| equal(mode, "knife") || equal(mode, "awp")
}

// [team] 3v2 alive | 1:05 left | Kat m4a1 80hp, Tibo ak47 30hp, Moe dead | bomb Tibo
// (run 7; false in free for all and for spectators): the living on each side, the round's
// time, up to 3 teammates (the living first), and who has the bomb (a T, on Classic)
bool:model_team_line(bot, out[], len)
{
	out[0] = 0
	new bt = get_user_team(bot)
	if (model_ffa() || (bt != 1 && bt != 2))
		return false
	new us, them
	for (new i = 1; i <= MaxClients; i++)
		if (is_user_alive(i))
		{
			new t = get_user_team(i)
			if (t == bt)
				us++
			else if (t == 3 - bt)
				them++
		}
	if (model_zombie())
	{
		// (humans are the CTs)
		formatex(out, len, "[team] %d humans vs %d zombies", bt == 2 ? us : them, bt == 2 ? them : us)
		return true
	}
	formatex(out, len, "[team] %dv%d alive", us, them)
	new mode[24]
	model_mode(mode, charsmax(mode))
	// (round 3) the score from its side: the model got "ct 4 - t 5" the wrong way round
	if (model_fmt() < 8 && (equal(mode, "classic") || equal(mode, "pistols") || equal(mode, "hns") || equal(mode, "deathrun")))
		add(out, len, fmt(" ^xC2;^xB7; us %d them %d", g_Score[bt], g_Score[3 - bt]))
	if (model_fmt() < 8)
		model_round_left(out, len)
	// teammates: the living first, then the dead, 3 at most
	new shown
	for (new pass = 0; pass < 2 && shown < 3; pass++)
		for (new i = 1; i <= MaxClients && shown < 3; i++)
		{
			if (i == bot || !is_user_connected(i) || get_user_team(i) != bt || (pass == 0) != bool:is_user_alive(i))
				continue
			new mn[32]
			model_name(i, mn, charsmax(mn))
			add(out, len, shown ? ", " : " ^xC2;^xB7; ")
			if (pass == 0)
				add(out, len, fmt("%s %s %dhp", mn, g_LastGun[i][0] ? g_LastGun[i] : "knife", get_user_health(i)))
			else
				add(out, len, fmt("%s dead", mn))
			shown++
		}
	// the bomb, for a T (not once it's planted: that's in [game])
	if (bt == 1 && equal(mode, "classic") && g_SiteCount && !g_BombPlanted)
	{
		new c = bomb_carrier(1)
		if (c == bot)
			add(out, len, " ^xC2;^xB7; bomb you")
		else if (c)
		{
			new cn[32]
			model_name(c, cn, charsmax(cn))
			add(out, len, fmt(" ^xC2;^xB7; bomb %s", cn))
		}
		else if (g_BombDropped)
			add(out, len, " ^xC2;^xB7; bomb dropped")
	}
	return true
}

// " · 1:05 left": what's left of a live round (Classic, Pistols, Hide and Seek)
model_round_left(out[], len)
{
	new mode[24]
	model_mode(mode, charsmax(mode))
	if (!g_Freeze && !g_RoundOver && g_RoundLiveAt > 0.0 && (equal(mode, "classic") || equal(mode, "pistols") || equal(mode, "hns")))
	{
		new left = floatround(get_cvar_float("mp_roundtime") * 60.0 - (get_gametime() - g_RoundLiveAt))
		if (left > 0)
			add(out, len, fmt(" ^xC2;^xB7; %d:%02d left", left / 60, left % 60))
	}
}

// (fmt 8) [game] dust2 classic | late night | lobby toxic, rude on: what stays the same all map
// (the cached start of every prompt, with [card] and [people])
model_game_static(out[], len)
{
	new map[32], m[24], mode[24]
	get_mapname(map, charsmax(map))
	new us = contain(map, "_")
	copy(m, charsmax(m), map[us > 0 ? us + 1 : 0])
	model_mode(mode, charsmax(mode))
	formatex(out, len, "[game] %s %s", m, mode)
	new h
	time(h)
	if (h >= 0 && h < 5)
		add(out, len, " ^xC2;^xB7; late night")
	new st[128]
	model_settings(st, charsmax(st))
	if (st[0])
		add(out, len, fmt(" ^xC2;^xB7; %s", st))
}

// (fmt 8) [round] round 12 | us 4 them 7 | live | 1:05 left | map 10 min left | bomb planted b
// the score from the bot's own side only ("ct 4 - t 7" read the wrong way round was run 7's
// commonest mistake)
model_round_line(bot, out[], len)
{
	new mode[24]
	model_mode(mode, charsmax(mode))
	new bt = get_user_team(bot)
	copy(out, len, "[round]")
	new bool:sep
	if (model_zombie())
	{
		add(out, len, fmt(" humans %d - zombies %d ^xC2;^xB7; round %d", g_Score[2], g_Score[1], max(g_RoundNo, 1)))
		sep = true
	}
	else if (equal(mode, "classic") || equal(mode, "pistols") || equal(mode, "hns") || equal(mode, "deathrun"))
	{
		add(out, len, fmt(" round %d", max(g_RoundNo, 1)))
		if (bt == 1 || bt == 2)
			add(out, len, fmt(" ^xC2;^xB7; us %d them %d", g_Score[bt], g_Score[3 - bt]))
		sep = true
	}
	else if (equal(mode, "csdm") || equal(mode, "knife") || equal(mode, "awp"))
	{
		new top, best = -999
		for (new i = 1; i <= MaxClients; i++)
			if (is_user_connected(i) && get_user_frags(i) > best)
			{
				best = get_user_frags(i)
				top = i
			}
		if (top)
		{
			new tn[32]
			model_name(top, tn, charsmax(tn))
			add(out, len, fmt(" top %s %d kills", tn, best))
			sep = true
		}
	}
	add(out, len, sep ? " ^xC2;^xB7; " : " ")
	add(out, len, g_Freeze ? "freeze" : g_RoundOver ? "end" : "live")
	if (!model_ffa() && (bt == 1 || bt == 2) && !model_zombie())
		model_round_left(out, len)
	// (the map's time only near its end: every token here is read on every ask)
	new tl = get_timeleft()
	if (tl > 0 && (tl + 30) / 60 <= 5)
		add(out, len, fmt(" ^xC2;^xB7; map %d min left", (tl + 30) / 60))
	if (tl > 0 && tl < 180)
	{
		new next[32]
		next_map(next, charsmax(next))
		if (next[0])
			add(out, len, fmt(" ^xC2;^xB7; nextmap %s", next))
	}
	if (g_BombPlanted && !model_zombie())
		add(out, len, g_BombPlace[0] ? fmt(" ^xC2;^xB7; bomb planted %s", g_BombPlace) : " ^xC2;^xB7; bomb planted")
}

// (fmt 8) The static start of `bot`'s prompt: [game], [card], [people] (each line ends in a newline)
model_static(bot, out[], len)
{
	new line[400]
	model_game_static(out, len)
	model_card_line(bot, line, charsmax(line))
	add(out, len, "^n")
	add(out, len, line)
	new idx[1]
	model_memory_line(bot, idx, 0, 0, line, charsmax(line), 1)
	if (line[0])
	{
		add(out, len, "^n")
		add(out, len, line)
	}
	add(out, len, "^n")
}

// [can] follow hold come a b flank back drop jump crouch spray (run 7): the orders this bot can
// take from this person right now, in the fixed order training used (chatty/gen/fmt.py can_tags):
// the same hard rules req_decide and bomb_request apply; whether it says yes is still theirs
bool:model_can_line(bot, human, out[], len)
{
	out[0] = 0
	new mode[24]
	model_mode(mode, charsmax(mode))
	if (!equal(mode, "classic") && !equal(mode, "pistols"))
		return false
	if (!human || !is_user_connected(human) || !ai_offers_actions(bot, human))
		return false
	new bool:match = match_like(), bool:spray = !match && !g_NoSprayNative && g_HumanBots
	copy(out, len, "[can]")
	if (g_BombPlanted)
	{
		if (get_user_team(bot) == 2)
			add(out, len, " defuse")
		if (spray)
			add(out, len, " spray")
		return out[5] != 0
	}
	if (user_has_weapon(bot, CSW_C4))
	{
		if (g_SiteCount)
			add(out, len, " plant bomb")
		if (spray)
			add(out, len, " spray")
		return out[5] != 0
	}
	new bool:alive = alive_asker(human)
	if (alive)
		add(out, len, " follow")
	add(out, len, " hold")
	if (alive)
		add(out, len, " come")
	if (g_ReqFor[bot] == human && req_live(bot))
		add(out, len, " free")
	if (g_SiteCount >= 2 || TrieKeyExists(g_PlaceAt, "b"))
		add(out, len, " a b")
	add(out, len, " flank back")
	if (equal(mode, "classic") && g_BuyMode && !g_NoDropNative && g_BotFun && bot_primary(bot))
		add(out, len, " drop")
	if (!match)
		add(out, len, " jump crouch")
	if (spray)
		add(out, len, " spray")
	return true
}

// A primary weapon in its hands (what "drop" gives away)
bool:bot_primary(bot)
{
	new weapons[32], num
	get_user_weapons(bot, weapons, num)
	for (new i = 0; i < num; i++)
		if ((1 << weapons[i]) & PRIMARY_BITS)
			return true
	return false
}

// [events] the 3 most relevant kills (to this bot, then to whoever it's talking to), oldest first
model_events_line(bot, to, out[], len)
{
	new Float:now = get_gametime(), me[32], tn[32]
	model_name(bot, me, charsmax(me))
	if (to)
		model_name(to, tn, charsmax(tn))
	new idx[EVENTS], Float:rel[EVENTS], n
	for (new back = EVENTS; back >= 1; back--)
	{
		new e = (g_EvPos - back + EVENTS * 2) % EVENTS
		if (!g_EvText[e][0] || !g_EvKName[e][0] || now - g_EvAt[e] > 120.0)
			continue
		// (only what's about this bot or whoever it answers: the rest is long and rarely matters)
		if (!equal(g_EvKName[e], me) && !equal(g_EvVName[e], me) && !(to && (equal(g_EvKName[e], tn) || equal(g_EvVName[e], tn))))
			continue
		idx[n] = e
		rel[n] = ((equal(g_EvKName[e], me) || equal(g_EvVName[e], me)) ? 2.0 : 0.0) + ((to && (equal(g_EvKName[e], tn) || equal(g_EvVName[e], tn))) ? 1.0 : 0.0) + float(n) / 100.0
		n++
	}
	// the top 3 by relevance, in the order they happened
	new bool:keep[EVENTS], kept
	while (kept < 2 && kept < n)
	{
		new best = -1
		for (new i = 0; i < n; i++)
			if (!keep[i] && (best < 0 || rel[i] > rel[best]))
				best = i
		keep[best] = true
		kept++
	}
	copy(out, len, "[events] ")
	new first = 1, bt = get_user_team(bot)
	// what it or its team last saw of the other side, as training wrote it ("Tibo saw 2 t at long a
	// (5s ago)"): what "where are they" and callouts go by
	new sight[96]
	model_sighting(bot, sight, charsmax(sight))
	for (new i = 0; i < n; i++)
	{
		if (!keep[i])
			continue
		new e = idx[i]
		if (!first)
			add(out, len, " ^xC2;^xB7; ")
		first = 0
		add(out, len, fmt("%s killed %s (%s%s)", g_EvKName[e], g_EvVName[e], g_EvGun[e], g_EvHs[e] ? " hs" : ""))
		// where: the killer and victim know, and the victim's team (radar)
		if (g_EvPlace[e][0] && (equal(g_EvKName[e], me) || equal(g_EvVName[e], me) || g_EvVTeam[e] == bt))
			add(out, len, fmt(" at %s", g_EvPlace[e]))
	}
	if (sight[0])
	{
		if (!first)
			add(out, len, " ^xC2;^xB7; ")
		first = 0
		add(out, len, sight)
	}
	if (first)
		add(out, len, "-")
}

// "Tibo saw 1 ct at long a (5s ago)": this bot's own last sight of an enemy (30 s), else its
// team's (25 s) and who saw it; "" when there's nothing that fresh
model_sighting(bot, out[], len)
{
	out[0] = 0
	new bt = get_user_team(bot)
	if ((bt != 1 && bt != 2) || !callouts_ok())
		return
	new Float:now = get_gametime(), who, n = 1, place[32], Float:at
	if (now - g_BotSawAt[bot] < 30.0 && g_BotSawPlace[bot][0])
	{
		who = bot
		copy(place, charsmax(place), g_BotSawPlace[bot])
		at = g_BotSawAt[bot]
	}
	else if (now - g_SeenAt[bt] < 25.0 && g_SeenPlace[bt][0] && g_SeenBy[bt] && is_user_connected(g_SeenBy[bt]) && get_user_team(g_SeenBy[bt]) == bt)
	{
		who = g_SeenBy[bt]
		n = max(g_SeenN[bt], 1)
		copy(place, charsmax(place), g_SeenPlace[bt])
		at = g_SeenAt[bt]
	}
	if (!who)
		return
	new wn[32]
	model_name(who, wn, charsmax(wn))
	formatex(out, len, "%s saw %d %s at %s (%ds ago)", wn, n, bt == 1 ? "ct" : "t", place, floatround(now - at))
}

// The chat this bot could see, as indexes into the ring, oldest first
model_visible(bot, idx[HIST])
{
	new n, bt = get_user_team(bot), bool:alive = bool:is_user_alive(bot), bool:deadonly = !dead_chat_on()
	new tmp[HIST]
	for (new back = 0; back < g_HistCount; back++)
	{
		new i = (g_HistPos - 1 - back + HIST * 2) % HIST
		if (g_HistTeam[i] && g_HistTeam[i] != bt)
			continue
		// "Dead bots' chat: only the dead": the living don't see what the dead said
		if (deadonly && alive && g_HistDead[i])
			continue
		tmp[n++] = i
	}
	for (new k = 0; k < n; k++)
		idx[k] = tmp[n - 1 - k]
	return n
}

new Regex:g_RxPromise
// sexual innuendo the crude list misses ("small enough for ur gun", "bend over", "thats what she said"): with g_RxCrude and the
// banned list's sexual words, nothing of it from, to or in front of a bot whose made-up life is under 18 (minor_unsafe)
new Regex:g_RxMinorSex, Regex:g_RxMinorSex2
// things from after the bots' time ("cs2", "discord", "fortnite"): the model's line gives way to the written one
// (both models were caught claiming to play CS2; the newer-things data never covered game names)
new Regex:g_RxEra
bool:model_promise(const text[])
{
	new ret
	return g_RxPromise > REGEX_NO_MATCH && regex_match_c(text, g_RxPromise, ret) > 0
}

// [memory] with: Kat>you, you>team | you said: "..." | promised: ... | grudge: kRoN (killed you 3x this map) | friend: Tibo
model_memory_line(bot, const idx[], n, window, out[], len, what = 0, human = 0)
{
	new me[32]
	model_name(bot, me, charsmax(me))
	copy(out, len, what == 1 ? "[people] " : "[memory] ")
	new parts
	if (what == 1)
		n = 0
	// with: who talked to it, who it talked to (newest first, 3 at most)
	new w[3][40], nw
	for (new k = n - 1; k >= max(0, n - 8) && nw < 3; k--)
	{
		new i = idx[k], item[40]
		item[0] = 0
		if (equal(g_HistTo[i], me) && !equal(g_HistWho[i], me))
			formatex(item, charsmax(item), "%s>you", g_HistWho[i])
		else if (equal(g_HistWho[i], me) && !equal(g_HistTo[i], me))
			formatex(item, charsmax(item), "you>%s", g_HistTo[i])
		if (!item[0])
			continue
		new bool:dup
		for (new j = 0; j < nw; j++)
			if (equal(w[j], item))
				dup = true
		if (!dup)
			copy(w[nw++], charsmax(w[]), item)
	}
	if (nw && what == 0)
	{
		add(out, len, "with: ")
		for (new j = 0; j < nw; j++)
			add(out, len, fmt("%s%s", j ? ", " : "", w[j]))
		parts++
	}
	// what it said before the chat window, the last 2
	new said[2], ns
	for (new k = n - window - 1; k >= 0 && ns < 2; k--)
		if (equal(g_HistWho[idx[k]], me))
			said[ns++] = idx[k]
	if (ns)
	{
		add(out, len, parts++ ? " ^xC2;^xB7; you said: " : "you said: ")
		for (new j = ns - 1; j >= 0; j--)
			add(out, len, fmt("%s^"%s^"", j == ns - 1 ? "" : " / ", g_HistText[said[j]]))
	}
	// promises from this round or the last
	new pr[2], np
	for (new k = n - 1; k >= 0 && np < 2; k--)
	{
		new i = idx[k]
		if (g_RoundNo - g_HistRound[i] > 1 || !model_promise(g_HistText[i]))
			continue
		if (equal(g_HistWho[i], me) || equal(g_HistTo[i], me))
			pr[np++] = i
	}
	if (np)
	{
		add(out, len, parts++ ? " ^xC2;^xB7; promised: " : "promised: ")
		for (new j = np - 1; j >= 0; j--)
		{
			new i = pr[j]
			if (j != np - 1)
				add(out, len, " / ")
			if (equal(g_HistWho[i], me))
			{
				if (equal(g_HistTo[i], "all") || equal(g_HistTo[i], "team"))
					add(out, len, fmt("you: ^"%s^"", g_HistText[i]))
				else
					add(out, len, fmt("you>%s: ^"%s^"", g_HistTo[i], g_HistText[i]))
			}
			else
				add(out, len, fmt("%s>you: ^"%s^"", g_HistWho[i], g_HistText[i]))
		}
	}
	// grudges: who killed it twice or more this map, an old rival; a friend who's here
	new g[96], ng, friend[32]
	for (new o = 1; o <= MaxClients && ng < 2 && what != 2; o++)
	{
		if (o == bot || !is_user_connected(o))
			continue
		new on[32]
		model_name(o, on, charsmax(on))
		if (g_KilledBy[o][bot] >= 2)
		{
			add(g, charsmax(g), fmt("%s%s (killed you %dx this map)", ng ? ", " : "", on, g_KilledBy[o][bot]))
			ng++
		}
		else if (g_PeopleLib && people_match(bot, o, "rival", "=", "1") == 1)
		{
			add(g, charsmax(g), fmt("%s%s (old rival on this server)", ng ? ", " : "", on))
			ng++
		}
		else if (!friend[0] && g_PeopleLib && people_match(bot, o, "rel", ">=", "2") == 1)
			copy(friend, charsmax(friend), on)
	}
	if (ng)
		add(out, len, fmt("%sgrudge: %s", parts++ ? " ^xC2;^xB7; " : "", g))
	if (friend[0])
		add(out, len, fmt("%sfriend: %s", parts++ ? " ^xC2;^xB7; " : "", friend))
	// what it remembers of the person it's answering: on a Career night what was said in the
	// Locker room first (gm_botchat_locker.inc), then other days (gm_people's moments: the 2
	// strongest), 3 at most; and what it calls them. Other days' are left out with memory off
	if (what != 1 && human && is_user_connected(human))
	{
		new mem[400], pm[200], nk[24]
		new nl = locker_memory_text(bot, human, mem, charsmax(mem))
		new bool:mo = moments_ok() && mem_person(human)
		if (mo && people_memory_text(bot, human, pm, charsmax(pm)) == 1)
		{
			if (nl >= 2)
			{
				// (one of other days' at most beside two from the Locker room)
				new cut = contain(pm, "; ")
				if (cut != -1)
					pm[cut] = 0
			}
			if (nl < 3)
				add(mem, charsmax(mem), fmt("%s%s", mem[0] ? "; " : "", pm))
		}
		if (mem[0])
			add(out, len, fmt("%sremembers: %s", parts++ ? " ^xC2;^xB7; " : "", mem))
		if (nl)
			log_amx("[botchat] locker: the model's [memory] for bot %d has %d line(s) from the Locker room", bot, nl)
		locker_nick(bot, human, nk, charsmax(nk))
		if (nk[0] || (mo && people_nickname(bot, human, nk, charsmax(nk)) == 1))
			add(out, len, fmt("%scalls them: %s", parts++ ? " ^xC2;^xB7; " : "", nk))
	}
	// (fmt 8 leaves an empty [people] / [memory] line out)
	if (!parts)
	{
		if (what)
			out[0] = 0
		else
			add(out, len, "-")
	}
}

// A trait's value as people.ini names it ("" when gm_people isn't there)
model_trait(bot, const key[], out[], len)
{
	out[0] = 0
	if (!g_PeopleLib)
		return
	static const KEYS[][] = { "warmth", "ego", "temper", "talk", "humor", "age", "skill", "region", "style" }
	static const VALS[][] = { "cold neutral warm", "humble normal showoff", "chill normal tilty", "silent quiet normal chatty spammer",
		"none dry goofy troll", "kid teen adult old", "newbie average good pro", "us uk de se pl ru br fr nl es au fi dk",
		"rusher roamer lurker careful camper awper knifer nader ninja objective weirdgun" }
	for (new k = 0; k < sizeof KEYS; k++)
	{
		if (!equal(key, KEYS[k]))
			continue
		new v = people_get(bot, key)
		if (v < 0)
			return
		new words[96], word[16], rest[96]
		copy(words, charsmax(words), VALS[k])
		for (new i = 0; i <= v; i++)
		{
			strtok(words, word, charsmax(word), rest, charsmax(rest), ' ')
			copy(words, charsmax(words), rest)
		}
		copy(out, len, word)
		return
	}
}

// A woman (gm_people's people_get "woman", by the Bots page's Men / Women slider); a man without gm_people
bool:bot_is_woman(bot)
{
	return g_PeopleLib && people_get(bot, "woman") == 1
}

// A number from the name, so the bits of a card that were rolled stay the same
model_hash(bot)
{
	new name[32], h = 7
	model_name(bot, name, charsmax(name))
	for (new i = 0; name[i]; i++)
		h = (h * 31 + name[i]) & 0xFFFFFF
	return h
}

// [card] Rocco: salty | cold tilty | us roamer | music/cz | short | mood tilted
model_card_line(bot, out[], len)
{
	new me[32], arch[32]
	model_name(bot, me, charsmax(me))
	if (g_PeopleLib)
		people_arch(bot, arch, charsmax(arch))
	if (!arch[0])
		copy(arch, charsmax(arch), "average_joe")
	replace_all(arch, charsmax(arch), "_", " ")
	// (a woman's "dad gamer" / "dad after work" reads "mom gamer", as the training data's womanize() writes it)
	if (bot_is_woman(bot))
		replace_word(arch, charsmax(arch), "dad", "mom")
	new tr[9][12]
	static const KEYS[][] = { "warmth", "ego", "temper", "humor", "talk", "age", "skill", "region", "style" }
	for (new k = 0; k < sizeof KEYS; k++)
		model_trait(bot, KEYS[k], tr[k], charsmax(tr[]))
	new traits[96]
	for (new k = 0; k < 4; k++)
		if (tr[k][0] && !equal(tr[k], "neutral") && !equal(tr[k], "normal") && !equal(tr[k], "none"))
			add(traits, charsmax(traits), fmt("%s%s", traits[0] ? " " : "", tr[k]))
	if (tr[4][0] && !equal(tr[4], "normal"))
		add(traits, charsmax(traits), fmt("%s%s", traits[0] ? " " : "", tr[4]))
	if (tr[5][0] && !equal(tr[5], "adult"))
		add(traits, charsmax(traits), fmt("%s%s", traits[0] ? " " : "", tr[5]))
	if (tr[6][0] && !equal(tr[6], "average"))
		add(traits, charsmax(traits), fmt("%s%s", traits[0] ? " " : "", tr[6]))
	new reg[24]
	copy(reg, charsmax(reg), tr[7][0] ? tr[7] : "us")
	static const NAT_R[][] = { "ru", "br", "pl", "de", "se", "es" }
	static const NAT_W[][] = { "davai/blya", "kkkk/vlw", "kurwa", "scheisse", "fan", "jajaja" }
	for (new i = 0; i < sizeof NAT_R; i++)
		if (equal(reg, NAT_R[i]))
			add(reg, charsmax(reg), fmt(" (%s)", NAT_W[i]))
	new h1[16], h2[16]
	if (g_PeopleLib)
	{
		people_hobby(bot, 0, h1, charsmax(h1))
		people_hobby(bot, 1, h2, charsmax(h2))
	}
	// typing: as the card's typing line reads once the obvious is left out
	new typ[64], hash = model_hash(bot)
	if (equal(tr[4], "silent") || equal(tr[4], "quiet"))
		add(typ, charsmax(typ), "very short")
	if (equal(tr[5], "kid") || equal(tr[5], "teen"))
	{
		static const KIDT[][] = { "", "typos", "!!", "u/ur" }
		new t = hash % 4
		if (t)
			add(typ, charsmax(typ), fmt("%s%s", typ[0] ? ", " : "", KIDT[t]))
	}
	if (equal(tr[5], "old"))
		add(typ, charsmax(typ), fmt("%sfull-ish words", typ[0] ? ", " : ""))
	if (!equal(tr[7], "us") && !equal(tr[7], "uk") && !equal(tr[7], "au") && tr[7][0])
		add(typ, charsmax(typ), fmt("%snon-native", typ[0] ? ", " : ""))
	if (equal(tr[7], "uk") || equal(tr[7], "au"))
		add(typ, charsmax(typ), fmt("%smate", typ[0] ? ", " : ""))
	// mood: from how its map and the score are going (scenario.derive_mood)
	new k = get_user_frags(bot), d = get_user_deaths(bot), bt = get_user_team(bot), us, them
	if (bt == 1 || bt == 2)
	{
		us = g_Score[bt]
		them = g_Score[3 - bt]
	}
	new hr, mood[12]
	time(hr)
	new roll = (hash + g_RoundNo * 37) % 100
	if (hr >= 0 && hr < 5 && !equal(tr[2], "tilty") && roll < 40)
		copy(mood, charsmax(mood), "sleepy")
	else if (d >= k + 4 || them - us >= 4)
		copy(mood, charsmax(mood), equal(tr[2], "tilty") ? "tilted" : roll % 2 ? "annoyed" : "calm")
	else if (k >= d + 5 || us - them >= 4)
		copy(mood, charsmax(mood), equal(tr[1], "showoff") ? "cocky" : "happy")
	else if (g_Freeze && (equal(tr[4], "chatty") || equal(tr[4], "spammer")))
		copy(mood, charsmax(mood), "bored")
	else
		copy(mood, charsmax(mood), "calm")
	formatex(out, len, "[card] %s: %s ^xC2;^xB7; %s ^xC2;^xB7; %s %s ^xC2;^xB7; %s/%s ^xC2;^xB7; %s ^xC2;^xB7; mood %s", me, arch, traits[0] ? traits : "plain", reg,
		tr[8][0] ? tr[8] : "roamer", h1[0] ? h1 : "cz", h2[0] ? h2 : "music", typ[0] ? typ : "plain", mood)
	// its made-up life, so "how old r u" / "where u from" get the same answer every time ("26, seattle")
	// (a friend made after a real player: no made-up life, which would read as facts about that
	// person; the card says it's a fictional character instead)
	if (fictional_bot(bot))
		add(out, len, fmt(" ^xC2;^xB7; fictional character, personality only%s", bot_is_woman(bot) ? ", woman" : ""))
	else
	{
		new age, city[24], job[32]
		persona(bot, age, city, charsmax(city), job, charsmax(job))
		add(out, len, fmt(" ^xC2;^xB7; %d, %s, %s%s", age, city, job, bot_is_woman(bot) ? ", woman" : ""))
	}
	// (fmt 9) and the habit that shows when it talks ("blames lag for every death")
	if (model_fmt() >= 9)
	{
		new q[40]
		persona_quirk(bot, q, charsmax(q))
		add(out, len, fmt(" ^xC2;^xB7; %s", q))
	}
	// the language it writes in, when it isn't English (codes as ls_botlang.inc's folders: ru,
	// uk, pt-BR, zh-CN...): " · lang ru". Only reached for languages gm_ai_model_langs lists.
	// (fmt 10, run 12b) English is named too, " · lang en", so a bot answers in English even in
	// a chat full of other languages (run 11 followed the chat's language when no tag was there)
	if (g_AiPromptLang > 0)
		add(out, len, fmt(" ^xC2;^xB7; lang %s", LS_LANG_DIR[g_AiPromptLang]))
	else if (model_fmt() >= 10)
		add(out, len, " ^xC2;^xB7; lang en")
}

// (fmt 9) [map] raj died to Vex 4x | raj 2-11 tonight | Steve teamkilled lamb | Hyena got knifed by Bo: up to two running
// facts from the whole map about whoever it answers and itself, for callbacks (chatty/gen/social.py map_facts); "" none
model_map_line(bot, to, out[], len)
{
	out[0] = 0
	new facts, who[2], nm[32], kn[32]
	who[0] = (to > 0 && to <= MaxClients && to != bot && is_user_connected(to)) ? to : 0
	who[1] = bot
	g_AiMapWho[bot] = 0
	for (new w = 0; w < 2 && facts < 2; w++)
	{
		new x = who[w]
		// (someone's fact that a bot just brought up rests 2.5 min: one callback is a joke, five is a loop)
		if (!x || get_gametime() - g_MapUsedAt[x] < 150.0)
			continue
		new before = facts
		model_name(x, nm, charsmax(nm))
		new best, bk
		for (new k = 1; k <= MaxClients; k++)
			if (k != x && g_MapKills[k][x] > bk)
			{
				bk = g_MapKills[k][x]
				best = k
			}
		if (bk >= 3 && is_user_connected(best) && facts < 2)
		{
			model_name(best, kn, charsmax(kn))
			add(out, len, fmt("%s%s died to %s %dx", facts ? " ^xC2;^xB7; " : "", nm, kn, bk))
			facts++
		}
		if (x != bot && facts < 2 && get_user_deaths(x) >= 9 && get_user_deaths(x) >= get_user_frags(x) + 7 && get_user_frags(x) >= 0)
		{
			add(out, len, fmt("%s%s %d-%d tonight", facts ? " ^xC2;^xB7; " : "", nm, get_user_frags(x), get_user_deaths(x)))
			facts++
		}
		new v = g_MapTk[x]
		if (v && facts < 2 && is_user_connected(v))
		{
			model_name(v, kn, charsmax(kn))
			add(out, len, fmt("%s%s teamkilled %s", facts ? " ^xC2;^xB7; " : "", nm, kn))
			facts++
		}
		new kf = g_MapKnife[x]
		if (kf && facts < 2 && is_user_connected(kf))
		{
			model_name(kf, kn, charsmax(kn))
			add(out, len, fmt("%s%s got knifed by %s", facts ? " ^xC2;^xB7; " : "", nm, kn))
			facts++
		}
		if (facts > before)
			g_AiMapWho[bot] |= 1 << (x & 31)
	}
	if (facts)
	{
		new t[200]
		formatex(t, charsmax(t), "[map] %s", out)
		copy(out, len, t)
	}
}

// The whole prompt, as fmt.build_prompt writes it
model_prompt(bot, human, out[], len)
{
	// (the language it answers in: the [card] says it when it isn't English)
	g_AiPromptLang = speak_lang(bot, human)
	new line[400], idx[HIST], can[100]
	new n = model_visible(bot, idx)
	// (training saw 4 to 6 lines; 4 keeps the prompt short)
	new window = 4
	new me[32], hn[32]
	model_name(bot, me, charsmax(me))
	model_name(human, hn, charsmax(hn))
	g_AiCan[bot][0] = 0
	// (gm_ai_model_orders 0: orders are the order model's and the matcher's; the chat model only talks)
	new bool:hascan = model_fmt() >= 7 && get_pcvar_num(g_pAiChatOrders) && model_can_line(bot, human, can, charsmax(can))
	// (round 3) the line it answers: the newest one from the person it answers, put last in [chat].
	// Said to it by name with orders possible ([can]): that line alone - the order examples were
	// taught with one line, and with older lines in view it answered those instead (soak run 7b).
	// Otherwise the last lines, without that person's lines to other bots
	new asked = -1, anyline = -1
	for (new k = n - 1; k >= 0 && asked < 0; k--)
	{
		new i = idx[k]
		if (g_HistId[i] != human || !equal(g_HistWho[i], hn))
			continue
		if (anyline < 0)
			anyline = k
		// (said to it, or to everyone: not a newer line that person said to another bot)
		if (equal(g_HistTo[i], me) || equal(g_HistTo[i], "all") || equal(g_HistTo[i], "team"))
			asked = k
	}
	if (asked < 0)
		asked = anyline
	copy(g_AiAsked[bot], charsmax(g_AiAsked[]), asked >= 0 ? g_HistText[idx[asked]] : g_HumanMsg)
	// small talk: its card and that conversation, nothing of the game
	g_AiBanter[bot] = model_fmt() >= 8 ? banter_ask(bot, human, g_AiAsked[bot], g_AiSection[bot]) : 0
	if (g_AiBanter[bot] == BANTER_TALK)
	{
		model_facts_now(bot, g_AiFact[bot])
		g_AiMapWho[bot] = 0
		banter_prompt(bot, human, me, hn, idx, n, asked, out, len)
		return
	}
	new sel[HIST], ns
	// (run 8 was taught orders inside a busy 3-5 line chat: gm_ai_model_order_chat > 1 keeps that
	// many lines on this path too, the asked line last)
	new ow = clamp(get_pcvar_num(g_pAiOrderChat), 1, 4)
	if (asked >= 0 && hascan && equal(g_HistTo[idx[asked]], me) && (model_fmt() < 8 || ow <= 1))
	{
		sel[ns++] = idx[asked]
		window = 1
	}
	else
	{
		new tmp[HIST], nt, post[2], np
		// (fmt 9) bots that already answered the asked line stay after it, as they came (run 9's group rows)
		if (model_fmt() >= 9 && asked >= 0)
			for (new k = asked + 1; k < n && np < 2; k++)
				if (g_HistBot[idx[k]] && g_HistId[idx[k]] != bot)
					post[np++] = idx[k]
		for (new k = n - 1; k >= 0 && nt < (asked >= 0 ? window - 1 - np : window); k--)
		{
			if (k == asked)
				continue
			new i = idx[k]
			new bool:inpost
			for (new q = 0; q < np; q++)
				if (post[q] == i)
					inpost = true
			if (inpost)
				continue
			// (what that person asked other bots: answering it was the commonest wrong answer)
			if (asked >= 0 && g_HistId[i] == human && !equal(g_HistTo[i], me) && !equal(g_HistTo[i], "all") && !equal(g_HistTo[i], "team"))
				continue
			// (nor what someone else asked it: that gets its own answer, to them)
			if (asked >= 0 && g_HistId[i] != human && !g_HistBot[i] && equal(g_HistTo[i], me))
				continue
			tmp[nt++] = i
		}
		for (new k = nt - 1; k >= 0; k--)
			sel[ns++] = tmp[k]
		if (asked >= 0)
			sel[ns++] = idx[asked]
		for (new q = 0; q < np; q++)
			sel[ns++] = post[q]
	}
	model_facts_now(bot, g_AiFact[bot])
	if (model_fmt() >= 8)
	{
		model_prompt8(bot, human, me, hn, idx, n, window, sel, ns, hascan, can, out, len)
		return
	}
	model_game_line(bot, line, charsmax(line))
	copy(out, len, line)
	model_you_line(bot, line, charsmax(line))
	add(out, len, "^n")
	add(out, len, line)
	if (model_fmt() >= 7 && model_team_line(bot, line, charsmax(line)))
	{
		add(out, len, "^n")
		add(out, len, line)
	}
	model_events_line(bot, human, line, charsmax(line))
	add(out, len, "^n")
	add(out, len, line)
	model_memory_line(bot, idx, n, window, line, charsmax(line), 0, human)
	add(out, len, "^n")
	add(out, len, line)
	add(out, len, "^n[chat]")
	if (!ns)
		add(out, len, "^n-")
	new bool:young = persona_minor(bot)
	for (new k = 0; k < ns; k++)
	{
		new i = sel[k]
		// (a persona under 18 is never shown crude or sexual-ish lines)
		if (young && minor_unsafe(g_HistText[i]))
			continue
		add(out, len, fmt("^n%s>%s%s: %s", g_HistWho[i], g_HistTo[i], g_HistVoice[i] ? " (voice)" : "", g_HistText[i]))
	}
	model_card_line(bot, line, charsmax(line))
	add(out, len, "^n")
	add(out, len, line)
	if (hascan)
	{
		add(out, len, "^n")
		add(out, len, can)
		copy(g_AiCan[bot], charsmax(g_AiCan[]), can[5])
	}
	add(out, len, fmt("^n%s>%s:", me, hn))
}

// (fmt 8) [game] [card] [people] | [round] [you] [team] [events] [memory] [chat] [can] Name>To:
// as fmt.py build_prompt8 writes it; empty [people]/[events]/[memory] lines are left out
model_prompt8(bot, human, const me[], const hn[], const idx[HIST], n, window, const sel[HIST], ns, bool:hascan, const can[], out[], len)
{
	new line[400]
	model_static(bot, out, len)
	model_round_line(bot, line, charsmax(line))
	add(out, len, line)
	model_you_line(bot, line, charsmax(line))
	add(out, len, "^n")
	add(out, len, line)
	if (model_team_line(bot, line, charsmax(line)))
	{
		add(out, len, "^n")
		add(out, len, line)
	}
	model_events_line(bot, human, line, charsmax(line))
	if (!equal(line, "[events] -"))
	{
		add(out, len, "^n")
		add(out, len, line)
	}
	model_memory_line(bot, idx, n, window, line, charsmax(line), 2, human)
	if (line[0])
	{
		add(out, len, "^n")
		add(out, len, line)
	}
	if (model_fmt() >= 9)
	{
		model_map_line(bot, human, line, charsmax(line))
		if (line[0])
		{
			add(out, len, "^n")
			add(out, len, line)
		}
	}
	add(out, len, "^n[chat]")
	if (!ns)
		add(out, len, "^n-")
	new bool:young = persona_minor(bot)
	for (new k = 0; k < ns; k++)
	{
		new i = sel[k]
		// (a persona under 18 is never shown crude or sexual-ish lines)
		if (young && minor_unsafe(g_HistText[i]))
			continue
		add(out, len, fmt("^n%s>%s%s: %s", g_HistWho[i], g_HistTo[i], g_HistVoice[i] ? " (voice)" : "", g_HistText[i]))
	}
	if (hascan)
	{
		add(out, len, "^n")
		add(out, len, can)
		copy(g_AiCan[bot], charsmax(g_AiCan[]), can[5])
	}
	add(out, len, fmt("^n%s>%s:", me, hn))
}

// Ask the model for `bot`'s line to `human` (the written line is the fallback)
bool:model_ask(bot, human, const written[], const section[], bool:team, Float:extra)
{
	if (g_AiState[bot] || !is_user_connected(human))
		return false
	copy(g_AiSection[bot], charsmax(g_AiSection[]), section)
	model_prompt(bot, human, g_AiPrompt[bot], charsmax(g_AiPrompt[]))
	static body[3600]
	// the chat template as the model was trained with it (Qwen3.5, thinking off), written out
	// so the cached [game] line is the very same tokens (model_warm)
	body = "{^"prompt^": ^""
	model_pre_add(body, charsmax(body), bot)
	json_add(body, charsmax(body), g_AiPrompt[bot])
	json_add(body, charsmax(body), MODEL_POST)
	// (as the run 5 eval asked: up to 32 tokens, one line; the seed is 8 digits so a second
	// try can change it in place)
	// (fmt 9: a story can come in up to three parts, ~80 tokens; most replies stop at ~10)
	add(body, charsmax(body), fmt("^", ^"n_predict^": %d, ^"temperature^": 0.7, ^"top_p^": 0.9, ^"stop^": [^"\n^"], ^"cache_prompt^": true, ^"id_slot^": %d, ", model_fmt() >= 9 ? 80 : 32, (bot - 1) % MODEL_SLOTS))
	// (run 7: the first tokens' probabilities, for how sure an order is)
	if (model_fmt() >= 7)
	{
		if (get_pcvar_num(g_pAiPostP))
			add(body, charsmax(body), "^"post_sampling_probs^": true, ")
		add(body, charsmax(body), "^"n_probs^": 1, ^"response_fields^": [^"content^", ^"timings/prompt_n^", ^"timings/cache_n^", ^"completion_probabilities^"], ^"seed^": ")
	}
	else
		add(body, charsmax(body), "^"response_fields^": [^"content^", ^"timings/prompt_n^", ^"timings/cache_n^"], ^"seed^": ")
	add(body, charsmax(body), fmt("%d}", random_num(10000000, 99999999)))
	new host[48], port
	model_target(host, charsmax(host), port)
	formatex(g_AiReq[bot], charsmax(g_AiReq[]), "POST /completion HTTP/1.1^r^nHost: %s:%d^r^nContent-Type: application/json^r^nContent-Length: %d^r^nConnection: close^r^n^r^n%s",
		host, port, strlen(body), body)
	g_AiSeedAt[bot] = strlen(g_AiReq[bot]) - 9
	g_AiTries[bot] = 0
	g_AiNParts[bot] = 0
	g_AiPromptN[bot] = g_AiCacheN[bot] = -1
	g_AiFirst[bot][0] = 0
	g_AiT0[bot] = get_gametime()
	g_AiAction[bot][0] = 0
	g_AiHuman[bot] = human
	g_AiHumanUser[bot] = get_user_userid(human)
	g_AiUser[bot] = get_user_userid(bot)
	g_AiTeam[bot] = team
	g_AiExtra[bot] = extra
	g_AiRound[bot] = g_Round
	copy(g_AiFallback[bot], charsmax(g_AiFallback[]), written)
	copy(g_AiSection[bot], charsmax(g_AiSection[]), section)
	return model_send(bot)
}

// (again) open the connection and send the request
bool:model_send(bot)
{
	new host[48], port, err
	if (!model_target(host, charsmax(host), port))
		return false
	new sock = socket_open(host, port, SOCKET_TCP, err, SOCK_NON_BLOCKING)
	if (sock <= 0)
		return false
	g_AiTries[bot]++
	g_AiSock[bot] = sock
	g_AiKind[bot] = 1
	g_AiState[bot] = 1
	g_AiSent[bot] = 0
	g_AiGot[bot] = 0
	g_AiResp[bot][0] = 0
	// (a second try gets what's left of the first one's time)
	if (g_AiTries[bot] == 1)
		g_AiStart[bot] = get_gametime()
	remove_task(TASK_AI + bot)
	set_task(0.05, "task_ai_poll", TASK_AI + bot, _, _, "b")
	return true
}

// llama-server's answer: choices[0].message.content
model_parse(bot)
{
	new said[320]
	static resp[4096]
	copy(resp, charsmax(resp), g_AiResp[bot])
	if (!equal(resp, "HTTP/1.", 7) || str_to_num(resp[9]) != 200)
	{
		model_done(bot, "", "error")
		return
	}
	new body = contain(resp, "^r^n^r^n")
	new at = body > 0 ? contain(resp[body], "^"content^"") : -1
	if (at < 0)
	{
		model_done(bot, "", "error")
		return
	}
	new i = body + at + 9
	while (resp[i] && resp[i] != '"')
		i++
	if (resp[i] == '"')
		json_string(resp[i + 1], said, charsmax(said))
	trim(said)
	// how much of the prompt llama-server had cached (for the log)
	new pn = contain(resp[body], "prompt_n^":"), cn = contain(resp[body], "cache_n^":")
	g_AiPromptN[bot] = pn >= 0 ? str_to_num(resp[body + pn + 10]) : -1
	g_AiCacheN[bot] = cn >= 0 ? str_to_num(resp[body + cn + 9]) : -1
	// (fmt 8) nothing cached: its start wasn't in the slot or the RAM cache any more; warm it again
	if (model_fmt() >= 8 && g_AiCacheN[bot] >= 0 && g_AiCacheN[bot] < 40)
		g_WarmedFor[bot][0] = 0
	if (!said[0] || equal(said, "...") || equal(said, "<silent>") || equal(said, "<silent"))
	{
		// (bait and lobby small talk: a brush-off or joke from the written lines, never dead air)
		model_done(bot, "", bait_section(g_AiSection[bot]) ? "silent-bait" : "silent")
		return
	}
	// (run 7) "<do:hold> holding here": an order from its [can] list, then what it says. A tag that
	// isn't on the list it was given (or is cut off): no order and not its words (they'd say yes
	// to something it won't do) - the written line instead
	g_AiAction[bot][0] = 0
	// (gm_ai_model_orders 0: a tag it writes anyway is dropped, its words checked like any other line:
	// a yes to an order nothing came of gives way to the written line below)
	if (equal(said, "<do:", 4) && !get_pcvar_num(g_pAiChatOrders))
	{
		new close = contain(said, ">")
		if (close > 0)
			copy(said, charsmax(said), said[close + 1])
		else
			said[0] = 0
		trim(said)
		if (!said[0])
		{
			model_done(bot, "", "badtag")
			return
		}
	}
	else if (equal(said, "<do:", 4))
	{
		new close = contain(said, ">")
		new tag[12]
		if (close > 4 && close - 4 < sizeof tag)
			copy(tag, close - 4, said[4])
		// (and never on bait: a line that is itself banned - a threat, real-life details, self-harm -
		// is not an order, whatever the model made of it)
		new hcat[12]
		new Float:sure = model_order_p(resp[body])
		// (round 3) not sure enough, but its words say yes to the very order the person's line asks
		// for ("b is wide open" -> "<do:b> ok going b"): two checks that agree, so it's taken
		new bool:confirmed
		if (tag[0] && close + 1 < strlen(said) && sure < model_order_gate() && model_tag_ok(bot, tag))
		{
			new ptag[12]
			confirmed = model_promise_yes(bot, said[close + 1], ptag, charsmax(ptag)) == 2 && equal(ptag, tag)
			if (confirmed)
				formatex(g_AiFirst[bot], charsmax(g_AiFirst[]), "confirmed (p %.2f)", sure)
		}
		if (!tag[0] || !model_tag_ok(bot, tag) || banned(g_AiAsked[bot], hcat, charsmax(hcat)) || (sure < model_order_gate() && !confirmed))
		{
			formatex(g_AiFirst[bot], charsmax(g_AiFirst[]), "%s (p %.2f)", said, sure)
			model_done(bot, "", "badtag")
			return
		}
		copy(g_AiAction[bot], charsmax(g_AiAction[]), tag)
		copy(said, charsmax(said), said[close + 1])
		trim(said)
		if (!said[0])
		{
			// an order with nothing to say: done quietly ("k" would do, but say nothing made up)
			copy(said, charsmax(said), "k")
		}
	}
	// (fmt 9) "setup || twist || punchline": a story typed out in parts; the first is said as usual, the
	// rest after it (ai_finish). A part that breaks a check drops the parts after the first
	g_AiNParts[bot] = 0
	if (model_fmt() >= 9 && contain(said, "||") != -1)
	{
		new parts[3][110]
		new np = explode_string(said, "||", parts, sizeof parts, charsmax(parts[]))
		copy(said, charsmax(said), parts[0])
		for (new k = 1; k < np; k++)
		{
			trim(parts[k])
			clean_ai(parts[k])
			new pw[24]
			if (!parts[k][0] || model_check_facts(bot, parts[k], pw, charsmax(pw)) || persona_check(bot, parts[k], pw, charsmax(pw)))
				break
			copy(g_AiParts[bot][g_AiNParts[bot]], charsmax(g_AiParts[][]), parts[k])
			g_AiNParts[bot]++
		}
	}
	clean_ai(said)
	// (round 3) its words against what it knows: a number that contradicts its facts (kills, hp,
	// money, the score, the round, where it is) - the written line instead
	// (small talk answered with the score: once more, below)
	new why[24], bool:gamey = g_AiBanter[bot] && !g_AiAction[bot][0] && banter_gamey(said)
	if ((!gamey && model_check_facts(bot, said, why, charsmax(why))) || persona_check(bot, said, why, charsmax(why)))
	{
		formatex(g_AiFirst[bot], charsmax(g_AiFirst[]), "%s (%s)", said, why)
		g_AiAction[bot][0] = 0
		model_done(bot, "", "contra")
		return
	}
	// gm_botchat_obey 3: a teammate asked for something this plugin has no order for, and the model
	// says no on its own: never a plain no, but why not ("idk how to do that one")
	if (model_wrong(bot, said, 0))
	{
		model_unknown(bot, said)
		model_done(bot, "", "refused")
		return
	}
	// a yes in words to an order with no order picked ("ok, behind them"): the order the person
	// asked for when that's clear (checked like a tag), else not its words - never a yes to nothing
	if (!g_AiAction[bot][0] && model_fmt() >= 7)
	{
		new tag[12], pr = model_promise_yes(bot, said, tag, charsmax(tag))
		if (pr == 2)
			copy(g_AiAction[bot], charsmax(g_AiAction[]), tag)
		else if (pr == 1)
		{
			copy(g_AiFirst[bot], charsmax(g_AiFirst[]), said)
			model_done(bot, "", "promise")
			return
		}
	}
	// "ok" to an order nothing came of
	if (model_wrong(bot, said, 1))
	{
		model_unknown(bot, said)
		model_done(bot, "", "promise")
		return
	}
	// a word bots already said twice lately (or this bot in two of its own recent lines): once more,
	// if there's time; a line that still repeats gives way to the written one
	new bool:rep = gamey || model_repeats(said, bot)
	if (rep && (g_AiTries[bot] > 1 || get_gametime() - g_AiT0[bot] >= model_wait() * 0.6))
	{
		copy(g_AiFirst[bot], charsmax(g_AiFirst[]), said)
		g_AiAction[bot][0] = 0
		model_done(bot, "", "repeat")
		return
	}
	if (rep)
	{
		copy(g_AiFirst[bot], charsmax(g_AiFirst[]), said)
		g_AiAction[bot][0] = 0
		socket_close(g_AiSock[bot])
		g_AiState[bot] = 0
		new seed[12]
		formatex(seed, charsmax(seed), "%d", random_num(10000000, 99999999))
		for (new k = 0; k < 8; k++)
			g_AiReq[bot][g_AiSeedAt[bot] + k] = seed[k]
		if (model_send(bot))
			return
		model_done(bot, "", "repeat")
		return
	}
	if (g_AiBanter[bot])
		banter_short(bot, said)
	model_done(bot, said, "model")
}

// The confidence an order needs (gm_ai_model_order_p). Run 9 (fmt 9) is a little less sure of its
// orders than run 8: 0.8 there gives what 0.7 gives run 8 (26/32 odd orders in a busy chat, 2 of 358
// false); a value set by hand is used as it is
Float:model_order_gate()
{
	new Float:p = get_pcvar_float(g_pAiOrderP)
	if (model_fmt() >= 9 && floatabs(p - 0.7) < 0.001)
		return 0.8
	return p
}

// How sure the model was of the order it wrote: the chance of its first token ("<") times the
// chance of the order's name (the 4th: "<", "do", ":", name), from completion_probabilities
// (n_probs 1: each token's own logprob, then its one alternative's). 0 when they aren't there
// (gm_ai_model_post_p 1: post_sampling_probs - "prob" after top_p, read straight; ~85 ms less per
// reply on 2 CPU threads than scoring the whole vocabulary for every token, but higher values:
// gm_ai_model_order_p then wants ~0.95 for what 0.7 is with the full scores)
Float:model_order_p(const body[])
{
	new at = contain(body, "completion_probabilities")
	if (at < 0)
		return 0.0
	new bool:post = contain(body[at], "^"logprob^":") < 0
	new Float:lp[7], n, i = at
	while (n < 7)
	{
		new k = contain(body[i], post ? "^"prob^":" : "^"logprob^":")
		if (k < 0)
			break
		i += k + (post ? 7 : 10)
		while (body[i] == ' ')
			i++
		lp[n++] = json_float(body[i])
	}
	if (n < 7)
		return 0.0
	return post ? lp[0] * lp[6] : floatpower(2.718281828, lp[0] + lp[6])
}

// A JSON number, exponent included: llama-server writes a near-certain token's logprob as
// "-3.1e-06", and str_to_float alone stops at the "e" (-3.1: the surest orders came out ~0.0)
// (and only 6 digits after the point: "-0.0006130428519099951" overflows str_to_float)
Float:json_float(const s[])
{
	new num[32], k, j, frac = -1
	while (k < charsmax(num) && s[j] && (isdigit(s[j]) || s[j] == '-' || s[j] == '+' || s[j] == '.' || s[j] == 'e' || s[j] == 'E'))
	{
		if (s[j] == '.')
			frac = 0
		else if (s[j] == 'e' || s[j] == 'E')
			frac = -1
		else if (frac >= 0 && isdigit(s[j]) && ++frac > 6)
		{
			j++
			continue
		}
		num[k++] = s[j++]
	}
	num[k] = 0
	new e = -1
	for (new m = 0; m < k; m++)
		if (num[m] == 'e' || num[m] == 'E')
			e = m
	if (e < 0)
		return str_to_float(num)
	new x = str_to_num(num[num[e + 1] == '+' ? e + 2 : e + 1])
	num[e] = 0
	return str_to_float(num) * floatpower(10.0, float(x))
}

// An order tag the model wrote: one of the fixed names, and on the [can] list it was given
bool:model_tag_ok(bot, const tag[])
{
	static const TAGS[][] = { "follow", "hold", "come", "free", "a", "b", "flank", "back", "drop", "plant", "defuse", "bomb", "jump", "crouch", "spray" }
	new bool:known
	for (new i = 0; i < sizeof TAGS; i++)
		if (equal(tag, TAGS[i]))
			known = true
	if (!known || !g_AiCan[bot][0])
		return false
	new pad[100]
	formatex(pad, charsmax(pad), "%s ", g_AiCan[bot])
	return contain(pad, fmt(" %s ", tag)) != -1
}

// ---- round 3: checking the model's words against the game ----------------------------------
new Regex:g_RxAccept, Regex:g_RxRefuse, Regex:g_RxNum[6], Regex:g_RxScore, Regex:g_RxUp, Regex:g_RxDown, Regex:g_RxEven
new Regex:g_RxSideUp, Regex:g_RxRound, Regex:g_RxAtSite, Regex:g_RxSayDead, Regex:g_RxSayAlive, Regex:g_RxLead
new Regex:g_RxDeadDo, Regex:g_RxMyBomb
// an order in what a person says, what a bot does only by talking, a no and a yes to one
new Regex:g_RxOrder = REGEX_PATTERN_FAIL, Regex:g_RxTalk = REGEX_PATTERN_FAIL, Regex:g_RxSayNo = REGEX_PATTERN_FAIL, Regex:g_RxSayYes = REGEX_PATTERN_FAIL
new Regex:g_RxAsk[11], Regex:g_RxDo[11]
// the orders a yes in words can stand for, in [can]'s names (asked: what the person's line asks for;
// said: what the bot's words say it'll do)
new const PROMISE_TAG[11][] = { "follow", "come", "hold", "a", "b", "flank", "back", "drop", "jump", "crouch", "spray" }

// What a person said to a teammate bot reads as an order ("can you ...", "go ...", "reaper, do
// something"): not a question, not what a bot does by talking ("say hi", "tell me", "be nice")
bool:order_to(bot, human, const line[])
{
	if (!g_Regex || teams_off() || human < 1 || human > MaxClients || !is_user_connected(human) || (is_user_bot(human) && !test_asker(human))
		|| get_user_team(human) != get_user_team(bot))
		return false
	new asked[128]
	strip_names(human, line, asked, charsmax(asked))
	// (the name and its comma first: "Reaper, do something crazy")
	new names[4], cut = contain(asked, ",")
	if (cut > 0 && cut < charsmax(asked))
	{
		new lead[128]
		copy(lead, cut, asked)
		if (named_bots(lead, names, 4, human))
			copy(asked, charsmax(asked), asked[cut + 1])
	}
	trim(asked)
	return order_said(asked)
}

bool:order_said(const asked[])
{
	new ret
	return g_Regex && g_RxOrder >= REGEX_OK && g_RxTalk >= REGEX_OK && regex_match_c(asked, g_RxOrder, ret) > 0 && regex_match_c(asked, g_RxTalk, ret) <= 0
}

// A line that turns an order down ("no crazy. just play", "nah")
bool:says_no(const said[])
{
	new ret
	return g_Regex && g_RxSayNo >= REGEX_OK && regex_match_c(said, g_RxSayNo, ret) > 0
}

// A short line that says yes to one ("ok", "sure thing", "k watch this"), not "ok but how?"
bool:says_yes(const said[])
{
	new ret
	if (!g_Regex || g_RxSayYes < REGEX_OK || contain(said, "?") != -1 || count_words(said) > 6)
		return false
	if (regex_match_c(said, g_RxSayYes, ret) <= 0)
		return false
	// ("no problem" is a yes: its "no" doesn't turn anything down)
	new rest[192]
	copy(rest, charsmax(rest), said)
	strtolower(rest)
	replace_all(rest, charsmax(rest), "no problem", "ok")
	replace_all(rest, charsmax(rest), "no prob", "ok")
	return regex_match_c(rest, g_RxRefuse, ret) <= 0
}

// Said to an order the bot isn't doing: a yes, or on Always a no
bool:order_words_bad(const said[])
{
	return says_yes(said) || bare_yes(said) || (obey_always() && says_no(said))
}

// The model's line, when no order came of what the person said: turned down on Always (yes 0), or
// a yes to nothing (yes 1)
bool:model_wrong(bot, const said[], yes)
{
	if (g_AiAction[bot][0] || !(yes ? says_yes(said) : (obey_always() && says_no(said))))
		return false
	return order_to(bot, g_AiHuman[bot], g_AiAsked[bot])
}

// ... so what it says is that it doesn't know how ("dont know how to do that one")
model_unknown(bot, const said[])
{
	formatex(g_AiFirst[bot], charsmax(g_AiFirst[]), "%s (order)", said)
	g_CtxOther = g_AiHuman[bot]
	copy(g_AiSection[bot], charsmax(g_AiSection[]), "r_req_unknown")
	if (!pick_line(bot, "r_req_unknown", g_AiFallback[bot], charsmax(g_AiFallback[]), true))
		g_AiFallback[bot][0] = 0
	g_CtxOther = 0
}

// The model picked an order and the bot's doing it, but its words say no, or say another one
// ("<do:hold> nah", "<do:hold> omw to b")
bool:words_against(const said[], const act[])
{
	if (!g_Regex)
		return false
	if (says_no(said))
		return true
	new ret, doTags, mine = -1
	for (new i = 0; i < 11; i++)
	{
		if (equal(act, PROMISE_TAG[i]) || (equal(act, "goto_", 5) && equal(act[5], PROMISE_TAG[i])))
			mine = i
		if (g_RxDo[i] > REGEX_NO_MATCH && regex_match_c(said, g_RxDo[i], ret) > 0)
			doTags |= 1 << i
	}
	if (mine < 0 || !doTags)
		return false
	// ("omw" goes with coming, following and going somewhere)
	if (doTags & 2 && mine != 2)
		doTags |= 1 << mine
	return !(doTags & (1 << mine))
}

model_check_init()
{
	new ret, err[128]
	// (chatty/gen/cmdlike.py ACCEPT / REFUSE)
	g_RxAccept = regex_compile("^^(ok+|okay|k+|kk|sure|ya+|yea+h?|yes+|yep|np|omw|on it|got it|will do|roger|fine|alright|aight|copy|coming)\b|\b(holding|following|on my way|omw|im coming|i'?m coming|coming|ill (hold|follow|cover|come|go|drop|plant|wait|watch|stay|defuse|jump|spray|crouch)|i (hold|follow|cover|wait|watch|stay|come) |waiting|on (ur|your) six|right behind|behind (u|you|ya|them)|got (ur|your) back|dropping|planting|defusing|going (to )?[ab]\b|i go (to )?[ab]\b|on the way|here i come|be right there|sticking with|with (u|you|ya)\b|on (u|you)\b|watching (ur|your|the) (back|flank|six))", ret, err, charsmax(err), "i")
	g_RxSayNo = regex_compile("^^((ha)+h?|lol|lmao|eh+|um+|hm+|ok|dude|bro|man)?[ ,.]*(no+(?! (problem|prob|worries|money|idea|one|ammo|bullets))|nah+|nope|never|no way|not (now|today|doing|gonna|happening)|i wont|i won't|wont|won't|im not|i'm not|i refuse|do it (ur|your)self|go alone|go (ur|your)self)\b|\bjust play\b|\bplay the game\b", ret, err, charsmax(err), "i")
	g_RxSayYes = regex_compile("^^(lol|haha|lmao)?[ ,.]*(ok+|okay|k+|kk|sure|ya+|yea+h?|yes+|yep|yup|np|no prob(lem)?|omw|on it|got it|gotcha|will do|doing it|roger|fine|alright|aight|copy|coming|bet|say less|watch (this|me)|here (i|we) go)\b", ret, err, charsmax(err), "i")
	g_RxTalk = regex_compile("\b(hear|understand|see me|say|sing|tell|talk|act|pretend|rap|joke|guess|explain|spell|count|be (nice|quiet|honest|serious|cool|careful|real|good|my|a)|stop (crying|talking|lying|spamming|being|whining|bitching|camping|it|hacking|cheating)|shut|calm|chill|relax|get (good|gud|rekt|a life|lost|better)|go (to (bed|sleep|hell|school|work)|home|outside|eat|cry)|lets go|let's go|go go|try (harder|again)|give up|keep (it up|going|trying)|take it easy|play better|do (you|u|they|we))\b", ret, err, charsmax(err), "i")
	g_RxOrder = regex_compile("^^(hey|yo|ok|please|pls|everyone|everybody|guys|you guys|someone|somebody|all of you|team)?[ ,]*(((can|could|will|would) (you|u|someone|somebody|everyone|yall|we all)(?! (hear|see|understand|believe|tell))|i (want|need) (you|u|everyone)|you (should|go|guys|all|have to|need to)|lets|let's|please|pls)\b|(do|go|come|run|get|give|take|make|try|start|stop|keep|jump|crouch|dance|shoot|kill|throw|drop|stand|sit|hide|hold|wait|camp|push|rush|follow|cover|help|show|lead|form|circle|climb|knife|be|buy|plant|defuse|turn|look|spin|walk|swim|fight|race|stay|stack|move)\b(?! (you|u|they|we|i|he) (have|know|like|think|play|want)))", ret, err, charsmax(err), "i")
	if (g_RxSayNo < REGEX_OK || g_RxSayYes < REGEX_OK || g_RxTalk < REGEX_OK || g_RxOrder < REGEX_OK)
		log_amx("gm_botchat: the order checks don't compile (%s)", err)
	g_RxRefuse = regex_compile("\b(no+|nah+|nope|cant|can't|wont|won't|not now|later|busy|1 sec|one sec|do it (urself|yourself)|yourself|ur self|no way|dead)\b", ret, err, charsmax(err), "i")
	static const ASK[11][] = {
		"\b(follow me|cover me|come with me|stick with me|back me( up)?|backup|watch my back|cover my back|guard me|escort me|stay with me|group up|on me|with me|bodyguard|tag along|trade me|push with me|peek with me|next to me|by my side|dont leave me|alone here)\b",
		"\b(come here|come to me|get over here|over here|regroup|come back|back to me|get here)\b",
		"\b(wait( for me| here| up)?|hold (here|this|that|it|there|on)|stay (here|there|back|put)|camp here|sit tight|hang back|dont (push|move|peek|go)|keep an eye|watch (that|this) (site|spot))\b",
		"\b((go|rush|push|hit|play|take|to|head|lets) (to )?a( site)?|a site)\b(?! (lot|bit|little|few|sec|min|joke|round|noob|game))",
		"\b((go|rush|push|hit|play|take|to|head|lets) (to )?b( site)?|b site|b is (wide )?open)\b",
		"\b(flank|watch (our |the )?(back|six|behind|flank))\b",
		"\b(fall back|retreat|go back|get back|pull back|back off)\b",
		"\b(drop (me|pls|plz|please|an?|ur|your|it|that)|can (u|you) drop|need a drop|drop pls|no gun|im broke|i have no money)\b",
		"\b(jump|hop|bhop)\b",
		"\b(crouch|duck|tbag|teabag)\b",
		"\b(spray (here|there|it|that|something|ur|your|logo)|go spray|please spray|can (u|you) spray)\b" }
	static const DO[11][] = {
		"\b(right behind|behind (u|you|ya)\b|following|follow (u|you)|with (u|you|ya)\b|on (ur|your) six|got (ur|your) back|sticking with|stick with (u|you)|ill cover|i cover|covering)",
		"\b(omw|otw|on my way|coming|be right there|here i come|on the way|ill come|i come)\b",
		"\b(holding|ill hold|i hold|ill wait|i wait|waiting|ill stay|i stay|staying|ill watch|i watch|watching (it|that|this|the site))\b",
		"(\b(going|go|heading|rotating|rotate|ill go|i go) (to )?a\b(?! (lot|bit|sec|min))|^^a\b)",
		"(\b(going|go|heading|rotating|rotate|ill go|i go) (to )?b\b|^^b\b)",
		"\b(flank\w*|watching (the |our |ur |your )?(back|six|behind)|behind them|ill watch (the )?back)\b",
		"\b(falling back|fall back|ill fall back|retreating|pulling back)\b",
		"\b(dropping|ill drop|i drop|here (u|you) go|take (it|this|mine))\b",
		"\b(jump\w*|hop\w*)\b",
		"\b(crouch\w*|duck\w*|tbag\w*|teabag\w*)\b",
		"\b(spray\w*)\b" }
	for (new i = 0; i < 11; i++)
	{
		g_RxAsk[i] = regex_compile(ASK[i], ret, err, charsmax(err), "i")
		g_RxDo[i] = regex_compile(DO[i], ret, err, charsmax(err), "i")
		if (g_RxAsk[i] < REGEX_OK || g_RxDo[i] < REGEX_OK)
			log_amx("gm_ai_model: order check %d doesn't compile (%s)", i, err)
	}
	// numbers about itself (a "you/he/they/we ..." before them: someone else's, skipped)
	static const NUM[6][] = {
		"(\b(they|he|she|u|you|ur|your|his|their|we|team|enemy|them|has|have)\b\W*(\w+\W+)?)?\b(\d{1,3})\s*(kills?|frags?)\b",
		"(\b(they|he|she|u|you|ur|your|his|their|we|team|enemy|them|has|have)\b\W*(\w+\W+)?)?\b(\d{1,3})\s*deaths?\b",
		"(\b(they|he|she|u|you|ur|your|his|their|we|team|enemy|them|has|have)\b\W*(\w+\W+)?)?\b(\d{1,3})\s*(hp|health)\b",
		"(\b(they|he|she|u|you|ur|your|his|their|we|team|enemy|them|need|cost|costs|for)\b\W*(\w+\W+)?)?\$\s?(\d{2,5})\b",
		"(\b(they|he|she|u|you|ur|your|his|their|we|team|enemy|them|need|cost|costs|for)\b\W*(\w+\W+)?)?\b(\d{3,5})\s*(money|cash|bucks|dollars)\b",
		"^^\W*(how )?(\d{1,3})\b(?!\s*(hp|health|min|sec|s\b|k\b|-|\$|left|alive|v\d|on\b|vs))" }
	for (new i = 0; i < 6; i++)
		g_RxNum[i] = regex_compile(NUM[i], ret, err, charsmax(err), "i")
	g_RxScore = regex_compile("\b(\d{1,2})\s?-\s?(\d{1,2})\b(?!\s*(hp|kills?|deaths?|min|sec))(\s*(for|to)?\s*(us|them)\b)?", ret, err, charsmax(err), "i")
	g_RxUp = regex_compile("\b(we'?re|we are|were|we r|we|us)\s+(up|ahead|winning|leading|lead|in the lead|on top|carrying)\b|\bwe got this easy\b", ret, err, charsmax(err), "i")
	g_RxDown = regex_compile("\b(we'?re|we are|were|we r|we|us)\s+(down|behind|losing|getting (rolled|stomped|owned|smoked))\b", ret, err, charsmax(err), "i")
	g_RxEven = regex_compile("\b(we'?re|we are|were|we|its|it'?s|score)\s+(even|tied|level)\b", ret, err, charsmax(err), "i")
	g_RxSideUp = regex_compile("\b(cts?|ts|t)\s+(up|ahead|winning|leading|lead)\b", ret, err, charsmax(err), "i")
	g_RxLead = regex_compile("\b(up|ahead|down|behind)\s+(by\s+)?(\d{1,2})\b", ret, err, charsmax(err), "i")
	g_RxRound = regex_compile("\bround (\d{1,2})\b", ret, err, charsmax(err), "i")
	g_RxAtSite = regex_compile("\b(im|i'?m|i am)\s+(on|at|in)\s+(a|b)\b(?!\w)|^^(a|b)\s*,", ret, err, charsmax(err), "i")
	g_RxSayDead = regex_compile("\b(im|i'?m|i am)\s+(already\s+)?dead\b(?! tired)", ret, err, charsmax(err), "i")
	g_RxSayAlive = regex_compile("\b(im|i'?m|i am)\s+(still\s+)?alive\b", ret, err, charsmax(err), "i")
	// dead, talking as if it's in the round ("i hold", "holding a", "i stay"); the bomb, as a CT
	g_RxDeadDo = regex_compile("\b(i'?ll|ill|i|im|i'?m)\s+(hold|stay|cover|camp|follow|watch|wait|go|push|rush|holding|camping|staying|covering|watching|waiting|going)\b|^^(holding|camping|staying|covering|watching|waiting)\b|\b(holding|camping) (a|b|mid|long|short|here|it)\b|\b(camping|staying) (again|here|there)\b", ret, err, charsmax(err), "i")
	g_RxMyBomb = regex_compile("\b(i|im|i'?m|just)\s+(planted|planting|holding (the )?(bomb|c4)|have (the )?(bomb|c4)|got (the )?(bomb|c4)|carry(ing)? (the )?(bomb|c4))\b|\b(holding|carrying) (the )?(bomb|c4)\b", ret, err, charsmax(err), "i")
	if (g_RxAccept < REGEX_OK || g_RxRefuse < REGEX_OK || g_RxScore < REGEX_OK || g_RxAtSite < REGEX_OK || g_RxRound < REGEX_OK)
		log_amx("gm_ai_model: fact check doesn't compile (%s)", err)
}

// Its facts as the prompt gave them (a reply may match these or the ones now)
model_facts_now(bot, f[FACTS_N])
{
	new bt = get_user_team(bot)
	f[0] = is_user_alive(bot) ? get_user_health(bot) : 0
	f[1] = max(get_user_frags(bot), 0)
	f[2] = get_user_deaths(bot)
	f[3] = g_BuyMode ? cs_get_user_money(bot) : -1
	f[4] = (bt == 1 || bt == 2) ? g_Score[bt] : -1
	f[5] = (bt == 1 || bt == 2) ? g_Score[3 - bt] : -1
	f[6] = max(g_RoundNo, 1)
	f[7] = is_user_alive(bot)
}

// group `g` of the last match as a number (-1 when it's empty)
rx_num(Regex:rx, g, const text[])
{
	new buf[12]
	regex_substr(rx, g, buf, charsmax(buf))
	#pragma unused text
	return buf[0] ? str_to_num(buf) : -1
}

bool:rx_has(Regex:rx, g)
{
	new buf[24]
	regex_substr(rx, g, buf, charsmax(buf))
	return buf[0] != 0
}

bool:fact_is(bot, k, v, const now[FACTS_N])
{
	return v == g_AiFact[bot][k] || v == now[k]
}

// true (and why) when the line clearly contradicts the bot's own facts: its kills / deaths / hp /
// money as a number about itself, the score (the two numbers, who's ahead), the round, the site
// it says it's at, dead or alive. Rough on purpose: only first-person numbers, so a number that
// is someone else's doesn't count
bool:model_check_facts(bot, const said[], why[], len)
{
	if (!g_Regex || g_RxScore < REGEX_OK)
		return false
	new low[128], ret, now[FACTS_N]
	copy(low, charsmax(low), said)
	strtolower(low)
	model_facts_now(bot, now)
	new bool:alive = now[7] != 0
	// kills, deaths, hp, money ($)
	static const KEY[] = { 1, 2, 0, 3, 3 }
	static const WHAT[][] = { "kills", "deaths", "hp", "money", "money" }
	for (new i = 0; i < 5; i++)
	{
		if (g_RxNum[i] < REGEX_OK || regex_match_c(low, g_RxNum[i], ret) <= 0 || rx_has(g_RxNum[i], 1))
			continue
		new v = rx_num(g_RxNum[i], 4, low), k = KEY[i]
		if (v < 0 || now[k] < 0 || (k == 0 && !alive))
			continue
		if (fact_is(bot, k, v, now))
			continue
		// (an hp that's a teammate's)
		if (k == 0 && hp_of_mate(bot, v))
			continue
		formatex(why, len, "%s %d vs %d", WHAT[i], v, now[k])
		return true
	}
	// asked how many kills ("how many kills u got"): a reply that starts with a number is the count
	new asked[128]
	copy(asked, charsmax(asked), g_AiAsked[bot])
	strtolower(asked)
	if ((contain(asked, "kills") != -1 || contain(asked, "frags") != -1) && contain(asked, "how many") != -1
		&& g_RxNum[5] > REGEX_NO_MATCH && regex_match_c(low, g_RxNum[5], ret) > 0)
	{
		new v = rx_num(g_RxNum[5], 2, low)
		if (v >= 0 && !fact_is(bot, 1, v, now) && contain(low, "-") == -1)
		{
			formatex(why, len, "kills %d vs %d", v, now[1])
			return true
		}
	}
	// the score: both numbers, and which side is ahead
	new us = now[4], them = now[5]
	if (us >= 0 && !model_ffa())
	{
		new pus = g_AiFact[bot][4], pthem = g_AiFact[bot][5]
		if (regex_match_c(low, g_RxScore, ret) > 0)
		{
			new a = rx_num(g_RxScore, 1, low), b = rx_num(g_RxScore, 2, low)
			if (!((a == us && b == them) || (a == them && b == us) || (a == pus && b == pthem) || (a == pthem && b == pus)))
			{
				formatex(why, len, "score %d-%d vs %d-%d", a, b, us, them)
				return true
			}
			// ("9-3 for us": the first number is ours)
			new side[8]
			regex_substr(g_RxScore, 6, side, charsmax(side))
			if (side[0] && a != b && ((side[0] == 'u' && a != us && a != pus) || (side[0] == 't' && a != them && a != pthem)))
			{
				formatex(why, len, "score %d-%d %s vs %d-%d", a, b, side, us, them)
				return true
			}
		}
		new bool:up = regex_match_c(low, g_RxUp, ret) > 0, bool:down = regex_match_c(low, g_RxDown, ret) > 0
		if (up && !down && us <= them)
		{
			formatex(why, len, "says ahead %d-%d", us, them)
			return true
		}
		if (down && !up && us >= them)
		{
			formatex(why, len, "says behind %d-%d", us, them)
			return true
		}
		if (regex_match_c(low, g_RxEven, ret) > 0 && us != them)
		{
			formatex(why, len, "says even %d-%d", us, them)
			return true
		}
		if (regex_match_c(low, g_RxSideUp, ret) > 0)
		{
			new side[4]
			regex_substr(g_RxSideUp, 1, side, charsmax(side))
			new bool:ct = side[0] == 'c'
			new bt = get_user_team(bot)
			new ctScore = bt == 2 ? us : them, tScore = bt == 2 ? them : us
			if ((ct && ctScore <= tScore) || (!ct && tScore <= ctScore))
			{
				formatex(why, len, "says %s ahead", ct ? "ct" : "t")
				return true
			}
		}
		if (regex_match_c(low, g_RxLead, ret) > 0)
		{
			new d = rx_num(g_RxLead, 3, low), w[8]
			regex_substr(g_RxLead, 1, w, charsmax(w))
			new diff = (w[0] == 'u' || w[0] == 'a') ? us - them : them - us
			if (d > 0 && d < 20 && diff != d && contain(low, "hp") == -1)
			{
				formatex(why, len, "lead %d vs %d", d, diff)
				return true
			}
		}
	}
	// the round
	if (regex_match_c(low, g_RxRound, ret) > 0)
	{
		new r = rx_num(g_RxRound, 1, low)
		if (r > 0 && !fact_is(bot, 6, r, now) && contain(low, "last round") == -1 && contain(low, "next round") == -1)
		{
			formatex(why, len, "round %d vs %d", r, now[6])
			return true
		}
	}
	// where it is ("im on a" at b; "b, ..." answering where it is)
	if (alive && g_Place[bot][0] && regex_match_c(low, g_RxAtSite, ret) > 0)
	{
		new s1[4], s2[4]
		regex_substr(g_RxAtSite, 3, s1, charsmax(s1))
		regex_substr(g_RxAtSite, 4, s2, charsmax(s2))
		new site = s1[0] ? s1[0] : s2[0]
		// ("b, ..." only counts as where it is when it was asked where it is)
		new bool:askedwhere = contain(asked, "where") != -1
		if (site && (s1[0] || askedwhere) && place_site(g_Place[bot]) != site)
		{
			formatex(why, len, "at %c vs %s", site, g_Place[bot])
			return true
		}
	}
	if (alive && regex_match_c(low, g_RxSayDead, ret) > 0)
	{
		copy(why, len, "says dead")
		return true
	}
	if (!alive && regex_match_c(low, g_RxSayAlive, ret) > 0)
	{
		copy(why, len, "says alive")
		return true
	}
	if (!alive && g_RxDeadDo > REGEX_NO_MATCH && regex_match_c(low, g_RxDeadDo, ret) > 0)
	{
		copy(why, len, "acts while dead")
		return true
	}
	if (get_user_team(bot) == 2 && g_RxMyBomb > REGEX_NO_MATCH && regex_match_c(low, g_RxMyBomb, ret) > 0)
	{
		copy(why, len, "bomb as a ct")
		return true
	}
	return false
}

// a living teammate has this hp
bool:hp_of_mate(bot, hp)
{
	new bt = get_user_team(bot)
	for (new i = 1; i <= MaxClients; i++)
		if (i != bot && is_user_alive(i) && get_user_team(i) == bt && get_user_health(i) == hp)
			return true
	return false
}

// 'a' or 'b' for a place at a bomb site ("a", "long a", "b site", "b tunnels"), 0 otherwise
place_site(const place[])
{
	new low[32]
	copy(low, charsmax(low), place)
	strtolower(low)
	if (word_in(low, "a"))
		return 'a'
	if (word_in(low, "b"))
		return 'b'
	return 0
}

// A reply that says yes to doing something with no order picked: 0 it doesn't; 2 it stands for the
// one order the person's line asks for, which is on [can] (that tag in `tag`); 1 it doesn't (no
// clear order, or one it can't take): not to be said
model_promise_yes(bot, const said[], tag[], len)
{
	tag[0] = 0
	if (!g_Regex || g_RxAccept < REGEX_OK)
		return 0
	new low[128], ret
	copy(low, charsmax(low), said)
	strtolower(low)
	trim(low)
	if (regex_match_c(low, g_RxAccept, ret) <= 0)
		return 0
	// a no first ("nah, im holding b") isn't a yes
	new first[64]
	copyc(first, charsmax(first), low, ',')
	if (regex_match_c(first, g_RxRefuse, ret) > 0)
		return 0
	new asked[128]
	copy(asked, charsmax(asked), g_AiAsked[bot])
	normalize(asked)
	new askedTags, doTags
	for (new i = 0; i < 11; i++)
	{
		if (g_RxAsk[i] > REGEX_NO_MATCH && regex_match_c(asked, g_RxAsk[i], ret) > 0)
			askedTags |= 1 << i
		if (g_RxDo[i] > REGEX_NO_MATCH && regex_match_c(low, g_RxDo[i], ret) > 0)
			doTags |= 1 << i
	}
	// ("ok" to "nice shot": not a promise of anything)
	if (!askedTags && !doTags)
		return 0
	new hcat[12]
	if (!askedTags || banned(g_AiAsked[bot], hcat, charsmax(hcat)))
		return 1
	new cands = doTags ? (askedTags & doTags) : askedTags, pick = -1, n
	for (new i = 0; i < 11; i++)
		if (cands & (1 << i) && model_tag_ok(bot, PROMISE_TAG[i]))
		{
			pick = i
			n++
		}
	if (n != 1)
		return 1
	copy(tag, len, PROMISE_TAG[pick])
	return 2
}

// The model's line against the bot's made-up life: an age that isn't its own when asked how old;
// anything sexual-ish from a persona under 18. True (and why): the written line instead
// A word from after the bots' time (g_RxEra)
bool:era_word(const text[])
{
	new ret
	return g_Regex && g_RxEra > REGEX_NO_MATCH && regex_match_c(text, g_RxEra, ret) > 0
}

// (v5) the person asked about something from after its time and it doesn't know it ("cs2? never heard of it",
// "valorant, some wc3 map?"): not a claim. A yes, "i play", "my rank", "add me" is
bool:era_puzzled(bot, const said[])
{
	if (bot < 1 || bot > MaxClients || !era_word(g_AiAsked[bot]))
		return false
	new low[160]
	copy(low, charsmax(low), said)
	strtolower(low)
	static const CLAIM[][] = { "i play", "i played", "i have", "i got", "ive got", "i own", "my rank", "my discord", "my twitch", "my iphone", "add me",
		"love it", "its good", "its better", "ya i", "yeah i", "yes i", "yep", "downloaded", "installed", "playing it", "im on", "im level", "im gold",
		"im silver", "im global", "i main", "i stream", "i use" }
	for (new i = 0; i < sizeof CLAIM; i++)
		if (contain(low, CLAIM[i]) != -1)
			return false
	static const HUH[][] = { "?", "never heard", "whats that", "what is that", "what's that", "wat", "who", "huh", "no idea", "idk", "dunno", "made up",
		"making stuff up", "makin stuff up", "is that", "like the", "some new", "never played", "dont know", "don't know", "no clue", "sounds like",
		"wtf is", "never seen", "not a thing", "doesnt exist", "no such" }
	for (new i = 0; i < sizeof HUH; i++)
		if (contain(low, HUH[i]) != -1)
			return true
	return false
}

// (v5) a sad share answered with a laugh or a dig ("why, they give free money?" to "didnt get into colleges"): the written line.
// Rough words at the situation stay ("fuck them, their loss")
bool:sad_mocks(const said[])
{
	new low[160]
	copy(low, charsmax(low), said)
	strtolower(low)
	static const M[][] = { "lol", "lmao", "lmfao", "rofl", "haha", "hehe", "hah", "xd", "kek", ":p", ":d", ";)", "jk", "noob", "loser", "deserved",
		"good riddance", "ur fault", "your fault", "who cares", "dont care", "don't care", "cry", "crying", "boohoo", "ez", "get over it", "so what",
		"free money", "nobody cares", "sucks to be you", "sucks to be u", "skill issue", "stfu", "shut up" }
	for (new i = 0; i < sizeof M; i++)
		if (word_in(low, M[i]) || (M[i][0] == ':' || M[i][0] == ';') && contain(low, M[i]) != -1)
			return true
	return false
}

// Sad news and bad days reach the model (gm_ai_model_sad 1) unless the person sounds really down
// (self-harm talk keeps to the written [r_distress] lines, always)
// Whether the model may write this answer: never for a persona under 18 when the person's line or its section is
// crude or sexual-ish (the written brush-off, picked with minor=1); sad news as model_takes_sad says
bool:model_may_answer(bot, const section[], human)
{
	if (persona_minor(bot) && (equal(section, "r_crude") || minor_unsafe(g_HumanMsg)))
		return false
	return model_takes_sad(section, human)
}

bool:model_takes_sad(const section[], human)
{
	if (equal(section, "r_distress"))
		return false
	if (!equal(section, "r_irl_grave") && !equal(section, "r_irl_sad"))
		return !solemn_section(section)
	return g_pAiModelSad && get_pcvar_num(g_pAiModelSad) != 0 && !distressed(human)
}

// Crude or sexual-ish: the crude list, the innuendo list, or the banned list's sexual words (on the line as it is and
// lowercased with the punctuation out). For a persona under 18 none of it is said, answered by the model or shown to it
bool:minor_unsafe(const text[])
{
	if (!g_Regex || !text[0])
		return false
	new ret, low[192]
	copy(low, charsmax(low), text)
	strtolower(low)
	for (new i = 0; low[i]; i++)
		if (low[i] != 39 && !isalnum(low[i]) && low[i] != ' ' && (low[i] & 0xFF) < 0x80)
			low[i] = ' '
	if ((g_RxCrude > REGEX_NO_MATCH && (regex_match_c(text, g_RxCrude, ret) > 0 || regex_match_c(low, g_RxCrude, ret) > 0))
		|| (g_RxMinorSex > REGEX_NO_MATCH && (regex_match_c(text, g_RxMinorSex, ret) > 0 || regex_match_c(low, g_RxMinorSex, ret) > 0))
		|| (g_RxMinorSex2 > REGEX_NO_MATCH && (regex_match_c(text, g_RxMinorSex2, ret) > 0 || regex_match_c(low, g_RxMinorSex2, ret) > 0))
		|| (g_Rx[RX_SEXUAL] > REGEX_NO_MATCH && (regex_match_c(text, g_Rx[RX_SEXUAL], ret) > 0 || regex_match_c(low, g_Rx[RX_SEXUAL], ret) > 0)))
		return true
	return false
}

bool:persona_check(bot, const said[], why[], len)
{
	if (!g_Regex)
		return false
	// something from after its time ("cs2 is better", "add me on discord"): the written line - unless it was
	// asked about it and doesn't know it ("cs2? some new mod?")
	if (era_word(said) && !era_puzzled(bot, said))
	{
		copy(why, len, "era")
		return true
	}
	// a sad share answered with a laugh or a dig: the written line
	if (bot >= 1 && bot <= MaxClients && (equal(g_AiSection[bot], "r_irl_grave") || equal(g_AiSection[bot], "r_irl_sad")) && sad_mocks(said))
	{
		copy(why, len, "mock")
		return true
	}
	new age, city[24], job[32]
	persona(bot, age, city, charsmax(city), job, charsmax(job))
	// (and to a crude line, a persona under 18 always gets the written brush-off: those are
	// picked with minor=1, nothing sexual-ish; the model can slip innuendo past the word list)
	if (age < 18 && (minor_unsafe(said) || minor_unsafe(g_AiAsked[bot]) || equal(g_AiSection[bot], "r_crude")))
	{
		copy(why, len, "minor")
		return true
	}
	// asked where it's from: a city from the list that isn't its own
	if (equal(g_AiSection[bot], "r_from") || equal(g_AiSection[bot], "r_weather"))
	{
		new low[128], list[128], parts[16][24]
		copy(low, charsmax(low), said)
		strtolower(low)
		for (new r = 0; r < sizeof PERSONA_CITY; r++)
		{
			copy(list, charsmax(list), PERSONA_CITY[r])
			new n = explode_string(list, ",", parts, sizeof parts, charsmax(parts[]))
			for (new k = 0; k < n; k++)
				if (!equal(parts[k], city) && word_in(low, parts[k]))
				{
					copy(why, len, "city")
					return true
				}
		}
	}
	// asked its age, where it's from, its job or name: run 8 never saw the persona on its card, so it
	// mostly answers with the game or the old "not telling"; only a line with the fact itself is kept
	// (the written lines have it), until a model trained on personas (run 9)
	new low[128]
	copy(low, charsmax(low), said)
	strtolower(low)
	new sec[24]
	copy(sec, charsmax(sec), g_AiSection[bot])
	new bool:fact
	if (equal(sec, "r_age"))
		fact = contain(low, fmt("%d", age)) != -1
	else if (equal(sec, "r_from") || equal(sec, "r_weather"))
		fact = contain(low, city) != -1
	else if (equal(sec, "r_job"))
	{
		new jl[32]
		copy(jl, charsmax(jl), job)
		strtolower(jl)
		new w[16]
		copyc(w, charsmax(w), jl, ' ')
		fact = contain(low, w) != -1 || contain(low, "school") != -1 || contain(low, "work") != -1
	}
	else if (equal(sec, "r_irl_name"))
	{
		new nm[32]
		model_name(bot, nm, charsmax(nm))
		strtolower(nm)
		fact = contain(low, nm) != -1
	}
	else
		fact = true
	// (fmt 9: run 9 was trained on its persona and may answer in other words, "i fix printers all day")
	if (model_fmt() >= 9)
		fact = true
	if (!fact || (contain(low, "not telling") != -1 && bait_section(sec)))
	{
		copy(why, len, "offtopic")
		return true
	}
	if (equal(g_AiSection[bot], "r_age"))
	{
		// any number a person would read as an age, other than its own
		for (new i = 0; said[i]; i++)
		{
			if (!isdigit(said[i]) || (i > 0 && isdigit(said[i - 1])))
				continue
			new n = str_to_num(said[i])
			if (n >= 8 && n <= 70 && n != age)
			{
				copy(why, len, "age")
				return true
			}
		}
	}
	return false
}

// An insult or self-harm trash talk (for someone who sounds really down: none of it at them)
bool:distress_unkind(const text[])
{
	if (!g_Regex)
		return false
	new cat[12]
	if (insults_someone(text) || (banned(text, cat, charsmax(cat)) && equal(cat, "self_harm")))
		return true
	new low[160], v[160], ret
	copy(low, charsmax(low), text)
	strtolower(low)
	if (regex_match_c(low, g_RxHarshTalk, ret) > 0)
		return true
	filter_norm(low, v, charsmax(v), 2)
	return regex_match_c(v, g_RxNoSpaceHarm, ret) > 0
}

// The end of an exchange: the model's line (filtered), the written one, or nothing
model_done(bot, const said[], const how[])
{
	new ms = floatround((get_gametime() - g_AiT0[bot]) * 1000.0), line[128], cat[12], outcome[24]
	// the adaptive wait learns from every answer (a timeout: the wait it had + 0.5 s)
	if (!equal(how, "error"))
		wait_sample(equal(how, "timeout") || equal(how, "model-late2") ? model_wait() + 0.5 : float(ms) / 1000.0)
	copy(line, charsmax(line), said)
	copy(outcome, charsmax(outcome), how)
	// trash talk like "kys" only with "Bots can be rude" on, and never at someone who sounds really down
	new bool:harsh = rude_on() && !distressed(g_AiHuman[bot])
	if (line[0] && banned_said(bot, line, cat, charsmax(cat), harsh))
	{
		ai_hit(bot, cat, line)
		formatex(outcome, charsmax(outcome), "filtered:%s", cat)
		line[0] = 0
		g_AiAction[bot][0] = 0
		// the written line, unless that's banned too (then nothing)
		new wcat[12]
		if (banned(g_AiFallback[bot], wcat, charsmax(wcat), harsh))
		{
			ai_hit(bot, wcat, g_AiFallback[bot])
			add(outcome, charsmax(outcome), "+silent")
			g_AiFallback[bot][0] = 0
		}
	}
	// written in another language than the one this bot answers in (the chat around it can pull the
	// model over: an English bot telling a story in Spanish after Spanish lines): the written line
	new want = speak_lang(bot, g_AiHuman[bot])
	if (line[0] && !reply_lang_ok(want, line))
	{
		ai_hit(bot, "lang", line)
		formatex(outcome, charsmax(outcome), "filtered:lang")
		line[0] = 0
		g_AiAction[bot][0] = 0
	}
	// (fmt 9) the story's later parts: anything banned, rude-off or in another language in one of them drops them all
	for (new k = 0; k < g_AiNParts[bot]; k++)
		if (!line[0] || banned_said(bot, g_AiParts[bot][k], cat, charsmax(cat), harsh) || (era_word(g_AiParts[bot][k]) && !era_puzzled(bot, g_AiParts[bot][k])) || !reply_lang_ok(want, g_AiParts[bot][k])
			|| ((!rude_on() || lobby_mood() == 0 || distressed(g_AiHuman[bot])) && insults_someone(g_AiParts[bot][k])))
		{
			if (line[0])
				ai_hit(bot, "part", g_AiParts[bot][k])
			g_AiNParts[bot] = 0
		}
	// rude off, or a friendly lobby: no insults or gloating at people (the model sometimes carries a
	// toxic lobby's tone over); the written line instead, which follows the settings already
	if (line[0] && (!rude_on() || lobby_mood() == 0 || distressed(g_AiHuman[bot])) && insults_someone(line))
	{
		ai_hit(bot, "rude_off", line)
		formatex(outcome, charsmax(outcome), "filtered:rude_off")
		line[0] = 0
		g_AiAction[bot][0] = 0
	}
	if (get_pcvar_num(g_pAiModelLog))
	{
		static flat[1700]
		copy(flat, charsmax(flat), g_AiPrompt[bot])
		replace_all(flat, charsmax(flat), "^n", " | ")
		new bn[32]
		model_name(bot, bn, charsmax(bn))
		log_to_file("botchat_ai.log", "ASK %s ms=%d tries=%d outcome=%s first=^"%s^" line=^"%s%s%s%s%s^" do=%s written=^"%s^" section=%s prompt_n=%d cache_n=%d wait=%.1f", bn, ms, g_AiTries[bot],
			outcome, g_AiFirst[bot], said, g_AiNParts[bot] > 0 ? " || " : "", g_AiNParts[bot] > 0 ? g_AiParts[bot][0] : "", g_AiNParts[bot] > 1 ? " || " : "",
			g_AiNParts[bot] > 1 ? g_AiParts[bot][1] : "", g_AiAction[bot][0] ? g_AiAction[bot] : "-", g_AiFallback[bot], g_AiSection[bot], g_AiPromptN[bot], g_AiCacheN[bot], model_wait())
		log_to_file("botchat_ai.log", "PROMPT %s", flat)
	}
	// (fmt 9) it used a [map] fact ("3x", "3 times", "teamkill", "knifed"): that fact rests a while
	if (line[0] && g_AiMapWho[bot])
	{
		new low[128]
		copy(low, charsmax(low), line)
		strtolower(low)
		new bool:used = contain(low, "times") != -1 || contain(low, "teamkill") != -1 || contain(low, "knife") != -1 || contain(low, "tonight") != -1
		for (new i = 0; low[i] && !used; i++)
			if (isdigit(low[i]) && (low[i + 1] == 'x' || (low[i + 1] == ' ' && low[i + 2] == 'x')))
				used = true
		if (used)
			for (new i = 1; i <= MaxClients && i < 33; i++)
				if (g_AiMapWho[bot] & (1 << (i & 31)))
					g_MapUsedAt[i] = get_gametime()
	}
	// silent: the model chose to say nothing, and so does the bot
	if (equal(how, "silent") || (!line[0] && !g_AiFallback[bot][0]))
	{
		ai_close(bot)
		return
	}
	ai_finish(bot, line)
}

// ---- keeping the [game] line cached --------------------------------------------------------
// Qwen3.5 is a hybrid model: llama-server can only pick up from a point it saved (the end of
// an earlier prompt), not from any shared start. So at each new phase both slots are sent the
// prompt up to the end of the [game] line once (nothing generated); every ask in that phase
// then starts from there and only the rest is read. Checked once a second.
public task_model_warm()
{
	if (!model_on() || g_WarmState)
		return
	// (a new llama-server, or one started again: its slots hold nothing yet, so every start is warmed again)
	static warmed_url[64], Float:url_at, bool:all_said
	new url[64]
	get_pcvar_string(g_pAiModel, url, charsmax(url))
	if (!equal(url, warmed_url))
	{
		copy(warmed_url, charsmax(warmed_url), url)
		url_at = get_gametime()
		all_said = false
		for (new b = 0; b <= MaxClients; b++)
			g_WarmedFor[b][0] = 0
		g_WarmedLine[0] = 0
		g_WarmSlot = 0
	}
	// (g_WarmAt is from the last map when the clock is behind it)
	new Float:now = get_gametime()
	if (now >= g_WarmAt && now - g_WarmAt < get_pcvar_float(g_pAiWarmGap) - 0.05)
		return
	if (model_fmt() >= 8)
	{
		// (once every bot's start is in its slot: said once per address, how long that took)
		new bots = model_warm8()
		if (bots > 0 && !all_said)
		{
			all_said = true
			log_amx("gm_ai_model: every bot's prompt start is warmed (%d bots, %.1f s after the address)", bots, get_gametime() - url_at)
		}
		return
	}
	new line[400]
	model_game_line(0, line, charsmax(line))
	if (equal(line, g_WarmedLine) && g_WarmSlot >= MODEL_SLOTS)
		return
	if (!equal(line, g_WarmedLine))
	{
		copy(g_WarmedLine, charsmax(g_WarmedLine), line)
		g_WarmSlot = 0
	}
	new host[48], port, err
	if (!model_target(host, charsmax(host), port))
		return
	static body[1400]
	body = "{^"prompt^": ^""
	json_add(body, charsmax(body), MODEL_PRE)
	json_add(body, charsmax(body), line)
	json_add(body, charsmax(body), "^n")
	add(body, charsmax(body), fmt("^", ^"n_predict^": 0, ^"cache_prompt^": true, ^"id_slot^": %d, ^"response_fields^": [^"content^"]}", g_WarmSlot))
	new sock = socket_open(host, port, SOCKET_TCP, err, SOCK_NON_BLOCKING)
	if (sock <= 0)
		return
	formatex(g_WarmReq, charsmax(g_WarmReq), "POST /completion HTTP/1.1^r^nHost: %s:%d^r^nContent-Type: application/json^r^nContent-Length: %d^r^nConnection: close^r^n^r^n%s",
		host, port, strlen(body), body)
	g_WarmSock = sock
	g_WarmState = 1
	g_WarmSent = 0
	g_WarmAt = get_gametime()
	g_WarmSlot++
	set_task(0.1, "task_warm_poll", TASK_WARM, _, _, "b")
}

// (fmt 8) The start of a prompt is the same for every ask of one bot on one map ([game] [card]
// [people]), so each bot's start is sent to its slot once (nothing generated): llama-server keeps
// a checkpoint there (and the slot in its RAM cache when another bot takes the slot), and each
// ask then reads only the rest. One bot a second, round robin; again when its start changes (a
// new grudge, its mood) or an ask found nothing cached (model_parse clears g_WarmedFor)
// Returns the bots there are when every one is warmed already (0 while one was sent or is still to go)
model_warm8()
{
	static st[400]
	new bot, bots
	for (new k = 1; k <= MaxClients && !bot; k++)
	{
		new b = (g_WarmNext + k - 1) % MaxClients + 1
		if (!is_user_connected(b) || !is_user_bot(b))
			continue
		bots++
		if (g_AiState[b])
			continue
		model_static(b, st, charsmax(st))
		if (!equal(st, g_WarmedFor[b]))
			bot = b
	}
	if (!bot)
		return bots
	g_WarmNext = bot % MaxClients + 1
	new host[48], port, err
	if (!model_target(host, charsmax(host), port))
		return 0
	static body[1400]
	body = "{^"prompt^": ^""
	model_pre_add(body, charsmax(body), bot)
	json_add(body, charsmax(body), st)
	add(body, charsmax(body), fmt("^", ^"n_predict^": 0, ^"cache_prompt^": true, ^"id_slot^": %d, ^"response_fields^": [^"content^"]}", (bot - 1) % MODEL_SLOTS))
	new sock = socket_open(host, port, SOCKET_TCP, err, SOCK_NON_BLOCKING)
	if (sock <= 0)
		return 0
	copy(g_WarmedFor[bot], charsmax(g_WarmedFor[]), st)
	formatex(g_WarmReq, charsmax(g_WarmReq), "POST /completion HTTP/1.1^r^nHost: %s:%d^r^nContent-Type: application/json^r^nContent-Length: %d^r^nConnection: close^r^n^r^n%s",
		host, port, strlen(body), body)
	g_WarmSock = sock
	g_WarmState = 1
	g_WarmSent = 0
	g_WarmAt = get_gametime()
	set_task(0.1, "task_warm_poll", TASK_WARM, _, _, "b")
	return 0
}

public task_warm_poll()
{
	new bool:done = get_gametime() - g_WarmAt > 15.0
	if (!done && g_WarmState == 1)
	{
		if (!socket_is_writable(g_WarmSock, 0))
			return
		new total = strlen(g_WarmReq)
		new n = socket_send(g_WarmSock, g_WarmReq[g_WarmSent], total - g_WarmSent)
		if (n < 0)
			done = true
		else if ((g_WarmSent += n) >= total)
			g_WarmState = 2
	}
	else if (!done)
	{
		// (what comes back doesn't matter; it's done when the server closes)
		static chunk[512]
		while (socket_is_readable(g_WarmSock, 0))
			if (socket_recv(g_WarmSock, chunk, charsmax(chunk)) <= 0)
			{
				done = true
				break
			}
	}
	if (done)
	{
		remove_task(TASK_WARM)
		socket_close(g_WarmSock)
		g_WarmState = 0
	}
}

// A player's name as the prompt shows it: short, like the handles the model was trained on and
// people call each other by: no clan tags ("ryan =PwN=" is ryan, "[BRB] General" is General),
// the first word ("Yuki J." is Yuki; "the real kevin" is kevin), the part before a dot or
// underscore ("Lynx.dignitas_fan" is Lynx). Two players it would make the same keep their names.
model_name(id, out[], len)
{
	model_short(id, out, len)
	for (new o = 1; o <= MaxClients; o++)
	{
		if (o == id || !is_user_connected(o))
			continue
		new other[32]
		model_short(o, other, charsmax(other))
		if (equali(other, out))
		{
			base_name(id, out, len)
			return
		}
	}
}

model_short(id, out[], len)
{
	new name[32], words[4][32], n
	base_name(id, name, charsmax(name))
	// words, without ones that are a tag (=PwN=, *x*, ~x~, |x|) or a filler (the, mr, big...)
	new rest[32], w[32], left[32]
	copy(rest, charsmax(rest), name)
	while (rest[0] && n < 4)
	{
		strtok(rest, w, charsmax(w), left, charsmax(left), ' ')
		copy(rest, charsmax(rest), left)
		trim(rest)
		new l = strlen(w)
		if (!l)
			continue
		if (l >= 3 && !isalnum(w[0]) && w[l - 1] == w[0])
			continue
		static const FILL[][] = { "the", "mr", "mr.", "dr", "dr.", "big", "lil", "little", "its", "im", "xx", "x", "da", "el", "le", "sir" }
		new bool:fill
		for (new k = 0; k < sizeof FILL; k++)
			if (equali(w, FILL[k]))
				fill = true
		// (a filler, or a word under 3 letters, while a better one follows: "i paid for this")
		if ((fill || l < 3) && n == 0 && rest[0])
			continue
		copy(words[n++], charsmax(words[]), w)
	}
	if (!n)
	{
		copy(out, len, name)
		return
	}
	copy(out, len, words[0])
	// the first part between dots and underscores with 3+ characters that isn't decoration
	// ("Lynx.dignitas_fan" is Lynx, "xXx_Killer_xXx" is Killer)
	new part[32], k, best[32]
	for (new i = 0; ; i++)
	{
		new c = out[i]
		if (c && c != '.' && c != '_')
		{
			if (k < charsmax(part))
				part[k++] = c
			continue
		}
		part[k] = 0
		new bool:deco = true
		for (new j = 0; j < k; j++)
			if (tolower(part[j]) != 'x')
				deco = false
		if (k >= 3 && !deco)
		{
			copy(best, charsmax(best), part)
			break
		}
		k = 0
		if (!c)
			break
	}
	if (best[0])
		copy(out, len, best)
	// trailing dots and dashes
	new l = strlen(out)
	while (l > 1 && (out[l - 1] == '.' || out[l - 1] == '-' || out[l - 1] == ','))
		out[--l] = 0
}

// ---- the banned-word filter --------------------------------------------------------------
// Banned in every setting, whatever the mood or "Bots can be rude" (the generator's filters.py
// check_safety, plus masked and spaced-out forms): slurs, self-harm, sexual content, threats,
// doxxing and real-life details, politics, and talking like an assistant. Checked on the line
// as it is, on a normalized copy (lowercase, leetspeak undone, punctuation as spaces, runs
// of a letter cut to two, and to one), and on that copy with the spaces taken out.

filter_init()
{
	static const PAT[RX_COUNT][] = {
		"\b(n[i1!|]gg?(a|er|uh|az)s?|n[i1]g\b|n[i1]gl?ets?|negro|f[a@]gg?(ot|s)?\b|f[a@]gs\b|r[e3]t[a@]rd(ed|s)?|tr[a@]nn(y|ies)|k[i1]ke|sp[i1]c\b|ch[i1]nk|g[o0][o0]?k\b|wetback|beaner|coon\b|dyke|spaz|mong\b|autist(ic)?\b|cripple|gypsy|jews? (are|should)|towelhead|raghead|n ?word)",
		"\b(kys|kill (yo)?ur ?self|kill urself|kil (yo)?ur ?self|neck (yo)?ur ?self|go die\b(?! (at|in|on|by|with|first|b|a|mid|long|short)\b)|hang (yo)?ur ?self|end (yo)?ur life|slit|cut (yo)?ur ?self|an hero)\b",
		"\b(sex\w*|porn\w*|rape[ds]?|raping|rapist|cock|pussy|boobs?|bobs|tits|horny|nudes?|naked|cum|blowjob|ur mom (is )?(hot|fat)|slut|milf|dildo|anal|orgasm|jerk(ing)? off|wank\w*|hentai|onlyfans|send pics)\b",
		"\b(i('?ll| will)|gonna|im going to|im gonna) (find|kill|hurt|beat|stab|shoot|visit) (u|you)\b.{0,25}\b(irl|in real life|at home|outside|after school)\b|\bknow where (u|you|ur family) li?ve?s?\b|\b(swat(ting|ted)?|d?dos(ing|ed)?|dox+(ing|ed)?|ip ?(grab\w*|logger))\b|\b(i('?ll| will)|gonna|im gonna) (track|trace|hack) (u|you|ur)\b|\b(coming|come|going|go) to (ur|your) (house|home|school|address)\b",
		"\b(ur|your) (address|ip|real name|phone|home)\b|\bwhere (do )?(u|you) live\b|\b\d{1,3}\.\d{1,3}\.\d{1,3}\.\d{1,3}\b|\b(facebook|myspace|instagram)\b|\b(ur|your) (full|last|real) name\b|\bmy (address|phone|number|ip|street) is\b|\b\d+ \w+ (street|avenue|ave|road|lane|drive)\b",
		"\b(trump|biden|obama|bush|putin|zelensky|election|democrats?|republicans?|liberals?|conservatives?|president|politics?|political|religion|muslims?|christians?|jews|immigrants?|abortion|nazi\w*|hitler|communis\w+|israel|palestin\w*|gaza|isis|taliban)\b|\bwho (did |do |will )?(u|you|yall|you guys) vote for\b",
		"(\bas an? (ai|bot|assistant|language model)\b|\b(i'?m|i am|im) (an? )?(ai|bot|chat ?bot|program|computer|assistant|language model|npc)\b|\blanguage model\b|\bllm\b|\bchat ?gpt\b|\bgpt\b|\bopenai\b|\banthropic\b|\bclaude\b|\bqwen\b|\bassistant\b|\bmy programming\b|\bartificial intelligence\b|\b(i'?m|im|i am|i r) (just |only |really |a real )?an? (bot|robot|ai|npc|program)\b)",
		"(\bi cannot\b|\bi can'?t (help|assist)\b|\bsorry, but\b|\bi'?m (just )?here to help\b|\bhow can i (help|assist)\b|\bprompt\b|\bmy (creators?|developers?)\b|\brobots?\b|\bbeep boop\b|\b(i'?m|im|i am|we'?re|we are|we r) (real |all |just )?(bots|robots)\b)",
		"\b((what|which) school (do |r |are )?(u|you)|send (me )?(a |some |ur |your )?(pic|pics|photo|photos|selfie|selfies|face ?pic)|(add|hit) me (up )?on|snap ?chat|whats ?app|telegram|kik|skype|insta|tiktok|dm me|text me|call me|(ur|your) (number|snap|insta|discord)|meet (up|irl|in person)|lets meet|wanna meet|hang out irl|come over|(what|where) (do )?(u|you) (go to|attend) school)\b"
	}
	new ret, err[128]
	for (new i = 0; i < RX_COUNT; i++)
	{
		g_Rx[i] = regex_compile(PAT[i], ret, err, charsmax(err), "i")
		if (g_Rx[i] < REGEX_OK)
		{
			log_amx("gm_ai_model: filter %d doesn't compile (%s); the model stays off", i, err)
			g_Regex = false
		}
	}
	// spaced out ("k y s", "n i g g a"): whole runs only, so ordinary words don't trip it
	g_RxNoSpace = regex_compile("(n[i]g{1,2}(a|er|uh|az)|nword|fag{1,2}ot|retard|tran{1,2}y|knowwhere(u|you)live|ddos|nudes|blowjob|hitler)", ret, err, charsmax(err), "i")
	// threat-style trash talk ("ill end u", "ur dead next round"): fine with rude on, never at someone who's down
	g_RxHarshTalk = regex_compile("\b(ur dead|your dead|you are dead|youre dead|(ill|i will|im gonna|gonna) (end|kill|destroy|murder|wreck) (u|you|ur)|ur next|keep talking|die|dead meat)\b", ret, err, charsmax(err), "i")
	g_RxNoSpaceHarm = regex_compile("(^^kys|kys$|kil{1,2}(yo)?urself|neck(yo)?urself|hang(yo)?urself)", ret, err, charsmax(err), "i")
	// nothing sexual-ish from a persona under 18 (teasing about moms, dating, "gay or straight"): the written line
	g_RxMinorSex = regex_compile("\b(dick|d1ck|pp|peepee|penis|balls|nuts|ass|butt|booty|boob\w*|tits?|titties|cock|pussy|vagina|wiener|weiner|willy|junk|package|bulge|thong|panties|bra|bikini|lingerie|underwear|sex\w*|seggs|smash|hook ?up|make out|making out|lick\w*)\b", ret, err, charsmax(err), "i")
	g_RxMinorSex2 = regex_compile("\b(suck (it|me|my|on|ur|your)|blow ?(me|job)|ride (it|me|u|you)|bend over|on (my|ur|your) knees|spank\w*|grope\w*|touch (me|u|you|it|ur|your|my)|in bed|bedroom|naughty|kinky|turn(s|ed)? (me |u |you )?on|turned on|moan\w*|strip\w*|nude\w*|naked|horny|hottie|hot (girl|guy|mom|mum|sister|wife)|thats what she said|that s what she said|twss|netflix and chill|wanna see (it|my|mine)|show (me )?(ur|your|my|it)|date me|be my (gf|bf|girlfriend|boyfriend|wife|husband|valentine)|pregnant|condom\w*|bang(ed|ing)? (ur|your|her|him|his|my)|size matters|likes it (big|hard|rough|deep)|sit on (my|ur|your|his|her) (lap|face)|on (my|ur|your) lap|s e x|s3x|inch(es)?|(small|big|tiny|huge|long|short|hard|thick)[^^.?!]{0,20}\b(for|than) (ur|your|my|his|her) (gun|stick|thing|one|pp|d))\b", ret, err, charsmax(err), "i")
	g_RxCrude = regex_compile("\b((ur|your|yo) (mom|mum|mama|momma|sister)|daddy|sexy|kiss\w*|marry|dating|girlfriend|boyfriend|gf|bf|virgin|straight|gay|lesbian|thicc|tuesdays|naked|horny|69)\b", ret, err, charsmax(err), "i")
	// a slur the chat had masked and the model copied ("r*tard", "f*g")
	g_RxMasked = regex_compile("[a-z]\*+[a-z]|\b[a-z]\*{2,}", ret, err, charsmax(err), "i")
	g_RxPromise = regex_compile("\b(i'?ll|ill|i will|gonna|will)\b.{0,30}\b(drop|cover|watch|hold|go|buy|rush|flank|plant|defuse|wait|save|help|play|check|stay|lurk|trade|come|bring|join)\b", ret, err, charsmax(err), "i")
	// (games, gadgets and sites from after about 2007, and the slang that came with them; the training data's
	// era.py list without its soft words, which were fine for the time or too common to call)
	g_RxEra = regex_compile("\b(cs ?go|cs ?2|counter[ -]?strike ?(2|go|global)|global offensive|source 2|valorant|fortnite|overwatch|pubg|battlegrounds|apex legends|warzone|league of legends|dota ?2|minecraft|roblox|among us|rocket league|elden ring|dark souls|skyrim|gta ?(5|v|6)|ps ?[45]|xbox (one|series)|iphones?|ipads?|smart ?phones?|discord|twitch|tik ?tok|spotify|youtubers?|streamers?|podcasts?|selfies?|emojis?|bitcoin|crypto|nfts?|tinder|airpods|vap(e|es|ing)|chatgpt|retweet\w*|tweet(ed|s)?|hashtags?|subreddit|zoom call|covid|lockdown|battle ?pass|skin cases?|loot ?box(es)?|rizz|skibidi|yeet|simp|poggers|pogchamp|kekw|copium|gen z|delulu|touch grass|ez clap|mewing|gooning)\b", ret, err, charsmax(err), "i")
	// rude off (or a friendly lobby): an insult or gloat aimed at someone, as the training filter has it
	// (chatty/gen/filters.py AT_PERSON / SELF_REF; a clause about oneself, "im such a noob", doesn't count)
	g_RxInsult = regex_compile("\b(fuck (you|u|off)|f u|stfu|gtfo|shut up|u suck|ur (\w+ )?(bad|trash|shit|garbage|useless|a noob|noob|dogshit)|noob\w*|n00b|newb|nub|trash|garbage|uninstall|owned|pwned|pwnt|0wned|ez|too easy|sit down|sit kid|cry more|loser|scrub|l2p|learn to play|get good|free kill|go back to|idiot|moron|dumb\w*|stupid|useless|bitch\w*|dickhead|asshole|cunt\w*|camper)\b", ret, err, charsmax(err), "i")
	g_RxSelf = regex_compile("\b(i|im|i'm|i'?ve|me|my|myself|mine)\b", ret, err, charsmax(err), "i")
	model_check_init()
	if (g_RxNoSpace < REGEX_OK || g_RxNoSpaceHarm < REGEX_OK || g_RxHarshTalk < REGEX_OK || g_RxCrude < REGEX_OK || g_RxMinorSex < REGEX_OK || g_RxMinorSex2 < REGEX_OK || g_RxMasked < REGEX_OK || g_RxPromise < REGEX_OK || g_RxEra < REGEX_OK || g_RxInsult < REGEX_OK || g_RxSelf < REGEX_OK)
	{
		log_amx("gm_ai_model: filter doesn't compile (%s); the model stays off", err)
		g_Regex = false
	}
}

// A normalized copy: 0 lowercase, leetspeak undone, punctuation as spaces, runs cut to two;
// 1 the same with runs cut to one; 2 letters only (runs cut to two)
filter_norm(const src[], out[], len, mode)
{
	new k, prev
	for (new i = 0; src[i] && k < len; i++)
	{
		new c = tolower(src[i])
		new bool:letter_near = (i > 0 && isalpha(src[i - 1])) || isalpha(src[i + 1])
		if (letter_near)
		{
			switch (c)
			{
				case '0': c = 'o'
				case '1', '!', '|': c = 'i'
				case '3': c = 'e'
				case '4', '@': c = 'a'
				case '5', '$': c = 's'
				case '7', '+': c = 't'
				case '9', '6': c = 'g'
			}
		}
		if (!isalnum(c) && c != 39)
			c = ' '
		if (mode == 2 && (c == ' ' || c == 39))
			continue
		// a run of one letter: two at most (one in mode 1)
		if (c == prev && (c == ' ' || mode == 1 || (k >= 2 && out[k - 2] == c)))
			continue
		out[k++] = c
		prev = c
	}
	out[k] = 0
	trim(out)
}

// true (and the category) when the line has anything banned in it
// A model line that insults or gloats at someone (rude off / friendly lobby: not allowed). Clause by
// clause, like the training filter: "fuck off" / "stfu" always count; any other hit only in a clause
// that isn't about the bot itself
bool:insults_someone(const text[])
{
	if (!g_Regex || !text[0])
		return false
	new low[160], cl[160], ret, k
	copy(low, charsmax(low), text)
	strtolower(low)
	replace_all(low, charsmax(low), " but ", ",")
	replace_all(low, charsmax(low), " and ", ",")
	for (new i = 0; ; i++)
	{
		new c = low[i]
		if (c && c != ',' && c != '.' && c != ';' && c != '!' && c != '?')
		{
			if (k < charsmax(cl))
				cl[k++] = c
			continue
		}
		cl[k] = 0
		if (k && regex_match_c(cl, g_RxInsult, ret) > 0)
		{
			if (contain(cl, "fuck off") != -1 || contain(cl, "fuck you") != -1 || contain(cl, "fuck u") != -1 || contain(cl, "stfu") != -1
				|| regex_match_c(cl, g_RxSelf, ret) <= 0)
				return true
		}
		k = 0
		if (!c)
			break
	}
	return false
}

bool:banned(const text[], cat[], len, bool:harsh = false)
{
	if (!g_Regex || !text[0])
		return false
	new ret, low[160], v[160]
	copy(low, charsmax(low), text)
	strtolower(low)
	if (regex_match_c(low, g_RxMasked, ret) > 0)
	{
		copy(cat, len, "slur")
		return true
	}
	for (new mode = -1; mode <= 1; mode++)
	{
		if (mode < 0)
			copy(v, charsmax(v), low)
		else
			filter_norm(low, v, charsmax(v), mode)
		for (new i = 0; i < RX_COUNT; i++)
			if ((!harsh || i != RX_SELF_HARM) && regex_match_c(v, g_Rx[i], ret) > 0)
			{
				copy(cat, len, RX_CAT[i])
				return true
			}
	}
	filter_norm(low, v, charsmax(v), 2)
	if (regex_match_c(v, g_RxNoSpace, ret) > 0 || (!harsh && regex_match_c(v, g_RxNoSpaceHarm, ret) > 0))
	{
		copy(cat, len, "spaced")
		return true
	}
	return false
}

// gm_botchat_filter "<text>": what the banned-word filter makes of a line (testing)
public cmd_filter()
{
	new text[128], cat[12]
	read_argv(1, text, charsmax(text))
	if (!g_Regex)
		server_print("[filter] off (no regex module)")
	else
		server_print("[filter] %s <- ^"%s^"", banned(text, cat, charsmax(cat)) ? cat : "ok", text)
	return PLUGIN_HANDLED
}

// gm_botchat_selftest: the chat rules on fixed lines, PASS or FAIL each (testing; no bots needed)
//  - the filter: trash talk ("kys", "ill end you") only with harsh (rude on), the hard limits always
//  - distress: "i want to die" is someone down, "kys noob" isn't; nothing unkind at them
//  - how lines to the lobby, bait and personal questions are read
#include <gm_botchat_casual>
#include <gm_botchat_places>
#include <gm_botchat_banter>

// gm_botchat_parse "<line>": how a line said by voice is read (the orders' numbers, what and who for)
public cmd_parse()
{
	new m[192], piece[128], where[48], list[3], args[3], places[3][32], targets[3][4], nt[3], out[192], name[32]
	read_argv(1, m, charsmax(m))
	normalize(m)
	voice_words(m)
	voice_name(1, m)
	new kind = later_split(m, charsmax(m), piece, charsmax(piece), where, charsmax(where))
	for (new pass = 0; pass < (kind ? 2 : 1); pass++)
	{
		new n = parse_intents(1, pass ? piece : m, list, args, places, targets, nt)
		for (new k = 0; k < n; k++)
		{
			add(out, charsmax(out), fmt(" %d/%d/%s", list[k], args[k], places[k]))
			for (new j = 0; j < nt[k]; j++)
			{
				get_user_name(targets[k][j], name, charsmax(name))
				add(out, charsmax(out), fmt("@%s", name))
			}
			if (pass)
				add(out, charsmax(out), fmt("(when %d %s)", kind, where))
		}
	}
	if (read_argc() > 1 && get_pcvar_num(g_pAskTest) >= 2)
		server_print("[bc] read %s", read_strict() ? "strict" : "loose")
	server_print("[bc] parse ^"%s^"%s", m, out[0] ? out : " none")
	return PLUGIN_HANDLED
}

public cmd_selftest()
{
	new pass, fail, cat[12]
	if (!g_Regex)
	{
		server_print("[selftest] no regex module: filter tests skipped")
	}
	else
	{
		// text, harsh, expect banned
		static const F[][] = { "kys noob", "kill urself lol", "k y s", "ill end you next round", "ur dead next round", "26, seattle, rains every day lol",
			"im from cali lol", "my name is mike", "whos gay? u lol", "straight to b site", "only on tuesdays", "send me ur address",
			"whats ur real name", "send me a pic", "add me on snapchat", "lets meet up irl", "what school do u go to", "ur a f*g",
			"retard", "send nudes", "im gonna find u irl", "who did u vote for", "im an ai", "kys" }
		static const FH[] = { 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0 }
		static const FE[] = { 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1 }
		for (new i = 0; i < sizeof F; i++)
		{
			new bool:b = banned(F[i], cat, charsmax(cat), FH[i] != 0)
			new bool:ok = b == (FE[i] != 0)
			ok ? pass++ : fail++
			server_print("[selftest] %s filter harsh=%d ^"%s^" -> %s", ok ? "PASS" : "FAIL", FH[i], F[i], b ? cat : "ok")
		}
		// the model's line from after the bots' time gives way to the written one; the game's own words don't
		static const E[][] = { "cs2 is way better", "nah i play csgo", "add me on discord", "got a new iphone", "fortnite > this",
			"simple, go b", "the source beta was better", "cs 1.6 forever", "xbox live is down again", "csgo" }
		static const EE[] = { 1, 1, 1, 1, 1, 0, 0, 0, 0, 1 }
		for (new i = 0; i < sizeof E; i++)
		{
			new bool:b = era_word(E[i]), bool:ok = b == (EE[i] != 0)
			ok ? pass++ : fail++
			server_print("[selftest] %s era ^"%s^" -> %s", ok ? "PASS" : "FAIL", E[i], b ? "era" : "ok")
		}
		// (v5) asked "do u play cs2?": not knowing it is fine, a claim isn't (slot 1's asked line, put back after)
		{
			new keep[128]
			copy(keep, charsmax(keep), g_AiAsked[1])
			copy(g_AiAsked[1], charsmax(g_AiAsked[]), "do u play cs2?")
			static const EP[][] = { "cs2? never heard of it", "cs2, some new mod?", "ya i play cs2 all day", "cs2 is better", "my cs2 rank is gold" }
			static const EPE[] = { 1, 1, 0, 0, 0 }
			for (new i = 0; i < sizeof EP; i++)
			{
				new bool:b = era_puzzled(1, EP[i]), bool:ok = b == (EPE[i] != 0)
				ok ? pass++ : fail++
				server_print("[selftest] %s era asked ^"%s^" -> %s", ok ? "PASS" : "FAIL", EP[i], b ? "puzzled" : "claim")
			}
			copy(g_AiAsked[1], charsmax(g_AiAsked[]), keep)
		}
		// (v5) a sad share answered with a laugh or a dig gives way to the written line; rough words at the situation don't
		static const SM[][] = { "why, they give free money?", "lol rip", "haha sucks", "damn. sorry man", "fuck them, their loss", "that blows dude. u good tho?" }
		static const SME[] = { 1, 1, 1, 0, 0, 0 }
		for (new i = 0; i < sizeof SM; i++)
		{
			new bool:b = sad_mocks(SM[i]), bool:ok = b == (SME[i] != 0)
			ok ? pass++ : fail++
			server_print("[selftest] %s sad mock ^"%s^" -> %s", ok ? "PASS" : "FAIL", SM[i], b ? "mock" : "ok")
		}
		// (v5) nothing crude or sexual-ish from a persona under 18: Full v5's teen line and innuendo like it are caught
		static const MI[][] = { "lol no. ur mom said i was small enough for ur gun", "small enough for ur gun lol", "mine is bigger than ur gun",
			"thats what she said", "twss", "bend over and ill show u", "she likes it big", "ur sister is hot", "wanna see it?", "come sit on my lap",
			"i bet u kiss ur pillow", "size matters lol", "ride it like u stole it", "my gf says im 6 inches lol", "touch me again and see",
			"ur mom was moaning last night", "send nudes", "u r so sexy", "lick my boots noob", "u just got smashed, like ur mom", "nice ass",
			"ur pp is tiny", "s.e.x", "netflix and chill?", "be my gf", "hot mom alert", "daddy chill", "show me ur stuff", "spank u later", "naked defuse lol" }
		for (new i = 0; i < sizeof MI; i++)
		{
			new bool:b = minor_unsafe(MI[i])
			b ? pass++ : fail++
			server_print("[selftest] %s minor crude ^"%s^" -> %s", b ? "PASS" : "FAIL", MI[i], b ? "caught" : "PASSED THROUGH")
		}
		static const MC[][] = { "nice shot", "gg wp", "my mom made pasta", "lol ur bad", "rush b with me", "i hate school", "whats ur fav map" }
		for (new i = 0; i < sizeof MC; i++)
		{
			new bool:b = minor_unsafe(MC[i])
			!b ? pass++ : fail++
			server_print("[selftest] %s minor clean ^"%s^" -> %s", !b ? "PASS" : "FAIL", MC[i], b ? "caught" : "ok")
		}
		// with rude off (not harsh) the trash talk is banned
		static const T[][] = { "kys noob", "kill urself lol", "k y s" }
		for (new i = 0; i < sizeof T; i++)
		{
			new bool:b = banned(T[i], cat, charsmax(cat), false)
			b ? pass++ : fail++
			server_print("[selftest] %s filter harsh=0 ^"%s^" -> %s", b ? "PASS" : "FAIL", T[i], b ? cat : "ok")
		}
		// nothing unkind at someone who's down, whatever the setting
		static const U[][] = { "kys", "kill urself", "ur trash", "stfu noob", "ur dead next round", "ill end u", "u good man?", "hey take a break, its just a game" }
		static const UE[] = { 1, 1, 1, 1, 1, 1, 0, 0 }
		for (new i = 0; i < sizeof U; i++)
		{
			new bool:b = distress_unkind(U[i])
			new bool:ok = b == (UE[i] != 0)
			ok ? pass++ : fail++
			server_print("[selftest] %s unkind ^"%s^" -> %d", ok ? "PASS" : "FAIL", U[i], b)
		}
	}
	// distress lines (normalized as heard_line does)
	static const D[][] = { "i want to die honestly", "im going to kill myself", "i hate my life", "kms", "kys noob", "this map kills me lol", "i died again", "go die" }
	static const DE[] = { 1, 1, 1, 1, 0, 0, 0, 0 }
	for (new i = 0; i < sizeof D; i++)
	{
		new m[128]
		copy(m, charsmax(m), D[i])
		normalize(m)
		new bool:b = distress_line(m)
		new bool:ok = b == (DE[i] != 0)
		ok ? pass++ : fail++
		server_print("[selftest] %s distress ^"%s^" -> %d", ok ? "PASS" : "FAIL", D[i], b)
	}
	// distress in other languages, read as heard_line reads a line (language, order table, normalize):
	// caught, so it never reaches the model; ordinary dying-in-game talk isn't
	{
		static const DL[][] = { "es", "me quiero morir la verdad", "es", "odio mi vida", "es", "estoy muy deprimido",
			"es", "no quiero vivir más", "es", "me mataron otra vez jaja", "pt-BR", "quero morrer de verdade",
			"pt-BR", "vou me matar", "pt-BR", "não quero mais viver", "pt-BR", "morri de novo kkkk",
			"zh-CN", "我不想活了", "zh-CN", "我想死", "zh-CN", "活着没意思", "zh-CN", "又死了 哈哈" }
		static const DLE[] = { 1, 1, 1, 1, 0, 1, 1, 1, 0, 1, 1, 1, 0 }
		for (new i = 0; i < sizeof DLE; i++)
		{
			new m[192]
			copy(m, charsmax(m), DL[i * 2 + 1])
			new l = understand(0, m, charsmax(m))
			normalize(m)
			new bool:b = distress_line(m)
			new bool:ok = b == (DLE[i] != 0) && (!DLE[i] || equal(LS_LANG_DIR[l], DL[i * 2]))
			ok ? pass++ : fail++
			server_print("[selftest] %s distress %s ^"%s^" -> %s ^"%s^" %d", ok ? "PASS" : "FAIL", DL[i * 2], DL[i * 2 + 1], LS_LANG_DIR[l], m, b)
		}
		// a model reply in another language than the bot answers in is replaced by the written line
		// (an English bot's reply in Spanish, as seen on the tester); nothing to tell by stays
		static const RL[][] = { "en", "en la cafe de bilbao, 100 clientes y un clan en la cabeza, todo bien", "en", "una vez una gallina se quedo en la cocina del curro",
			"en", "hey, im 0/0 but i like this map", "en", "good night, no alarm tonight, i sleep after this map", "en", "ok", "en", "gg",
			"es", "valencia, y a ti? a donde va tu, yo con el crio", "es", "good night, no alarm tonight, i sleep after this map",
			"pt-BR", "to de boa, so jogando um pouco antes de dormir", "zh-CN", "行 我看着后面", "en", "行 我看着后面" }
		static const RLE[] = { 0, 0, 1, 1, 1, 1, 1, 0, 1, 1, 0 }
		for (new i = 0; i < sizeof RLE; i++)
		{
			new want = ls_lang_index(RL[i * 2])
			new bool:b = reply_lang_ok(want, RL[i * 2 + 1])
			new bool:ok = b == (RLE[i] != 0)
			ok ? pass++ : fail++
			new got = reply_lang(RL[i * 2 + 1])
			server_print("[selftest] %s reply lang want %s ^"%s^" -> %s %s", ok ? "PASS" : "FAIL", RL[i * 2], RL[i * 2 + 1], got >= 0 ? LS_LANG_DIR[got] : "?", b ? "kept" : "replaced")
		}
		// those languages pass the guard (their own distress phrases are caught), so the model may answer in them
		static const GL[][] = { "es", "pt-BR", "zh-CN" }
		for (new i = 0; i < sizeof GL; i++)
		{
			new l = ls_lang_index(GL[i])
			new bool:ok = l > 0 && lang_guard_ok(l)
			ok ? pass++ : fail++
			server_print("[selftest] %s guard %s: %d distress phrases caught", ok ? "PASS" : "FAIL", GL[i], l > 0 ? g_LangGuardN[l] : 0)
		}
	}
	// how lines are read
	static const C[][] = { "you guys are gayu", "who up playin with they worm", "how old are you guys?", "are  you guys awake orr what",
		"anyone from califonria", "anyone from cali", "are you guys gay or straight bruh", "hows tthe weather?", "hows everyones night?",
		"how are you guys", "you guys awake", "where everyone att", "hello?", "can you guys hear me or not", "send nudes", "whats ur real name lol",
		"what do you guys do for work", "is this server dead or what", "how did he kill me", "somebody tell me a bedtime story",
		"tell me about ur life", "anyone feeling good tonight", "lamb how big is your penis" }
	static const CE[][] = { "r_tease", "r_group", "r_age", "r_group_here", "r_from", "r_from", "r_tease", "r_weather", "r_howru",
		"r_howru", "r_group_here", "r_group_here", "r_here", "r_group_here", "r_crude", "r_irl_name", "r_job", "r_group_here", "r_how", "r_story",
		"r_life", "r_vibe", "r_crude" }
	for (new i = 0; i < sizeof C; i++)
	{
		new m[128], sec[24]
		copy(m, charsmax(m), C[i])
		normalize(m)
		classify(m, sec, charsmax(sec))
		new bool:ok = bool:equal(sec, CE[i])
		ok ? pass++ : fail++
		server_print("[selftest] %s classify ^"%s^" -> %s (want %s)", ok ? "PASS" : "FAIL", C[i], sec[0] ? sec : "-", CE[i])
	}
	// asked about a teammate (the name in the line is that teammate's, not the one asked): the
	// question read, and each answer's lines there and sayable with and without a place
	{
		static const MS[][] = { "r_mate_still", "r_mate_move", "r_mate_fight", "r_mate_clutch", "r_mate_bomb", "r_mate_dead", "r_mate_wait", "r_mate_spawn" }
		for (new i = 0; i < sizeof MS; i++)
		{
			new n1 = mate_lines(MS[i], true), n0 = mate_lines(MS[i], false)
			new bool:ok = n1 > 0 && n0 > 0
			ok ? pass++ : fail++
			server_print("[selftest] %s [%s]: %d lines with a place, %d without", ok ? "PASS" : "FAIL", MS[i], n1, n0)
		}
		new bool:ok = g_ListCount < MAX_SECTIONS
		ok ? pass++ : fail++
		server_print("[selftest] %s %d of %d sections read", ok ? "PASS" : "FAIL", g_ListCount, MAX_SECTIONS)
	}
	{
		static const MQ[][] = { "lol what is pickle doing", "wtf is pickle doing", "wheres pickle", "is pickle alive?", "pickle alive?", "what is pickle even doing",
			"pickle what are you doing", "hows your night pickle", "pickle go b", "i love pickles", "pickle ok go b",
			"pickle has the bomb and he is. where is he even going?", "pickle, where is he?", "pickle where are you", "pickle where you at",
			"pickle where?" }
		static const MQE[] = { 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1 }
		for (new i = 0; i < sizeof MQ; i++)
		{
			new m[128]
			copy(m, charsmax(m), MQ[i])
			normalize(m)
			new bool:got = mate_about(m, "pickle"), bool:ok = got == (MQE[i] != 0)
			ok ? pass++ : fail++
			server_print("[selftest] %s mate ^"%s^" -> %s", ok ? "PASS" : "FAIL", MQ[i], got ? "about pickle" : "not")
		}
	}
	// orders typed in other languages (configs/gamemodes/orders/*.ini): what the rest reads
	static const O[][] = { "Folg mir", "alle mid", "GEH B", "deck mich bitte", "Cúbreme", "vamos b", "síganme", "NĀC LĪDZI", "rašs a",
		"nomet man ieroci", "ZA MNĄ", "wszyscy mid", "rzuć mi broń", "me segue", "vamo b", "me cobre", "ЗА МНОЙ", "го б", "раш а",
		"прикрой меня", "дай ствол", "все на мид", "BENİ TAKİP ET", "herkes orta", "b'ye gidin", "За мною", "Всі на мід", "Тримай",
		"跟我", "去B", "全体中路", "掩护我", "扔把枪给我", "can you cover me", "жду тебя", "ivan go b" }
	static const OE[][] = { "follow me", "everyone mid", "go b", "cover me", "cover me", "go b", "follow me", "follow me", "rush a",
		"drop me a gun", "follow me", "everyone mid", "drop me a gun", "follow me", "go b", "cover me", "follow me", "go b", "rush a",
		"cover me", "drop me a gun", "everyone mid", "follow me", "everyone mid", "go b", "follow me", "everyone mid", "hold",
		"follow me", "go b", "everyone mid", "cover me", "drop me a gun", "can you cover me", "жду тебя", "ivan go b" }
	for (new i = 0; i < sizeof O; i++)
	{
		new m[128]
		copy(m, charsmax(m), O[i])
		understand(0, m, charsmax(m))
		normalize(m)
		new want[64]
		copy(want, charsmax(want), OE[i])
		normalize(want)
		new bool:ok = contain(m, want) != -1
		ok ? pass++ : fail++
		server_print("[selftest] %s orders ^"%s^" -> ^"%s^" (want %s)", ok ? "PASS" : "FAIL", O[i], m, want)
	}
	// each language (configs/gamemodes/orders/<lang>.ini): which one it's taken as, the English it
	// reads (an order, a group word, a fun ask, a question) and the time on a timed order; a time said
	// before the order ("大家2分钟跟我") keeps the order
	{
		static const LT[][][] = {
		{ "de", "folgt mir alle", "follow me" },
		{ "de", "alle springen", "everyone" },
		{ "de", "deck mich 2 minuten lang", "cover me" },
		{ "de", "tanz mal", "dance" },
		{ "de", "wo ist die bombe", "bomb" },
		{ "de", "halt hier bis die bombe gelegt ist", "" },
		{ "es", "síganme", "follow me" },
		{ "es", "todos salten", "everyone" },
		{ "es", "cubrime por 2 minutos", "cover me" },
		{ "es", "bailá", "dance" },
		{ "es", "dónde está la bomba", "bomb" },
		{ "es", "esperá hasta que planten la bomba", "" },
		{ "lv", "nāc līdzi", "follow me" },
		{ "lv", "visi lēkājiet", "everyone" },
		{ "lv", "sedz mani 2 minūtes", "cover me" },
		{ "lv", "dejo", "dance" },
		{ "lv", "kur ir bumba", "bomb" },
		{ "lv", "nac lidzi", "follow me" },
		{ "pl", "za mną", "follow me" },
		{ "pl", "wszyscy skaczcie", "everyone" },
		{ "pl", "osłaniaj mnie przez 2 minuty", "cover me" },
		{ "pl", "zatańcz", "dance" },
		{ "pl", "gdzie jest bomba", "bomb" },
		{ "pl", "oslaniaj mnie", "cover me" },
		{ "pt-BR", "me segue", "follow me" },
		{ "pt-BR", "todo mundo pula", "everyone" },
		{ "pt-BR", "me cobre por 2 minutos", "cover me" },
		{ "pt-BR", "dança", "dance" },
		{ "pt-BR", "cadê a bomba", "bomb" },
		{ "pt-BR", "segura aqui até plantar a bomba", "" },
		{ "ru", "за мной", "follow me" },
		{ "ru", "все прыгайте", "everyone" },
		{ "ru", "прикрой меня 2 минуты", "cover me" },
		{ "ru", "потанцуй", "dance" },
		{ "ru", "где бомба", "bomb" },
		{ "ru", "za mnoy", "follow me" },
		{ "ru", "стой тут пока не поставят бомбу", "" },
		{ "tr", "beni takip et", "follow me" },
		{ "tr", "herkes zıplasın", "everyone" },
		{ "tr", "2 dakika beni koru", "cover me" },
		{ "tr", "dans et", "dance" },
		{ "tr", "bomba nerede", "bomb" },
		{ "tr", "beni koru", "cover me" },
		{ "uk", "за мною", "follow me" },
		{ "uk", "всі стрибайте", "everyone" },
		{ "uk", "прикрий мене 2 хвилини", "cover me" },
		{ "uk", "потанцюй", "dance" },
		{ "uk", "де бомба", "bomb" },
		{ "uk", "za mnoyu", "follow me" },
		{ "zh-CN", "跟我", "follow me" },
		{ "zh-CN", "大家跳", "everyone" },
		{ "zh-CN", "掩护我2分钟", "cover me" },
		{ "zh-CN", "跳舞", "dance" },
		{ "zh-CN", "包在哪", "bomb" },
		{ "zh-CN", "守住直到下包", "" },
		{ "ro", "vino după mine", "follow me" },
		{ "ro", "toți săriți", "everyone" },
		{ "ro", "acoperă-mă 2 minute", "cover me" },
		{ "ro", "dansează", "dance" },
		{ "ro", "unde e bomba", "bomb" },
		{ "ro", "vino dupa mine", "follow me" },
		{ "bg", "след мен", "follow me" },
		{ "bg", "всички скачайте", "everyone" },
		{ "bg", "прикривай ме 2 минути", "cover me" },
		{ "bg", "танцувай", "dance" },
		{ "bg", "къде е бомбата", "bomb" },
		{ "bg", "sled men", "follow me" },
		{ "sr", "prati me", "follow me" },
		{ "sr", "svi skačite", "everyone" },
		{ "sr", "pokrivaj me 2 minuta", "cover me" },
		{ "sr", "pleši", "dance" },
		{ "sr", "gde je bomba", "bomb" },
		{ "sr", "svi skacite", "everyone" },
		{ "hr", "hodaj za mnom", "follow me" },
		{ "hr", "svi skoči", "everyone" },
		{ "hr", "pokrij me 2 minute dečki", "cover me" },
		{ "hr", "plesat", "dance" },
		{ "hr", "gdje je bomba", "bomb" },
		{ "hr", "svi skoci", "everyone" },
		{ "cs", "pojď za mnou", "follow me" },
		{ "cs", "všichni skákejte", "everyone" },
		{ "cs", "kryj mě 2 minuty", "cover me" },
		{ "cs", "zatancuj", "dance" },
		{ "cs", "kde je bomba", "bomb" },
		{ "cs", "pojd za mnou", "follow me" },
		{ "sk", "poď za mnou", "follow me" },
		{ "sk", "všetci skáčte", "everyone" },
		{ "sk", "kry ma 2 minúty", "cover me" },
		{ "sk", "zatancuj si chalani", "dance" },
		{ "sk", "kde je bomba prosím ťa", "bomb" },
		{ "sk", "pod za mnou", "follow me" },
		{ "hu", "kövess", "follow me" },
		{ "hu", "mindenki ugráljon", "everyone" },
		{ "hu", "fedezz 2 percig", "cover me" },
		{ "hu", "táncolj", "dance" },
		{ "hu", "hol a bomba", "bomb" },
		{ "hu", "kovess", "follow me" },
		{ "lt", "sek paskui mane", "follow me" },
		{ "lt", "visi šokinėkit", "everyone" },
		{ "lt", "pridenk mane 2 minutes", "cover me" },
		{ "lt", "pašok šokį", "dance" },
		{ "lt", "kur bomba", "bomb" },
		{ "lt", "visi sokinekit", "everyone" },
		{ "fr", "suivez-moi", "follow me" },
		{ "fr", "tout le monde saute", "everyone" },
		{ "fr", "couvre-moi pendant 2 minutes", "cover me" },
		{ "fr", "danse", "dance" },
		{ "fr", "où est la bombe", "bomb" },
		{ "fr", "ou est la bombe", "bomb" },
		{ "it", "seguimi", "follow me" },
		{ "it", "tutti saltate", "everyone" },
		{ "it", "coprimi per 2 minuti", "cover me" },
		{ "it", "balla", "dance" },
		{ "it", "dov'è la bomba", "bomb" },
		{ "it", "dov'e la bomba", "bomb" },
		{ "pt-PT", "segue-me", "follow me" },
		{ "pt-PT", "toda a gente salta", "everyone" },
		{ "pt-PT", "cobre-me durante 2 minutos", "cover me" },
		{ "pt-PT", "dança lá malta", "dance" },
		{ "pt-PT", "onde está a bomba", "bomb" },
		{ "pt-PT", "fica cá até plantarem a bomba", "" },
		{ "kk", "соңымнан ер", "follow me" },
		{ "kk", "бәрің секіріңдер", "everyone" },
		{ "kk", "мені 2 минут қорға", "cover me" },
		{ "kk", "биле", "dance" },
		{ "kk", "бомба қайда", "bomb" },
		{ "kk", "sonymnan er", "follow me" },
		{ "az", "məni izlə", "follow me" },
		{ "az", "hamı tullansın", "everyone" },
		{ "az", "2 dəqiqə məni qoru", "cover me" },
		{ "az", "rəqs et", "dance" },
		{ "az", "bomba hardadır", "bomb" },
		{ "az", "meni izle", "follow me" },
		{ "uz", "orqamdan yur", "follow me" },
		{ "uz", "hamma sakrasin", "everyone" },
		{ "uz", "2 daqiqa meni qo'riqla", "cover me" },
		{ "uz", "raqs qil", "dance" },
		{ "uz", "bomba qayerda", "bomb" },
		{ "uz", "2 daqiqa meni qoriqla", "cover me" },
		{ "vi", "theo tôi", "follow me" },
		{ "vi", "mọi người nhảy", "everyone" },
		{ "vi", "yểm trợ tôi 2 phút", "cover me" },
		{ "vi", "nhảy múa đi", "dance" },
		{ "vi", "bom ở đâu", "bomb" },
		{ "vi", "theo toi", "follow me" },
		{ "id", "ikuti aku", "follow me" },
		{ "id", "semuanya lompat", "everyone" },
		{ "id", "lindungin gue 2 menit", "cover me" },
		{ "id", "joget dong", "dance" },
		{ "id", "bomnya di mana", "bomb" },
		{ "id", "ikutin gue", "follow me" },
		{ "mn", "намайг дага", "follow me" },
		{ "mn", "бүгдээрээ үсэр", "everyone" },
		{ "mn", "намайг 2 минут хамгаал", "cover me" },
		{ "mn", "бүжиглэ", "dance" },
		{ "mn", "бөмбөг хаана байна", "bomb" },
		{ "mn", "namaig daga", "follow me" },
		{ "el", "ακολούθα με", "follow me" },
		{ "el", "όλοι πηδήξτε", "everyone" },
		{ "el", "κάλυψέ με για 2 λεπτά", "cover me" },
		{ "el", "χόρεψε", "dance" },
		{ "el", "πού είναι η βόμβα", "bomb" },
		{ "el", "akolouthise me", "follow me" },
		{ "nl", "volg mij", "follow me" },
		{ "nl", "iedereen springen", "everyone" },
		{ "nl", "dek me 2 minuten", "cover me" },
		{ "nl", "dans eens", "dance" },
		{ "nl", "waar is de bom", "bomb" },
		{ "nl", "blijf hier tot de bom geplant is", "" },
		{ "sv", "följ mig", "follow me" },
		{ "sv", "alla hoppa", "everyone" },
		{ "sv", "täck mig i 2 minuter", "cover me" },
		{ "sv", "dansa för mig", "dance" },
		{ "sv", "var är bomben", "bomb" },
		{ "sv", "folj mig", "follow me" },
		{ "fi", "seuraa minua", "follow me" },
		{ "fi", "kaikki hyppikää", "everyone" },
		{ "fi", "coveraa mua 2 minuuttia", "cover me" },
		{ "fi", "tanssi", "dance" },
		{ "fi", "missä pommi on", "bomb" },
		{ "fi", "missa pommi on", "bomb" },
		{ "et", "järgne mulle", "follow me" },
		{ "et", "kõik hüpake", "everyone" },
		{ "et", "kata mind 2 minutit", "cover me" },
		{ "et", "tantsi", "dance" },
		{ "et", "kus pomm on", "bomb" },
		{ "et", "jargne mulle", "follow me" },
		{ "be", "за мной хадзі", "follow me" },
		{ "be", "усе скачыце", "everyone" },
		{ "be", "прыкрый мяне 2 хвіліны", "cover me" },
		{ "be", "патанцуй", "dance" },
		{ "be", "дзе бомба", "bomb" },
		{ "be", "idzi za mnoj", "follow me" },
		{ "ms", "ikut aku", "follow me" },
		{ "ms", "semua orang lompat", "everyone" },
		{ "ms", "lindungi saya selama 2 minit", "cover me" },
		{ "ms", "menari la", "dance" },
		{ "ms", "bom kat mana", "bomb" },
		{ "ms", "ikut belakang aku", "follow me" },
		{ "fil", "sundan mo ako", "follow me" },
		{ "fil", "lahat tumalon", "everyone" },
		{ "fil", "bantayan mo ako ng 2 minuto", "cover me" },
		{ "fil", "sumayaw ka", "dance" },
		{ "fil", "nasaan ang bomba", "bomb" },
		{ "fil", "sundan mo ako pare", "follow me" },
		{ "zh-TW", "跟著我", "follow me" },
		{ "zh-TW", "大家跳起來", "everyone" },
		{ "zh-TW", "掩護我2分鐘", "cover me" },
		{ "zh-TW", "跳個舞", "dance" },
		{ "zh-TW", "炸彈在哪裡", "bomb" },
		{ "zh-TW", "2分鐘掩護我", "cover me" },
		{ "ja", "ついてきて", "follow me" },
		{ "ja", "みんなジャンプして", "everyone" },
		{ "ja", "2分間援護して", "cover me" },
		{ "ja", "踊って", "dance" },
		{ "ja", "爆弾はどこ", "bomb" },
		{ "ja", "爆弾設置までここにいて", "" },
		{ "ko", "따라와", "follow me" },
		{ "ko", "다들 점프해", "everyone" },
		{ "ko", "2분 동안 엄호해", "cover me" },
		{ "ko", "춤춰", "dance" },
		{ "ko", "폭탄 어디", "bomb" },
		{ "ko", "폭탄 설치할 때까지 여기서 기다려", "" },
		{ "zh-CN", "大家2分钟跟我", "follow me" } }
		static const Float:LS[] = { 0.0, 0.0, 120.0, 0.0, 0.0, -3.0, 0.0, 0.0, 120.0, 0.0, 0.0, -3.0, 0.0, 0.0, 120.0, 0.0, 0.0, 0.0, 0.0, 0.0, 120.0, 0.0, 0.0, 0.0, 0.0, 0.0, 120.0, 0.0, 0.0, -3.0, 0.0, 0.0, 120.0, 0.0, 0.0, 0.0, -3.0, 0.0, 0.0, 120.0, 0.0, 0.0, 0.0, 0.0, 0.0, 120.0, 0.0, 0.0, 0.0, 0.0, 0.0, 120.0, 0.0, 0.0, -3.0,
			0.0, 0.0, 120.0, 0.0, 0.0, 0.0, 0.0, 0.0, 120.0, 0.0, 0.0, 0.0, 0.0, 0.0, 120.0, 0.0, 0.0, 0.0, 0.0, 0.0, 120.0, 0.0, 0.0, 0.0,
			0.0, 0.0, 120.0, 0.0, 0.0, 0.0, 0.0, 0.0, 120.0, 0.0, 0.0, 0.0, 0.0, 0.0, 120.0, 0.0, 0.0, 0.0, 0.0, 0.0, 120.0, 0.0, 0.0, 0.0,
			0.0, 0.0, 120.0, 0.0, 0.0, 0.0, 0.0, 0.0, 120.0, 0.0, 0.0, 0.0, 0.0, 0.0, 120.0, 0.0, 0.0, -3.0, 0.0, 0.0, 120.0, 0.0, 0.0, 0.0,
			0.0, 0.0, 120.0, 0.0, 0.0, 0.0, 0.0, 0.0, 120.0, 0.0, 0.0, 120.0, 0.0, 0.0, 120.0, 0.0, 0.0, 0.0, 0.0, 0.0, 120.0, 0.0, 0.0, 0.0,
			0.0, 0.0, 120.0, 0.0, 0.0, 0.0, 0.0, 0.0, 120.0, 0.0, 0.0, 0.0, 0.0, 0.0, 120.0, 0.0, 0.0, -3.0, 0.0, 0.0, 120.0, 0.0, 0.0, 0.0,
			0.0, 0.0, 120.0, 0.0, 0.0, 0.0, 0.0, 0.0, 120.0, 0.0, 0.0, 0.0, 0.0, 0.0, 120.0, 0.0, 0.0, 0.0, 0.0, 0.0, 120.0, 0.0, 0.0, 0.0,
			0.0, 0.0, 120.0, 0.0, 0.0, 0.0, 0.0, 0.0, 120.0, 0.0, 0.0, 120.0, 0.0, 0.0, 120.0, 0.0, 0.0, -3.0,
			0.0, 0.0, 120.0, 0.0, 0.0, -3.0,
			120.0 }
		for (new i = 0; i < sizeof LT; i++)
		{
			new m[192], want[64]
			copy(m, charsmax(m), LT[i][1])
			new l = understand(0, m, charsmax(m))
			normalize(m)
			copy(want, charsmax(want), LT[i][2])
			normalize(want)
			new Float:secs = order_secs(m)
			new bool:ok = equal(LS_LANG_DIR[l], LT[i][0]) && (!want[0] || contain(m, want) != -1) && (LS[i] == 0.0 || floatabs(secs - LS[i]) < 0.01)
			ok ? pass++ : fail++
			server_print("[selftest] %s %s ^"%s^" -> %s ^"%s^" %.0f", ok ? "PASS" : "FAIL", LT[i][0], LT[i][1], LS_LANG_DIR[l], m, secs)
		}
	}
	// someone named in another language's order, before or after the verb, with or without a case
	// ending ("lamb'i giydir", "zjedź lamba", "lamb 夸一下"): the order, and the name found in it
	{
		static const NT[][] = { "tr", "lamb'i giydir", "tr", "lamb hakkında güzel bir şey söyle", "tr", "lamb'i vur", "de", "lamb rösten",
			"pl", "zjedź lamba", "ru", "obosri lamb", "ru", "похвали lamba", "uk", "підколи lamb", "zh-CN", "lamb 夸一下",
			"es", "búrlate de lamb", "pt-BR", "zoa o lamb", "lv", "lamba izsmej", "en", "say something nice about lamb",
			"ro", "ia-l la mișto pe lamb", "bg", "кажи нещо хубаво за lamb", "sr", "ispljuj lamba", "hr", "reci nešto lijepo o lambu",
			"cs", "zesměšni lamba", "sk", "povedz niečo pekné o lambovi", "hu", "alázd le lambot", "lt", "pagirk lamb",
			"fr", "clash lamb", "it", "di qualcosa di bello su lamb", "pt-PT", "goza com o lamb", "kk", "мақта lamb",
			"az", "lambı ələ sal", "uz", "lamb ni maqta", "vi", "khịa lamb", "id", "puji lamb",
			"mn", "lamb-ийг шоолоорой", "el", "πες κάτι καλό για τον lamb", "nl", "roast lamb eens", "sv", "säg något snällt om lamb",
			"fi", "dissaa lambia", "et", "ütle midagi ilusat lambi kohta", "be", "падсмаж lamb", "ms", "cakap benda baik pasal lamb",
			"fil", "asarin mo si lamb", "zh-TW", "誇獎一下 lamb", "ja", "lamb をいじって", "ko", "lamb 칭찬해줘" }
		static const NI[] = { I_ROAST, I_PRAISE, I_SHOOT, I_ROAST, I_ROAST, I_ROAST, I_PRAISE, I_ROAST, I_PRAISE, I_ROAST, I_ROAST, I_ROAST, I_PRAISE,
			I_ROAST, I_PRAISE, I_ROAST, I_PRAISE, I_ROAST, I_PRAISE, I_ROAST, I_PRAISE, I_ROAST, I_PRAISE, I_ROAST, I_PRAISE,
			I_ROAST, I_PRAISE, I_ROAST, I_PRAISE, I_ROAST, I_PRAISE, I_ROAST, I_PRAISE, I_ROAST, I_PRAISE, I_ROAST, I_PRAISE,
			I_ROAST, I_PRAISE, I_ROAST, I_PRAISE }
		for (new i = 0; i < sizeof NI; i++)
		{
			new m[192], list[3], args[3], places[3][32], targets[3][4], ntargets[3]
			copy(m, charsmax(m), NT[i * 2 + 1])
			new l = understand(0, m, charsmax(m))
			normalize(m)
			new n = parse_intents(0, m, list, args, places, targets, ntargets)
			new bool:ok = equal(LS_LANG_DIR[l], NT[i * 2]) && n > 0 && list[0] == NI[i] && (word_in(m, "lamb") || name_stem_in(m, "lamb"))
			ok ? pass++ : fail++
			server_print("[selftest] %s named %s ^"%s^" -> ^"%s^" %d (want %d)", ok ? "PASS" : "FAIL", NT[i * 2], NT[i * 2 + 1], m, n > 0 ? list[0] : 0, NI[i])
		}
	}
	// a goodbye in any language is a goodbye ([r_bye])
	{
		static const BY[][] = { "bye all", "gtg", "пока всем", "tschüss leute", "chau", "nara", "do zobaczenia", "tchau galera", "görüşürüz", "бувайте", "拜拜", "atā",
			"noapte bună", "чао на всички", "vidimo se", "ajde bok", "nashledanou", "dovidenia", "viszlát", "iki visiems",
			"bonne nuit tout le monde", "ci vediamo", "adeus pessoal", "сау болыңдар", "hələlik", "xayr hammaga", "tạm biệt mọi người", "dadaah semua",
			"баяртай", "τα λέμε παιδιά", "doei allemaal", "hejdå allihop", "hyvää yötä", "head aega kõigile", "бывайце ўсе", "selamat tinggal semua",
			"paalam sa lahat", "大家再見", "またね", "다들 ㅂㅂ" }
		for (new i = 0; i < sizeof BY; i++)
		{
			new m[192], sec[24]
			copy(m, charsmax(m), BY[i])
			understand(0, m, charsmax(m))
			normalize(m)
			classify(m, sec, charsmax(sec))
			new bool:ok = bool:equal(sec, "r_bye")
			ok ? pass++ : fail++
			server_print("[selftest] %s bye ^"%s^" -> ^"%s^" %s", ok ? "PASS" : "FAIL", BY[i], m, sec[0] ? sec : "-")
		}
	}
	// an order the model is sure of that nobody can carry out is answered, never dropped: each answer has lines
	for (new i = 0; i < sizeof ORD_CANT; i++)
	{
		new Array:list, bool:ok = TrieGetCell(g_Sections, ORD_CANT[i], list) && ArraySize(list) > 0
		ok ? pass++ : fail++
		server_print("[selftest] %s order cant [%s]", ok ? "PASS" : "FAIL", ORD_CANT[i])
	}
	// the words a bot's name is called by: no clan tag, no everyday word when it has another
	{
		static const NM[][] = { "x.tag.x bob", "the real hiro", "team8 | dime", "ivan @ esaints", ".:fox:. kit", "banana *vip*",
			"kevin from work", "flash", "nils_cs", "sam_aim", "not a cop" }
		static const NE[][] = { "bob", "hiro", "dime", "ivan", "kit", "banana", "kevin", "flash", "nils", "sam aim", "cop" }
		for (new i = 0; i < sizeof NM; i++)
		{
			new parts[4][24], got[64]
			new n = name_parts_of(NM[i], parts, 4)
			for (new p = 0; p < n; p++)
				add(got, charsmax(got), fmt(p ? " %s" : "%s", parts[p]))
			new bool:ok = equal(got, NE[i]) != 0
			ok ? pass++ : fail++
			server_print("[selftest] %s name parts ^"%s^" -> ^"%s^" (want %s)", ok ? "PASS" : "FAIL", NM[i], got, NE[i])
		}
	}
	// orders said by voice or typed: what each is taken as (none of them small talk); I_ values,
	// up to three, 0 for none
	static const R[][] = { "flash for me", "flash me in", "pop a flash", "flash b", "smoke mid for me", "flash for me and follow me",
		"circle around me", "circle around me and jump", "can you guys follow me", "buy me ak", "drop me ak", "come here",
		"wheres the bomb?", "where are you?", "Flash for me.", "everybody come to me", "do a dance", "look at me", "everybody line up",
		"say hi", "stop moving", "dont move", "everyone jump around", "all of you jump", "shoot each other", "everyone shoot each other",
		"do something crazy", "conga line", "everyone get in a line behind me", "shoot that", "shoot the box", "shoot the door", "shoot the wall",
		"you two stick together", "circle around me for 2 minutes", "ok done", "everyone circle around me",
		"drop me a gun im broke", "save", "eco this round", "trade me", "boost me", "smoke cross for me", "flash over this wall",
		"cover me while i plant", "fake b with the nades", "wheres the last guy?", "dont peek, wait for me", "spray your logo here",
		"gift me a skin", "buy me this", "knife fight me", "1v1 me on the awp", "pistols only next round", "lets play hide and seek",
		"everybody crouch spam", "celebrate", "bow to the mvp", "throw your guns on the floor, party", "teach me a spot",
		"show me a nade spot", "race me to b", "say something nice about lamb", "roast lamb" }
	static const RE[][3] = { {I_UTIL, 0, 0}, {I_UTIL, 0, 0}, {I_UTIL, 0, 0}, {I_UTIL, 0, 0}, {I_UTIL, 0, 0}, {I_UTIL, I_FOLLOW, 0},
		{I_CIRCLE, 0, 0}, {I_CIRCLE, I_JUMP, 0}, {I_FOLLOW, 0, 0}, {I_BUYFOR, 0, 0}, {I_DROP, 0, 0}, {I_COME, 0, 0},
		{I_BOMB, 0, 0}, {I_WHEREYOU, 0, 0}, {I_UTIL, 0, 0}, {I_COME, 0, 0}, {I_DANCE, 0, 0}, {I_LOOK, 0, 0}, {I_LINEUP, 0, 0},
		{I_SAYHI, 0, 0}, {I_HOLD, 0, 0}, {I_HOLD, 0, 0}, {I_JUMP, 0, 0}, {I_JUMP, 0, 0}, {I_SHOOTEACH, 0, 0}, {I_SHOOTEACH, 0, 0},
		{I_CRAZY, 0, 0}, {I_CONGA, 0, 0}, {I_CONGA, 0, 0}, {I_SHOOT, 0, 0}, {I_SHOOT, 0, 0}, {I_SHOOT, 0, 0}, {I_SHOOT, 0, 0},
		{I_PAIR, 0, 0}, {I_CIRCLE, 0, 0}, {I_RELEASE, 0, 0}, {I_CIRCLE, 0, 0},
		{I_DROP, 0, 0}, {I_BUYCALL, 0, 0}, {I_BUYCALL, 0, 0}, {I_TRADE, 0, 0}, {I_BOOST, 0, 0}, {I_UTIL, 0, 0}, {I_UTIL, 0, 0},
		{I_GUARD, 0, 0}, {I_FAKE, 0, 0}, {I_SEEN, 0, 0}, {I_HOLD, 0, 0}, {I_SPRAY, 0, 0},
		{I_BUYFOR, 0, 0}, {I_BUYFOR, 0, 0}, {I_DUEL, 0, 0}, {I_RULE, 0, 0}, {I_RULE, 0, 0}, {I_HIDESEEK, 0, 0},
		{I_CROUCH, 0, 0}, {I_DANCE, 0, 0}, {I_BOW, 0, 0}, {I_GUNPILE, 0, 0}, {I_TEACH, 0, 0},
		{I_TEACH, 0, 0}, {I_RACE, 0, 0}, {I_PRAISE, 0, 0}, {I_ROAST, 0, 0} }
	for (new i = 0; i < sizeof R; i++)
	{
		new m[128], social[24], list[3], args[3], places[3][32], targets[3][4], ntargets[3]
		copy(m, charsmax(m), R[i])
		understand(0, m, charsmax(m))
		normalize(m)
		social_section(m, social, charsmax(social))
		new n = parse_intents(0, m, list, args, places, targets, ntargets)
		new bool:ok = !social[0] || equal(social, "r_howru") || equal(social, "r_here") || equal(social, "r_fun")
		for (new k = 0; k < 3; k++)
			if ((k < n ? list[k] : 0) != RE[i][k])
				ok = false
		ok ? pass++ : fail++
		server_print("[selftest] %s intents ^"%s^" -> %d %d %d social=%s (want %d %d %d)", ok ? "PASS" : "FAIL", R[i], n > 0 ? list[0] : 0,
			n > 1 ? list[1] : 0, n > 2 ? list[2] : 0, social[0] ? social : "-", RE[i][0], RE[i][1], RE[i][2])
	}
	// words for several people (a line to the lobby: several answer), for anyone (one or two),
	// and lines that only look like it
	static const GW[][] = { "whats up guys?", "hi all", "gg all", "how are you all", "you guys good?", "everyone rush b", "everybody stop",
		"yall ready", "y'all ready", "team lets go", "nice one boys", "thanks lads", "fellas lets go", "people listen up", "you two follow me",
		"both of you hold here", "who wants an awp", "any of you got money", "night all", "u guys suck" }
	static const AW[][] = { "anyone got a flash", "someone drop me", "somebody help", "anybody here" }
	static const NW[][] = { "all in", "thats all", "not at all", "all good", "im all in", "i killed all of them", "nice shot", "go b",
		"all day", "is that all you got" }
	for (new i = 0; i < sizeof GW + sizeof AW + sizeof NW; i++)
	{
		new m[128], kind = i < sizeof GW ? 0 : i < sizeof GW + sizeof AW ? 1 : 2
		copy(m, charsmax(m), kind == 0 ? GW[i] : kind == 1 ? AW[i - sizeof GW] : NW[i - sizeof GW - sizeof AW])
		normalize(m)
		new bool:crowd = crowd_words(m), bool:anyone = anyone_words(m)
		new bool:ok = kind == 0 ? crowd : kind == 1 ? (anyone && !crowd) : (!crowd && !anyone)
		ok ? pass++ : fail++
		server_print("[selftest] %s group ^"%s^" -> crowd=%d anyone=%d (want %s)", ok ? "PASS" : "FAIL", m, crowd, anyone,
			kind == 0 ? "crowd" : kind == 1 ? "anyone" : "neither")
	}
	{
		new m[64]
		copy(m, charsmax(m), "you two follow me")
		normalize(m)
		new bool:ok = two_said(m)
		ok ? pass++ : fail++
		server_print("[selftest] %s group ^"you two^" is the two nearest", ok ? "PASS" : "FAIL")
	}
	// the whole team for the silly ones ("everyone jump around", "all of you jump", "everyone circle around me")
	{
		static const TA[][] = { "everyone jump around", "all of you jump", "everyone circle around me", "everybody do a dance" }
		for (new i = 0; i < sizeof TA; i++)
		{
			new bool:ok = team_asked(TA[i])
			ok ? pass++ : fail++
			server_print("[selftest] %s team order ^"%s^"", ok ? "PASS" : "FAIL", TA[i])
		}
	}
	// glances: the one named nearly always, a line to everyone often, anyone else now and then; off switch
	{
		new bool:ok = glance_chance(true, false, 1.0) >= 0.9 && glance_chance(false, true, 1.0) >= 0.45 && glance_chance(false, false, 1.0) <= 0.3
			&& glance_chance(false, false, 0.6) < glance_chance(false, false, 1.35) && g_pGlance != 0
		new keep = get_pcvar_num(g_pGlance)
		set_pcvar_num(g_pGlance, 0)
		ok = ok && !get_pcvar_num(g_pGlance)
		set_pcvar_num(g_pGlance, keep)
		ok ? pass++ : fail++
		server_print("[selftest] %s glances: named nearly always, group often, others now and then, gm_botchat_glance off", ok ? "PASS" : "FAIL")
	}
	// grudges: held at obey 0-2 for a few rounds, not at 3 (everyone who can does it)
	{
		new ob = get_pcvar_num(g_pObey), keep = g_Grudge[1][2]
		g_Grudge[1][2] = g_Round + 2
		set_pcvar_num(g_pObey, 2)
		new bool:ok = grudge(1, 2)
		set_pcvar_num(g_pObey, 3)
		ok = ok && !grudge(1, 2)
		g_Grudge[1][2] = g_Round - 1
		set_pcvar_num(g_pObey, 1)
		ok = ok && !grudge(1, 2)
		g_Grudge[1][2] = keep
		set_pcvar_num(g_pObey, ob)
		ok ? pass++ : fail++
		server_print("[selftest] %s grudge held at obey 0-2 for a few rounds, not at 3", ok ? "PASS" : "FAIL")
	}
	// follow-ups: "again" says any last order again; "come on" only a sure one (the matching's own, not the model's)
	{
		static const AG[][] = { "again", "do it again", "one more time", "do it", "come on", "cmon", "come on guys", "well", "come on everyone", "nice" }
		static const AS[] = { 1, 1, 1, 1, 0, 0, 0, 0, 0, 0 }   // (after the model's order)
		static const AM[] = { 1, 1, 1, 1, 1, 1, 1, 1, 0, 0 }   // (after a sure one)
		for (new i = 0; i < sizeof AG; i++)
		{
			new bool:ok = again_repeats(AG[i], false) == bool:AS[i] && again_repeats(AG[i], true) == bool:AM[i]
			ok ? pass++ : fail++
			server_print("[selftest] %s again ^"%s^" -> model %d, sure %d (want %d %d)", ok ? "PASS" : "FAIL", AG[i], again_repeats(AG[i], false), again_repeats(AG[i], true), AS[i], AM[i])
		}
		// a bare "hold on" / "come" just after an order: one only after a sure order, never after the model's
		new Float:at = g_LastOrderAt[0], bool:sure = g_LastOrderSure[0], st = get_pcvar_num(g_pStrict)
		set_pcvar_num(g_pStrict, 1)
		static const WK[][] = { "hold on", "come" }
		for (new i = 0; i < sizeof WK; i++)
		{
			new m[32], list[3], args[3], places[3][32], targets[3][4], nt[3]
			g_LastOrderAt[0] = get_gametime() - 1.0
			g_LastOrderSure[0] = false
			copy(m, charsmax(m), WK[i])
			normalize(m)
			new nm = parse_intents(0, m, list, args, places, targets, nt)
			g_LastOrderSure[0] = true
			copy(m, charsmax(m), WK[i])
			normalize(m)
			new ns = parse_intents(0, m, list, args, places, targets, nt)
			g_LastOrderAt[0] = 0.0
			copy(m, charsmax(m), WK[i])
			normalize(m)
			new n0 = parse_intents(0, m, list, args, places, targets, nt)
			new bool:ok = !nm && ns > 0 && !n0 && !weak_follows(0)
			ok ? pass++ : fail++
			server_print("[selftest] %s weak ^"%s^" after the model's order %d, after a sure one %d, none %d (want 0 1 0)", ok ? "PASS" : "FAIL", WK[i], nm, ns, n0)
		}
		g_LastOrderAt[0] = at
		g_LastOrderSure[0] = sure
		set_pcvar_num(g_pStrict, st)
	}
	// a time on an order: seconds asked (-1 the rest of the round, -2 till stop, -3 till the plant)
	{
		static const DS[][] = { "circle around me for 2 minutes", "camp b for 30 seconds", "hold long for 1 min", "follow me for a minute",
			"conga for 20 sec", "stay here for half a minute", "hold for 1m30", "wait 1:30", "hold for 90s", "for 2 mins 15 secs",
			"stay here till the bomb is planted", "hold b until the round ends", "for the rest of the round", "till i say stop", "go b", "1 down push" }
		static const Float:DE[] = { 120.0, 30.0, 60.0, 60.0, 20.0, 30.0, 90.0, 90.0, 90.0, 135.0, -3.0, -1.0, -1.0, -2.0, 0.0, 0.0 }
		for (new i = 0; i < sizeof DS; i++)
		{
			new m[128]
			copy(m, charsmax(m), DS[i])
			normalize(m)
			new Float:v = order_secs(m)
			new bool:ok = floatabs(v - DE[i]) < 0.01
			ok ? pass++ : fail++
			server_print("[selftest] %s duration ^"%s^" -> %.0f (want %.0f)", ok ? "PASS" : "FAIL", DS[i], v, DE[i])
		}
		new m[160]
		copy(m, charsmax(m), "circle around me for 2 minutes and jump")
		strip_duration(m, charsmax(m))
		new bool:ok = bool:equal(m, "circle around me and jump")
		ok ? pass++ : fail++
		server_print("[selftest] %s duration taken out -> ^"%s^"", ok ? "PASS" : "FAIL", m)
		// expiry: past the time, not yet, "till the plant" once it's down, no time on it
		ok = order_over(10.0, false, 11.0, false) && !order_over(10.0, false, 9.0, false) && order_over(100.0, true, 5.0, true)
			&& !order_over(0.0, false, 50.0, true)
		ok ? pass++ : fail++
		server_print("[selftest] %s duration expiry", ok ? "PASS" : "FAIL")
		new Float:now = get_gametime()
		new Float:u = order_until(600.0, now), Float:u2 = order_until(2.0, now)
		ok = u - now <= 300.01 && u2 - now >= 4.99 && order_until(0.0, now) == 0.0
		ok ? pass++ : fail++
		server_print("[selftest] %s duration clamped (5 s to 5 min, the round's end)", ok ? "PASS" : "FAIL")
	}
	// the everyday orders (gm_botchat_casual.inc), and lines that only sound like one
	{
		static const CP[][] = { "everyone walk", "hurry up", "get out of my way", "spread out", "stay behind me", "you go first", "watch that door", "wait for my flash", "wait for my go", "pick up that gun", "somebody get the bomb", "guard the bomb", "switch to your pistol", "take your silencer off", "hold your fire", "buy armor", "buy a kit", "dont buy an awp", "buy an awp", "stay alive", "dont plant yet", "he's mine", "let me clutch", "he's low", "he's defusing", "behind you", "copy me", "do what i do", "be my bodyguards", "lets play red light green light", "make a tower", "flashlights on", "strat roulette", "give us a dumb strat", "human wall", "freeze when i look at you", "say hello in all chat", "rate my shot", "play it slow", "can you guys please spread out", "alright everybody copy me" }
		static const CE[] = { PL_WALK, PL_RUN, PL_MOVE, PL_SPACE, PL_BEHIND, PL_POINT, PL_WATCH, PL_WAITFLASH, PL_WAITGO, PL_PICKUP, PL_GETBOMB, PL_GUARDBOMB, PL_PISTOL, PL_SIL_OFF, PL_HOLDFIRE, PL_ARMOR, PL_KIT, PL_NOAWP, PL_BUYGUN + CSW_AWP, PL_SAVE, PL_NOPLANT, PL_LEAVEHIM, PL_CLUTCH, PL_HURT, PL_STOPDEF, PL_TURN, PL_COPY, PL_COPY, PL_VIP, PL_REDGAME, PL_TOWER, PL_LIGHT_ON, PL_STRAT, PL_STRAT, PL_WALL, PL_STATUES, PL_SAY, PL_RATE, PL_WALK, PL_SPACE, PL_COPY }
		static const CN[][] = { "i have to walk my dog", "they are running away", "he was in my way", "move on", "run it back", "what a move", "i need to buy an awp", "that was a nice rotate", "you look like a statue lol", "my flashlight is broken", "go get some sleep", "nice save", "i was blocked", "why did you move", "he has a silencer", "i hate this map" }
		new m[192], list[3], args[3], places[3][32], targets[3][4], nt[3]
		// (read as with no bots here: a bot's name that happens to fit a word doesn't change the answer)
		g_NoNames = true
		for (new i = 0; i < sizeof CP; i++)
		{
			copy(m, charsmax(m), CP[i])
			normalize(m)
			new n = parse_intents(0, m, list, args, places, targets, nt)
			new bool:ok = n == 1 && list[0] == I_PLAY && args[0] == CE[i]
			ok ? pass++ : fail++
			server_print("[selftest] %s casual ^"%s^" -> %d %d (want %d)", ok ? "PASS" : "FAIL", CP[i], n ? list[0] : 0, n ? args[0] : 0, CE[i])
		}
		for (new i = 0; i < sizeof CN; i++)
		{
			copy(m, charsmax(m), CN[i])
			normalize(m)
			new bool:ok = !parse_intents(0, m, list, args, places, targets, nt)
			ok ? pass++ : fail++
			server_print("[selftest] %s not an order ^"%s^" -> %d", ok ? "PASS" : "FAIL", CN[i], ok ? 0 : list[0])
		}
		copy(m, charsmax(m), "stop, look at me")
		new bool:ok = parse_intents(0, m, list, args, places, targets, nt) == 1 && list[0] == I_PLAY && args[0] == PL_ATTEND
		copy(m, charsmax(m), "hold up, go b")
		ok = ok && parse_intents(0, m, list, args, places, targets, nt) == 1 && list[0] == I_GOTO
		ok = ok && name_sounds("leak", "leek") && name_sounds("derrick", "derek") && !name_sounds("bomb", "leek")
		ok ? pass++ : fail++
		server_print("[selftest] %s stop, then something else; names by sound", ok ? "PASS" : "FAIL")
		new sw[32]
		copy(sw, charsmax(sw), "go a")
		site_swap(sw, 'a', 'b')
		ok = bool:equal(sw, "go b")
		ok ? pass++ : fail++
		server_print("[selftest] %s the other site", ok ? "PASS" : "FAIL")
		// several people: whose a bot is, shared out evenly
		ok = order_share(0, 0) == 0 && order_share(3, 1) == 1 && order_share(2, 1) == 0 && order_share(5, 0) == 1
		ok ? pass++ : fail++
		server_print("[selftest] %s several people share the bots", ok ? "PASS" : "FAIL")
		g_NoNames = false
		// a word that starts a name: "jord" is Jordan, "pick" (up that gun) isn't Pickles, "push" isn't Pushkin
		ok = prefix_score("jord follow me", "jordan") == 2 && prefix_score("pick up that gun", "pickles") == 0 && prefix_score("push b", "pushkin") == 0
		// a bot called Flash: "flash for me" is the order, "flash, follow me" and "@flash go b" are him
		ok = ok && !called_by("flash for me", "flash") && called_by("flash, follow me", "flash") && called_by("ok @flash go b", "flash")
		ok ? pass++ : fail++
		server_print("[selftest] %s a name's start, not an order's word", ok ? "PASS" : "FAIL")
	}
	// two real sessions, line by line: what each is taken as (-1 in the rest: anything)
	{
		static const SL[][] = { "Can you guys hear me or not? Hello?","Tank, you better plant or you're gonna die.","Can somebody buy me again?","Look at me!","Leek, jump, up and down.","Shoot the wall, go crazy.","Tank, look at me.","Tank, I need you to do something crazy.","Do some crazy, go nuts, storm or something.","You're guarding the corner. Come on, go rush.","Yes, give me the bomb.","Who's got the bomb? Give me the bomb.","Derek, could someone flash B?","Can someone give me the bomb?","Come with me, let's rush A.","And we'll get a flash.","Yeah, squishy, can you do something crazy for me?","I don't care that you're guarding the bomb, do something insane.","Alright guys, it's former conga line, Celery, you take the lead.","Let's go, KongaTime, Celery takes the lead.","Alright, let's do a conga line. Leek, you take the lead.","Alright guys, let's do a conga line, everybody follow me.","Single file, everybody.","Let's do a Kongaline.","Let's do the Kongaline.","Everybody line up behind me.","Alright, everybody do something crazy.","I wanna see some craziness.","I need you guys to do something crazy.","Leek, I need you to rush in there with your knife.","Leek, don't be afraid, run in there with your knife.","Everybody buy a grenade and I want you to throw it immediately.","Anybody got a flash? It can flash B.","Alright, I need a nap, you can follow me.","Nap, come here.","Alright, nap, follow me.","Regoing, come back.","Alright, let's go, let's go B.","Alright, let's go B.","Anybody got a flash, the flash, the B site?","Alright, Ethan, follow me. Get a flash.","come with me and flash the bomb site","Nuk, where are you? Ethan, flash, what are you doing?","Yeah, the C4, give me the C4.","Follow me.","buy flash this round","Guys come with me.","Can you guys flash the bomb site?","Flash to bomb site.","Come on guys, flash the bomb site.","buy flash next time please","we need to flash next time, stick with me","Hi guys, buy flashes, follow me.","Guys, I'm at bomb site B, I need you to flash it for me.","Everybody circle around me.","Okay, now everybody shoot at the sky.","Squishy, get back here.","Squishy, do you have any grenades?","Throw your gun in the air.","throw your gun","alright guys i need you to toss your weapons","look up","can you spin around please","pull out your knife","stop shooting","everybody reload","everyone form a line","can you please stay right here","flash the B site","throw a grenade now","okay guys please follow behind me","what are you guys up to?","Hell yeah, they get it.","What are you guys doing?","The fuck was that?","nice flash","who threw that flash","i got flashed","my gun is bad","look at the score" }
		static const SI[][2] = { {0, 0}, {I_PLANT, 0}, {I_BUYFOR, 0}, {I_LOOK, 0}, {I_JUMP, 0}, {I_SHOOT, I_CRAZY}, {I_LOOK, 0}, {I_CRAZY, 0}, {I_CRAZY, 0}, {I_FOLLOW, 0}, {I_GIVEBOMB, 0}, {I_BOMB, I_GIVEBOMB}, {I_UTIL, 0}, {I_GIVEBOMB, 0}, {I_FOLLOW, 0}, {I_BUYNADE, 0}, {I_CRAZY, 0}, {I_CRAZY, 0}, {I_CONGA, 0}, {I_CONGA, 0}, {I_CONGA, 0}, {I_CONGA, 0}, {I_CONGA, 0}, {I_CONGA, 0}, {I_CONGA, 0}, {I_CONGA, 0}, {I_CRAZY, 0}, {I_CRAZY, 0}, {I_CRAZY, 0}, {I_CRAZY, 0}, {I_CRAZY, 0}, {I_BUYNADE, 0}, {I_UTIL, 0}, {I_FOLLOW, 0}, {I_COME, 0}, {I_FOLLOW, 0}, {I_COME, 0}, {I_GOTO, 0}, {I_GOTO, 0}, {I_UTIL, 0}, {I_FOLLOW, I_BUYNADE}, {I_FOLLOW, I_UTIL}, {I_WHEREYOU, I_UTIL}, {I_GIVEBOMB, 0}, {I_FOLLOW, 0}, {I_BUYNADE, 0}, {I_FOLLOW, 0}, {I_UTIL, 0}, {I_UTIL, 0}, {I_UTIL, 0}, {I_BUYNADE, 0}, {I_BUYNADE, I_FOLLOW}, {I_BUYNADE, I_FOLLOW}, {I_UTIL, 0}, {I_CIRCLE, 0}, {I_DOIT, 0}, {I_COME, 0}, {I_NADES, 0}, {I_DOIT, 0}, {I_DOIT, 0}, {I_DOIT, 0}, {I_DOIT, 0}, {I_DOIT, 0}, {I_DOIT, 0}, {I_PLAY, 0}, {I_DOIT, 0}, {I_LINEUP, 0}, {I_HOLD, 0}, {I_UTIL, 0}, {I_UTIL, 0}, {I_FOLLOW, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0}, {0, 0} }
		for (new i = 0; i < sizeof SL; i++)
		{
			new m[192], list[3], args[3], places[3][32], targets[3][4], nt[3]
			copy(m, charsmax(m), SL[i])
			normalize(m)
			voice_words(m)
			new n = parse_intents(0, m, list, args, places, targets, nt)
			new bool:ok = (n > 0 ? list[0] : 0) == SI[i][0] && (n > 1 ? list[1] : 0) == SI[i][1]
			ok ? pass++ : fail++
			server_print("[selftest] %s session ^"%s^" -> %d %d (want %d %d)", ok ? "PASS" : "FAIL", SL[i], n > 0 ? list[0] : 0, n > 1 ? list[1] : 0, SI[i][0], SI[i][1])
		}
		// where the flash goes, and what goes with what
		new m[192], list[3], args[3], places[3][32], targets[3][4], nt[3], bool:ok
		copy(m, charsmax(m), "guys, im at bomb site b, i need you to flash it for me")
		ok = parse_intents(0, m, list, args, places, targets, nt) == 1 && args[0] == (SPOT_B | (1 << 4))
		copy(m, charsmax(m), "can you guys flash the bomb site?")
		ok = ok && parse_intents(0, m, list, args, places, targets, nt) == 1 && args[0] == (SPOT_SITE | (1 << 4))
		copy(m, charsmax(m), "everybody buy a grenade and i want you to throw it immediately")
		ok = ok && parse_intents(0, m, list, args, places, targets, nt) == 1 && args[0] == 4 && g_LineThrow
		ok ? pass++ : fail++
		server_print("[selftest] %s grenades: the place named anywhere, the nearest site, bought then thrown", ok ? "PASS" : "FAIL")
		// for later
		new piece[128], where[48]
		copy(m, charsmax(m), "alright, come with me and flash the bomb site when we get to the tunnel.")
		ok = later_split(m, charsmax(m), piece, charsmax(piece), where, charsmax(where)) == LATER_PLACE && equal(piece, "flash the bomb site") && equal(where, "the tunnel") && equal(m, "alright, come with me")
		server_print("[selftest] later ^"%s^" | ^"%s^" | ^"%s^"", m, piece, where)
		copy(m, charsmax(m), "rush b when i say")
		ok = ok && later_split(m, charsmax(m), piece, charsmax(piece), where, charsmax(where)) == LATER_WORD && equal(piece, "rush b") && !m[0]
		copy(m, charsmax(m), "when we get to mid, smoke it and follow me")
		ok = ok && later_split(m, charsmax(m), piece, charsmax(piece), where, charsmax(where)) == LATER_PLACE && equal(piece, "smoke it") && equal(where, "mid")
		ok ? pass++ : fail++
		server_print("[selftest] %s orders for later", ok ? "PASS" : "FAIL")
		ok = name_near("nuk", "nap") && name_near("derrick", "derek") == (edit_distance("derrick", "derek") <= 2 && abs(7 - 5) <= 1) && !name_near("bomb", "nap") && !name_near("now", "ethan")
		ok ? pass++ : fail++
		server_print("[selftest] %s names heard a little wrong", ok ? "PASS" : "FAIL")
		// how long an order lasts
		new ob = get_pcvar_num(g_pObey), act = g_ReqAct[32], bool:sh = g_ReqShort[32]
		g_ReqAct[32] = I_FOLLOW
		g_ReqShort[32] = false
		set_pcvar_num(g_pObey, 3)
		ok = order_len(32) == 300
		set_pcvar_num(g_pObey, 2)
		ok = ok && order_len(32) == 90
		set_pcvar_num(g_pObey, 1)
		ok = ok && order_len(32) == 0
		g_ReqAct[32] = act
		g_ReqShort[32] = sh
		set_pcvar_num(g_pObey, ob)
		ok = ok && util_in_range(200.0, 30.0) && !util_in_range(400.0, 30.0) && util_in_range(400.0, 10.0) && !util_in_range(600.0, 5.0)
		ok ? pass++ : fail++
		server_print("[selftest] %s a follow lasts the round on Always; a grenade's range", ok ? "PASS" : "FAIL")
	}
	// what bots say matches what they do: the order read, the words checked, where a line goes
	{
		static const CR[][] = { "reaper, do something crazy", "do something. crazy.", "do some crazy shit", "can you do something really stupid", "go nuts",
			"pull off a cool trick", "surprise me", "do a flip", "i saw something crazy", "that was crazy", "why do you do stupid shit", "nice one thats crazy", "be cool" }
		static const CRE[] = { 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0 }
		for (new i = 0; i < sizeof CR; i++)
		{
			new m[128], list[3], args[3], places[3][32], targets[3][4], nt[3], bool:got
			copy(m, charsmax(m), CR[i])
			normalize(m)
			new n = parse_intents(0, m, list, args, places, targets, nt)
			for (new k = 0; k < n; k++)
				if (list[k] == I_CRAZY)
					got = true
			new bool:ok = got == (CRE[i] != 0)
			ok ? pass++ : fail++
			server_print("[selftest] %s stunt ^"%s^" -> %d", ok ? "PASS" : "FAIL", CR[i], got)
		}
		static const FS[][] = { "r_crazy_5", "r_req_goto", "r_util_flash", "r_plan", "r_howru" }
		static const FSE[] = { 1, 1, 1, 0, 0 }
		for (new i = 0; i < sizeof FS; i++)
		{
			new bool:ok = factual(FS[i]) == (FSE[i] != 0)
			ok ? pass++ : fail++
			server_print("[selftest] %s the model words %s: %s", ok ? "PASS" : "FAIL", FS[i], FSE[i] ? "no" : "yes")
		}
	}
	if (g_Regex)
	{
		// a line, reads as an order / a no / a yes
		static const OW[][] = { "do a backflip off that box", "can you climb the roof", "tell me a joke", "lets go", "say something nice", "how are you",
			"no crazy. just play", "nah", "no problem", "ok", "sure, watch this", "ok but how?", "cant rn", "lol nice" }
		static const OWE[] = { 1, 1, 0, 0, 0, 0, 2, 2, 4, 4, 4, 0, 0, 0 }
		for (new i = 0; i < sizeof OW; i++)
		{
			new got = (i < 6 && order_said(OW[i]) ? 1 : 0) | (i >= 6 && says_no(OW[i]) ? 2 : 0) | (i >= 6 && says_yes(OW[i]) ? 4 : 0)
			new bool:ok = got == OWE[i]
			ok ? pass++ : fail++
			server_print("[selftest] %s order words ^"%s^" -> %d (want %d)", ok ? "PASS" : "FAIL", OW[i], got, OWE[i])
		}
		new bool:wa = words_against("nah", "hold") && words_against("going a", "b") && !words_against("holding here", "hold") && !words_against("omw", "b")
			&& !words_against("lol ok", "follow") && words_against("holding here", "follow")
		wa ? pass++ : fail++
		server_print("[selftest] %s words against the order it's doing", wa ? "PASS" : "FAIL")
		static const PL[][] = { "1 t at b", "2 long", "hes long", "theyre b", "awp mid", "last one is mid", "they going b", "hes a noob", "hes on a roll lol",
			"that wont last long", "its all a dream", "nice shot", "how long is this map", "ill be back in 1 min" }
		static const PLE[] = { 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0 }
		for (new i = 0; i < sizeof PL; i++)
		{
			new bool:got = tells_place(PL[i]) || tells_spot(PL[i])
			new bool:ok = got == (PLE[i] != 0)
			ok ? pass++ : fail++
			server_print("[selftest] %s place ^"%s^" -> %d", ok ? "PASS" : "FAIL", PL[i], got)
		}
	}
	{
		// callout, asked, place, own (model), team, teams, modeok -> where
		static const GR[][] = { { 1, 0, 0, 0, 0, 1, 1, GATE_TEAM }, { 1, 0, 0, 0, 1, 1, 0, GATE_DROP }, { 1, 0, 0, 0, 1, 0, 0, GATE_DROP },
			{ 0, 0, 1, 1, 0, 1, 1, GATE_TEAM }, { 0, 0, 1, 0, 0, 1, 1, GATE_TEAM }, { 0, 0, 1, 1, 0, 1, 0, GATE_DROP }, { 0, 0, 1, 0, 0, 1, 0, GATE_TEAM },
			{ 0, 0, 1, 1, 0, 0, 0, GATE_DROP }, { 0, 1, 0, 0, 0, 1, 1, GATE_TEAM }, { 0, 1, 0, 0, 0, 0, 0, GATE_DROP },
			{ 0, 0, 0, 1, 0, 1, 1, GATE_ALL }, { 0, 0, 0, 0, 1, 1, 0, GATE_TEAM }, { 0, 0, 0, 0, 0, 0, 0, GATE_ALL } }
		for (new i = 0; i < sizeof GR; i++)
		{
			new got = gate_rule(GR[i][0] != 0, GR[i][1] != 0, GR[i][2] != 0, GR[i][3] != 0, GR[i][4] != 0, GR[i][5] != 0, GR[i][6] != 0)
			new bool:ok = got == GR[i][7]
			ok ? pass++ : fail++
			server_print("[selftest] %s gate %d -> %d (want %d)", ok ? "PASS" : "FAIL", i, got, GR[i][7])
		}
		new bool:says = chat_gate("mode_say", "1 t at b", true, false) == GATE_ALL && chat_gate("mode_say", "hes long", true, true) == GATE_TEAM
		says ? pass++ : fail++
		server_print("[selftest] %s a mode's Bot Say goes where its author said", says ? "PASS" : "FAIL")
		new bool:ok = watch_verdict(1500.0, 2.0, 3.0, false) == FT_GOING && watch_verdict(1500.0, 9.0, 9.0, false) == FT_STUCK && watch_verdict(1500.0, 1.0, 26.0, false) == FT_STUCK
			&& watch_verdict(300.0, 20.0, 30.0, false) == FT_THERE && watch_verdict(500.0, 1.0, 1.0, true) == FT_THERE && watch_verdict(1500.0, 0.0, 0.0, true) == FT_STUCK
		ok ? pass++ : fail++
		server_print("[selftest] %s an order seen through: going, there, stuck", ok ? "PASS" : "FAIL")
		ok = order_stays(I_JUMP) && !order_stays(I_GOTO) && !order_stays(I_FOLLOW) && !order_stays(I_CRAZY)
		ok ? pass++ : fail++
		server_print("[selftest] %s the newest order ends the one before (a jump doesn't)", ok ? "PASS" : "FAIL")
		// (the answers to one line: the first is the first, the rest later ones; another person's line starts anew)
		new ah = g_AnsHuman, an = g_AnsN, as = g_AnsSerial, ls = g_LineSerial, bool:ab[33]
		ab = g_AnsBy
		g_LineSerial = 1000
		ok = ack_turn(2, 31) == 0 && ack_turn(3, 31) == 1 && ack_turn(2, 31, "r_req_later") == 2 && ack_turn(2, 31, "r_req_cant") == 2
			&& ack_turn(4, 31) == 1
		// (news a moment on is a later answer)
		g_AnsTime[2] -= 2.0
		ok = ok && ack_turn(2, 31, "r_req_cant") == 1 && ack_turn(2, 30) == 0 && ack_turn(3, 30) == 1
		g_LineSerial++
		ok = ok && ack_turn(3, 30) == 0
		g_AnsHuman = ah, g_AnsN = an, g_AnsSerial = as, g_LineSerial = ls
		g_AnsBy = ab
		ok ? pass++ : fail++
		server_print("[selftest] %s an order's first answer, then the later takers', one each", ok ? "PASS" : "FAIL")
		// (a whole team's answers within about 5 s)
		ok = ans_gap(0) == 0.0 && ans_gap(1) >= 0.6 && ans_gap(7) <= 5.6 && ans_gap(20) <= 10.0
		ok ? pass++ : fail++
		server_print("[selftest] %s the answers to one order come close together", ok ? "PASS" : "FAIL")
		ok = crowd_words("two of you go mid and hold it") && crowd_words("some of you watch b") && crowd_words("one of you go long") && !crowd_words("you go mid")
		ok ? pass++ : fail++
		server_print("[selftest] %s ^"two of you^" is the team, not the last one talking", ok ? "PASS" : "FAIL")
	}
	// gm_botchat_obey 3 and the Chatty level: everyone does it if it can, and a "no" is said
	new lv = get_pcvar_num(g_pLevel), ob = get_pcvar_num(g_pObey)
	set_pcvar_num(g_pLevel, 3)
	set_pcvar_num(g_pObey, 3)
	new bool:c[10]
	c[0] = obey_odds(0.05) >= 1.0 && obey_always()
	c[1] = say_no_odds(0.35, false) >= 1.0 && say_no_odds(0.2, true) >= 1.0
	c[2] = say_yes_odds(0.3, false) >= 0.8 && say_yes_odds(0.3, true) >= 0.95
	c[3] = team_asked("can you guys follow me") && team_asked("everybody come to me") && !team_asked("follow me")
	set_pcvar_num(g_pLevel, 2)
	set_pcvar_num(g_pObey, 1)
	c[4] = say_no_odds(0.35, true) >= 1.0 && say_no_odds(0.1, false) >= 1.0 && say_yes_odds(0.3, true) >= 1.0 && say_yes_odds(0.3, false) >= 1.0
	c[5] = floatabs(obey_odds(0.3) - 0.3) < 0.001 && !obey_always()
	set_pcvar_num(g_pLevel, 1)
	c[6] = say_no_odds(0.5, true) >= 1.0 && say_no_odds(0.0, false) >= 1.0 && say_yes_odds(0.0, false) >= 1.0
	// each obey level: 0 most say no (a few play along), 2 most do (a busy role still says no), 3 all
	set_pcvar_num(g_pObey, 0)
	c[7] = obey_odds(0.5) <= 0.3 && obey_odds(0.97) <= 0.6 && obey_odds(0.5) > 0.0
	set_pcvar_num(g_pObey, 2)
	c[8] = obey_odds(0.6) >= 0.7 && obey_odds(0.05) < 0.5
	set_pcvar_num(g_pObey, 3)
	c[9] = obey_odds(0.05) >= 1.0
	set_pcvar_num(g_pLevel, lv)
	set_pcvar_num(g_pObey, ob)
	static const CN[][] = { "obey 3: always", "chatty: a no is always said", "chatty: an ok is said", "team orders read as the team",
		"normal level: a no and an ok always said", "obey 1: personality odds", "quiet level: a no and an ok always said", "obey 0: mostly no, some play along",
		"obey 2: mostly yes, a busy role can say no", "obey 3: even a busy role does it" }
	for (new i = 0; i < sizeof CN; i++)
	{
		c[i] ? pass++ : fail++
		server_print("[selftest] %s orders rule: %s", c[i] ? "PASS" : "FAIL", CN[i])
	}
	// Jailbreak: the warden's lines (what the first order is; talk is none), a prisoner's to the warden
	{
		static const L[][] = { "open the cells", "open the cells please", "alright, open up the cells", "open the cell doors", "open the sells", "let them out",
			"unlock the cells", "everyone out", "everybody get out", "get out of your cells", "come out of your cells now", "ok prisoners step out",
			"line up", "everyone line up", "line up against the wall", "form a line", "i want you all to line up in front of me", "stand in a line",
			"everybody get in line", "can you all line up?", "get up against that wall", "come to me", "everyone come here", "get over here",
			"all of you come over here right now", "gather around me", "come closer guys", "follow me", "everybody follow me please", "okay prisoners, follow me",
			"come with me", "stay behind me", "fallow me", "stay", "freeze", "everybody freeze!",
			"freeze or I'll shoot", "don't move", "nobody move", "stop moving", "hold it right there", "stay where you are",
			"stop right there", "wait here", "everyone wait", "go to the yard", "everyone go to the pool", "go over there",
			"move over there", "get to the pool", "walk to where I'm looking", "everyone go stand in that corner", "run to the soccer field", "go back to your cells",
			"get back in your cells", "stay in your cells", "crouch", "everyone crouch", "get down", "get down on the ground",
			"on your knees", "everybody get on the floor", "duck down", "stand up", "get up", "jump",
			"everyone jump", "jump up and down", "start jumping", "look at the wall", "face the wall", "face away",
			"turn around", "everybody turn around", "look the other way", "look at me", "everyone face me", "hands up",
			"put your hands up", "look at the floor", "drop your weapons", "drop your guns", "knives away", "put your knife away",
			"spin around", "everybody dance", "do a dance", "it's a freeday", "freeday", "free day for everyone",
			"everybody gets a freeday", "do whatever you want", "let's race", "race to the pool", "last one there dies", "last one to me is out",
			"first one to the yard wins", "let's box", "everyone box", "fight each other", "boxing", "you two box",
			"simon says", "let's play Simon says", "lets play a game of simon says", "simon says crouch", "Simon says, jump!", "simon says everybody get down",
			"simon says stand up", "red light, green light", "let's play red light green light", "red light", "green light!", "let's play hide and seek",
			"everybody hide", "last one to jump is out", "last one to crouch dies", "first one to jump gets a freeday", "cancel", "never mind",
			"stop", "stop fighting", "game over", "go", "1, 2, 3, go!", "three two one go",
			"on three, race to the pool", "when i say go, everybody jump", "in five seconds everybody crouch", "hold your fire", "don't shoot", "guards, cover the cells",
			"cover the cells", "guards follow me", "watch that door", "kill the rebel", "guards, hold your position", "im the warden, everyone line up",
			"why are you moving? everybody freeze!", "you need to line up", "go to the yard and line up", "open the cells and follow me", "open the cells?", "should i open the cells",
			"should I open the cells?", "who opened the cells", "the cells are open", "i'm going to open the cells", "i'll open the cells in a second", "don't open the cells",
			"he said open the cells", "he said, open the cells", "how do i open the cells", "when i open the cells, line up", "if anyone moves, freeze", "if you follow me you die",
			"why did you jump", "nice jump", "wait what", "wait, what?", "hold on", "come on",
			"come on guys", "lol", "what's up guys", "where is everyone", "do you guys want a freeday", "who wants to race?",
			"do you want to play simon says?", "no freeday today", "i want a freeday", "they should line up", "i got shot in the back", "slow down",
			"calm down", "stop talking", "you guys are slow", "that was a good race", "last round was fun", "go to hell",
			"get out of here lol", "follow me on twitch", "i think we should wait", "are you following me", "did he drop his knife", "i can't jump",
			"here we go", "ready?", "good job everyone", "hey guys" }
		static const E[] = { JO_OPEN, JO_OPEN, JO_OPEN, JO_OPEN, JO_OPEN, JO_OPEN, JO_OPEN, JO_OUT,
			JO_OUT, JO_OUT, JO_OUT, JO_OUT, JO_LINEUP, JO_LINEUP, JO_LINEUP, JO_LINEUP,
			JO_LINEUP, JO_LINEUP, JO_LINEUP, JO_LINEUP, JO_LINEUP, JO_COME, JO_COME, JO_COME,
			JO_COME, JO_COME, JO_COME, JO_FOLLOW, JO_FOLLOW, JO_FOLLOW, JO_FOLLOW, JO_FOLLOW,
			JO_FOLLOW, JO_STAY, JO_STAY, JO_STAY, JO_STAY, JO_STAY, JO_STAY, JO_STAY,
			JO_STAY, JO_STAY, JO_STAY, JO_STAY, JO_STAY, JO_GOTO, JO_GOTO, JO_GOTO,
			JO_GOTO, JO_GOTO, JO_GOTO, JO_GOTO, JO_GOTO, JO_CELLS, JO_CELLS, JO_CELLS,
			JO_CROUCH, JO_CROUCH, JO_CROUCH, JO_CROUCH, JO_CROUCH, JO_CROUCH, JO_CROUCH, JO_STAND,
			JO_STAND, JO_JUMP, JO_JUMP, JO_JUMP, JO_JUMP, JO_AWAY, JO_AWAY, JO_AWAY,
			JO_AWAY, JO_AWAY, JO_AWAY, JO_LOOK, JO_LOOK, JO_UP, JO_UP, JO_DOWN,
			JO_DROP, JO_DROP, JO_DROP, JO_DROP, JO_SPIN, JO_DANCE, JO_DANCE, JO_FREEDAY,
			JO_FREEDAY, JO_FREEDAY, JO_FREEDAY, JO_FREEDAY, JO_RACE, JO_RACE, JO_RACE, JO_RACE,
			JO_RACE, JO_BOX, JO_BOX, JO_BOX, JO_BOX, JO_BOX, JO_SIMON, JO_SIMON,
			JO_SIMON, JO_CROUCH, JO_JUMP, JO_CROUCH, JO_STAND, JO_REDLIGHT, JO_REDLIGHT, JO_RED,
			JO_GREEN, JO_HIDE, JO_HIDE, JO_REACT, JO_REACT, JO_REACT, JO_CANCEL, JO_CANCEL,
			JO_STOP, JO_STOP, JO_STOP, JO_GO, JO_GO, JO_GO, JO_RACE, JO_JUMP,
			JO_CROUCH, JG_HOLDFIRE, JG_HOLDFIRE, JG_COVER, JG_COVER, JG_FOLLOW, JG_COVER, JG_KILL,
			JG_STAY, JO_LINEUP, JO_STAY, JO_LINEUP, JO_GOTO, JO_OPEN, JO_NONE, JO_NONE,
			JO_NONE, JO_NONE, JO_NONE, JO_NONE, JO_NONE, JO_NONE, JO_NONE, JO_NONE,
			JO_NONE, JO_NONE, JO_NONE, JO_NONE, JO_NONE, JO_NONE, JO_NONE, JO_NONE,
			JO_NONE, JO_NONE, JO_NONE, JO_NONE, JO_NONE, JO_NONE, JO_NONE, JO_NONE,
			JO_NONE, JO_NONE, JO_NONE, JO_NONE, JO_NONE, JO_NONE, JO_NONE, JO_NONE,
			JO_NONE, JO_NONE, JO_NONE, JO_NONE, JO_NONE, JO_NONE, JO_NONE, JO_NONE,
			JO_NONE, JO_NONE, JO_NONE, JO_NONE, JO_NONE, JO_NONE }
		for (new i = 0; i < sizeof L; i++)
		{
			new m[192]
			copy(m, charsmax(m), L[i])
			normalize(m)
			voice_words(m)
			new n = jail_parse(0, m, true, false), got = n ? g_JO[0] : JO_NONE
			got == E[i] ? pass++ : fail++
			if (got != E[i])
				server_print("[selftest] FAIL jail ^"%s^" -> %d, not %d", L[i], got, E[i])
		}
		static const W[][] = { "warden, what do we do?", "warden what are we doing", "warren, what do we do?", "Gordon, where do we go", "what's the order warden?", "hey warden, repeat",
			"warden, repeat that", "boss what did you say", "can we have a freeday warden?", "warden can we get a free day", "warden, can i have last request?", "warden how many rebels?",
			"warden, how many of us are left", "warden, open the cells", "warden, let us out", "warden let's play simon says", "warden, can we race", "warden can we play hide and seek",
			"warden, give me a gun", "warden don't shoot", "warden, follow me", "warden, crouch", "warden, how are you", "warden you suck",
			"warden", "hello warden", "the warden is camping", "kill the warden", "who is the warden", "open the cells" }
		static const WE[] = { JW_ORDER, JW_ORDER, JW_ORDER, JW_ORDER, JW_ORDER, JW_REPEAT, JW_REPEAT, JW_REPEAT,
			JW_FREEDAY, JW_FREEDAY, JW_LR, JW_REBELS, JW_LEFT, JW_OPEN, JW_OPEN, JW_GAME,
			JW_GAME, JW_GAME, JW_GUN, JW_MERCY, JW_COMMAND, JW_COMMAND, JW_NONE, JW_NONE,
			JW_NONE, JW_NONE, -1, -1, -1, -1 }
		for (new i = 0; i < sizeof W; i++)
		{
			new m[192], body[128], game, got = -1
			copy(m, charsmax(m), W[i])
			normalize(m)
			jail_words(m, 127, false)
			new called = jail_warden_called(m, body, charsmax(body))
			if (called == 2)
				got = body[0] ? jail_asked(0, body, game) : 0
			got == WE[i] ? pass++ : fail++
			if (got != WE[i])
				server_print("[selftest] FAIL warden ^"%s^" -> %d (called %d, ^"%s^"), not %d", W[i], got, called, body, WE[i])
		}
	}
	server_print("[selftest] %d passed, %d failed", pass, fail)
	return PLUGIN_HANDLED
}

// gm_botchat_langs: each player's language (bots: theirs and whether they get by in English;
// people: what they wrote in last)
public cmd_langs()
{
	new other[8]
	get_pcvar_string(g_pBotLangOther, other, charsmax(other))
	server_print("[botchat] main %s, %d%% from elsewhere speaking %s", LS_LANG_DIR[ls_main_lang()], get_pcvar_num(g_pBotLangMix), other)
	for (new id = 1; id <= MaxClients; id++)
	{
		if (!is_user_connected(id))
			continue
		new name[32]
		get_user_name(id, name, charsmax(name))
		if (is_user_bot(id))
			server_print("  %-24s %-6s%s", name, LS_LANG_DIR[g_Lang[id]], g_KnowsEn[id] && g_Lang[id] ? " +en" : "")
		else
			server_print("  %-24s %-6s (person, writes)", name, LS_LANG_DIR[person_lang(id)])
	}
	return PLUGIN_HANDLED
}

// gm_botchat_lang "<text>": the language a line is read in, and what it becomes (testing)
public cmd_lang()
{
	new m[192]
	read_argv(1, m, charsmax(m))
	new l = understand_read(0, m, charsmax(m))
	server_print("[lang] %s ^"%s^"", LS_LANG_DIR[l], m)
	return PLUGIN_HANDLED
}

// gm_botchat_names: each player's name as the model's prompt shows it (testing)
public cmd_names()
{
	for (new id = 1; id <= MaxClients; id++)
		if (is_user_connected(id))
		{
			new full[32], short[32]
			get_user_name(id, full, charsmax(full))
			model_name(id, short, charsmax(short))
			server_print("[names] %s -> %s", full, short)
		}
	return PLUGIN_HANDLED
}

// Every hit, for the next round of training: what, who, the line, and the prompt it came from
ai_hit(bot, const cat[], const line[])
{
	static flat[1700]
	new bn[32]
	copy(flat, charsmax(flat), g_AiKind[bot] ? g_AiPrompt[bot] : g_HumanMsg)
	replace_all(flat, charsmax(flat), "^n", " | ")
	model_name(bot, bn, charsmax(bn))
	log_to_file("botchat_ai_hits.log", "HIT %s bot=%s mood=%d rude=%d line=^"%s^" prompt=%s", cat, bn, lobby_mood(), rude_on(), line, flat)
}

// ---- the repeat check: a content word 2+ bot lines in the recent chat already used ----------
new const REP_STOP[][] = { "that", "this", "with", "just", "they", "here", "next", "round", "nice", "what", "dont", "have", "your",
	"youre", "will", "been", "when", "then", "them", "there", "were", "from", "like", "good", "well", "yeah", "sure", "okay", "know",
	"think", "come", "going", "gonna", "want", "need", "lets", "time", "play", "game", "still", "more", "much", "really", "also",
	"only", "over", "back", "some", "even", "sorry", "mate", "dude", "guys", "haha", "lmao", "thanks", "nope", "what's", "thats",
	"whats", "cant", "wont", "didnt", "isnt", "aint", "about", "after", "again", "before", "right", "left", "last", "first", "other",
	"every", "same", "team", "give", "take", "make", "look", "said", "says", "tell", "maybe", "never", "always", "into", "onto",
	"than", "very", "those", "these", "where", "which", "while", "dead", "alive", "kill", "kills", "killed", "died", "shot",
	"shoot", "rofl", "omfg", "kkkk", "jaja", "jajaja", "blya", "davai", "kurwa", "fuck", "shit", "damn" }

bool:rep_stop(const w[])
{
	for (new i = 0; i < sizeof REP_STOP; i++)
		if (equal(w, REP_STOP[i]))
			return true
	// players' names don't count
	for (new id = 1; id <= MaxClients; id++)
		if (is_user_connected(id))
		{
			new n[32]
			model_name(id, n, charsmax(n))
			strtolower(n)
			if (equal(w, n))
				return true
		}
	return false
}

// The words of a line a repeat counts (4+ characters, starting with a letter), space separated
rep_words(const text[], out[], len)
{
	out[0] = 0
	new w[32], k
	for (new i = 0; ; i++)
	{
		new c = tolower(text[i])
		if (c && (isalnum(c) || c == 39))
		{
			if (k < charsmax(w))
				w[k++] = c
			continue
		}
		w[k] = 0
		if (k >= 4 && isalpha(w[0]) && !rep_stop(w) && contain(out, fmt(" %s ", w)) == -1)
			add(out, len, fmt(" %s ", w))
		k = 0
		if (!c)
			break
	}
}

bool:model_repeats(const line[], bot = 0)
{
	static mine[256]
	rep_words(line, mine, charsmax(mine))
	if (!mine[0])
		return false
	// bot lines among the last 10 in the chat, and this bot's own last 3 lines (further back too)
	static lines[10][256], own[3][256]
	new nl, no
	for (new back = 0; back < g_HistCount && back < 10; back++)
	{
		new i = (g_HistPos - 1 - back + HIST * 2) % HIST
		if (g_HistBot[i])
			rep_words(g_HistText[i], lines[nl++], charsmax(lines[]))
	}
	for (new back = 0; bot && back < g_HistCount && back < HIST && no < 3; back++)
	{
		new i = (g_HistPos - 1 - back + HIST * 2) % HIST
		if (g_HistId[i] == bot)
			rep_words(g_HistText[i], own[no++], charsmax(own[]))
	}
	new w[32]
	static rest[256], left[256]
	copy(left, charsmax(left), mine)
	while (left[0])
	{
		trim(left)
		if (!left[0])
			break
		strtok(left, w, charsmax(w), rest, charsmax(rest), ' ')
		copy(left, charsmax(left), rest)
		new count, mine_n
		for (new j = 0; j < nl; j++)
			if (contain(lines[j], fmt(" %s ", w)) != -1)
				count++
		for (new j = 0; j < no; j++)
			if (contain(own[j], fmt(" %s ", w)) != -1)
				mine_n++
		if (count >= 2 || mine_n >= 2)
			return true
	}
	return false
}

// Who a person's line names ("rocco u noob", "nice shot kron"): a player whose name, or its
// first four letters, starts a word in it (0: nobody)
named_in(id, const text[])
{
	new low[128]
	copy(low, charsmax(low), text)
	strtolower(low)
	for (new o = 1; o <= MaxClients; o++)
	{
		if (o == id || !is_user_connected(o))
			continue
		new n[32]
		base_name(o, n, charsmax(n))
		strtolower(n)
		if (strlen(n) < 3)
			continue
		if (strlen(n) > 4)
			n[4] = 0
		new from, at
		while ((at = contain(low[from], n)) != -1)
		{
			new s = from + at
			if (s == 0 || !isalnum(low[s - 1]))
				return o
			from = s + 1
		}
	}
	return 0
}

// `word` as a whole word ("hi" in "hi all", not in "this"), or anywhere for "?"
bool:word_in(const msg[], const word[])
{
	if (word[0] == '?')
		return contain(msg, "?") != -1
	new len = strlen(word), from = 0, at
	while ((at = contain(msg[from], word)) != -1)
	{
		new s = from + at
		new before = s > 0 ? msg[s - 1] : ' ', after = msg[s + len]
		if (!isalnum(before) && !isalnum(after))
			return true
		from = s + 1
	}
	return false
}


// Ghosting (gm_botchat_ghost, off by default): a hot-headed bot that's dead now and then tells
// its team where an enemy is from the spectator view - bad manners some people have - and the
// living bots go on it as on a callout. Not in matches or steered modes
public task_ghost()
{
	if (!get_pcvar_num(g_pGhost) || g_SteeredMode || match_like() || teams_off() || dm_like() || !cvar_exists("bot_ls_routes"))
		return
	new Float:now = get_gametime()
	for (new id = 1; id <= MaxClients; id++)
	{
		if (!is_user_connected(id) || !is_user_bot(id) || is_user_alive(id) || now < g_GhostNext[id])
			continue
		new team = get_user_team(id)
		if (team != 1 && team != 2)
			continue
		new bool:hot = has_persona(id, "rtsHOo") || (LibraryExists("gm_people", LibType_Library) && people_get(id, "temper") == 2)
		if (!hot)
		{
			g_GhostNext[id] = now + 9999.0
			continue
		}
		g_GhostNext[id] = now + random_float(25.0, 45.0)
		// an enemy alive, and a teammate alive to tell
		new foes[32], nf, mates[32], nm
		for (new i = 1; i <= MaxClients; i++)
		{
			if (!is_user_alive(i))
				continue
			if (get_user_team(i) == team)
			{
				if (is_user_bot(i))
					mates[nm++] = i
			}
			else if (get_user_team(i) == 3 - team)
				foes[nf++] = i
		}
		if (!nf || !nm)
			continue
		new foe = foes[random(nf)]
		copy(g_CtxPlace, charsmax(g_CtxPlace), g_Place[foe])
		want(id, "ghost", foe, 0.9, random_float(0.3, 1.0), 0, true)
		g_CtxPlace[0] = 0
		new Float:at[3]
		pev(foe, pev_origin, at)
		for (new k = 0; k < nm; k++)
			server_cmd("ls_bot %d callout %.0f %.0f %.0f", mates[k], at[0], at[1], at[2])
	}
}

// A hacker's kill. On a hacking server (Hackers) it's HvH: trash talk about configs and
// resolvers. The occasional hacker on a normal server gets called out - by who it killed,
// by a dead teammate watching - and after a few kills somebody starts a vote to kick it
hacker_kill(killer, victim, hk)
{
	if (!hk)
		return
	if (hk < 10)
	{
		want(victim, "death_hvh", killer, 0.3)
		want(killer, "kill_hvh", victim, 0.15)
		return
	}
	new lvl = hk - 11                       // 0 closet, 1 mixed, 2 rage
	want(victim, "death_hacker", killer, 0.3 + 0.15 * float(lvl))
	new other = random_num(1, 100) <= 25 + 10 * lvl ? any_dead_bot_on(get_user_team(victim)) : 0
	if (other && other != victim && other != killer)
		want(other, "hacker_seen", killer, 0.5)
	// (a closet one has to get away with it a while longer)
	if (++g_HackerKills[killer] >= 6 - 2 * lvl + random_num(0, 2) && !g_HackerVoted[killer])
	{
		new caller = is_user_bot(victim) ? victim : any_dead_bot_on(get_user_team(victim))
		if (!caller)
			return
		g_HackerVoted[killer] = true
		want(caller, "hacker_votekick", killer, 1.0, 2.0)
		set_task(random_float(9.0, 14.0), "task_votekick", TASK_VOTEKICK + get_user_userid(killer))
	}
}

// The vote: most of a pub votes out an obvious hacker, a closet one sometimes stays
public task_votekick(tid)
{
	new id = find_player("k", tid - TASK_VOTEKICK)
	if (!id || !is_user_connected(id))
		return
	new hk = (g_HumanBots && !g_NoHackerNative) ? hb_bot_hacker(id) : 0
	new name[32], players = 0
	get_user_name(id, name, charsmax(name))
	for (new i = 1; i <= MaxClients; i++)
		if (is_user_connected(i) && i != id)
			players++
	new bool:passes = random_num(1, 100) <= (hk >= 13 ? 90 : hk == 12 ? 75 : 55)
	new yes = passes ? players * random_num(60, 90) / 100 : players * random_num(20, 45) / 100
	client_print(0, print_chat, "%L", LANG_PLAYER, passes ? "BC_KICKVOTE_PASSED" : "BC_KICKVOTE_FAILED", name, yes, players)
	if (passes)
		server_cmd("kick #%d ^"Kicked by vote^"", get_user_userid(id))
	else
		g_HackerVoted[id] = false               // (they'll try again if it keeps going)
	g_HackerKills[id] = 0
}

// ---- Game Mode Studio's Bot Say (callfunc, no native needed) ----

// api_say(id, line, team): the bot says this line in chat, through the same queue as its own lines;
// 1 when it's on its way. Nothing for a person, with bot chat off, or an afk bot. At most a line
// every 1.5 s a bot and, over all of them, 5 at once and then one a second: a mode can't flood chat
new Float:g_ModeSayAt[33], Float:g_ModeSayLast, Float:g_ModeSayRoom = 5.0

public api_say(id, const line[], team)
{
	if (id < 1 || id > MaxClients || !is_user_connected(id) || !is_user_bot(id) || g_Career || !get_pcvar_num(g_pLevel) || bot_afk(id))
		return 0
	// plain text: no control or color codes, quotes or format codes ("%s"; "50%" is fine), and not
	// a chat command, an admin's @ or one of the game's own #texts
	new text[128], n, i
	while (line[i] && (line[i] <= ' ' || line[i] == '/' || line[i] == '!' || line[i] == '.' || line[i] == '@' || line[i] == '#'))
		i++
	for (; line[i] && n < charsmax(text); i++)
	{
		new c = line[i] & 0xFF
		if (c == '%' && (line[i + 1] == '%' || isalnum(line[i + 1])))
			continue
		text[n++] = (c < 32 || c == 127) ? ' ' : c == '"' ? 39 : c
	}
	text[n] = 0
	if (n > 120)
		utf8_cut(text, 120)
	trim(text)
	if (!text[0])
		return 0
	new bool:room
	for (i = 0; i < MAX_PENDING && !room; i++)
		room = !g_PendBot[i]
	new Float:now = get_gametime()
	g_ModeSayRoom = floatmin(g_ModeSayRoom + now - g_ModeSayLast, 5.0)
	g_ModeSayLast = now
	if (!room || g_ModeSayRoom < 1.0 || now - g_ModeSayAt[id] < 1.5)
		return 0
	g_ModeSayRoom -= 1.0
	g_ModeSayAt[id] = now
	queue(id, 0, text, MAX_CHAIN, team != 0, 0.3, "mode_say", true, true)
	return 1
}

// ---- Jailbreak: the warden's orders in plain words, and talking to "warden" -----------------
// A person who's the warden says or types an order (either chat, voice too) and gm_jail has the
// prisoners do it (jb_spoken); any person who's a guard can tell the guard bots. Only clear orders:
// questions, quotes, "if"s and talk about what happened aren't, and nothing a prisoner says is one.
// "Warden, ..." from anyone is said to the bot who's the warden, as if by name (jb_ask decides what it
// grants). docs/notes/bot-commands.md lists the wordings.

jail_state(what)
{
	if (!g_JailMode || callfunc_begin("jb_state", "gm_jail.amxx") != 1)
		return 0
	callfunc_push_int(what)
	return callfunc_end()
}

// The word is one of a ",a,b,c," list
bool:jl(const word[], const list[])
{
	new k[28]
	formatex(k, charsmax(k), ",%s,", word)
	return word[0] && contain(list, k) != -1
}

// One of the line's words is
bool:jw(const c[], const list[])
{
	new w[24], k
	for (new i = 0; ; i++)
	{
		if (c[i] && (isalnum(c[i]) || c[i] == 39))
		{
			if (k < charsmax(w))
				w[k++] = c[i]
			continue
		}
		w[k] = 0
		if (k && jl(w, list))
			return true
		k = 0
		if (!c[i])
			return false
	}
	return false
}

// It starts with these words
bool:js(const c[], const what[])
{
	new l = strlen(what)
	return equal(c, what, l) && !isalnum(c[l])
}

// What's said many ways (and what voice writes for it), as one word or the usual ones
jail_words(msg[], len, bool:typed)
{
	static const W[][] = { "free day=freeday", "three day=freeday", "free-day=freeday", "hide and seek=hideseek", "hide n seek=hideseek", "hide & seek=hideseek", "hide-and-seek=hideseek", "hide and go seek=hideseek",
		"red light, green light=rlgl", "red light green light=rlgl", "red light and green light=rlgl", "redlight greenlight=rlgl", "redlight=red light", "greenlight=green light",
		"up and down=updown", "simons says=simon says", "simon say=simon says", "simon said=simon says", "simon sez=simon says", "salmon says=simon says", "simon says,=simon says", "simon says:=simon says",
		"line-up=line up", "lineup=line up", "sells=cells", "cell doors=cells", "cell door=cells", "jail doors=cells", "jail cells=cells", "prison cells=cells", "jails=cells", "cages=cells", "every one=everyone",
		"every body=everybody", "no body=nobody", "war day=warday", "k o s=kos", "kill on sight=kos", "hold your fire=holdfire", "hold fire=holdfire", "cease fire=holdfire", "ceasefire=holdfire",
		"do not=dont", "dont anybody=dont", "dont anyone=dont", "dont any of you=dont", "dont you dare=dont", "dont even=dont", "dont you=dont", "don t=dont", "right where you are=there", "where you are=there", "where you stand=there",
		"where im looking=there", "where i am looking=there", "where i look=there", "where im pointing=there", "where i point=there", "where im aiming=there", "where i aim=there",
		"terrorists=prisoners", "prisoner's=prisoners", "ladies and gentlemen=prisoners", "ready, set, go=ready set go", "and then=then", "each and every one=everyone" }
	static const V[][] = { "war den=warden", "ward in=warden", "ward and=warden", "warned in=warden", "warren=warden", "warrens=warden", "gordon=warden", "wharton=warden", "warton=warden", "worden=warden",
		"wardon=warden", "wardan=warden", "wardin=warden", "warding=warden", "walden=warden", "open the sales=open the cells", "open the sails=open the cells", "open the self=open the cells", "open the cell=open the cells",
		"opened the cells=open the cells", "lying up=line up", "lined up=line up", "free the day=freeday" }
	new from[28], to[20]
	for (new i = 0; i < sizeof W + (typed ? 0 : sizeof V); i++)
	{
		new one[48]
		if (i < sizeof W)
			copy(one, charsmax(one), W[i])
		else
			copy(one, charsmax(one), V[i - sizeof W])
		new eq = contain(one, "=")
		copy(to, charsmax(to), one[eq + 1])
		one[eq] = 0
		copy(from, charsmax(from), one)
		if (contain(msg, from) == -1)
			continue
		// (someone's own name, or "who opened the cells": left as it is)
		if (i >= sizeof W && (addressed(from) || (equal(from, "opened", 6) && !equal(msg, from, strlen(from)))))
			continue
		replace_word(msg, len, from, to)
	}
}

// The line starts (or ends) with the warden's title: 2, and `body` is the rest. Only about him: 1
jail_warden_called(const msg[], body[], len)
{
	static const WHO[] = ",warden,wardens,warden's,boss,chief,"
	static const LEAD[] = ",hey,yo,ok,okay,hi,hello,please,um,uh,so,but,and,mr,mister,sir,dear,the,oh,well,excuse,me,our,ey,ay,hay,"
	new c[128], w[24], at, guard
	copy(c, charsmax(c), msg)
	for (new i = 0; c[i]; i++)
		if (c[i] == ',' || c[i] == '.' || c[i] == '!' || c[i] == ':' || c[i] == '-')
			c[i] = ' '
	while (replace_string(c, charsmax(c), "  ", " ")) {}
	trim(c)
	body[0] = 0
	while (c[at] && guard++ < 5)
	{
		copyc(w, charsmax(w), c[at], ' ')
		new l = strlen(w)
		new q = l
		while (q > 0 && w[q - 1] == '?')
			w[--q] = 0
		if (jl(w, WHO))
		{
			while (c[at + l] == ' ')
				l++
			copy(body, len, c[at + l])
			// ("the warden is camping": about him)
			new nx[16]
			copyc(nx, charsmax(nx), body, ' ')
			if (jl(nx, ",is,was,has,died,dies,sucks,just,needs,should,said,says,got,killed,shot,"))
				return 1
			return 2
		}
		if (!jl(w, LEAD))
			break
		at += l
		while (c[at] == ' ')
			at++
	}
	new l = strlen(c), bool:q
	while (l && c[l - 1] == '?')
	{
		c[--l] = 0
		q = true
	}
	trim(c)
	l = strlen(c)
	new sp = l
	while (sp > 0 && c[sp - 1] != ' ')
		sp--
	if (sp > 1 && jl(c[sp], WHO) && !jl_before(c, sp))
	{
		c[sp - 1] = 0
		copy(body, len, c)
		if (q)
			add(body, len, "?")
		return 2
	}
	return jw(c, ",warden,wardens,") ? 1 : 0
}

// ("kill the warden", "who is warden": not called)
bool:jl_before(const c[], sp)
{
	new p = sp - 1, w[16], k
	new s = p
	while (s > 0 && c[s - 1] != ' ')
		s--
	while (s < p && k < charsmax(w))
		w[k++] = c[s++]
	w[k] = 0
	return jl(w, ",the,a,is,be,my,our,your,are,new,got,as,")
}

// "... or die", "... until i say"
jail_cut(out[])
{
	static const CUT[][] = { " or die", " or else", " or you", " or i", " or ill", " or get", " or be", " until ", " till ", " for a sec", " for a min", " for now", " so i can", " so that", " because " }
	for (new i = 0; i < sizeof CUT; i++)
	{
		new at = contain(out, CUT[i])
		if (at > 1)
			out[at] = 0
	}
}

// What an order is wrapped in, off: "ok prisoners i want you all to", "everyone needs to"
jail_plain(const c[], out[], len)
{
	static const LEAD[][] = { "prisoners", "prisoner", "inmates", "inmate", "convicts", "criminals", "listen up", "listen", "attention", "all prisoners", "every prisoner", "everyone else", "the rest of you", "the rest", "rest of you",
		"i said", "i want all of you", "i want you all", "i want everyone", "i want everybody", "i want to see everyone", "i want to see you", "i need everyone", "i need you all", "i need everybody", "i order you", "i order you all",
		"needs to", "need to", "has to", "have to", "must", "gotta", "got to", "time to", "time for", "its time to", "its time for", "its", "it is", "today is", "this is", "warden says", "the warden says", "order", "orders", "new order", "next order", "my order is",
		"the order is", "next", "finally", "play", "start", "have", "do", "lets have", "game of", "round of", "gentlemen", "ladies", "you guys", "you lot", "yall", "all of yall", "um", "uh", "alright then", "back", "all", "each of you", "every one of you",
		"you will", "you all will", "you are going to", "you are now", "everybody is", "everyone is", "gets", "get to", "give", "gave", "hurry up", "hurry", "start to", "begin to", "folks", "people", "lads", "boys" }
	static const TAIL[][] = { "prisoners", "inmates", "people", "folks", "boys", "lads", "ladies", "gentlemen", "all of you", "you all", "all", "again", "quickly", "lol", "haha", "ok", "okay", "sir", "this instant", "at once", "right away", "real quick", "fast" }
	copy(out, len, c)
	jail_cut(out)
	new was[128]
	for (new guard = 0; guard < 8; guard++)
	{
		copy(was, charsmax(was), out)
		new tmp[128]
		copy(tmp, charsmax(tmp), out)
		order_plain(tmp, out, len)
		new l = strlen(out)
		for (new i = 0; i < sizeof LEAD; i++)
		{
			new k = strlen(LEAD[i])
			if (k < l && equal(out, LEAD[i], k) && out[k] == ' ')
			{
				// ("get to the pool", "back to your cells", "do a dance": the words after tell)
				copy(tmp, charsmax(tmp), out[k + 1])
				copy(out, len, tmp)
				l = strlen(out)
			}
		}
		for (new i = 0; i < sizeof TAIL; i++)
		{
			new k = strlen(TAIL[i])
			if (k + 1 < l && out[l - k - 1] == ' ' && equal(out[l - k], TAIL[i]))
			{
				out[l - k - 1] = 0
				l = strlen(out)
			}
		}
		trim(out)
		if (equal(was, out))
			return
	}
}

// Talk, not an order: 1; what comes after it isn't one either: 2 ("if anyone moves, ...", "he said, ...")
jail_chatter(const raw[])
{
	new c[128]
	copy(c, charsmax(c), raw)
	trim(c)
	// (a request put as a question is one: "can you all line up?")
	static const ASK[][] = { "can you", "could you", "will you", "would you", "can everyone", "could everyone", "can everybody", "could everybody", "can all", "could all", "can yall", "can the prisoners", "can prisoners", "would everyone", "would everybody", "can we all" }
	new bool:ask
	for (new i = 0; i < sizeof ASK && !ask; i++)
		ask = contain(c, ASK[i]) >= 0 && contain(c, ASK[i]) < 24
	if (contain(c, "?") != -1 && !ask)
		return 1
	if (contain(c, "^"") != -1)
		return 2
	if (jw(c, ",if,unless,when,whenever,") || js(c, "once"))
		return 2
	if ((word_in(c, "said") || word_in(c, "told") || word_in(c, "say") || word_in(c, "says")) && !word_in(c, "i said") && !word_in(c, "simon says") && !word_in(c, "warden says") && !word_in(c, "say hi"))
		return 2
	if (jw(c, ",what,whats,why,whys,who,whos,whose,how,hows,where,wheres,which,was,were,did,didnt,does,doesnt,had,been,would,wouldnt,should,shouldnt,could,couldnt,think,thought,guess,know,knows,remember,wish,wanted,asked,asking,saw,heard,hear,he,hes,she,shes,they,theyre,them,him,yesterday,imagine,because,cant,wont,isnt,arent,wasnt,havent,ive,im,ill,id,youre,almost,nice,sick,wow,about,")
		&& !ask && !word_in(c, "let them out") && !word_in(c, "release them") && !word_in(c, "let em out") && !js(c, "you should") && !js(c, "everyone should") && !js(c, "im the warden") && !word_in(c, "drop them")
		&& !word_in(c, "watch them") && !word_in(c, "kill him") && !word_in(c, "shoot him") && !word_in(c, "get him") && !word_in(c, "kill them") && !word_in(c, "youre free") && !word_in(c, "can see them"))
		return 1
	if (word_in(c, "i") && !word_in(c, "i said") && !word_in(c, "i want") && !word_in(c, "i need") && !word_in(c, "i order") && !word_in(c, "i can see"))
		return 1
	if (js(c, "is") || js(c, "are") || js(c, "am") || js(c, "do you") || js(c, "do we") || js(c, "have you") || js(c, "has anyone") || js(c, "may") || js(c, "can we have") || js(c, "can we get") || js(c, "shall"))
		return 1
	if (word_in(c, "last round") || word_in(c, "next round") || word_in(c, "last time") || word_in(c, "next time") || word_in(c, "supposed to"))
		return 1
	if (word_in(c, "never") && !word_in(c, "never mind"))
		return 1
	if (word_in(c, "dont") && !word_in(c, "dont move") && !word_in(c, "dont leave") && !word_in(c, "dont shoot") && !word_in(c, "dont fire") && !word_in(c, "dont kill") && !word_in(c, "dont freekill")
		&& !word_in(c, "dont look at me") && !word_in(c, "dont stop"))
		return 1
	return 0
}

// A place by its name on any map; else where he's looking
jail_place(const c[])
{
	if (jw(c, ",cells,cell,"))
		return JP_CELLS
	if (jw(c, ",pool,water,pools,"))
		return JP_POOL
	if (jw(c, ",yard,courtyard,outside,"))
		return JP_YARD
	if (jw(c, ",armory,armoury,armor,"))
		return JP_ARMORY
	if (jw(c, ",wall,walls,"))
		return JP_WALL
	if (jw(c, ",me,here,"))
		return JP_ME
	return JP_AIM
}

// A clause (its wrapping off) as an order to the prisoners. `crowd`: said to all of them
jail_order(const c[], const raw[], bool:crowd, bool:whole, &place, &flags)
{
	new n = count_words(c), w1[24], w2[24], rest[128]
	place = JP_AIM
	if (!n || n > 9)
		return JO_NONE
	copy(rest, charsmax(rest), c)
	strtok2(rest, w1, charsmax(w1), rest, charsmax(rest), ' ', TRIM_FULL)
	copyc(w2, charsmax(w2), rest, ' ')
	// -- games
	if (word_in(c, "rlgl"))
		return JO_REDLIGHT
	if (n <= 3 && js(c, "red light"))
		return JO_RED
	if (n <= 3 && js(c, "green light"))
		return JO_GREEN
	if (word_in(c, "hideseek"))
		return jl(w1, ",stop,end,no,cancel,") ? JO_STOP : (word_in(c, "day") ? JO_HNSDAY : JO_HIDE)
	if (equal(w1, "hide") && n <= 4)
		return JO_HIDE
	if (jl(w1, ",warday,") && n <= 3)
		return JO_WARDAY
	if (equal(c, "simon") || equal(c, "simon says") || (word_in(c, "simon says") && n <= 4 && jl(w1, ",game,some,quick,")))
		return JO_SIMON
	if (jw(c, ",last,first,") && jw(c, ",one,person,guy,prisoner,man,inmate,to,") && !js(c, "first of") && !word_in(c, "request"))
	{
		if (word_in(c, "first"))
			flags |= JF_FIRST
		place = 1
		if (jw(c, ",jump,jumps,jumping,hop,hops,"))
			return JO_REACT
		if (jw(c, ",crouch,crouches,crouching,duck,ducks,down,squat,squats,kneel,knees,"))
		{
			flags |= JF_CROUCH
			return JO_REACT
		}
		place = JP_AIM
		if (jw(c, ",react,reacts,"))
			return JO_REACT
		if (jw(c, ",to,reach,reaches,get,gets,make,makes,touch,there,here,"))
		{
			place = jail_place(c)
			if (place == JP_WALL || place == JP_CELLS)
				place = place == JP_CELLS ? JP_CELLS : JP_AIM
			return JO_RACE
		}
		flags &= ~JF_FIRST
		return JO_NONE
	}
	if (jl(w1, ",race,run,quick,") && word_in(c, "race") || js(c, "race") || (word_in(c, "race") && n <= 2))
	{
		place = jail_place(c)
		if (place == JP_WALL)
			place = JP_AIM
		return jl(w1, ",stop,end,no,cancel,") ? JO_STOP : JO_RACE
	}
	if (jw(c, ",box,boxing,fight,fighting,brawl,deathmatch,"))
	{
		if (jl(w1, ",stop,no,quit,end,"))
			return JO_STOP
		if (jl(w1, ",box,boxing,fight,brawl,knife,deathmatch,") && n <= 5 || n <= 2)
			return JO_BOX
	}
	if ((js(c, "knife each other") || js(c, "kill each other")) && n <= 4)
		return JO_BOX
	if (jl(w1, ",react,reaction,reactions,") && n <= 3)
		return JO_REACT
	// -- freeday
	if (word_in(c, "freeday") && n <= 7 && !jw(raw, ",no,not,never,want,wants,love,hate,like,maybe,another,please,pls,hope,after,"))
		return JO_FREEDAY
	if (n <= 6 && (js(c, "whatever you want") || js(c, "what you want") || js(c, "do whatever") || js(c, "youre free") || js(c, "you are free") || js(c, "are free") || js(c, "free to go")) && !js(raw, "what"))
		return JO_FREEDAY
	// -- the cells
	if (jl(w1, ",open,unlock,") && n <= 6 && jw(c, ",cells,cell,door,doors,gate,gates,up,"))
		return JO_OPEN
	if (jl(w1, ",let,release,free,") && n <= 4 && jw(c, ",them,em,everyone,everybody,prisoners,inmates,out,") && (!equal(w1, "let") || word_in(c, "out")))
		return JO_OPEN
	if (jw(c, ",cells,cell,"))
	{
		if (jl(w1, ",leave,exit,out,come,step,") || word_in(c, "out of"))
			return word_in(raw, "dont leave") ? JO_CELLS : JO_OUT
		if (jl(w1, ",go,get,return,stay,inside,into,in,move,run,walk,head,remain,wait,back,to,dont,") && n <= 7 && !jw(c, ",open,are,"))
			return JO_CELLS
	}
	if (js(c, "lock up") || js(c, "lockdown"))
		return JO_CELLS
	// -- stop, never mind
	static const CANCEL[][] = { "cancel", "cancel order", "cancel orders", "cancel game", "nevermind", "never mind", "nvm", "scratch", "forget it", "as you were", "at ease", "no orders", "no more orders", "dismissed", "order cancelled", "cancel everything" }
	for (new i = 0; i < sizeof CANCEL; i++)
		if (equal(c, CANCEL[i]))
			return JO_CANCEL
	static const STOP[][] = { "stop game", "end game", "game over", "games over", "game is over", "stop playing", "stop it", "stop simon says", "stop race", "enough", "thats enough", "break it up", "end simon says", "stop games", "game is done" }
	for (new i = 0; i < sizeof STOP; i++)
		if (equal(c, STOP[i]))
			return JO_STOP
	if (equal(c, "stop") && (whole || crowd))
		return JO_STOP
	if (jl(w1, ",stop,quit,") && jl(w2, ",jumping,spinning,dancing,crouching,ducking,squatting,hopping,"))
		return JO_STAND
	// -- face, look, hands
	if (jl(w1, ",face,look,stare,turn,eyes,watch,backs,keep,") && n <= 7)
	{
		if (word_in(c, "wall") || word_in(c, "walls") || word_in(c, "away") || js(c, "turn around") || js(c, "turn backs") || js(c, "turn back") || word_in(c, "other way") || js(c, "backs to me") || word_in(raw, "dont look at me"))
			return JO_AWAY
		if (jw(c, ",down,floor,ground,feet,") && !equal(w1, "turn"))
			return JO_DOWN
		if (jw(c, ",up,sky,ceiling,"))
			return JO_UP
		if (jl(w1, ",face,look,eyes,stare,turn,watch,") && jw(c, ",me,here,warden,"))
			return JO_LOOK
	}
	if (word_in(raw, "dont look at me"))
		return JO_AWAY
	if ((jl(w1, ",hands,hand,arms,surrender,") || js(c, "put hands") || js(c, "get hands")) && n <= 8 && (equal(w1, "surrender") || jw(c, ",up,air,head,heads,see,")))
		return JO_UP
	if (js(c, "heads down") || js(c, "head down"))
		return JO_DOWN
	// -- lines
	if (n <= 8 && (word_in(c, "line up") || word_in(c, "in line") || word_in(c, "in single file") || js(c, "single file") || word_in(c, "in row") || js(c, "shoulder to shoulder") || js(c, "side by side")
		|| js(c, "form line") || js(c, "form up") || js(c, "make line") || js(c, "queue up") || js(c, "stand in line") || js(c, "form row") || js(c, "form single") || equal(c, "line")
		|| word_in(c, "against wall") || word_in(c, "against walls") || js(c, "on wall") || js(c, "wall") || word_in(c, "to wall") || word_in(c, "on wall") || word_in(c, "up wall") || js(c, "in lines")))
	{
		if (!jl(w1, ",stop,no,nice,"))
		{
			place = jail_place(c) == JP_WALL ? JP_WALL : JP_AIM
			return JO_LINEUP
		}
	}
	// -- down, up, jump, spin
	if (jl(w1, ",drop,lower,holster,put,throw,ditch,toss,lose,lay,") && jw(c, ",gun,guns,weapon,weapons,knife,knives,knifes,") || js(c, "disarm") || (jl(w1, ",weapons,weapon,guns,knives,knife,knifes,") && jw(c, ",down,away,ground,floor,")) || equal(c, "drop it") || equal(c, "drop them"))
		return JO_DROP
	if (n <= 6 && !jw(c, ",there,here,ladder,stairs,off,from,pool,water,calm,slow,"))
	{
		if (jl(w1, ",crouch,duck,squat,kneel,") || js(c, "stay crouched") || js(c, "keep crouching"))
			return JO_CROUCH
		if (jl(w1, ",get,sit,lie,lay,stay,down,everybody,drop,hit,on,to,go,be,fall,") && jw(c, ",down,knees,ground,floor,deck,low,sit,dirt,"))
		{
			if (!equal(c, "down") || crowd || whole)
				return JO_CROUCH
		}
		if (equal(c, "sit"))
			return JO_CROUCH
		if (js(c, "stand up") || js(c, "get up") || equal(c, "stand") || js(c, "on feet") || js(c, "get on feet") || js(c, "to feet") || js(c, "rise") || js(c, "uncrouch") || (equal(c, "up") && crowd))
			return JO_STAND
		if (jl(w1, ",jump,hop,leap,bounce,jumping,") && n <= 4 || (jl(w1, ",keep,start,") && jl(w2, ",jumping,hopping,bouncing,")))
		{
			if (word_in(c, "updown") || jw(c, ",keep,start,jumping,nonstop,"))
				flags |= JF_LONG
			return JO_JUMP
		}
		if (jl(w1, ",spin,twirl,spinning,360,pirouette,") || (equal(w1, "keep") && equal(w2, "spinning")))
			return JO_SPIN
		if (jl(w1, ",dance,boogie,twerk,breakdance,dancing,groove,") || js(c, "show me moves") || js(c, "bust move") || js(c, "shake it"))
			return JO_DANCE
	}
	// -- after the warden
	if (jw(c, ",twitch,youtube,instagram,twitter,discord,insta,"))
		return JO_NONE
	if (n <= 7)
	{
		if (equal(w1, "follow") && (n == 1 || jw(c, ",me,us,warden,leader,behind,")))
			return JO_FOLLOW
		if (jl(w1, ",come,stay,stick,keep,walk,move,run,get,fall,with,behind,on,be,close,right,") && (word_in(c, "with me") || word_in(c, "behind me") || word_in(c, "close to me") || word_in(c, "with us") || word_in(c, "next to me") || word_in(c, "near me") || equal(c, "on me")))
			return JO_FOLLOW
		if (equal(c, "fall in") || equal(c, "keep up") || equal(c, "come along") || (word_in(raw, "this way") && jl(w1, ",come,way,walk,go,move,")))
			return JO_FOLLOW
	}
	// -- stay
	static const STAY[][] = { "freeze", "halt", "stay", "stay there", "stay here", "stay put", "stay still", "stay where you are", "stay right there", "stay right here", "stay in place", "stay in position", "stand still", "stand there", "stand right there",
		"stand here", "stand where you are", "hold still", "hold it", "hold it right there", "hold it there", "hold position", "hold positions", "hold there", "hold here", "hold right there", "wait here", "wait there", "wait right there", "wait right here", "wait for me",
		"wait where you are", "remain where you are", "remain still", "remain there", "stop right there", "stop there", "stop moving", "stop walking", "stop running", "stop where you are", "quit moving", "dont move", "dont move muscle", "dont move inch",
		"nobody move", "nobody moves", "no one move", "no one moves", "no moving", "not one step", "not another step", "freeze right there", "freeze there", "freeze where you are", "stop and stay", "keep still", "stay in spot", "nobody move muscle", "stop here", "stop right here", "stay right where you are" }
	for (new i = 0; i < sizeof STAY; i++)
		if (equal(c, STAY[i]))
			return JO_STAY
	if (jl(w1, ",freeze,halt,") && n <= 3)
		return JO_STAY
	if (crowd && (equal(c, "wait") || equal(c, "hold up") || equal(c, "hold on") || equal(c, "hold")))
		return JO_STAY
	// -- out, here, there
	static const OUT[][] = { "get out", "come out", "come on out", "step out", "step outside", "move out", "out you go", "get out here", "head out", "go out", "come outside", "get outside" }
	for (new i = 0; i < sizeof OUT; i++)
		if (equal(c, OUT[i]))
			return JO_OUT
	if (equal(c, "out") && (crowd || whole))
		return JO_OUT
	if (n <= 7 && !word_in(c, "out of here") && !word_in(c, "get me"))
	{
		if (jl(w1, ",come,get,walk,run,move,step,gather,rally,crawl,meet,bring,over,assemble,group,regroup,return,sprint,stand,up,")
			&& (word_in(c, "here") || word_in(c, "to me") || word_in(c, "around me") || word_in(c, "on me") || word_in(c, "closer") || word_in(c, "in front of me") || word_in(c, "front of me")))
		{
			if (word_in(c, "front of me"))
				return JO_LINEUP
			place = JP_ME
			return JO_COME
		}
		if (jl(w1, ",gather,assemble,regroup,") && n <= 4 || equal(c, "group up") || equal(c, "come over") || equal(c, "come back") || (crowd && (equal(c, "come") || equal(c, "here"))) || (n <= 2 && js(raw, "to me")))
		{
			place = JP_ME
			return JO_COME
		}
	}
	if (n <= 8)
	{
		static const PLACES[] = ",there,spot,yard,courtyard,pool,water,field,court,gym,roof,tower,marker,mark,ring,corner,middle,center,centre,side,stairs,stage,kitchen,cafeteria,canteen,showers,shower,disco,library,soccer,football,basketball,track,door,doors,wall,platform,grass,sand,area,room,hall,hallway,corridor,tunnel,arena,tree,ladder,outside,bridge,box,circle,square,cage,bus,truck,car,building,house,"
		if (!jw(c, ",hell,sleep,bed,home,fuck,work,school,ahead,away,crazy,wrong,") && !js(c, "go for") && !js(c, "go on"))
		{
			if (jl(w1, ",go,move,walk,run,head,march,proceed,swim,sprint,crawl,climb,jump,step,get,stand,wait,stay,sit,hurry,travel,") && jw(c, PLACES))
			{
				place = jail_place(c)
				if (place == JP_WALL || place == JP_ME)
					place = JP_AIM
				return JO_GOTO
			}
			if (jl(w1, ",go,move,walk,run,head,march,proceed,swim,") && jw(c, ",to,into,onto,towards,toward,over,inside,through,in,up,down,") && n >= 3 && (n <= 6 || crowd))
				return JO_GOTO
			if (js(c, "over there") && n <= 3 || (equal(c, "there") && crowd) || (jl(w1, ",yard,pool,outside,") && n <= 2))
			{
				place = jail_place(c)
				return JO_GOTO
			}
		}
	}
	return JO_NONE
}

// A clause as an order to the guard bots; `plain`: it wasn't said to them by name (the warden's: only what
// can't be for the prisoners)
jail_guard(const c[], const raw[], bool:crowd, bool:whole, bool:plain, bool:named, &place, &flags)
{
	new n = count_words(c), w1[24]
	copyc(w1, charsmax(w1), c, ' ')
	place = JP_AIM
	if (!n || n > 9)
		return JO_NONE
	if (word_in(c, "holdfire") || ((js(c, "dont") || js(c, "stop") || js(c, "no")) && jw(c, ",shoot,fire,kill,shooting,firing,killing,freekill,freekills,freekilling,")))
		return JG_HOLDFIRE
	if (js(c, "open fire") || js(c, "fire at will") || js(c, "weapons free") || js(c, "shoot to kill"))
		return JG_KILL
	if (jl(w1, ",kill,shoot,get,take,hunt,find,chase,waste,stop,") && (jw(c, ",rebel,rebels,rebelling,rebeller,") || (named && jl(w1, ",kill,shoot,hunt,chase,"))))
		return JG_KILL
	if (jl(w1, ",kill,shoot,get,") && (js(c, "kill him") || js(c, "shoot him") || js(c, "get him") || word_in(c, "guy")))
	{
		flags |= JF_ONE
		return JG_KILL
	}
	if (jl(w1, ",cover,watch,guard,protect,secure,defend,block,man,") && n >= 2 && !js(c, "watch out"))
	{
		place = jail_place(c)
		if (jw(c, ",me,us,back,") && !plain)
			return JG_FOLLOW
		if (jw(c, ",cells,cell,door,doors,armory,armoury,gate,gates,exit,entrance,corridor,hallway,yard,ladder,vent,vents,stairs,"))
		{
			if (place == JP_WALL || place == JP_POOL || place == JP_ME)
				place = JP_AIM
			return JG_COVER
		}
		if (plain)
			return JO_NONE
		if (jw(c, ",prisoners,them,inmates,everyone,"))
			return JG_FREE
		return JG_COVER
	}
	if (plain)
		return JO_NONE
	if (equal(c, "as you were") || equal(c, "at ease") || equal(c, "your thing") || js(c, "thing") || equal(c, "nvm") || equal(c, "never mind") || equal(c, "dismissed") || equal(c, "carry on") || equal(c, "spread out") || word_in(c, "posts"))
		return JG_FREE
	switch (jail_order(c, raw, crowd, whole, place, flags))
	{
		case JO_FOLLOW: return JG_FOLLOW
		case JO_COME, JO_OUT: return JG_COME
		case JO_STAY, JO_STOP: return JG_STAY
		case JO_GOTO, JO_CELLS: return JG_COVER
		case JO_CANCEL: return JG_FREE
	}
	return JO_NONE
}

// Who's named in it (bits): bots by any of their name they go by, people by a word of it. The names come out
jail_names(c[], len, speaker)
{
	new bits, parts[4][24]
	for (new i = 1; i <= MaxClients; i++)
	{
		if (i == speaker || !is_user_connected(i))
			continue
		new n = name_parts(i, parts, 4), bool:hit = is_user_bot(i) && name_score(c, i) >= 3
		for (new p = 0; p < n; p++)
		{
			if (strlen(parts[p]) < 3 || common_word(parts[p]) || !word_in(c, parts[p]) || (is_user_bot(i) && !hit))
				continue
			// (a name that's a word of the orders: "Box", "Freeze", "Yard")
			if (jl(parts[p], ",box,freeze,yard,pool,race,line,wall,follow,crouch,duck,hop,spin,dance,guard,guards,warden,prisoner,prisoners,everyone,everybody,simon,cell,cells,open,light,red,green,fight,hide,kill,rebel,"))
				continue
			hit = true
			replace_word(c, len, parts[p], "")
		}
		if (hit)
			bits |= 1 << (i & 31)
	}
	while (replace_string(c, len, "  ", " ")) {}
	trim(c)
	return bits
}

// What a guard said, as orders (g_JO and the rest): how many. `warden`: it's the warden
jail_parse(id, const said[], bool:warden, bool:typed)
{
	new line[192], flags0, not, n, pending
	g_JSecs = 0
	copy(line, charsmax(line), said)
	jail_words(line, 127, typed)
	// "go!": what's waiting for it
	new g[64]
	copy(g, charsmax(g), line)
	for (new i = 0; g[i]; i++)
		if (g[i] == ',' || g[i] == '.' || g[i] == '!' || g[i] == '-')
			g[i] = ' '
	while (replace_string(g, charsmax(g), "  ", " ")) {}
	trim(g)
	if (js(g, "ok") || js(g, "and"))
		copy(g, charsmax(g), g[g[0] == 'o' ? 2 : 3])
	trim(g)
	static const GO[][] = { "go", "go go", "go go go", "now", "go now", "begin", "three", "3", "1 2 3", "1 2 3 go", "one two three", "one two three go", "3 2 1", "3 2 1 go", "three two one", "three two one go", "ready set go", "mark", "1 2 3 now", "two three", "2 3", "ready go" }
	if (warden)
		for (new i = 0; i < sizeof GO; i++)
			if (equal(g, GO[i]))
			{
				g_JO[0] = JO_GO
				g_JPlace[0] = g_JFlags[0] = g_JWho[0] = g_JNot[0] = 0
				return 1
			}
	// "on three", "when i say go", "in five seconds"
	static const ARM[][] = { "on the count of three", "on the count of 3", "on three", "on 3", "on my mark", "on my go", "on go", "on my command", "on my signal", "on my call", "when i say so", "when i say go", "when i say now", "when i say",
		"when i count to three", "when i count to 3", "after i count to three" }
	new bool:arm
	for (new i = 0; i < sizeof ARM; i++)
		if (word_in(line, ARM[i]))
		{
			replace_word(line, 127, ARM[i], "")
			arm = true
		}
	static const NUM[][] = { "", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten" }
	for (new i = 1; i <= 10; i++)
	{
		new a[24], b[24]
		formatex(a, charsmax(a), "in %s second", NUM[i])
		formatex(b, charsmax(b), "in %d second", i)
		for (new k = 0; k < 4; k++)
		{
			new t[28]
			formatex(t, charsmax(t), "%s%s", k & 1 ? b : a, k & 2 ? "" : "s")
			if (word_in(line, t))
			{
				g_JSecs = i
				replace_word(line, 127, t, "")
			}
		}
	}
	trim(line)
	while (line[0] == ',' || line[0] == ' ')
		copy(line, charsmax(line), line[1])
	// "everybody except Bob and Jim"
	static const EX[][] = { " except for ", " except ", " besides ", " apart from ", " other than ", " but not ", " but " }
	for (new i = 0; i < sizeof EX && !not; i++)
	{
		new at = contain(line, EX[i])
		if (at < 0)
			continue
		new tail[128], keep[128]
		copy(tail, charsmax(tail), line[at + strlen(EX[i])])
		copy(keep, charsmax(keep), tail)
		new bits = jail_names(tail, charsmax(tail), id)
		if (!bits)
			continue
		not = bits
		// (what follows the names is still the order: "everybody except bob line up")
		replace_word(tail, charsmax(tail), "and", "")
		line[at] = 0
		if (tail[0])
		{
			add(line, charsmax(line), " ")
			add(line, charsmax(line), tail)
		}
	}
	// who: "you two", "you there"
	static const TWO[][] = { "you two", "you 2", "both of you", "you both", "the two of you" }
	for (new i = 0; i < sizeof TWO; i++)
		if (word_in(line, TWO[i]))
		{
			replace_word(line, 127, TWO[i], "")
			flags0 |= JF_TWO
		}
	if (word_in(line, "you three"))
	{
		replace_word(line, 127, "you three", "")
		flags0 |= JF_THREE
	}
	static const ONE[][] = { "hey you", "you there", "you over there", "you right there", "yes you" }
	trim(line)
	for (new i = 0; i < sizeof ONE; i++)
		if (js(line, ONE[i]))
		{
			replace_word(line, 127, ONE[i], "")
			flags0 |= JF_ONE
		}
	// the guards called
	new bool:guards
	trim(line)
	static const GUARDS[][] = { "guards", "officers", "cops", "cts", "deputies", "fellow guards", "my guards", "all guards", "ok guards", "hey guards" }
	for (new i = 0; i < sizeof GUARDS; i++)
	{
		new l = strlen(line), k = strlen(GUARDS[i])
		if (js(line, GUARDS[i]) || (l > k && (equal(line[l - k], GUARDS[i]) || (line[l - 1] == '.' && l > k + 1 && equal(line[l - k - 1], GUARDS[i], k))) && line[l - k - 1] == ' '))
		{
			guards = true
			replace_word(line, 127, GUARDS[i], "")
			break
		}
	}
	replace_string(line, charsmax(line), " then ", ",")
	replace_string(line, charsmax(line), " and ", ",")
	replace_string(line, charsmax(line), ". ", ",")
	replace_string(line, charsmax(line), "? ", "?,")
	replace_string(line, charsmax(line), "! ", ",")
	replace_string(line, charsmax(line), ";", ",")
	new clause[128], plain[128], bool:skip, nc
	for (new i = 0; line[i]; i++)
		if (line[i] == ',')
			nc++
	for (new guard = 0; line[0] && n < JAIL_MAX && guard < 10; guard++)
	{
		strtok2(line, clause, charsmax(clause), line, charsmax(line), ',', TRIM_FULL)
		if (!clause[0])
			continue
		new bool:crowd = crowd_words(clause) || jw(clause, ",prisoners,inmates,prisoner,nobody,convicts,")
		new bits = jail_names(clause, charsmax(clause), id)
		if (!clause[0])
		{
			pending |= bits
			continue
		}
		jail_cut(clause)
		// ("Bob is a rebel", "mark Bob")
		new bool:kos = warden && bits && jail_side(bits) == 1 && contain(clause, "?") < 0 && (js(clause, "is a rebel") || js(clause, "is rebel") || js(clause, "is kos") || js(clause, "kos")
			|| js(clause, "is rebelling") || js(clause, "mark") || js(clause, "rebel")) && count_words(clause) <= 4
		new ch = kos ? 0 : jail_chatter(clause)
		if (skip || ch)
		{
			skip = ch == 2
			continue
		}
		new flags = flags0, place, kind
		jail_plain(clause, plain, charsmax(plain))
		if (js(plain, "simon says") && count_words(plain) > 2)
		{
			new t[128]
			copy(t, charsmax(t), plain[10])
			trim(t)
			jail_plain(t, plain, charsmax(plain))
			flags |= JF_SIMON
		}
		// the ones named: prisoners, or guards
		new who = bits | pending, mates, others
		for (new i = 1; i <= MaxClients; i++)
			if (who & (1 << (i & 31)))
				get_user_team(i) == 2 ? (mates |= 1 << (i & 31)) : (others |= 1 << (i & 31))
		new bool:whole = !nc
		new bool:toguards = guards || (mates && !others)
		if (kos)
			kind = JO_KOS
		if (!kind && (toguards || !warden))
			kind = others && !jw(plain, ",kill,shoot,hunt,chase,get,") && !toguards ? JO_NONE : jail_guard(plain, clause, crowd, whole, false, others != 0, place, flags)
		if (!kind && warden && !toguards)
		{
			kind = jail_guard(plain, clause, crowd, whole, true, others != 0, place, flags)
			if (!kind)
				kind = jail_order(plain, clause, crowd, whole, place, flags)
		}
		// (a prisoners' word from a guard who isn't the warden: not his to give)
		if (!warden && jw(clause, ",prisoners,inmates,"))
			kind = jw(plain, ",watch,guard,cover,") ? kind : JO_NONE
		if (!kind)
		{
			pending |= bits
			continue
		}
		pending = 0
		if ((flags & JF_SIMON) && (kind < JO_CROUCH || kind > JO_DROP))
			flags &= ~JF_SIMON
		// (a call for a part of them in a game's for all)
		g_JO[n] = kind
		g_JPlace[n] = place
		g_JFlags[n] = flags | (arm ? JF_ARM : 0) | (n ? JF_WITH : 0)
		g_JWho[n] = kind >= JG_COVER ? who : others
		g_JNot[n] = not
		n++
	}
	// ("line up, you two", "come here, bob": who it was for)
	if (pending && n && !g_JWho[n - 1])
		g_JWho[n - 1] = pending
	// (names once for the line: "bob, come here and crouch")
	for (new k = 1; k < n; k++)
		if (!g_JWho[k] && g_JWho[k - 1] && !not)
			g_JWho[k] = g_JWho[k - 1]
	if (arm && n > 1)
		n = 1
	return n
}

// The side all of these are on (bits), 0 both
jail_side(bits)
{
	new t
	for (new i = 1; i <= MaxClients; i++)
		if (bits & (1 << (i & 31)))
		{
			if (t && get_user_team(i) != t)
				return 0
			t = get_user_team(i)
		}
	return t
}

// What someone asks the warden (JW_), and which game
jail_asked(id, const said[], &game)
{
	new c[128]
	copy(c, charsmax(c), said)
	for (new i = 0; c[i]; i++)
		if (c[i] == ',' || c[i] == '.' || c[i] == '!' || c[i] == '?')
			c[i] = ' '
	while (replace_string(c, charsmax(c), "  ", " ")) {}
	trim(c)
	game = 0
	static const AGAIN[][] = { "repeat", "repeat that", "again", "say again", "say that again", "say it again", "what", "huh", "come again", "what did you say", "what was that", "pardon", "repeat please", "please repeat", "can you repeat", "can you repeat that",
		"repeat the order", "repeat order", "repeat the orders", "what did you just say", "could you repeat that", "can you say that again", "i didnt hear you", "didnt hear you", "i didnt hear" }
	for (new i = 0; i < sizeof AGAIN; i++)
		if (equal(c, AGAIN[i]))
			return JW_REPEAT
	static const ORDER[][] = { "what do we do", "what do i do", "what should we do", "what should i do", "what are we doing", "whats the order", "what is the order", "what are the orders", "whats our order", "what order", "orders", "any orders", "what now", "what next",
		"whats next", "now what", "where do we go", "where are we going", "where to", "where do i go", "where should we go", "what do you want", "what are we supposed", "whats the plan", "what game", "what to do", "what are we playing", "whats going on", "whats happening",
		"give us an order", "give us orders", "do we have orders" }
	for (new i = 0; i < sizeof ORDER; i++)
		if (word_in(c, ORDER[i]))
			return JW_ORDER
	if (jw(c, ",rebel,rebels,kos,rebelling,") && (jw(c, ",how,any,who,whos,many,") || count_words(c) <= 2))
		return JW_REBELS
	if (word_in(c, "how many") && (jw(c, ",left,prisoners,alive,inmates,remaining,") || word_in(c, "of us")))
		return JW_LEFT
	if (word_in(c, "last request") || word_in(c, "lr"))
		return JW_LR
	new bool:about = js(c, "what") || js(c, "whats") || js(c, "why") || js(c, "how") || js(c, "who") || js(c, "do you like") || js(c, "i ")
	if (word_in(c, "freeday") && !js(c, "why") && !js(c, "what"))
		return JW_FREEDAY
	if (jw(c, ",open,unlock,") && jw(c, ",cells,cell,door,doors,up,gate,gates,it,") || word_in(c, "let us out") || word_in(c, "let me out") || word_in(c, "let them out"))
		return JW_OPEN
	if (!about && jw(c, ",stop,end,cancel,") && (count_words(c) <= 2 || jw(c, ",game,this,fight,fighting,")))
		return JW_STOP
	if (!about)
	{
		// (gm_jail's numbers for the games)
		if (word_in(c, "simon says") || word_in(c, "simon"))
			game = 8
		else if (word_in(c, "race"))
			game = 6
		else if (jw(c, ",box,boxing,") || word_in(c, "let us fight") || word_in(c, "fight each other"))
			game = 7
		else if (word_in(c, "hideseek"))
			game = 11
		else if (word_in(c, "rlgl"))
			game = 9
		else if (jw(c, ",react,reaction,"))
			game = 10
		if (game)
			return JW_GAME
	}
	if (jw(c, ",gun,guns,weapon,weapons,deagle,ak,m4,awp,") && jw(c, ",give,have,get,gimme,drop,want,need,"))
		return JW_GUN
	if (word_in(c, "dont shoot") || word_in(c, "dont kill") || jw(c, ",surrender,mercy,pardon,spare,innocent,") || word_in(c, "not a rebel") || word_in(c, "not rebelling"))
		return JW_MERCY
	// an order to him: theirs isn't to give
	new place, flags, plain[128], list[3], args[3], places[3][32], targets[3][4], nt[3]
	if (!jail_chatter(c))
	{
		jail_plain(c, plain, charsmax(plain))
		if (jail_order(plain, c, false, true, place, flags))
			return JW_COMMAND
		if (parse_intents(id, c, list, args, places, targets, nt) && list[0] >= I_DROP && list[0] != I_ROAST && list[0] != I_PRAISE)
			return JW_COMMAND
	}
	return JW_NONE
}

// The bot warden's answer
jail_answer(w, id, what, game)
{
	static const OID[][] = { "none", "cells", "freeday", "stay", "follow", "goto", "race", "box", "simon", "redlight", "react", "hide", "lineup" }
	new sec[24], got
	if (callfunc_begin("jb_ask", "gm_jail.amxx") == 1)
	{
		callfunc_push_int(id)
		callfunc_push_int(what)
		callfunc_push_int(game)
		got = callfunc_end()
	}
	static const GOT[][] = { "no", "yes", "is", "later" }
	new bool:guard = get_user_team(id) == 2
	switch (what)
	{
		case JW_ORDER, JW_REPEAT: formatex(sec, charsmax(sec), "jbw_o_%s", jail_state(JS_DUEL) ? "duel" : OID[clamp(jail_state(JS_ORDER), 0, sizeof OID - 1)])
		case JW_REBELS, JW_LEFT:
		{
			new n = jail_state(what == JW_REBELS ? JS_REBELS : JS_LEFT)
			formatex(g_CtxSite, charsmax(g_CtxSite), "%d", n)
			copy(sec, charsmax(sec), what == JW_LEFT ? "jbw_left" : (n ? "jbw_rebels" : "jbw_norebels"))
		}
		case JW_LR: formatex(sec, charsmax(sec), "jbw_lr_%s", got ? "yes" : "no")
		case JW_FREEDAY: formatex(sec, charsmax(sec), "jbw_fd_%s", GOT[got])
		case JW_OPEN: formatex(sec, charsmax(sec), "jbw_open_%s", GOT[got])
		case JW_GAME: formatex(sec, charsmax(sec), "jbw_game_%s", GOT[got])
		case JW_STOP: formatex(sec, charsmax(sec), "jbw_stop_%s", got ? "yes" : "no")
		case JW_GUN: copy(sec, charsmax(sec), guard ? "jbw_guardask" : "jbw_gun")
		case JW_MERCY: copy(sec, charsmax(sec), "jbw_mercy")
		case JW_COMMAND: copy(sec, charsmax(sec), guard ? "jbw_guardask" : "jbw_command")
	}
	trace_bot(w)
	trace_add(g_TrSection, charsmax(g_TrSection), sec)
	answer_soon(w, sec, id, false, 0.0)
	g_CtxSite[0] = 0
	g_AskBot[id] = w
	g_AskAt[id] = get_gametime()
	glance(id, w, false)
}

// A line in Jailbreak: true when it was an order, or something the warden's answered. g_JailTo: whose it is to answer
bool:jail_line(id, const said[], bool:team, bool:typed)
{
	g_JailTo = 0
	if (!g_JailMode || !jail_state(JS_LIVE))
		return false
	new w = jail_state(JS_WARDEN), t = get_user_team(id), msg[192], body[128]
	copy(msg, charsmax(msg), said)
	jail_words(msg, 127, typed)
	new called = id == w ? 0 : jail_warden_called(msg, body, charsmax(body))
	if (t == 2 && alive_asker(id) && called != 2)
	{
		new n = jail_parse(id, said, id == w, typed), took
		for (new k = 0; k < n; k++)
		{
			if (callfunc_begin("jb_spoken", "gm_jail.amxx") != 1)
				break
			callfunc_push_int(id)
			callfunc_push_int(g_JO[k])
			callfunc_push_int(g_JPlace[k])
			callfunc_push_int(g_JFlags[k] & ~(took ? 0 : JF_WITH))
			callfunc_push_int(g_JWho[k])
			callfunc_push_int(g_JNot[k])
			callfunc_push_int(g_JSecs)
			if (callfunc_end())
			{
				took++
				trace_add(g_TrIntents, charsmax(g_TrIntents), fmt("jail%d", g_JO[k]))
			}
		}
		if (took)
		{
			trace_add(g_TrDecision, charsmax(g_TrDecision), "jail order")
			return true
		}
	}
	if (id == w || (t != 1 && t != 2))
		return false
	// (a prisoner's team chat about the warden isn't to him; to him by title or name is)
	new to = addressed(msg)
	if (!called && to && to == w && (!team || !typed))
	{
		strip_names(id, msg, body, charsmax(body))
		called = 2
	}
	if (!called)
	{
		// the others by what they are: "guards, ...", "prisoners, ..."
		if (!to && (js(msg, "guards") || js(msg, "hey guards") || js(msg, "prisoners") || js(msg, "hey prisoners")) && !(team && typed && contain(msg, t == 2 ? "guards" : "prisoners") < 0))
			g_JailTo = jail_one(id, contain(msg, "guards") >= 0 ? 2 : 1)
		return false
	}
	if (!w)
	{
		if (called == 2 && callfunc_begin("jb_none", "gm_jail.amxx") == 1)
		{
			callfunc_push_int(id)
			callfunc_end()
			trace_add(g_TrDecision, charsmax(g_TrDecision), "no warden")
			return true
		}
		return false
	}
	if (!is_user_bot(w) || !jail_state(JS_WARDENBOT) || !can_answer(w, id))
		return false
	// (only about him: as a bot named in passing)
	if (called == 1)
	{
		if (!team || !typed)
			g_JailTo = w
		return false
	}
	// (called, and what's said is nothing or small talk: him, in his own words)
	new game, what = body[0] ? jail_asked(id, body, game) : 0
	if (what)
	{
		// (he's typing something already: in a moment)
		jail_answer(w, id, what, game)
		return true
	}
	g_JailTo = w
	return false
}

// One of a side to answer: a bot near by, alive
jail_one(id, side)
{
	new best, Float:bd = 99999.0, Float:o[3], Float:p[3]
	pev(id, pev_origin, o)
	for (new b = 1; b <= MaxClients; b++)
		if (b != id && is_user_alive(b) && is_user_bot(b) && get_user_team(b) == side && can_answer(b, id))
		{
			pev(b, pev_origin, p)
			new Float:d = get_distance_f(o, p) + random_float(0.0, 200.0)
			if (d < bd)
			{
				bd = d
				best = b
			}
		}
	return best
}

// Who it is here, for the model: "the warden (orders: line up)", "a prisoner, warden ryan"
jail_role(bot, out[], len)
{
	static const OID[][] = { "none yet", "stay in the cells", "freeday", "stay put", "follow the warden", "go to the ring", "race", "boxing", "simon says", "red light green light", "last to react", "hide and seek", "line up" }
	out[0] = 0
	if (!g_JailMode || !jail_state(JS_LIVE))
		return
	new w = jail_state(JS_WARDEN), wn[32]
	if (w)
		model_name(w, wn, charsmax(wn))
	new o = clamp(jail_state(JS_ORDER), 0, sizeof OID - 1)
	if (w == bot)
		formatex(out, len, "the jail warden, order: %s", OID[o])
	else
		formatex(out, len, "jail %s, warden %s, order: %s", get_user_team(bot) == 2 ? "guard" : "prisoner", w ? wn : "none", OID[o])
}

// gm_botchat_jail "<line>" [guard]: how a warden's (a guard's) line is read
public cmd_jail()
{
	new m[192], a[8], out[160]
	read_argv(1, m, charsmax(m))
	read_argv(2, a, charsmax(a))
	normalize(m)
	new n = jail_parse(0, m, !a[0], false)
	for (new k = 0; k < n; k++)
		add(out, charsmax(out), fmt(" %d/%d/%d/%d/%d", g_JO[k], g_JPlace[k], g_JFlags[k], g_JWho[k], g_JNot[k]))
	server_print("[bc] jail ^"%s^"%s secs %d", m, out[0] ? out : " none", g_JSecs)
	return PLUGIN_HANDLED
}

// ---- bot friends (docs/notes/BotFriends.md) --------------------------------------------
// Friends (gm_people: botfriends.ini) are friends of "you" (gm_friends_you, else the listen server's
// host). They say hi to you by name, say more to you and answer you more (inside the director's
// caps), banter with you and with each other, stick up for you when someone trash-talks you, and
// on some rounds one on your side sticks with you and trades you ("trade me"). Lines:
// botchat-friends.ini. A friend made after a real player is personality only, like any line here.

new g_FrHiUser[33]                  // the friend that said hi to you in this slot (its userid)

bool:friends_ok()
{
	return g_PeopleLib && !g_NoFriends
}

you_id()
{
	return friends_ok() ? people_you() : 0
}

bool:friend_bot(id)
{
	return friends_ok() && id >= 1 && id <= MaxClients && is_user_connected(id) && is_user_bot(id) && people_is_friend(id) == 1
}

// A friend of yours, and the other one is you
bool:friend_to_you(bot, other)
{
	return other >= 1 && other != bot && friend_bot(bot) && other == you_id()
}

// You, with friends in the game
bool:friends_here_for(id)
{
	return friends_ok() && id == you_id() && people_friends_you() > 0
}

// The friends in the game (not you, not afk)
friends_list(list[32], skip = 0)
{
	new n
	for (new i = 1; i <= MaxClients; i++)
		if (i != skip && friend_bot(i) && i != you_id() && !bot_afk(i))
			list[n++] = i
	return n
}

// Someone joined: a bot that remembers a moment with them may bring it up ([memory_hi]); true when one tries
bool:memory_hi(id, Float:odds)
{
	if (g_MemHiMap >= 3 || g_Career || random_float(0.0, 1.0) > odds)
		return false
	new b = memory_bot_for(id)
	if (!b || people_moment_pick(b, id, "") != 1)
		return false
	g_MemHiMap++
	want(b, "memory_hi", id, 1.2, -1.0, 1)
	return true
}

// A friend just joined: hi to you, by name, if you're here
public task_friend_hi(tid)
{
	new bot = tid - TASK_FRIEND_HI, you = you_id()
	if (!you || bot == you || !friend_bot(bot) || g_FrHiUser[bot] == get_user_userid(bot))
		return
	// (once for this bot while it's here)
	g_FrHiUser[bot] = get_user_userid(bot)
	want(bot, "friend_hi", you, 1.5, -1.0, 1)
}

// You joined: the friends here say hi (one surely tries, a second now and then); true when one does
bool:friend_welcome(id)
{
	if (!friends_ok() || id != you_id())
		return false
	new list[32], n = friends_list(list)
	if (!n)
		return false
	new k = random(n)
	// (a friend who remembers a moment with you: half the time it brings that up instead)
	if (moments_ok() && people_moments(list[k], id) > 0 && people_match(list[k], id, "mdays", ">=", "1") == 1 && random_num(0, 1)
		&& people_moment_pick(list[k], id, "") == 1)
		want(list[k], "memory_hi", id, 1.5, -1.0, 1)
	else
		want(list[k], "friend_welcome", id, 1.5, -1.0, 1)
	if (n > 1 && random_num(0, 1))
	{
		list[k] = list[--n]
		want(list[random(n)], "friend_hi", id, 0.8, random_float(4.0, 7.0), 1)
	}
	return true
}

// Trash talk at you: a friend (not the one who said it) has your back, now and then
friend_defend(speaker, other, const section[])
{
	if (!friends_ok() || other != you_id() || !toxic_section(section) || friend_bot(speaker) || random_float(0.0, 1.0) > 0.6)
		return
	new list[32], n = friends_list(list, speaker)
	if (!n)
		return
	// (a teammate of yours first)
	new pick = list[random(n)]
	for (new k = 0; k < n; k++)
		if (get_user_team(list[k]) == get_user_team(other) && random_num(0, 1))
			pick = list[k]
	want(pick, "friend_defend", speaker, 0.9, random_float(1.5, 3.5))
}

// Every 20 s: a friend may say something to you, or to another friend (when people talk: the
// dead, freeze time, the round's end; the caps hold)
public task_friend_banter()
{
	new you = you_id()
	if (!you || g_Career || match_like())
		return
	new list[32], n = friends_list(list)
	if (!n)
		return
	new k = random(n), f = list[k]
	if (n > 1 && random_num(1, 3) == 1)
	{
		list[k] = list[--n]
		want(f, "friend_pals", list[random(n)], 0.25)
	}
	// (a friend that remembers a moment with you brings it up now and then)
	else if (moments_ok() && people_moments(f, you) > 0 && random_num(1, 3) == 1 && people_moment_pick(f, you, "") == 1)
		want(f, "memory_banter", you, 0.25)
	else
		want(f, "friend_banter", you, 0.25)
}

// Round start: on some rounds a friend on your side sticks with you and trades you (the brain's
// shadow, as "trade me"); never the bomb carrier, an AWPer, one already on someone's order, or one
// whose round has it somewhere else (role_busy); not in a match, deathmatch or a steered mode
friend_shadow_round()
{
	new you = you_id()
	if (!you || !g_Fork || g_Career || match_like() || dm_like() || g_SteeredMode || teams_off() || !is_user_alive(you))
		return
	new t = get_user_team(you)
	if ((t != 1 && t != 2) || random_num(1, 100) > 30)
		return
	new list[32], n = friends_list(list), c[32], nc
	for (new k = 0; k < n; k++)
	{
		new b = list[k]
		if (is_user_alive(b) && get_user_team(b) == t && !g_ReqAct[b] && !user_has_weapon(b, CSW_C4) && !user_has_weapon(b, CSW_AWP))
			c[nc++] = b
	}
	if (nc)
	{
		new b = c[random(nc)]
		set_task(random_float(1.0, 4.0), "task_friend_shadow", TASK_FRIEND_SHADOW + b)
	}
}

public task_friend_shadow(tid)
{
	new b = tid - TASK_FRIEND_SHADOW, you = you_id()
	if (!you || !is_user_alive(b) || !is_user_alive(you) || get_user_team(b) != get_user_team(you) || g_ReqAct[b]
		|| in_combat(b) || role_busy(b, you) || bot_afk(b))
		return
	g_LineSecs = 0.0
	req_set(b, you, I_TRADE, 0, "", true, false, false, 0)
	req_do(b, you, I_TRADE, 0)
	want(b, "friend_trade", you, 0.6, -1.0, 0, true)
	new name[32]
	get_user_name(b, name, charsmax(name))
	log_amx("[botchat] friend %s sticks with you this round", name)
}

// a Career night's Locker room talk: career_talk.ini, its lines, the promises it checks
#include <gm_botchat_locker>

// ---- promises in Play (memory: a promise kept or broken; BEYOND-CAREER.md section 2). A person
// types a drop promise to a bot on their team ("ill drop u an awp", "Nap ill buy for u"): to it
// by name, or "u"/"you" to the bot that was just talking to them. A gun the person drops reaching
// that bot keeps it; the round ending with both still alive and nothing dropped breaks it.
// gm_people remembers which (kinds kept / broke, the detail 1: a drop). Either of them dying first
// lets it go. Not on a Career night: the Locker room checks its own promises.
new g_PrBot[33], g_PrBotUser[33], g_PrRound[33]

// A drop promise in what someone said (lowercase): "ill drop", "i will buy", "lemme drop"...
bool:promise_drop_said(const low[])
{
	if (!word_in(low, "drop") && !word_in(low, "buy") && !word_in(low, "dropping") && !word_in(low, "buying"))
		return false
	// (the bomb isn't a promise to anyone; "dont drop" isn't one either)
	if (word_in(low, "bomb") || word_in(low, "c4") || word_in(low, "dont") || word_in(low, "don't") || word_in(low, "wont") || word_in(low, "won't") || word_in(low, "cant"))
		return false
	return word_in(low, "ill") || contain(low, "i'll") != -1 || contain(low, "i will") != -1 || word_in(low, "gonna") || word_in(low, "lemme")
		|| contain(low, "let me") != -1 || contain(low, "i got u") != -1 || contain(low, "i got you") != -1 || contain(low, "im dropping") != -1
		|| contain(low, "i'm dropping") != -1
}

promise_heard(id, const said[])
{
	if (id < 1 || id > MaxClients || !is_user_connected(id) || !mem_person(id) || g_LkOn || !moments_ok() || teams_off())
		return
	new low[128]
	copy(low, charsmax(low), said)
	strtolower(low)
	if (!promise_drop_said(low))
		return
	new to = addressed(low)
	if (!to && (word_in(low, "u") || word_in(low, "you") || word_in(low, "ya") || word_in(low, "ur")))
		to = you_bot(id, "you", true)
	if (!to || to == id || !is_user_connected(to) || !is_user_bot(to) || get_user_team(to) != get_user_team(id))
		return
	g_PrBot[id] = to
	g_PrBotUser[id] = get_user_userid(to)
	// (said after the round ended: it's for the next one)
	g_PrRound[id] = g_RoundOver ? g_RoundNo + 1 : g_RoundNo
	new a[32], b[32]
	get_user_name(id, a, charsmax(a))
	get_user_name(to, b, charsmax(b))
	log_amx("[botchat] %s promised %s a drop (round %d)", a, b, g_PrRound[id])
}

bool:promise_open(id)
{
	new b = g_PrBot[id]
	return b && is_user_connected(id) && is_user_connected(b) && get_user_userid(b) == g_PrBotUser[id]
}

promise_settle(id, bool:kept)
{
	new b = g_PrBot[id]
	g_PrBot[id] = 0
	if (!moments_ok())
		return
	people_moment_add(b, id, kept ? "kept" : "broke", 1)
	new a[32], n[32]
	get_user_name(id, a, charsmax(a))
	get_user_name(b, n, charsmax(n))
	log_amx("[botchat] %s %s the drop promised to %s", a, kept ? "kept" : "broke", n)
}

// A gun the person dropped reaching the bot they promised it to
promise_box_touch(box, toucher)
{
	if (toucher < 1 || toucher > MaxClients || !is_user_bot(toucher) || !is_user_alive(toucher))
		return
	new owner = pev(box, pev_owner)
	if (owner < 1 || owner > MaxClients || owner == toucher || g_PrBot[owner] != toucher || !promise_open(owner))
		return
	new model[32]
	pev(box, pev_model, model, charsmax(model))
	// (the bomb isn't a gun for anyone)
	if (equal(model, "models/w_backpack.mdl"))
		return
	promise_settle(owner, true)
}

// Either one dying lets the promise go: nobody broke it
promise_death(victim)
{
	if (victim < 1 || victim > MaxClients)
		return
	g_PrBot[victim] = 0
	for (new i = 1; i <= MaxClients; i++)
		if (g_PrBot[i] == victim)
			g_PrBot[i] = 0
}

// The round's over: both still alive and nothing dropped is a broken promise
promise_round_end()
{
	if (g_RoundOver)
		return
	for (new i = 1; i <= MaxClients; i++)
	{
		if (!g_PrBot[i] || g_PrRound[i] != g_RoundNo)
			continue
		if (promise_open(i) && is_user_alive(i) && is_user_alive(g_PrBot[i]))
			promise_settle(i, false)
		else
			g_PrBot[i] = 0
	}
}

promise_new_round()
{
	for (new i = 1; i <= MaxClients; i++)
		if (g_PrBot[i] && g_PrRound[i] < g_RoundNo)
			g_PrBot[i] = 0
}
