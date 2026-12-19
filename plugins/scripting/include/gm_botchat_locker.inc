/*
 * gm_botchat_locker.inc - a Career night's Locker room talk (part of gm_botchat.sma, which includes
 * it once at its end). What people said in the Locker room between nights, the app's
 * career/lockermem.rs: a promise ("ill hold b"), a plan agreed for this map, an ask ("stop
 * rushing"), an argument, praise, a joke, a nickname. The app writes the moments that matter
 * tonight to data/gamemodes/career_talk.ini (only for that night: +localinfo ls_career <match id>
 * and the file's id= must match), per bot and person, the 3 most relevant:
 *
 *   id=<match id>
 *   map=de_inferno
 *   friends=<a co-op friend's game name>	...      (tab-separated; the rest of the people is "you")
 *   bench=<a bot's name>                            (bench tests only: that bot counts as "you")
 *   [talk]
 *   <id>	<bot>	<person: you | a friend's game name>	<kind>	<act>	<what>	<state>	<line for the prompt, {p} the person>
 *
 * What the bots do with them:
 * - AI Conversation: the lines go into what the bot remembers of the person it's answering (the
 *   JSON request's "memory", the trained model's [memory] "remembers:"), with how a "hold" promise
 *   is going so far tonight.
 * - Written lines (botchat-locker.ini): one reminder a round in the first rounds of each half, three
 *   a night at most ("{other} u said ud hold {spot}"); a hold promise is reminded on a CT round, a
 *   plan to go somewhere ("rush b") on a T round.
 * - The game checks two promises: "hold <spot>" (20 s into each CT round, alive: is the person
 *   there?) and "drop <gun>" (a gun the person dropped reaching the bot). A promise broken twice is
 *   called out ("thought u had b??"), one kept three rounds is praised, once each.
 * - career_talk_result.txt (data/gamemodes) for the app after the night: per moment held, of,
 *   dropped, said. Written whenever it changes, so a night cut short still has it.
 *
 * gm_locker_show (server console): what's loaded, who's here, and each bot's lines for the model.
 */

#define LK_MAX 48
#define LK_TEXT 104
#define TASK_LK_SAY 7400000                 // + moment
#define TASK_LK_JUDGE 7400100
#define LK_REMIND_ROUNDS 5                  // reminders in the first rounds of each half
#define LK_REMIND_MAX 3                     // and this many a night at most

new bool:g_LkOn, g_LkMatch[48], g_LkBench[32], g_LkN
// a Career night (+localinfo ls_career), Locker room talk or not: the host's side is the host's clan
new bool:g_LkNight
new g_LkId[LK_MAX], g_LkBot[LK_MAX][32], g_LkPerson[LK_MAX][32], g_LkKind[LK_MAX][12], g_LkAct[LK_MAX][10]
new g_LkWhat[LK_MAX][24], g_LkState[LK_MAX][10], g_LkText[LK_MAX][LK_TEXT]
new g_LkHeld[LK_MAX], g_LkOf[LK_MAX], g_LkDropped[LK_MAX], g_LkSaid[LK_MAX]
new bool:g_LkReminded[LK_MAX], bool:g_LkCalled[LK_MAX], bool:g_LkPraised[LK_MAX], g_LkFails[LK_MAX]
new g_LkFriend[5][32], g_LkFriendN, g_LkRounds, g_LkReminders
// the round the sides last switched (counted as g_LkRounds), and the side then: reminders come in the
// first rounds of each half
new g_LkHalfAt, g_LkSide

