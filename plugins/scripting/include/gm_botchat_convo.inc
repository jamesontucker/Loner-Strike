/*
 * gm_botchat_convo.inc - who a person's line answers, "what did you say", and bots' own threads (part of
 * gm_botchat.sma, which includes it once).
 *
 * 2.0 review: "I sometimes ask bots to repeat themselves or say 'what did you say' and they don't pick up that
 * I'm asking them to follow up. Same thing when I respond to one of the bots on voice chat ... they don't realise
 * I'm responding to them." A thread with a person only started when a bot's line was said to that person; a line
 * to everyone (most of them: "wtf my aim", "anyone else lagging") was answered by whoever the dice picked, and
 * "what did you say" was read as a new line ("what" -> a shrug from a random bot).
 *
 * The bots' lines people heard lately (cv_note): who said it, when, its words, its section, on the mic or typed,
 * to the team or all, to whom. A person's line soon after one (CV_WINDOW; a line said on the mic a little longer,
 * it may have played late) is read as an answer to the bot that fits it best (cv_pick): the newest, one said to
 * them, a question, the same channel (a voice reply most likely answers a voice line), their words matching its
 * words; the clear winner carries on with them (continue_thread), always answering the first time. Not when the
 * line names someone else, is an order (read before this), or is to everyone ("guys", "gg all"). Two that fit
 * about as well: the newer answers, now and then with "me?" ([r_me]).
 *
 * "what did you say", "huh", "say that again", "repeat that", "what was that" (other languages: their phrases
 * in orders/<lang>.ini become these): the bot whose line they heard last says it again, as it was, or with
 * "i said" in front, or that it was nothing much ([r_repeat], {said}). "again", "do it again" stay the
 * last order once more (again_said).
 *
 * Bots' own threads: a line ending in ">bt_..." opens one (botchat-threads.ini: an opener, then answers that
 * answer it, then a comeback or a closer; written so each stage fits every line of the one before). Two bots,
 * now and then a third stepping in; each turn the one it answers, after its typing time; it ends when a line
 * asks for nothing more. With AI Conversation on, each next line is the model's, written from the chat so far
 * (the thread's lines are in its [chat]; the written line is its fallback). One thread at a time, a minute or
 * more apart (more at a quieter chat level, in deathmatch and in matches), never in a tense moment (the bomb
 * down, the last one alive, a fight). A person stepping in has the floor: the bot they answer carries on with
 * them, and the bots' own thread stops there.
 */

#define CV_LINES 10
#define CV_WINDOW 14.0        // a person's line this soon after a bot's may well be an answer to it
#define CV_VOICE_SLACK 4.0    // a line handed to the mic may have played a few seconds after it was handed over
#define CV_AGAIN_WINDOW 30.0  // "what did you say" about a line this old at most

new g_CvBot[CV_LINES], g_CvUser[CV_LINES], Float:g_CvAt[CV_LINES], g_CvText[CV_LINES][LANG_LINE], g_CvSec[CV_LINES][24]
new bool:g_CvVoice[CV_LINES], g_CvTeam[CV_LINES], g_CvTo[CV_LINES], g_CvPos
// a person's line read as an answer to a bot: that bot answers this turn (continue_thread), and the next too, mostly
new g_CvReplyBot[33], Float:g_CvReplyAt[33]

// A bot's line was said or typed (task_say): for who may be answering it. team: 0 all chat, else that team
cv_note(bot, const text[], const section[], bool:voice, team, to, bool:tagged, bool:raw)
{
	if (!(1 <= bot <= MaxClients) || !text[0])
		return
	new k = g_CvPos
	g_CvPos = (g_CvPos + 1) % CV_LINES
	g_CvBot[k] = bot
	g_CvUser[k] = get_user_userid(bot)
	g_CvAt[k] = get_gametime()
	copy(g_CvText[k], charsmax(g_CvText[]), text)
	copy(g_CvSec[k], charsmax(g_CvSec[]), section)
	g_CvVoice[k] = voice
	g_CvTeam[k] = team
	g_CvTo[k] = to
	bt_said(bot, to, tagged, raw)
	gc_said(bot, section, voice, team, to)
}

