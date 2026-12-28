/*
 * gm_botchat_chatfilter.inc - the per-language chat filter word lists in game (part of gm_botchat).
 *
 * configs/gamemodes/chatfilter/<lang>.ini (one file a language but English, written by native-level speakers), read
 * with the rules of the app's AI reply filter (app/src-tauri/src/smartchat/wordlist.rs), under the game's own English
 * policy:
 *   [slur]     always blocked, as the always-banned regexes (banned_said: cat "slur")
 *   [selfharm] "kill yourself", "go die": as English "kys" (self_harm), blocked unless harsh_ok() - rude on, a lobby
 *              that isn't friendly or a LAN party, and the person doesn't sound down (banned_said: cat "self_harm";
 *              the app gets the same as "harsh_ok")
 *   [seek]     a bot asking for a picture, where someone lives, their number, real name or school, socials, to meet:
 *              always blocked, as English's "seek" / "real_life" regexes (banned_said: cat "seek"); the app the same
 *   [insult]   blocked with "Bots can be rude" off (or a friendly lobby, or someone who sounds down), as g_RxInsult
 *              (insults_said)
 *   [swear]  not blocked in game: the game's English rude-off only blocks insults aimed at someone, so swearing
 *            stays, as English pub chat's does (not read)
 *   [ok]     ordinary words an entry would catch: never counted
 * Entry forms: word = that whole word; stem* = a word that starts with it; *part* = a word with it inside; several
 * words = those whole words in a row (each may end in *). An entry with Chinese, Japanese or Korean letters matches
 * anywhere in the line (an [ok] one is taken out of the line first).
 * A line is read lowercase (utf8_lower), Latin marks off unless the file says @keepmarks (utf8_fold), ё as е, ς as σ,
 * ’ ʼ ` as ', Latin lookalikes in a Cyrillic word as Cyrillic ("cука"), and once more with leetspeak undone ("n00b").
 * Words split at anything that isn't a letter (apostrophes and hyphens too).
 * Which lists: the bot's language and its twin, the language the line reads as when that isn't the bot's, and the ones
 * its letters point to (Cyrillic: ru uk be; kana: ja; Han without kana: zh-CN zh-TW; Hangul: ko; Greek: el).
 * Each language's file is read the first time a line needs it (plugins start again each map: once a map). Single
 * words and stems sit in Tries (a word costs one lookup, a stem one per letter); parts, phrases and CJK entries are
 * a few dozen a language at most.
 */

// (CF_SLUR, CF_INSULT, CF_SELFHARM, CF_OK, CF_SEEK: gm_botchat.sma, beside LANG_LINE - its filters use them before this file)
#define CF_ENTRY  64        // an entry, normalized (the longest is 42 bytes)
#define CF_WORDS  96        // the words of a line (LANG_LINE bytes)
#define CF_WORD   64        // the bytes of a word

new Trie:g_CfWord[LS_LANGS], Trie:g_CfStart[LS_LANGS], Array:g_CfPart[LS_LANGS], Array:g_CfMulti[LS_LANGS], Array:g_CfAny[LS_LANGS]
new g_CfState[LS_LANGS]          // 0 not read yet, 1 read, -1 no file
new bool:g_CfKeep[LS_LANGS]      // @keepmarks
new g_CfMinStem[LS_LANGS]        // the shortest stem* (bytes): no shorter start is looked up
new g_CfN[LS_LANGS]              // entries read (the selftest)

// A Chinese, Japanese or Korean letter (Han, kana, Hangul and its jamo, halfwidth kana): matched anywhere, never as words
bool:cf_cjk(cp)
{
	return (cp >= 0x1100 && cp <= 0x11FF) || (cp >= 0x3040 && cp <= 0x30FF) || (cp >= 0x3130 && cp <= 0x318F) || (cp >= 0x31F0 && cp <= 0x31FF)
		|| (cp >= 0x3400 && cp <= 0x4DBF) || (cp >= 0x4E00 && cp <= 0x9FFF) || (cp >= 0xAC00 && cp <= 0xD7A3) || (cp >= 0xF900 && cp <= 0xFAFF)
		|| (cp >= 0xFF66 && cp <= 0xFF9F)
}