// career_talk.ini, when it's tonight's
locker_load()
{
	g_LkOn = false
	g_LkN = g_LkFriendN = g_LkRounds = g_LkReminders = g_LkHalfAt = g_LkSide = 0
	g_LkBench[0] = 0
	new want[48]
	get_localinfo("ls_career", want, charsmax(want))
	g_LkNight = want[0] != 0
	if (!want[0])
		return
	new path[160]
	get_datadir(path, charsmax(path))
	add(path, charsmax(path), "/gamemodes/career_talk.ini")
	new f = fopen(path, "rt")
	if (!f)
		return
	static line[400], parts[8][LK_TEXT]
	new bool:ours, bool:talk
	while (!feof(f))
	{
		fgets(f, line, charsmax(line))
		// (only the line's end: a name may have spaces)
		new l = strlen(line)
		while (l > 0 && (line[l - 1] == '^n' || line[l - 1] == '^r'))
			line[--l] = 0
		if (!line[0] || line[0] == ';')
			continue
		if (equal(line, "id=", 3))
		{
			ours = bool:equal(line[3], want)
			continue
		}
		if (!ours)
			continue
		if (equal(line, "bench=", 6))
		{
			copy(g_LkBench, charsmax(g_LkBench), line[6])
			continue
		}
		if (equal(line, "friends=", 8))
		{
			g_LkFriendN = explode_string(line[8], "^t", g_LkFriend, sizeof g_LkFriend, charsmax(g_LkFriend[]))
			continue
		}
		if (line[0] == '[')
		{
			talk = bool:equal(line, "[talk]")
			continue
		}
		if (!talk || g_LkN >= LK_MAX || explode_string(line, "^t", parts, sizeof parts, charsmax(parts[])) < 8)
			continue
		new i = g_LkN++
		g_LkId[i] = str_to_num(parts[0])
		copy(g_LkBot[i], charsmax(g_LkBot[]), parts[1])
		copy(g_LkPerson[i], charsmax(g_LkPerson[]), parts[2])
		copy(g_LkKind[i], charsmax(g_LkKind[]), parts[3])
		copy(g_LkAct[i], charsmax(g_LkAct[]), parts[4])
		copy(g_LkWhat[i], charsmax(g_LkWhat[]), equal(parts[5], "-") ? "" : parts[5])
		copy(g_LkState[i], charsmax(g_LkState[]), parts[6])
		copy(g_LkText[i], charsmax(g_LkText[]), parts[7])
		g_LkHeld[i] = g_LkOf[i] = g_LkDropped[i] = g_LkSaid[i] = 0
		g_LkReminded[i] = g_LkCalled[i] = g_LkPraised[i] = false
		g_LkFails[i] = 0
	}
	fclose(f)
	if (!ours || !g_LkN)
		return
	g_LkOn = true
	copy(g_LkMatch, charsmax(g_LkMatch), want)
	log_amx("[botchat] Career night %s: %d things said in the Locker room%s%s", want, g_LkN, g_LkBench[0] ? ", bench person " : "", g_LkBench)
	server_print("[locker] %d moments from the Locker room tonight", g_LkN)
}

// Whether `id` is the person a moment is about: "you" (the host: a person who isn't one of
// tonight's friends; on a bench, the bot bench= names) or a friend by their game name
bool:lk_is(id, const person[])
{
	if (id < 1 || id > MaxClients || !is_user_connected(id))
		return false
	new name[32]
	get_user_name(id, name, charsmax(name))
	if (is_user_bot(id))
		return g_LkBench[0] && equal(person, "you") && equali(name, g_LkBench)
	if (!equal(person, "you"))
		return bool:equali(name, person)
	for (new k = 0; k < g_LkFriendN; k++)
		if (equali(name, g_LkFriend[k]))
			return false
	return true
}

lk_person(i)
{
	for (new id = 1; id <= MaxClients; id++)
		if (lk_is(id, g_LkPerson[i]))
			return id
	return 0
}

lk_bot(i)
{
	new name[32]
	for (new id = 1; id <= MaxClients; id++)
	{
		if (!is_user_connected(id) || !is_user_bot(id))
			continue
		get_user_name(id, name, charsmax(name))
		if (equali(name, g_LkBot[i]))
			return id
	}
	return 0
}