// The bot that said a line of the list
cv_bot(k)
{
	return (0 <= k < CV_LINES) ? g_CvBot[k] : 0
}

// A line's words, lowercase, without the "@" and the reply tag
cv_plain(const text[], out[], len)
{
	copy(out, len, text[text[0] == '@' ? 1 : 0])
	new t = contain(out, ">")
	if (t >= 0)
		out[t] = 0
	trim(out)
	strtolower(out)
}

// Content words the person's line shares with the bot's (4+ letters, not the everyday ones), 2 at most
cv_shared(const msg[], const line[])
{
	new rest[LANG_LINE], word[32], n
	copy(rest, charsmax(rest), line)
	for (new i = 0; rest[i]; i++)
		if (rest[i] == ',' || rest[i] == '.' || rest[i] == '!' || rest[i] == '?')
			rest[i] = ' '
	while (rest[0] && n < 2)
	{
		strtok2(rest, word, charsmax(word), rest, charsmax(rest), ' ', TRIM_FULL)
		if (strlen(word) >= 4 && !common_word(word) && word_in(msg, word))
			n++
	}
	return n
}

// The bot line (a slot of the list) the person's line most likely answers, -1 none. ambig: another fits about as
// well. typed: what they said was typed (else said, through voice to text). window: how old a line may be
// (0: CV_WINDOW)
cv_pick(id, const msg[], bool:team, bool:typed, &bool:ambig, Float:window = 0.0)
{
	ambig = false
	if (window <= 0.0)
		window = CV_WINDOW
	new Float:now = get_gametime(), best = -1, Float:bs = 0.0, Float:second = 0.0, newest = -1, other = -1
	new t = get_user_team(id), seen[33]
	// ("you", "u", "bro" with no name: to the one who was just talking - owner 2026-12-23, bots should know from
	// context when you talk to them or answer them)
	new bool:cue = word_in(msg, "you") || word_in(msg, "u") || word_in(msg, "ur") || word_in(msg, "your") || word_in(msg, "bro")
		|| word_in(msg, "dude") || word_in(msg, "bruh") || word_in(msg, "mate")
	for (new back = 0; back < CV_LINES; back++)
	{
		new k = (g_CvPos - 1 - back + CV_LINES) % CV_LINES
		new b = g_CvBot[k]
		if (!b || seen[b])
			continue
		// (each bot's newest line only)
		seen[b] = 1
		new Float:age = now - g_CvAt[k], Float:win = window + (g_CvVoice[k] ? CV_VOICE_SLACK : 0.0)
		if (age > win || b == id || !is_user_connected(b) || get_user_userid(b) != g_CvUser[k] || !is_user_bot(b))
			continue
		// (team chat stays in the team; a line to the other team's chat they never saw)
		if ((team && get_user_team(b) != t) || (g_CvTeam[k] && g_CvTeam[k] != t))
			continue
		// (said to someone else, a person or a bot: theirs to answer, unless it was this person's to begin with)
		if (g_CvTo[k] && g_CvTo[k] != id && !is_user_bot(g_CvTo[k]))
			continue
		if (!can_answer(b, id))
			continue
		if (newest < 0)
			newest = k
		new line[LANG_LINE]
		cv_plain(g_CvText[k], line, charsmax(line))
		new Float:s = 2.0 * (1.0 - age / win)
		if (g_CvTo[k] == id)
			s += 3.0
		if (contain(line, "?") != -1)
			s += age < 8.0 ? 2.0 : 1.5
		// (said in team chat right after a teammate's line there - a callout, a question: that's who it answers)
		if (team && g_CvTeam[k] && age < 8.0)
			s += 1.0
		// (the group talk they're both in: gm_botchat_convo.inc's group talk below)
		if (gc_in(b) && gc_in(id))
			s += 0.5
		if (!typed && g_CvVoice[k])
			s += 1.5
		else if (typed && !g_CvVoice[k])
			s += 0.5
		if (quoted(msg, line))
			s += 2.5
		else
			s += float(cv_shared(msg, line))
		if (k == newest)
			s += cue ? 1.5 : 0.5
		if (s > bs)
		{
			second = bs
			other = best
			bs = s
			best = k
		}
		else if (s > second)
		{
			second = s
			other = k
		}
	}
	// (a line from a while back with nothing else for it isn't a reply: plain recency reaches ~8 s for a typed line,
	// the whole window for one on the mic or one said to them)
	if (best < 0 || bs < 0.8)
		return -1
	ambig = second > 0.0 && bs - second < 1.0
	// (two that fit about as well: the newer one answers, never both)
	if (ambig && other >= 0 && g_CvAt[other] > g_CvAt[best])
		best = other
	return best
}