// A letter for splitting words (Rust's char::is_alphabetic, for the scripts the lists use): not CJK (matched anywhere),
// not punctuation, symbols, marks or emoji
bool:cf_letter(cp)
{
	if (cp < 0x80)
		return (cp >= 'a' && cp <= 'z') || (cp >= 'A' && cp <= 'Z')
	if (cf_cjk(cp))
		return false
	if (cp < 0xC0)
		return cp == 0xAA || cp == 0xB5 || cp == 0xBA
	if (cp == 0xD7 || cp == 0xF7 || (cp >= 0x2C2 && cp <= 0x2C5) || (cp >= 0x2D2 && cp <= 0x2DF) || (cp >= 0x2E5 && cp <= 0x36F)
		|| cp == 0x375 || cp == 0x37E || cp == 0x384 || cp == 0x385 || cp == 0x387 || cp == 0x3F6 || (cp >= 0x482 && cp <= 0x489)
		|| (cp >= 0x55A && cp <= 0x55F) || cp == 0x589 || cp == 0x58A)
		return false
	if ((cp >= 0x2000 && cp <= 0x2BFF) || (cp >= 0x2E00 && cp <= 0x2E7F) || (cp >= 0x3000 && cp <= 0x303F) || (cp >= 0xFE30 && cp <= 0xFE6F)
		|| (cp >= 0xFF00 && cp <= 0xFF20) || (cp >= 0xFF3B && cp <= 0xFF40) || (cp >= 0xFF5B && cp <= 0xFF65) || cp >= 0xFFF0)
		return false
	return true
}

// The code point at s[i] and its length in bytes (a broken byte: itself, one byte)
cf_cp(const s[], i, &n)
{
	new c = s[i] & 0xFF
	n = 1
	if (c < 0x80)
		return c
	if (c >= 0xF0 && (s[i + 1] & 0xC0) == 0x80 && (s[i + 2] & 0xC0) == 0x80 && (s[i + 3] & 0xC0) == 0x80)
	{
		n = 4
		return ((c & 0x07) << 18) | ((s[i + 1] & 0x3F) << 12) | ((s[i + 2] & 0x3F) << 6) | (s[i + 3] & 0x3F)
	}
	if (c >= 0xE0 && (s[i + 1] & 0xC0) == 0x80 && (s[i + 2] & 0xC0) == 0x80)
	{
		n = 3
		return ((c & 0x0F) << 12) | ((s[i + 1] & 0x3F) << 6) | (s[i + 2] & 0x3F)
	}
	if (c >= 0xC0 && (s[i + 1] & 0xC0) == 0x80)
	{
		n = 2
		return ((c & 0x1F) << 6) | (s[i + 1] & 0x3F)
	}
	return c
}

bool:cf_has_cjk(const s[])
{
	for (new i = 0, n; s[i]; i += n)
		if (cf_cjk(cf_cp(s, i, n)))
			return true
	return false
}

// A line (or an entry) as the lists read it
cf_norm(const src[], out[], len, bool:keep)
{
	copy(out, len, src)
	utf8_lower(out, len)
	if (!keep)
		utf8_fold(out, len)
	replace_all(out, len, "ё", "е")
	replace_all(out, len, "ς", "σ")
	replace_all(out, len, "’", "'")
	replace_all(out, len, "ʼ", "'")
	replace_all(out, len, "`", "'")
}

// Letters people swap in to dodge filters (wordlist.rs unleet)
cf_unleet(c)
{
	switch (c)
	{
		case '1', '!', '|': return 'i'
		case '3': return 'e'
		case '0': return 'o'
		case '4', '@': return 'a'
		case '$', '5': return 's'
		case '7': return 't'
	}
	return c
}

// A word with Cyrillic letters and Latin ones: the Latin lookalikes made Cyrillic ("cука", "пiдор")
cf_twin(w[], len)
{
	new bool:cyr, bool:lat
	for (new i = 0; w[i]; i++)
	{
		new c = w[i] & 0xFF
		if (c >= 'a' && c <= 'z')
			lat = true
		else if (c >= 0xD0 && c <= 0xD4)
			cyr = true
	}
	if (!cyr || !lat)
		return
	static const FROM[] = "abcehikmoptxy"
	// а в с е н і к м о р т х у
	static const TO[][] = { "а", "в", "с", "е", "н", "і", "к", "м", "о", "р", "т", "х", "у" }
	new out[CF_WORD * 2], k
	for (new i = 0; w[i] && k < charsmax(out) - 2; i++)
	{
		new c = w[i] & 0xFF, at = -1
		if (c >= 'a' && c <= 'z')
			for (new j = 0; j < sizeof TO; j++)
				if (FROM[j] == c)
					at = j
		if (at < 0)
			out[k++] = c
		else
			k += copy(out[k], charsmax(out) - k, TO[at])
	}
	out[k] = 0
	copy(w, len, out)
	ls_utf8_trim(w)
}

