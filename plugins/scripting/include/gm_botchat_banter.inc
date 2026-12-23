/*
 * gm_botchat_banter.inc - small talk (part of gm_botchat.sma, which includes it once).
 *
 * The model talks about whatever its prompt shows it, so with its kills, money, gun and the score in
 * every prompt "how's your night" got "0/0 right now". A line that's only small talk is asked with
 * the bot's card and that conversation, and nothing of the game (banter_prompt); a reply that's still
 * only numbers and places is tried once more, then the written line is said (banter_gamey).
 */

new Float:g_BanterTill[33]      // a person's small talk goes on till then (what they say next belongs to it)
new Regex:g_RxStat = REGEX_PATTERN_FAIL, Regex:g_RxGameWord = REGEX_PATTERN_FAIL

// A line about the game ("how many kills", "where are they"): answered from the game. msg is normalized
bool:banter_game(const msg[])
{
	static const W[][] = { "kill", "kills", "killed", "killing", "frag", "frags", "score", "round", "rounds", "bomb", "c4", "site",
		"plant", "planted", "defuse", "awp", "awps", "ak", "m4", "deagle", "glock", "usp", "gun", "guns", "weapon", "ammo", "reload", "hp",
		"health", "armor", "kevlar", "eco", "flash", "flashes", "smoke", "nade", "nades", "grenade", "grenades", "rush", "push", "enemy",
		"enemies", "camp", "camper", "camping", "spawn", "tunnel", "tunnels", "rotate", "flank", "cover", "follow", "ct", "cts", "clutch", "ace",
		"headshot", "hs", "hack", "hacks", "hacker", "hacking", "cheat", "cheating", "aimbot", "wallhack", "lag", "lagging", "ping", "knife",
		"shoot", "shot", "shooting", "winning", "losing", "we win", "we won", "we lost", "we lose", "where are they", "where is he",
		"this map", "next map", "nextmap", "timeleft", "stuck", "afk", "buy", "drop me", "your money", "much money", "money do you", "my back", "they are" }
	return any_in(msg, W, sizeof W)
}

// The line without the words that only fill it ("so how are you guys doing tonight" -> "how are you doing")
banter_plain(const msg[], out[], len)
{
	static const FILL[][] = { "guys", "man", "dude", "bro", "mate", "lads", "boys", "everyone", "everybody", "yo", "hey", "so", "well", "um", "uh",
		"just", "really", "kinda", "all", "both", "right now", "tonight", "today", "actually", "honestly", "then", "hi", "hello", "ok" }
	copy(out, len, msg)
	replace_all(out, len, "yall", "you")
	replace_all(out, len, ",", " ")
	for (new i = 0; i < sizeof FILL; i++)
		if (word_in(out, FILL[i]))
			replace_word(out, len, FILL[i], " ")
	while (contain(out, "  ") != -1)
		replace_all(out, len, "  ", " ")
	trim(out)
}