// A moment's line for the model, the person's name in, and how a promise is going tonight
lk_line(i, human, out[], len)
{
	copy(out, len, g_LkText[i])
	new nm[32]
	if (human)
		short_name(human, nm, charsmax(nm))
	else
		copy(nm, charsmax(nm), "they")
	replace_string(out, len, "{p}", nm)
	if (equal(g_LkKind[i], "promise") && equal(g_LkAct[i], "hold") && g_LkOf[i] > 0)
		add(out, len, fmt(" (held it %d of %d rounds so far)", g_LkHeld[i], g_LkOf[i]))
	else if (equal(g_LkKind[i], "promise") && equal(g_LkAct[i], "drop") && g_LkDropped[i] > 0)
		add(out, len, " (got it)")
}

// What `bot` remembers from the Locker room of `human`, the most relevant first, as lines for the
// model (at most `max`); how many
locker_memory(bot, human, out[][], max, len)
{
	if (!bot || !human)
		return 0
	new name[32], n
	get_user_name(bot, name, charsmax(name))
	for (new i = 0; g_LkOn && i < g_LkN && n < max; i++)
	{
		if (!equali(name, g_LkBot[i]) || !lk_is(human, g_LkPerson[i]))
			continue
		lk_line(i, human, out[n], len)
		n++
	}
	// whose clan it is, on a Career night when there's room: the host runs it, the bot only plays in it
	// (so it never welcomes him to "my clan"); a co-op friend plays in it too
	if (n < max && lk_same_clan(bot, human))
	{
		new hn[32], bn[32]
		short_name(human, hn, charsmax(hn))
		short_name(bot, bn, charsmax(bn))
		if (lk_is(human, "you"))
			formatex(out[n], len, "%s runs the clan; %s is one of its players, not its leader", hn, bn)
		else
			formatex(out[n], len, "%s and %s play in the same clan; neither runs it", hn, bn)
		n++
	}
	return n
}

// A Career night is on: started for one (+localinfo ls_career) and gm_scrim playing it (gm_scrim_career 1;
// the localinfo can outlive the night in the same game)
bool:lk_night()
{
	static p
	if (!p)
		p = get_cvar_pointer("gm_scrim_career")
	return g_LkNight && p && get_pcvar_num(p) != 0
}

// A Career night: `bot` plays on the side of the host's clan (a person plays on it: the host, a co-op friend)
// and `human` is one of them
bool:lk_same_clan(bot, human)
{
	if (!lk_night() || bot < 1 || bot > MaxClients || human < 1 || human > MaxClients || bot == human)
		return false
	if (!is_user_connected(bot) || !is_user_bot(bot) || !is_user_connected(human) || is_user_bot(human) || is_user_hltv(human))
		return false
	new t = get_user_team(bot)
	return (t == 1 || t == 2) && get_user_team(human) == t
}

// A Career night: a bot on the host's side never claims the clan, its server or its roster ("welcome to my
// clan" -> "welcome to the clan", "my server" -> "our server"); the other clan's players may (one of them
// runs it). Whole words, any case
lk_own_words(bot, text[], len)
{
	if (!lk_night() || !text[0] || bot < 1 || bot > MaxClients || !is_user_connected(bot) || !is_user_bot(bot))
		return
	new t = get_user_team(bot), bool:home
	if (t != 1 && t != 2)
		return
	for (new i = 1; i <= MaxClients && !home; i++)
		if (i != bot && is_user_connected(i) && !is_user_bot(i) && !is_user_hltv(i) && get_user_team(i) == t)
			home = true
	if (home)
		lk_own_swap(text, len)
}

// (the swaps, in order: the longer ones first)
lk_own_swap(text[], len)
{
	static const FROM[][] = { "welcome to my clan", "welcome to my team", "welcome to my server", "join my clan", "my clan", "my server", "my roster", "my lineup", "my squad" }
	static const TO[][] = { "welcome to the clan", "welcome to the team", "welcome to the server", "join the clan", "our clan", "our server", "our roster", "our lineup", "our squad" }
	for (new k = 0; k < sizeof FROM; k++)
		lk_swap_words(text, len, FROM[k], TO[k])
}