// The person's line answers a bot they just heard: that bot's thread with them, set up for continue_thread to carry
// on (true: answered already, "me?"). to: the bot they named (0 none); section: what their line is (classify)
bool:cv_adopt(id, const msg[], const section[], to, bool:team, bool:typed)
{
	// (said to everyone, or naming someone: not a reply to the last one talking)
	if (crowd_words(msg) || (to && !is_user_bot(to)))
		return false
	new bool:ambig, k = cv_pick(id, msg, team, typed, ambig)
	if (k < 0)
		return false
	new bot = g_CvBot[k]
	if (to && to != bot)
		return false
	new Float:now = get_gametime()
	// (already its thread, and fresh: continue_thread has it)
	if (g_ThreadBot[id] == bot && now - g_ThreadAt[id] < CV_WINDOW)
	{
		g_CvReplyBot[id] = bot
		g_CvReplyAt[id] = now
		return false
	}
	// two that fit about as well, and "you" in it: now and then the newer one checks ("me?")
	if (ambig && !to && weak_section(section) && (word_in(msg, "you") || word_in(msg, "u")) && random_num(1, 3) == 1
		&& answer(bot, "r_me", id, team, 0.0))
	{
		thread_said(id, bot, g_CvSec[k], g_CvText[k])
		return true
	}
	g_ThreadBot[id] = bot
	g_ThreadTurns[id] = 1
	copy(g_ThreadTopic[id], charsmax(g_ThreadTopic[]), g_CvSec[k][0] ? g_CvSec[k] : "r_ack")
	g_ThreadAt[id] = g_CvAt[k]
	copy(g_ThreadLine[id], charsmax(g_ThreadLine[]), g_CvText[k])
	g_CvReplyBot[id] = bot
	g_CvReplyAt[id] = now
	// (a person stepping into the bots' own thread has the floor: it stops there)
	bt_joined(id, bot)
	return false
}

// This turn of continue_thread is a person's answer to a bot's line (cv_adopt): it answers (first turn) or mostly
// answers (later turns) - a conversation, not a coin toss
Float:cv_reply_chance(id, bot, Float:chance)
{
	if (g_CvReplyBot[id] != bot || get_gametime() - g_CvReplyAt[id] > 2.0)
		return chance
	g_CvReplyBot[id] = 0
	return g_ThreadTurns[id] <= 1 ? 1.0 : floatmax(chance, 0.8)
}

// "what did you say", "huh", "say that again" (in English after understand(): other languages' phrases are in
// orders/<lang>.ini). msg is normalized
bool:cv_again_words(const msg[])
{
	new c[64]
	copy(c, charsmax(c), msg)
	for (new i = 0; c[i]; i++)
		if (c[i] == ',' || c[i] == '.' || c[i] == '!' || c[i] == '?')
			c[i] = ' '
	while (replace_string(c, charsmax(c), "  ", " ")) {}
	trim(c)
	if (!c[0])
		return contain(msg, "?") != -1
	// (a name or "man" around it: "what did you say bob", "huh man")
	// (not "sorry" or "hmm" alone: an apology, a pause; not "what now": an order asked for)
	static const AGAIN[][] = { "what", "wat", "wut", "wha", "huh", "pardon", "sorry what", "what was that",
		"what did you say", "what did u say", "what did you just say", "what u say", "what you say", "wdys", "wdym", "what do you mean",
		"say again", "say that again", "say it again", "come again", "repeat", "repeat that", "repeat please", "please repeat",
		"can you repeat", "can you repeat that", "could you repeat that", "can you say that again", "didnt hear", "didnt hear you",
		"i didnt hear", "i didnt hear you", "didnt catch that", "i didnt catch that", "what was that again", "say what", "you what" }
	static const FILL[][] = { "man", "dude", "bro", "mate", "lol", "sorry", "uh", "um", "again" }
	for (new pass = 0; pass < 2; pass++)
	{
		for (new i = 0; i < sizeof AGAIN; i++)
			if (equal(c, AGAIN[i]))
				return true
		// (the second time without a filler word at either end)
		new bool:cut
		for (new f = 0; f < sizeof FILL && !cut; f++)
		{
			new l = strlen(FILL[f]), n = strlen(c)
			if (n > l + 1 && equal(c, FILL[f], l) && c[l] == ' ')
			{
				copy(c, charsmax(c), c[l + 1])
				cut = true
			}
			else if (n > l + 1 && equal(c[n - l], FILL[f]) && c[n - l - 1] == ' ')
			{
				c[n - l - 1] = 0
				cut = true
			}
		}
		if (!cut)
			break
	}
	return false
}