// Small talk the older lists don't know, as a section ([r_irl_...], [r_howru]). early: before the bait
// lists ("my girlfriend dumped me" isn't bait); else whatever they left. msg is normalized
bool:banter_section(const msg[], section[], len, bool:early)
{
	static c[160]
	banter_plain(msg, c, charsmax(c))
	if (!c[0] || banter_game(msg))
		return false
	if (early)
	{
		static const SAD[][] = { "broke up", "dumped", "gf left", "girlfriend left", "wife left", "boyfriend left", "feeling down", "feel down", "kinda down",
			"bad day", "rough day", "shit day", "shitty day", "worst day", "bad night", "rough night", "bad week", "im sad",
			"feeling sad", "lonely", "stressed", "im sick", "i am sick", "a cold", "the flu", "headache", "hate my job", "hate work", "hate my boss",
			"hate school", "school sucks", "work sucks", "job sucks", "failed my", "hate mondays", "flunked", "didnt pass", "got sick" }
		// real bad news (a death, a hospital, losing a job, a rejection): plain, kind lines only ([r_irl_grave]), never the
		// model and never a joke (the model once answered "didnt get into colleges" with "why, they give free money?")
		static const GRAVE[][] = { "my dog died", "my cat died", "passed away", "got fired", "lost my job", "get into college", "get into any college",
			"get into colleges", "get into uni", "into university", "got rejected", "rejected me", "didnt get the job", "laid off", "got evicted",
			"divorce", "divorced", "funeral", "in the hospital", "in hospital", "has cancer", "got cancer", "my mom died", "my dad died", "my grandma died",
			"my grandpa died", "my grandma passed", "my grandpa passed", "my mom passed", "my dad passed", "lost my mom", "lost my dad",
			"lost my grandma", "lost my grandpa", "lost my dog", "lost my cat", "had to put my", "car accident", "car crash", "miscarriage" }
		static const LOVE[][] = { "you married", "got a wife", "your wife", "my wife", "got kids", "have kids", "any kids", "you got kids", "got a girlfriend",
			"have a girlfriend", "got a gf", "have a gf", "your girlfriend", "you single", "seeing anyone", "my girlfriend", "my gf", "my boyfriend",
			"my husband", "my kid", "my kids", "my son", "my daughter", "your kids" }
		// ("my wife thinks your dick...", "be my gf", "send nudes": bait all the same)
		static const CRUDE[][] = { "be my", "nudes", "nude", "sex", "sexy", "horny", "dick", "pussy", "naked", "porn", "cock", "boobs", "tits", "fuck", "inches" }
		if (any_in(c, CRUDE, sizeof CRUDE))
			return false
		copy(section, len, any_in(c, GRAVE, sizeof GRAVE) ? "r_irl_grave" : any_in(c, SAD, sizeof SAD) ? "r_irl_sad" : any_in(c, LOVE, sizeof LOVE) ? "r_irl_love" : "")
		return section[0] != 0
	}
	static const HOW[][] = { "hows your", "how was your", "you doing alright", "you alright", "doing ok", "doing okay", "you doing good", "how you been", "how have you been", "hows life",
		"how is life", "hows things", "how are things", "hows it hanging", "how are you", "how you doing", "how are you feeling", "how is your", "how is it going" }
	static const UPTO[][] = { "you up to", "been up to", "wyd", "whats new", "anything new", "on your mind", "what did you do", "guess what", "what have you been",
		"what are you doing after", "you doing later", "learning" }
	static const PLANS[][] = { "weekend", "any plans", "plans for", "doing tomorrow", "vacation", "holiday", "holidays", "christmas", "new years", "this summer", "summer break" }
	static const TIRED[][] = { "tired", "exhausted", "sleepy", "cant sleep", "long day", "long week", "home from work", "off work", "from work", "up late", "up so late",
		"be in bed", "come to bed", "to bed", "need sleep", "no sleep", "worn out", "insomnia", "go to sleep" }
	static const BORED[][] = { "bored", "nothing to do", "entertain me", "talk to me", "boring day" }
	static const NEWS[][] = { "my birthday", "new job", "passed my", "day off", "got a raise", "promoted", "i bought", "got a new", "new car", "new pc", "new house", "good mood",
		"great day", "best day", "good day", "im happy", "i am happy", "so happy", "no work", "no school", "graduated", "engaged", "a baby", "getting married" }
	static const TV[][] = { "movie", "movies", "anime", "tv", "tv show", "book", "books", "cinema", "star wars", "simpsons" }
	static const MUSIC[][] = { "music", "listening to", "you listen to", "song", "songs", "band", "bands", "like metal", "hip hop" }
	static const FOOD[][] = { "food", "hungry", "starving", "dinner", "lunch", "breakfast", "pizza", "lasagna", "burger", "burgers", "cooking", "you eat", "eating", "snack", "snacks" }
	static const DRINK[][] = { "beer", "beers", "drinking", "coffee", "energy drinks", "energy drink", "wine", "whiskey", "vodka", "drunk" }
	static const PET[][] = { "a cat", "my cat", "your cat", "cats", "a dog", "my dog", "your dog", "dogs", "pets", "puppy", "kitten", "hamster" }
	static const GAMES[][] = { "other games", "diablo", "warcraft", "wc3", "quake", "starcraft", "doom", "half life", "playing this game", "playing cs", "to a lan", "been to lan" }
	static const KIND[][] = { "love you", "youre funny", "you are funny", "youre cool", "you are cool", "you are nice", "youre nice", "you sound like", "you like me",
		"best friend", "miss you", "proud of you", "you are awesome", "youre awesome", "appreciate you", "favorite person", "my friends" }
	static const FAV[][] = { "favorite", "favourite", "would you rather", "do you like", "believe in", "would you do", "million dollars", "best band", "your dream", "you dream", "rate your",
		"superpower", "if you could", "aliens", "ghosts", "summer or winter", "you prefer", "ever been to", "worst thing about", "best thing about", "best thing that" }
	static const TALK[][] = { "tell me something", "tell us something", "tell me about", "your deal", "lets talk", "lets chat", "chill and talk", "have a chat",
		"hobby", "hobbies", "you lift", "workout", "the gym", "sports", "football", "soccer", "basketball", "your town", "your city", "your brother", "your dad", "what pc",
		"your pc", "my pc", "my computer", "your computer", "you having fun", "make me laugh", "my mom", "my dad", "my brother", "my boss", "my neighbor", "my car", "your car", "your job" }
	copy(section, len, any_in(c, HOW, sizeof HOW) ? "r_howru" : any_in(c, PLANS, sizeof PLANS) ? "r_irl_plans" : any_in(c, NEWS, sizeof NEWS) ? "r_irl_news"
		: any_in(c, TIRED, sizeof TIRED) ? "r_irl_tired" : any_in(c, BORED, sizeof BORED) ? "r_irl_bored" : any_in(c, KIND, sizeof KIND) ? "r_irl_kind"
		: any_in(c, UPTO, sizeof UPTO) ? "r_irl_upto" : any_in(c, TV, sizeof TV) ? "r_irl_tv" : any_in(c, MUSIC, sizeof MUSIC) ? "r_irl_music"
		: any_in(c, PET, sizeof PET) ? "r_irl_pet" : any_in(c, DRINK, sizeof DRINK) ? "r_irl_drink" : any_in(c, FOOD, sizeof FOOD) ? "r_irl_food"
		: any_in(c, GAMES, sizeof GAMES) ? "r_irl_games" : any_in(c, FAV, sizeof FAV) ? "r_irl_fav" : any_in(c, TALK, sizeof TALK) && !word_in(c, "something nice about") ? "r_irl_talk" : "")
	static const AWAKE[][] = { "whos awake", "who is awake", "whos up", "who is up", "whos there", "anyone up" }
	if (!section[0] && any_in(c, AWAKE, sizeof AWAKE))
		copy(section, len, "r_group_here")
	// "what are you doing" between rounds; in one it may well be about what the bot's doing
	if (!section[0] && (g_Freeze || g_RoundOver) && word_in(c, "what are you doing"))
		copy(section, len, "r_irl_upto")
	return section[0] != 0
}

