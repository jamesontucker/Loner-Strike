/*
 * ls_lang.inc - Loner-Strike's in-game text in the player's language.
 *
 * The text lives in AMX Mod X dictionaries, one file per language:
 *   addons/amxmodx/data/lang/loner_<code>.txt     (UTF-8, one [<code>] section)
 * <code> is AMX Mod X's two-letter code (en, de, ru, ua, lv, ...; docs/TRANSLATING.md).
 * Adding a language is adding its file: ls_register_dictionaries() loads every
 * loner_*.txt it finds, so no plugin lists languages.
 *
 * Each player sees their own language: AMX Mod X reads the client's "setinfo lang"
 * (amx_client_languages 1, its default) and falls back to the server's amx_language.
 *
 *   public plugin_init()
 *   {
 *       ls_register_dictionaries()
 *   }
 *   client_print(id, print_chat, "%L", id, "GM_SPOT_SAVED")
 *   client_print(0, print_chat, "%L", LANG_PLAYER, "GM_CHANGING_MAP", map)   // everyone, each in theirs
 *   menu_additem(menu, fmt("%L", id, "GM_MENU_MAPS"), "maps")
 *
 * Keys are prefixed by plugin (GM_ gamemodes, ...). English (loner_en.txt) is the source.
 */

#if defined _ls_lang_included
	#endinput
#endif
#define _ls_lang_included

#include <amxmodx>
#include <ls_modenames>

/* Languages whose script the GoldSrc client can't draw in chat, menus or HUD text
 * (docs/notes/I18N-SCRIPTS.md): Arabic and Persian come out reversed and unjoined, Hebrew
 * reversed, Thai and Hindi need shaping the client doesn't do, Georgian and Armenian show
 * boxes. Their players read the game in English while the app stays in their language:
 * the app sends setinfo lang en for them, and for anyone who set it by hand the dictionary
 * isn't loaded (ls_register_dictionaries), ls_lang_of reads English and gamemodes puts
 * "en" in their lang (ls_fix_game_lang). Codes are AMX Mod X's (ar fa he hi th ka hy; iw is
 * Hebrew's old code). A language taken off this list shows in game as soon as its
 * loner_<code>.txt is there. */
stock bool:ls_lang_no_game_text(const code[])
{
	static const NONE[][] = { "ar", "fa", "he", "iw", "hi", "th", "ka", "hy" }
	for (new i = 0; i < sizeof NONE; i++)
		if (equali(code, NONE[i]))
			return true
	return false
}

/* A person whose game language is one the client can't draw reads English: their server-side
 * setinfo lang becomes "en" (AMX Mod X reads it each time it formats %L), so they don't get the
 * server's amx_language instead. Call from client_putinserver and client_infochanged; setting
 * it doesn't call client_infochanged again. */
stock ls_fix_game_lang(id)
{
	if (is_user_bot(id) || is_user_hltv(id))
		return
	new code[8]
	get_user_info(id, "lang", code, charsmax(code))
	if (code[0] && ls_lang_no_game_text(code))
		set_user_info(id, "lang", "en")
}

/* Registers every addons/amxmodx/data/lang/loner_*.txt (once per plugin; AMX Mod X keeps
 * one copy of the words however many plugins register the same file), except the languages
 * the game can't draw (their file is only the app's source for mode texts). */
stock ls_register_dictionaries()
{
	new dir[128], file[64]
	get_localinfo("amxx_datadir", dir, charsmax(dir))
	if (!dir[0])
		copy(dir, charsmax(dir), "addons/amxmodx/data")
	add(dir, charsmax(dir), "/lang")
	new h = open_dir(dir, file, charsmax(file))
	if (!h)
	{
		register_dictionary("loner_en.txt")
		return
	}
	do
	{
		new n = strlen(file)
		if (n > 10 && equali(file, "loner_", 6) && equali(file[n - 4], ".txt"))
		{
			new code[8]
			copy(code, min(n - 10, charsmax(code)), file[6])
			if (!ls_lang_no_game_text(code))
				register_dictionary(file)
		}
	}
	while (next_file(h, file, charsmax(file)))
	close_dir(h)
}