// Every whole-word, any-case `from` in `text` becomes `to`
lk_swap_words(text[], len, const from[], const to[])
{
	new fl = strlen(from), tl = strlen(to), at = 0
	while (at < strlen(text))
	{
		new i = containi(text[at], from)
		if (i < 0)
			return
		i += at
		new e = i + fl
		new bool:left = i == 0 || !isalnum(text[i - 1])
		new bool:right = !text[e] || !isalnum(text[e])
		if (!left || !right)
		{
			at = i + 1
			continue
		}
		new l = strlen(text)
		if (l - fl + tl > len)
			return
		// (the rest moved to fit, then the new words in)
		new rest[256]
		copy(rest, charsmax(rest), text[e])
		text[i] = 0
		add(text, len, to)
		add(text, len, rest)
		at = i + tl
	}
}

// "; "-joined, for the [memory] line
locker_memory_text(bot, human, out[], len)
{
	new lines[3][LK_TEXT + 40]
	new n = locker_memory(bot, human, lines, sizeof lines, charsmax(lines[]))
	out[0] = 0
	for (new k = 0; k < n; k++)
		add(out, len, fmt("%s%s", k ? "; " : "", lines[k]))
	return n
}

// What `bot` calls `human` since the Locker room (a nickname you gave yourself there, "you"), or ""
locker_nick(bot, human, out[], len)
{
	out[0] = 0
	if (!g_LkOn)
		return
	new name[32]
	get_user_name(bot, name, charsmax(name))
	for (new i = 0; i < g_LkN; i++)
		if (equal(g_LkKind[i], "nickname") && equal(g_LkAct[i], "you") && equali(name, g_LkBot[i]) && lk_is(human, g_LkPerson[i]))
			copy(out, len, g_LkWhat[i])
}

// The sections' own slots: {spot} {item} {plan} {said} {nick} {ask} ({item}, not {gun}: pick_line
// leaves out a {gun} line when the bot's own gun isn't known)
lk_fill(i, text[], len)
{
	new up[24]
	copy(up, charsmax(up), g_LkWhat[i])
	replace_string(text, len, "{spot}", up)
	replace_string(text, len, "{item}", up)
	replace_string(text, len, "{plan}", up)
	replace_string(text, len, "{nick}", up)
	// (the line without its "{p} ... in irc" frame: what was said, short)
	new said[LK_TEXT]
	copy(said, charsmax(said), g_LkText[i])
	replace_string(said, charsmax(said), "{p} ", "")
	replace_string(said, charsmax(said), " in irc", "")
	replace_string(text, len, "{said}", said)
	new ask[40]
	copy(ask, charsmax(ask), equal(g_LkAct[i], "calm") ? "slow down" : equal(g_LkAct[i], "push") ? "push more" : equal(g_LkAct[i], "team") ? "play with the team" : "fix my game")
	replace_string(text, len, "{ask}", ask)
}

// The written section for a moment's reminder ("" none)
lk_section(i, out[], len)
{
	out[0] = 0
	new k[12], a[10]
	copy(k, charsmax(k), g_LkKind[i])
	copy(a, charsmax(a), g_LkAct[i])
	if (equal(k, "promise"))
	{
		if (!equal(g_LkState[i], "open"))
			return
		copy(out, len, equal(a, "hold") ? "locker_promise" : equal(a, "drop") ? "locker_drop" : "locker_promise_any")
	}
	else if (equal(k, "plan"))
	{
		if (equal(g_LkState[i], "open"))
			copy(out, len, "locker_plan")
	}
	else if (equal(k, "ask"))
		copy(out, len, equal(g_LkState[i], "refused") ? "locker_ask_no" : "locker_ask")
	else if (equal(k, "argument"))
		copy(out, len, "locker_argue")
	else if (equal(k, "praise"))
		copy(out, len, "locker_praise")
	else if (equal(k, "joke"))
		copy(out, len, "locker_joke")
	else if (equal(k, "nickname") && equal(a, "him"))
		copy(out, len, "locker_nick")
}