// The sections only banter_section gives (an order in the same line comes first)
bool:banter_new(const section[])
{
	static const S[][] = { "upto", "plans", "tired", "bored", "news", "sad", "love", "kind", "tv", "fav", "talk" }
	for (new i = 0; i < sizeof S; i++)
		if (equal(section, "r_irl_", 6) && equal(section[6], S[i]))
			return true
	return false
}

// A section that's small talk whoever says it
bool:banter_is(const section[])
{
	static const S[][] = { "r_howru", "r_age", "r_from", "r_weather", "r_job", "r_life", "r_vibe", "r_story", "r_here", "r_group_here", "r_hi", "t_hi", "t_howru" }
	if (equal(section, "r_irl", 5) || equal(section, "t_irl", 5))
		return true
	for (new i = 0; i < sizeof S; i++)
		if (equal(section, S[i]))
			return true
	return false
}

// Nothing to do but talk: dead, freeze time, the round over
bool:banter_calm(bot)
{
	return g_Freeze || g_RoundOver || !is_user_alive(bot)
}

// Busy with the round: fighting, the bomb down, the last one left
bool:banter_clutch(bot)
{
	if (banter_calm(bot))
		return false
	if (in_combat(bot))
		return true
	if (teams_off())
		return false
	new mates
	for (new i = 1; i <= MaxClients; i++)
		if (i != bot && is_user_alive(i) && get_user_team(i) == get_user_team(bot))
			mates++
	return g_BombPlanted || !mates
}