/* LookupLangKey that never ends inside a letter: AMX Mod X copies the text into the buffer
 * byte by byte, so a buffer too small for a Cyrillic or CJK translation could end with
 * half a letter (checked on a server, 2026-12-01). %L and format() already cut at a
 * letter's start. */
stock bool:ls_lookup(out[], len, const key[], id)
{
	new who = id
	if (!LookupLangKey(out, len, key, who))
		return false
	ls_utf8_trim(out)
	return true
}

/* Drops a cut-off letter (an incomplete UTF-8 sequence) at the end of a string. */
stock ls_utf8_trim(s[])
{
	new n = strlen(s)
	if (!n || !(s[n - 1] & 0x80))
		return
	new i = n - 1
	while (i > 0 && (s[i] & 0xC0) == 0x80)
		i--
	new c = s[i] & 0xFF, need = 1
	if ((c & 0xE0) == 0xC0)
		need = 2
	else if ((c & 0xF0) == 0xE0)
		need = 3
	else if ((c & 0xF8) == 0xF0)
		need = 4
	if (i + need > n)
		s[i] = 0
}

/* A key's text for a player (or LANG_SERVER), unformatted: for a word or name passed as a %s
 * value (several in one call are fine: each call returns its own copy).
 *   client_print(id, print_center, "%s: %s", ls_t(id, "CP_PERK_TOUGH"), why) */
stock ls_t(id, const key[])
{
	new out[192];
	if (!ls_lookup(out, charsmax(out), key, id))
		copy(out, charsmax(out), key);
	return out;
}

/* A key's text for a player (or LANG_SERVER), formatted with the arguments after it.
 * For the times a plugin builds its own string first (prefixes, server echoes).
 * AMX Mod X 1.10 itself falls back from the player's language to the server's
 * (amx_language) and then to English (checked on a server, 2026-12-01), so a partly
 * translated language shows English for the rest; only a key missing everywhere prints
 * "ML_NOTFOUND: KEY" with %L (here: the key). */
stock ls_lang(out[], len, id, const key[], any:...)
{
	new tmpl[512]
	if (!ls_lookup(tmpl, charsmax(tmpl), key, id))
		copy(tmpl, charsmax(tmpl), key)
	return vformat(out, len, tmpl, 5)
}

/* Puts the host's own words for chat commands (the app's Rotation & extras > Chat commands)
 * into a text that names one: "say /weapons" reads "say /guns" once the host chose that. The
 * command as it is keeps working, so a text this isn't used on is still right. gm_extras has
 * the words; without it nothing changes. size: the whole array (sizeof). */
stock ls_chat_words(text[], size)
{
	if (contain(text, "/") == -1 || callfunc_begin("chatwords_fill", "gm_extras.amxx") != 1)
		return
	callfunc_push_array(text, size)
	callfunc_push_int(size)
	callfunc_end()
}

/* %L with ls_chat_words, for text that names a chat command. */
stock ls_cmd_text(id, const key[], any:...)
{
	static tmpl[384]
	new out[384]
	if (!ls_lookup(tmpl, charsmax(tmpl), key, id))
		copy(tmpl, charsmax(tmpl), key)
	vformat(out, charsmax(out), tmpl, 3)
	ls_chat_words(out, sizeof out)
	return out
}

/* Chat with a green [prefix], split over more lines when it's too long for one. The game
 * cuts a chat message at about 190 bytes, and a letter is 2 bytes in Cyrillic, Greek or
 * Latvian's ā č ē, 3 in Chinese, Japanese or Korean: a line that fits in English can be cut
 * short in those. This splits at a space (or between letters, never inside one), at most
 * 180 bytes with the prefix. Use a text buffer big enough for the whole line (384+). */
