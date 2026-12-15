/*
 * ls_plans.inc - which Tactics file the bot brain plays on this map (cs_bot_ls_plans.cpp P::ReadFile), for plugins
 * that read the plans themselves (gm_battleroyale's squads, gm_botbuild's "a plan could be on its way").
 *
 * The brain reads maps/<map>.<bot_ls_plans_file>.lsp when that's set (Career's file for the night), else the map's own
 * maps/<map>.lsp (the person's Tactics); with neither, maps/<map>.<bot_ls_plans_fallback>.lsp when that's set: the
 * app's books beside the maps (the era playbooks, "era"; the mode plan books, "mode" - gm_tactics sets that on a map
 * with one). The person's own file wins when it has plans in it: one with only the throws /savethrow saved there
 * (no "plan" or "book" line) leaves the book on, and the brain plays the book's plans with those throws - so here
 * the plans are the book's (brain R-031, cs_bot_ls_plans.cpp HasPlans).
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

// A Tactics file with plans or a playbook in it: a line whose first word is "plan" or "book" (not only saved throws)
stock bool:ls_plans_has_plans(const path[])
{
	new f = fopen(path, "rt");
	if (!f)
		return false;
	new line[256], word[8], bool:has = false;
	while (!has && fgets(f, line, charsmax(line)) > 0)
	{
		new i = 0;
		while (line[i] == ' ' || line[i] == '^t' || line[i] == '^r')
			i++;
		if (line[i] == '/' && line[i + 1] == '/')
			continue;
		new n = 0;
		while (line[i] && line[i] != ' ' && line[i] != '^t' && line[i] != '^r' && line[i] != '^n' && n < charsmax(word))
			word[n++] = line[i++];
		word[n] = 0;
		/* (a longer word that starts "plan" or "book" isn't one) */
		if (line[i] && line[i] != ' ' && line[i] != '^t' && line[i] != '^r' && line[i] != '^n')
			continue;
		has = equal(word, "plan") || equal(word, "book");
	}
	fclose(f);
	return has;
}

// The file the brain takes its plans from now, in path (false: none). A map's own file with only saved throws in it
// gives the book's plans when there is a book (the brain plays the book's plans then); with no book, that file.
stock bool:ls_plans_file(path[], len)
{
	new map[64], name[40];
	get_mapname(map, charsmax(map));
	if (ls_plans_other(name, charsmax(name)))
	{
		formatex(path, len, "maps/%s.%s.lsp", map, name);
		if (file_exists(path))
			return true;
		path[0] = 0;
		return false;
	}
	formatex(path, len, "maps/%s.lsp", map);
	new bool:own = file_exists(path) != 0;
	if (own && ls_plans_has_plans(path))
		return true;
	if (ls_plans_fallback(name, charsmax(name)))
	{
		formatex(path, len, "maps/%s.%s.lsp", map, name);
		if (file_exists(path))
			return true;
	}
	if (own)
	{
		formatex(path, len, "maps/%s.lsp", map);
		return true;
	}
	path[0] = 0;
	return false;
}
