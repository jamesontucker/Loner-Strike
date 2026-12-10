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
	aggression= teamwork= (0-100) aren't traits: aim and reflexes go to gm_humanbots
	(people_get), which plays the bot by them instead of by its name; aggression and teamwork are
	what the bot brain is told (send_persona) instead of what the traits make of them.
	Console: gm_people <name or #userid> shows who a bot is (", fixed" for a [people] one);
	gm_people_reload re-reads people.ini and people_fixed.ini.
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
	"us uk de se pl ru br fr nl es au fi dk lv tr ua cn ro bg rs hr cz sk hu lt it pt kz az uz vn id mn gr ee by ph my tw jp kr",
	"rusher roamer lurker careful camper awper knifer nader ninja objective weirdgun"
}
new const HOBBIES[] = "wc3 wow halo school work cars music lan cz source awp sleep food girlfriend footy metal"
#define HOBBY_COUNT 16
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
// fixed traits (-1 rolled) and hobbies (-1 rolled)
#define MAX_FIXED 128
new g_FixName[MAX_FIXED][32], g_FixArch[MAX_FIXED][32], g_FixTrait[MAX_FIXED][T_COUNT], g_FixHobby[MAX_FIXED][2], g_FixCount
// a Career player's aim and reflexes, 0-100 (-1 none): gm_humanbots plays them by these
new g_FixAim[MAX_FIXED], g_FixReflex[MAX_FIXED]
// ... and the aggression and teamwork the bot brain plays them by, 0-100 (-1: from the traits)
new g_FixAggr[MAX_FIXED], g_FixTeam[MAX_FIXED]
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
new g_pMood
new g_MapMood = -1                   // the lobby mood people are worked out in this map
new g_Alias[33][32]                  // who they really are while called something else ("Player")
new g_Arch[33], g_Trait[33][T_COUNT], g_Hobby[33][2]

// Bot friends (botfriends.ini's [friends], and friend_events.txt not yet taken in by the app)
new g_FrName[LSF_MAX][32], g_FrInv[LSF_MAX], g_FrTeam[LSF_MAX], g_FrAlways[LSF_MAX], g_FrKind[LSF_MAX], g_FrCount
new Float:g_FrReadAt = -100.0
new g_FrCarry[33]                    // a friend's feelings about you: the change not applied yet (thirds)
new Trie:g_Gone                      // who left this game: bare name -> their last_game.ini line

public plugin_init()
{
	register_plugin(PLUGIN, VERSION, AUTHOR)
	register_srvcmd("gm_people", "cmd_people")
	register_srvcmd("gm_people_reload", "cmd_reload")
	// bot friends: who "you" are (a bench server stands a bot in; empty: the listen server's host)
	register_cvar("gm_friends_you", "")
	ls_register_dictionaries()
	register_clcmd("say", "cmd_say")
	register_clcmd("say_team", "cmd_say")
	register_clcmd("friend", "cmd_friend")
	register_logevent("ev_round_end", 2, "1=Round_End")
	register_srvcmd("gm_friend", "cmd_friend_srv")
	g_Gone = TrieCreate()
	// the lobby mood (the app's Lobby mood): 0 friendly, 1 normal, 2 toxic
	g_pMood = register_cvar("gm_mood", "1")
	register_event("DeathMsg", "ev_death", "a")
	// each life: the bot brain told who this bot is (how it plays: see send_persona)
	RegisterHamPlayer(Ham_Spawn, "fw_spawn_post", 1)
	set_task(2.0, "task_style_watch", 0x5170, _, _, "b")
	g_Vault = nvault_open("gm_people")
	load_people()
}