stock ls_chat_split(id, const prefix[], const said[], color = print_team_default)
{
	static text[512]
	copy(text, charsmax(text), said)
	ls_chat_words(text, sizeof text)
	new n = strlen(text), start = 0
	new room = 180 - strlen(prefix) - 8
	if (room < 40)
		room = 40
	new piece[192]
	while (start < n)
	{
		new end = start + room
		if (end >= n)
			end = n
		else
		{
			// a space in the last third of the line, else the start of a letter
			new cut = end
			while (cut > start + room * 2 / 3 && text[cut] != ' ')
				cut--
			if (text[cut] == ' ')
				end = cut
			else
				while (end > start + 1 && (text[end] & 0xC0) == 0x80)
					end--
		}
		new l = end - start
		if (l > charsmax(piece))
			l = charsmax(piece)
		copy(piece, l, text[start])
		if (prefix[0])
			client_print_color(id, color, "^4[%s]^1 %s", prefix, piece)
		else
			client_print_color(id, color, "^1%s", piece)
		start = end
		while (start < n && text[start] == ' ')
			start++
	}
}

/* A dictionary line in chat, each player in their own language, with a green [tag] (also a
 * key; "" for none), split like ls_chat_split. id 0: every person (bots skipped).
 *   ls_tell(id, print_team_red, "GC_TAG", "GC_MUTED_FOR", left)
 * A value that needs translating too can be a key between # signs ("#JB_ORDER_FREEDAY#"):
 * ls_expand puts it in each player's language. */
stock ls_tell(id, color, const tagkey[], const key[], any:...)
{
	new tag[48], tmpl[384], text[384]
	new first = id ? id : 1, last = id ? id : MaxClients
	for (new p = first; p <= last; p++)
	{
		if (!is_user_connected(p) || is_user_bot(p))
			continue
		if (!ls_lookup(tmpl, charsmax(tmpl), key, p))
			copy(tmpl, charsmax(tmpl), key)
		vformat(text, charsmax(text), tmpl, 5)
		ls_expand(p, text, charsmax(text))
		tag[0] = 0
		if (tagkey[0] && !ls_lookup(tag, charsmax(tag), tagkey, p))
			copy(tag, charsmax(tag), tagkey)
		ls_chat_split(p, tag, text, color)
	}
}

/* Replaces each #KEY# (capitals, digits, _) in a string with that key's text for a player
 * (or LANG_SERVER): values that are words themselves, like a reason or an order's name. */
stock ls_expand(id, s[], len)
{
	new out[512], key[48], t[160], o = 0, i = 0
	if (contain(s, "#") == -1)
		return
	while (s[i] && o < charsmax(out))
	{
		if (s[i] == '#')
		{
			new j = i + 1, k = 0
			while (k < charsmax(key) && ((s[j] >= 'A' && s[j] <= 'Z') || (s[j] >= '0' && s[j] <= '9') || s[j] == '_'))
				key[k++] = s[j++]
			key[k] = 0
			if (k > 2 && s[j] == '#' && ls_lookup(t, charsmax(t), key, id))
			{
				o += copy(out[o], charsmax(out) - o, t)
				i = j + 1
				continue
			}
		}
		out[o++] = s[i++]
	}
	out[o] = 0
	copy(s, len, out)
	ls_utf8_trim(s)
}

/* A dictionary key with its values packed into one string, for text that's made once and
 * shown later to several people (a kill feed line, a mode's HUD text): each person sees it in
 * their own language when it's shown (ls_unkey). The values are text (write %s for each in
 * the dictionary, numbers too), at most 4.
 *   new line[96]; ls_keyed(line, charsmax(line), "BR_KNOCKED", killer, victim); ls_feed(line) */
#define LS_KEYED_SEP 0x1F
stock ls_keyed(out[], len, const key[], const a1[] = "", const a2[] = "", const a3[] = "", const a4[] = "")
{
	return formatex(out, len, "%cL%c%s%c%s%c%s%c%s%c%s", LS_KEYED_SEP, LS_KEYED_SEP, key, LS_KEYED_SEP, a1, LS_KEYED_SEP, a2, LS_KEYED_SEP, a3, LS_KEYED_SEP, a4);
}

