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

/* A key's text for a player (or LANG_SERVER), formatted with the arguments after it.
 * For the times a plugin builds its own string first (prefixes, server echoes). */
stock ls_lang(out[], len, id, const key[], any:...)
{
	new tmpl[256]
	new who = id, server = LANG_SERVER
	// not in the player's language yet: the server's, then the key itself
	if (!LookupLangKey(tmpl, charsmax(tmpl), key, who) && !LookupLangKey(tmpl, charsmax(tmpl), key, server))
		copy(tmpl, charsmax(tmpl), key)
	return vformat(out, len, tmpl, 5)
}
