/*
 * ls_botlang.inc - which language each bot types in (gm_botchat, gm_people).
 *
 * The server's settings (the app's Bots page, Talking):
 *   gm_botlang        the bots' language: auto (the host's: the language the app shows, which Play
 *                     passes to the game as setinfo lang; on a dedicated server amx_language),
 *                     or an AMX Mod X code of LS_LANG_CODE (en de es ... ko)
 *   gm_botlang_mix    percent of bots from elsewhere (0-100)
 *   gm_botlang_other  the language those speak: any, or one of the codes
 * A bot's language comes from its name, so a regular keeps the same one (as long as the
 * settings stay), and the rest of who it is (gm_people) leans with it.
 */

#if defined _ls_botlang_included
	#endinput
#endif
#define _ls_botlang_included

#define LS_LANGS 38
// index 0 is English; the codes players' games use (setinfo lang), then the folders the lines
// and phrase tables live in (configs/gamemodes/botchat/<dir>/, orders/<dir>.ini)
stock const LS_LANG_CODE[LS_LANGS][] = { "en", "de", "es", "lv", "pl", "bp", "ru", "tr", "ua", "cn",
	"ro", "bg", "sr", "hr", "cz", "sk", "hu", "lt", "fr", "it", "pt", "kz", "az", "uz", "vi", "id", "mn", "gr", "nl", "sv", "fi", "et", "be", "tl", "ms", "tw", "jp", "ko" }
stock const LS_LANG_DIR[LS_LANGS][] = { "en", "de", "es", "lv", "pl", "pt-BR", "ru", "tr", "uk", "zh-CN",
	"ro", "bg", "sr", "hr", "cs", "sk", "hu", "lt", "fr", "it", "pt-PT", "kk", "az", "uz", "vi", "id", "mn", "el", "nl", "sv", "fi", "et", "be", "fil", "ms", "zh-TW", "ja", "ko" }
// what each language calls itself (the settings' choices)
stock const LS_LANG_NAME[LS_LANGS][] = { "English", "Deutsch", "Español", "Latviešu", "Polski", "Português (Brasil)", "Русский", "Türkçe", "Українська", "简体中文", "Română", "Български", "Srpski", "Hrvatski", "Čeština", "Slovenčina", "Magyar", "Lietuvių", "Français", "Italiano", "Português (Portugal)", "Қазақша", "Azərbaycanca", "O‘zbekcha", "Tiếng Việt", "Bahasa Indonesia", "Монгол", "Ελληνικά", "Nederlands", "Svenska", "Suomi", "Eesti", "Беларуская", "Filipino", "Bahasa Melayu", "繁體中文", "日本語", "한국어" }
// gm_people's region for a bot of that language ("" keeps the rolled one)
stock const LS_LANG_REGION[LS_LANGS][] = { "", "de", "es", "lv", "pl", "br", "ru", "tr", "ua", "cn",
	"ro", "bg", "rs", "hr", "cz", "sk", "hu", "lt", "fr", "it", "pt", "kz", "az", "uz", "vn", "id", "mn", "gr", "nl", "se", "fi", "ee", "by", "ph", "my", "tw", "jp", "kr" }

/* A language's index from either code ("bp", "pt-BR", "pt", "ua", "uk", "zh", ...); -1 unknown */
stock ls_lang_index(const code[])
{
	if (!code[0])
		return -1
	for (new i = 0; i < LS_LANGS; i++)
		if (equali(code, LS_LANG_CODE[i]) || equali(code, LS_LANG_DIR[i]))
			return i
	if (equali(code, "pt", 2))
		return 5
	if (equali(code, "zh", 2))
		return containi(code, "hant") >= 0 || containi(code, "tw") >= 0 || containi(code, "hk") >= 0 ? 35 : 9
	// (the other common spellings: ISO codes where AMX Mod X's differ)
	static const ALT[][] = { "cs", "14", "el", "27", "kk", "21", "fil", "33", "sr-latn", "12", "be", "32", "ja", "36", "kr", "37" }
	for (new i = 0; i < sizeof ALT; i += 2)
		if (equali(code, ALT[i]))
			return str_to_num(ALT[i + 1])
	return -1
}

/* The host's language: on a listen server the first person's game language, else the server's */
stock ls_host_lang()
{
	new code[8]
	if (!is_dedicated_server())
	{
		for (new id = 1; id <= MaxClients; id++)
		{
			if (!is_user_connected(id) || is_user_bot(id) || is_user_hltv(id))
				continue
			get_user_info(id, "lang", code, charsmax(code))
			new l = ls_lang_index(code)
			if (l >= 0)
				return l
			break
		}
	}
	get_cvar_string("amx_language", code, charsmax(code))
	new l = ls_lang_index(code)
	return l >= 0 ? l : 0
}

/* The server's main bot language */
stock ls_main_lang()
{
	new code[8]
	get_cvar_string("gm_botlang", code, charsmax(code))
	new l = ls_lang_index(code)
	return l >= 0 ? l : ls_host_lang()
}

/* FNV-1a of a name (its clan tag included: a tag change is someone new anyway) */
stock ls_name_hash(const name[])
{
	new h = 2166136261
	for (new i = 0; name[i]; i++)
		h = (h ^ (name[i] & 0xFF)) * 16777619
	return h & 0x7FFFFFFF
}

/* The language a bot with this name types in */
stock ls_bot_lang(const name[])
{
	new main = ls_main_lang()
	new mix = get_cvar_num("gm_botlang_mix")
	new h = ls_name_hash(name)
	// (a roll of its own, apart from the bits the chat habits use)
	new roll = ((h / 5003) ^ (h * 31)) & 0x7FFFFFFF
	if (mix <= 0 || roll % 100 >= mix)
		return main
	new code[8]
	get_cvar_string("gm_botlang_other", code, charsmax(code))
	new other = ls_lang_index(code)
	if (other >= 0 && other != main)
		return other
	if (other == main && main != 0)
		return 0
	// any: about half English, the rest any other language (never the main one)
	if ((roll / 100) % 2 == 0 && main != 0)
		return 0
	new pick = (roll / 200) % (LS_LANGS - 1) + 1
	if (pick == main)
		pick = pick % (LS_LANGS - 1) + 1
	return pick
}

/* Whether a bot of that language also gets by in English (most do, from its name) */
stock bool:ls_bot_knows_en(const name[], lang)
{
	if (lang == 0)
		return true
	new h = ls_name_hash(name)
	return ((h / 7919) % 100) < 65
}