/* The text of a string from ls_keyed for one person (anything else: its #KEY#s translated). */
stock ls_unkey(id, const text[], out[], len)
{
	if (text[0] != LS_KEYED_SEP || text[1] != 'L' || text[2] != LS_KEYED_SEP)
	{
		copy(out, len, text);
		ls_expand(id, out, len);
		return;
	}
	new part[5][64], n = 0, o = 0;
	for (new i = 3; text[i] && n < 5; i++)
	{
		if (text[i] == LS_KEYED_SEP)
		{
			part[n][o] = 0;
			n++;
			o = 0;
			continue;
		}
		if (o < charsmax(part[]))
			part[n][o++] = text[i];
	}
	if (n < 5)
		part[n][o] = 0;
	new tmpl[256];
	if (!ls_lookup(tmpl, charsmax(tmpl), part[0], id))
		copy(tmpl, charsmax(tmpl), part[0]);
	formatex(out, len, tmpl, part[1], part[2], part[3], part[4]);
	ls_utf8_trim(out);
}

/* ---- plurals ------------------------------------------------------------------------------
 * A count in a sentence ("%d votes") takes the form the reader's language needs: English has
 * one and other, Russian/Ukrainian/Polish one, few and many, Latvian zero, one and other,
 * Chinese only other. The dictionary has one key per form, the base key plus a suffix:
 *   PB_NEXT_MAP_ONE = Next map: ^4%s^1 (%d vote). ...      (each language writes the forms it
 *   PB_NEXT_MAP_OTHER = Next map: ^4%s^1 (%d votes). ...    needs: _ZERO _ONE _FEW _MANY _OTHER)
 * ls_pkey() picks the key for a person and a count; a missing form falls back to _OTHER, then
 * to the older _1 / _N keys.
 *   client_print(id, print_center, "%L", id, ls_pkey(id, "CP_TURRET_OUT", n), n)
 * With LANG_PLAYER (everyone at once) the key is the same for all readers, so loop over the
 * players instead and pick it per person. */
enum LsPlural { LS_ZERO, LS_ONE, LS_TWO, LS_FEW, LS_MANY, LS_OTHER }

/* The language code a person reads (AMX Mod X's rule: their setinfo lang while
 * amx_client_languages is 1 and that language is loaded, else amx_language); 0 or
 * LANG_SERVER: the server's. */
stock ls_lang_of(id, out[], len)
{
	out[0] = 0
	if (id > 0 && id <= MaxClients && is_user_connected(id) && get_cvar_num("amx_client_languages"))
	{
		get_user_info(id, "lang", out, len)
		if (out[0] && ls_lang_no_game_text(out))
		{
			copy(out, len, "en")
			return
		}
		if (out[0] && !lang_exists(out))
			out[0] = 0
	}
	if (!out[0])
		get_cvar_string("amx_language", out, len)
	if (!out[0])
		copy(out, len, "en")
}

/* The CLDR plural form of a whole number n in a language (AMX Mod X codes; the ones we have
 * a dictionary for; anything else: English's one/other). */