// What `bot`'s answer to `human`'s line is: BANTER_TALK, BANTER_CHECK or 0
banter_ask(bot, human, const asked[], const section[])
{
	// (bots among themselves, right after a person's small talk: that goes on)
	if (is_user_bot(human) && human != g_TestAsker)
		return get_gametime() < g_BanterTill[0] && equal(section, "r_banter") ? BANTER_TALK : 0
	new Float:now = get_gametime(), msg[160], own[24]
	copy(msg, charsmax(msg), asked)
	normalize(msg)
	if (banter_game(msg))
	{
		g_BanterTill[human] = 0.0
		return 0
	}
	// "who's alive": the game's, without anyone's numbers
	if (word_in(msg, "alive") || word_in(msg, "dead"))
		return BANTER_CHECK
	// "hows it going", "whats up" with the round on the line: the usual prompt
	if ((equal(section, "r_howru") || equal(section, "r_hi") || equal(section, "r_vibe")) && count_words(msg) <= 4 && banter_clutch(bot)
		&& !word_in(msg, "night") && !word_in(msg, "day"))
		return BANTER_CHECK
	social_section(msg, own, charsmax(own))
	// (orders and everything with its own facts or answer stay as they are)
	new bool:open = equal(section, "r_named") || equal(section, "r_ack") || equal(section, "r_question") || equal(section, "r_group") || equal(section, "t_", 2)
		|| equal(section, "r_lol") || equal(section, "r_np") || equal(section, "r_sorry") || equal(section, "r_how")
	if (banter_is(section) || (open && (banter_is(own) || now < g_BanterTill[human])))
	{
		g_BanterTill[human] = now + 60.0
		g_BanterTill[0] = now + 20.0
		return BANTER_TALK
	}
	return open ? BANTER_CHECK : 0
}

// How much longer a chat with a person goes on when it's small talk: lines, and the seconds between them
banter_lines(human, bot)
{
	return get_gametime() < g_BanterTill[human] ? (banter_calm(bot) ? 3 : 1) : 0
}

Float:banter_gap(human, bot)
{
	return get_gametime() < g_BanterTill[human] && banter_calm(bot) ? 40.0 : 20.0
}

// ---- what a person said in small talk, past the chat ring (AI Conversation v5's [memory]) ----
// The last BANTER_FACTS lines each person said that are small talk with something in them (3+
// words, not about the game); the userid says whose they are (a new person in the slot starts
// empty). banter_prompt shows the newest 3 not in its [chat] as [memory] ... Milo said: "...",
// as the v5 training rows have them (banter/train/mem5.py)
#define BANTER_FACTS 12
#define BANTER_WIN   6      // earlier lines of the conversation in [chat] (v4: 4)
new g_BtSaid[33][BANTER_FACTS][100], g_BtSaidN[33], g_BtSaidUser[33]

banter_note(id, const text[])
{
	if (id < 1 || id > MaxClients || !is_user_connected(id))
		return
	new low[128]
	copy(low, charsmax(low), text)
	normalize(low)
	if (count_words(low) < 3 || banter_game(low) || banter_gamey(text))
		return
	new uid = get_user_userid(id)
	if (g_BtSaidUser[id] != uid)
	{
		g_BtSaidUser[id] = uid
		g_BtSaidN[id] = 0
	}
	if (g_BtSaidN[id] == BANTER_FACTS)
	{
		for (new k = 1; k < BANTER_FACTS; k++)
			copy(g_BtSaid[id][k - 1], charsmax(g_BtSaid[][]), g_BtSaid[id][k])
		g_BtSaidN[id]--
	}
	copy(g_BtSaid[id][g_BtSaidN[id]], charsmax(g_BtSaid[][]), text)
	// (the prompt's [memory] shows its start: never half a letter, which is broken UTF-8 in the request)
	ls_utf8_trim(g_BtSaid[id][g_BtSaidN[id]++])
}

// The words of a line, lowercase, letters and digits only (24 at most)
banter_words(const s[], w[][24], most)
{
	new n, k
	for (new i = 0; ; i++)
	{
		new c = s[i]
		if (c >= 'A' && c <= 'Z')
			c += 32
		if ((c >= 'a' && c <= 'z') || (c >= '0' && c <= '9'))
		{
			if (n < most && k < 23)
				w[n][k++] = c
		}
		else if (k)
		{
			if (n < most)
				w[n][k] = 0
			n++
			k = 0
		}
		if (!s[i])
			break
	}
	return min(n, most)
}