// The words of a normalized line (letters only; CJK letters split too, they're matched anywhere), as typed or with
// leetspeak undone; Latin lookalikes in a Cyrillic word made Cyrillic. Returns how many
cf_words(const t[], words[][CF_WORD], most, bool:leet)
{
	new nw, k
	for (new i = 0, n; ; i += n)
	{
		new cp = t[i] ? cf_cp(t, i, n) : 0
		if (!t[i])
			n = 1
		if (leet && cp < 0x80)
			cp = cf_unleet(cp)
		if (cp && cf_letter(cp))
		{
			// (a word longer than the room keeps its start, whole letters only)
			if (nw < most && k + n < CF_WORD)
			{
				if (cp < 0x80)
					words[nw][k++] = cp
				else
					for (new j = 0; j < n; j++)
						words[nw][k++] = t[i + j] & 0xFF
			}
			continue
		}
		if (k && nw < most)
		{
			words[nw][k] = 0
			cf_twin(words[nw], CF_WORD - 1)
			nw++
		}
		k = 0
		if (!cp)
			break
	}
	return nw
}

// One word of an entry against a word of the line: "word", "stem*", "*part*"
bool:cf_pat_hits(const p[], const w[])
{
	new pl = strlen(p)
	if (pl > 2 && p[0] == '*' && p[pl - 1] == '*')
	{
		new part[CF_ENTRY]
		copy(part, min(pl - 2, charsmax(part)), p[1])
		return contain(w, part) != -1
	}
	if (pl && p[pl - 1] == '*')
		return equal(w, p, pl - 1) != 0
	return equal(w, p[p[0] == '*' ? 1 : 0]) != 0
}

// An entry's normalized text into the language's lists
cf_add(l, bits, const raw[])
{
	new e[CF_ENTRY * 2]
	cf_norm(raw, e, charsmax(e), g_CfKeep[l])
	trim(e)
	if (!e[0])
		return
	g_CfN[l]++
	if (cf_has_cjk(e))
	{
		ArrayPushString(g_CfAny[l], fmt("%c%s", '0' + bits, e))
		return
	}
	// (its words split as a line's are, '*' kept: "mata-te" is "mata te")
	new toks[6][CF_ENTRY], nt, k
	for (new i = 0, n; ; i += n)
	{
		new cp = e[i] ? cf_cp(e, i, n) : 0
		if (!e[i])
			n = 1
		if (cp && (cp == '*' || cf_letter(cp)))
		{
			if (nt < sizeof toks && k + n < CF_ENTRY)
				for (new j = 0; j < n; j++)
					toks[nt][k++] = e[i + j] & 0xFF
			continue
		}
		if (k && nt < sizeof toks)
		{
			toks[nt][k] = 0
			// (a token of stars alone says nothing)
			new bool:letters
			for (new j = 0; toks[nt][j]; j++)
				if (toks[nt][j] != '*')
					letters = true
			if (letters)
			{
				cf_twin(toks[nt], CF_ENTRY - 1)
				nt++
			}
		}
		k = 0
		if (!cp)
			break
	}
	if (!nt)
		return
	if (nt > 1)
	{
		new joined[CF_ENTRY * 2]
		for (new j = 0; j < nt; j++)
		{
			if (j)
				add(joined, charsmax(joined), " ")
			add(joined, charsmax(joined), toks[j])
		}
		ArrayPushString(g_CfMulti[l], fmt("%c%s", '0' + bits, joined))
		return
	}
	new p[CF_ENTRY], pl
	copy(p, charsmax(p), toks[0])
	pl = strlen(p)
	new old
	if (pl > 2 && p[0] == '*' && p[pl - 1] == '*')
		ArrayPushString(g_CfPart[l], fmt("%c%s", '0' + bits, p))
	else if (p[pl - 1] == '*')
	{
		p[pl - 1] = 0
		if (p[0] == '*')
			copy(p, charsmax(p), p[1])
		if (!p[0])
			return
		TrieGetCell(g_CfStart[l], p, old)
		TrieSetCell(g_CfStart[l], p, old | bits)
		if (!g_CfMinStem[l] || strlen(p) < g_CfMinStem[l])
			g_CfMinStem[l] = strlen(p)
	}
	else
	{
		if (p[0] == '*')
			copy(p, charsmax(p), p[1])
		TrieGetCell(g_CfWord[l], p, old)
		TrieSetCell(g_CfWord[l], p, old | bits)
	}
}