stock LsPlural:ls_plural_form(const lang[], n)
{
	if (n < 0)
		n = -n
	new m10 = n % 10, m100 = n % 100
	if (equali(lang, "cn") || equali(lang, "tw") || equali(lang, "jp") || equali(lang, "ko") || equali(lang, "th") || equali(lang, "vi") || equali(lang, "id") || equali(lang, "ms"))
		return LS_OTHER
	if (equali(lang, "ar"))	// (CLDR: 0 zero, 1 one, 2 two, 3-10 few, 11-99 many, by the last two digits)
	{
		if (n == 0)
			return LS_ZERO
		if (n == 1)
			return LS_ONE
		if (n == 2)
			return LS_TWO
		if (m100 >= 3 && m100 <= 10)
			return LS_FEW
		return (m100 >= 11) ? LS_MANY : LS_OTHER
	}
	if (equali(lang, "he") || equali(lang, "iw"))	// (CLDR 42+: 1 one, 2 two, the rest other)
		return n == 1 ? LS_ONE : (n == 2 ? LS_TWO : LS_OTHER)
	if (equali(lang, "ru") || equali(lang, "ua") || equali(lang, "be"))
	{
		if (m10 == 1 && m100 != 11)
			return LS_ONE
		if (m10 >= 2 && m10 <= 4 && (m100 < 12 || m100 > 14))
			return LS_FEW
		return LS_MANY
	}
	if (equali(lang, "pl"))
	{
		if (n == 1)
			return LS_ONE
		if (m10 >= 2 && m10 <= 4 && (m100 < 12 || m100 > 14))
			return LS_FEW
		return LS_MANY
	}
	if (equali(lang, "lv"))
	{
		if (m10 == 0 || (m100 >= 11 && m100 <= 19))
			return LS_ZERO
		if (m10 == 1 && m100 != 11)
			return LS_ONE
		return LS_OTHER
	}
	if (equali(lang, "sr") || equali(lang, "hr"))
	{
		if (m10 == 1 && m100 != 11)
			return LS_ONE
		if (m10 >= 2 && m10 <= 4 && (m100 < 12 || m100 > 14))
			return LS_FEW
		return LS_OTHER
	}
	if (equali(lang, "cz") || equali(lang, "sk"))
	{
		if (n == 1)
			return LS_ONE
		return (n >= 2 && n <= 4) ? LS_FEW : LS_OTHER
	}
	if (equali(lang, "lt"))
	{
		if (m100 >= 11 && m100 <= 19)
			return LS_OTHER
		if (m10 == 1)
			return LS_ONE
		return m10 >= 2 ? LS_FEW : LS_OTHER
	}
	if (equali(lang, "ro"))
	{
		if (n == 1)
			return LS_ONE
		return (n == 0 || (m100 >= 2 && m100 <= 19)) ? LS_FEW : LS_OTHER
	}
	if (equali(lang, "tl"))	// Filipino: 1-3 and endings other than 4, 6, 9 are "one"
		return (n <= 3 || (m10 != 4 && m10 != 6 && m10 != 9)) ? LS_ONE : LS_OTHER
	if (equali(lang, "bp") || equali(lang, "fr") || equali(lang, "hy") || equali(lang, "hi") || equali(lang, "fa"))
		return n <= 1 ? LS_ONE : LS_OTHER	// (pt-BR, fr, hy, hi, fa: 0 and 1 are "one")
	return n == 1 ? LS_ONE : LS_OTHER	// en, de, es, tr, pt, it, nl, sv, fi, et, el (gr), hu, bg, kk (kz), az, uz, mn, ka and the rest
}

/* The key to use for a count: base + _ZERO/_ONE/_TWO/_FEW/_MANY/_OTHER for the person's language,
 * else base_OTHER, else the older base_1 (n == 1) / base_N. */
stock ls_pkey(id, const base[], n)
{
	static const SUF[LsPlural][] = { "_ZERO", "_ONE", "_TWO", "_FEW", "_MANY", "_OTHER" }
	new key[48], lang[8], tmp[8]
	ls_lang_of(id, lang, charsmax(lang))
	new LsPlural:f = ls_plural_form(lang, n)
	formatex(key, charsmax(key), "%s%s", base, SUF[f])
	if (f != LS_OTHER && !LookupLangKey(tmp, charsmax(tmp), key, id))
		formatex(key, charsmax(key), "%s_OTHER", base)
	if (!LookupLangKey(tmp, charsmax(tmp), key, id))
		formatex(key, charsmax(key), "%s%s", base, n == 1 ? "_1" : "_N")
	return key
}

/* ---- menus that fit -----------------------------------------------------------------------
 * The client keeps 512 bytes of a menu page and drops the rest, so a long page loses its last
 * lines: the 0 / back / next keys first. A Cyrillic or Chinese page takes about twice the
 * bytes of the English one. AMX Mod X's newmenus draw a page as
 *   "\y<title> 2/5\n\w\n"  then  "\r1.\w <item>\n" per item (a disabled one "\d1. <item>\n\w"),
 *   "\n\r8.\w <back>\n\r9.\w <next>\n" when there are pages, then "\n\r0.\w <exit>".
 * And it draws each run of text between two color codes or line breaks through an 80-byte
 * buffer (the HL client's menubuf): past 79 bytes a line is cut, without "...".
 * ls_menu_fit wraps runs longer than LS_MENU_RUN at a word, counts every page and, when a page
 * is too long, shows fewer items a page, padded with blank lines so back / next / exit stay on
 * 8 / 9 / 0 (ls_menu_repack). */