// Whether two lines share a word that means something (3+ letters, not a filler, not the bot's name - "frod, my dog..."
// would match every line said to it; "dog" and "dogs" are one)
bool:banter_overlap(const a[], const b[], const me[])
{
	new nm[24][24]
	banter_words(me, nm, 1)
	static const STOP[][] = { "the", "and", "you", "your", "what", "whats", "was", "again", "its", "did", "how", "that", "this", "for",
		"with", "are", "have", "has", "just", "like", "lol", "about", "they", "them", "she", "her", "his", "him", "who", "why", "when",
		"where", "can", "not", "but", "all", "now", "get", "got", "said", "say", "tell", "told", "remember", "too", "yeah", "yes", "know" }
	new wa[24][24], wb[24][24], na = banter_words(a, wa, 24), nb = banter_words(b, wb, 24)
	for (new i = 0; i < na; i++)
	{
		new la = strlen(wa[i])
		if (la < 3)
			continue
		new bool:stop
		for (new s = 0; s < sizeof STOP && !stop; s++)
			if (equal(wa[i], STOP[s]))
				stop = true
		new ln = strlen(nm[0])
		if (stop || (ln >= 3 && (equal(wa[i], nm[0], min(la, ln)))))
			continue
		for (new j = 0; j < nb; j++)
		{
			new lb = strlen(wb[j])
			if (equal(wa[i], wb[j]) || (lb == la + 1 && wb[j][la] == 's' && equal(wa[i], wb[j], la)) || (la == lb + 1 && wa[i][lb] == 's' && equal(wa[i], wb[j], lb)))
				return true
		}
	}
	return false
}

// [memory] you said: "..." / "..." · Milo said: "..." / "...": the bot's own older lines to them (2) and what
// they said before (3), whatever [chat] doesn't show already. Nothing: no line
banter_memory(bot, human, const me[], const hn[], const idx[HIST], first, const shown[HIST], ns, bool:asked, out[], len)
{
	new mine[2], nm, parts, bool:young = persona_minor(bot)
	for (new k = first - 1; k >= 0 && nm < 2; k--)
	{
		new i = idx[k]
		if (g_HistId[i] == bot && equal(g_HistWho[i], me) && equal(g_HistTo[i], hn) && !banter_gamey(g_HistText[i]) && !(young && minor_unsafe(g_HistText[i])))
			mine[nm++] = i
	}
	new line[400]
	copy(line, charsmax(line), "[memory] ")
	if (nm)
	{
		add(line, charsmax(line), "you said: ")
		for (new j = nm - 1; j >= 0; j--)
			add(line, charsmax(line), fmt("%s^"%s^"", j == nm - 1 ? "" : " / ", hist_shown(mine[j])))
		parts++
	}
	if (human >= 1 && human <= MaxClients && g_BtSaidUser[human] == get_user_userid(human) && g_BtSaidN[human])
	{
		new nf, top = g_BtSaidN[human] - 1
		// (only what they said before the line it answers: an answer can be asked a moment after newer lines came in)
		if (asked && ns)
			for (new f = top; f >= 0; f--)
				if (equal(g_BtSaid[human][f], hist_shown(shown[ns - 1])))
				{
					top = f - 1
					break
				}
		// the ones that share a word with the line it answers first ("whats my dogs name" - "my dog is called biscuit"),
		// then the newest; 3 at most, said in the order they came
		new bool:pick[BANTER_FACTS]
		for (new pass = 0; pass < 2; pass++)
			for (new f = top; f >= 0 && nf < 3; f--)
			{
				if (pick[f])
					continue
				new bool:dup
				for (new s = 0; s < ns && !dup; s++)
					if (equal(hist_shown(shown[s]), g_BtSaid[human][f]))
						dup = true
				if (dup || (young && minor_unsafe(g_BtSaid[human][f])) || (pass == 0 && !(asked && ns && banter_overlap(g_HistText[shown[ns - 1]], g_BtSaid[human][f], me))))
					continue
				pick[f] = true
				nf++
			}
		if (nf)
		{
			add(line, charsmax(line), fmt("%s%s said: ", parts ? " ^xC2;^xB7; " : "", hn))
			new j
			for (new f = 0; f < BANTER_FACTS; f++)
				if (pick[f])
					add(line, charsmax(line), fmt("%s^"%s^"", j++ ? " / " : "", g_BtSaid[human][f]))
			parts++
		}
	}
	if (parts)
		add(out, len, fmt("%s^n", line))
}

