/*
	gm_people - who the bots are (docs/bot-people.md).

	Every bot is someone: an archetype from configs/gamemodes/people.ini ("polite swede",
	"salty vet", "awp whore"...) fixes a few of its traits, the rest are rolled (weighted,
	most people in the middle, combinations that don't go together ruled out). All of it
	comes from the bot's name, so a regular is the same person every time it shows up, and
	a new name is someone new.

	Traits: warmth, ego, temper, talk, humor, age, skill, region, role, two hobbies and a
	playstyle. Each archetype also names the old personality letter it acts as, which
	gm_botchat, gm_humanbots and gm_botfun still read (botchat_persona) while they move over.

	Natives (library "gm_people"):
	  people_match(id, other, key[], op[], value[])  1 / 0, -1 for a key it doesn't know:
	      the conditions bot chat lines use (age=kid, temper>=1, arch=awp_whore, hobby=wow)
	  people_letter(id)                the old personality letter (0 for people, not bots)
	  people_get(id, key[])            a trait's value (-1 unknown)
	  people_arch(id, out[], len)      the archetype's name
	  people_hobby(id, which, out[], len)  one of its two hobbies
	  people_note(bot, other, kind[])  something between them that changes how the bot feels
	                                   about the other one: praise, thanks, greet, joke, saved,
	                                   insult, accuse (gm_botchat calls it from what people say)
	  people_voice(name[], out[], len)  the voice a [people] line picked (voice=; Named bots' Voice)
	  people_micspam(name[])           a [people] line's mic spam (micspam=never|music|sound; Named bots' Mic spam):
	                                   0 never, 1 music, 2 sound clips, -1 by personality (gm_botvoice)
	  people_moments / people_moment_pick / people_moment / people_nickname / people_memory_text:
	      moments and nicknames, what a bot remembers of a person from other days (docs/bot-people.md,
	      "Moments and nicknames"; gm_memory 0 turns them off)

	Memory (nVault gm_people): what each bot thinks of each person and each other regular,
	kept between days. Conditions: rel (-5..5, how it feels about them), fam (days played
	together), days (since it last saw them), rival (1: a long, sour history), lkills (times it
	has killed them, ever), ldeaths (times they've killed it), lop (1: it usually has the better of
	them, -1: they usually have the better of it, 0: about even or too few to tell). Feelings
	fade back toward neutral over weeks without seeing each other.
	The lobby mood a bot was worked out in is the one the map started with: changing it
	mid-map changes how bots talk now (people_mood) but who they are only from the next map.
	Fixed people: a [people] section names someone outright: "name|archetype|trait=value ...".
	It lives in people.ini, or in data/gamemodes/people_fixed.ini, which the app writes for a
	Career match and which is read only in one (+localinfo ls_career). The archetype ("-" keeps
	the rolled one) and every trait named are theirs in every lobby and style, whatever the name
	would roll; traits not named are rolled from the name as usual. Names match without a clan
	tag, any case ("[bH]Leek" is Leek). hobby=x twice fixes both hobbies. aim= reflexes=
	aggression= teamwork= utility= (0-100) aren't traits: aim and reflexes go to gm_humanbots
	(people_get), which plays the bot by them instead of by its name; aggression and teamwork are
	what the bot brain is told (send_persona) instead of what the traits make of them; utility
	(Career's scouting rating) is how well the brain has it use grenades (ls_bot utility), else
	its skill. callxp= and chem= (0-100, Career only) are a player's calling experience and his
	chemistry with tonight's clanmates (ls_bot caller / ls_bot chem; -1 without: neutral).
	Hobbies: people.ini's [hobbies] lists them ("id|how common", 160 at most; Bot people > Hobbies),
	a third field "region=uk:12 age=kid:0" (trait=value:weight, the last that fits wins) how common
	one is for some people: then the hobbies are worked out again once who the bot is is settled
	(hobbies_for; hobby_w);
	without one, Loner-Strike's own 16. Bots keep the hobbies their names gave them before 2.0
	(hobby_from). Loner-Strike's own 16 stay known (not rolled) when a [hobbies] list leaves them
	out, so Career's written players and bot friends into one keep it. Hobbies aren't for men or
	women: whether a bot is a woman is a choice made for it (a [people] line's sex=man / sex=woman,
	else a "name|man" / "name|woman" line in people.ini's [sex]: Bot people's Man or woman), else a
	name that says so ([names]), else its name's own number against gm_women; its hobbies are
	rolled without regard to it. (A third field an older
	[hobbies] line has, "man" / "woman" / "-", is skipped.) What bots call a hobby in chat
	({hobby}) is [_hobby] in the bot chat files.
	people_played.txt (data/gamemodes, written here with last_game.ini): who each bot regular was
	when you last played with them, for the app's Bot people > Played with (write_played).
	Console: gm_people <name or #userid> shows who a bot is (", fixed" for a [people] one);
	gm_people_reload re-reads people.ini and people_fixed.ini; gm_people_selftest checks the
	hobby list.
*/

#include <amxmodx>
#include <amxmisc>
#include <nvault>
#include <hamsandwich>
#include <ls_botlang>
#include <ls_lang>
#include <ls_friends>

// gm_humanbots (optional): the aim style a bot plays with (its skill follows it); how good
native hb_bot_style(id)
native hb_bot_level(id)
// gm_botchat (optional): a line from a section, now
native botchat_say_now(id, const section[], other, bool:team)
native botchat_say(id, const section[], other, Float:chance)

// a people.ini / people_fixed.ini line, and its traits field (a Career card with every trait and long custom ones
// is over 200 characters; the app keeps a bot's line to 250)
#define PEOPLE_LINE 1024
// who a bot is as a [people] line's traits (person_traits): every trait, two hobbies of 15 letters, the
// numbers and a rating run to about 235 characters; a last_game.ini line has its name and counts besides
#define PERSON_TRAITS 320
#define LAST_LINE 448
// people_played.txt (write_played): its version, at most this many bots, none not seen for this many days
#define PLAYED_FILE    "/gamemodes/people_played.txt"
#define PLAYED_VERSION 1
#define PLAYED_MAX     400
#define PLAYED_DAYS    120
#define PLAYED_LINE    512
#define PLUGIN  "People"
#define VERSION "1.0"
#define AUTHOR  "gamemodes"

enum
{
	T_WARMTH, T_EGO, T_TEMPER, T_TALK, T_HUMOR, T_AGE, T_SKILL, T_ROLE, T_REGION, T_STYLE,
	T_COUNT
}
new const TRAIT_NAME[T_COUNT][] = { "warmth", "ego", "temper", "talk", "humor", "age", "skill", "role", "region", "style" }
// the values' names, space separated, in order
new const TRAIT_VALUES[T_COUNT][] = {
	"cold neutral warm",
	"humble normal showoff",
	"chill normal tilty",
	"silent quiet normal chatty spammer",
	"none dry goofy troll",
	"kid teen adult old",
	"newbie average good pro",
	"regular drifter admin clan afk",
	"us uk de se pl ru br fr nl es au fi dk lv tr ua cn ro bg rs hr cz sk hu lt it pt kz az uz vn id mn gr ee by ph my tw jp kr th",
	"rusher roamer lurker careful camper awper knifer nader ninja objective weirdgun"
}
// Hobbies: people.ini's [hobbies] ("id|how common"), read at each map; without the
// section (an older people.ini), Loner-Strike's own 16 below, as before 2.0. A bot's two hobbies
// come from its name: the same draws as before (BUILTIN_HOBBIES' places), so with these 16 every bot
// is into what it always was; a host's own hobbies and how common each is change who's into what as
// little as they can (hobby_from)
new const BUILTIN_HOBBIES[] = "wc3 wow halo school work cars music lan cz source awp sleep food girlfriend footy metal"
#define BUILTIN_COUNT 16
#define MAX_HOBBIES  160
#define HOBBY_LEN    16          // an id: 15 letters, digits or _ at most
#define HOBBY_WEIGHT 10          // how common each of the built-in ones is
#define HOBBY_MAX_WEIGHT 100
// (the list, then any of the built-in 16 it left out, known at "how common" 0: never rolled, but a
// Career player or bot friend written into one keeps it)
#define HOBBY_SLOTS (MAX_HOBBIES + BUILTIN_COUNT)
new g_HobbyName[HOBBY_SLOTS][HOBBY_LEN], g_HobbyWeight[HOBBY_SLOTS], g_HobbyCount
new g_HobbyListed                    // how many of them the list has (the rest: built-in ones it left out)
new g_HobbyBuiltin[HOBBY_SLOTS]      // its place among the built-in 16 (-1: one of the host's own)
new g_HobbyOf[BUILTIN_COUNT]         // each built-in one's place in the list (-1: taken out)
new g_HobbyBase                      // the usual "how common" (most of the built-in ones have it)
new g_HobbyIdHash[HOBBY_SLOTS]       // each one's id as a number (its extra draw's tickets, hobby_ticket)
#define HOBBY_KEEP_ID 1262830928     // the tickets for keeping the bot's own hobby ("KEEP")
// A hobby's own weights for some people ([hobbies] "id|how common|region=uk:12 age=kid:0": a third field
// with trait=value:weight words; the last that fits a bot wins): who they are when the hobbies are worked
// out (g_HobbyCtx; -1: nobody, the plain weight)
#define HOBBY_MODS 32   // (2.0.1: footy names 28 countries)
new g_HobbyModN[HOBBY_SLOTS], g_HobbyModT[HOBBY_SLOTS][HOBBY_MODS], g_HobbyModV[HOBBY_SLOTS][HOBBY_MODS], g_HobbyModW[HOBBY_SLOTS][HOBBY_MODS]
new bool:g_HobbyAnyMods
new g_HobbyCtx[T_COUNT] = { -1, ... }
new bool:g_HobbyCustom               // the list came from a [hobbies] section
#define MAX_VALUES  48

#define MAX_ARCH      200
#define MAX_CONFLICTS 64

// archetypes: name, weight, letter, style (-1 rolled), fixed traits (-1 rolled), a fixed hobby (-1)
new g_ArchName[MAX_ARCH][32], g_ArchWeight[MAX_ARCH], g_ArchLetter[MAX_ARCH], g_ArchFixed[MAX_ARCH][T_COUNT], g_ArchHobby[MAX_ARCH]
new g_ArchCount, g_ArchTotal
// conflicts: (trait, value) and (trait, value); hobbies use trait T_COUNT
new g_ConfA[MAX_CONFLICTS], g_ConfAV[MAX_CONFLICTS], g_ConfB[MAX_CONFLICTS], g_ConfBV[MAX_CONFLICTS], g_ConfCount
// weights for rolled traits
new g_Weights[T_COUNT][MAX_VALUES], g_WeightCount[T_COUNT]
// fixed people ([people]): the bare name, its archetype's name ("" keeps the rolled one), its
// fixed traits (-1 rolled) and hobbies (-1 rolled). 512: people.ini's named bots (Bot people,
// a BotProfile.db import: up to 440), bot friends (32) and a Career night's players share them
#define MAX_FIXED 512
new g_FixName[MAX_FIXED][32], g_FixArch[MAX_FIXED][32], g_FixTrait[MAX_FIXED][T_COUNT], g_FixHobby[MAX_FIXED][2], g_FixCount
// a man or a woman, as chosen for them (sex=man / sex=woman: 0 / 1; -1: decided as for anyone)
new g_FixSex[MAX_FIXED]
// a Career player's aim and reflexes, 0-100 (-1 none): gm_humanbots plays them by these
new g_FixAim[MAX_FIXED], g_FixReflex[MAX_FIXED]
// ... and the aggression and teamwork the bot brain plays them by, 0-100 (-1: from the traits)
new g_FixAggr[MAX_FIXED], g_FixTeam[MAX_FIXED]
// ... and how well the bot brain has them use grenades, 0-100 (-1: by their skill)
new g_FixUtil[MAX_FIXED]
// ... and a Career player's calling experience (callxp=) and his chemistry with tonight's clanmates (chem=),
// 0-100 (-1: not told, so the brain plays them neutral)
new g_FixCallXp[MAX_FIXED], g_FixChem[MAX_FIXED]
// a voice from the bot voice pack, picked for them (voice=<id>, Named bots' Voice; "" none): gm_botvoice asks
// for it (people_voice) and keeps it as a card's voice
new g_FixVoice[MAX_FIXED][24]
// micspam=never|music|sound: -1 by personality (gm_botvoice: people_micspam)
new g_FixSpam[MAX_FIXED]
// the [people] entry each player's person came from (-1 none)
new g_FixOf[33] = { -1, ... }
// whether each player's person came from [people]
new bool:g_Fixed[33]

// What bot a remembers about b (a is always a bot; b a bot or a person), loaded the first
// time it's needed this map, saved when either leaves or the map ends. Feelings in tenths:
// -50..50 is rel -5..5
new g_Vault = INVALID_HANDLE
new bool:g_MemLoaded[33][33], bool:g_MemDirty[33][33]
// what was said this map has moved a bot's feelings about someone this much (capped: twenty
// "ns" in a row count no more than a few)
new g_NoteSum[33][33]
#define NOTE_CAP 8
new g_Aff[33][33], g_Fam[33][33], g_Last[33][33], g_PrevLast[33][33], g_KillsOn[33][33], g_DeathsBy[33][33]
new Float:g_JoinedAt[33]
#define FAM_AFTER 600.0                  // together this long on a day counts as a day together
// time together today, summed over the maps of the day (short deathmatch maps add up too)
new g_TogDay[33][33], g_TogSecs[33][33], Float:g_CountedTo[33][33]

// each player's person, worked out for the name it has (again when that changes)
new g_For[33][32]
new g_ForMood[33]                    // the lobby mood the person was worked out for
new g_ForWomen[33]                   // ... and the share of women (gm_women)
new bool:g_Woman[33]                 // a woman (decide_woman: the name and gm_women only)
new g_pMood, g_pWomen
// names that say who someone is (people.ini [names]: "man|dave mike" / "woman|queen mom"): the
// first word of a name, or any word of it, matched whole and without case
#define MAX_HINTS 512
new g_Hint[MAX_HINTS][12], g_HintWoman[MAX_HINTS], g_HintCount
// people.ini's [sex]: "name|man" / "name|woman", a man or a woman chosen for anyone with that name
// (Bot people > Names); the bare name, any case. A [people] line's own sex= comes first
#define MAX_SEX 512
new g_SexName[MAX_SEX][32], bool:g_SexWoman[MAX_SEX], g_SexCount
new g_MapMood = -1                   // the lobby mood people are worked out in this map
new g_Alias[33][32]                  // who they really are while called something else ("Player")
new g_Arch[33], g_Trait[33][T_COUNT], g_Hobby[33][2]

// Bot friends (botfriends.ini's [friends], and friend_events.txt not yet taken in by the app)
new g_FrName[LSF_MAX][32], g_FrInv[LSF_MAX], g_FrTeam[LSF_MAX], g_FrAlways[LSF_MAX], g_FrKind[LSF_MAX], g_FrCount
new Float:g_FrReadAt = -100.0
new g_FrCarry[33]                    // a friend's feelings about you: the change not applied yet (thirds)
new Trie:g_Gone                      // who left this game: bare name -> their last_game.ini line
// people_played.txt (write_played): who left this game, as they were ("when|archetype|traits"); each one's
// games together before this map; and what was last written for each one this map ("archetype|traits")
new Trie:g_PlayedGone, Trie:g_PlayedBase, Trie:g_PlayedWrote

// Moments and nicknames (memory step 1; the code is under "moments and nicknames" below)
#define MOM_MAX 3
enum { MK_NONE = 0, MK_CLUTCH, MK_TRADE, MK_KNIFE, MK_KEPT, MK_TK, MK_KNIFED, MK_RUDE, MK_BROKE, MK_COUNT }
// (kind names as lines and files use them; good ones first: MK_TK and after are bad. kept / broke:
// a promise you made it in Play (gm_botchat: "ill drop u an awp"), kept or broken)
new const MK_NAME[MK_COUNT][] = { "", "clutch", "trade", "knife", "kept", "tk", "knifed", "rude", "broke" }
new g_MomKind[33][33][MOM_MAX], g_MomFirst[33][33][MOM_MAX], g_MomLast[33][33][MOM_MAX], g_MomStr[33][33][MOM_MAX], g_MomDetail[33][33][MOM_MAX]
new g_MomMap[33][33][MOM_MAX][24]
new g_Nick[33][33][24], g_NickKind[33][33], g_NickTime[33][33]
new bool:g_MomLoaded[33][33], bool:g_MomDirty[33][33]
new g_MomPick[33][33]                // the moment a line about to be said is about (-1: the strongest)
new g_MomAdded[33][33]               // kinds added this map (bits): once a map each
new g_MomSaid[33], g_MomSaidMap      // "again" lines this map: once a bot, a few in all
new g_pMemory
new g_ClearAll                       // memory_forget.txt "all": everything from before then is gone
// clutches: each team's last one standing this round (a person) and how many they faced
new g_ClutchWho[3], g_ClutchVs[3]
// trades: who last killed each player, and when
new g_KilledBy[33], Float:g_KilledAt[33]

public plugin_init()
{
	register_plugin(PLUGIN, VERSION, AUTHOR)
	register_srvcmd("gm_people", "cmd_people")
	register_srvcmd("gm_people_reload", "cmd_reload")
	// (testing: the hobby list read from people.ini, Loner-Strike's own without one, and who's into what)
	register_srvcmd("gm_people_selftest", "cmd_selftest")
	// bot friends: who "you" are (a bench server stands a bot in; empty: the listen server's host)
	register_cvar("gm_friends_you", "")
	ls_register_dictionaries()
	register_clcmd("say", "cmd_say")
	register_clcmd("say_team", "cmd_say")
	register_clcmd("friend", "cmd_friend")
	register_logevent("ev_round_end", 2, "1=Round_End")
	register_srvcmd("gm_friend", "cmd_friend_srv")
	g_Gone = TrieCreate()
	g_PlayedGone = TrieCreate()
	g_PlayedBase = TrieCreate()
	g_PlayedWrote = TrieCreate()
	// the lobby mood (the app's Lobby mood): 0 friendly, 1 normal, 2 toxic
	g_pMood = register_cvar("gm_mood", "1")
	// men and women: the share of bots who are women, in percent (the app's Bots page slider)
	g_pWomen = register_cvar("gm_women", "10")
	register_event("DeathMsg", "ev_death", "a")
	// each life: the bot brain told who this bot is (how it plays: see send_persona)
	RegisterHamPlayer(Ham_Spawn, "fw_spawn_post", 1)
	set_task(2.0, "task_style_watch", 0x5170, _, _, "b")
	g_Vault = nvault_open("gm_people")
	load_people()
	// moments and nicknames (memory step 1): on by default, public servers too (the user's pick)
	g_pMemory = register_cvar("gm_memory", "1")
	// (test bench: a bot standing in for a person, and moments made by hand)
	register_cvar("gm_memory_bench", "")
	register_srvcmd("gm_memory_add", "cmd_memory_add")
	register_srvcmd("gm_memory_show", "cmd_memory_show")
	// (the app: memory_forget.txt was just written, forget now instead of at the next map)
	register_srvcmd("gm_memory_forget", "cmd_memory_forget")
	register_event("HLTV", "ev_round_start_mom", "a", "1=0", "2=0")
	register_event("SendAudio", "ev_win_t", "a", "2&%!MRAD_terwin")
	register_event("SendAudio", "ev_win_ct", "a", "2&%!MRAD_ctwin")
	if (g_Vault != INVALID_HANDLE)
	{
		new val[16], ts
		if (nvault_lookup(g_Vault, "#mclr", val, charsmax(val), ts))
			g_ClearAll = str_to_num(val)
	}
	// (what the app asked to forget, and memories.txt without it)
	write_memories()
}

public plugin_end()
{
	// who was in this game, for the app (the last word on it: the map's end)
	write_last_game()
	write_played(true)
	write_memories()
	for (new a = 1; a <= MaxClients; a++)
		save_all(a)
	if (g_Vault != INVALID_HANDLE)
	{
		// (people and bots not seen for about four months are forgotten)
		nvault_prune(g_Vault, 0, get_systime() - 120 * 86400)
		nvault_close(g_Vault)
	}
}

public client_putinserver(id)
{
	g_JoinedAt[id] = get_gametime()
	for (new j = 1; j <= MaxClients; j++)
	{
		g_MemLoaded[id][j] = g_MemLoaded[j][id] = g_MemDirty[id][j] = g_MemDirty[j][id] = false
		g_NoteSum[id][j] = g_NoteSum[j][id] = 0
		g_CountedTo[id][j] = g_CountedTo[j][id] = 0.0
	}
}

// The bot style or mood changed mid-map: every bot is told who it is again at once (not only
// at its next spawn), so the brain plays them by the new style now
public task_style_watch()
{
	static last = -1
	new now = get_cvar_num("gm_botstyle") * 16 + lobby_mood()
	if (last != -1 && now != last)
	{
		for (new id = 1; id <= MaxClients; id++)
			if (is_user_connected(id) && is_user_bot(id))
				send_persona(id)
	}
	last = now
}

public fw_spawn_post(id)
{
	if (is_user_alive(id) && is_user_bot(id))
		send_persona(id)
}