#define LS_MENU_MAX 500 /* (512 less a margin for the page number and colors) */
#define LS_MENU_RUN 76  /* (the client's 79, less a margin) */

/* The bytes of the busiest page with per items per page (0: one page, no back/next). */
stock ls_menu_bytes(menu, const title[], const back[], const next[], const exitname[], per, extra = 0)
{
	new n = menu_items(menu)
	new paged = per > 0 && n > per
	/* (paged: the page number, and the blank lines that keep back / next on 8 / 9) */
	/* (no pages: the blank lines that put exit on 0) */
	new head = strlen(title) + 8 + (paged ? 6 + 7 : 9) + extra
	new foot = 2 + strlen(exitname) + 8
	if (paged)
		foot += strlen(back) + 8 + strlen(next) + 8
	new name[256], info[4], acc, cb, most, page
	for (new i = 0; i < n; i++)
	{
		if (per > 0 && i % per == 0)
			page = 0
		menu_item_getinfo(menu, i, acc, info, charsmax(info), name, charsmax(name), cb)
		page += strlen(name) + 8
		if (page > most)
			most = page
	}
	return head + most + foot
}

/* Copies s into out with a line break (and indent spaces) wherever a run of text between
 * color codes or line breaks would pass limit bytes: at the last space in the run's second
 * half, else before the letter that doesn't fit (Chinese has no spaces). Returns true when it
 * broke a line. */