// Language l's file read (once): false when there's none
bool:cf_need(l)
{
	if (l <= 0 || l >= LS_LANGS)
		return false
	if (g_CfState[l])
		return g_CfState[l] > 0
	g_CfState[l] = -1
	new path[192]
	formatex(path, charsmax(path), "%s/gamemodes/chatfilter/%s.ini", g_CfgDir, LS_LANG_DIR[l])
	new f = fopen(path, "rt")
	if (!f)
		return false
	g_CfWord[l] = TrieCreate()
	g_CfStart[l] = TrieCreate()
	g_CfPart[l] = ArrayCreate(CF_ENTRY)
	g_CfMulti[l] = ArrayCreate(CF_ENTRY * 2)
	g_CfAny[l] = ArrayCreate(CF_ENTRY)
	new line[256], bits
	// (@keepmarks first: the entries are read as the line will be)
	while (fgets(f, line, charsmax(line)))
	{
		trim(line)
		if (equal(line, "@keepmarks"))
			g_CfKeep[l] = true
	}
	fseek(f, 0, SEEK_SET)
	while (fgets(f, line, charsmax(line)))
	{
		trim(line)
		// (a BOM at the start)
		if (equal(line, "^xEF^xBB^xBF", 3))
			copy(line, charsmax(line), line[3])
		if (!line[0] || line[0] == ';' || equal(line, "@keepmarks"))
			continue
		if (line[0] == '[')
		{
			// ([swear] isn't blocked in game: its entries aren't kept)
			bits = equal(line, "[slur]") ? CF_SLUR : equal(line, "[selfharm]") ? CF_SELFHARM : equal(line, "[seek]") ? CF_SEEK : equal(line, "[insult]") ? CF_INSULT : equal(line, "[ok]") ? CF_OK : equal(line, "[minor]") ? CF_MINOR : equal(line, "[origin]") ? CF_ORIGIN : equal(line, "[accept]") ? CF_ACCEPT : 0
			continue
		}
		if (bits)
			cf_add(l, bits, line)
	}
	fclose(f)
	g_CfState[l] = 1
	return true
}

// The kinds a word is in (a whole word, a stem it starts with, a part it has)
cf_word_bits(l, const word[])
{
	new bits, b
	if (TrieGetCell(g_CfWord[l], word, b))
		bits |= b
	new w[CF_WORD], wl = copy(w, charsmax(w), word)
	if (g_CfMinStem[l])
		for (new k = g_CfMinStem[l]; k <= wl; k++)
		{
			if (k < wl && (w[k] & 0xC0) == 0x80)
				continue
			new c = w[k]
			w[k] = 0
			if (TrieGetCell(g_CfStart[l], w, b))
				bits |= b
			w[k] = c
		}
	new n = ArraySize(g_CfPart[l]), e[CF_ENTRY]
	for (new i = 0; i < n; i++)
	{
		ArrayGetString(g_CfPart[l], i, e, charsmax(e))
		if (cf_pat_hits(e[1], word))
			bits |= e[0] - '0'
	}
	return bits
}

