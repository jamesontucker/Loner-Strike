/*
 * ls_friends.inc - your bot friends (docs/notes/BotFriends.md), as every plugin reads them.
 *
 * The app writes data/gamemodes/botfriends.ini (friends.ini is the server name and password): [people] (gm_people's fixed-people lines) and
 * [friends], one line a friend: name|invited|team|always|kind (team with/against/random, kind
 * bot/made/real). No file, or an empty one: no friends, and nothing changes anywhere.
 *
 * "You" (friends are friends of you only): gm_friends_you names a player (a bench server
 * stands a bot in for you); empty, the listen server's host, player 1. A dedicated server with
 * gm_friends_you empty has no "you", so friends are just bots there.
 *
 * Stocks only (each plugin compiles in what it uses); names start with lsf_ so they never
 * meet a plugin's own.
 */

#if defined _ls_friends_included
	#endinput
#endif
#define _ls_friends_included

#include <amxmodx>
#include <amxmisc>

#define LSF_MAX 32

enum { LSF_RANDOM = 0, LSF_WITH, LSF_AGAINST }
enum { LSF_NONE = 0, LSF_BOT, LSF_MADE, LSF_REAL }

stock lsf_path(out[], len)
{
	get_datadir(out, len)
	add(out, len, "/gamemodes/botfriends.ini")
}

// Every friend in botfriends.ini's [friends], in the file's order: the bare names and their
// fields. Returns how many.
stock lsf_load(names[][32], invited[], team[], always[], kind[], most = LSF_MAX)
{
	new path[160]
	lsf_path(path, charsmax(path))
	new f = fopen(path, "rt")
	if (!f)
		return 0
	new line[160], section[16], n
	while (n < most && fgets(f, line, charsmax(line)))
	{
		trim(line)
		if (!line[0] || line[0] == ';' || line[0] == '/')
			continue
		if (line[0] == '[')
		{
			copyc(section, charsmax(section), line[1], ']')
			continue
		}
		if (!equali(section, "friends"))
			continue
		new name[32], inv[4], tm[12], alw[4], kd[8], pos
		pos = lsf_field(line, pos, name, charsmax(name))
		pos = lsf_field(line, pos, inv, charsmax(inv))
		pos = lsf_field(line, pos, tm, charsmax(tm))
		pos = lsf_field(line, pos, alw, charsmax(alw))
		lsf_field(line, pos, kd, charsmax(kd))
		trim(name)
		if (!name[0])
			continue
		lsf_bare(name, names[n], 31)
		invited[n] = str_to_num(inv) != 0
		team[n] = equali(tm, "with") ? LSF_WITH : equali(tm, "against") ? LSF_AGAINST : LSF_RANDOM
		always[n] = str_to_num(alw) != 0
		kind[n] = equali(kd, "real") ? LSF_REAL : equali(kd, "made") ? LSF_MADE : LSF_BOT
		n++
	}
	fclose(f)
	// what happened in game since the app last read friend_events.txt (it empties it once it
	// has): an add is a friend already, an unfriend isn't one any more
	get_datadir(path, charsmax(path))
	add(path, charsmax(path), "/gamemodes/friend_events.txt")
	f = fopen(path, "rt")
	if (!f)
		return n
	while (fgets(f, line, charsmax(line)))
	{
		trim(line)
		new what[12], name[32], bare[32], pos
		pos = lsf_field(line, 0, what, charsmax(what))
		lsf_field(line, pos, name, charsmax(name))
		lsf_bare(name, bare, charsmax(bare))
		if (!bare[0])
			continue
		new at = -1
		for (new i = 0; i < n; i++)
			if (equali(names[i], bare))
				at = i
		if (equali(what, "add") && at < 0 && n < most)
		{
			copy(names[n], 31, bare)
			invited[n] = 0
			team[n] = LSF_RANDOM
			always[n] = 0
			kind[n] = LSF_BOT
			n++
		}
		else if (equali(what, "unfriend") && at >= 0)
		{
			n--
			for (new i = at; i < n; i++)
			{
				copy(names[i], 31, names[i + 1])
				invited[i] = invited[i + 1]
				team[i] = team[i + 1]
				always[i] = always[i + 1]
				kind[i] = kind[i + 1]
			}
		}
	}
	fclose(f)
	return n
}

// A name as the friends' files carry it: "|" separates fields there, so a "|" in a name is "/"
stock lsf_clean(name[])
{
	for (new i = 0; name[i]; i++)
		if (name[i] == '|')
			name[i] = '/'
}

// The next "|" field of a line from pos; returns where the one after starts
stock lsf_field(const line[], pos, out[], len)
{
	new k
	while (line[pos] && line[pos] != '|')
	{
		if (k < len)
			out[k++] = line[pos]
		pos++
	}
	out[k] = 0
	trim(out)
	return line[pos] == '|' ? pos + 1 : pos
}

// The friend a player is (an index into lsf_load's names), or -1. Matched by the name without
// its clan tag, any case; a second bot with the same name ("(1)Nap") is someone else
stock lsf_match(id, const names[][32], n)
{
	if (!is_user_connected(id))
		return -1
	new name[32], bare[32]
	get_user_name(id, name, charsmax(name))
	if (name[0] == '(' && isdigit(name[1]))
		return -1
	lsf_bare(name, bare, charsmax(bare))
	lsf_clean(bare)
	for (new i = 0; i < n; i++)
		if (equali(bare, names[i]))
			return i
	return -1
}

// "You": gm_friends_you's player, else the listen server's host. 0: nobody
stock lsf_you()
{
	new want[32]
	new p = get_cvar_pointer("gm_friends_you")
	if (p)
		get_pcvar_string(p, want, charsmax(want))
	trim(want)
	if (want[0])
	{
		new name[32], bare[32]
		for (new id = 1; id <= MaxClients; id++)
		{
			if (!is_user_connected(id))
				continue
			get_user_name(id, name, charsmax(name))
			lsf_bare(name, bare, charsmax(bare))
			if (equali(name, want) || equali(bare, want))
				return id
		}
		return 0
	}
	if (!is_dedicated_server() && is_user_connected(1) && !is_user_bot(1))
		return 1
	return 0
}

// A name without its clan tag (the bot brain's LsBareName rules, the same as every plugin's
// ls_bare_name): a bracketed tag at the start or the end ([TAG], (TAG), {TAG}, <TAG>, |TAG|,
// -=TAG=-) goes, twice over. A name that's all tag stays as it is
stock lsf_bare(const name[], out[], len)
{
	new const opens[] = "[({<|", closes[] = "])}>|"
	new n = strlen(name), a = 0, b = n
	for (new pass = 0; pass < 2; pass++)
	{
		while (a < b && name[a] == ' ')
			a++
		new o = a < b ? lsf_char_in(opens, name[a]) : -1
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
		while (b > a && name[b - 1] == ' ')
			b--
		new c = b > a ? lsf_char_in(closes, name[b - 1]) : -1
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

stock lsf_char_in(const set[], ch)
{
	for (new i = 0; set[i]; i++)
		if (set[i] == ch)
			return i
	return -1
}