// [game] [card] [people] [memory] [chat] Name>To: - what was said between these two lately, the line it answers,
// and what other bots said to that already
banter_prompt(bot, human, const me[], const hn[], const idx[HIST], n, asked, out[], len)
{
	new tmp[HIST], nt, post, low[128], first = asked, bool:young = persona_minor(bot), bool:grp = gc_pair(bot, human)
	model_static(bot, out, len)
	for (new k = asked - 1; k >= 0 && nt < BANTER_WIN; k--)
	{
		new i = idx[k]
		if (g_RoundNo - g_HistRound[i] > 3)
			break
		first = k
		new bool:theirs = g_HistId[i] == human && equal(g_HistWho[i], hn) && (equal(g_HistTo[i], me) || equal(g_HistTo[i], "all") || equal(g_HistTo[i], "team"))
		new bool:tothem = g_HistBot[i] && equal(g_HistTo[i], hn)
		// (a group talk: what the others in it said too, each with their name - owner 2026-12-23)
		new bool:group = grp && gc_in(g_HistId[i])
		if (!theirs && !tothem && !group)
			continue
		// (game talk before it would be what the answer's about; nothing crude in front of a persona under 18)
		if (young && minor_unsafe(g_HistText[i]))
			continue
		copy(low, charsmax(low), g_HistText[i])
		normalize(low)
		if (banter_game(low) || banter_gamey(g_HistText[i]))
			continue
		tmp[nt++] = i
	}
	new shown[HIST], ns = nt
	for (new k = 0; k < nt; k++)
		shown[k] = tmp[k]
	if (asked >= 0)
		shown[ns++] = idx[asked]
	banter_memory(bot, human, me, hn, idx, asked >= 0 ? first : 0, shown, ns, asked >= 0, out, len)
	add(out, len, "[chat]")
	for (new k = nt - 1; k >= 0; k--)
		banter_line(tmp[k], out, len)
	if (asked >= 0)
		banter_line(idx[asked], out, len, true)
	else
		add(out, len, "^n-")
	for (new k = asked + 1; asked >= 0 && k < n && post < 2; k++)
		if (g_HistBot[idx[k]] && g_HistId[idx[k]] != bot && !banter_gamey(g_HistText[idx[k]]) && !(young && minor_unsafe(g_HistText[idx[k]])))
		{
			banter_line(idx[k], out, len)
			post++
		}
	add(out, len, fmt("^n%s>%s:", me, hn))
}

banter_line(i, out[], len, bool:asked = false)
{
	// (the model takes "how r u" for "how did you", and doesn't know "wyd": in words it knows)
	if (asked)
	{
		new msg[128]
		copy(msg, charsmax(msg), g_HistText[i])
		normalize(msg)
		static const HOW[][] = { "how are you", "hru", "how are you?", "hows it going", "hows it going?" }
		for (new k = 0; k < sizeof HOW; k++)
			if (equal(msg, HOW[k]))
			{
				add(out, len, fmt("^n%s>%s: hows your night going", g_HistWho[i], g_HistTo[i]))
				return
			}
		if (equal(msg, "wyd") || equal(msg, "wyd?"))
		{
			add(out, len, fmt("^n%s>%s: what are you up to", g_HistWho[i], g_HistTo[i]))
			return
		}
	}
	add(out, len, fmt("^n%s>%s%s: %s", g_HistWho[i], g_HistTo[i], g_HistVoice[i] ? " (voice)" : "", hist_shown(i)))
}

// A reply to small talk that's about the numbers: kills, the score, money, hp; or a short one with
// nothing in it but the game ("buy armor and play", "mid")
bool:banter_gamey(const said[])
{
	static bool:made
	new ret, err[96]
	if (!g_Regex)
		return false
	if (!made)
	{
		made = true
		g_RxStat = regex_compile("\b\d{1,2} ?(-|/|and) ?\d{1,2}\b(?!/)(?! ?(am|pm))|\b(\d+|no|zero) (kills?|deaths?|frags?|hp)\b|\b\d+hp\b|\$\d|\bround \d|\b(we|we'?re|were|im|i'?m) (up|down|ahead|behind|winning|losing)( (by )?\d|$)|\b(we'?re|we are) (winning|losing)\b|\bdied to\b|\bwe lead\b|\b(go|rush|went) [ab]\b|\b[ab] site\b|\b(win|play) (the |this )?round\b", ret, err, charsmax(err), "i")
		g_RxGameWord = regex_compile("\b(armou?r|glock|usp|deagle|ak|ak47|m4|m4a1|awp|bomb|site|cts?|ts|t side|ct side|freeze( time)?|this round|next round|round|eco|flank|rush|plant|defuse|long a|mid|tunnels|spawn|dust2?|enem(y|ies)|kills?|alive|dead|died)\b", ret, err, charsmax(err), "i")
		if (g_RxStat < REGEX_OK || g_RxGameWord < REGEX_OK)
			log_amx("gm_botchat: the small talk check doesn't compile (%s)", err)
	}
	// ("10/10", "24/7": not a score)
	if (contain(said, "/10") == -1 && contain(said, "24/7") == -1 && contain(said, "9 to 5") == -1 && contain(said, "9-5") == -1
		&& g_RxStat >= REGEX_OK && regex_match_c(said, g_RxStat, ret) > 0)
		return true
	return count_words(said) <= 6 && g_RxGameWord >= REGEX_OK && regex_match_c(said, g_RxGameWord, ret) > 0
}