// "what did you say": the bot whose line they heard says it again (true: handled). A bot named gets it if it spoke
new g_CvSaid[LANG_LINE]

bool:cv_again_heard(id, const msg[], to, bool:team, bool:typed)
{
	// ("bob what did you say": the words without the name)
	new body[128]
	if (to)
		strip_names(id, msg, body, charsmax(body))
	if (!cv_again_words(to ? body : msg))
		return false
	new k = -1
	if (to)
	{
		for (new back = 0; back < CV_LINES && k < 0; back++)
		{
			new j = (g_CvPos - 1 - back + CV_LINES) % CV_LINES
			if (g_CvBot[j] == to && get_gametime() - g_CvAt[j] <= CV_AGAIN_WINDOW)
				k = j
		}
	}
	else
	{
		new bool:ambig
		k = cv_pick(id, msg, team, typed, ambig, CV_AGAIN_WINDOW)
	}
	if (k < 0)
		return false
	new bot = g_CvBot[k]
	if (!is_user_connected(bot) || get_user_userid(bot) != g_CvUser[k] || !can_answer(bot, id) || g_AiState[bot])
		return false
	// (its own words, as they were typed or said: no "@", no reply tag)
	cv_plain(g_CvText[k], g_CvSaid, charsmax(g_CvSaid))
	if (!g_CvSaid[0])
		return false
	trace_bot(bot)
	trace_add(g_TrSection, charsmax(g_TrSection), "r_repeat")
	trace_add(g_TrDecision, charsmax(g_TrDecision), "said again")
	// (a team line said again in team chat; the thread goes on from it. A written line, never the model's: the
	// point is the same words)
	new bool:tm = team || g_CvTeam[k] != 0, text[LANG_LINE]
	g_CtxOther = id
	new bool:ok = pick_line(bot, "r_repeat", text, charsmax(text), true)
	g_CtxOther = 0
	g_CvSaid[0] = 0
	if (!ok)
		return false
	queue(bot, id, text, 1, tm, typing_time(text, 0.3, 0.9), "r_repeat")
	thread_said(id, bot, g_CvSec[k], g_CvText[k])
	return true
}

// A line with {said} is usable only while a line is being said again (g_CvSaid set)
bool:cv_said_ok(const text[])
{
	return g_CvSaid[0] != 0 || contain(text, "{said}") == -1
}

// {said} in [r_repeat]: the line being said again. False when the line has {said} and no line is remembered to put
// in (pick_line then drops it, so "{said}" never reaches chat or voice)
bool:cv_fill(text[], len)
{
	if (contain(text, "{said}") == -1)
		return true
	if (!cv_said_ok(text))
		return false
	replace_string(text, len, "{said}", g_CvSaid)
	return true
}

// ---- bots' own threads ---------------------------------------------------------------------

new bool:g_BtOn, g_BtA, g_BtB, g_BtC, g_BtTurn, Float:g_BtAt, Float:g_BtNext, g_BtHuman, bool:g_BtTeam

// The gap before the next thread may start: by the chat level, longer in deathmatch and in matches
Float:bt_gap()
{
	new lv = get_pcvar_num(g_pLevel)
	new Float:g = lv >= 3 ? random_float(45.0, 90.0) : lv == 2 ? random_float(90.0, 180.0) : random_float(150.0, 300.0)
	if (dm_like() || match_like())
		g *= 2.0
	return g
}

