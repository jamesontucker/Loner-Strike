/*
 * ls_placeholder.inc - no bot line goes out with a {slot} nobody filled in.
 *
 * Bot chat is written with slots: the chat files' {other} {place} {gun} ... (gm_botchat fill), the Locker
 * room's {spot} {said} ... (gm_botchat_locker.inc lk_fill), a Career night's dead chat "{n} is a god"
 * (career_feel.ini, gm_careerfeel dead_chat puts the clutcher's name in). A slot a filler doesn't know - a
 * line written for another filler, a host's own botchat-user.ini line, or the model writing a template
 * back - would be typed as it is ("{n} is a god"). Every plugin that has a bot say something asks
 * ls_placeholder_at first and lets such a line go (and logs it).
 *
 * A slot is "{" + 1 to 24 letters, digits or _ + "}", or anything starting "{{". A "{word}" that is part
 * of the name of someone in the game is a name, not a slot: clan tags like "{SoB} Tank", "Dollar {SWAT}"
 * or a Career clan's "{bH}Leek".
 *
 * scripts/placeholder-check.py checks every shipped chat source against the slots the fillers know.
 */

#if defined _ls_placeholder_included
	#endinput
#endif
#define _ls_placeholder_included

#include <amxmodx>

#define LS_SLOT_MAX 24

// Where the first slot nobody filled starts in text, -1 when there's none
stock ls_placeholder_at(const text[])
{
	for (new i = 0; text[i]; i++)
	{
		if (text[i] != '{')
			continue
		if (text[i + 1] == '{')
			return i
		new e = ls__slot_end(text, i)
		if (e > 0 && !ls__slot_in_a_name(text, i, e))
			return i
	}
	return -1
}

// The slot at `at` (from ls_placeholder_at), braces and all, for the log
stock ls_placeholder_word(const text[], at, out[], len)
{
	out[0] = 0
	if (at < 0)
		return
	new n
	for (new k = at; text[k] && n < len; k++)
	{
		out[n++] = text[k]
		if (text[k] == '}' && k > at)
			break
	}
	out[n] = 0
}

// The "}" closing a slot that starts at `at` ("{" there), -1 when it isn't one
stock ls__slot_end(const text[], at)
{
	new k = at + 1
	while (k - at - 1 <= LS_SLOT_MAX)
	{
		new c = text[k]
		if (c == '}')
			return k > at + 1 ? k : -1
		if (!(c >= 'a' && c <= 'z' || c >= 'A' && c <= 'Z' || c >= '0' && c <= '9' || c == '_'))
			return -1
		k++
	}
	return -1
}

// Whether text[a..e] ("{SoB}") is in the name of someone in the game, any case
stock bool:ls__slot_in_a_name(const text[], a, e)
{
	new word[LS_SLOT_MAX + 3], n
	for (new k = a; k <= e && n < charsmax(word); k++)
		word[n++] = text[k]
	word[n] = 0
	new name[32]
	for (new id = 1; id <= MaxClients; id++)
	{
		if (!is_user_connected(id))
			continue
		get_user_name(id, name, charsmax(name))
		if (containi(name, word) != -1)
			return true
	}
	return false
}
