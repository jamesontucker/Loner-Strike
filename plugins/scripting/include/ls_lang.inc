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

/* Registers every addons/amxmodx/data/lang/loner_*.txt (once per plugin; AMX Mod X keeps
 * one copy of the words however many plugins register the same file). */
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
			register_dictionary(file)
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

/* Chat with a green [prefix], split over more lines when it's too long for one. The game
 * cuts a chat message at about 190 bytes, and a letter is 2 bytes in Cyrillic, Greek or
 * Latvian's ā č ē, 3 in Chinese, Japanese or Korean: a line that fits in English can be cut
 * short in those. This splits at a space (or between letters, never inside one), at most
 * 180 bytes with the prefix. Use a text buffer big enough for the whole line (384+). */
stock ls_chat_split(id, const prefix[], const text[], color = print_team_default)
{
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