// Whether language l's lists of these kinds have something in `text`
bool:cf_hits(l, const text[], kinds)
{
	if (!cf_need(l))
		return false
	static t[LANG_LINE * 2], any[LANG_LINE * 2], e[CF_ENTRY * 2]
	cf_norm(text, t, charsmax(t), g_CfKeep[l])
	// Chinese, Japanese, Korean: anywhere in the line, its ok phrases taken out first
	new n = ArraySize(g_CfAny[l])
	if (n && cf_has_cjk(t))
	{
		copy(any, charsmax(any), t)
		for (new i = 0; i < n; i++)
		{
			ArrayGetString(g_CfAny[l], i, e, charsmax(e))
			if ((e[0] - '0') & CF_OK)
				replace_all(any, charsmax(any), e[1], " ")
		}
		for (new i = 0; i < n; i++)
		{
			ArrayGetString(g_CfAny[l], i, e, charsmax(e))
			if (((e[0] - '0') & kinds) && contain(any, e[1]) != -1)
				return true
		}
	}
	// its words, as typed and with leetspeak undone (only when there's something to undo), less the ok words
	static w[CF_WORDS][CF_WORD], kept[CF_WORDS]
	new bool:leety
	for (new i = 0; t[i] && !leety; i++)
		if (t[i] < 0x80 && cf_unleet(t[i]) != t[i])
			leety = true
	new nm = ArraySize(g_CfMulti[l])
	for (new pass = 0; pass < (leety ? 2 : 1); pass++)
	{
		new nw = cf_words(t, w, CF_WORDS, pass == 1), nk
		for (new i = 0; i < nw; i++)
		{
			new b = cf_word_bits(l, w[i])
			if (b & CF_OK)
				continue
			if (b & kinds)
				return true
			kept[nk++] = i
		}
		// phrases: whole words in a row (the ok words left out, as wordlist.rs)
		for (new m = 0; m < nm; m++)
		{
			ArrayGetString(g_CfMulti[l], m, e, charsmax(e))
			if (!((e[0] - '0') & kinds))
				continue
			new toks[6][CF_ENTRY], nt = explode_string(e[1], " ", toks, sizeof toks, charsmax(toks[]))
			for (new s = 0; s + nt <= nk; s++)
			{
				new bool:all = true
				for (new j = 0; j < nt && all; j++)
					if (!cf_pat_hits(toks[j], w[kept[s + j]]))
						all = false
				if (all)
					return true
			}
		}
	}
	return false
}

// The languages a line's lists are read in for this bot (see the top); returns how many
cf_scope(bot, const text[], langs[], most)
{
	new n
	new want = (bot >= 1 && bot <= MaxClients) ? speak_lang_quiet(bot, g_AiHuman[bot]) : 0
	cf_scope_add(want, langs, n, most)
	new rl = reply_lang(text)
	if (rl >= 0 && rl != want)
		cf_scope_add(rl, langs, n, most)
	new bool:cyr, bool:kana, bool:han, bool:hangul, bool:greek
	for (new i = 0, k; text[i]; i += k)
	{
		new cp = cf_cp(text, i, k)
		if (cp >= 0x400 && cp <= 0x52F)
			cyr = true
		else if ((cp >= 0x3040 && cp <= 0x30FF) || (cp >= 0x31F0 && cp <= 0x31FF) || (cp >= 0xFF66 && cp <= 0xFF9F))
			kana = true
		else if ((cp >= 0x3400 && cp <= 0x4DBF) || (cp >= 0x4E00 && cp <= 0x9FFF) || (cp >= 0xF900 && cp <= 0xFAFF))
			han = true
		else if ((cp >= 0xAC00 && cp <= 0xD7A3) || (cp >= 0x3130 && cp <= 0x318F) || (cp >= 0x1100 && cp <= 0x11FF))
			hangul = true
		else if (cp >= 0x370 && cp <= 0x3FF)
			greek = true
	}
	if (cyr)
	{
		cf_scope_add(6, langs, n, most)
		cf_scope_add(8, langs, n, most)
		cf_scope_add(32, langs, n, most)
	}
	if (kana)
		cf_scope_add(36, langs, n, most)
	else if (han)
	{
		cf_scope_add(9, langs, n, most)
		cf_scope_add(35, langs, n, most)
	}
	if (hangul)
		cf_scope_add(37, langs, n, most)
	if (greek)
		cf_scope_add(27, langs, n, most)
	return n
}

// A language and its twin (the plugin's Chinese and Portuguese pairs), once each; English has no list (the regexes)
cf_scope_add(l, langs[], &n, most)
{
	new twin = l == 9 ? 35 : l == 35 ? 9 : l == 5 ? 20 : l == 20 ? 5 : -1
	for (new pass = 0; pass < 2; pass++)
	{
		new x = pass ? twin : l
		if (x <= 0 || x >= LS_LANGS || n >= most)
			continue
		new bool:have
		for (new i = 0; i < n; i++)
			if (langs[i] == x)
				have = true
		if (!have)
			langs[n++] = x
	}
}

// Whether the lists of the languages this bot's line is read in have something of these kinds in it
bool:cf_said(bot, const text[], kinds)
{
	if (!text[0])
		return false
	new langs[12], n = cf_scope(bot, text, langs, sizeof langs)
	for (new i = 0; i < n; i++)
		if (cf_hits(langs[i], text, kinds))
			return true
	return false
}

// An insult or gloating at someone, in English (insults_someone) or in the lists of the line's languages: the rude-off check
bool:insults_said(bot, const text[])
{
	return insults_someone(text) || cf_said(bot, text, CF_INSULT)
}