stock bool:ls_menu_wrap(const s[], out[], len, indent = 0, limit = LS_MENU_RUN)
{
	new o, run, sp = -1, sprun, bool:broke, i
	while (s[i] && o < len - 1)
	{
		new c = s[i]
		if (c == '\' && s[i + 1])
		{
			/* a color code ends the run */
			if (o + 2 >= len)
				break
			out[o++] = s[i++]
			out[o++] = s[i++]
			run = 0
			sp = -1
			continue
		}
		if (c == '^n')
		{
			out[o++] = s[i++]
			run = 0
			sp = -1
			continue
		}
		/* one letter: 1-4 bytes */
		new cl = 1
		if ((c & 0xE0) == 0xC0)
			cl = 2
		else if ((c & 0xF0) == 0xE0)
			cl = 3
		else if ((c & 0xF8) == 0xF0)
			cl = 4
		if (run + cl > limit)
		{
			if (c == ' ')
			{
				/* the space itself becomes the break */
				i++
				cl = 0
			}
			if (sp >= 0 && sprun >= limit / 2)
			{
				/* break at the last space: what came after it moves to the new line */
				new tail = o - sp - 1
				if (o + indent >= len - 1)
					break
				for (new k = o - 1; k > sp; k--)
					out[k + indent] = out[k]
				out[sp] = '^n'
				for (new k = 0; k < indent; k++)
					out[sp + 1 + k] = ' '
				o += indent
				run = indent + tail
			}
			else
			{
				if (o + 1 + indent >= len - 1)
					break
				out[o++] = '^n'
				for (new k = 0; k < indent; k++)
					out[o++] = ' '
				run = indent
			}
			sp = -1
			broke = true
			if (!cl)
				continue
		}
		if (o + cl >= len)
			break
		for (new k = 0; k < cl && s[i]; k++)
			out[o++] = s[i++]
		run += cl
		if (c == ' ')
		{
			sp = o - 1
			sprun = run
		}
	}
	out[o] = 0
	return broke
}

/* The items per page (at most maxper) at which every page fits in the client's 512 bytes;
 * maxper 0: 0 when the menu fits on one page without pages and leaves room for 0 (at most 9
 * items), else as for 7. */
stock ls_menu_per(menu, const title[], const back[], const next[], const exitname[], maxper = 7, extra = 0)
{
	if (maxper <= 0)
	{
		if (menu_items(menu) <= 9 && ls_menu_bytes(menu, title, back, next, exitname, 0, extra) <= LS_MENU_MAX)
			return 0
		maxper = 7
	}
	new per = maxper
	while (per > 1 && ls_menu_bytes(menu, title, back, next, exitname, per, extra) > LS_MENU_MAX)
		per--
	return per
}

/* Makes the menu again with per items a page and blank lines after each page's items, so
 * back / next / exit stay on 8 / 9 / 0 with MPROP_PERPAGE 7 (the blank lines are items that
 * can't be picked: a handler that reads an item's info is unaffected, one that uses the
 * item's number must count them). Copies each item's name, info, access and callback; the
 * caller sets the other properties (exit, names) on the new menu. */
stock ls_menu_repack(&menu, const title[], const handler[], per)
{
	new n = menu_items(menu)
	new m = menu_create(title, handler)
	new name[256], info[64], acc, cb
	for (new i = 0; i < n; i++)
	{
		menu_item_getinfo(menu, i, acc, info, charsmax(info), name, charsmax(name), cb)
		menu_additem(m, name, info, acc, cb)
		if ((i + 1) % per == 0 && i + 1 < n)
			for (new b = per; b < 7; b++)
				menu_addblank2(m)
	}
	menu_destroy(menu)
	menu = m
}

/* Fits a menu (see above): wraps long title lines and items, then picks the items per page;
 * fewer than 7 a page: the menu is made again with blank lines (menu changes: use the new
 * handle). handler: the menu's handler (needed to make it again; "" never repacks, for a
 * menu with menu_addtext lines). Returns the items per page (0: no pages). */
stock ls_menu_fit(&menu, const title[], const handler[], const back[], const next[], const exitname[], maxper = 7, extra = 0)
{
	new t[320], name[256], wrapped[320], info[4], acc, cb
	if (!ls_menu_wrap(title, t, charsmax(t)))
		copy(t, charsmax(t), title)
	else
		menu_setprop(menu, MPROP_TITLE, t)
	new n = menu_items(menu)
	for (new i = 0; i < n; i++)
	{
		menu_item_getinfo(menu, i, acc, info, charsmax(info), name, charsmax(name), cb)
		if (ls_menu_wrap(name, wrapped, charsmax(wrapped), 3))
			menu_item_setname(menu, i, wrapped)
	}
	new per = ls_menu_per(menu, t, back, next, exitname, maxper, extra)
	if (per > 0 && per < 7 && n > per && handler[0])
	{
		ls_menu_repack(menu, t, handler, per)
		menu_setprop(menu, MPROP_BACKNAME, back)
		menu_setprop(menu, MPROP_NEXTNAME, next)
		menu_setprop(menu, MPROP_EXITNAME, exitname)
		menu_setprop(menu, MPROP_PERPAGE, 7)
		return 7
	}
	menu_setprop(menu, MPROP_PERPAGE, per)
	if (!per)
	{
		/* a menu without pages numbers its exit right after the items (6 items: 7), and only
		   with MEXIT_FORCE: blank lines up to 9 put it on 0, as AMX Mod X's menus have it */
		for (new b = n; b < 9; b++)
			menu_addblank2(menu)
		menu_setprop(menu, MPROP_EXIT, MEXIT_FORCE)
	}
	return per
}

/* Shortens a string to at most maxbytes bytes with "…" at the end, at a word's end when there's
 * one in the second half (never inside a letter; trailing , ; : - dropped). maxbytes under 8:
 * the string is emptied. Returns the new length. */
stock ls_utf8_shorten(s[], maxbytes)
{
	new n = strlen(s)
	if (n <= maxbytes)
		return n
	if (maxbytes < 8)
	{
		s[0] = 0
		return 0
	}
	new cut = maxbytes - 3
	while (cut > 0 && (s[cut] & 0xC0) == 0x80)
		cut--
	new sp = cut
	while (sp > 0 && s[sp] != ' ')
		sp--
	if (sp >= maxbytes / 2)
		cut = sp
	s[cut] = 0
	while (cut > 0 && (s[cut - 1] == ' ' || s[cut - 1] == ',' || s[cut - 1] == ';' || s[cut - 1] == ':' || s[cut - 1] == '-'))
		s[--cut] = 0
	/* (an em dash at the end: E2 80 94) */
	if (cut >= 3 && (s[cut - 3] & 0xFF) == 0xE2 && (s[cut - 2] & 0xFF) == 0x80 && (s[cut - 1] & 0xFF) == 0x94)
	{
		cut -= 3
		s[cut] = 0
		while (cut > 0 && s[cut - 1] == ' ')
			s[--cut] = 0
	}
	s[cut++] = 0xE2
	s[cut++] = 0x80
	s[cut++] = 0xA6
	s[cut] = 0
	return cut
}

/* ---- text from modes.ini / addons.ini -------------------------------------------------------
 * The built-in modes' descriptions and add-ons' names/descriptions have dictionary keys:
 *   GM_MODE_DESC_<ID>   (classic -> GM_MODE_DESC_CLASSIC; br_duo -> GM_MODE_DESC_BR_DUO)
 *   GM_ADDON_NAME_<ID>, GM_ADDON_DESC_<ID>
 * A mode or add-on the dictionary doesn't know (the host's own, a Studio mode) keeps the
 * config's own text (fallback). The app shows the same keys (scripts/i18n-game-to-app.py). */
stock ls_cfg_text(id, const prefix[], const cfgid[], const fallback[], out[], len)
{
	new key[64]
	out[0] = 0
	if (!fallback[0])
		return 0 /* (the config has no text there: none in any language) */
	formatex(key, charsmax(key), "%s%s", prefix, cfgid)
	strtoupper(key)
	if (!cfgid[0] || !ls_lookup(out, len, key, id) || !out[0])
		copy(out, len, fallback)
	return strlen(out)
}

stock ls_mode_desc(id, const mode[], const fallback[], out[], len)
{
	return ls_cfg_text(id, "GM_MODE_DESC_", mode, fallback, out, len)
}

/* A mode's name in the player's language (GM_MODE_NAME_<ID>), only while modes.ini still has
 * the built-in English (ls_modenames.inc, written from loner_en.txt): a host's own name, or a
 * mode the dictionary doesn't know, shows as written. id may be LANG_SERVER. */
stock ls_mode_name(id, const mode[], const fallback[], out[], len)
{
	copy(out, len, fallback)
	if (!mode[0] || !fallback[0])
		return strlen(out)
	for (new i = 0; i < sizeof LS_MODE_EN_ID; i++)
	{
		if (!equali(mode, LS_MODE_EN_ID[i]))
			continue
		if (equal(fallback, LS_MODE_EN_NAME[i]))
			ls_cfg_text(id, "GM_MODE_NAME_", mode, fallback, out, len)
		break
	}
	return strlen(out)
}

/* For a plugin's own menu: back/next/exit in the player's language (the Game Mode Menu's
 * words; exitkey for another 0 line), exit (MEXIT_*; a menu without pages always gets a 0
 * exit) and items per page fitted (ls_menu_fit: the menu may be made again, so pass the
 * handler and use the variable afterwards). maxper 0: a menu without pages (it gets pages only
 * if it doesn't fit). */
stock ls_menu_ready(&menu, id, const title[], const handler[], maxper = 7, const exitkey[] = "GM_MENU_CLOSE", exitmode = MEXIT_ALL)
{
	new back[64], next[64], ex[64]
	formatex(back, charsmax(back), "%L", id, "GM_MENU_PREV")
	formatex(next, charsmax(next), "%L", id, "GM_MENU_NEXT")
	formatex(ex, charsmax(ex), "%L", id, exitkey)
	menu_setprop(menu, MPROP_BACKNAME, back)
	menu_setprop(menu, MPROP_NEXTNAME, next)
	menu_setprop(menu, MPROP_EXITNAME, ex)
	menu_setprop(menu, MPROP_EXIT, exitmode)
	/* (a menu without pages gets its 0 exit from ls_menu_fit) */
	return ls_menu_fit(menu, title, handler, back, next, ex, maxper)
}