// The bot says a written line from `section` about moment i to its person; true when it's queued
bool:locker_say(i, const section[], Float:delay = -1.0)
{
	new bot = lk_bot(i), who = lk_person(i)
	if (!bot || !who || bot == who || !get_pcvar_num(g_pLevel) || bot_afk(bot) || g_AiState[bot])
		return false
	new text[LANG_LINE]
	g_CtxOther = who
	new bool:ok = pick_line(bot, section, text, charsmax(text), false, true)
	g_CtxOther = 0
	if (!ok)
		return false
	lk_fill(i, text, charsmax(text))
	// (tonight's play to a teammate in team chat; the rest, and a rival, out loud)
	new bt = get_user_team(bot)
	new bool:team = bt == get_user_team(who) && (equal(section, "locker_promise") || equal(section, "locker_drop") || equal(section, "locker_plan")
		|| equal(section, "locker_broken") || equal(section, "locker_kept") || equal(section, "locker_drop_kept") || equal(section, "locker_ask", 10))
	queue(bot, who, text, 1, team, delay, section)
	g_LkSaid[i]++
	new bn[32], pn[32]
	get_user_name(bot, bn, charsmax(bn))
	get_user_name(who, pn, charsmax(pn))
	server_print("[locker] %s to %s (%s, moment %d): %s", bn, pn, section, g_LkId[i], text)
	log_amx("[botchat] locker: %s to %s (%s, moment %d): %s", bn, pn, section, g_LkId[i], text)
	locker_write()
	return true
}

bool:lk_live()
{
	return get_cvar_num("gm_scrim_phase") == 4
}

// Freeze time: on the first rounds, one bot brings up one thing said in the Locker room
locker_round()
{
	if (!g_LkOn || !lk_live())
		return
	g_LkRounds++
	// (the sides switched: a new half, and its first rounds for what waits for a side)
	new side
	for (new i = 0; i < g_LkN && !side; i++)
	{
		new who = lk_person(i)
		if (who)
			side = get_user_team(who)
	}
	if (side && g_LkSide && side != g_LkSide)
		g_LkHalfAt = g_LkRounds - 1
	if (side)
		g_LkSide = side
	new into = g_LkRounds - g_LkHalfAt
	if (into > LK_REMIND_ROUNDS || g_LkReminders >= LK_REMIND_MAX)
		return
	// promises first, then plans and asks, then the rest (now and then)
	for (new pass = 0; pass < 3; pass++)
	{
		for (new i = 0; i < g_LkN; i++)
		{
			if (g_LkReminded[i])
				continue
			new kind = equal(g_LkKind[i], "promise") ? 0 : (equal(g_LkKind[i], "plan") || equal(g_LkKind[i], "ask")) ? 1 : 2
			if (kind != pass)
				continue
			new sec[24]
			lk_section(i, sec, charsmax(sec))
			if (!sec[0])
				continue
			new who = lk_person(i), bot = lk_bot(i)
			if (!who || !bot)
				continue
			// (a spot to hold: on a CT round; a plan to go somewhere, "rush b": on a T round)
			// (the last chance in the second half: said anyway)
			new bool:last = g_LkHalfAt > 0 && into >= LK_REMIND_ROUNDS
			if (equal(sec, "locker_promise") && get_user_team(who) != 2 && !last)
				continue
			if (equal(sec, "locker_plan") && lk_t_plan(g_LkWhat[i]) && get_user_team(who) != 1 && !last)
				continue
			if (pass == 2 && random_num(1, 100) > 60)
				continue
			g_LkReminded[i] = true
			g_LkReminders++
			set_task(random_float(2.0, 4.5), "task_lk_say", TASK_LK_SAY + i)
			return
		}
	}
}

// A plan a T side runs ("rush b", "go a", "split b", "fake a"); "stack b" isn't one
bool:lk_t_plan(const plan[])
{
	static const T[][] = { "rush ", "go ", "split ", "fake ", "exec ", "execute ", "hit ", "take " }
	for (new k = 0; k < sizeof T; k++)
		if (equal(plan, T[k], strlen(T[k])))
			return true
	return false
}

public task_lk_say(tid)
{
	new i = tid - TASK_LK_SAY
	new sec[24]
	lk_section(i, sec, charsmax(sec))
	// (not said: he's typing to the model, or gone; it waits for another round, twice at most, so
	// one that can't be said never holds up the rest)
	if (!sec[0] || !locker_say(i, sec, 0.8))
	{
		g_LkReminders--
		if (++g_LkFails[i] < 3)
			g_LkReminded[i] = false
	}
}