// Loner-Strike's bot brain (ls_bot, from its game DLL) plays each bot by its profile's
// aggression and teamwork, which the bot style rolls without knowing who the bot is. This
// tells it the person instead, so how a bot plays matches who it is: its playstyle first,
// then its temper (a tilty one pushes), warmth and role (a warm or clan player backs the
// team up) and age (kids rush). Also passed: the playstyle itself, temper, humor and skill,
// for the habits that lean on them. Stays the same for a regular (all from the name)
send_persona(id)
{
	if (!cvar_exists("bot_ls_routes"))
		return
	// (the Original bot style is plain CZ bots: the bot brain is told it's nobody in
	// particular, in case it was someone under another style earlier on this map. So is a Tour of
	// Duty mission's: it keeps the bots it was made with, the same check as the other plugins)
	if (plain_bots())
	{
		server_cmd("ls_bot %d persona -1 -1 -1 1 1 -1", id)
		server_cmd("ls_bot %d chatter -1", id)
		server_cmd("ls_bot %d utility -1", id)
		server_cmd("ls_bot %d caller -1", id)
		server_cmd("ls_bot %d chem -1", id)
		return
	}
	if (!person(id))
		return
	new Float:aggr, Float:team, style
	aggr_team(id, aggr, team, style)
	// (and the name it really is: the brain seeds its habits from it, so a regular who shows up
	// as "Dave_" plays as Dave; quotes and semicolons can't go through server_cmd)
	new real[32]
	copy(real, charsmax(real), g_For[id])
	replace_all(real, charsmax(real), "^"", "'")
	replace_all(real, charsmax(real), ";", ":")
	for (new c = 0; real[c]; c++)
		if (real[c] > 0 && real[c] < 32)
			real[c] = ' '
	server_cmd("ls_bot %d persona %.2f %.2f %d %d %d %d ^"%s^"", id, floatclamp(aggr, 0.0, 1.0), floatclamp(team, 0.0, 1.0),
		style, g_Trait[id][T_TEMPER], g_Trait[id][T_HUMOR], g_Trait[id][T_SKILL], real)
	// how it talks on the voice chatter: talk 0-4, temper 0-2, warmth 0-2, humor 0-3, a try-hard
	// (a pro or an objective player) 0|1; an older brain ignores it
	server_cmd("ls_bot %d chatter %d %d %d %d %d", id, clamp(g_Trait[id][T_TALK], 0, 4), clamp(g_Trait[id][T_TEMPER], 0, 2),
		clamp(g_Trait[id][T_WARMTH], 0, 2), clamp(g_Trait[id][T_HUMOR], 0, 3), (g_Trait[id][T_SKILL] == 3 || g_Trait[id][T_STYLE] == 9) ? 1 : 0)
	// how well it uses grenades, 0-100: a [people] entry's utility= (Career's scouting rating);
	// -1 when it has none, so the brain goes by its skill (an older brain ignores it)
	server_cmd("ls_bot %d utility %d", id, person_utility(id))
	// a Career player's calling experience and chemistry with his clanmates tonight, 0-100: how well he reads
	// the game when he calls, and how readily he trades, covers and follows the call; -1 outside Career
	// (neutral; an older brain ignores both)
	server_cmd("ls_bot %d caller %d", id, person_callxp(id))
	server_cmd("ls_bot %d chem %d", id, person_chem(id))
}

// The bots are nobody in particular here: the Original bot style (plain CZ bots), or a Tour of Duty
// mission (a password and humans on one team: it keeps the bots it was made with)
bool:plain_bots()
{
	new pass[64], joins[8]
	get_cvar_string("sv_password", pass, charsmax(pass))
	get_cvar_string("humans_join_team", joins, charsmax(joins))
	return get_cvar_num("gm_botstyle") == 0 || (pass[0] && (equali(joins, "CT") || equali(joins, "T")))
}

// A person's grenade rating from its [people] entry, 0-100 (-1: none)
person_utility(id)
{
	new f = g_FixOf[id]
	return f >= 0 ? g_FixUtil[f] : -1
}

// A Career person's calling experience from its [people] entry, 0-100 (-1: none)
person_callxp(id)
{
	new f = g_FixOf[id]
	return f >= 0 ? g_FixCallXp[f] : -1
}

// A Career person's chemistry with tonight's clanmates from its [people] entry, 0-100 (-1: none)
person_chem(id)
{
	new f = g_FixOf[id]
	return f >= 0 ? g_FixChem[f] : -1
}

// The aggression and teamwork (0-1) the brain plays a bot by, and its playstyle (person() first)
aggr_team(id, &Float:aggr, &Float:team, &style)
{
	// rusher roamer lurker careful camper awper knifer nader ninja objective weirdgun
	static const Float:AGGR[] = { 0.9, 0.65, 0.35, 0.2, 0.15, 0.35, 0.95, 0.5, 0.4, 0.55, 0.6 }
	static const Float:TEAM[] = { 0.25, 0.2, 0.05, 0.35, 0.3, 0.3, 0.15, 0.45, 0.05, 0.75, 0.25 }
	style = clamp(g_Trait[id][T_STYLE], 0, sizeof AGGR - 1)
	aggr = AGGR[style]
	team = TEAM[style]
	aggr += 0.1 * float(g_Trait[id][T_TEMPER] - 1)
	if (g_Trait[id][T_AGE] == 0)
		aggr += 0.1
	team += 0.1 * float(g_Trait[id][T_WARMTH] - 1)
	if (g_Trait[id][T_ROLE] == 3)
		team += 0.15
	// a LAN party: friends playing together, more of a team than strangers on a pub
	if (get_cvar_num("gm_botstyle") == 9)
		team += 0.25
	// a little of each person's own on top, the same every time (from who it is: the name
	// person() went by, a renamed newcomer's real one)
	new h = name_seed(g_For[id])
	aggr += float(h % 21 - 10) / 100.0
	team += float((h / 21) % 21 - 10) / 100.0
	// a Career player's own aggression and teamwork ([people] aggression= teamwork=), as they are
	new f = g_FixOf[id]
	if (f >= 0 && g_FixAggr[f] >= 0)
		aggr = float(g_FixAggr[f]) / 100.0
	if (f >= 0 && g_FixTeam[f] >= 0)
		team = float(g_FixTeam[f]) / 100.0
}

public client_disconnected(id)
{
	// (still in this game's list for the app, as they were when they left)
	remember_gone(id)
	played_gone(id)
	g_Alias[id][0] = 0
	save_all(id)
	for (new j = 1; j <= MaxClients; j++)
	{
		g_MemLoaded[id][j] = g_MemLoaded[j][id] = false
		g_MomLoaded[id][j] = g_MomLoaded[j][id] = false
		g_MomAdded[id][j] = g_MomAdded[j][id] = 0
	}
	g_MomSaid[id] = 0
	g_KilledBy[id] = 0
	g_For[id][0] = 0
}

public plugin_natives()
{
	register_library("gm_people")
	register_native("people_match", "n_match")
	register_native("people_letter", "n_letter")
	register_native("people_get", "n_get")
	register_native("people_arch", "n_arch")
	register_native("people_hobby", "n_hobby")
	register_native("people_note", "n_note")
	register_native("people_alias", "n_alias")
	register_native("people_name", "n_name")
	register_native("people_voice", "n_voice")
	register_native("people_micspam", "n_micspam")
	register_native("people_mood", "n_mood")
	register_native("people_is_friend", "n_is_friend")
	register_native("people_friend_kind", "n_friend_kind")
	register_native("people_you", "n_you")
	register_native("people_friends_you", "n_friends_you")
	register_native("people_moments", "n_moments")
	register_native("people_moment_pick", "n_moment_pick")
	register_native("people_moment", "n_moment")
	register_native("people_nickname", "n_nickname")
	register_native("people_memory_text", "n_memory_text")
	register_native("people_moment_add", "n_moment_add")
	set_native_filter("native_filter")
}

// (an hb_ native missing at load, from an older gm_humanbots: noted, so it's never called; and
// gm_botchat's)
new bool:g_NoHbStyle, bool:g_NoHbLevel, bool:g_NoBotchat

public native_filter(const name[], index, trap)
{
	if (!trap && equal(name, "hb_bot_style"))
		g_NoHbStyle = true
	if (!trap && equal(name, "hb_bot_level"))
		g_NoHbLevel = true
	if (!trap && equal(name, "botchat_", 8))
		g_NoBotchat = true
	return (!trap && (equal(name, "hb_", 3) || equal(name, "botchat_", 8))) ? PLUGIN_HANDLED : PLUGIN_CONTINUE
}

public cmd_reload()
{
	load_people()
	server_print("[gm_people] %d fixed people", g_FixCount)
	server_print("[gm_people] %d hobbies%s", g_HobbyListed, g_HobbyCustom ? "" : " (Loner-Strike's own)")
	for (new i = 1; i <= MaxClients; i++)
		g_For[i][0] = 0
	server_print("[gm_people] %d archetypes", g_ArchCount)
	return PLUGIN_HANDLED
}

// ---- people.ini -------------------------------------------------------------------------

load_people()
{
	g_ArchCount = g_ArchTotal = g_ConfCount = g_FixCount = g_HintCount = g_SexCount = 0
	for (new t = 0; t < T_COUNT; t++)
		g_WeightCount[t] = 0
	new path[160]
	get_configsdir(path, charsmax(path))
	add(path, charsmax(path), "/gamemodes/people.ini")
	// (the hobbies first: kinds, pairs and named bots name them, wherever the section is)
	load_hobbies(path)
	if (!read_people_file(path, false))
		log_amx("[gm_people] %s is missing: bots are plain players", path)
	// your bot friends (the app's botfriends.ini): the same person in every game
	lsf_path(path, charsmax(path))
	read_people_file(path, true)
	friends_load()
	// a Career match's people, written by the app ([people] only), read only when the app started
	// the game for that match (+localinfo ls_career <match id>): a file left behind by a crash
	// changes nobody in an ordinary game
	new career[48]
	get_localinfo("ls_career", career, charsmax(career))
	if (career[0])
	{
		get_datadir(path, charsmax(path))
		add(path, charsmax(path), "/gamemodes/people_fixed.ini")
		read_people_file(path, true)
	}
}

bool:read_people_file(const path[], bool:peopleOnly)
{
	new f = fopen(path, "rt")
	if (!f)
		return false
	// (static: these lines are long, and read_fixed has one as long; neither calls itself)
	static line[PEOPLE_LINE]
	new section[16]
	while (!feof(f))
	{
		read_whole_line(f, line, charsmax(line), path)
		trim(line)
		if (!line[0] || line[0] == ';')
			continue
		// a section heading; a person whose name starts with a clan tag ("[bH]Leek|-|...", a Career
		// night's or a bot friend's) is a line of [people], not a heading: headings have no bar
		if (line[0] == '[' && contain(line, "|") == -1)
		{
			copyc(section, charsmax(section), line[1], ']')
			continue
		}
		if (equal(section, "people"))
			read_fixed(line)
		else if (peopleOnly)
			continue
		else if (equal(section, "archetypes"))
			read_archetype(line)
		else if (equal(section, "conflicts"))
			read_conflict(line)
		else if (equal(section, "weights"))
			read_weights(line)
		else if (equal(section, "names"))
			read_hints(line)
		else if (equal(section, "sex"))
			read_sex(line)
	}
	fclose(f)
	return true
}

// "name|archetype|trait=value ..." (a later line for the same name replaces it). A name can
// hold a bar ("bH|Leek": a Career clan's tag worn that way): with more than two bars, the
// archetype and the traits are the last two fields and the name is all before them
read_fixed(const line[])
{
	new name[32], arch[32]
	static fixed[PEOPLE_LINE]
	new bars = 0, pos = 0
	for (new i = 0; line[i]; i++)
		if (line[i] == '|')
			bars++
	if (bars > 2)
	{
		new keep = bars - 2, n = 0, i = 0
		for (; line[i]; i++)
		{
			if (line[i] == '|' && keep-- == 0)
				break
			if (n < charsmax(name))
				name[n++] = line[i]
		}
		name[n] = 0
		trim(name)
		pos = line[i] ? i + 1 : i
	}
	else
		pos = split_field(line, 0, name, charsmax(name))
	pos = split_field(line, pos, arch, charsmax(arch))
	split_field(line, pos, fixed, charsmax(fixed))
	new bare[32]
	bare_name(name, bare, charsmax(bare))
	if (!bare[0])
		return
	new f = fixed_index(bare)
	if (f < 0)
	{
		if (g_FixCount >= MAX_FIXED)
			return
		f = g_FixCount++
	}
	copy(g_FixName[f], charsmax(g_FixName[]), bare)
	copy(g_FixArch[f], charsmax(g_FixArch[]), equal(arch, "-") ? "" : arch)
	for (new t = 0; t < T_COUNT; t++)
		g_FixTrait[f][t] = -1
	g_FixHobby[f][0] = g_FixHobby[f][1] = -1
	g_FixAim[f] = g_FixReflex[f] = g_FixAggr[f] = g_FixTeam[f] = g_FixUtil[f] = -1
	g_FixCallXp[f] = g_FixChem[f] = -1
	g_FixSex[f] = -1
	g_FixVoice[f][0] = 0
	g_FixSpam[f] = -1
	new tok[32], p
	while (next_word(fixed, p, tok, charsmax(tok)))
	{
		// sex=man / sex=woman: chosen for them (Named bots' Man or woman; a Career player's, a bot
		// friend's), ahead of [sex], [names] and gm_women. Not a trait (an older plugin skips it)
		if (equal(tok, "sex=", 4))
		{
			g_FixSex[f] = sex_word(tok[4])
			continue
		}
		// voice=<id>: their voice for good (gm_botvoice: people_voice). Not a trait
		if (equal(tok, "voice=", 6))
		{
			copy(g_FixVoice[f], charsmax(g_FixVoice[]), tok[6])
			continue
		}
		// micspam=never|music|sound: whether they spam the mic, over who they are (gm_botvoice). Not a trait
		if (equal(tok, "micspam=", 8))
		{
			g_FixSpam[f] = equali(tok[8], "never") ? 0 : equali(tok[8], "music") ? 1 : equali(tok[8], "sound") ? 2 : -1
			continue
		}
		if (equal(tok, "aggression=", 11))
		{
			g_FixAggr[f] = clamp(str_to_num(tok[11]), 0, 100)
			continue
		}
		if (equal(tok, "teamwork=", 9))
		{
			g_FixTeam[f] = clamp(str_to_num(tok[9]), 0, 100)
			continue
		}
		// aim=NN, reflexes=NN (0-100): how gm_humanbots plays them, not a trait
		if (equal(tok, "aim=", 4))
		{
			g_FixAim[f] = clamp(str_to_num(tok[4]), 0, 100)
			continue
		}
		if (equal(tok, "reflexes=", 9))
		{
			g_FixReflex[f] = clamp(str_to_num(tok[9]), 0, 100)
			continue
		}
		// utility=NN (0-100): how well the bot brain has them use grenades (send_persona)
		if (equal(tok, "utility=", 8))
		{
			g_FixUtil[f] = clamp(str_to_num(tok[8]), 0, 100)
			continue
		}
		// callxp=NN and chem=NN (0-100): calling experience and chemistry with tonight's clanmates (send_persona)
		if (equal(tok, "callxp=", 7))
		{
			g_FixCallXp[f] = clamp(str_to_num(tok[7]), 0, 100)
			continue
		}
		if (equal(tok, "chem=", 5))
		{
			g_FixChem[f] = clamp(str_to_num(tok[5]), 0, 100)
			continue
		}
		new t, v
		if (!parse_pair(tok, t, v))
			continue
		if (t < T_COUNT)
			g_FixTrait[f][t] = v
		else if (g_FixHobby[f][0] < 0)
			g_FixHobby[f][0] = v
		else
			g_FixHobby[f][1] = v
	}
}

// The [people] entry for a bare name, any case (-1: none)
fixed_index(const bare[])
{
	for (new f = 0; f < g_FixCount; f++)
		if (equali(g_FixName[f], bare))
			return f
	return -1
}

// An archetype by its name (-1: none)
arch_index(const name[])
{
	for (new a = 0; a < g_ArchCount; a++)
		if (equali(g_ArchName[a], name))
			return a
	return -1
}

// "man" / "woman" (or m / f): 0 / 1; anything else -1
sex_word(const w[])
{
	if (equali(w, "woman") || equali(w, "f"))
		return 1
	if (equali(w, "man") || equali(w, "m"))
		return 0
	return -1
}

// [sex] "name|man" or "name|woman" (a later line for the same name replaces it; "name|-" takes it out).
// The word is after the last bar, so a name can hold one ("GG|Anna|woman")
read_sex(const line[])
{
	new name[40], word[16], bar = -1
	for (new i = 0; line[i]; i++)
		if (line[i] == '|')
			bar = i
	if (bar < 0)
		return
	copy(name, min(bar, charsmax(name)), line)
	copy(word, charsmax(word), line[bar + 1])
	trim(name)
	trim(word)
	new bare[32]
	bare_name(name, bare, charsmax(bare))
	if (!bare[0])
		return
	new s = sex_index(bare), w = sex_word(word)
	if (w < 0)
	{
		// (gone: the last one takes its place)
		if (s >= 0)
		{
			g_SexCount--
			copy(g_SexName[s], charsmax(g_SexName[]), g_SexName[g_SexCount])
			g_SexWoman[s] = g_SexWoman[g_SexCount]
		}
		return
	}
	if (s < 0)
	{
		if (g_SexCount >= MAX_SEX)
			return
		s = g_SexCount++
	}
	copy(g_SexName[s], charsmax(g_SexName[]), bare)
	g_SexWoman[s] = w == 1
}

// The [sex] line for a bare name, any case (-1: none)
sex_index(const bare[])
{
	for (new s = 0; s < g_SexCount; s++)
		if (equali(g_SexName[s], bare))
			return s
	return -1
}

// [names] "man|word word ..." or "woman|word word ...": names with one of these words are that
read_hints(const line[])
{
	new kind[8], rest[248], left[248], w[12]
	strtok(line, kind, charsmax(kind), rest, charsmax(rest), '|')
	new woman = equali(kind, "woman") ? 1 : 0
	if (!woman && !equali(kind, "man"))
		return
	while (rest[0] && g_HintCount < MAX_HINTS)
	{
		copy(left, charsmax(left), rest)
		strtok(left, w, charsmax(w), rest, charsmax(rest), ' ')
		trim(w)
		if (!w[0])
			continue
		strtolower(w)
		copy(g_Hint[g_HintCount], charsmax(g_Hint[]), w)
		g_HintWoman[g_HintCount++] = woman
	}
}

// What a name says someone is (people.ini [names]): 1 a woman, 0 a man, -1 nothing. `bare`: the name
// without a clan tag, in small letters
name_hint(const bare[])
{
	new w[32], i, n
	for (i = 0; ; i++)
	{
		new c = bare[i]
		if (c >= 'a' && c <= 'z')
		{
			if (n < charsmax(w))
				w[n++] = c
			continue
		}
		if (n)
		{
			w[n] = 0
			for (new h = 0; h < g_HintCount; h++)
				if (equal(w, g_Hint[h]))
					return g_HintWoman[h] ? 1 : 0
			n = 0
		}
		if (!c)
			break
	}
	return -1
}

// Whether this bot is a woman: what was chosen for it (its [people] entry `fix`'s sex=, else a [sex]
// line for its name), else a name that says so (people.ini [names]), else her name's own number
// against the share of women (gm_women). A choice wins over the share, even at 0 or 100. Hobbies
// have no say, and a bot's hobbies are rolled without regard to it. The number comes from the name
// alone, so a bot is the same every game, and moving the slider up only ever makes more of them
// women (never swaps who is who)
bool:decide_woman(const name[], pct, fix = -1)
{
	if (fix >= 0 && g_FixSex[fix] >= 0)
		return g_FixSex[fix] == 1
	new bare[32]
	bare_name(name, bare, charsmax(bare))
	new s = sex_index(bare)
	if (s >= 0)
		return g_SexWoman[s]
	strtolower(bare)
	new hint = name_hint(bare)
	if (hint >= 0)
		return hint == 1 && pct > 0
	return ((name_seed(bare) ^ 0x6A09E667) % 100) < pct
}

bool:is_woman(id)
{
	return g_Woman[id]
}

read_archetype(const line[])
{
	if (g_ArchCount >= MAX_ARCH)
		return
	new name[32], weight[8], letter[4], style[16], fixed[160]
	new pos = split_field(line, 0, name, charsmax(name))
	pos = split_field(line, pos, weight, charsmax(weight))
	pos = split_field(line, pos, letter, charsmax(letter))
	pos = split_field(line, pos, style, charsmax(style))
	split_field(line, pos, fixed, charsmax(fixed))
	new a = g_ArchCount
	copy(g_ArchName[a], charsmax(g_ArchName[]), name)
	g_ArchWeight[a] = max(str_to_num(weight), 0)
	g_ArchLetter[a] = letter[0]
	for (new t = 0; t < T_COUNT; t++)
		g_ArchFixed[a][t] = -1
	g_ArchHobby[a] = -1
	if (style[0] && style[0] != '-')
		g_ArchFixed[a][T_STYLE] = value_index(TRAIT_VALUES[T_STYLE], style)
	new tok[32], p
	while (next_word(fixed, p, tok, charsmax(tok)))
	{
		new t, v
		if (parse_pair(tok, t, v))
		{
			if (t == T_COUNT)
				g_ArchHobby[a] = v
			else
				g_ArchFixed[a][t] = v
		}
	}
	g_ArchTotal += g_ArchWeight[a]
	g_ArchCount++
}

read_conflict(const line[])
{
	if (g_ConfCount >= MAX_CONFLICTS)
		return
	new a[32], b[32], p
	if (!next_word(line, p, a, charsmax(a)) || !next_word(line, p, b, charsmax(b)))
		return
	new ta, va, tb, vb
	if (!parse_pair(a, ta, va) || !parse_pair(b, tb, vb))
		return
	g_ConfA[g_ConfCount] = ta
	g_ConfAV[g_ConfCount] = va
	g_ConfB[g_ConfCount] = tb
	g_ConfBV[g_ConfCount] = vb
	g_ConfCount++
}

read_weights(const line[])
{
	// (a weight per value: region has 42, a weight goes up to 1000)
	new name[16], rest[256]
	new pos = split_field(line, 0, name, charsmax(name))
	split_field(line, pos, rest, charsmax(rest))
	new t = trait_index(name)
	if (t < 0)
		return
	new tok[8], p, n
	while (n < MAX_VALUES && next_word(rest, p, tok, charsmax(tok)))
		g_Weights[t][n++] = max(str_to_num(tok), 0)
	g_WeightCount[t] = n
}

// "trait=value" (a value's name or number); trait T_COUNT is a hobby
bool:parse_pair(const tok[], &t, &v)
{
	new eq = contain(tok, "=")
	if (eq <= 0)
		return false
	new key[16], val[24]
	copy(key, min(eq, charsmax(key)), tok)
	copy(val, charsmax(val), tok[eq + 1])
	if (equal(key, "hobby"))
	{
		t = T_COUNT
		v = hobby_index(val)
		return v >= 0
	}
	t = trait_index(key)
	if (t < 0)
		return false
	v = value_index(TRAIT_VALUES[t], val)
	return v >= 0
}

trait_index(const name[])
{
	for (new t = 0; t < T_COUNT; t++)
		if (equali(TRAIT_NAME[t], name))
			return t
	return -1
}

// A value's place in a space-separated list, by name or as a number; -1 if neither
value_index(const list[], const val[])
{
	if (val[0] >= '0' && val[0] <= '9')
		return str_to_num(val)
	new tok[16], p, i
	while (next_word(list, p, tok, charsmax(tok)))
	{
		if (equali(tok, val))
			return i
		i++
	}
	return -1
}

// The field from `pos` up to the next | (returns where the next one starts)
// A line of a people file. AMX Mod X's fgets drops the rest of a line longer than the buffer itself (the next read is
// the next line), so a line that fills it is logged once a file. A Career night's and a bot friend's [people] lines
// have no length check of their own (app night.rs, botfriends.rs), and their last fields - micspam=, utility= - were
// cut at 199 characters (PL-6): the buffers are 1024 now
read_whole_line(f, line[], len, const path[])
{
	fgets(f, line, len)
	new n = strlen(line)
	if (n < len || line[n - 1] == '^n')
		return
	static warned[160]
	if (!equal(warned, path))
	{
		copy(warned, charsmax(warned), path)
		log_amx("gm_people: a line in %s is longer than %d characters; the rest of it is left out", path, len)
	}
}

split_field(const src[], pos, out[], len)
{
	new n
	while (src[pos] && src[pos] != '|')
	{
		if (n < len)
			out[n++] = src[pos]
		pos++
	}
	out[n] = 0
	trim(out)
	return src[pos] ? pos + 1 : pos
}

bool:next_word(const src[], &pos, out[], len)
{
	while (src[pos] == ' ' || src[pos] == '^t')
		pos++
	if (!src[pos])
		return false
	new n
	while (src[pos] && src[pos] != ' ' && src[pos] != '^t')
	{
		if (n < len)
			out[n++] = src[pos]
		pos++
	}
	out[n] = 0
	return true
}

// ---- hobbies ------------------------------------------------------------------------------

// people.ini's [hobbies] (Loner-Strike's own 16 without one, or with fewer than two a bot can be into)
load_hobbies(const path[])
{
	g_HobbyCount = 0
	g_HobbyCustom = false
	g_HobbyAnyMods = false
	new f = fopen(path, "rt")
	if (f)
	{
		static line[PEOPLE_LINE]
		new section[16], bool:in
		while (!feof(f))
		{
			read_whole_line(f, line, charsmax(line), path)
			trim(line)
			if (!line[0] || line[0] == ';')
				continue
			// (a heading has no bar: "[bH]Leek|-|..." is a person)
			if (line[0] == '[' && contain(line, "|") == -1)
			{
				copyc(section, charsmax(section), line[1], ']')
				in = bool:equali(section, "hobbies")
				if (in)
					g_HobbyCustom = true
				continue
			}
			if (in)
				read_hobby(line)
		}
		fclose(f)
	}
	new rollable
	for (new i = 0; i < g_HobbyCount; i++)
		if (g_HobbyWeight[i] > 0)
			rollable++
	if (g_HobbyCustom && rollable < 2)
		log_amx("[gm_people] people.ini [hobbies]: %d a bot can be into (it has two): Loner-Strike's own are used", rollable)
	if (!g_HobbyCustom || rollable < 2)
	{
		builtin_hobbies()
		g_HobbyAnyMods = false
	}
	g_HobbyListed = g_HobbyCount
	keep_builtin_ids()
	hobby_tables()
}

// The built-in 16 a list left out, after it at "how common" 0: never
// rolled, but a [people] line, a Career player or a bot friend written into one still has it, and
// chat lines about it still find it. (A list can't take them away from people written into them:
// Bot people's Hobbies only takes one out of the rolls.)
keep_builtin_ids()
{
	new tok[HOBBY_LEN], p
	while (next_word(BUILTIN_HOBBIES, p, tok, charsmax(tok)))
	{
		new bool:have = false
		for (new i = 0; i < g_HobbyCount && !have; i++)
			if (equal(g_HobbyName[i], tok))
				have = true
		if (!have && g_HobbyCount < HOBBY_SLOTS)
		{
			new h = g_HobbyCount++
			copy(g_HobbyName[h], charsmax(g_HobbyName[]), tok)
			g_HobbyWeight[h] = 0
			g_HobbyModN[h] = 0
		}
	}
}

builtin_hobbies()
{
	g_HobbyCount = 0
	g_HobbyCustom = false
	new tok[HOBBY_LEN], p
	while (next_word(BUILTIN_HOBBIES, p, tok, charsmax(tok)))
	{
		copy(g_HobbyName[g_HobbyCount], charsmax(g_HobbyName[]), tok)
		g_HobbyWeight[g_HobbyCount] = HOBBY_WEIGHT
		g_HobbyModN[g_HobbyCount] = 0
		g_HobbyCount++
	}
}

// "id|how common": an id of letters, digits and _ (a later line for the same id is skipped), how
// common 0-100 (0: only a kind or a named bot is into it; empty: 10). Anything after (an older
// file's "|man", "|woman" or "|-": who was into it) is skipped: hobbies are anyone's
read_hobby(const line[])
{
	if (g_HobbyCount >= MAX_HOBBIES)
		return
	new id[32], weight[8], mods[512]
	new pos = split_field(line, 0, id, charsmax(id))
	pos = split_field(line, pos, weight, charsmax(weight))
	split_field(line, pos, mods, charsmax(mods))
	strtolower(id)
	new n = strlen(id)
	if (!n || n >= HOBBY_LEN)
	{
		log_amx("[gm_people] [hobbies] %s: an id is 1 to %d letters, digits or _", id, HOBBY_LEN - 1)
		return
	}
	for (new i = 0; i < n; i++)
	{
		if (!isalnum(id[i]) && id[i] != '_')
		{
			log_amx("[gm_people] [hobbies] %s: an id is letters, digits or _ only", id)
			return
		}
	}
	if (isdigit(id[0]))
	{
		log_amx("[gm_people] [hobbies] %s: an id starts with a letter", id)
		return
	}
	for (new i = 0; i < g_HobbyCount; i++)
		if (equal(g_HobbyName[i], id))
			return
	new h = g_HobbyCount++
	copy(g_HobbyName[h], charsmax(g_HobbyName[]), id)
	g_HobbyWeight[h] = weight[0] ? clamp(str_to_num(weight), 0, HOBBY_MAX_WEIGHT) : HOBBY_WEIGHT
	// (its own weights for some people: "region=uk:12 age=kid:0"; an older file's "man" / "woman" / "-" has no =)
	g_HobbyModN[h] = 0
	new tok[40], p
	while (contain(mods, "=") > 0 && next_word(mods, p, tok, charsmax(tok)))
	{
		new colon = contain(tok, ":"), t, v
		if (colon <= 0 || g_HobbyModN[h] >= HOBBY_MODS)
			continue
		tok[colon] = 0
		if (!parse_pair(tok, t, v) || t >= T_COUNT)
		{
			log_amx("[gm_people] [hobbies] %s: %s isn't a trait=value (skipped)", id, tok)
			continue
		}
		new k = g_HobbyModN[h]++
		g_HobbyModT[h][k] = t
		g_HobbyModV[h][k] = v
		g_HobbyModW[h][k] = clamp(str_to_num(tok[colon + 1]), 0, HOBBY_MAX_WEIGHT)
		g_HobbyAnyMods = true
	}
}

// Which list entry each built-in one is, and the usual "how common" (the weight most of the
// built-in ones left have; a tie: the smaller)
hobby_tables()
{
	for (new b = 0; b < BUILTIN_COUNT; b++)
		g_HobbyOf[b] = -1
	for (new i = 0; i < g_HobbyCount; i++)
	{
		g_HobbyBuiltin[i] = -1
		new tok[HOBBY_LEN], p, b
		while (next_word(BUILTIN_HOBBIES, p, tok, charsmax(tok)))
		{
			if (equal(tok, g_HobbyName[i]))
			{
				g_HobbyBuiltin[i] = b
				g_HobbyOf[b] = i
				break
			}
			b++
		}
	}
	for (new i = 0; i < g_HobbyCount; i++)
		g_HobbyIdHash[i] = name_seed(g_HobbyName[i])
	g_HobbyBase = 0
	new best
	for (new i = 0; i < g_HobbyCount; i++)
	{
		new w = g_HobbyWeight[i]
		if (g_HobbyBuiltin[i] < 0 || w <= 0)
			continue
		new n
		for (new j = 0; j < g_HobbyCount; j++)
			if (g_HobbyBuiltin[j] >= 0 && g_HobbyWeight[j] == w)
				n++
		if (n > best || (n == best && w < g_HobbyBase))
		{
			best = n
			g_HobbyBase = w
		}
	}
}

// A hobby's place in the list by its id (any case) or as a number; -1 if neither
hobby_index(const val[])
{
	if (isdigit(val[0]))
	{
		new v = str_to_num(val)
		return v < g_HobbyCount ? v : -1
	}
	for (new i = 0; i < g_HobbyCount; i++)
		if (equali(g_HobbyName[i], val))
			return i
	return -1
}

hobby_name(h, out[], len)
{
	if (h >= 0 && h < g_HobbyCount)
		copy(out, len, g_HobbyName[h])
	else
		formatex(out, len, "%d", h)
}

// 16 bits from the name, for one purpose (salt): two steps of its own random sequence
hobby_hash(seed, salt)
{
	new r = seed ^ salt
	next_rand(r)
	return next_rand(r) & 0xFFFF
}

// How common a hobby is for the one being worked out (g_HobbyCtx): its own weight for people like
// them (the last of its trait=value:weight that fits), else the list's
hobby_w(i)
{
	new w = g_HobbyWeight[i]
	for (new k = 0; k < g_HobbyModN[i]; k++)
		if (g_HobbyCtx[g_HobbyModT[i][k]] == g_HobbyModV[i][k])
			w = g_HobbyModW[i][k]
	return w
}

// A number for one ticket of a hobby's extra draw: from the name (seed), the draw (slot), the
// hobby's id (idh) and which of its tickets (j), 31 bits, well mixed (people.rs hobby_ticket)
hobby_mix(x)
{
	x = (x ^ (x >>> 16)) * 0x045D9F3B
	x = (x ^ (x >>> 16)) * 0x045D9F3B
	return x ^ (x >>> 16)
}

hobby_ticket(seed, slot, idh, j)
{
	new x = hobby_mix(seed ^ idh ^ ((slot + 1) * 0x27D4EB2F))
	return hobby_mix(x ^ (j * -1640531535)) & 0x7FFFFFFF   // (-1640531535: 0x9E3779B1)
}

// A hobby from one of the draws made before 2.0 (anchor: a place among the built-in 16). With
// Loner-Strike's 16, all equally common, it's that one. Otherwise, and in the right shares:
// the "extra" (the host's own hobbies, 2.0's, and how much more common than usual some are) takes
// some bots, the same ones as more is added; a built-in one less common than usual, or taken out,
// lets some of its bots go to the others. Everyone else keeps theirs. Extra or not, and which: one
// draw of tickets, each a number from the name and the hobby's id; the bot's own hobby holds as
// many as the rest of the weight, each extra one as many as its extra weight, the lowest wins (in
// the right shares, and a host's edit only moves bots to or from what it changed).
hobby_from(seed, anchor, slot)
{
	new total, extra
	for (new i = 0; i < g_HobbyCount; i++)
	{
		total += hobby_w(i)
		extra += g_HobbyBuiltin[i] < 0 ? hobby_w(i) : max(hobby_w(i) - g_HobbyBase, 0)
	}
	if (total <= 0)
		return 0
	if (extra > 0)
	{
		// (one draw of tickets: the bot's own hobby holds as many as all the rest of the weight, each extra
		// hobby as many as its extra weight; the lowest wins. In the shares the weights say, and an edit only
		// moves draws to or from the hobby it changed)
		new best = -1, low = 0x7FFFFFFF
		for (new j = 0; j < total - extra; j++)
			low = min(low, hobby_ticket(seed, slot, HOBBY_KEEP_ID, j))
		for (new i = 0; i < g_HobbyCount; i++)
		{
			new w = g_HobbyBuiltin[i] < 0 ? hobby_w(i) : max(hobby_w(i) - g_HobbyBase, 0)
			for (new j = 0; j < w; j++)
			{
				new t = hobby_ticket(seed, slot, g_HobbyIdHash[i], j)
				if (t < low)
				{
					best = i
					low = t
				}
			}
		}
		if (best >= 0)
			return best
	}
	new h = anchor >= 0 && anchor < BUILTIN_COUNT ? g_HobbyOf[anchor] : -1
	if (h >= 0 && hobby_w(h) > 0)
	{
		new keep = min(hobby_w(h), g_HobbyBase)
		if (keep >= g_HobbyBase || hobby_hash(seed, 0x0D3F4A53 + slot) * g_HobbyBase < keep * 65536)
			return h
	}
	// (its own is gone, or let go: one of the built-in ones left, by how common each is up to the usual)
	new sum
	for (new i = 0; i < g_HobbyCount; i++)
		if (g_HobbyBuiltin[i] >= 0)
			sum += min(hobby_w(i), g_HobbyBase)
	if (sum <= 0)
		return hobby_pick(hobby_hash(seed, 0x1E405B64 + slot), -1)
	new r = hobby_hash(seed, 0x2F516C75 + slot) * sum / 65536
	for (new i = 0; i < g_HobbyCount; i++)
	{
		if (g_HobbyBuiltin[i] < 0)
			continue
		new w = min(hobby_w(i), g_HobbyBase)
		if (r < w)
			return i
		r -= w
	}
	return 0
}

// One of the list by how common each is, from 16 bits (never `skip`; -1: any)
hobby_pick(h, skip)
{
	new total
	for (new i = 0; i < g_HobbyCount; i++)
		if (i != skip)
			total += hobby_w(i)
	if (total <= 0)
		return skip >= 0 ? hobby_step(skip) : 0
	new r = h * total / 65536
	for (new i = 0; i < g_HobbyCount; i++)
	{
		if (i == skip)
			continue
		if (r < hobby_w(i))
			return i
		r -= hobby_w(i)
	}
	return 0
}

// A second hobby that isn't the first (both landed on the same one)
hobby_other(seed, first)
{
	return hobby_pick(hobby_hash(seed, 0x40627D86), first)
}

// The next hobby in the list someone can be into (weight above 0); with the built-in 16 the next one
hobby_step(h)
{
	for (new k = 0; k < g_HobbyCount; k++)
	{
		h = (h + 1) % g_HobbyCount
		if (hobby_w(h) > 0)
			return h
	}
	return h
}

// ---- who someone is ---------------------------------------------------------------------

// A small random sequence of its own, from the name
next_rand(&rnd)
{
	rnd = (rnd * 1103515245 + 12345) & 0x7FFFFFFF
	return rnd >> 8
}

name_seed(const name[])
{
	new h = 2166136261
	for (new i = 0; name[i]; i++)
		h = (h ^ name[i]) * 16777619
	return h & 0x7FFFFFFF
}

// Works out (or reuses) who this player is, for the name it has now
bool:person(id)
{
	if (id < 1 || id > MaxClients || !is_user_connected(id) || !is_user_bot(id) || !g_ArchCount)
		return false
	new name[32]
	if (g_Alias[id][0])
		copy(name, charsmax(name), g_Alias[id])
	else
		get_user_name(id, name, charsmax(name))
	// (the mood the map started with: a mood changed mid-map doesn't make everyone someone
	// else halfway through; it shows in who they are from the next map)
	if (g_MapMood < 0)
		g_MapMood = lobby_mood()
	new mood = g_MapMood
	new style = get_cvar_num("gm_botstyle")
	new pct = clamp(get_pcvar_num(g_pWomen), 0, 100)
	if (equal(g_For[id], name) && g_ForMood[id] == mood * 16 + style && g_ForWomen[id] == pct)
		return true
	// a new name is a new person: what the old one remembered is saved under the old name
	// (the same name in another mood is the same person, leaning another way)
	if (g_For[id][0] && !equal(g_For[id], name))
	{
		save_all(id)
		for (new j = 1; j <= MaxClients; j++)
			g_MemLoaded[id][j] = g_MemLoaded[j][id] = false
	}
	copy(g_For[id], charsmax(g_For[]), name)
	g_ForMood[id] = mood * 16 + style
	g_ForWomen[id] = pct
	// the name without a clan tag: the same person, whatever clan they're in now
	new bare[32]
	bare_name(name, bare, charsmax(bare))
	// (a second bot with the same name, "(1)Dave", is someone else: "Dave#2", as its memory is)
	if (name[0] == '(' && isdigit(name[1]))
		format(bare, charsmax(bare), "%s#%d", bare, str_to_num(name[1]) + 1)
	new seed = name_seed(bare)
	new rnd = seed
	// someone named in [people]: their archetype in every lobby, and their traits over the rolled ones
	new fix = fixed_index(bare)
	g_Fixed[id] = fix >= 0
	g_FixOf[id] = fix
	new fixArch = fix >= 0 && g_FixArch[fix][0] ? arch_index(g_FixArch[fix]) : -1
	if (fix >= 0 && g_FixArch[fix][0] && fixArch < 0)
		log_amx("[gm_people] [people] %s: no archetype called %s (rolled instead)", g_FixName[fix], g_FixArch[fix])

	// the archetype: someone already known keeps theirs, whatever the mood or style now (a
	// change of lobby doesn't make a regular someone else); a new name rolls one as for a plain
	// pub, and it's kept from then on (a name first seen in a toxic or newbie lobby isn't
	// salty or a newbie for good); the lobby only leans it, below
	// ("#arch|": a key no pair of names can make; an older "arch|" one is read once and moved)
	new archKey[48], known[32], ts, a = -1
	formatex(archKey, charsmax(archKey), "#arch|%s", bare)
	new bool:found = g_Vault != INVALID_HANDLE && nvault_lookup(g_Vault, archKey, known, charsmax(known), ts)
	if (!found && g_Vault != INVALID_HANDLE)
	{
		new oldKey[48]
		formatex(oldKey, charsmax(oldKey), "arch|%s", bare)
		if (nvault_lookup(g_Vault, oldKey, known, charsmax(known), ts))
		{
			found = true
			nvault_remove(g_Vault, oldKey)
		}
	}
	if (found)
	{
		for (new i = 0; i < g_ArchCount; i++)
		{
			if (equal(g_ArchName[i], known))
			{
				a = i
				break
			}
		}
		if (a >= 0)
			nvault_touch(g_Vault, archKey)
	}
	if (a < 0)
		a = roll_arch(rnd, 1, 1)
	if (fixArch >= 0)
		a = fixArch
	if (g_Vault != INVALID_HANDLE && (!found || !equal(known, g_ArchName[a])))
		nvault_set(g_Vault, archKey, g_ArchName[a])
	// this lobby's lean: one that doesn't fit the mood (now and then), or a good or pro player
	// by definition in a Newbie lobby, is someone else here, the same someone every time in
	// this kind of lobby (from the name), and back to themselves in a plain one
	if (fixArch < 0 && ((mood != 1 && !mood_fits(a, mood)) || (style == 4 && g_ArchFixed[a][T_SKILL] >= 2)))
	{
		new lean = seed ^ (0x51ED27 + mood * 131 + (style == 4 ? 7 : 0))
		if ((style == 4 && g_ArchFixed[a][T_SKILL] >= 2) || next_rand(lean) % 100 < (mood == 0 ? 60 : 50))
			a = roll_arch(lean, mood, style)
	}
	g_Arch[id] = a

	// the rest from a stream of its own: the same hobbies, age and the rest whichever archetype
	// it turned out to be
	rnd = seed ^ 0x2545F491

	// the traits: fixed by the archetype, else rolled; conflicts rolled again
	for (new t = 0; t < T_COUNT; t++)
		g_Trait[id][t] = g_ArchFixed[a][t] >= 0 ? g_ArchFixed[a][t] : roll(t, rnd)
	// hobbies: the draws are the ones made before 2.0, in the built-in 16's places (whatever the
	// list, so the rest of who someone is stays the same), then turned into the list's hobbies
	new archHobby = g_ArchHobby[a]
	new old0 = archHobby >= 0 ? g_HobbyBuiltin[archHobby] : next_rand(rnd) % BUILTIN_COUNT
	new old1 = next_rand(rnd) % BUILTIN_COUNT
	if (old1 == old0)
		old1 = (old1 + 1 + next_rand(rnd) % (BUILTIN_COUNT - 1)) % BUILTIN_COUNT
	g_Hobby[id][0] = archHobby >= 0 ? archHobby : hobby_from(seed, old0, 0)
	g_Hobby[id][1] = hobby_from(seed, old1, 1)
	if (g_Hobby[id][1] == g_Hobby[id][0])
		g_Hobby[id][1] = hobby_other(seed, g_Hobby[id][0])
	person_rest(id, a, rnd, mood, style, name, bare, seed)
	// a man or a woman: as chosen for them, else the name and gm_women (the hobbies have no say, nor
	// the other way round)
	g_Woman[id] = decide_woman(name, pct, fix)
	if (fix >= 0)
		for (new t = 0; t < T_COUNT; t++)
			if (g_FixTrait[fix][t] >= 0)
				g_Trait[id][t] = g_FixTrait[fix][t]
	// hobbies with their own weights for some people (region=uk:12): the same draws again, now that
	// who they are is settled (where they're from, how old), and a pair that never goes together moves a hobby
	if (g_HobbyAnyMods)
		hobbies_for(id, a, seed, old0, old1)
	if (fix >= 0)
	{
		for (new h = 0; h < 2; h++)
			if (g_FixHobby[fix][h] >= 0)
				g_Hobby[id][h] = g_FixHobby[fix][h]
		if (g_Hobby[id][0] == g_Hobby[id][1] && g_FixHobby[fix][1] < 0)
			g_Hobby[id][1] = hobby_step(g_Hobby[id][1])
	}
	return true
}

// The hobbies again for who someone turned out to be (hobby_w: its trait=value:weight words)
hobbies_for(id, a, seed, old0, old1)
{
	for (new t = 0; t < T_COUNT; t++)
		g_HobbyCtx[t] = g_Trait[id][t]
	new archHobby = g_ArchHobby[a]
	g_Hobby[id][0] = archHobby >= 0 ? archHobby : hobby_from(seed, old0, 0)
	g_Hobby[id][1] = hobby_from(seed, old1, 1)
	if (g_Hobby[id][1] == g_Hobby[id][0])
		g_Hobby[id][1] = hobby_other(seed, g_Hobby[id][0])
	// (a hobby that never goes with one of their traits: the next one, the kind's own hobby kept)
	for (new tries = 0; tries < 12; tries++)
	{
		new c = conflict(id)
		if (c < 0 || (g_ConfA[c] != T_COUNT && g_ConfB[c] != T_COUNT))
			break
		new hv = g_ConfA[c] == T_COUNT ? g_ConfAV[c] : g_ConfBV[c]
		new h = g_Hobby[id][0] == hv && archHobby < 0 ? 0 : 1
		g_Hobby[id][h] = hobby_step(g_Hobby[id][h])
		if (g_Hobby[id][h] == g_Hobby[id][1 - h])
			g_Hobby[id][h] = hobby_step(g_Hobby[id][h])
	}
	for (new t = 0; t < T_COUNT; t++)
		g_HobbyCtx[t] = -1
}

// A new name's archetype: weighted, leaning to the lobby's mood (one that doesn't fit is often
// rolled again) and away from a good or pro player by definition in a Newbie lobby
roll_arch(&rnd, mood, style)
{
	new r = next_rand(rnd) % max(g_ArchTotal, 1), a
	for (a = 0; a < g_ArchCount - 1; a++)
	{
		if (r < g_ArchWeight[a])
			break
		r -= g_ArchWeight[a]
	}
	// a lobby with a mood: an archetype that doesn't fit it is often rolled again (once, from
	// the name too, so a regular is the same person in the same mood)
	if (mood != 1 && !mood_fits(a, mood) && next_rand(rnd) % 100 < (mood == 0 ? 60 : 50))
	{
		r = next_rand(rnd) % max(g_ArchTotal, 1)
		for (a = 0; a < g_ArchCount - 1; a++)
		{
			if (r < g_ArchWeight[a])
				break
			r -= g_ArchWeight[a]
		}
	}
	// a Newbie lobby: an archetype that's a good or pro player by definition (a clan vet, a
	// would-be pro) is rolled again once, from the name too; it would talk like one and aim
	// like a newbie
	// (up to three times: the next roll can land on another of them)
	for (new tries = 0; tries < 3 && style == 4 && g_ArchFixed[a][T_SKILL] >= 2; tries++)
	{
		r = next_rand(rnd) % max(g_ArchTotal, 1)
		for (a = 0; a < g_ArchCount - 1; a++)
		{
			if (r < g_ArchWeight[a])
				break
			r -= g_ArchWeight[a]
		}
	}
	return a
}

// Conflicts, then the leanings (mood, style, home, clan, skill)
person_rest(id, a, &rnd, mood, style, const name[], const bare[], seed)
{
	for (new tries = 0; tries < 12; tries++)
	{
		new c = conflict(id)
		if (c < 0)
			break
		// roll again whichever side the archetype didn't fix
		new t = g_ConfB[c], other = g_ConfA[c]
		if (t == T_COUNT || g_ArchFixed[a][t] >= 0)
		{
			t = other
			if (t == T_COUNT || g_ArchFixed[a][t] >= 0)
			{
				// both fixed, or a hobby: change a hobby instead (the first too, every other
				// try, unless the archetype fixed it: it may be the one in the way)
				new h = (tries & 1) && g_ArchHobby[a] < 0 ? 0 : 1
				g_Hobby[id][h] = hobby_step(g_Hobby[id][h])
				if (g_Hobby[id][h] == g_Hobby[id][1 - h])
					g_Hobby[id][h] = hobby_step(g_Hobby[id][h])
				continue
			}
		}
		g_Trait[id][t] = roll(t, rnd)
	}
	lean_with_mood(id, a, mood, seed)
	lean_with_style(id, a, style, seed)
	lean_with_home(id, a, seed)
	lean_with_lang(id, name)
	lean_with_clan(id, a, name, bare, seed)
	align_skill(id, a, seed)
}

// In a clan is in a clan's tag: a tagged name plays for its clan (most of the time); someone
// with no tag isn't a clan player
lean_with_clan(id, a, const name[], const bare[], seed)
{
	if (g_ArchFixed[a][T_ROLE] >= 0)
		return
	// role: regular drifter admin clan afk
	// (a tag with a letter in it: "(1)" from a second bot with the same name isn't a clan)
	new bool:tagged = false
	if (!equal(name, bare))
	{
		new len = strlen(name)
		new pos = contain(name, bare)
		for (new i = 0; i < len; i++)
		{
			if (pos >= 0 && i >= pos && i < pos + strlen(bare))
				continue
			if (isalpha(name[i]))
				tagged = true
		}
	}
	if (tagged && (seed / 17) % 100 < 75)
		g_Trait[id][T_ROLE] = 3
	else if (!tagged && g_Trait[id][T_ROLE] == 3)
		g_Trait[id][T_ROLE] = 0
}

// The skill people know a bot by is the one it aims with (gm_humanbots' style for it): a
// Newbie lobby's bot isn't a "pro", a Locked in one isn't new. On a Pub server (a mix of
// levels) gm_humanbots goes by this one instead
align_skill(id, a, seed)
{
	// someone in [people] with an aim: known by that (newbie average good pro; a skill= of
	// their own still wins, it's applied after)
	if (g_FixOf[id] >= 0 && g_FixAim[g_FixOf[id]] >= 0)
	{
		new aim = g_FixAim[g_FixOf[id]]
		g_Trait[id][T_SKILL] = aim < 50 ? 0 : aim < 65 ? 1 : aim < 78 ? 2 : 3
		return
	}
	if (!LibraryExists("gm_humanbots", LibType_Library) || g_NoHbStyle)
		return
	// gm_humanbots: classic pub mm vet newbie locked hacker god (-1: none)
	new s = hb_bot_style(id)
	new rnd = seed ^ 0x1B873593
	switch (s)
	{
		case 4: g_Trait[id][T_SKILL] = 0
		case 2: g_Trait[id][T_SKILL] = next_rand(rnd) % 100 < 70 ? 2 : 1
		case 3: g_Trait[id][T_SKILL] = next_rand(rnd) % 100 < 50 ? 3 : 2
		case 5, 6, 7: g_Trait[id][T_SKILL] = 3
	}
	#pragma unused a
}

// Most people on a server are from round about where it is (gm_botping_home: us, eu, ru,
// br, au, or a country): about six in ten are local, the rest from anywhere
lean_with_home(id, a, seed)
{
	// (an archetype from somewhere in particular stays from there)
	if (g_ArchFixed[a][T_REGION] >= 0)
		return
	new home[8]
	get_cvar_string("gm_botping_home", home, charsmax(home))
	if (!home[0] || (seed / 7) % 100 >= 60)
		return
	strtolower(home)
	// "eu" and "as": one of the countries there (a server in Europe has people from all over Europe)
	static const EU[][] = { "uk", "de", "se", "pl", "fr", "nl", "es", "fi", "dk", "lv", "tr", "ro", "bg", "rs", "hr", "cz", "sk", "hu", "lt", "ee", "it", "pt", "gr" }
	static const AS[][] = { "cn", "tw", "jp", "kr", "th", "vn", "id", "ph", "my", "mn" }
	if (equal(home, "eu"))
		copy(home, charsmax(home), EU[(seed / 13) % sizeof EU])
	else if (equal(home, "as"))
		copy(home, charsmax(home), AS[(seed / 13) % sizeof AS])
	new v = value_index(TRAIT_VALUES[T_REGION], home)
	if (v >= 0)
		g_Trait[id][T_REGION] = v
}

// A bot that types another language (ls_botlang.inc: the server's bot language and its mix) is
// from where that's spoken; an English one keeps the region it rolled
lean_with_lang(id, const name[])
{
	if (!is_user_bot(id))
		return
	new l = ls_bot_lang(name)
	if (l <= 0 || !LS_LANG_REGION[l][0])
		return
	new v = value_index(TRAIT_VALUES[T_REGION], LS_LANG_REGION[l])
	if (v >= 0)
		g_Trait[id][T_REGION] = v
}

// Some bot styles are a kind of crowd, not just a skill level: a LAN party is regulars who
// talk a lot; the old-timers are older, quiet, careful players who camp, none of them new.
// The strong styles (Veterans, Locked in, Hackers, Gods) have good players in them, so the
// skill people talk and play by matches the lobby
lean_with_style(id, a, style, seed)
{
	new rnd = seed ^ 0x27D4EB2F
	// talk: silent quiet normal chatty spammer; role: regular drifter admin clan afk;
	// age: kid teen adult old; style: ...careful camper (3 4)
	if (style == 9)
	{
		if (g_ArchFixed[a][T_TALK] < 0 && next_rand(rnd) % 100 < 50)
			// (chattier, but a spammer stays a spammer)
			g_Trait[id][T_TALK] = g_Trait[id][T_TALK] < 4 ? clamp(g_Trait[id][T_TALK] + 1, 0, 3) : 4
		if (g_ArchFixed[a][T_ROLE] < 0 && next_rand(rnd) % 100 < 60)
			g_Trait[id][T_ROLE] = 0
	}
	// skill (newbie average good pro): the strong lobbies have strong players, whatever the
	// archetype says (a Gods lobby has no newbies); Veterans and Locked in lean good
	if (style == 6 || style == 7)
		g_Trait[id][T_SKILL] = next_rand(rnd) % 100 < (style == 7 ? 75 : 55) ? 3 : 2
	else if ((style == 3 || style == 5) && g_Trait[id][T_SKILL] < 2)
		g_Trait[id][T_SKILL] = next_rand(rnd) % 100 < 70 ? 2 : (g_ArchFixed[a][T_SKILL] < 0 ? 1 : g_Trait[id][T_SKILL])
	if (style == 10)
	{
		// old hands: not new to the game
		if (g_Trait[id][T_SKILL] == 0)
			g_Trait[id][T_SKILL] = next_rand(rnd) % 100 < 60 ? 2 : 1
		if (g_ArchFixed[a][T_TALK] < 0 && next_rand(rnd) % 100 < 60)
			g_Trait[id][T_TALK] = clamp(g_Trait[id][T_TALK] - 1, 0, 4)
		if (g_ArchFixed[a][T_AGE] < 0 && next_rand(rnd) % 100 < 70)
			g_Trait[id][T_AGE] = next_rand(rnd) % 2 ? 3 : 2
		if (g_ArchFixed[a][T_STYLE] < 0 && next_rand(rnd) % 100 < 55)
			g_Trait[id][T_STYLE] = next_rand(rnd) % 2 ? 4 : 3
	}
}

// Whether an archetype fits the lobby's mood: a friendly lobby has few hotheads, cold
// people, trolls and show-offs; a toxic one few warm or chill ones
bool:mood_fits(a, mood)
{
	if (mood == 0)
		return g_ArchFixed[a][T_TEMPER] != 2 && g_ArchFixed[a][T_WARMTH] != 0 && g_ArchFixed[a][T_HUMOR] != 3 && g_ArchFixed[a][T_EGO] != 2
	if (mood == 2)
		return g_ArchFixed[a][T_WARMTH] != 2 && g_ArchFixed[a][T_TEMPER] != 0
	return true
}

// The rolled traits (never the archetype's own) lean with the mood: in a toxic lobby people
// are more often tilty, cold, trolls and show-offs; in a friendly one calmer and warmer.
// From the name, so the same regular leans the same way every time
lean_with_mood(id, a, mood, seed)
{
	if (mood == 1)
		return
	new rnd = seed ^ 0x5BD1E995
	new d = mood == 2 ? 1 : -1
	if (g_ArchFixed[a][T_TEMPER] < 0 && next_rand(rnd) % 100 < 40)
		g_Trait[id][T_TEMPER] = clamp(g_Trait[id][T_TEMPER] + d, 0, 2)
	if (g_ArchFixed[a][T_WARMTH] < 0 && next_rand(rnd) % 100 < 40)
		g_Trait[id][T_WARMTH] = clamp(g_Trait[id][T_WARMTH] - d, 0, 2)
	if (g_ArchFixed[a][T_EGO] < 0 && next_rand(rnd) % 100 < 25)
		g_Trait[id][T_EGO] = clamp(g_Trait[id][T_EGO] + d, 0, 2)
	if (g_ArchFixed[a][T_HUMOR] < 0)
	{
		new r = next_rand(rnd) % 100
		if (mood == 2 && r < 15)
			g_Trait[id][T_HUMOR] = 3
		else if (mood == 0 && g_Trait[id][T_HUMOR] == 3)
			g_Trait[id][T_HUMOR] = 2
	}
}

// Clan tags off (ls_bare_name's rules)
bare_name(const name[], out[], len)
{
	ls_bare_name(name, out, len)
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

roll(t, &rnd)
{
	new n = g_WeightCount[t], total
	if (!n)
		return 0
	for (new i = 0; i < n; i++)
		total += g_Weights[t][i]
	if (total <= 0)
		return 0
	new r = next_rand(rnd) % total
	for (new i = 0; i < n; i++)
	{
		if (r < g_Weights[t][i])
			return i
		r -= g_Weights[t][i]
	}
	return n - 1
}

// The first conflict this person has, or -1
conflict(id)
{
	for (new c = 0; c < g_ConfCount; c++)
		if (has_value(id, g_ConfA[c], g_ConfAV[c]) && has_value(id, g_ConfB[c], g_ConfBV[c]))
			return c
	return -1
}

bool:has_value(id, t, v)
{
	if (t == T_COUNT)
		return g_Hobby[id][0] == v || g_Hobby[id][1] == v
	return g_Trait[id][t] == v
}

// ---- natives -----------------------------------------------------------------------------

// people_match(id, other, key[], op[], value[]): the conditions lines use
public n_match(plugin, params)
{
	new id = get_param(1)
	new key[24], op[4], value[32]
	get_string(3, key, charsmax(key))
	get_string(4, op, charsmax(op))
	get_string(5, value, charsmax(value))
	if (!person(id))
		return -1
	new negate = op[0] == '!' ? 1 : 0
	if (equal(key, "arch"))
		return (equali(g_ArchName[g_Arch[id]], value) ? 1 : 0) != negate ? 1 : 0
	if (equal(key, "hobby"))
	{
		new v = hobby_index(value)
		new has = (v >= 0 && (g_Hobby[id][0] == v || g_Hobby[id][1] == v)) ? 1 : 0
		return has != negate ? 1 : 0
	}
	if (equal(key, "rel") || equal(key, "fam") || equal(key, "days") || equal(key, "rival") || equal(key, "lkills")
		|| equal(key, "ldeaths") || equal(key, "lop"))
	{
		new other = get_param(2)
		if (!memory(id, other))
			return -1
		new have
		if (equal(key, "rel"))
			have = toward_zero(g_Aff[id][other], 10)
		else if (equal(key, "fam"))
			// a LAN party: everyone knows everyone (days together, at least)
			have = get_cvar_num("gm_botstyle") == 9 ? max(g_Fam[id][other], 8) : g_Fam[id][other]
		else if (equal(key, "days"))
			// (never met: a long time, so no "haven't seen you in ages"... except at a LAN
			// party, where everyone is here today)
			have = g_PrevLast[id][other] ? today() - g_PrevLast[id][other] : get_cvar_num("gm_botstyle") == 9 ? 0 : 9999
		// (lifetime kills on them and deaths to them: lkills/ldeaths, as bot chat has its own
		// kills/deaths for this map)
		else if (equal(key, "lkills"))
			have = g_KillsOn[id][other]
		else if (equal(key, "ldeaths"))
			have = g_DeathsBy[id][other]
		else if (equal(key, "lop"))
			have = lopsided(id, other)
		else
			have = rival(id, other) ? 1 : 0
		// (lop compares to -1, 0 or 1 as numbers: "-1" isn't a word list value)
		return compare(have, op, str_to_num(value))
	}
	// moments (memory step 1): moment / mgood / mbad (how many it remembers of the other), mkind (the
	// line's moment's kind: mkind=clutch), mdays (days since it happened), nick (1: it has a nickname
	// for them). With memory off (gm_memory 0) there are none
	if (equal(key, "moment") || equal(key, "mgood") || equal(key, "mbad") || equal(key, "mkind") || equal(key, "mdays") || equal(key, "nick"))
	{
		new other = get_param(2)
		new bool:on = memory_on() && moments(id, other)
		if (equal(key, "mkind"))
		{
			new k = on ? mom_current(id, other) : -1
			new bool:is = k >= 0 && equal(MK_NAME[g_MomKind[id][other][k]], value)
			return is != bool:negate ? 1 : 0
		}
		new have
		if (on)
		{
			if (equal(key, "moment"))
				have = mom_count(id, other)
			else if (equal(key, "mgood"))
				have = mom_count(id, other, 1)
			else if (equal(key, "mbad"))
				have = mom_count(id, other, 0)
			else if (equal(key, "nick"))
				have = g_Nick[id][other][0] ? 1 : 0
			else
			{
				new k = mom_current(id, other)
				have = k >= 0 ? (get_systime() - g_MomFirst[id][other][k]) / 86400 : 9999
			}
		}
		else if (equal(key, "mdays"))
			have = 9999
		return compare(have, op, str_to_num(value))
	}
	// friend: 1 this bot is your friend and the other is you, 2 both are your friends, 0 neither
	if (equal(key, "friend"))
	{
		new other = get_param(2)
		new have = friend_pair(id, other) ? 1 : (is_friend_id(id) && is_friend_id(other)) ? 2 : 0
		return compare(have, op, str_to_num(value))
	}
	new t = trait_index(key)
	if (t < 0)
		return -1
	new have = g_Trait[id][t], want = value_index(TRAIT_VALUES[t], value)
	if (want < 0)
		return 0
	return compare(have, op, want)
}

compare(have, const op[], want)
{
	new bool:ok
	switch (op[0])
	{
		case '>': ok = op[1] == '=' ? have >= want : have > want
		case '<': ok = op[1] == '=' ? have <= want : have < want
		case '!': ok = have != want
		default: ok = have == want
	}
	return ok ? 1 : 0
}

public n_letter(plugin, params)
{
	new id = get_param(1)
	return person(id) ? g_ArchLetter[g_Arch[id]] : 0
}

public n_get(plugin, params)
{
	new id = get_param(1)
	new key[24]
	get_string(2, key, charsmax(key))
	if (!person(id))
		return -1
	if (equal(key, "hobby1"))
		return g_Hobby[id][0]
	if (equal(key, "hobby2"))
		return g_Hobby[id][1]
	// a [people] entry's aim and reflexes (-1: not set)
	if (equal(key, "aim"))
		return g_FixOf[id] >= 0 ? g_FixAim[g_FixOf[id]] : -1
	if (equal(key, "reflexes"))
		return g_FixOf[id] >= 0 ? g_FixReflex[g_FixOf[id]] : -1
	if (equal(key, "utility"))
		return person_utility(id)
	if (equal(key, "callxp"))
		return person_callxp(id)
	if (equal(key, "chem"))
		return person_chem(id)
	// "woman": 1 for a woman, 0 for a man (her voice, how she's talked about, AI Conversation)
	if (equal(key, "woman"))
		return is_woman(id) ? 1 : 0
	new t = trait_index(key)
	return t < 0 ? -1 : g_Trait[id][t]
}

public n_arch(plugin, params)
{
	new id = get_param(1)
	if (!person(id))
		return set_string(2, "", get_param(3))
	return set_string(2, g_ArchName[g_Arch[id]], get_param(3))
}

// people_hobby(id, which, out[], len): one of its two hobbies, by name
public n_hobby(plugin, params)
{
	new id = get_param(1), which = clamp(get_param(2), 0, 1)
	new out[16]
	if (person(id))
		hobby_name(g_Hobby[id][which], out, charsmax(out))
	return set_string(3, out, get_param(4))
}

// ---- memory ------------------------------------------------------------------------------

today()
{
	return get_systime() / 86400
}

// How a player is known: a person by their Steam ID or the VALVE_ ID a server with Reunion
// gives them (their name changes), a bot by its name
// without the clan tag. A person with no Steam ID (a LAN, no Steam) by their name, kept apart
// from the bots' ("h:Dave"): a person who took a bot's name isn't that bot
memory_name(id, out[], len)
{
	if (!is_user_bot(id))
	{
		get_user_authid(id, out, len)
		if ((equal(out, "STEAM_", 6) && !equal(out, "STEAM_ID_", 9)) || (equal(out, "VALVE_", 6) && !equal(out, "VALVE_ID_", 9)))
			return
	}
	new name[32], bare[32]
	if (is_user_bot(id) && g_For[id][0])
		copy(name, charsmax(name), g_For[id])
	else
		get_user_name(id, name, charsmax(name))
	bare_name(name, bare, charsmax(bare))
	if (!is_user_bot(id))
	{
		formatex(out, len, "h:%s", bare)
		return
	}
	// (a second bot with the same name, "(1)Dave": its own memory, "Dave#2")
	if (name[0] == '(' && isdigit(name[1]))
		formatex(out, len, "%s#%d", bare, str_to_num(name[1]) + 1)
	else
		copy(out, len, bare)
}

// Loads what bot a remembers about b (true when there's something to go on)
bool:memory(a, b)
{
	if (a < 1 || a > MaxClients || b < 1 || b > MaxClients || a == b || g_Vault == INVALID_HANDLE)
		return false
	if (!is_user_connected(a) || !is_user_bot(a) || !is_user_connected(b))
		return false
	if (g_MemLoaded[a][b])
		return true
	g_MemLoaded[a][b] = true
	g_MemDirty[a][b] = false
	g_Aff[a][b] = g_Fam[a][b] = g_Last[a][b] = g_PrevLast[a][b] = g_KillsOn[a][b] = g_DeathsBy[a][b] = 0
	g_TogDay[a][b] = g_TogSecs[a][b] = 0
	new key[80], val[80], ts
	memory_key(a, b, key, charsmax(key))
	// (what it knew of a person from before the app's forget me / clear all is gone too)
	new bool:had = bool:nvault_lookup(g_Vault, key, val, charsmax(val), ts)
	if (had && !mem_bot(b))
	{
		new na[32]
		memory_name(a, na, charsmax(na))
		if (ts <= mom_cleared(na))
			had = false
	}
	if (!had)
	{
		friend_first(a, b)
		return true
	}
	new f[7][12]
	parse(val, f[0], 11, f[1], 11, f[2], 11, f[3], 11, f[4], 11, f[5], 11, f[6], 11)
	g_TogDay[a][b] = str_to_num(f[5])
	g_TogSecs[a][b] = str_to_num(f[6])
	g_Aff[a][b] = str_to_num(f[0])
	g_Fam[a][b] = str_to_num(f[1])
	g_Last[a][b] = g_PrevLast[a][b] = str_to_num(f[2])
	g_KillsOn[a][b] = str_to_num(f[3])
	g_DeathsBy[a][b] = str_to_num(f[4])
	// feelings fade toward neutral: a tenth a week since this pair was last saved (the
	// vault's own stamp, so a faded value saved again doesn't fade twice)
	new weeks = (get_systime() - ts) / (7 * 86400)
	for (new w = 0; w < weeks && w < 60 && g_Aff[a][b]; w++)
		g_Aff[a][b] = toward_zero(g_Aff[a][b] * 9, 10)
	friend_first(a, b)
	return true
}

// A long, sour history: it doesn't like them and they've met in a lot of fights, or they
// keep killing it far more than it kills them
bool:rival(a, b)
{
	return (g_Aff[a][b] <= -20 && g_KillsOn[a][b] + g_DeathsBy[a][b] >= 10) || lopsided(a, b) < 0 && g_Aff[a][b] <= 0
}

// Who usually has the better of whom: 1 bot a over b, -1 b over a, 0 even (or too few kills
// between them to tell: eight or more, and one side at least twice the other's)
lopsided(a, b)
{
	new k = g_KillsOn[a][b], d = g_DeathsBy[a][b]
	if (k + d < 8)
		return 0
	return k >= 2 * d + 3 ? 1 : d >= 2 * k + 3 ? -1 : 0
}

// Divides rounding toward zero (Pawn rounds down: -2 / 10 would be -1, and negative
// feelings would never fade)
toward_zero(n, d)
{
	return n < 0 ? -((-n) / d) : n / d
}

memory_key(a, b, key[], len)
{
	new na[32], nb[40]
	memory_name(a, na, charsmax(na))
	memory_name(b, nb, charsmax(nb))
	formatex(key, len, "%s|%s", na, nb)
}

save_pair(a, b)
{
	if (!g_MemLoaded[a][b] || g_Vault == INVALID_HANDLE)
		return
	// a day together counts once they've played a while that day, over however many maps
	// (this map's time together added once: a pair may be saved more than once a map)
	new Float:now = get_gametime()
	new Float:from = floatmax(floatmax(g_JoinedAt[a], g_JoinedAt[b]), g_CountedTo[a][b])
	if (now > from)
	{
		if (g_TogDay[a][b] != today())
		{
			g_TogDay[a][b] = today()
			g_TogSecs[a][b] = 0
		}
		g_TogSecs[a][b] += floatround(now - from)
		g_CountedTo[a][b] = now
		g_MemDirty[a][b] = true
	}
	if (g_Last[a][b] != today() && g_TogDay[a][b] == today() && float(g_TogSecs[a][b]) >= FAM_AFTER)
	{
		g_Fam[a][b]++
		g_Last[a][b] = today()
		g_MemDirty[a][b] = true
	}
	if (!g_MemDirty[a][b])
		return
	new key[80], val[80]
	memory_key(a, b, key, charsmax(key))
	formatex(val, charsmax(val), "%d %d %d %d %d %d %d", g_Aff[a][b], g_Fam[a][b], g_Last[a][b], g_KillsOn[a][b], g_DeathsBy[a][b],
		g_TogDay[a][b], g_TogSecs[a][b])
	nvault_set(g_Vault, key, val)
	g_MemDirty[a][b] = false
}

save_all(id)
{
	for (new j = 1; j <= MaxClients; j++)
	{
		if (g_MemLoaded[id][j])
			save_pair(id, j)
		if (g_MemLoaded[j][id])
			save_pair(j, id)
		save_moments(id, j)
		save_moments(j, id)
	}
}

// How bot a's feelings about b change (tenths, kept in -50..50)
feel(a, b, change)
{
	if (!memory(a, b))
		return
	// a friend's feelings about you move at a third of the speed, good and bad (the rest carried)
	if (friend_pair(a, b))
	{
		new total = g_FrCarry[a] + change
		change = toward_zero(total, 3)
		g_FrCarry[a] = total - change * 3
	}
	g_Aff[a][b] = clamp(g_Aff[a][b] + change, -50, 50)
	g_MemDirty[a][b] = true
}

public ev_death()
{
	new killer = read_data(1), victim = read_data(2), hs = read_data(3)
	new weapon[16]
	read_data(4, weapon, charsmax(weapon))
	if (killer < 1 || killer > MaxClients || killer == victim || !is_user_connected(killer) || !is_user_connected(victim))
		return
	new bool:team = get_user_team(killer) == get_user_team(victim)
	// the bot that died: about whoever killed it (a teamkill most of all)
	if (is_user_bot(victim) && memory(victim, killer))
	{
		g_DeathsBy[victim][killer]++
		new change = team ? -10 : -2
		if (hs)
			change -= 1
		if (equal(weapon, "knife"))
			change -= 3
		feel(victim, killer, change)
		// you keep teamkilling a friend: one day it's had enough
		if (team && friend_pair(victim, killer))
			friend_wronged(victim, killer, "tk")
	}
	// the bot that killed: it remembers having the better of them
	if (is_user_bot(killer) && memory(killer, victim))
	{
		g_KillsOn[killer][victim]++
		g_MemDirty[killer][victim] = true
	}
	// moments: a teamkill, a knife, a trade, a clutch starting
	mom_death(killer, victim, weapon)
}

// The lobby mood as everything should read it: 0 friendly, 1 normal, 2 toxic (gm_mood, the
// app's Lobby mood); a LAN party is friends, so friendly unless the lobby's set otherwise
lobby_mood()
{
	new m = clamp(get_pcvar_num(g_pMood), 0, 2)
	return m == 1 && get_cvar_num("gm_botstyle") == 9 ? 0 : m
}

// people_mood(): lobby_mood() for the other plugins (one rule for all of them)
public n_mood(plugin, params)
{
	return lobby_mood()
}

// people_name(id, out[], len): who this player is, as gm_people knows them: a bot's real name
// (its alias, without the clan tag; "Dave#2" for a second Dave), a person's Steam ID or
// "h:" name. Other plugins key their memories by it, so they agree on who's who
public n_name(plugin, params)
{
	new id = get_param(1)
	if (id < 1 || id > MaxClients || !is_user_connected(id))
		return 0
	new out[40]
	if (is_user_bot(id))
		person(id)
	memory_name(id, out, charsmax(out))
	set_string(2, out, get_param(3))
	return 1
}

// people_voice(const name[], out[], len): the voice a [people] line picked for that name (voice=; Named bots'
// Voice), by its bare name like every [people] line; 0 and "" when there's none
public n_voice(plugin, params)
{
	new name[40], bare[32]
	get_string(1, name, charsmax(name))
	bare_name(name, bare, charsmax(bare))
	new f = bare[0] ? fixed_index(bare) : -1
	if (f < 0 || !g_FixVoice[f][0])
	{
		set_string(2, "", get_param(3))
		return 0
	}
	set_string(2, g_FixVoice[f], get_param(3))
	return 1
}

// people_micspam(const name[]): a [people] line's mic spam for that name (micspam=; Named bots' Mic spam):
// 0 never, 1 music, 2 sound clips, -1 by personality (no line, or none on it)
public n_micspam(plugin, params)
{
	new name[40], bare[32]
	get_string(1, name, charsmax(name))
	bare_name(name, bare, charsmax(bare))
	new f = bare[0] ? fixed_index(bare) : -1
	return f < 0 ? -1 : g_FixSpam[f]
}

// people_alias(id, name[]): who this bot really is while it goes by another name (a newcomer
// still called "Player"); "" to stop
public n_alias(plugin, params)
{
	new id = get_param(1)
	if (id < 1 || id > MaxClients)
		return 0
	get_string(2, g_Alias[id], charsmax(g_Alias[]))
	return 1
}

// people_note(bot, other, kind[]): what was said or done changes how the bot feels
public n_note(plugin, params)
{
	new bot = get_param(1), other = get_param(2)
	if (bot < 1 || bot > MaxClients || other < 1 || other > MaxClients)
		return 0
	new kind[16]
	get_string(3, kind, charsmax(kind))
	static const KINDS[][] = { "praise", "thanks", "greet", "joke", "saved", "insult", "accuse" }
	static const CHANGE[] = { 3, 2, 1, 1, 4, -3, -2 }
	for (new i = 0; i < sizeof KINDS; i++)
		if (equal(kind, KINDS[i]))
		{
			new change = clamp(g_NoteSum[bot][other] + CHANGE[i], -NOTE_CAP, NOTE_CAP) - g_NoteSum[bot][other]
			if (change)
			{
				g_NoteSum[bot][other] += change
				feel(bot, other, change)
			}
			// (rude to it: a moment it remembers, a bad one that fades fast)
			if (i == 5 || i == 6)
				mom_add(bot, other, MK_RUDE, 1)
			// (insulting a friend, again and again: counted toward an unfriend)
			if ((i == 5 || i == 6) && friend_pair(bot, other))
				friend_wronged(bot, other, "insult")
			return 1
		}
	return 0
}

// ---- console -----------------------------------------------------------------------------

// gm_people [name or #userid]: who the bots are (all of them without an argument)
// ---- gm_people_selftest: the hobby list (testing; no bots needed) ----------------------------

new g_StPass, g_StFail

st_check(bool:ok, const what[])
{
	if (ok)
		g_StPass++
	else
		g_StFail++
	server_print("[selftest] %s %s", ok ? "PASS" : "FAIL", what)
}

// A file in data/gamemodes for a test, with these lines ("^n" between them)
st_file(const name[], const text[], path[], len)
{
	get_datadir(path, len)
	add(path, len, "/gamemodes/")
	add(path, len, name)
	new f = fopen(path, "wt")
	if (f)
	{
		fputs(f, text)
		fclose(f)
	}
}

st_index(const id[])
{
	for (new i = 0; i < g_HobbyCount; i++)
		if (equal(g_HobbyName[i], id))
			return i
	return -1
}

// Each of the built-in 16 is in the list once (listed, or kept after it)
bool:keep_ok()
{
	new tok[HOBBY_LEN], p
	while (next_word(BUILTIN_HOBBIES, p, tok, charsmax(tok)))
	{
		new n
		for (new i = 0; i < g_HobbyCount; i++)
			if (equal(g_HobbyName[i], tok))
				n++
		if (n != 1)
			return false
	}
	return true
}

public cmd_selftest()
{
	g_StPass = g_StFail = 0
	new path[192]
	// 1. a people.ini without [hobbies] (every file before 2.0): Loner-Strike's 16
	st_file("_st_people_old.ini", "[weights]^nwarmth|25 50 25^n[archetypes]^njust_plays|60|q|-|talk=quiet hobby=wow^n", path, charsmax(path))
	load_hobbies(path)
	st_check(g_HobbyCount == 16 && !g_HobbyCustom, fmt("no [hobbies]: the built-in 16 (%d, custom %d)", g_HobbyCount, g_HobbyCustom))
	st_check(st_index("girlfriend") >= 0 && g_HobbyBase == HOBBY_WEIGHT, "no [hobbies]: all equally common")
	new same = 0, tries = 0
	for (new k = 0; k < 400; k++)
	{
		new seed = name_seed(fmt("Name%d", k))
		for (new b = 0; b < BUILTIN_COUNT; b++)
		{
			tries++
			if (hobby_from(seed, b, k & 1) == b)
				same++
		}
	}
	st_check(same == tries, fmt("no [hobbies]: every bot keeps the hobby the old roll gave it (%d/%d)", same, tries))
	delete_file(path)

	// 2. the shipped [hobbies] (the same 16, 10 each), written as before: an older file's third field
	// ("|-", girlfriend's "|man") is skipped, no hobby lost
	st_file("_st_people_ship.ini", "[hobbies]^nwc3|10|-^nwow|10^nhalo|10^nschool|10^nwork|10^ncars|10^nmusic|10^nlan|10^ncz|10^nsource|10^nawp|10^nsleep|10^nfood|10^ngirlfriend|10|man^nfooty|10^nmetal|10^n", path, charsmax(path))
	load_hobbies(path)
	same = tries = 0
	for (new k = 0; k < 400; k++)
	{
		new seed = name_seed(fmt("Reg%d", k))
		for (new b = 0; b < BUILTIN_COUNT; b++)
		{
			tries++
			if (hobby_from(seed, b, k & 1) == b)
				same++
		}
	}
	st_check(g_HobbyCustom && g_HobbyCount == 16 && same == tries, fmt("shipped [hobbies]: the same hobbies as before (%d/%d)", same, tries))
	st_check(st_index("girlfriend") >= 0 && g_HobbyWeight[st_index("girlfriend")] == 10 && g_HobbyWeight[st_index("wc3")] == 10, "shipped [hobbies]: an older line's |man or |- is skipped, the hobby kept")
	delete_file(path)

	// 3. a host's own: metal taken out, wow twice as common, skate and knitting added, a bad id and a repeat skipped
	st_file("_st_people_own.ini", "[weights]^nwarmth|25 50 25^n[hobbies]^n; a note^nwc3|10^nwow|20^nhalo|10^nschool|10^nwork|10^ncars|10^nmusic|10^nlan|10^ncz|10^nsource|10^nawp|10^nsleep|10^nfood|10^ngirlfriend|10|man^nfooty|10^nskate|20|-^nknitting|10|woman^nbad id!|5^nwc3|50^nnever_rolled|0^n[archetypes]^nskater|5|c|-|hobby=skate^n", path, charsmax(path))
	load_hobbies(path)
	new skate = st_index("skate"), knit = st_index("knitting"), wow = st_index("wow"), cars = st_index("cars"), never = st_index("never_rolled")
	st_check(g_HobbyCustom && g_HobbyListed == 18 && skate >= 0 && knit >= 0 && knit < g_HobbyListed && st_index("metal") >= g_HobbyListed && st_index("bad id!") < 0, fmt("own [hobbies]: read (%d hobbies, %d known)", g_HobbyListed, g_HobbyCount))
	st_check(g_HobbyWeight[st_index("wc3")] == 10 && g_HobbyBase == 10 && g_HobbyWeight[knit] == 10 && g_HobbyWeight[skate] == 20, "own [hobbies]: the first line for an id counts, an older |woman or |- skipped, the usual weight")
	new t, v
	st_check(parse_pair("hobby=skate", t, v) && t == T_COUNT && v == skate, "own [hobbies]: a kind's hobby=skate is the new one")
	new count[HOBBY_SLOTS], keptCars, wasCars, n = 6000
	for (new k = 0; k < n; k++)
	{
		new seed = name_seed(fmt("Bot%d", k))
		new b = k % BUILTIN_COUNT
		new h = hobby_from(seed, b, 0)
		count[h]++
		if (b == 5)
		{
			wasCars++
			if (h == cars)
				keptCars++
		}
	}
	// (190 in all: skate, knitting and wow's extra 10 take 40 in 190 from everyone; metal's bots go elsewhere)
	new total
	for (new i = 0; i < g_HobbyCount; i++)
		total += g_HobbyWeight[i]
	new bool:shares = true
	for (new i = 0; i < g_HobbyCount; i++)
	{
		new want = n * g_HobbyWeight[i] / total, off = count[i] - want
		if ((off < 0 ? -off : off) > n / 50 + want / 5)
			shares = false
	}
	st_check(shares, fmt("own [hobbies]: each as common as its weight says (skate %d, wow %d, cars %d, of %d)", count[skate], count[wow], count[cars], n))
	st_check(count[never] == 0, "own [hobbies]: a hobby at 0 is never rolled")
	st_check(keptCars * 100 >= wasCars * 70, fmt("own [hobbies]: most bots keep theirs (cars %d of %d)", keptCars, wasCars))
	// more of skate: everyone into it stays into it
	new bool:stays = true
	for (new k = 0; k < 2000; k++)
	{
		new seed = name_seed(fmt("Bot%d", k))
		new h = hobby_from(seed, k % BUILTIN_COUNT, 1)
		if (h != skate)
			continue
		g_HobbyWeight[skate] = 40
		if (hobby_from(seed, k % BUILTIN_COUNT, 1) != skate)
			stays = false
		g_HobbyWeight[skate] = 20
	}
	st_check(stays, "own [hobbies]: making one more common keeps everyone already into it")
	// ... and moves nobody else: a draw that changes goes to skate (the extra draw's tickets, hobby_ticket)
	new bool:only = true, moved
	for (new k = 0; k < 2000; k++)
	{
		new seed = name_seed(fmt("Bot%d", k))
		new h = hobby_from(seed, k % BUILTIN_COUNT, 1)
		g_HobbyWeight[skate] = 40
		new h2 = hobby_from(seed, k % BUILTIN_COUNT, 1)
		g_HobbyWeight[skate] = 20
		if (h2 != h)
		{
			moved++
			if (h2 != skate)
				only = false
		}
	}
	st_check(only && moved > 0, fmt("own [hobbies]: making one more common moves draws only to it (%d of 2000)", moved))
	// (the same tickets as Bot people's: people.rs hobby_ticket)
	st_check(hobby_ticket(12345, 0, name_seed("skate"), 3) == 964448552, fmt("own [hobbies]: the extra draw's tickets as the app has them (%d)", hobby_ticket(12345, 0, name_seed("skate"), 3)))
	// two hobbies are never the same
	new bool:two = true
	for (new k = 0; k < 500; k++)
	{
		new seed = name_seed(fmt("Pair%d", k))
		if (hobby_other(seed, skate) == skate || hobby_other(seed, wow) == wow)
			two = false
	}
	st_check(two, "own [hobbies]: the second hobby is never the first")
	st_check(hobby_step(st_index("footy")) == skate && hobby_step(st_index("knitting")) == 0, "own [hobbies]: the next one skips one at 0")
	// Loner-Strike's own one the list left out (metal): still known, so a Career player or bot friend
	// written into it keeps it, and never rolled
	new metal = st_index("metal")
	st_check(metal >= 0 && g_HobbyWeight[metal] == 0 && count[metal] == 0 && hobby_index("Metal") == metal && parse_pair("hobby=metal", t, v) && v == metal, "own [hobbies]: one of the built-in ones taken out is still known, never rolled")
	st_check(keep_ok(), "own [hobbies]: every built-in one known once")
	// hobbies aren't for men or women: the share of women is gm_women's whatever they're into (an
	// older file's knitting|10|woman is anyone's), and both men and women are into knitting and
	// girlfriend; at 0 nobody is a woman and knitting is still rolled
	new oldPct = get_pcvar_num(g_pWomen), gf = st_index("girlfriend")
	for (new pass = 0; pass < 2; pass++)
	{
		new pct = pass ? 0 : 10
		set_pcvar_num(g_pWomen, pct)
		new women, knitMen, knitWomen, gfWomen, gfMen, m = 4000
		for (new k = 0; k < m; k++)
		{
			new nm[16]
			formatex(nm, charsmax(nm), "Sx%d", k)
			new seed = name_seed(nm)
			new h0 = hobby_from(seed, k % BUILTIN_COUNT, 0), h1 = hobby_from(seed, (k / BUILTIN_COUNT) % BUILTIN_COUNT, 1)
			if (h1 == h0)
				h1 = hobby_other(seed, h0)
			new bool:w = decide_woman(nm, pct)
			if (w)
				women++
			if (h0 == knit || h1 == knit)
			{
				if (w)
					knitWomen++
				else
					knitMen++
			}
			if (h0 == gf || h1 == gf)
			{
				if (w)
					gfWomen++
				else
					gfMen++
			}
		}
		if (pct)
			st_check(women * 100 >= m * 8 && women * 100 <= m * 12 && knitWomen > 0 && knitMen > 0 && gfWomen > 0 && gfMen > 0, fmt("own [hobbies], 10%% women: %d of %d women; knitting %d women %d men; girlfriend %d women %d men", women, m, knitWomen, knitMen, gfWomen, gfMen))
		else
			st_check(!women && knitMen > 0 && gfMen > 0, fmt("own [hobbies], no women: %d women, %d into knitting", women, knitMen))
	}
	// the name's number against the share decides, not a hobby: the same bot at 0 and at 100
	st_check(!decide_woman("Zorblax", 0) && decide_woman("Zorblax", 100), "own [hobbies]: gm_women decides who is a woman")
	set_pcvar_num(g_pWomen, oldPct)
	delete_file(path)

	// 4. a [hobbies] with fewer than two a bot can be into: Loner-Strike's own
	st_file("_st_people_one.ini", "[hobbies]^nskate|10^nother|0^n", path, charsmax(path))
	load_hobbies(path)
	st_check(g_HobbyCount == 16 && !g_HobbyCustom && st_index("skate") < 0, "one hobby only: the built-in 16 instead")
	delete_file(path)

	// 5. a man or a woman chosen for someone: a [people] line's sex= first, then [sex], then [names],
	// then the share; an older line or file without them is as before
	st_file("_st_people_sex.ini", "[names]^nman|dave^nwoman|anna^n[sex]^nDave|woman^nGG|Quuy|woman^nZorblax|man^nQuux|woman^nGone|woman^nGone|-^nBad|maybe^n[people]^n[bH]Anna|-|sex=man style=awper^nMax|-|sex=woman^nOld|-|style=rusher^nDave|-|sex=man^n", path, charsmax(path))
	g_ArchCount = g_ArchTotal = g_ConfCount = g_FixCount = g_HintCount = g_SexCount = 0
	read_people_file(path, false)
	new fAnna = fixed_index("Anna"), fMax = fixed_index("max"), fOld = fixed_index("Old"), fDave = fixed_index("Dave")
	st_check(fAnna >= 0 && g_FixSex[fAnna] == 0 && g_FixTrait[fAnna][T_STYLE] >= 0 && fMax >= 0 && g_FixSex[fMax] == 1 && fOld >= 0 && g_FixSex[fOld] == -1, "sex=: read on a [people] line, not a trait; a line without it is automatic")
	st_check(g_SexCount == 4 && sex_index("dave") >= 0 && sex_index("gg|quuy") >= 0 && sex_index("Gone") < 0 && sex_index("Bad") < 0, fmt("[sex]: read (%d), name|- takes one out, a word it doesn't know is skipped", g_SexCount))
	new bool:sexOk = true
	for (new pct = 0; pct <= 100; pct += 100)
	{
		// (a choice wins at both ends of the slider and over a name that says otherwise)
		sexOk = sexOk && !decide_woman("[bH]Anna", pct, fAnna) && decide_woman("Max", pct, fMax) && !decide_woman("Dave", pct, fDave)
		sexOk = sexOk && decide_woman("Dave", pct) && !decide_woman("[x] zorblax", pct) && decide_woman("Quux", pct)
	}
	st_check(sexOk, "chosen: [people] sex= over [sex] over [names], at 0 and at 100 women")
	// a Career night's line (night.rs: the clan tag first, sex= with the rest) at the usual 10% women: a woman
	// whose name says nothing is a woman, a man whose name says woman ("Anna_x") a man; her aim is read too
	new career[192]
	st_file("_st_people_career.ini", "[people]^n[bH]Zorb|-|talk=quiet temper=normal style=rusher region=us sex=woman aim=70 reflexes=66^n[bH]Anna_x|-|talk=quiet style=lurker region=se sex=man aim=62^n", career, charsmax(career))
	read_people_file(career, true)
	delete_file(career)
	new fZorb = fixed_index("Zorb"), fMaria = fixed_index("Anna_x")
	st_check(fZorb >= 0 && fMaria >= 0 && g_FixAim[fZorb] == 70 && decide_woman("[bH]Zorb", 10, fZorb) && !decide_woman("[bH]Anna_x", 10, fMaria) && decide_woman("Anna_x", 10), fmt("a Career line ^"[bH]Zorb|-|... sex=woman aim=70^" is read (not a heading); at 10%% women she's a woman; [bH]Anna_x sex=man a man though his name says woman (%d %d %d %d %d %d)", fZorb, fMaria, fZorb >= 0 ? g_FixAim[fZorb] : -9, fZorb >= 0 ? g_FixSex[fZorb] : -9, fMaria >= 0 ? g_FixSex[fMaria] : -9, decide_woman("Anna_x", 10)))
	st_check(decide_woman("Old", 100, fOld) && !decide_woman("Old", 0, fOld) && decide_woman("Anna", 100) && !decide_woman("Anna", 0) && !decide_woman("Bad", 0) && sex_index("Old") < 0, "automatic: [names] and gm_women as before")
	delete_file(path)

	// 6. a [people] line's utility= (Career's grenade rating): kept 0-100, -1 without one
	read_fixed("[uT]StUtilHi|-|temper=chill aim=70 utility=85 teamwork=40")
	read_fixed("StUtilNone|-|temper=chill aim=70 reflexes=60")
	read_fixed("StUtilOver|-|utility=150")
	new fHi = fixed_index("StUtilHi"), fNone = fixed_index("StUtilNone"), fOver = fixed_index("StUtilOver")
	st_check(fHi >= 0 && g_FixUtil[fHi] == 85 && g_FixAim[fHi] == 70 && g_FixTeam[fHi] == 40, fmt("[people] utility=85 read beside aim= and teamwork= (%d)", fHi >= 0 ? g_FixUtil[fHi] : -2))
	st_check(fNone >= 0 && g_FixUtil[fNone] == -1, "[people] without utility=: none (the brain goes by skill)")
	st_check(fOver >= 0 && g_FixUtil[fOver] == 100, "[people] utility=150: 100")
	// 6b. callxp= and chem= (Career's calling experience and chemistry): the same, kept 0-100, -1 without
	read_fixed("[uT]StCallHi|-|temper=chill aim=70 utility=85 callxp=64 chem=37")
	read_fixed("StCallNone|-|temper=chill aim=70 reflexes=60")
	read_fixed("StCallOver|-|callxp=150 chem=250")
	read_fixed("StCallLow|-|callxp=-5 chem=0")
	new fCHi = fixed_index("StCallHi"), fCNone = fixed_index("StCallNone"), fCOver = fixed_index("StCallOver"), fCLow = fixed_index("StCallLow")
	st_check(fCHi >= 0 && g_FixCallXp[fCHi] == 64 && g_FixChem[fCHi] == 37 && g_FixUtil[fCHi] == 85, fmt("[people] callxp=64 chem=37 read beside utility= (%d %d)", fCHi >= 0 ? g_FixCallXp[fCHi] : -2, fCHi >= 0 ? g_FixChem[fCHi] : -2))
	st_check(fCNone >= 0 && g_FixCallXp[fCNone] == -1 && g_FixChem[fCNone] == -1, "[people] without callxp= and chem=: none (the brain plays neutral)")
	st_check(fCOver >= 0 && g_FixCallXp[fCOver] == 100 && g_FixChem[fCOver] == 100, "[people] callxp=150 chem=250: 100")
	st_check(fCLow >= 0 && g_FixCallXp[fCLow] == 0 && g_FixChem[fCLow] == 0, "[people] callxp=-5 chem=0: 0")

	// 7. a long [people] line keeps its last fields (PL-6: a Career card with every trait was cut at 199 characters,
	// "micspam=music" read as "micspam=musi"); one past the buffer has the rest left out, not read as a line
	{
		static text[1800]
		new long[1200], n
		formatex(text, charsmax(text), "[people]^n[bH]StLong|-|humor=goofy warmth=neutral talk=spammer ego=showoff age=adult skill=average temper=normal style=objective region=us sex=woman aim=100 reflexes=100 aggression=100 teamwork=100 voice=us_woman_bright_03 utility=55 callxp=48 chem=71 micspam=music^n")
		for (n = 0; n < 1100; n++)
			long[n] = 'x'
		long[n] = 0
		add(text, charsmax(text), "StHuge|-|aim=40 ")
		add(text, charsmax(text), long)
		add(text, charsmax(text), "^nStAfter|-|aim=33^n")
		st_file("_st_people_long.ini", text, path, charsmax(path))
		read_people_file(path, true)
		delete_file(path)
		new fLong = fixed_index("StLong"), fHuge = fixed_index("StHuge"), fAfter = fixed_index("StAfter"), fJunk = fixed_index("xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx")
		st_check(fLong >= 0 && g_FixCallXp[fLong] == 48 && g_FixChem[fLong] == 71, fmt("a Career line with every trait: callxp=48 and chem=71 read (%d %d)", fLong >= 0 ? g_FixCallXp[fLong] : -9, fLong >= 0 ? g_FixChem[fLong] : -9))
		st_check(fLong >= 0 && g_FixSpam[fLong] == 1 && g_FixUtil[fLong] == 55 && g_FixAim[fLong] == 100, fmt("a Career line with every trait, a voice and long values: micspam=music and utility=55 read (%d %d)", fLong >= 0 ? g_FixSpam[fLong] : -9, fLong >= 0 ? g_FixUtil[fLong] : -9))
		st_check(fHuge >= 0 && g_FixAim[fHuge] == 40 && fAfter >= 0 && g_FixAim[fAfter] == 33 && fJunk < 0, fmt("a line past 1023 characters: its start read, the rest left out, the next line read as itself (%d %d %d, %d chars)", fHuge, fAfter, fJunk, strlen(text)))
	}

	// 8. people_played.txt (write_played): someone here replaces their line in place with one more game
	// together, a line from an older or newer version with fewer or more words is kept as it was, one
	// not seen for PLAYED_DAYS goes, and the next write this map doesn't count the game again
	{
		new now = get_systime()
		static ptext[1024], pline[PLAYED_LINE], want[PLAYED_LINE]
		formatex(ptext, charsmax(ptext), "v=1^n[bots]^nStVex|%d|6|salty_vet|warmth=cold aim=71 sex=man^nStOld|%d|3|-|aim=50^nStKettle|%d|2^nStNew|%d|1|just_plays|aim=60 future=7^n",
			now - 86400, now - (PLAYED_DAYS + 1) * 86400, now - 3600, now - 60)
		st_file("_st_people_played.txt", ptext, path, charsmax(path))
		new Trie:fresh = TrieCreate(), Trie:base = TrieCreate()
		TrieSetString(fresh, "StVex", fmt("%d|salty_vet|warmth=cold style=lurker aim=74 sex=man", now))
		TrieSetString(fresh, "StZed", fmt("%d|just_plays|aim=40 sex=woman", now))
		new bool:wrote = played_merge(path, fresh, base, now)
		played_merge(path, fresh, base, now)
		new vex[PLAYED_LINE], zed[PLAYED_LINE], kettle[PLAYED_LINE], newer[PLAYED_LINE], lines, bool:old, bool:v1
		new f = fopen(path, "rt")
		while (f && fgets(f, pline, charsmax(pline)))
		{
			trim(pline)
			if (equal(pline, "v=1"))
				v1 = true
			if (equal(pline, "StVex|", 6))
				copy(vex, charsmax(vex), pline)
			else if (equal(pline, "StZed|", 6))
				copy(zed, charsmax(zed), pline)
			else if (equal(pline, "StKettle|", 9))
				copy(kettle, charsmax(kettle), pline)
			else if (equal(pline, "StNew|", 6))
				copy(newer, charsmax(newer), pline)
			else if (equal(pline, "StOld|", 6))
				old = true
			if (pline[0] && pline[0] != ';' && pline[0] != '[' && !equal(pline, "v=", 2))
				lines++
		}
		if (f)
			fclose(f)
		delete_file(path)
		TrieDestroy(fresh)
		TrieDestroy(base)
		formatex(want, charsmax(want), "StVex|%d|7|salty_vet|warmth=cold style=lurker aim=74 sex=man", now)
		new bool:ok = wrote && v1 && equal(vex, want)
		st_check(ok, fmt("people_played.txt: someone here is written again in place, one more game together, twice in a map counted once (%s)", vex))
		formatex(want, charsmax(want), "StZed|%d|1|just_plays|aim=40 sex=woman", now)
		ok = equal(zed, want)
		st_check(ok, fmt("people_played.txt: someone new starts at one game (%s)", zed))
		st_check(equal(kettle, fmt("StKettle|%d|2", now - 3600)) && equal(newer, fmt("StNew|%d|1|just_plays|aim=60 future=7", now - 60)), "people_played.txt: shorter and longer lines are kept as they were")
		st_check(!old && lines == 4, fmt("people_played.txt: one not seen for %d days goes (%d lines)", PLAYED_DAYS, lines))
	}

	// back to the game's own files
	load_people()
	for (new i = 1; i <= MaxClients; i++)
		g_For[i][0] = 0
	server_print("[people selftest] %d passed, %d failed", g_StPass, g_StFail)
	return PLUGIN_HANDLED
}

public cmd_people()
{
	new arg[32]
	read_argv(1, arg, charsmax(arg))
	for (new id = 1; id <= MaxClients; id++)
	{
		if (!person(id))
			continue
		new name[32]
		get_user_name(id, name, charsmax(name))
		if (arg[0] && containi(name, arg) == -1 && !(arg[0] == '#' && str_to_num(arg[1]) == get_user_userid(id)))
			continue
		new out[256], val[16]
		formatex(out, charsmax(out), "%s: %s (%c%s)", name, g_ArchName[g_Arch[id]], g_ArchLetter[g_Arch[id]], g_Fixed[id] ? ", fixed" : "")
		for (new t = 0; t < T_COUNT; t++)
		{
			value_name(TRAIT_VALUES[t], g_Trait[id][t], val, charsmax(val))
			add(out, charsmax(out), fmt(" %s=%s", TRAIT_NAME[t], val))
		}
		new h1[16], h2[16]
		hobby_name(g_Hobby[id][0], h1, charsmax(h1))
		hobby_name(g_Hobby[id][1], h2, charsmax(h2))
		add(out, charsmax(out), fmt(" hobbies=%s,%s%s", h1, h2, g_Woman[id] ? " woman" : ""))
		if (g_FixOf[id] >= 0 && g_FixAim[g_FixOf[id]] >= 0)
			add(out, charsmax(out), fmt(" aim=%d", g_FixAim[g_FixOf[id]]))
		if (g_FixOf[id] >= 0 && g_FixReflex[g_FixOf[id]] >= 0)
			add(out, charsmax(out), fmt(" reflexes=%d", g_FixReflex[g_FixOf[id]]))
		if (person_utility(id) >= 0)
			add(out, charsmax(out), fmt(" utility=%d", person_utility(id)))
		server_print("%s", out)
	}
	return PLUGIN_HANDLED
}

value_name(const list[], index, out[], len)
{
	new p, i
	while (next_word(list, p, out, len))
	{
		if (i++ == index)
			return
	}
	formatex(out, len, "%d", index)
}

// ---- bot friends (docs/notes/BotFriends.md) --------------------------------------------
// Friends are friends of "you" (gm_friends_you, else the listen server's host). A friend's
// [people] line (botfriends.ini) makes it the same person everywhere; its feelings about you start
// at 3 the first time and move at a third of the usual speed; /friend <name> asks the app to add
// a bot that's in the game (friend_events.txt); you keep teamkilling or insulting a friend and
// it may unfriend you (rare: rel -3 or lower after three in a day). last_game.ini: who was in the
// game, for the app's "Who was in your last game".

friends_load()
{
	g_FrCount = lsf_load(g_FrName, g_FrInv, g_FrTeam, g_FrAlways, g_FrKind)
	g_FrReadAt = get_gametime()
}

friends_fresh()
{
	if (get_gametime() - g_FrReadAt >= 5.0 || get_gametime() < g_FrReadAt)
		friends_load()
}

// Which friend a player is (-1 none): bots only
friend_of(id)
{
	if (id < 1 || id > MaxClients || !is_user_connected(id) || !is_user_bot(id))
		return -1
	friends_fresh()
	return g_FrCount ? lsf_match(id, g_FrName, g_FrCount) : -1
}

bool:is_friend_id(id)
{
	return friend_of(id) >= 0
}

// A friend bot (a) and you (b)
bool:friend_pair(a, b)
{
	return a != b && b >= 1 && b <= MaxClients && b == lsf_you() && is_friend_id(a)
}

// The first time a friend's memory of you is loaded as a friend: it likes you (rel 3), once
friend_first(a, b)
{
	if (!friend_pair(a, b) || g_Vault == INVALID_HANDLE)
		return
	new na[40], key[64], val[8], ts
	memory_name(a, na, charsmax(na))
	formatex(key, charsmax(key), "#fr|%s", na)
	if (nvault_lookup(g_Vault, key, val, charsmax(val), ts))
		return
	nvault_set(g_Vault, key, "1")
	if (g_Aff[a][b] < 30)
	{
		g_Aff[a][b] = 30
		g_MemDirty[a][b] = true
	}
}

// You teamkilled or insulted a friend: counted for the day; at rel -3 or lower after three in
// a day, it's done with you
friend_wronged(bot, you, const why[])
{
	if (g_Vault == INVALID_HANDLE || !memory(bot, you))
		return
	new na[40], key[64], val[32], ts, day[12], cnt[8]
	memory_name(bot, na, charsmax(na))
	formatex(key, charsmax(key), "#unf|%s", na)
	new n
	if (nvault_lookup(g_Vault, key, val, charsmax(val), ts))
	{
		parse(val, day, charsmax(day), cnt, charsmax(cnt))
		if (str_to_num(day) == today())
			n = str_to_num(cnt)
	}
	n++
	nvault_set(g_Vault, key, fmt("%d %d", today(), n))
	if (n >= 3 && toward_zero(g_Aff[bot][you], 10) <= -3)
		unfriend(bot, you, why)
}

unfriend(bot, you, const why[])
{
	new f = friend_of(bot)
	if (f < 0)
		return
	new name[32]
	copy(name, charsmax(name), g_FrName[f])
	friend_event(fmt("unfriend|%s|%s|%d", name, why, get_systime()))
	friends_load()
	log_amx("[gm_people] friend %s unfriended you (%s)", name, why)
	// it says why, once
	new sec[32]
	formatex(sec, charsmax(sec), "friend_unfriend_%s", why)
	if (g_NoBotchat || !LibraryExists("gm_botchat", LibType_Library) || !botchat_say_now(bot, sec, you, false))
		engclient_cmd(bot, "say", equal(why, "tk") ? "ok im done. unfriended, enjoy teamkilling someone else" : "nah im done with u. unfriended")
}

friend_event(const line[])
{
	new path[160]
	get_datadir(path, charsmax(path))
	add(path, charsmax(path), "/gamemodes/friend_events.txt")
	new f = fopen(path, "at")
	if (!f)
	{
		log_amx("[gm_people] can't write %s", path)
		return
	}
	fprintf(f, "%s^n", line)
	fclose(f)
}

// "/friend <name>" (say, say_team) and "friend <name>" in the console
public cmd_say(id)
{
	new msg[96]
	read_args(msg, charsmax(msg))
	remove_quotes(msg)
	trim(msg)
	if (!equali(msg, "/friend", 7) || (msg[7] && msg[7] != ' '))
		return PLUGIN_CONTINUE
	friend_cmd(id, msg[7])
	return PLUGIN_HANDLED
}

public cmd_friend(id)
{
	new arg[64]
	read_args(arg, charsmax(arg))
	trim(arg)
	remove_quotes(arg)
	friend_cmd(id, arg)
	return PLUGIN_HANDLED
}

// gm_friend <name>: as if "you" said /friend <name> (a bench server; answers on the console)
public cmd_friend_srv()
{
	new arg[64]
	read_args(arg, charsmax(arg))
	trim(arg)
	remove_quotes(arg)
	new you = lsf_you()
	if (!you)
	{
		server_print("[gm_people] nobody is ^"you^" (gm_friends_you)")
		return PLUGIN_HANDLED
	}
	friend_cmd(you, arg, true)
	return PLUGIN_HANDLED
}

friend_say(id, bool:console, const key[], const name[] = "")
{
	if (console)
		server_print("[gm_people] %L", LANG_SERVER, key, name)
	else
		client_print(id, print_chat, "%L", id, key, name)
}

friend_cmd(id, const what[], bool:console = false)
{
	if (id != lsf_you())
	{
		friend_say(id, console, "PPL_FRIEND_ONLY_YOU")
		return
	}
	new want[32]
	copy(want, charsmax(want), what)
	trim(want)
	if (!want[0])
	{
		friend_say(id, console, "PPL_FRIEND_USAGE")
		return
	}
	// the bot: its name exactly (without a clan tag, any case), else the first that has it in it
	new bot, name[32], bare[32]
	for (new pass = 0; pass < 2 && !bot; pass++)
		for (new i = 1; i <= MaxClients && !bot; i++)
		{
			if (i == id || !is_user_connected(i) || !is_user_bot(i) || is_user_hltv(i))
				continue
			get_user_name(i, name, charsmax(name))
			lsf_bare(name, bare, charsmax(bare))
			if ((pass == 0 && equali(bare, want)) || (pass == 1 && containi(bare, want) != -1))
				bot = i
		}
	if (!bot)
	{
		friend_say(id, console, "PPL_FRIEND_NONE", want)
		return
	}
	// its own name (a renamed newcomer's real one; "Dave#2" stays Dave)
	new real[40]
	memory_name(bot, real, charsmax(real))
	new hash = contain(real, "#")
	if (hash > 0)
		real[hash] = 0
	lsf_clean(real)
	if (is_friend_id(bot))
	{
		friend_say(id, console, "PPL_FRIEND_ALREADY", real)
		return
	}
	friends_fresh()
	if (g_FrCount >= LSF_MAX)
	{
		friend_say(id, console, "PPL_FRIEND_FULL")
		return
	}
	new arch[32], traits[PERSON_TRAITS]
	if (person(bot))
	{
		copy(arch, charsmax(arch), g_ArchName[g_Arch[bot]])
		person_traits(bot, traits, charsmax(traits))
	}
	else
		copy(arch, charsmax(arch), "-")
	friend_event(fmt("add|%s|%s|%s|%d", real, arch, traits, get_systime()))
	friends_load()
	log_amx("[gm_people] /friend %s", real)
	friend_say(id, console, "PPL_FRIEND_ADDED", real)
	// it likes you already (rel 3, as any friend's first time) and says so
	if (memory(bot, id))
		friend_first(bot, id)
	if (!g_NoBotchat && LibraryExists("gm_botchat", LibType_Library))
		botchat_say_now(bot, "friend_added", id, false)
}

// Who a bot is, as a [people] line's traits: every trait, both hobbies, and the aim, reflexes,
// aggression and teamwork it plays by (a fixed person's own; else from how good it plays)
person_traits(id, out[], len)
{
	out[0] = 0
	new val[16]
	for (new t = 0; t < T_COUNT; t++)
	{
		value_name(TRAIT_VALUES[t], g_Trait[id][t], val, charsmax(val))
		add(out, len, fmt("%s%s=%s", out[0] ? " " : "", TRAIT_NAME[t], val))
	}
	for (new k = 0; k < 2; k++)
		if (g_Hobby[id][k] >= 0)
		{
			hobby_name(g_Hobby[id][k], val, charsmax(val))
			add(out, len, fmt(" hobby=%s", val))
		}
	static const LEVEL[] = { 30, 50, 65, 80 }
	new level = (!g_NoHbLevel && LibraryExists("gm_humanbots", LibType_Library)) ? hb_bot_level(id) : -1
	if (level < 0 || level > 3)
		level = clamp(g_Trait[id][T_SKILL], 0, 3)
	new h = name_seed(g_For[id])
	new aim = clamp(LEVEL[level] + h % 17 - 8, 5, 99), reflexes = clamp(LEVEL[level] + (h / 17) % 17 - 8, 5, 99)
	new f = g_FixOf[id]
	if (f >= 0 && g_FixAim[f] >= 0)
		aim = g_FixAim[f]
	if (f >= 0 && g_FixReflex[f] >= 0)
		reflexes = g_FixReflex[f]
	new Float:aggr, Float:team, style
	aggr_team(id, aggr, team, style)
	add(out, len, fmt(" aim=%d reflexes=%d aggression=%d teamwork=%d", aim, reflexes,
		clamp(floatround(aggr * 100.0), 0, 100), clamp(floatround(team * 100.0), 0, 100)))
	// (a rated grenade user keeps its rating; nobody else gets one made up)
	if (person_utility(id) >= 0)
		add(out, len, fmt(" utility=%d", person_utility(id)))
}

// ---- last_game.ini ------------------------------------------------------------------------

public ev_round_end()
{
	write_last_game()
	write_played(false)
	write_memories()
}

// A player's line: name|archetype|traits|kills|deaths|rel|fam|bot|friend (rel and fam: what
// that bot thinks of you)
bool:player_line(id, you, out[], len)
{
	if (!is_user_connected(id) || id == you || is_user_hltv(id))
		return false
	new name[40], arch[32], traits[PERSON_TRAITS], rel, fam
	new bool:bot = bool:is_user_bot(id)
	if (bot)
	{
		memory_name(id, name, charsmax(name))
		new hash = contain(name, "#")
		if (hash > 0)
			name[hash] = 0
	}
	else
		get_user_name(id, name, charsmax(name))
	lsf_clean(name)
	copy(arch, charsmax(arch), "-")
	if (bot && person(id))
	{
		copy(arch, charsmax(arch), g_ArchName[g_Arch[id]])
		person_traits(id, traits, charsmax(traits))
	}
	if (bot && you && memory(id, you))
	{
		rel = toward_zero(g_Aff[id][you], 10)
		fam = g_Fam[id][you]
	}
	formatex(out, len, "%s|%s|%s|%d|%d|%d|%d|%d|%d", name, arch, traits, get_user_frags(id), get_user_deaths(id), rel, fam,
		bot ? 1 : 0, is_friend_id(id) ? 1 : 0)
	return true
}

remember_gone(id)
{
	new you = lsf_you()
	if (!you || id == you || !is_user_connected(id))
		return
	new line[LAST_LINE], name[32], bare[32]
	if (!player_line(id, you, line, charsmax(line)))
		return
	get_user_name(id, name, charsmax(name))
	lsf_bare(name, bare, charsmax(bare))
	TrieSetString(g_Gone, bare, line)
}

write_last_game()
{
	new you = lsf_you()
	if (!you)
		return
	new path[160], tmp[168], mode[32]
	get_datadir(path, charsmax(path))
	add(path, charsmax(path), "/gamemodes/current.txt")
	new f = fopen(path, "rt")
	if (f)
	{
		fgets(f, mode, charsmax(mode))
		trim(mode)
		fclose(f)
	}
	get_datadir(path, charsmax(path))
	add(path, charsmax(path), "/gamemodes/last_game.ini")
	formatex(tmp, charsmax(tmp), "%s.part", path)
	f = fopen(tmp, "wt")
	if (!f)
		return
	new map[32], line[LAST_LINE], name[32], bare[32]
	get_mapname(map, charsmax(map))
	fprintf(f, "map=%s^nmode=%s^nwhen=%d^n", map, mode, get_systime())
	// (a Career match's: its people are the career's, so the app's Played with leaves it out)
	new career[48]
	get_localinfo("ls_career", career, charsmax(career))
	if (career[0])
		fprintf(f, "career=%s^n", career)
	fprintf(f, "[players]^n")
	fprintf(f, "; name|archetype|traits with aim= reflexes= aggression= teamwork=|kills|deaths|rel|fam|bot|friend^n")
	new Trie:here = TrieCreate()
	for (new id = 1; id <= MaxClients; id++)
		if (player_line(id, you, line, charsmax(line)))
		{
			fprintf(f, "%s^n", line)
			get_user_name(id, name, charsmax(name))
			lsf_bare(name, bare, charsmax(bare))
			TrieSetCell(here, bare, 1)
		}
	// and the ones who left (as they were then)
	new TrieIter:it = TrieIterCreate(g_Gone)
	while (!TrieIterEnded(it))
	{
		TrieIterGetKey(it, bare, charsmax(bare))
		if (!TrieKeyExists(here, bare) && TrieIterGetString(it, line, charsmax(line)))
			fprintf(f, "%s^n", line)
		TrieIterNext(it)
	}
	TrieIterDestroy(it)
	TrieDestroy(here)
	fclose(f)
	if (file_exists(path))
		delete_file(path)
	rename_file(tmp, path, 1)
}

// ---- people_played.txt: who each bot regular was when you last played with them ---------------
// For the app's Bot people > Played with: what the game really played them as (the kind it kept for
// the name, this lobby's lean, gm_humanbots' level), so a named bot made from them starts from exactly
// that. Written with last_game.ini (each round's end and the map's) while you're in the game, for
// every bot in it and the ones who left; not in a Career match (a career keeps its own people), nor
// with plain bots (the Original bot style, a Tour of Duty mission). Each one's line is replaced in
// place; the rest stay as they were, at most PLAYED_MAX of them and none older than PLAYED_DAYS.
// Who a bot is stays worked out as always (the kind kept for the name, the rest from it and the
// lobby): this is a record of it, not something the game reads back.
//   v=1
//   [bots]
//   name|when (unix)|games (maps together)|archetype|traits
// traits: a [people] line's (person_traits: every trait, hobby= twice, aim= reflexes= aggression=
// teamwork=, utility= when rated) and sex=man|woman, named=1 for a [people] person, voice= and
// micspam= when a [people] line chose them. A reader skips words it doesn't know and takes a line
// with fewer fields as far as it goes; a later version adds words or fields after these.

// A bot as people_played.txt has it: its name (memory_name's, no "#2") and "archetype|traits"
bool:played_entry(id, name[], nlen, out[], len)
{
	if (!is_user_connected(id) || !is_user_bot(id) || !mem_bot(id) || is_user_hltv(id) || plain_bots() || !person(id))
		return false
	new career[8]
	get_localinfo("ls_career", career, charsmax(career))
	if (career[0])
		return false
	memory_name(id, name, nlen)
	// (a second bot with the same name, "Dave#2", isn't a regular of its own)
	if (!name[0] || contain(name, "#") >= 0)
		return false
	lsf_clean(name)
	new traits[PERSON_TRAITS]
	person_traits(id, traits, charsmax(traits))
	formatex(out, len, "%s|%s sex=%s", g_ArchName[g_Arch[id]], traits, g_Woman[id] ? "woman" : "man")
	new f = g_FixOf[id]
	if (f >= 0)
	{
		add(out, len, " named=1")
		if (g_FixVoice[f][0])
			add(out, len, fmt(" voice=%s", g_FixVoice[f]))
		if (g_FixSpam[f] >= 0 && g_FixSpam[f] <= 2)
			add(out, len, fmt(" micspam=%s", g_FixSpam[f] == 0 ? "never" : g_FixSpam[f] == 1 ? "music" : "sound"))
	}
	return true
}

// A bot leaving: kept for the file as it was when it left
played_gone(id)
{
	if (!lsf_you())
		return
	static val[PLAYED_LINE]
	new name[32]
	if (played_entry(id, name, charsmax(name), val, charsmax(val)))
		TrieSetString(g_PlayedGone, name, fmt("%d|%s", get_systime(), val))
}

// people_played.txt again when someone in this game is new to it or plays as someone else now (or
// always: the map's end)
write_played(bool:always)
{
	if (!lsf_you())
		return
	new Trie:fresh = TrieCreate()
	// (static: long lines, and nothing here calls itself)
	static val[PLAYED_LINE], was[PLAYED_LINE]
	new name[32]
	new now = get_systime()
	for (new id = 1; id <= MaxClients; id++)
		if (played_entry(id, name, charsmax(name), val, charsmax(val)))
			TrieSetString(fresh, name, fmt("%d|%s", now, val))
	new TrieIter:it = TrieIterCreate(g_PlayedGone)
	while (!TrieIterEnded(it))
	{
		TrieIterGetKey(it, name, charsmax(name))
		if (!TrieKeyExists(fresh, name) && TrieIterGetString(it, val, charsmax(val)))
			TrieSetString(fresh, name, val)
		TrieIterNext(it)
	}
	TrieIterDestroy(it)
	new bool:changed = always
	it = TrieIterCreate(fresh)
	while (!changed && !TrieIterEnded(it))
	{
		TrieIterGetKey(it, name, charsmax(name))
		TrieIterGetString(it, val, charsmax(val))
		changed = !TrieGetString(g_PlayedWrote, name, was, charsmax(was)) || !equal(was, val[contain(val, "|") + 1])
		TrieIterNext(it)
	}
	TrieIterDestroy(it)
	if (changed && TrieGetSize(fresh))
	{
		new path[160]
		get_datadir(path, charsmax(path))
		add(path, charsmax(path), PLAYED_FILE)
		if (played_merge(path, fresh, g_PlayedBase, now))
		{
			it = TrieIterCreate(fresh)
			while (!TrieIterEnded(it))
			{
				TrieIterGetKey(it, name, charsmax(name))
				TrieIterGetString(it, val, charsmax(val))
				TrieSetString(g_PlayedWrote, name, val[contain(val, "|") + 1])
				TrieIterNext(it)
			}
			TrieIterDestroy(it)
		}
	}
	TrieDestroy(fresh)
}

// Writes the file at path: everyone in fresh (name -> "when|archetype|traits") first, their games
// together one more than before this map (base: name -> games before it, filled in from the file the
// first time), then the file's other lines as they were, to PLAYED_MAX and none older than PLAYED_DAYS
bool:played_merge(const path[], Trie:fresh, Trie:base, now)
{
	static line[PLAYED_LINE], val[PLAYED_LINE]
	new name[32], num[16], bool:inBots
	new old = fopen(path, "rt")
	if (old)
	{
		while (fgets(old, line, charsmax(line)))
		{
			trim(line)
			if (line[0] == '[')
				inBots = bool:equal(line, "[bots]")
			else if (inBots && line[0] && line[0] != ';')
			{
				field_n(line, 0, name, charsmax(name))
				if (name[0] && TrieKeyExists(fresh, name) && !TrieKeyExists(base, name))
				{
					field_n(line, 2, num, charsmax(num))
					TrieSetCell(base, name, max(str_to_num(num), 0))
				}
			}
		}
		fclose(old)
	}
	new tmp[168]
	formatex(tmp, charsmax(tmp), "%s.part", path)
	new f = fopen(tmp, "wt")
	if (!f)
		return false
	fprintf(f, "; Written by Loner-Strike (gm_people): who each bot regular was when you last played with them. The app reads it; don't edit.^n")
	fprintf(f, "v=%d^n[bots]^n; name|when|games|archetype|traits (as a [people] line's, with sex= and named=1)^n", PLAYED_VERSION)
	new n, games
	new TrieIter:it = TrieIterCreate(fresh)
	while (!TrieIterEnded(it) && n < PLAYED_MAX)
	{
		TrieIterGetKey(it, name, charsmax(name))
		TrieIterGetString(it, val, charsmax(val))
		if (!TrieGetCell(base, name, games))
		{
			games = 0
			TrieSetCell(base, name, 0)
		}
		new bar = contain(val, "|")
		if (bar > 0)
		{
			val[bar] = 0
			fprintf(f, "%s|%s|%d|%s^n", name, val, games + 1, val[bar + 1])
			n++
		}
		TrieIterNext(it)
	}
	TrieIterDestroy(it)
	old = fopen(path, "rt")
	if (old)
	{
		inBots = false
		new oldest = now - PLAYED_DAYS * 86400
		while (n < PLAYED_MAX && fgets(old, line, charsmax(line)))
		{
			trim(line)
			if (line[0] == '[')
				inBots = bool:equal(line, "[bots]")
			else if (inBots && line[0] && line[0] != ';')
			{
				field_n(line, 0, name, charsmax(name))
				field_n(line, 1, num, charsmax(num))
				if (name[0] && !TrieKeyExists(fresh, name) && str_to_num(num) >= oldest)
				{
					fprintf(f, "%s^n", line)
					n++
				}
			}
		}
		fclose(old)
	}
	fclose(f)
	if (file_exists(path))
		delete_file(path)
	rename_file(tmp, path, 1)
	return true
}

// ---- moments and nicknames (memory step 1, BEYOND-CAREER.md section 2) -----------------------
// What a bot remembers of a person (b is never a bot) beyond the numbers: up to 3 moments (a
// clutch together, you trading its death, it knifing you, your teamkill on it, you knifing it,
// you being rude to it) and a nickname it gave you. Kept in the vault next to the numbers
// ("m|<bot>|<person>"), local only. Each moment fades: a good one lasts 14 + 7 x its strength
// days, a bad one 4 + 3 x (bad memories fade faster: the user's pick); one that happens again
// gets stronger and lasts from then. The story keeps where and when it first happened.
// gm_memory 0 turns it off: nothing new is remembered and nothing is brought up (what's saved
// stays until cleared). The app's switch: Bots > Bots remember you.
// memories.txt (data/gamemodes, written here): what bots remember about you, for the app.
// memory_forget.txt (the app writes it): "all|<unix>" or "bot|<name>|<unix>": forgotten here
// (everything from before that time), at map start and before memories.txt is written;
// "moment|<bot>|<kind>|<first>|<unix>": that one moment (the app's "What bots remember" page),
// kept as "#mdel|<bot>|<kind>|<first>" in the vault so it never comes back.

// A bot that only stands in for a person on a test bench (gm_memory_bench "<name>"), else a bot
bool:mem_bot(id)
{
	if (!is_user_bot(id))
		return false
	new bench[32], name[32]
	get_cvar_string("gm_memory_bench", bench, charsmax(bench))
	if (!bench[0])
		return true
	get_user_name(id, name, charsmax(name))
	return !equali(name, bench)
}

bool:memory_on()
{
	return g_pMemory && get_pcvar_num(g_pMemory) != 0
}

bool:mom_good(kind)
{
	return kind >= MK_CLUTCH && kind < MK_TK
}

mom_life_days(kind, str)
{
	return mom_good(kind) ? 14 + 7 * str : 4 + 3 * str
}

mom_until(a, b, k)
{
	return g_MomLast[a][b][k] + mom_life_days(g_MomKind[a][b][k], g_MomStr[a][b][k]) * 86400
}

mom_kind_index(const name[])
{
	for (new k = 1; k < MK_COUNT; k++)
		if (equal(name, MK_NAME[k]))
			return k
	return MK_NONE
}

// The clear time for this bot's memories: memory_forget.txt's "all", or its own "bot|" line
mom_cleared(const botName[])
{
	new t = g_ClearAll
	if (g_Vault != INVALID_HANDLE)
	{
		new val[16], ts, low[40]
		copy(low, charsmax(low), botName)
		strtolower(low)
		if (nvault_lookup(g_Vault, fmt("#mclr|%s", low), val, charsmax(val), ts))
			t = max(t, str_to_num(val))
	}
	return t
}

// One moment the app's page deleted (memory_forget.txt "moment|...")
bool:mom_deleted(const botName[], const kind[], first)
{
	if (g_Vault == INVALID_HANDLE)
		return false
	new val[8], ts, low[40]
	copy(low, charsmax(low), botName)
	strtolower(low)
	return bool:nvault_lookup(g_Vault, fmt("#mdel|%s|%s|%d", low, kind, first), val, charsmax(val), ts)
}

mom_reset(a, b)
{
	for (new k = 0; k < MOM_MAX; k++)
	{
		g_MomKind[a][b][k] = MK_NONE
		g_MomMap[a][b][k][0] = 0
	}
	g_Nick[a][b][0] = 0
	g_NickKind[a][b] = g_NickTime[a][b] = 0
	g_MomPick[a][b] = -1
}

// Loads bot a's moments about person b (true when they can have some)
bool:moments(a, b)
{
	if (a < 1 || a > MaxClients || b < 1 || b > MaxClients || a == b || g_Vault == INVALID_HANDLE)
		return false
	if (!is_user_connected(a) || !mem_bot(a) || !is_user_connected(b) || mem_bot(b) || is_user_hltv(b))
		return false
	if (g_MomLoaded[a][b])
		return true
	g_MomLoaded[a][b] = true
	g_MomDirty[a][b] = false
	mom_reset(a, b)
	new key[96], val[256], ts, na[32], nb[40]
	memory_name(a, na, charsmax(na))
	memory_name(b, nb, charsmax(nb))
	formatex(key, charsmax(key), "m|%s|%s", na, nb)
	if (!nvault_lookup(g_Vault, key, val, charsmax(val), ts))
		return true
	// <nickname or -> <its kind> <when given> then kind,map,first,last,strength,detail each
	new cleared = mom_cleared(na), now = get_systime()
	new tok[64], pos, n
	new f[6][24]
	for (new i = 0; next_word(val, pos, tok, charsmax(tok)); i++)
	{
		if (i == 0)
		{
			if (!equal(tok, "-"))
			{
				copy(g_Nick[a][b], charsmax(g_Nick[][]), tok)
				replace_all(g_Nick[a][b], charsmax(g_Nick[][]), "+", " ")
			}
			continue
		}
		if (i == 1)
		{
			g_NickKind[a][b] = str_to_num(tok)
			continue
		}
		if (i == 2)
		{
			g_NickTime[a][b] = str_to_num(tok)
			continue
		}
		if (n >= MOM_MAX)
			break
		if (explode_string(tok, ",", f, sizeof f, charsmax(f[])) != 6)
			continue
		new kind = mom_kind_index(f[0])
		if (kind == MK_NONE)
			continue
		g_MomKind[a][b][n] = kind
		copy(g_MomMap[a][b][n], charsmax(g_MomMap[][][]), f[1])
		g_MomFirst[a][b][n] = str_to_num(f[2])
		g_MomLast[a][b][n] = str_to_num(f[3])
		g_MomStr[a][b][n] = clamp(str_to_num(f[4]), 1, 5)
		g_MomDetail[a][b][n] = str_to_num(f[5])
		// (faded, cleared since, or that one deleted on the app's page: forgotten)
		if (mom_until(a, b, n) <= now || g_MomFirst[a][b][n] <= cleared || mom_deleted(na, f[0], g_MomFirst[a][b][n]))
		{
			g_MomKind[a][b][n] = MK_NONE
			g_MomDirty[a][b] = true
			continue
		}
		n++
	}
	if (g_Nick[a][b][0] && (g_NickTime[a][b] <= cleared || !nick_holds(a, b)))
	{
		g_Nick[a][b][0] = 0
		g_NickKind[a][b] = 0
		g_MomDirty[a][b] = true
	}
	return true
}

// A nickname from a bad moment lasts only while that moment does (one from a good moment or
// from your name stays)
bool:nick_holds(a, b)
{
	if (!g_NickKind[a][b] || mom_good(g_NickKind[a][b]))
		return true
	for (new k = 0; k < MOM_MAX; k++)
		if (g_MomKind[a][b][k] == g_NickKind[a][b])
			return true
	return false
}

save_moments(a, b)
{
	if (!g_MomLoaded[a][b] || !g_MomDirty[a][b] || g_Vault == INVALID_HANDLE)
		return
	g_MomDirty[a][b] = false
	new key[96], val[256], na[32], nb[40]
	memory_name(a, na, charsmax(na))
	memory_name(b, nb, charsmax(nb))
	formatex(key, charsmax(key), "m|%s|%s", na, nb)
	new nick[24], any
	copy(nick, charsmax(nick), g_Nick[a][b][0] ? g_Nick[a][b] : "-")
	replace_all(nick, charsmax(nick), " ", "+")
	formatex(val, charsmax(val), "%s %d %d", nick, g_NickKind[a][b], g_NickTime[a][b])
	any = g_Nick[a][b][0] != 0
	for (new k = 0; k < MOM_MAX; k++)
	{
		if (g_MomKind[a][b][k] == MK_NONE)
			continue
		any = true
		add(val, charsmax(val), fmt(" %s,%s,%d,%d,%d,%d", MK_NAME[g_MomKind[a][b][k]], g_MomMap[a][b][k], g_MomFirst[a][b][k],
			g_MomLast[a][b][k], g_MomStr[a][b][k], g_MomDetail[a][b][k]))
	}
	if (any)
		nvault_set(g_Vault, key, val)
	else
		nvault_remove(g_Vault, key)
}

// The strongest moment (-1 none): the strongest, then the newest
mom_strongest(a, b, kind = MK_NONE)
{
	new best = -1
	for (new k = 0; k < MOM_MAX; k++)
	{
		if (g_MomKind[a][b][k] == MK_NONE || (kind != MK_NONE && g_MomKind[a][b][k] != kind))
			continue
		if (best < 0 || g_MomStr[a][b][k] > g_MomStr[a][b][best]
			|| (g_MomStr[a][b][k] == g_MomStr[a][b][best] && g_MomLast[a][b][k] > g_MomLast[a][b][best]))
			best = k
	}
	return best
}

mom_count(a, b, good = -1)
{
	new n
	for (new k = 0; k < MOM_MAX; k++)
		if (g_MomKind[a][b][k] != MK_NONE && (good < 0 || mom_good(g_MomKind[a][b][k]) == bool:good))
			n++
	return n
}

// The moment a line is about: the picked one, else the strongest
mom_current(a, b)
{
	new p = g_MomPick[a][b]
	if (p >= 0 && p < MOM_MAX && g_MomKind[a][b][p] != MK_NONE)
		return p
	return mom_strongest(a, b)
}

// Bot a remembers this about person b. Once a map each kind; the same kind again makes it
// stronger (where and when it first happened stay the story). Returns the moment's slot (-1 none)
mom_add(a, b, kind, str, detail = 0)
{
	if (!memory_on() || !moments(a, b))
		return -1
	if (g_MomAdded[a][b] & (1 << kind))
		return -1
	g_MomAdded[a][b] |= (1 << kind)
	new now = get_systime(), map[24]
	get_mapname(map, charsmax(map))
	new k = mom_strongest(a, b, kind)
	if (k >= 0)
	{
		// again: the old story, told before it's made stronger ("again?? like dust2")
		if (now - g_MomFirst[a][b][k] >= 3600)
			mom_again(a, b, k)
		g_MomStr[a][b][k] = min(max(g_MomStr[a][b][k], str) + 1, 5)
		g_MomLast[a][b][k] = now
		g_MomDetail[a][b][k] = max(g_MomDetail[a][b][k], detail)
	}
	else
	{
		// a free slot, else the one that would fade first (if it fades before this one would)
		for (new s = 0; s < MOM_MAX && k < 0; s++)
			if (g_MomKind[a][b][s] == MK_NONE)
				k = s
		if (k < 0)
		{
			new soonest = -1
			for (new s = 0; s < MOM_MAX; s++)
				if (soonest < 0 || mom_until(a, b, s) < mom_until(a, b, soonest))
					soonest = s
			if (mom_until(a, b, soonest) >= now + mom_life_days(kind, str) * 86400)
				return -1
			k = soonest
		}
		g_MomKind[a][b][k] = kind
		copy(g_MomMap[a][b][k], charsmax(g_MomMap[][][]), map)
		g_MomFirst[a][b][k] = g_MomLast[a][b][k] = now
		g_MomStr[a][b][k] = clamp(str, 1, 5)
		g_MomDetail[a][b][k] = detail
	}
	g_MomDirty[a][b] = true
	nick_maybe(a, b)
	new name[32]
	get_user_name(a, name, charsmax(name))
	log_amx("[people] %s remembers %s (strength %d, %s)", name, MK_NAME[kind], g_MomStr[a][b][k], g_Nick[a][b][0] ? g_Nick[a][b] : "no nickname")
	if (b == lsf_you())
		write_memories()
	return k
}

// Same thing again, from an earlier day: the bot may bring it up ("memory_again_<kind>" lines)
mom_again(a, b, k)
{
	if (g_NoBotchat || g_MomSaid[a] || g_MomSaidMap >= 4)
		return
	g_MomPick[a][b] = k
	if (botchat_say(a, fmt("memory_again_%s", MK_NAME[g_MomKind[a][b][k]]), b, friend_pair(a, b) ? 1.0 : 0.7))
	{
		g_MomSaid[a] = 1
		g_MomSaidMap++
	}
}

// A nickname, once they've something to go on: a strong moment, or a few days together. From the
// strongest moment's kind (a good one replaces one from a bad moment), else from the person's name
nick_maybe(a, b)
{
	new k = mom_strongest(a, b)
	new kind = k >= 0 ? g_MomKind[a][b][k] : MK_NONE
	if (g_Nick[a][b][0] && (kind == MK_NONE || !mom_good(kind) || mom_good(g_NickKind[a][b]) || g_NickKind[a][b] == MK_NONE))
		return
	if (kind == MK_NONE || g_MomStr[a][b][k] < 2)
	{
		if (g_Nick[a][b][0] || !memory(a, b) || g_Fam[a][b] < 3)
			return
		kind = MK_NONE
	}
	if (g_Nick[a][b][0] && !(mom_good(kind) && g_MomStr[a][b][k] >= 3))
		return
	static const NK[MK_COUNT][] = { "", "clutch god|mr clutch|1v%d guy|%s hero", "bodyguard|my guy|wingman", "free kill|knife bait|snack",
		"reliable|good for it|trusty", "tk guy|teamkiller|friendly fire", "knife guy|stabby|ninja", "sunshine|mr nice guy|potty mouth",
		"all talk|flake|mr promises" }
	new na[32], nb[40]
	memory_name(a, na, charsmax(na))
	memory_name(b, nb, charsmax(nb))
	new seed = name_seed(fmt("%s|%s", na, nb))
	new nick[24]
	if (kind == MK_NONE)
	{
		// the start of their name, lowercase ("dave" for Dave_1337)
		new name[32]
		get_user_name(b, name, charsmax(name))
		bare_name(name, nick, charsmax(nick))
		new l = 0
		while (nick[l] && (isalpha(nick[l]) || (l > 0 && isdigit(nick[l]))))
			l++
		if (l < 3)
			return
		nick[min(l, 5)] = 0
		strtolower(nick)
	}
	else
	{
		new opts[4][20]
		new n = explode_string(NK[kind], "|", opts, sizeof opts, charsmax(opts[]))
		copy(nick, charsmax(nick), opts[abs(seed) % n])
		if (contain(nick, "%d") != -1)
			formatex(nick, charsmax(nick), opts[abs(seed) % n], max(g_MomDetail[a][b][k], 2))
		else if (contain(nick, "%s") != -1)
		{
			new map[24]
			copy(map, charsmax(map), g_MomMap[a][b][k])
			new u = contain(map, "_")
			if (u >= 0)
				copy(map, charsmax(map), map[u + 1])
			formatex(nick, charsmax(nick), opts[abs(seed) % n], map)
		}
	}
	copy(g_Nick[a][b], charsmax(g_Nick[][]), nick)
	g_NickKind[a][b] = kind
	g_NickTime[a][b] = get_systime()
	g_MomDirty[a][b] = true
}

// ---- what happens in a round ----

public ev_round_start_mom()
{
	g_ClutchWho[1] = g_ClutchWho[2] = 0
	g_ClutchVs[1] = g_ClutchVs[2] = 0
}

mom_death(killer, victim, const weapon[])
{
	if (!memory_on())
		return
	new bool:team = get_user_team(killer) == get_user_team(victim)
	new bool:knife = bool:equal(weapon, "knife")
	if (mem_bot(victim) && !mem_bot(killer))
	{
		if (team)
			mom_add(victim, killer, MK_TK, 2)
		else if (knife)
			mom_add(victim, killer, MK_KNIFED, 2)
	}
	else if (mem_bot(killer) && !mem_bot(victim) && !team && knife)
		mom_add(killer, victim, MK_KNIFE, 2)
	// you killed the one who just killed a bot on your side: it remembers the trade (now and then)
	if (!team && !mem_bot(killer))
	{
		new Float:now = get_gametime()
		for (new b = 1; b <= MaxClients; b++)
			if (b != killer && g_KilledBy[b] == victim && now - g_KilledAt[b] <= 5.0 && is_user_connected(b) && mem_bot(b)
				&& get_user_team(b) == get_user_team(killer) && random_num(1, 100) <= 30)
				mom_add(b, killer, MK_TRADE, 1)
	}
	g_KilledBy[victim] = killer
	g_KilledAt[victim] = get_gametime()
	clutch_check()
}

// Each team's last one standing: a person facing two or more is in a clutch
clutch_check()
{
	for (new t = 1; t <= 2; t++)
	{
		if (g_ClutchWho[t])
			continue
		new alive, last, them
		for (new i = 1; i <= MaxClients; i++)
		{
			if (!is_user_alive(i))
				continue
			new it = get_user_team(i)
			if (it == t)
			{
				alive++
				last = i
			}
			else if (it == 3 - t)
				them++
		}
		if (alive == 1 && them >= 2 && !mem_bot(last))
		{
			g_ClutchWho[t] = last
			g_ClutchVs[t] = them
		}
	}
}

public ev_win_t()
{
	clutch_won(1)
}

public ev_win_ct()
{
	clutch_won(2)
}

// Won the round from a clutch, still standing: every bot on the side remembers it
clutch_won(t)
{
	new who = g_ClutchWho[t], vs = g_ClutchVs[t]
	g_ClutchWho[1] = g_ClutchWho[2] = 0
	if (!memory_on() || !who || !is_user_alive(who) || get_user_team(who) != t)
		return
	for (new b = 1; b <= MaxClients; b++)
		if (b != who && is_user_connected(b) && mem_bot(b) && get_user_team(b) == t)
			mom_add(b, who, MK_CLUTCH, max(vs - 1, 1), vs)
}

// gm_memory_add <bot> <kind> [detail] [days ago]: the bot remembers this about you (test bench;
// days ago backdates it, so "again" lines and fading can be seen)
public cmd_memory_add()
{
	new arg[32], kind[16], det[8], ago[8]
	read_argv(1, arg, charsmax(arg))
	read_argv(2, kind, charsmax(kind))
	read_argv(3, det, charsmax(det))
	read_argv(4, ago, charsmax(ago))
	new you = lsf_you(), bot, k = mom_kind_index(kind)
	for (new i = 1; i <= MaxClients && !bot; i++)
	{
		new n[32]
		if (is_user_connected(i))
			get_user_name(i, n, charsmax(n))
		if (n[0] && equali(n, arg))
			bot = i
	}
	if (!you || !bot || k == MK_NONE)
	{
		server_print("gm_memory_add <bot> <clutch|trade|knife|kept|tk|knifed|rude|broke> [detail] [days ago] (you: %d, bot: %d)", you, bot)
		return PLUGIN_HANDLED
	}
	g_MomAdded[bot][you] &= ~(1 << k)
	new slot = mom_add(bot, you, k, k == MK_CLUTCH ? max(str_to_num(det) - 1, 1) : 2, str_to_num(det))
	if (slot >= 0 && str_to_num(ago) > 0)
	{
		g_MomFirst[bot][you][slot] -= str_to_num(ago) * 86400
		g_MomLast[bot][you][slot] -= str_to_num(ago) * 86400
		g_MomDirty[bot][you] = true
		save_moments(bot, you)
		write_memories()
	}
	server_print("gm_memory_add: slot %d", slot)
	return PLUGIN_HANDLED
}

// gm_memory_show: what the bots here remember about you
public cmd_memory_show()
{
	new you = lsf_you()
	for (new a = 1; a <= MaxClients; a++)
	{
		if (!you || !is_user_connected(a) || !mem_bot(a) || !moments(a, you) || (!mom_count(a, you) && !g_Nick[a][you][0]))
			continue
		new name[32], text[200]
		get_user_name(a, name, charsmax(name))
		for (new k = 0; k < MOM_MAX; k++)
			if (g_MomKind[a][you][k] != MK_NONE)
				add(text, charsmax(text), fmt(" %s@%s s%d d%d %dd", MK_NAME[g_MomKind[a][you][k]], g_MomMap[a][you][k], g_MomStr[a][you][k],
					g_MomDetail[a][you][k], (get_systime() - g_MomFirst[a][you][k]) / 86400))
		server_print("[memory] %s: nick ^"%s^"%s", name, g_Nick[a][you], text)
	}
	return PLUGIN_HANDLED
}

// ---- the app's files ----

// The n-th "|" field of a line
field_n(const line[], n, out[], len)
{
	new pos
	out[0] = 0
	for (new i = 0; i <= n; i++)
	{
		if (i > 0 && !line[pos])
		{
			out[0] = 0
			return
		}
		pos = lsf_field(line, pos, out, len)
	}
}

// memory_forget.txt: what the app asked to be forgotten (the file is emptied once done)
apply_forget()
{
	new path[160]
	get_datadir(path, charsmax(path))
	add(path, charsmax(path), "/gamemodes/memory_forget.txt")
	if (!file_exists(path))
		return
	new f = fopen(path, "rt")
	if (!f)
		return
	new line[128], what[8], name[40], when[16]
	while (fgets(f, line, charsmax(line)))
	{
		trim(line)
		if (!line[0] || line[0] == ';')
			continue
		field_n(line, 0, what, charsmax(what))
		if (equal(what, "all"))
		{
			field_n(line, 1, when, charsmax(when))
			g_ClearAll = max(g_ClearAll, str_to_num(when))
			if (g_Vault != INVALID_HANDLE)
				nvault_set(g_Vault, "#mclr", fmt("%d", g_ClearAll))
			for (new a = 1; a <= MaxClients; a++)
				for (new b = 1; b <= MaxClients; b++)
				{
					if (g_MomLoaded[a][b])
					{
						mom_reset(a, b)
						g_MomDirty[a][b] = true
					}
					forget_numbers(a, b)
				}
		}
		else if (equal(what, "moment"))
		{
			new kind[12], first[16]
			field_n(line, 1, name, charsmax(name))
			field_n(line, 2, kind, charsmax(kind))
			field_n(line, 3, first, charsmax(first))
			new k = mom_kind_index(kind), t = str_to_num(first)
			if (!name[0] || k == MK_NONE || t <= 0 || g_Vault == INVALID_HANDLE)
				continue
			strtolower(name)
			nvault_set(g_Vault, fmt("#mdel|%s|%s|%d", name, kind, t), "1")
			for (new a = 1; a <= MaxClients; a++)
			{
				if (!is_user_connected(a) || !is_user_bot(a))
					continue
				new na[32]
				memory_name(a, na, charsmax(na))
				if (!equali(na, name))
					continue
				for (new b = 1; b <= MaxClients; b++)
				{
					if (!g_MomLoaded[a][b])
						continue
					for (new s = 0; s < MOM_MAX; s++)
						if (g_MomKind[a][b][s] == k && g_MomFirst[a][b][s] == t)
						{
							g_MomKind[a][b][s] = MK_NONE
							g_MomDirty[a][b] = true
						}
					if (g_Nick[a][b][0] && !nick_holds(a, b))
					{
						g_Nick[a][b][0] = 0
						g_NickKind[a][b] = 0
					}
				}
			}
		}
		else if (equal(what, "bot"))
		{
			field_n(line, 1, name, charsmax(name))
			field_n(line, 2, when, charsmax(when))
			if (!name[0] || g_Vault == INVALID_HANDLE)
				continue
			strtolower(name)
			nvault_set(g_Vault, fmt("#mclr|%s", name), when)
			for (new a = 1; a <= MaxClients; a++)
			{
				if (!is_user_connected(a) || !is_user_bot(a))
					continue
				new na[32]
				memory_name(a, na, charsmax(na))
				if (!equali(na, name))
					continue
				for (new b = 1; b <= MaxClients; b++)
				{
					if (g_MomLoaded[a][b])
					{
						mom_reset(a, b)
						g_MomDirty[a][b] = true
					}
					forget_numbers(a, b)
				}
			}
		}
	}
	fclose(f)
	delete_file(path)
	for (new a = 1; a <= MaxClients; a++)
		for (new b = 1; b <= MaxClients; b++)
			save_moments(a, b)
	log_amx("[people] forgot what the app asked (memory_forget.txt)")
}

// Forgot what bot a knew of person b (forget me, clear all): the numbers start over (saved as such)
forget_numbers(a, b)
{
	if (!g_MemLoaded[a][b] || !is_user_connected(b) || mem_bot(b))
		return
	g_Aff[a][b] = g_Fam[a][b] = g_Last[a][b] = g_PrevLast[a][b] = g_KillsOn[a][b] = g_DeathsBy[a][b] = 0
	g_TogDay[a][b] = g_TogSecs[a][b] = 0
	g_NoteSum[a][b] = 0
	g_MemDirty[a][b] = true
	friend_first(a, b)
}

// memories.txt: what the bots in this game remember about you, merged into what the file says of
// the others (a bot not here keeps its lines; one here with nothing left goes)
write_memories()
{
	new you = lsf_you()
	apply_forget()
	// (no "you" here now, as at a map change: the file as it was, less what's been forgotten)
	new bool:here_you = you && !mem_bot(you)
	new path[160], tmp[168], who[40]
	if (here_you)
		memory_name(you, who, charsmax(who))
	get_datadir(path, charsmax(path))
	add(path, charsmax(path), "/gamemodes/memories.txt")
	formatex(tmp, charsmax(tmp), "%s.part", path)
	new Trie:here = TrieCreate()
	new f = fopen(tmp, "wt")
	if (!f)
	{
		TrieDestroy(here)
		return
	}
	new line[400], na[32]
	if (!here_you)
	{
		// whose file it is
		new old = fopen(path, "rt")
		if (old)
		{
			while (fgets(old, line, charsmax(line)))
			{
				trim(line)
				if (equal(line, "you=", 4))
				{
					copy(who, charsmax(who), line[4])
					break
				}
			}
			fclose(old)
		}
		if (!who[0])
		{
			fclose(f)
			delete_file(tmp)
			TrieDestroy(here)
			return
		}
	}
	fprintf(f, "; Written by Loner-Strike (gm_people): what bots remember about you. The app reads it; don't edit.^n")
	fprintf(f, "you=%s^n[bots]^n; bot|nickname|kind:map:first:last:strength:detail:until,...|feeling:days:killed_you:you_killed:last_seen^n", who)
	for (new a = 1; a <= MaxClients && here_you; a++)
	{
		if (!is_user_connected(a) || !mem_bot(a) || !moments(a, you))
			continue
		memory_name(a, na, charsmax(na))
		TrieSetCell(here, na, 1)
		// (a bot listed for a day together too, with nothing else: the numbers are a memory as well)
		new bool:known = memory(a, you) && g_Fam[a][you] >= 1
		if (!g_Nick[a][you][0] && !mom_count(a, you) && !known)
			continue
		formatex(line, charsmax(line), "%s|%s|", na, g_Nick[a][you])
		new n
		for (new k = 0; k < MOM_MAX; k++)
		{
			if (g_MomKind[a][you][k] == MK_NONE)
				continue
			add(line, charsmax(line), fmt("%s%s:%s:%d:%d:%d:%d:%d", n++ ? "," : "", MK_NAME[g_MomKind[a][you][k]], g_MomMap[a][you][k],
				g_MomFirst[a][you][k], g_MomLast[a][you][k], g_MomStr[a][you][k], g_MomDetail[a][you][k], mom_until(a, you, k)))
		}
		if (g_MemLoaded[a][you])
			add(line, charsmax(line), fmt("|%d:%d:%d:%d:%d", g_Aff[a][you], g_Fam[a][you], g_KillsOn[a][you], g_DeathsBy[a][you], g_Last[a][you]))
		fprintf(f, "%s^n", line)
	}
	// the others, from the file as it was (same "you" only)
	new old = fopen(path, "rt")
	if (old)
	{
		new bool:same, bool:inBots
		while (fgets(old, line, charsmax(line)))
		{
			trim(line)
			if (equal(line, "you=", 4))
				same = bool:equal(line[4], who)
			else if (equal(line, "[bots]"))
				inBots = true
			else if (same && inBots && line[0] && line[0] != ';')
			{
				field_n(line, 0, na, charsmax(na))
				if (na[0] && !TrieKeyExists(here, na) && mom_cleared(na) < line_first(line))
					fprintf(f, "%s^n", line)
			}
		}
		fclose(old)
	}
	fclose(f)
	TrieDestroy(here)
	if (file_exists(path))
		delete_file(path)
	rename_file(tmp, path, 1)
}

// The newest first-time in a memories.txt line (0 for just a nickname): so a cleared bot's old line goes
line_first(const line[])
{
	new list[320], parts[MOM_MAX][80], f[8][24], newest
	field_n(line, 2, list, charsmax(list))
	new n = explode_string(list, ",", parts, sizeof parts, charsmax(parts[]))
	for (new i = 0; i < n; i++)
		if (explode_string(parts[i], ":", f, sizeof f, charsmax(f[])) >= 3)
			newest = max(newest, str_to_num(f[2]))
	// (just the numbers: the day it last saw you)
	if (!newest)
	{
		new nums[64]
		field_n(line, 3, nums, charsmax(nums))
		if (explode_string(nums, ":", f, sizeof f, charsmax(f[])) >= 5 && str_to_num(f[4]) > 0)
			newest = str_to_num(f[4]) * 86400 + 86399
	}
	return newest ? newest : get_systime()
}

// ---- natives for bot chat ----

// people_moments(bot, other): how many moments it remembers of them (0 with memory off)
public n_moments(plugin, params)
{
	new a = get_param(1), b = get_param(2)
	return (memory_on() && moments(a, b)) ? mom_count(a, b) : 0
}

// people_moment_pick(bot, other, const kind[]): the moment a line is about: the strongest of that
// kind ("" any); 1 if there is one (kind out-param: the picked one's name)
public n_moment_pick(plugin, params)
{
	new a = get_param(1), b = get_param(2), kind[16]
	get_string(3, kind, charsmax(kind))
	if (!memory_on() || !moments(a, b))
		return 0
	new k = mom_strongest(a, b, kind[0] ? mom_kind_index(kind) : MK_NONE)
	g_MomPick[a][b] = k
	return k >= 0 ? 1 : 0
}

// people_moment(bot, other, kind[], klen, map[], mlen, &days, &detail): the line's moment (the
// picked one, else the strongest): its kind, map, days since it first happened, detail (a clutch's
// 1vN); 0 when there's none
public n_moment(plugin, params)
{
	new a = get_param(1), b = get_param(2)
	if (!memory_on() || !moments(a, b))
		return 0
	new k = mom_current(a, b)
	if (k < 0)
		return 0
	set_string(3, MK_NAME[g_MomKind[a][b][k]], get_param(4))
	set_string(5, g_MomMap[a][b][k], get_param(6))
	set_param_byref(7, (get_systime() - g_MomFirst[a][b][k]) / 86400)
	set_param_byref(8, g_MomDetail[a][b][k])
	return 1
}

// people_nickname(bot, other, out[], len): what it calls them; 0 for none
public n_nickname(plugin, params)
{
	new a = get_param(1), b = get_param(2)
	if (!memory_on() || !moments(a, b) || !g_Nick[a][b][0])
		return 0
	set_string(3, g_Nick[a][b], get_param(4))
	return 1
}

// What a promise was about (a kept / broke moment's detail): 1 a drop
promise_word(detail)
{
	new w[16]
	copy(w, charsmax(w), detail == 1 ? "a drop" : "a promise")
	return w
}

// gm_memory_forget: what the app asked to be forgotten (memory_forget.txt), now, and memories.txt
// written again without it
public cmd_memory_forget()
{
	write_memories()
	return PLUGIN_HANDLED
}

// people_moment_add(bot, other, const kind[], detail): the bot remembers this about a person
// (gm_botchat: a promise kept or broken). Its slot, -1 when nothing's kept (memory off, a bot,
// once a map each kind)
public n_moment_add(plugin, params)
{
	new a = get_param(1), b = get_param(2), kind[16]
	get_string(3, kind, charsmax(kind))
	new k = mom_kind_index(kind)
	if (k == MK_NONE || !is_user_connected(a) || !mem_bot(a) || !is_user_connected(b) || mem_bot(b))
		return -1
	return mom_add(a, b, k, 2, get_param(4))
}

// people_memory_text(bot, other, out[], len): the 2 strongest moments in words for the chat model
// ("Dave clutched a 1v3 with you on inferno, 3 days ago; ..."), "" for none
public n_memory_text(plugin, params)
{
	new a = get_param(1), b = get_param(2), out[200]
	if (memory_on() && moments(a, b))
	{
		new used = -1
		for (new i = 0; i < 2; i++)
		{
			new best = -1
			for (new k = 0; k < MOM_MAX; k++)
				if (g_MomKind[a][b][k] != MK_NONE && k != used && (best < 0 || g_MomStr[a][b][k] > g_MomStr[a][b][best]
					|| (g_MomStr[a][b][k] == g_MomStr[a][b][best] && g_MomLast[a][b][k] > g_MomLast[a][b][best])))
					best = k
			if (best < 0)
				break
			used = best
			new who[32], map[24], what[96], when[24]
			get_user_name(b, who, charsmax(who))
			copy(map, charsmax(map), g_MomMap[a][b][best])
			new u = contain(map, "_")
			if (u >= 0)
				copy(map, charsmax(map), map[u + 1])
			switch (g_MomKind[a][b][best])
			{
				case MK_CLUTCH: formatex(what, charsmax(what), "%s clutched a 1v%d with you on %s", who, max(g_MomDetail[a][b][best], 2), map)
				case MK_TRADE: formatex(what, charsmax(what), "%s traded your death on %s", who, map)
				case MK_KNIFE: formatex(what, charsmax(what), "you knifed %s on %s", who, map)
				case MK_TK: formatex(what, charsmax(what), "%s teamkilled you on %s", who, map)
				case MK_KNIFED: formatex(what, charsmax(what), "%s knifed you on %s", who, map)
				case MK_KEPT: formatex(what, charsmax(what), "%s kept a promise to you on %s (%s)", who, map, promise_word(g_MomDetail[a][b][best]))
				case MK_BROKE: formatex(what, charsmax(what), "%s broke a promise to you on %s (%s)", who, map, promise_word(g_MomDetail[a][b][best]))
				default: formatex(what, charsmax(what), "%s was rude to you on %s", who, map)
			}
			new days = (get_systime() - g_MomFirst[a][b][best]) / 86400
			if (days == 0)
				copy(when, charsmax(when), "today")
			else if (days == 1)
				copy(when, charsmax(when), "yesterday")
			else if (days < 7)
				formatex(when, charsmax(when), "%d days ago", days)
			else if (days < 14)
				copy(when, charsmax(when), "last week")
			else
				formatex(when, charsmax(when), "%d weeks ago", days / 7)
			add(out, charsmax(out), fmt("%s%s, %s", i ? "; " : "", what, when))
		}
	}
	set_string(3, out, get_param(4))
	return out[0] ? 1 : 0
}

// ---- natives -------------------------------------------------------------------------------

// people_is_friend(id): 1 a bot that's one of your friends
public n_is_friend(plugin, params)
{
	return is_friend_id(get_param(1)) ? 1 : 0
}

// people_friend_kind(id): 0 not a friend, 1 met in a game, 2 made, 3 made after a real player
// (lines never claim things about the real person: personality only)
public n_friend_kind(plugin, params)
{
	new f = friend_of(get_param(1))
	return f < 0 ? 0 : g_FrKind[f]
}

// people_you(): who "you" are (0: nobody: a dedicated server without gm_friends_you)
public n_you(plugin, params)
{
	return lsf_you()
}

// people_friends_you(): how many of your friends are in the game now (0 with no "you")
public n_friends_you(plugin, params)
{
	if (!lsf_you())
		return 0
	new n
	for (new id = 1; id <= MaxClients; id++)
		if (is_friend_id(id))
			n++
	return n
}