// A thread may start from this bot now: not while one's on, not too soon after the last, not in a tense moment
bool:bt_may_start(bot)
{
	new Float:now = get_gametime()
	if (g_BtOn && now - g_BtAt < 25.0)
		return false
	if (now < g_BtNext || !get_pcvar_num(g_pLevel) || g_Career)
		return false
	if (is_user_alive(bot) && (banter_clutch(bot) || fighting(bot)))
		return false
	// (the bomb down mid-round: the living have other things on their minds)
	if (g_BombPlanted && !g_RoundOver && is_user_alive(bot))
		return false
	return true
}

// A line was said: a thread line moves the thread on, or ends it when it asked for nothing more (a written line
// without a reply tag; the model's lines go on or stop by ai_finish, bt_model_more)
bt_said(bot, to, bool:tagged, bool:raw)
{
	if (!g_BtOn || get_gametime() - g_BtAt > 30.0)
	{
		g_BtOn = false
		return
	}
	if (bot != g_BtA && bot != g_BtB && bot != g_BtC)
		return
	g_BtAt = get_gametime()
	if (!tagged && !raw && to && is_user_bot(to))
		g_BtOn = false
}

// A person answered one of the thread's bots: they have the floor, the bots' own thread stops
bt_joined(id, bot)
{
	if (g_BtOn && (bot == g_BtA || bot == g_BtB || bot == g_BtC))
	{
		g_BtHuman = id
		g_BtOn = false
		// (the bots that were talking stay in it, with the person: a group talk)
		gc_person(id, bot, "", false)
		gc_add(g_BtA)
		gc_add(g_BtB)
		gc_add(g_BtC)
	}
}

// One bot can answer another here (alive or not, as the chat shows it)
bool:bt_can(who, prev, bool:team)
{
	return who && who != prev && is_user_connected(who) && is_user_bot(who) && !bot_afk(who) && !g_AiState[who]
		&& (!team || get_user_team(who) == get_user_team(prev)) && can_answer(who, prev) && !named_busy(who, get_gametime())
}

// A line asked for an answer (">tag", MAX_CHAIN deep at most): who answers, and whether. id said it, other is who it
// was to or about. A thread's ("bt_"): the one it answers, now and then a third stepping in; the model writes it when
// it's on. Any other tag ("hack", "ns_thanks"): the one it's about if a bot, else another, as before
bt_next(id, other, const tag[], chain, bool:team)
{
	new bool:thread = equal(tag, "bt_", 3)
	new Float:now = get_gametime()
	if (thread && !chain)
	{
		if (!bt_may_start(id))
			return
		g_BtOn = true
		g_BtA = id
		g_BtB = g_BtC = 0
		g_BtTurn = 1
		g_BtAt = now
		g_BtHuman = 0
		g_BtTeam = team
		g_BtNext = now + bt_gap()
	}
	else if (thread && !g_BtOn)
		return
	new who
	if (other && is_user_bot(other) && bt_can(other, id, team))
		who = other
	// (a third one steps in now and then, from the second answer on)
	if (thread && chain >= 1 && (!who || random_num(1, 4) == 1))
	{
		for (new tries = 0; tries < 4; tries++)
		{
			new c = team ? any_bot_on(get_user_team(id), id) : any_bot(id)
			if (c && c != other && bt_can(c, id, team))
			{
				who = c
				g_BtC = c
				break
			}
		}
	}
	if (!who)
	{
		for (new tries = 0; tries < 4 && !who; tries++)
		{
			new c = team ? any_bot_on(get_user_team(id), id) : any_bot(id)
			if (bt_can(c, id, team))
				who = c
		}
	}
	if (!who)
	{
		if (thread)
			g_BtOn = false
		return
	}
	if (!thread)
	{
		// (an answer asked for is mostly given: a question left hanging reads as nobody listening)
		want(who, fmt("r_%s", tag), id, 0.7, -1.0, chain + 1, team)
		return
	}
	if (!g_BtB && who != g_BtA)
		g_BtB = who
	g_BtTurn++
	// (the opener goes unanswered now and then, as on a real server; once going, it goes on)
	if (!chain && random_float(0.0, 1.0) > 0.85)
	{
		g_BtOn = false
		return
	}
	set_task(random_float(0.6, 1.8), "task_bt_reply", who, fmt("%d %d %d %s", id, chain + 1, team ? 1 : 0, tag), 48)
}