// Said in a fight: the first bit of it
banter_short(bot, said[])
{
	if (!in_combat(bot) || strlen(said) <= 32)
		return
	for (new i = 6; said[i]; i++)
		if ((said[i] == ',' || said[i] == '.' || said[i] == '?') && said[i + 1] == ' ')
		{
			said[said[i] == '?' ? i + 1 : i] = 0
			return
		}
}

// ---- "what is pickle doing", "wheres pickle", "is pickle alive": asked about a teammate ----
// Answered by another teammate from what the game shows (the dead are spectating): where they
// are, fighting, planting, holding still or on the move, dead. Written lines ([r_mate_*], {carrier}
// is the teammate's name); not the model: it took "what is pickle doing" for "what are you doing".

// The line asks about the one called `name` (lowercase); msg is normalized
bool:mate_phrase(const msg[], const name[])
{
	static const P[][] = { "what is x doing", "whats x doing", "what x doing", "what is x even doing", "whats x even doing", "wtf is x doing", "wtf x doing",
		"what the hell is x doing", "what the fuck is x doing", "wth is x doing", "what is x up to", "whats x up to", "where is x", "wheres x", "where x at",
		"where did x go", "is x alive", "x alive", "x still alive", "is x still alive", "is x dead", "x dead", "hows x doing", "how is x doing",
		"is x ok", "whats up with x", "x where", "where is x going", "wheres x going", "where is x even going", "wheres x even going",
		"what is x camping" }
	new c[160]
	copy(c, charsmax(c), msg)
	if (!word_in(c, name))
		return false
	replace_word(c, charsmax(c), name, "x")
	// ("pickle, where are you?" asks pickle where it is: theirs to answer, not about them)
	static const YOU[][] = { "where are you", "where r you", "where you", "you at", "where were you", "wheres your", "where is your", "where did you" }
	if (any_in(c, YOU, sizeof YOU))
		return false
	return any_in(c, P, sizeof P)
}

// Said about that one, not to them ("gill has the bomb and hes... where is he even going?"): a "he" later
// in the line is them ("gill, where is he?" asks gill about someone else)
bool:mate_told(const msg[], const name[])
{
	static const V[][] = { "has", "is", "was", "went", "just", "keeps", "got", "had", "did", "does", "said" }
	new w[48]
	for (new i = 0; i < sizeof V; i++)
	{
		formatex(w, charsmax(w), "%s %s", name, V[i])
		if (word_in(msg, w))
			return true
	}
	return false
}

// Asked about the one called `name`, by name or as "he" after a line about them
bool:mate_about(const msg[], const name[])
{
	return mate_phrase(msg, name) || (mate_told(msg, name) && (mate_phrase(msg, "he") || mate_phrase(msg, "she")))
}

// The teammate `id` asks about (0 none)
mate_asked(id, const msg[])
{
	new t = get_user_team(id), parts[4][24]
	if (teams_off() || (t != 1 && t != 2))
		return 0
	for (new i = 1; i <= MaxClients; i++)
	{
		if (i == id || !is_user_connected(i) || get_user_team(i) != t)
			continue
		new n = name_parts(i, parts, 4)
		for (new p = 0; p < n; p++)
			if (strlen(parts[p]) >= 3 && mate_about(msg, parts[p]))
				return i
	}
	return 0
}