public plugin_end()
{
	// who was in this game, for the app (the last word on it: the map's end)
	write_last_game()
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
	// particular, in case it was someone under another style earlier on this map)
	if (get_cvar_num("gm_botstyle") == 0)
	{
		server_cmd("ls_bot %d persona -1 -1 -1 1 1 -1", id)
		server_cmd("ls_bot %d chatter -1", id)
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
	server_cmd("ls_bot %d persona %.2f %.2f %d %d %d %d ^"%s^"", id, floatclamp(aggr, 0.0, 1.0), floatclamp(team, 0.0, 1.0),
		style, g_Trait[id][T_TEMPER], g_Trait[id][T_HUMOR], g_Trait[id][T_SKILL], real)
	// how it talks on the voice chatter: talk 0-4, temper 0-2, warmth 0-2, humor 0-3, a try-hard
	// (a pro or an objective player) 0|1; an older brain ignores it
	server_cmd("ls_bot %d chatter %d %d %d %d %d", id, clamp(g_Trait[id][T_TALK], 0, 4), clamp(g_Trait[id][T_TEMPER], 0, 2),
		clamp(g_Trait[id][T_WARMTH], 0, 2), clamp(g_Trait[id][T_HUMOR], 0, 3), (g_Trait[id][T_SKILL] == 3 || g_Trait[id][T_STYLE] == 9) ? 1 : 0)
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
	g_Alias[id][0] = 0
	save_all(id)
	for (new j = 1; j <= MaxClients; j++)
		g_MemLoaded[id][j] = g_MemLoaded[j][id] = false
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
	register_native("people_mood", "n_mood")
	register_native("people_is_friend", "n_is_friend")
	register_native("people_friend_kind", "n_friend_kind")
	register_native("people_you", "n_you")
	register_native("people_friends_you", "n_friends_you")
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
	for (new i = 1; i <= MaxClients; i++)
		g_For[i][0] = 0
	server_print("[gm_people] %d archetypes", g_ArchCount)
	return PLUGIN_HANDLED
}

// ---- people.ini -------------------------------------------------------------------------

load_people()
{
	g_ArchCount = g_ArchTotal = g_ConfCount = g_FixCount = 0
	for (new t = 0; t < T_COUNT; t++)
		g_WeightCount[t] = 0
	new path[160]
	get_configsdir(path, charsmax(path))
	add(path, charsmax(path), "/gamemodes/people.ini")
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
	new line[256], section[16]
	while (!feof(f))
	{
		fgets(f, line, charsmax(line))
		trim(line)
		if (!line[0] || line[0] == ';')
			continue
		if (line[0] == '[')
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
	}
	fclose(f)
	return true
}

// "name|archetype|trait=value ..." (a later line for the same name replaces it). A name can
// hold a bar ("bH|Leek": a Career clan's tag worn that way): with more than two bars, the
// archetype and the traits are the last two fields and the name is all before them
read_fixed(const line[])
{
	new name[32], arch[32], fixed[200]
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
	g_FixAim[f] = g_FixReflex[f] = g_FixAggr[f] = g_FixTeam[f] = -1
	new tok[32], p
	while (next_word(fixed, p, tok, charsmax(tok)))
	{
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
	new name[16], rest[96]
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
		v = value_index(HOBBIES, val)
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
	if (equal(g_For[id], name) && g_ForMood[id] == mood * 16 + style)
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
	g_Hobby[id][0] = g_ArchHobby[a] >= 0 ? g_ArchHobby[a] : next_rand(rnd) % HOBBY_COUNT
	g_Hobby[id][1] = next_rand(rnd) % HOBBY_COUNT
	if (g_Hobby[id][1] == g_Hobby[id][0])
		g_Hobby[id][1] = (g_Hobby[id][1] + 1 + next_rand(rnd) % (HOBBY_COUNT - 1)) % HOBBY_COUNT
	person_rest(id, a, rnd, mood, style, name, bare, seed)
	if (fix >= 0)
	{
		for (new t = 0; t < T_COUNT; t++)
			if (g_FixTrait[fix][t] >= 0)
				g_Trait[id][t] = g_FixTrait[fix][t]
		for (new h = 0; h < 2; h++)
			if (g_FixHobby[fix][h] >= 0)
				g_Hobby[id][h] = g_FixHobby[fix][h]
		if (g_Hobby[id][0] == g_Hobby[id][1] && g_FixHobby[fix][1] < 0)
			g_Hobby[id][1] = (g_Hobby[id][1] + 1) % HOBBY_COUNT
	}
	return true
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
				g_Hobby[id][h] = (g_Hobby[id][h] + 1) % HOBBY_COUNT
				if (g_Hobby[id][h] == g_Hobby[id][1 - h])
					g_Hobby[id][h] = (g_Hobby[id][h] + 1) % HOBBY_COUNT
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
	// regions: us uk de se pl ru br fr nl es au fi dk
	static const EU[][] = { "uk", "de", "se", "pl", "fr", "nl", "es", "fi", "dk" }
	if (equal(home, "eu"))
		copy(home, charsmax(home), EU[(seed / 13) % sizeof EU])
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
		new v = value_index(HOBBIES, value)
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
		value_name(HOBBIES, g_Hobby[id][which], out, charsmax(out))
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
	if (!nvault_lookup(g_Vault, key, val, charsmax(val), ts))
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
			// (insulting a friend, again and again: counted toward an unfriend)
			if ((i == 5 || i == 6) && friend_pair(bot, other))
				friend_wronged(bot, other, "insult")
			return 1
		}
	return 0
}

// ---- console -----------------------------------------------------------------------------

// gm_people [name or #userid]: who the bots are (all of them without an argument)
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
		value_name(HOBBIES, g_Hobby[id][0], h1, charsmax(h1))
		value_name(HOBBIES, g_Hobby[id][1], h2, charsmax(h2))
		add(out, charsmax(out), fmt(" hobbies=%s,%s", h1, h2))
		if (g_FixOf[id] >= 0 && g_FixAim[g_FixOf[id]] >= 0)
			add(out, charsmax(out), fmt(" aim=%d", g_FixAim[g_FixOf[id]]))
		if (g_FixOf[id] >= 0 && g_FixReflex[g_FixOf[id]] >= 0)
			add(out, charsmax(out), fmt(" reflexes=%d", g_FixReflex[g_FixOf[id]]))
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
	new arch[32], traits[200]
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
			value_name(HOBBIES, g_Hobby[id][k], val, charsmax(val))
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
}

// ---- last_game.ini ------------------------------------------------------------------------

public ev_round_end()
{
	write_last_game()
}

// A player's line: name|archetype|traits|kills|deaths|rel|fam|bot|friend (rel and fam: what
// that bot thinks of you)
bool:player_line(id, you, out[], len)
{
	if (!is_user_connected(id) || id == you || is_user_hltv(id))
		return false
	new name[40], arch[32], traits[200], rel, fam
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
	new line[320], name[32], bare[32]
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
	new map[32], line[320], name[32], bare[32]
	get_mapname(map, charsmax(map))
	fprintf(f, "map=%s^nmode=%s^nwhen=%d^n[players]^n", map, mode, get_systime())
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