// A thread's next line: the model's when it's on and free (from the chat so far: the speakers, the mode, what
// happened), else the written one from [r_<tag>]
public task_bt_reply(const data[], who)
{
	new a[6], c[4], t[4], tag[24]
	parse(data, a, charsmax(a), c, charsmax(c), t, charsmax(t), tag, charsmax(tag))
	new prev = str_to_num(a), chain = str_to_num(c), bool:team = str_to_num(t) == 1
	// (a person stepped in, or the thread ended meanwhile)
	if (!g_BtOn || !bt_can(who, prev, team))
	{
		g_BtOn = false
		return
	}
	new section[32]
	formatex(section, charsmax(section), "r_%s", tag)
	cap_count(get_gametime())
	if (model_on() && model_fmt() >= 9 && model_busy() < 2)
	{
		g_BanterDepth[who] = chain
		g_SecondModel = true
		new bool:ok = answer(who, section, prev, team, 0.0, true)
		g_SecondModel = false
		if (ok)
			return
	}
	new text[LANG_LINE]
	g_CtxOther = prev
	new bool:ok = pick_line(who, section, text, charsmax(text), true)
	g_CtxOther = 0
	if (!ok)
	{
		g_BtOn = false
		return
	}
	queue(who, prev, text, min(chain, MAX_CHAIN), team, -1.0, section)
}

// The model wrote a thread's line (ai_finish, delay: when it's said): the other one may answer back, less likely each
// turn, five lines at most; else the thread ends with this line (true: it's one of the thread's)
bool:bt_model_more(bot, other, bool:team, Float:delay)
{
	if (!g_BtOn || !(bot == g_BtA || bot == g_BtB || bot == g_BtC) || !is_user_connected(other) || !is_user_bot(other))
		return false
	static const Float:GO_ON[] = { 0.85, 0.7, 0.5, 0.35, 0.3 }
	new d = clamp(g_BtTurn - 1, 0, sizeof GO_ON - 1)
	// (three in it: a line or so more)
	if (g_BtTurn < (g_BtC ? 6 : 5) && random_float(0.0, 1.0) < GO_ON[d])
	{
		g_BtTurn++
		// more than two: now and then the one who hasn't spoken for a bit takes the turn, or one more steps in
		// (from the second line on, not one in a fight or a tense moment) - owner 2026-12-23, group talk
		new next = other
		new rest = bot != g_BtA && other != g_BtA ? g_BtA : bot != g_BtB && other != g_BtB ? g_BtB : bot != g_BtC && other != g_BtC ? g_BtC : 0
		if (rest && bt_can(rest, bot, team) && !fighting(rest) && random_num(1, 3) == 1)
			next = rest
		else if (!g_BtC && g_BtTurn >= 3 && random_num(1, 4) == 1)
		{
			for (new tries = 0; tries < 4; tries++)
			{
				new c = team ? any_bot_on(get_user_team(bot), bot) : any_bot(bot)
				if (c && c != other && c != g_BtA && c != g_BtB && bt_can(c, bot, team) && gc_calm(c) && !fighting(c))
				{
					g_BtC = next = c
					break
				}
			}
		}
		set_task(delay + random_float(1.2, 2.5), "task_bt_reply", next, fmt("%d %d %d banter", bot, g_BtTurn, team ? 1 : 0), 48)
	}
	else
		g_BtOn = false
	return true
}

// ---- group talk -----------------------------------------------------------------------------
// Owner 2026-12-23: "a group could talk together". A person talking with a bot (continue_thread), a person stepping
// into the bots' own thread (bt_joined), or a line to everyone a few bots answered: the ones in it (GC_MOST at most,
// bots and people) are a group talk. After a line of it, now and then another one in it - or one more, not in a
// fight - says something too, a few seconds later and only if nobody spoke meanwhile: to that line ([r_banter], the
// model writing it from the chat when AI Conversation is on), or to the person's last question when it's a fresh
// one this bot hasn't answered. One line at a time; the chat's own caps (rate_capped, a bot's lines a minute) still
// hold. It ends when its lines are used (GC_LINES, more while a person keeps talking in it), when it goes quiet,
// at the round's end, or with nobody left. A person's line to it is answered by the one it fits (cv_pick: the
// newer of two that fit about as well, one answer only), and any of the others may chime in after.