// Freeze time is over: the hold promises are checked 20 s in
locker_round_live()
{
	if (!g_LkOn || !lk_live())
		return
	remove_task(TASK_LK_JUDGE)
	for (new i = 0; i < g_LkN; i++)
	{
		if (equal(g_LkKind[i], "promise") && equal(g_LkAct[i], "hold") && equal(g_LkState[i], "open"))
		{
			set_task(20.0, "task_lk_judge", TASK_LK_JUDGE)
			return
		}
	}
}

// Whether a place is the spot ("b": the radar's BombsiteB, "b", "b side"; "long": LongA, Long)
bool:lk_at(const place[], const spot[])
{
	if (!place[0] || !spot[0])
		return false
	new p[32]
	new n
	for (new k = 0; place[k] && n < charsmax(p); k++)
	{
		new c = place[k]
		if (c >= 'A' && c <= 'Z')
			c += 32
		if (c != ' ' && c != '_' && c != '-')
			p[n++] = c
	}
	p[n] = 0
	if (spot[1] == 0 && (spot[0] == 'a' || spot[0] == 'b'))
	{
		new s[2]
		s[0] = spot[0]
		return equal(p, s) || (p[0] == spot[0] && equal(p[1], "side")) || equal(p, fmt("bombsite%s", s)) || equal(p, fmt("site%s", s))
			|| equal(p, fmt("%ssite", s))
	}
	return contain(p, spot) != -1 || (equal(spot, "mid") && contain(p, "middle") != -1)
}

public task_lk_judge()
{
	if (!g_LkOn || !lk_live())
		return
	new bool:changed
	for (new i = 0; i < g_LkN; i++)
	{
		if (!equal(g_LkKind[i], "promise") || !equal(g_LkAct[i], "hold") || !equal(g_LkState[i], "open"))
			continue
		new who = lk_person(i)
		if (!who || !is_user_alive(who) || get_user_team(who) != 2)
			continue
		new place[32]
		place_of(who, place, charsmax(place))
		new bool:there = lk_at(place, g_LkWhat[i])
		g_LkOf[i]++
		if (there)
			g_LkHeld[i]++
		changed = true
		server_print("[locker] moment %d hold %s: at ^"%s^" -> %s (%d of %d)", g_LkId[i], g_LkWhat[i], place, there ? "held" : "not there", g_LkHeld[i], g_LkOf[i])
		// (called out once when it's broken twice; praised once after three held)
		if (!there && g_LkOf[i] - g_LkHeld[i] >= 2 && !g_LkCalled[i])
			g_LkCalled[i] = locker_say(i, "locker_broken", 0.6)
		else if (there && g_LkHeld[i] >= 3 && !g_LkPraised[i] && g_LkHeld[i] == g_LkOf[i])
			g_LkPraised[i] = locker_say(i, "locker_kept", 0.6)
	}
	if (changed)
		locker_write()
}

// A gun the person dropped reaching the bot it was promised to: taken, not just walked over (a
// bot whose slot is full touches the box and leaves it; the game removes a box it takes from)
public fw_lk_box_touch(box, toucher)
{
	if (!pev_valid(box) || !(pev(box, pev_flags) & FL_KILLME))
		return HAM_IGNORED
	// (a drop promised in Play, outside Career: gm_botchat.sma promise_*)
	promise_box_touch(box, toucher)
	if (!g_LkOn || toucher < 1 || toucher > MaxClients || !is_user_bot(toucher) || !is_user_alive(toucher))
		return HAM_IGNORED
	new owner = pev(box, pev_owner)
	if (owner < 1 || owner > MaxClients || owner == toucher)
		return HAM_IGNORED
	new model[40]
	pev(box, pev_model, model, charsmax(model))
	new name[32]
	get_user_name(toucher, name, charsmax(name))
	for (new i = 0; i < g_LkN; i++)
	{
		if (g_LkDropped[i] || !equal(g_LkKind[i], "promise") || !equal(g_LkAct[i], "drop") || !equali(name, g_LkBot[i]) || !lk_is(owner, g_LkPerson[i]))
			continue
		if (!equal(model, fmt("models/w_%s.mdl", g_LkWhat[i])))
			continue
		g_LkDropped[i] = 1
		server_print("[locker] moment %d: the %s reached %s", g_LkId[i], g_LkWhat[i], name)
		locker_say(i, "locker_drop_kept", 1.0)
		locker_write()
	}
	return HAM_IGNORED
}

