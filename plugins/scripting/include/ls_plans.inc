/*
 * ls_plans.inc - which Tactics file the bot brain plays on this map (cs_bot_ls_plans.cpp P::ReadFile), for plugins
 * that read the plans themselves (gm_battleroyale's squads, gm_botbuild's "a plan could be on its way").
 *
 * The brain reads maps/<map>.<bot_ls_plans_file>.lsp when that's set (Career's file for the night), else the map's own
 * maps/<map>.lsp (the person's Tactics); with neither, maps/<map>.<bot_ls_plans_fallback>.lsp when that's set: the
 * app's books beside the maps (the era playbooks, "era"; the mode plan books, "mode" - gm_tactics sets that on a map
 * with one). The person's own file always wins.
 */
#if defined _ls_plans_included
	#endinput
#endif
#define _ls_plans_included

// The mode plan books' name beside the maps (app tools/tactics/modebooks.rs SUFFIX)
stock const LS_MODE_BOOK[] = "mode";

// bot_ls_plans_file as the brain takes it (OtherFile: its letters, digits and _, 32 at most)
stock ls_plans_other(out[], len)
{
	out[0] = 0;
	new p = get_cvar_pointer("bot_ls_plans_file");
	if (!p)
		return 0;
	new v[64], n;
	get_pcvar_string(p, v, charsmax(v));
	for (new i = 0; v[i] && n < len && n < 32; i++)
	{
		new c = v[i];
		if ((c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') || (c >= '0' && c <= '9') || c == '_')
			out[n++] = c;
	}
	out[n] = 0;
	return n;
}

// bot_ls_plans_fallback as the brain takes it (as it is, under 32 long, no . / or \; else none)
stock ls_plans_fallback(out[], len)
{
	out[0] = 0;
	new p = get_cvar_pointer("bot_ls_plans_fallback");
	if (!p)
		return 0;
	new v[64];
	get_pcvar_string(p, v, charsmax(v));
	if (strlen(v) >= 32 || contain(v, ".") >= 0 || contain(v, "/") >= 0 || contain(v, "\") >= 0)
		return 0;
	return copy(out, len, v);
}

// The plan file the brain reads now, in path (false: none)
stock bool:ls_plans_file(path[], len)
{
	new map[64], name[40];
	get_mapname(map, charsmax(map));
	if (ls_plans_other(name, charsmax(name)))
		formatex(path, len, "maps/%s.%s.lsp", map, name);
	else
		formatex(path, len, "maps/%s.lsp", map);
	if (file_exists(path))
		return true;
	if (ls_plans_fallback(name, charsmax(name)))
	{
		formatex(path, len, "maps/%s.%s.lsp", map, name);
		if (file_exists(path))
			return true;
	}
	path[0] = 0;
	return false;
}