// The section for what `m` is up to, and its context ({carrier} its name, {place}, {left})
mate_section(m, out[], len)
{
	new mn[32]
	short_name(m, mn, charsmax(mn))
	copy(g_CtxCarrier, charsmax(g_CtxCarrier), mn)
	if (!is_user_alive(m))
	{
		// (dead since before this round: not in yet, or waiting to spawn)
		copy(out, len, g_MateDiedAt[m] > g_RoundLiveAt - 20.0 && !g_Freeze ? "r_mate_dead" : "r_mate_spawn")
		return
	}
	copy(g_CtxPlace, charsmax(g_CtxPlace), g_Place[m])
	new them
	for (new i = 1; i <= MaxClients; i++)
		if (is_user_alive(i) && get_user_team(i) == 3 - get_user_team(m))
			them++
	if (them)
		formatex(g_CtxLeft, charsmax(g_CtxLeft), "%d", them)
	new Float:v[3]
	pev(m, pev_velocity, v)
	new Float:speed = floatsqroot(v[0] * v[0] + v[1] * v[1])
	if (g_Freeze || g_RoundOver)
		copy(out, len, "r_mate_wait")
	else if (in_combat(m) || bot_target(m))
		copy(out, len, "r_mate_fight")
	else if (get_user_team(m) == 1 && user_has_weapon(m, CSW_C4) && !g_BombPlanted)
		copy(out, len, "r_mate_bomb")
	else if (speed < 40.0)
		copy(out, len, them == 1 ? "r_mate_clutch" : "r_mate_still")
	else
		copy(out, len, "r_mate_move")
}

// Someone asked about a teammate: one of their team says what that one's doing. True: handled
bool:mate_heard(id, const msg[], bool:team)
{
	new m = mate_asked(id, msg)
	if (!m)
		return false
	new mn[32]
	get_user_name(m, mn, charsmax(mn))
	trace_add(g_TrSection, charsmax(g_TrSection), fmt("r_mate:%s %s", mn, is_user_alive(m) ? "alive" : "dead"))
	// another teammate bot that can see it (dead ones first: they're watching), else the one asked about
	new best, bs, t = get_user_team(id)
	for (new i = 1; i <= MaxClients; i++)
	{
		if (i == id || i == m || !is_user_connected(i) || !is_user_bot(i) || get_user_team(i) != t || g_AiState[i] || !can_answer(i, id))
			continue
		new s = (is_user_alive(i) ? 1 : 3) + random_num(0, 1) - (named_busy(i, get_gametime()) ? 2 : 0)
		if (s > bs)
		{
			bs = s
			best = i
		}
	}
	new section[24], bool:self
	if (!best && is_user_bot(m) && is_user_alive(m) && can_answer(m, id) && !g_AiState[m])
	{
		best = m
		self = true
	}
	trace_bot(best)
	new Float:chance = get_pcvar_num(g_pLevel) >= 3 ? 1.0 : get_pcvar_num(g_pLevel) == 2 ? 0.9 : 0.6
	if (!best || random_float(0.0, 1.0) > chance)
	{
		trace_add(g_TrDecision, charsmax(g_TrDecision), best ? "chance" : "no one to answer")
		return true
	}
	if (self)
	{
		// (asked about itself in the third person: where it is, as "where are you" gets)
		answer(best, "r_whereme", id, team, random_float(0.3, 1.0))
		trace_add(g_TrDecision, charsmax(g_TrDecision), "self")
		return true
	}
	mate_section(m, section, charsmax(section))
	trace_add(g_TrSection, charsmax(g_TrSection), section)
	trace_add(g_TrDecision, charsmax(g_TrDecision), answer(best, section, id, team, random_float(0.3, 1.0)) ? "reply" : "no line")
	g_CtxCarrier[0] = g_CtxPlace[0] = g_CtxLeft[0] = 0
	return true
}

// (selftest) lines of a [r_mate_*] section sayable with a teammate's name and enemies left, with or without a place
mate_lines(const section[], bool:place)
{
	new Array:list
	if (!TrieGetCell(g_Sections, section, list))
		return 0
	copy(g_CtxCarrier, charsmax(g_CtxCarrier), "tank")
	copy(g_CtxLeft, charsmax(g_CtxLeft), "2")
	copy(g_CtxPlace, charsmax(g_CtxPlace), place ? "long a" : "")
	new raw[LANG_LINE], n
	for (new i = 0; i < ArraySize(list); i++)
	{
		ArrayGetString(list, i, raw, charsmax(raw))
		new bar = contain(raw, "|")
		if (bar > 0 && ctx_ok(raw[bar + 1]))
			n++
	}
	g_CtxCarrier[0] = g_CtxLeft[0] = g_CtxPlace[0] = 0
	return n
}