// career_talk_result.txt for the app
locker_write()
{
	if (!g_LkOn)
		return
	new path[160]
	get_datadir(path, charsmax(path))
	add(path, charsmax(path), "/gamemodes/career_talk_result.txt")
	new f = fopen(path, "wt")
	if (!f)
		return
	fprintf(f, "; Written by gm_botchat on a Career night: what it saw of the Locker room's promises (the app reads it after the night).^n")
	fprintf(f, "id=%s^n", g_LkMatch)
	for (new i = 0; i < g_LkN; i++)
		if (g_LkOf[i] || g_LkDropped[i] || g_LkSaid[i])
			fprintf(f, "%d held=%d of=%d dropped=%d said=%d^n", g_LkId[i], g_LkHeld[i], g_LkOf[i], g_LkDropped[i], g_LkSaid[i])
	fclose(f)
}

// gm_locker_show: what's loaded, who's here, and each bot's lines for the model
public cmd_locker_show()
{
	if (!g_LkOn)
	{
		server_print("[locker] nothing from the Locker room tonight")
		return PLUGIN_HANDLED
	}
	server_print("[locker] night %s, %d moments, round %d, %d reminders", g_LkMatch, g_LkN, g_LkRounds, g_LkReminders)
	for (new i = 0; i < g_LkN; i++)
	{
		new bot = lk_bot(i), who = lk_person(i), line[LK_TEXT + 40]
		lk_line(i, who, line, charsmax(line))
		server_print("  %d %s -> %s [%s%s] %s %s %s | %s | held %d/%d dropped %d said %d", g_LkId[i], g_LkBot[i], g_LkPerson[i], bot ? "bot here" : "bot away",
			who ? ", person here" : "", g_LkKind[i], g_LkAct[i], g_LkWhat[i], line, g_LkHeld[i], g_LkOf[i], g_LkDropped[i], g_LkSaid[i])
	}
	// (the [memory] text each bot would give the model for its person now)
	for (new id = 1; id <= MaxClients; id++)
	{
		if (!is_user_connected(id) || !is_user_bot(id))
			continue
		for (new h = 1; h <= MaxClients; h++)
		{
			new m[400]
			if (h != id && locker_memory_text(id, h, m, charsmax(m)))
			{
				new bn[32], hn[32]
				get_user_name(id, bn, charsmax(bn))
				get_user_name(h, hn, charsmax(hn))
				server_print("  [memory] %s about %s: remembers: %s", bn, hn, m)
			}
		}
	}
	return PLUGIN_HANDLED
}

// (gm_botchat_selftest) a Career teammate's words: the clan is the host's, never "my clan"
selftest_locker(&pass, &fail)
{
	static const IN[][] = { "welcome to my clan!", "Welcome To My Clan", "my clan, my server, my rules", "enemy clan is bad", "academy clan lol", "join my clan pls", "gg, my team was bad" }
	static const OUT[][] = { "welcome to the clan!", "welcome to the clan", "our clan, our server, my rules", "enemy clan is bad", "academy clan lol", "join the clan pls", "gg, my team was bad" }
	for (new i = 0; i < sizeof IN; i++)
	{
		new t[LANG_LINE]
		copy(t, charsmax(t), IN[i])
		lk_own_swap(t, charsmax(t))
		new bool:ok = bool:equal(t, OUT[i])
		ok ? pass++ : fail++
		server_print("[selftest] %s career clan words ^"%s^" -> ^"%s^"", ok ? "PASS" : "FAIL", IN[i], t)
	}
}