#define GC_MOST 4                // in one group talk at most (bots and people)
#define GC_LINES 10              // lines a group talk has to start with
#define GC_PERSON_MORE 3         // more for each line a person says in it
#define GC_LINES_MOST 30
#define GC_IDLE 25.0             // nothing said this long: it's over (on the mic: GC_IDLE_VOICE)
#define GC_IDLE_VOICE 45.0

new bool:g_GcOn, g_GcMask, g_GcHuman, g_GcLines, g_GcBudget, Float:g_GcAt, g_GcSerial, g_GcSec[24], Float:g_GcAskAt
new bool:g_GcVoice, Float:g_GcSaidAt[33]

bool:gc_fresh()
{
	return g_GcOn && get_gametime() - g_GcAt < (g_GcVoice ? GC_IDLE_VOICE : GC_IDLE)
}

gc_end()
{
	g_GcOn = false
	g_GcMask = 0
	g_GcHuman = 0
}

gc_count()
{
	new n
	for (new i = 1; i <= MaxClients; i++)
		if (g_GcMask & (1 << (i & 31)))
			n++
	return n
}

// In the group talk going on now
bool:gc_in(id)
{
	return 1 <= id <= MaxClients && (g_GcMask & (1 << (id & 31))) != 0 && gc_fresh()
}

// Both in it: the model's prompt keeps the group's lines (model_prompt, banter_prompt)
bool:gc_pair(a, b)
{
	return gc_in(a) && gc_in(b)
}

// One more in it, room permitting (true: in it)
bool:gc_add(id)
{
	if (!g_GcOn || !(1 <= id <= MaxClients) || !is_user_connected(id))
		return false
	new bit = 1 << (id & 31)
	if (g_GcMask & bit)
		return true
	if (gc_count() >= GC_MOST)
		return false
	g_GcMask |= bit
	return true
}

// Left the game
gc_drop(id)
{
	g_GcMask &= ~(1 << (id & 31))
	if (g_GcHuman == id)
		g_GcHuman = 0
	if (gc_count() < 2)
		gc_end()
}

// Not a tense moment for this one (alive in a clutch, the bomb down mid-round)
bool:gc_calm(id)
{
	return !is_user_alive(id) || !(banter_clutch(id) || (g_BombPlanted && !g_RoundOver))
}

// A person's line went to a bot (continue_thread, a line to everyone a few answered): their group talk, or a new one
gc_person(id, bot, const section[], bool:voice)
{
	if (!(1 <= id <= MaxClients) || !(1 <= bot <= MaxClients) || !get_pcvar_num(g_pLevel))
		return
	new Float:now = get_gametime()
	if (g_GcOn && (!gc_fresh() || g_GcLines >= g_GcBudget))
		gc_end()
	if (!g_GcOn || !(g_GcMask & ((1 << (id & 31)) | (1 << (bot & 31)))))
	{
		gc_end()
		g_GcOn = true
		g_GcLines = 0
		g_GcBudget = GC_LINES
	}
	else
		g_GcBudget = min(g_GcBudget + GC_PERSON_MORE, GC_LINES_MOST)
	gc_add(id)
	gc_add(bot)
	g_GcHuman = id
	g_GcAt = g_GcAskAt = now
	g_GcVoice = voice
	g_GcSerial++
	copy(g_GcSec, charsmax(g_GcSec), section)
}

// A bot's line was said (cv_note): one of the group's moves it on, and another may chime in after it
gc_said(bot, const section[], bool:voice, team, to)
{
	if (!g_GcOn)
		return
	if (!gc_fresh())
	{
		gc_end()
		return
	}
	// (answers to orders, "here" for the bomb: not talk)
	if (ack_section(section))
		return
	// (a line to one in it - an answer to them - brings the one saying it in)
	if (!(g_GcMask & (1 << (bot & 31))) && !(to && (g_GcMask & (1 << (to & 31))) && gc_add(bot)))
		return
	new Float:now = get_gametime()
	g_GcLines++
	g_GcAt = g_GcSaidAt[bot] = now
	g_GcSerial++
	// (its lines used: the talk winds down here)
	if (g_GcLines >= g_GcBudget)
	{
		gc_end()
		return
	}
	new lv = get_pcvar_num(g_pLevel)
	if (!lv || g_Career)
		return
	new Float:p = lv >= 3 ? 0.5 : lv == 2 ? 0.35 : 0.12
	if (match_like() || dm_like())
		p *= 0.5
	// (just the person and one bot: a third joining is rarer than one already in it speaking again)
	if (gc_count() <= 2)
		p *= 0.6
	p *= 1.0 - 0.5 * float(g_GcLines) / float(g_GcBudget)
	p *= 0.6 + 0.4 * floatmin(personality(), 1.5)
	if (random_float(0.0, 1.0) >= p)
		return
	// (after this line was read or heard: a few seconds, a little more on the mic)
	set_task(random_float(2.0, 4.0) + (voice ? 1.5 : 0.0), "task_gc_chime", 0, fmt("%d %d %d", bot, g_GcSerial, team ? 1 : 0), 24)
}

// Who chimes in after prev's line: one in it (mostly), else one more, not in a fight; 0 nobody
gc_pick(prev, bool:team)
{
	new list[GC_MOST], n
	for (new i = 1; i <= MaxClients && n < GC_MOST; i++)
		if ((g_GcMask & (1 << (i & 31))) && i != prev && is_user_bot(i) && bt_can(i, prev, team) && !in_combat(i) && gc_calm(i))
			list[n++] = i
	if (n && (gc_count() >= GC_MOST || random_num(1, 100) <= 70))
		return list[random(n)]
	if (gc_count() < GC_MOST)
	{
		for (new tries = 0; tries < 5; tries++)
		{
			new c = team ? any_bot_on(get_user_team(prev), prev) : any_bot(prev)
			if (c && !(g_GcMask & (1 << (c & 31))) && bt_can(c, prev, team) && !fighting(c) && gc_calm(c))
				return c
		}
	}
	return n ? list[random(n)] : 0
}

// "<prev> <serial> <team>": another one says something after prev's line, if nobody has since
public task_gc_chime(const data[])
{
	new a[4], b[12], c[4]
	parse(data, a, charsmax(a), b, charsmax(b), c, charsmax(c))
	new prev = str_to_num(a), bool:team = str_to_num(c) == 1
	if (!gc_fresh() || str_to_num(b) != g_GcSerial || !is_user_connected(prev) || g_RoundOver)
		return
	new Float:now = get_gametime()
	if (rate_capped(now))
		return
	// (one of it still writing its line: that one is next)
	for (new i = 1; i <= MaxClients; i++)
		if ((g_GcMask & (1 << (i & 31))) && g_AiState[i])
			return
	new who = gc_pick(prev, team)
	if (!who || bot_capped(who, now) || !gc_add(who))
		return
	cap_count(now)
	new human = g_GcHuman
	g_SecondModel = true
	// (its line is the group's next; banter_back doesn't carry it on as well)
	g_BanterDepth[who] = 4
	new bool:ok
	// the person's question, fresh, not answered by this one yet: a second answer to it now and then; else the line
	// just said
	if (human && is_user_connected(human) && !is_user_bot(human) && now - g_GcAskAt < 12.0 && g_GcSaidAt[who] < g_GcAskAt
		&& equal(g_GcSec, "r_", 2) && !weak_section(g_GcSec) && can_answer(who, human) && (!team || get_user_team(who) == get_user_team(human))
		&& random_num(1, 100) <= 40)
		ok = answer(who, g_GcSec, human, team, 0.0, true)
	if (!ok)
		answer(who, "r_banter", prev, team, 0.0, true)
	g_SecondModel = false
	if (!g_AiState[who])
		g_BanterDepth[who] = 0
	g_NamedNext[who] = now + random_float(3.0, 6.0)
	if (g_Tracing)
		trace_bot(who)
}
